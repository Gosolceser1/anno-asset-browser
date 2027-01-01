# Anno 117 — the RDA container, all 42 archives

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [0. What was measured, and with what](#0-what-was-measured-and-with-what)
- [0a. The writer (packing) — PROVEN 2026-12-25, *installed* exe](#0a-the-writer-packing--proven-2026-12-25-installed-exe)
- [0b. The loader of an archive (0x1403dc060) — PROVEN 2026-12-25, *installed* exe](#0b-the-loader-of-an-archive-0x1403dc060--proven-2026-12-25-installed-exe)
- [0b-2. `file_h.db`, field by field — PROVEN 2026-12-25, *installed* exe and the shipped file (148,949,672 bytes)](#0b-2-file_hdb-field-by-field--proven-2026-12-25-installed-exe-and-the-shipped-file-148949672-bytes)
- [0c. After the loader: from the index to the bytes and on — PROVEN 2026-12-25, *installed* exe](#0c-after-the-loader-from-the-index-to-the-bytes-and-on--proven-2026-12-25-installed-exe)
- [1. The layout, proven by a byte budget that closes exactly](#1-the-layout-proven-by-a-byte-budget-that-closes-exactly)
- [1a. Member records — independent re-derivation (2026-11-09)](#1a-member-records--independent-re-derivation-2026-11-09)
- [1b. Nested `.a7m` bundles — SOLVED 2026-11-09](#1b-nested-a7m-bundles--solved-2026-11-09)
- [1c. `gamedata.data` — FileDB v4 stream, PARTIALLY decoded](#1c-gamedatadata--filedb-v4-stream-partially-decoded)
- [2. The 792-byte header, verified on all 42](#2-the-792-byte-header-verified-on-all-42)
- [3. Block descriptors — 32 bytes, chain, flags](#3-block-descriptors--32-bytes-chain-flags)
- [4. Directory entries — 560 bytes, and the offsets actually used](#4-directory-entries--560-bytes-and-the-offsets-actually-used)
- [5. Compression, encryption, resident content: there is none in this build](#5-compression-encryption-resident-content-there-is-none-in-this-build)
- [6. Tombstones — the rule, corrected](#6-tombstones--the-rule-corrected)
- [7. Path shape](#7-path-shape)
- [8. Every archive](#8-every-archive)
- [9. `container-archives.csv`](#9-container-archivescsv)
- [10. The merged view — and what it explains about `file_h.db`](#10-the-merged-view--and-what-it-explains-about-file_hdb)
- [11. Corrections and limits of this document](#11-corrections-and-limits-of-this-document)
- [12. Reproducing the numbers](#12-reproducing-the-numbers)
- [13. Evidence index](#13-evidence-index)
- [14. Open questions — for `GAPS.md`](#14-open-questions--for-gapsmd)
<!-- contents: end -->

> **Older build.** Addresses here are those of the Anno 117 exe with SHA-256 `12C74B5C...`, unless marked *installed*; `tools/Anno117.exe` and its database in this text mean that one too. Since 2026-12-25 `tools/Anno117.exe` in this project is the installed game (`4FCB96B3...`): look the code up again there before you use an address (AGENTS.md, section 7).

> Brought over on 2026-12-25 from `IslandEditor-Old/Old docs/anno117/01-CONTAINER.md`. Older than the engine maps: a lead, to be proven in the exe or the shipped files before it is used.

Game: 117        Topic: data
Status: current
Last verified: 2026-11-09 (mtime)
Supersedes: -        Superseded by: -

Read-only measurement of every `.rda` in
`C:\Program Files (x86)\Steam\steamapps\common\Anno 117 - Pax Romana\maindata`
(2026-11-07). Every number below is a walk of the shipped bytes; the source is named with each
table. Nothing under the install was opened for writing. Scratch files and scripts:
`%TEMP%\opencode\anno117\container\`.

This document extends `README.md` and `FORMAT-SURVEY.md` §2. It does **not** re-derive the shared
V2.2 constants; it measures them on all 42 archives and corrects one claim (the tombstone entry is
not all-zero — see §6).

---

## 0. What was measured, and with what

| pass | tool | scope |
|---|---|---|
| block/entry walk | `%TEMP%\opencode\anno117\container\rda_probe.py` (raw `rb` reads, `struct`) | **42/42 archives**, 24,023 descriptors, 489,576 entries |
| member extraction | `tools\RdaConsole\bin\Release\net10.0\RdaConsole.exe read` (the shipped reader, unmodified) | **247 members**, up to 6 per archive, all 42 archives |
| merged-view check | `merged.py` (same walk + the merge rule of `RdaFileSystem.Merge`) | 42/42, 452,124 distinct paths |
| reader cross-check | `RdaConsole info` (`RdaArchive.Files`) vs the walk | 42/42 archives, counts and byte sums |
| index cross-check | values already published in `FORMAT-SURVEY.md` §3 (`file_h.db` walk) | used only for comparison, not re-derived |

The container is opened `rb` only. No archive was extracted in bulk; the 247 members went to
`%TEMP%\opencode\anno117\container\extract\` (1.88 GB total, largest 1.02 GB) and were deleted after
the comparison.

Format constants cited from the repository reader (not from guesswork):
`src/IslandEditor.Formats/Archive/RdaDirectory.cs:16-44` (magic, `+0x310`, 792-byte header,
32-byte descriptor, 560-byte entry), `RdaBlockFlags.cs:8-12` (`1` compressed, `2` encrypted,
`4` resident, `8` deleted), `RdaStoredBytes.cs:11-22` (XOR stream, then zlib), `RdaKeyStream.cs:14-18`
(the XOR generator).

---

## 0a. The writer (packing) — PROVEN 2026-12-25, *installed* exe

Read in `tools/Anno117.exe` (`4FCB96B3...`) on its own; not taken from Anno 1800. The signature 0x14543f9c8 has three real uses:
0x1403dc59b (reads the list), 0x1481e9012 (reads the header) and 0x1481e1dd1 (**writes** the header). One call puts ONE file into an archive,
as a block of its own at the end.

1. 0x1403de0b0: the archive is empty (0x1403de3ea): 0x1481e1db0 (through 0x1404019a0) writes 0x318 bytes with the signature. Always: go to the end;
   the last 8 bytes there are the place of "next" (0x1403de45e).
2. Flags of the block: bit 22 of the mode gives 2 (XOR), bit 23 gives 1 (packed) (0x1403de3fa, 0x1403de405). Count 1, both list sizes 0x230, next 0
   (0x1403de469 to 0x1403de490).
3. 0x1481e2830 (through 0x140401a30) adds the file: name as "%ls" into 0x104 letters (0x1481e2895), time +0x220 (0x1481e2917); flag 8: nothing more
   (0x1481e28a1); else offset +0x208, stored +0x210, size +0x218. Flags 1 and 2 clear: copied in pieces of 0x10000 (0x1481e29e7). Flag 1: zlib
   (0x140570e00, level 1 at 0x140570e3e), room for n + (n>>12) + (n>>14) + (n>>25) + 13. Flag 2: XOR after it (0x140449910).
4. The list: packed (0x1403de540) and XORed (0x1403de585) by the same flags, then written.
5. The place of the descriptor goes into the old "next" (0x1403de64c), the 0x20 bytes of the descriptor are written (0x1403de6a6), and its own "next"
   becomes the end of the file (0x1403de757).

XOR: the numbers of 0x144f4c270 after the start 0x71C71C71 (0x140449925), one for every two bytes. No code for flag 4 (one piece) was seen in this
writer. When it runs: 0x1403dd4e0 (a stream is closed) calls it at 0x1403dd714 if the mode +0x4c has bit 1 (0x1403dd530) and bit 26 of +0x48 is set
(0x1403dd539) or the name has a "|" (0x1403e2c40, 0x1403e2c61): a file that is saved as "archive|file" is packed into that archive.
UNKNOWN: whether the shipped game ever does that with an `.rda` of maindata.
Counted 2026-12-25: 44 archives, 1,011 blocks with flags 0 and 23,369 with flag 8.

## 0b. The loader of an archive (0x1403dc060) — PROVEN 2026-12-25, *installed* exe

It enters all files of one archive into the index of the game; it unpacks no file. Arguments: the file system (rcx), the name of the archive, a byte
kept with it, a place for a result, the stream of the outer archive (0: open the name), a byte for each file, the size of an inner archive.

1. Opens the name (0x140401870), or takes the given stream (0x1403abaa0) and remembers where in it the inner archive begins (rbp-0x40).
2. Header and signature: 0x1481e8fc0. Then block after block with 0x1481f0b30 until it gives 0; the list of each with 0x1481f19c0.
3. Each entry of 0x230 bytes, also of blocks with flag 8. The record (0x1403dc3ea to 0x1403dc428): offset +0x208 plus the begin of the archive,
   time +0x220, stored +0x210, size +0x218, the byte of the call, and the flags of the block.
4. File system +0x211 not 0: the record goes into the table at +0x68 under the 64-bit FNV-1a of the name, letter by letter in UTF-16
   (0x1403dc475 to 0x1403dc4b2). Else into the one at +0xa8 under the name itself (0x1403fc5d0). Under the lock at +0x140.
5. Archives in archives: when the block has none of the flags 1, 2, 4, 8 (0x1403dc522), the offset is not 0, and the first 0x104 bytes begin with
   the signature (0x1403dc58b, 0x1403dc5a9), the function calls itself for it (0x1403dc72c). Files of an inner archive are called
   "outer|inner" (the 0x7c at 0x1403dc2ea).
6. At the end, only for an outer archive: it is added to the lists at +0xd0, +0xf0, +0x108 and +0x120.
The same name twice in the table at +0x68: 0x1403e4cb0 gives the record that is there (0x1403e4cfe to 0x1403e4d13) and the loader writes over it
(0x1403dc4dd, 0x1403dc4e2): the archive that is loaded last wins.
The other table (+0xa8, 0x1403fc5d0) is a tree of folders: the path is made lower case (0x1403fc690) and split at "/" (0x1403fc6e1, text
0x14543d3b0), each part goes one folder deeper (0x1403fc91c calls itself), and the file is entered in the last folder with find-or-make
(0x1403fc9d6 -> 0x1481d4380) and then written over (0x1403fc9e0, 0x1403fc9e9): here too the last one wins.

## 0b-2. `file_h.db`, field by field — PROVEN 2026-12-25, *installed* exe and the shipped file (148,949,672 bytes)

Walked from the first byte to the tables at its end, nothing left over. It has 6 tags and 8 attributes, and each has its reader:

| part | in the shipped file | reader |
|---|---|---|
| last 24 bytes: 0, number of nodes, place of the tags, of the attributes, 8, -3 | 3,563,055 nodes | 0x1481944a0 (also knows -2 and an older end) |
| `ArchiveMap` | the root | 0x1404639a6, 0x1403e2600 |
| `FileMap` | 454,149 records under a key of 8 bytes | 0x1403dbc00, into the table +0x68 |
| `FileTree` (`PathMap`, `FileMap`) | empty | 0x1403e51e0, into the folder tree +0xa8 |
| `ArchiveFiles` | 44 names, each with one byte, always 0 | 0x1403dbd32, into the list +0xd0 (0x28 bytes each, the byte at +0x20) |
| `LastArchiveFile` | maindata/file_browse_patterns.rda | 0x1403dbd96, into +0x120 |
| `ResidentBuffers` | empty | 0x1403dbde1 |

The key is the 64-bit FNV-1a of the name in UTF-16: all 454,149 agree. A record is read by 0x1403fc020; what is missing counts as 0:

| field | place in memory | records that have it |
|---|---|---|
| `FileName` | read, not kept in the record | 454,149 |
| `Position` | +0, 8 bytes | 431,190 |
| `ModificationTime` | +8, the low 4 bytes (0x1403fc26e) | 430,836 |
| `CompressedSize` | +0xc, 4 bytes (0x1403fc262) | 431,190 |
| `UncompressedSize` | +0x10, 4 bytes (0x1403fc268) | 431,190 |
| `ArchiveFileIndex` | +0x14, 1 byte (0x1403fc25c) | 452,760; the other 1,389 are in archive 0 |
| `Flags` | +0x15, 1 byte (0x1403fc275) | 1 on 343, 8 on 22,958 |
| `ResidentBufferIndex` | asked for (0x1403fc28b) | none |

The lookup 0x1403df980 gives nothing for a record with flag 8 or a size of 0 (0x1403e00b3 to 0x1403e00c3). After reading, each of the 44 archives gets
one stream per thread (0x1403dbf84 to 0x1403dbfff; opened at the first use, 0x1403ddc23). UNKNOWN: who uses the byte beside an archive name.

## 0c. After the loader: from the index to the bytes and on — PROVEN 2026-12-25, *installed* exe

1. **Start** (`CGameClient::InitRDAFileSystem`, 0x140463850): if `maindata/file_h.db` is there (0x140463942), it is read (0x140463965, 0x140463991)
   and gives the archives and the ready tables. If not, an error is logged and the start fails (0x140463b8b). Then `maindata/checksum_h.db`
   (0x140463cdc) and, only if it is there, `maindata/benchmark.rda` with the loader of 0b (0x140463ed5, 0x140463f24). So the shipped archives are
   not walked at the start: their files come from file_h.db.
   So a damaged archive does not stop the start: it is opened at the first use of one of its files (3.). UNKNOWN: what the one who wanted that file does then.
2. **A file is opened** (0x1403dcc60): its size is asked with 0x1403dd800; nothing is read yet. **It is read** (0x1403aaae0 -> 0x1403dcff0 ->
   0x1403ddaf0) when somebody wants bytes.
3. **0x1403ddaf0**: name in the index (0x1403df980)? Then: the handle that this thread has of that archive, opened at its first use (TlsGetValue
   0x1403ddbdd, TlsSetValue 0x1403ddc0d); flag 8: no such file (0x1403ddca6); go to offset + begin of the archive (0x1403ddcea); the caller's memory
   or new one (0x1403ddd05); flag 1: read and unpacked in one step, with XOR if flag 2 (0x1403ddd58); else read (0x1403ddde7), and XOR if flag 2
   (0x1403dde05).
4. **Not in the index**: the name is split at its "|" (0x1403dde59). A file system for this one file is made (0x1403dde6f), the loader of 0b enters
   the outer file into it (0x1403ddeba), the inner name is read from that (0x1403dded5), and it is thrown away (0x1403ddee1).
   0x1403dd800 does the same for the size (0x1403dd8ae to 0x1403dd929). This is the usual use of the loader.
5. **The bytes go to a manager**, which keeps each object once. Texture: 0x142603cb0 makes the 64-bit FNV-1a of the cleaned path (0x142603cfa to
   0x142603d32) and looks in the table at +0x1748 (0x142603d8a). There: one more user, count in steps of 4 at +0x48 (0x142603da6). Not there: a new
   texture object (vtable +0x110, 0x142603dc1). (0x142602b60 in older notes is the address of the older build; in the installed exe it lies inside
   0x142602b20, which gives textures that depend on the size of the picture, list +0x17e0, a new size.)
6. **"Is this file there?"** (0x1403ded60 -> 0x1480ece30) is the last user of the loader: 0x1403defe0 looks in the index (0x1403df028), else splits
   at "|" (0x7c, 0x1403df0b6), loads the outer file (0x1403df1c1) and asks itself for the inner name (0x1403df20d). Six callers, among them the
   texture lookup (0x1426041e2). With this all callers of 0x1403dc060 are known: 0x1403dd800, 0x1403ddaf0, 0x1403defe0, 0x140463850 and itself.
7. **The other managers**, same pattern (hash of the path, table, else make and load):
   - Config: `LoadConfigData` 0x142558600. Lookup in two tables, +0xe0 (0x142558288) and +0xa0 (0x1425582c9); new object 0x1425582f7, entered
     (0x142558345) BEFORE it is loaded (0x1425584da or 0x142558554).
   - Model: lookup at +0x7d8 (0x14259743c to 0x14259759f, the whole name is compared too), new object 0x1425975b3, entered (0x14259764d) before
     0x142597660 -> 0x142598ef0 -> 0x14ae68680, which loads one level of detail with `LoadModelObjectLOD` 0x142599e50. A level that is loaded
     already is not loaded again (0x142599ecc).
   - Which level first (PROVEN, 2026-12-26, read in the exe): 0x14ae68680 takes the model\x27s first and last level (bits 6 to 8 and 9 to 11 of its first word).
     Is byte +0xda6 of the model manager set, it loads ONLY the last, coarsest one (0x14ae686d4 to 0x14ae686de); else all from the first to the last
     (0x14ae6873e to 0x14ae6876d). The constructor sets that byte to 1 (0x142594b3b) and no direct write of 0 was found.
   - Finer ones come when a part changes its level: 0x1424b6290 takes the next finer level that the model has (from the present one down to the wanted one,
     0x1424b6362 to 0x1424b63b6), one at a call, and orders it with 0x142599e50 (0x1424b6428, not waiting). Is it on its way already, the part is put on
     the list of those who wait (0x1424b63e0 to 0x1424b6410). Nothing is ordered while +0xd58 is greater than +0xdac (0x1424b634e): INFERRED,
     the number of jobs under way and its limit; who writes them was not found. Byte +0x1705 is the finest level allowed (0x1424b62fc).
   - 0x14259a290 is only the message for a mesh that could not be read; it calls nothing that loads.
   - Animation: lookup at +0x610 (0x1425296e0 to 0x142529724); found: one more user in the list +0x5b8 (0x142529750); else a new slot
     (0x142529880) and a request (0x14252996d -> 0x142335100). Not looked at: whether it is entered in the table before the request.
   - Config and mesh open their file with 0x1403ab250 (0x1425589df, 0x14259a105): open (0x1403ab32f -> step 2), then read
     (0x1403ab3db -> step 3), then the function that was handed in is called with the bytes.
8. **How the bytes come back.** There is no request object as in Anno 1800 for these four; two functions are handed in, one for the bytes and one for
   "failed". 0x1403ab250 reads at once; 0x1403aadb0 gives the job to the CFileIO thread. It first tries the short way 0x1403e0ef0
   (0x1403aae3b): only for a file in the index, without any flag (0x1403e1007) and without "|" in its name (0x1403e1028). Every other one gets a job
   that runs 0x1403ab250 on that thread (0x1403aaec3, 0x1403ab023 -> 0x1403e9780), so its unpacking runs there too.
   - Texture: `LoadTexture` 0x142392920 -> 0x1423b4050 -> 0x1403aadb0 (0x1423b4288). Round 0x142394320, called at 0x14239278d in 0x1423926f0, a table slot (0x145571098; how often it runs was not traced): takes
     what fits the upload buffer, then 0x1423934f0 (0x1423945a4) makes the texture (slot +0x80, 0x142393735 and 0x142393c66).
   - Mesh: 0x1426b3010 -> reader of the .rdm 0x14497b800 (0x1426b3075) -> 0x144dd7950; 0x14497b8a0 (0x1426b3088) then keeps the bytes under the address of
     the mesh, as it points into them -> 0x1425984c0 (0x1426b30b9) -> 0x1426218b0 (0x142598523): 0x1426229c0,
     0x142622f30 and 0x1426231c0 fill the shared corner and index buffers and the table of levels.
   - Config: 0x1426b3450 -> reader 0x142558e40 (0x1426b34a2) -> ready 0x142558a50 -> 0x14ad9c9d0, which marks it (0x142559980) and asks for the .bfg
     of the same name with LoadConfigData (0x14ad9ca9a). "Failed": 0x1426b33a0 -> 0x142558b90.
   - Animation: 0x142335100 -> 0x14a5b0870 -> 0x142338d20 (0x14a5b08e1) -> 0x14a530470. This is not the reader: it makes a work item (table
     0x14556aa88, or 0x14556aa68 when a fourth value is given) and puts it into the list +0xb0 of the animation manager. Slot +8 of the item
     (0x142348d00 -> 0x14a5b4e30) reads: 0x1422fbf40 -> 0x14497b800, the same .rdm reader as the mesh. See 11.
UNKNOWN: whether an animation is entered in its table (+0x610) before its request (its slot is made before, 0x142529880; no write to the table was seen
up to 0x14252996d). (Who empties the waiting frames into the buffer on the card: answered in point 11, PROVEN 2026-12-26.)
The insides of the readers: .rdm point 10, texture point 14, config point 15.

9. **A ready config asks for the rest itself.** 0x14ada3f00 sets bit 1 or 2 in +0x14; with both, and bit 4 not set, it calls slot +0x18 of the config
   (0x14ada3f5d). 0x142325e00 calls the same slot for a list of children (0x142325e36). The number of a class comes from slot +8.
   - MODEL (2, table 0x145591108) 0x14ab48450: its children (0x14ab48469), the list +0x40 (0x14ab4848c), then its mesh (0x14ab4849d -> 0x1424bdd40 ->
     0x14ab448c0 -> 0x1425971d0, point 7).
   - MATERIAL (10, 0x145591570) 0x1424b1a90 -> 0x142614740 -> 0x14afcca60: over all inputs, 0x30 bytes each; one of type 0x0E still holds a file name
     (0x14afccaa2) and becomes a texture request (0x14afccb2e -> 0x1426045e0 -> 0x1426046fe -> 0x142603cb0).
   - ANIMATION (11, 0x14556d300) 0x1423172e0 -> 0x1425294c0 -> 0x142335100. FILE (1, 0x14556bf18) 0x14232d330: its children, then the next config with
     LoadConfigData (0x14232d358 -> 0x142557d40).
   The same design as in Anno 1800, read here on its own. Slot +0x18 of the other classes was not followed to its files.

---

10. **The .rdm reader, whole** (0x14497b800 -> 0x144dd7950 -> 0x144dd7a30). PROVEN 2026-12-25, installed exe.
   - Head, 0x14 bytes: "RDM", a byte for the byte order (1 = little), 0x14, 0, 4, place of the root. Each is tested, else the reader fails.
   - Every list has its count and the size of one entry in the 8 bytes before it. A place of 8 or less means "none". Of an entry at most the known
     size is copied, so shorter ones of older files are fine.
   - Each record has a field table (type, count, nested table; 16 bytes an entry) that 0x144dd4920 uses only to turn the byte order. Sizes of the
     types: 0x146312f08 (1 1 2 2 4 4 2 4 8 4). 9 = place in the file, 7 = float, 4 and 5 = 32-bit number, 10 = nested record.

   | root | what | field table | read by | list in the object |
   |---|---|---|---|---|
   | +0x00 | export notes (2 places, 16 numbers) | 0x146ceeee0 | 0x144dd43e0 | +0x20 |
   | +0x04 | meshes, 0x5c each | 0x146cee900 | 0x144dd7180 | +0x80 |
   | +0x08 | materials, 0x1c, each a place of a 0x30 record 0x146ceef50 | 0x146cee9b0 | 0x144dd4c30 | +0x98 |
   | +0x0c | skeletons, 0x20; joints 0x54 (0x146cee9f0) | 0x146ceea60 | 0x144dd9650 | +0xb0 |
   | +0x10 | animations, 0x2c; tracks 0x48 in memory, keys 0x20 | 0x146ceead0 | 0x144dd38d0 | +0xc8 |
   | +0x14 | UNKNOWN, 0x40 | 0x146ceeb20 | 0x144dd9c60 | +0xe0 |
   | +0x18 | UNKNOWN, 0xf4 with nested records | 0x146ceed90 | 0x144dd5f80 | +0xf8 |
   | +0x1c | the mesh's own areas for its levels of detail, 4-byte floats | - | copied at 0x144dd8d83 | +0x110 |

   - +0x1c replaces the first entries of `LODAreas` (0x1426231c0, see managers/ANNO117-OPTIMIZATION-MAP.md). Only Anno 117 has it.
   - Skeleton +0x04 is a place of a list with one 32-bit number per joint. Without it (no shipped file has one) 0x144dd9a10 makes the
     numbers itself, a 32-bit hash of each joint's name (multiplied by 0x1000193: FNV-1a). By them an animation finds its joints.
   - After reading, a rotation is negated when it points away from the one before it (0x144dd8eb0 to 0x144dd8f61), so that the way between two
     keys is the short one.
   - **In the shipped files.** Every 20th file, 2,625 of 52,496: all have +0x00, 2,505 meshes, 120 animations, 83 skeletons; none has +0x14 or +0x18.
     **Own areas (+0x1c), all 52,496 files: 13,771 have them**, four numbers in 13,500 of these, one to three in 267, five in 4. In every record the numbers behind the last named field are 0. Skeletons over all
     files: 1,675 files, 61,701 joints; nine skeletons have in +0x04 their own number in the file, 1 or 2, as in Anno 1800; this reader takes it as a place, so as "none".
   - **The own areas (+0x1c) — PROVEN user (2026-12-26):** 0x144dd7a30 copies the floats into the mesh file object's vector at
     +0x110..+0x118 (0x144dd8d83; cleared/copied at 0x144dd8cde..). `rd3d::CModelObject::InitLOD` 0x1426218b0 (trace text
     0x1455a38d8) calls 0x1426231c0 at 0x14262196f for each mesh level object rbx=[model+level*8+8] (0x1426218e9): 0x1426231c0
     copies the five global `LODAreas` ([0x1472e71b0]+0x208[0..4]) into level[0..0x13] (0x1426231e0..0x1426231f6), then overwrites the
     first n = (file+0x118 − file+0x110)/4 entries with the file's own floats from [[level+0x18]+0x110] (0x1426231f8..0x1426232ff).
     Those five floats at mesh-level+0 are then read by the LOD choice 0x1424b60c0 at 0x1424b621c (`xmm3 = [levelObject + min(i-1,4)*4]`,
     levelObject from [model+level*8+8] at 0x1424b6162..0x1424b61b5) and compared with the screen area: they are the per-mesh
     `LODAreas` that override the global ones for the first n levels — [PROVEN].
   - **Six floats at a joint's end — copied by the reader, no user found (2026-12-26):** the file joint record (max 0x54) holds them at
     record +0x24..+0x3B; 0x144dd3a20 copies qword +0x24 → in-memory joint +0x40 (floats 0,1), dword +0x2C → +0x48 (float 2),
     qword +0x30 → +0x4C (floats 3,4), dword +0x38 → +0x54 (float 5) (0x144dd3bb8..0x144dd3bd9; the in-memory joint is 0x58 bytes:
     name std::string +0x00..0x1F, translation +0x20..+0x2B, rotation quat +0x2C..+0x3B, parent int +0x3C, these six floats
     +0x40..+0x57). The skeleton's joint vector (skeleton+0/+8, stride 0x58) is read in only two places found: 0x142529a20 (called
     by InitLOD at 0x142621b6d) builds the GPU skeleton rows from translation +0x20..+0x2B, rotation +0x2C..+0x3B (w negated at
     0x142529d12) and parent +0x3C (0x142529cc0..0x142529d45) into A+0x818, and 0x144984980 only counts the joints (it reads
     [rdm+0xb0]/[rdm+0xb8] and the skeleton begin/end, returns the count). No code in the installed exe was found to read joint
     +0x40..+0x57 — [NOT FOUND: no consumer]. The six floats can be left unread for rendering/skinning.
   - `rust/files/src/rdm.rs` reads meshes, materials, skeletons and animations. It leaves out: the export notes, the six floats at the
     end of a joint (+0x24 to +0x38, filled in most; no user found) and the list +0x1c (use proven above: per-mesh LODAreas override).
11. **An animation, from its file to the frames for the card** (0x1422fbf40). PROVEN 2026-12-25, installed exe.
   - The file is read like a mesh; its first animation counts (0x1422fbfdd), length in milliseconds at +0x18.
   - **The keys of the file are not played.** 0x144984ce0 takes every track every 100 ms x 2^k. The number of frames is
     (length + step - 1) / step + 1 (0x1422fc030). Between two keys rotation and position go in a straight line and the rotation is made
     1 long again (0x14497bf70). The last frame lies behind the end and is set so that the line passes the last key in time (0x144984ea0).
   - k is the smaller of a limit and a number that 0x1451e49ac makes of length / 100 x 0.5 (0x1422fbfe4; what that function is was
     NOT READ). At loading the limit is 0 (0x14a5b4eab): 100 ms. 0x142346780 makes the frames again with the limit kept at manager +0x588;
     who asks for that is NOT TRACED.
   - One frame of one joint is 16 bytes. 0x144dd3fb0 stores a rotation as its three smaller parts, 20 bits each (scale 524287, 0x1463246e4), with
     the number of the largest.
   - 0x1422fc320 -> 0x14a3e1f00 (rcx = S = animation manager A [0x1472e71f0] + 0xF0; its init/constructor is 14a3e18b0 called with
     `lea rcx,[A+0F0h]` from 0x14ac95780 at 0x14ac957b9) finds a place in the shared bone buffer allocator at S+0x58 = A+0x148 (at least 8
     entries, 0x1422fa710; if full it grows by 0x1422faf60, which makes a new GPU buffer through [0x1472e71f8] slot +0xF0 and copies the
     old contents through the context slot +0x148). It appends the 16-byte frames of every track (the vector from 0x144984ce0, elements of
     0x18 bytes = one `std::vector` of 16-byte frames each; track count = (end-begin)/0x18) to the staging vector at **S+0x5d0 = A+0x6C0**
     with 0x142338a30, and pushes one 16-byte record to **S+0x5e8 = A+0x6D8**: `{u64 firstFrameIndex (elements in S+0x5d0 before these
     frames); u32 destOffsetInFrames (low dword from 0x1422fa710, the slot in the bone buffer); u32 frameCount (framesPerTrack × tracks)}`
     (record built at 0x14a3e2015..0x14a3e20e0; the push address is obfuscated as 0x8B4CFD47 xor [0x1553e647c] = 0x5E8).
   - **Who empties it (PROVEN 2026-12-26, installed exe):** the end of every frame. 0x1422cb690 (`rd3d::CRenderInterface::EndFrame`,
     its trace name at 0x1455675f8) calls 0x1425d7990 at 0x1422cbceb; 0x1425d7990 does per-view end work and at 0x1425d7d97 tail-jumps to
     **0x14252b3c0**. With rdi = A = [0x1472e71f0], 0x14252b3c0:
     - takes the submission context from TLS gs:[58h] → [TEB+0x180] → +0x10 (zero skips); finds the current view's entry by
       0x142526f10 (id from [[0x14746F610]+0x3DC8]→[0] matched against [A+0x98]+i×0x248); -1 skips;
     - first also uploads pending skeleton rows: if [A+0x818] != [A+0x820], context slot +0x138(ctx, [A+0x800], offset
       [A+0x810]<<4, src [A+0x818], size (end−begin)&~0xF, 1) and then end = begin, [A+0x810] = [A+0x80C] (0x14252b43e..0x14252b4bb);
     - then loops the records `r` in [A+0x6D8]..[A+0x6E0] (stride 0x10): `rdx = [A+0x140]` (the cKeyFrames GPU resource, made once 16 MB
       in S's init at 0x14a3e1aff/0x14a3e1b01 with [S+0x50] = A+0x140), `r8d = r.destOffset * 16`, `r9 = [A+0x6C0] + r.firstFrameIndex*16`,
       size `ecx = r.frameCount * 16`, stack [rsp+20] = size, [rsp+28] = 1, and calls context slot **+0x138**
       (0x14252b4f0..0x14252b52f: `ctx->UploadSubresource(cKeyFrames, destOffsetBytes, srcPtr, sizeBytes, 1)`);
     - after the loop sets [A+0x6E0] = [A+0x6D8] (records emptied) and [A+0x6C8] = [A+0x6C0] (staging frames emptied) at
       0x14252b534..0x14252b55b; the rest of 0x14252b3c0 updates the view entry 0x142526fe0, the list A+0x80..A+0x88
       (0x1425271a0) and asks 0x142527530 / posts work 0x140420f40.
     So every picture the frames produced since the last EndFrame are copied from the CPU staging vector A+0x6C0 into cKeyFrames
     [A+0x140] at the slot offsets kept in the records A+0x6D8, and both vectors are reset to empty. The same context slot +0x138 is
     used in 0x142529320 to upload the blend commands A+0x890 and sampling commands A+0x860.
   - `rust/files/src/clip.rs` makes the same frames (`resampled`).
   **An animation that is not shipped stays away: the game looks nowhere else.** PROVEN 2026-12-26, installed exe, followed in the disassembly.
   The name of the .cfg (+0x18 of its entry) changes only here: `.fbx` becomes `.rdm` (0x14231731d to 0x1423173d5), large letters small, `\` to `/`
   (0x142529580, 0x1425295af), and what stands in a list of single letters at its start is cut off (0x142529627). The request 0x142335100 hands two
   functions to 0x1403aadb0 (0x1423352f2): bytes 0x14a5b0870, failed 0x14a5ac2f0. Failed makes a work item (table 0x14556aaa8, 0x142338c89), whose slot +8
   (0x142348de0) only sets the bit 0x80000000 at +0x1c of the entry (0x142348e49); a file that cannot be read gets the same bit (0x1422fc2ba). No second
   name, no other folder. INFERRED: that the reader of the .cfg leaves the text of the name as it is.
   DATA: 308 uses in sequences name 153 files that are not found (`anno_research both lacks`), among them the four of flamingo_orange, _white and _black
   (`library/wildlife/flamingo/anim`; the files lie in `library/wildlife/birds/flamingo/anim`), those of grey_crowned_crane (`data/graphics/units/wildlife/stork`)
   and some of the tin mine workers, whose files exist nowhere. These stand still in the game too, as long as no other sequence plays.
12. **The listings of the file browser** (new in Anno 117; the texts are not in Anno1800.exe). PROVEN 2026-12-25, installed exe and files.
   - At the start, after file_h.db, 0x1403ffd10 reads `data/base/config/file_browser_patterns.xml` (0x140463ac1): `BrowsePattern` with `Pattern`
     and `SearchSubDirs`. For each, 0x1403e0580 reads `filebrowsercache/<number>.dat` (0x140463b03), a small FileDB with the tag `BrowseFiles`:
     the finished answer to "which files fit this pattern".
   - The number is the 64-bit FNV-1a of the pattern in UTF-16, one round for each letter, and one more round with SearchSubDirs as 0 or 1
     (0x1403e05c3 to 0x1403e0602), written in decimal.
   - Checked: 458 patterns, each has its file. 463 files are shipped; five fit no pattern: 3488701205255291715, 3343980856308156178,
     5881155054240692267, 10442028869530398327, 12437833979881229008.
13. **`data/base/config/game/vanilla.txt` is not read by this build.** 0x1403e11f0 would hide the files of the DLCs that it lists. Its only call
   (0x140463b84) needs the switch +0x18a of the file system, which is set to 0 five instructions before (0x140463b59). PROVEN 2026-12-25.
   The texts `READ (R)`, `READ (L)`, `WRITE (R)`, `WRITE (L)` are lines of a log: 0x1403dcff0 writes one for a file from the archives when the switch
   +0x189 is on (0x1403dd065); who sets that is NOT TRACED. INFERRED: R = from an archive (.rda), L = loose on the disk.
14. **From the bytes of a texture to the texture.** PROVEN 2026-12-25, installed exe. 0x142393920 keeps bytes and size in +0x18 and +0x38 and calls
   0x142473b30, then 0x1423934f0.
   - 0x142473b30: do the bytes begin with "DDS " (0x142473b8a)? Then 0x14229db00 (its code is at 0x14a1c2040) reads the head: 0x80 bytes, at least
     as many must be there, and 0x14 more if it says "DX10" (0x14a1c20ac). From that comes the kind: 1D, 2D or 3D, a list of them, a cube (0x14a1c2109
     to 0x14a1c217f). What follows the head is the picture; nothing is copied.
   - Width, height, depth and the number of steps are made smaller by the steps that were left out when reading (+0xa8, 0x142473c17 to
     0x142473c71), and are at least 1. The format goes through the table 0x145591710 (0x142473caa).
   - Not "DDS ": 0x14225a300 unpacks it, a reader for ordinary pictures (its texts name `RGBA`, `#?RADIANCE`, `#?RGBE`). Depth and list are 1 then.
   - Both ways end in slot +0x78 of the texture (0x142473ce6, 0x142473e40). A compressed texture whose sides are no multiple of 4 is reported
     (`Compressed texture '{}' must be multiple of 4`, 0x142473f70).
   - 0x1423934f0 is part of `rd3d::CTextureManagerFS::Initialize` (TextureManagerFS.cpp, by its own texts). For a texture that is there already it
     reports `Reloading texture for upgrade failed: {}` if the new bytes are missing; else it calls slot +0x80 (0x142393735).
15. **A config.** 0x142558e40 reads the file (0x142558ec9), takes the main reader 0x1424d4c90 (0x14255967c), and each child gets the class of its
   `ConfigType`. The classes of both games were listed with `anno_research schema`; what differs, by name (a tag that a class takes in another
   way is not in such a list):

   | class | reader in 117 | reader in 1800 | only in 117 | only in 1800 |
   |---|---|---|---|---|
   | main | 0x1424d4c90 | 0x141cc5e30 | Density, UseAltWaterHeight | - |
   | MODEL | 0x1424be5c0 | 0x141cb04b0 | PresetName, EntitiesFileName, IsBoneLinkAnchor, DeformToTerrainHeight, AABBMin, AABBMax, Colors (Count, Color%d.r .g .b) | - |
   | ANIMATION | 0x14a467500 | 0x141c8ba80 | PresetName | - |
   | PARTICLE | 0x1424c7070 | 0x141cb6070 | VolumeBlended, VolumeBlendOpaquePass, BypassExposure, EmissiveIntensity, SubImageSize, GpuParticleParams, WorstLoDDensity, WorstLoDDistance, DistanceScale(Start, End)(Distance, Scale) | AdaptTerrainHeight, DarkenAtNight, UseVeryHighDepthBias |
   | LIGHT | 0x1423311c0 | 0x141ca2c40 | Width, Height, AnimateOffset, AnimateSpeed, NoFog, DoubleSided | AdaptTerrainHeight |
   | DECAL | 0x14232afa0 | 0x141c9f530 | GenerateGrassOnDecal | - |
   | CLOTH | 0x14231d090 | 0x141c931b0 | DamageTearingEnabled | AdaptTerrainHeight |
   | FILE | 0x14232d3b0 | 0x141ca1540 | DeformToTerrainHeight | AdaptTerrainHeight |
   | collision | 0x14231e740 | 0x141c949a0 | - | AdaptTerrainHeight |

   MATERIAL is 0x14ab326b0 (Name, ShaderID, ShaderIndex, VertexFormat, NumBonesPerVertex) in 117 and 0x141ca8e70, the same names, in 1800; its inputs
   come from the shader. The number of a class differs between the games (MATERIAL is 10 here, 12 in Anno 1800): never use one for the other.
   NOT COMPARED: the classes for conditions and transforms.

## 1. The layout, proven by a byte budget that closes exactly

A V2.2 archive is not "header, then blocks". It is an interleaved layout:

```
+0x000  792-byte header                     (u64 at +0x310 = offset of the first descriptor)
+0x318  member bytes of block 0             (pos of its entries; may start with zero padding)
        directory of block 0                (entryCount * 560 bytes, ends where descriptor 0 starts)
        descriptor of block 0               (32 bytes: flags, entryCount, comp, uncomp, next)
        member bytes of block 1
        directory of block 1
        descriptor of block 1
        ...
        descriptor of block N-1  ->  next == file size
```

So the descriptor's `compressedSize` describes the **directory** that sits immediately before it,
and an entry's `+520` position points at member bytes that sit **before that directory**, in the
gap left by the previous descriptor. The descriptor chain is strictly forward (`next > off` on
24,023/24,023 blocks), so the chain order *is* the physical order.

The layout model is complete: it accounts for every byte of all 42 files.

| component | bytes | source |
|---|---:|---|
| member bytes (sum of live entries' `+528`) | 199,785,315,023 | entry walk, 466,329 live entries |
| member padding (region length − member bytes) | 310,971,735 | `dir_start − region_start − Σcomp`, all blocks |
| directories (`entryCount × 560`) | 274,162,560 | 24,023 descriptors, `uncomp == count×560` on 24,023/24,023 |
| descriptors (`32 × 24,023`) | 768,736 | 24,023 |
| headers (`792 × 42`) | 33,264 | 42 |
| **sum** | **200,371,251,318** | |
| **sum of the 42 file sizes** | **200,371,251,318** | `Get-ChildItem` / `os.path.getsize` |
| **delta** | **0** | |

The same identity holds **per archive**: `per_archive_budget.py` reports
`per-archive byte budget mismatches: none (42/42 exact)`. A wrong stride (560), descriptor size (32),
header size (792) or field offset would leave a non-zero delta on at least one archive.

Member padding is not one rule: 269,246/466,328 member starts are 2048-aligned, but the gap takes
2,048 distinct values (most common: 0 ×110,771, 1920 ×28,406, 128 ×20,832, 508 ×11,582, 1848 ×10,247).
Total padding is 0.155 % of the archives. **No single alignment rule is claimed** (see GAPS).

---

## 1a. Member records — independent re-derivation (2026-11-09)

Each 32-byte descriptor is preceded by its own name table: `tableStart = descriptorOffset − count × 560`.

**560-byte member record**

| offset | type | meaning | evidence |
|---|---|---|---|
| `+0x000` | UTF-16LE, NUL-terminated, zero padded to `+0x208` | member path, e.g. `data/base/config/console/achievements/achievements.xml` | decoded in `config.rda`; every record parses |
| `+0x208` | u64 | member offset in the archive | ascending across every archive; `offset + stored <= tableStart` on **489,576/489,576** |
| `+0x210` | u64 | stored size | `stored > unpacked` on **0** records |
| `+0x218` | u64 | unpacked size | equal to stored on every record in this build |
| `+0x220` | u64 | **last-write timestamp**, Unix seconds UTC | 466,328 non-zero values, range 2015-02-24 … 2026-10-19, 8,261 distinct; the 23,247 zero values are exactly the tombstones |

**Population result**

| measure | value |
|---|---|
| archives | 42 |
| descriptors | 24,023 |
| member records | **489,576** |
| — `flags = 0` | 466,329 |
| — `flags = 8` | 23,247 (every one has offset/size/unpacked = 0 → **tombstone**) |
| records with real data | **466,328** — exactly the number already audited in this project |
| ordering violations (zero-offset records excluded) | **0** |
| members past their table start | **0** |
| empty paths | **0** |

The single difference from the audited 466,328 is fully accounted for: `dlc01_provinces.rda`,
descriptor at `0x5771c6d0`, entry 5518, path
`…/roman_dlc01_island_medium_01/activemapimage.png` — a real path with offset/size zeroed, i.e. a
placeholder entry, not a member. So `466,328 members + 1 placeholder + 23,247 tombstones = 489,576`
records, with nothing unexplained.

Extension histogram (top): `.dds` 134,564 · `.wem` 91,564 · `.rdm` 65,543 · `.ctt` 51,153 ·
`.fxo` 34,619 · `.tmc` 34,207 · `.bfg` 23,349 · `.cfg` 23,324.

**The `+0x220` word is a timestamp, not a hash.** Tested against eight hash families over 194
records — CRC32 (utf-8, lower-case, utf-16le), FNV-1a 32, FNV-1 32, djb2, sdbm — **0/194 matches for
every one**. Interpreted as Unix seconds the values decode to plausible build times
(`0x6a3ac0e3` = 2026-06-23T17:22:43Z, `0x6ad356c2` = 2026-10-17T11:06:42Z), and across the whole
population: 466,328 non-zero values spanning 2015-02-24 … 2026-10-19 with 8,261 distinct values,
while the 23,247 zero values are exactly the tombstone set. A per-path hash would have produced
~466k distinct values; it produces 8,261, and zero coincide with any tested hash.

**Binary agreement.** `rda_read_descriptor` reads the 32-byte descriptor into `+0x3C0` and takes the
next position from `+0x3D8`; those are exactly `flags`, `count`, `sizeA`, `sizeB`, `next` in the order
the data shows. Its bounds are `count <= 0x989680` and both sizes `<= 0xFFFFFFFF`; the shipped data
never exceeds them (max `count` 52,875, max size 29,610,000), so exe and data agree on every record.

Reproduce: `python -I tools\annore\rda_bounds_check.py` (descriptor bounds),
`tools\annore\rda_members_flags.py` (flags split and ordering),
`tools\annore\rda_members_full.py` (bounds and extension histogram).

## 1b. Nested `.a7m` bundles — SOLVED 2026-11-09

The 173 `.a7m` island bundles are members of the provinces archives and are RDA containers with one
difference that first made them look unparseable: **their directory is zlib-compressed.**

### Rule

| element | outer archives | inside `.a7m` |
|---|---|---|
| descriptor `flags` | `0` or `8` | **`1`** |
| name table | `descriptor − count × 560`, raw | `descriptor − sizeA`, **zlib-deflated** (`78 01`) |
| `sizeA` / `sizeB` | equal, `= count × 560` | **compressed / uncompressed** length of the table |
| member data | `stored == unpacked` (verbatim) | `stored < unpacked`, **zlib-deflated** |

So: if `flags & 1`, read `sizeA` bytes immediately before the descriptor and `zlib.decompress` them to
`sizeB` bytes; the result is `count × 560` bytes of ordinary member records. A member whose
`stored != unpacked` is itself zlib-deflated.

### Verification (population, not a sample)

| check | result |
|---|---|
| bundles found in the 42 archives | **173** |
| parsed cleanly with the rule | **173/173** |
| parse failures | **0** |
| decompressed table length == `sizeB` | 173/173 |
| member-name set | `['gamedata.data', 'rd3d.data']` in **173/173** bundles |
| member payloads decompressed and size-checked | 12/12 exact |

Worked example, `dlc01_provinces.rda` → `…/roman_dlc_01_island_small_01.a7m` (member offset
`0x54f60e08`, size 1,533,431):

```
desc0 @0x7e42b  flags=1 count=1 sizeA=43 sizeB=560 next=0x1765d7
   43 bytes ending at 0x7e42b begin "78 01" -> 560 bytes -> "gamedata.data"
   record: offset 0x318  stored 0x7e0e8  unpacked 0x15e500
   member at 0x318 begins "78 01" -> 1,434,880 bytes = unpacked  ✔
desc1 @0x1765d7 flags=1 count=1 sizeA=42 sizeB=560 next=0x1765f7
   -> "rd3d.data", offset 0x7e44b, stored 0xf8162, unpacked 0x35b0a8, decompress exact ✔
```

This confirms by measurement what the project already asserted: every `.a7m` carries exactly
`gamedata.data` and `rd3d.data` — 173/173, not assumed.

Inside `gamedata.data` (decompressed, `dlc01_provinces` → `roman_dlc_01_island_small_01.a7m`):
`04 00 00 00 | 01 80 00 00 | 09 00 00 00 | …` then UTF-16 keys beginning `amb_default_…`. That is a
**packed FileDB-style stream**, not XML; its field decoding is a separate task and is *not* claimed
here — recorded only so the next step starts from the right bytes.

Reproduce: `python -I tools\annore\rda_a7m_parse.py`.

---

## 1c. `gamedata.data` — FileDB v4 stream, PARTIALLY decoded

Decompressed from `dlc01_provinces` → `roman_dlc_01_island_small_01.a7m` → `gamedata.data`
(1,434,880 bytes). This is the layer that holds island fields, and it is **not** the layout documented
for the 1800 FileDB: the 1800 rule is `{u32 size, u16 id, u16 0}` with 8-byte records, which does not
fit these bytes.

**What is proven** (three consecutive records parse exactly, payload ends where the next record
begins):

| offset | bytes | reading |
|---|---|---|
| `0x00` | `04 00 00 00` | version word `4` |
| `0x04` | `01 80 00 00 09 00 00 00` | id `0x8001`, value `9` (root with 9 children, by analogy with the 1800 doc) |
| `0x20` | `1c 00 00 00 … 02 80 00 00` + 28 bytes | `len=28`, id `0x8002`, payload `amb_default_01` (UTF-16) |
| `0x48` | `10 00 00 00 … 03 80 00 00` + 16 bytes | `len=16`, id `0x8003`, payload `00…00 01 00 00 00 01 00 00` (binary struct) |
| `0x60` | `19 00 00 00 … 04 80 00 00` + 25 bytes | `len=25`, id `0x8004`, payload `ls_heartlands_01_volcanic` (ASCII) |

Record shape: **`u32 length; u32 id; payload[length]`**, payload padded up to a 4-byte boundary
(25 → 28 bytes; 28 and 16 need no padding). `length == 0` is a 4-byte end-of-level marker.

Observed ids: `0x8001` (root/count), `0x8002` UTF-16 string, `0x8003` 16-byte binary blob,
`0x8004` ASCII string, `0x8005`/`0x8006`/`0x8007` small scalar values (`0x100`, `0x8005`, …).

**Where it breaks.** A full walk with that rule advances 1,044 records (87 tag ids ≤ `0x100`, 148
attributes, 809 terminators) and **desynchronises at `0x1574b0`** with an impossible length, leaving
28,752 bytes unread at the end of the member. Those trailing bytes are probably a footer/index — the
1800 document describes a 24-byte footer with sentinel `0xFFFFFFFD` — but that has **not** been
verified here.

So: the record encoding is established for the head of the stream and for every attribute type seen so
far; the terminator/footer interaction and the tail are open. Nothing beyond the five records above is
claimed.



## 2. The 792-byte header, verified on all 42

> **The two owning functions (Anno 117, found 2026-11-09):**
> `0x1482fcdd0` **`rda_header_read`** — `(*(*arg1 + 0x18))(arg2, &arg1[0x13], 0x318) == 0x318`, then
> `memcmp(&arg1[0x13], "Resource File V2.2", 0x12)` requiring a true length of exactly `0x12`; on
> success `arg1[0x7d] = arg1[0x75]`, else returns 0.
> `0x1482f9560` **`rda_header_write`** — zeroes `0x318` at `arg1[0x13]`, copies the magic, writes
> `0x318` bytes, records `arg1[0x7c] = tell() - 8`.
> Both names are written into `Anno117.exe.bndb`; evidence and the reference scan are in
> `RE-NAMES.md` (`RE-NAMES.md`, not in this project).

> **Independent re-verification 2026-11-09** (raw Python `struct.unpack_from`, no project code):
> 42 archives, magic at `+0x00` 42/42, gap `[0x13,0x310)` all zero 42/42, u64 at `+0x310`
> in `[0x318, size)` 42/42. Same numbers as recorded below — the table is reproduced, not
> transcribed. Binary side: the same 19 bytes exist in `Anno117.exe` at `0x1454a0f58`, now named
> `rda_magic_v22` in the database.

| check | result | source |
|---|---|---|
| first 19 bytes == `Resource File V2.2` | **42/42** | header `+0x00` |
| first 24 bytes identical in all 42 files | **1 distinct value** | `52 65 73 6f 75 72 63 65 20 46 69 6c 65 20 56 32 2e 32 00 00 00 00 00` |
| bytes `0x13..0x30F` are zero | **42/42** | `not any(hdr[19:784])` |
| u64 at `+0x310` is a valid descriptor offset (`792 ≤ x < size`) | **42/42** | header `+0x310` |
| descriptor at `792` when the archive has one there | **8/42** | see below |

Raw header, `config.rda` (`hdr.py`):

```
bytes 0x00..0x1F: 52 65 73 6f 75 72 63 65 20 46 69 6c 65 20 56 32 2e 32 00 00 ...
                 "R e s o u r c e   F i l e   V 2 . 2" NUL
bytes 0x13..0x30F all zero: True
u64 at 0x310    : 170847816
file size       : 170847848        (descriptor 170847816 + 32 = EOF)
```

**Why 792 is proven, not assumed.** Three independent facts:

1. In 8 archives the first descriptor sits **exactly at 792**, so the header cannot be longer:
   `graphics_ui`, `zz_patchfiles_150`, `_151`, `_152`, `_160`, `_161`, `_210`, `_300`
   (`first_descriptor == 792`).
2. In the other 34 the header's `+0x310` points at a later descriptor and the bytes from 792 to the
   lowest member position are **zero padding** in every archive where that range contains no
   descriptor (e.g. `de_de0` 792→2048, 1,256 zero bytes; `config.rda` 792→808, 16 zero bytes).
3. The reader constant is `0x318` (`RdaDirectory.cs:20`, `Rda_ReadHeader 0x140076d80` cited there).

Lowest live member position per archive, and whether `792..min(pos)` is zero (`minpos.py`):

| pad bytes | archives |
|---:|---|
| 0 | `cdlc01_graphics`, `cdlc03_graphics`, `dlc03_graphics_01`, `dlc03_graphics_02`, `dlc03_provinces_01`, `dlc03_provinces_02`, `file_browse_patterns` |
| 8 | `script` |
| 16 | `config`, `dlc01_provinces`, `infotips`, `ui`, `zz_patchfiles_200` |
| 40 | `dlc02_graphics` |
| 96 | `zz_patchfiles_150`, `zz_patchfiles_160`, `zz_patchfiles_161` |
| 104 | `zz_patchfiles_210` |
| 224 | `zz_patchfiles_151` |
| 320 | `zz_patchfiles_152` |
| 528 | `dlc01_graphics` |
| 560 | `cdlc02_graphics` |
| 1,256 (first member at 2048) | 18 archives: `de_de0`, `en_us0`, `fr_fr0`, `graphics_celtic`, `graphics_engine`, `graphics_library`, `graphics_misc`, `graphics_portrait`, `graphics_roman`, `graphics_roman_celtic`, `graphics_skins`, `provinces_celtic`, `provinces_roman`, `shaders`, `shared_configs`, `sound`, `video`, `zh_cn0` |
| not zero, because descriptors occupy the range | `graphics_ui` (first member at 2048) and `zz_patchfiles_150/151/152/160/161/210/300` |

`graphics_ui` is the only archive whose first descriptor is 792 **and** whose first member is at
2048: its descriptor chain starts at 792, so the 792…2048 range holds descriptors, not padding
(it has 6 zero-entry blocks, §3).

---

## 3. Block descriptors — 32 bytes, chain, flags

`{u32 flags, u32 entryCount, u64 compressedSize, u64 uncompressedSize, u64 next}`
(`RdaDirectory.cs:22-29`), read at the offset the previous descriptor's `next` gives, starting from
the header's `+0x310`.

| check | result |
|---|---|
| `uncompressedSize == entryCount × 560` | **24,023/24,023** blocks |
| `next > off` (chain strictly forward) | **24,023/24,023** |
| last `next` == file size | **42/42** archives |
| `flags` values seen | `0` ×776, `8` ×23,247 — **nothing else** |
| blocks with `entryCount == 0` | **446** (`compressedSize == uncompressedSize == 0`) |
| tombstone blocks (`flags & 8`) | 23,247, every one `entryCount == 1`, `compressedSize == 560` |

Consequences:

- **No block in the shipped build uses `1` (compressed), `2` (encrypted) or `4` (memory-resident).**
  This is an absence claim over the full population: 24,023 descriptors in 42 archives were read and
  their 32-bit flag field tested. It is not "not found in a sample".
- 446 descriptors carry no entries. They are 32-byte slots whose `next` usually advances by exactly
  32 (e.g. `zz_patchfiles_151` has 56 of them, eight consecutive at 792…984). Their purpose is
  UNKNOWN (reserved for later patch inserts is INFERRED); they hold no data and are not a defect.

---

## 4. Directory entries — 560 bytes, and the offsets actually used

### 4.1 The record

```
+0x000 .. +0x207   path, UTF-16LE, NUL-terminated, rest of the 520 bytes zero   (520 B)
+0x208 (+520)      position  (u64)  offset of the member's stored bytes in this file
+0x210 (+528)      compressed size   (u64)
+0x218 (+536)      uncompressed size (u64)
+0x220 (+544)      modification time (u64, plausible Unix seconds — see §4.4)
+0x228 (+552)      reserved, zero in every shipped entry (8 B)
                   total 560
```

`+552..+559` is **not** used by `RdaDirectory.ReadEntry` (`RdaDirectory.cs:133-150` reads only
`+0..+519` and four u64 at 520/528/536/544). Measured: it is zero in **489,576/489,576** entries
(`tail8.py`). Whether it is a reserved field or a fifth field that is always zero is UNKNOWN.

### 4.2 Proof that the stride is 560 and the path field is 520

- Every block's directory payload length is exactly `entryCount × 560` — **24,023/24,023**
  (`usize_ok`). A different stride would break this on some block.
- All **489,576** entries were parsed at that stride; **0** failed the path test
  (`probe.json` `entry_bad_n` = 2, both unrelated to the path — §4.3). The path test is:
  a NUL terminator exists inside the 520-byte field, it is 2-byte aligned, and every byte from the
  terminator to `+519` is zero.
- Raw record, `config.rda` block@170847816 entry 0 (`entry_proof.py`):

```
path field  [0x000..0x208)  first 16 B: 64 00 61 00 74 00 61 00 2f 00 62 00 61 00 73 00   "data/bas"
path UTF-16LE ends at 0x06c (108), bytes 0x06c..0x207 zero: True
+520 (0x208) = 808
+528 (0x210) = 145
+536 (0x218) = 145
+544 (0x220) = 1782235363
raw +520..+559: 28 03 00 00 00 00 00 00 | 91 00 00 00 00 00 00 00 | 91 00 00 00 00 00 00 00 |
                e3 c0 3a 6a 00 00 00 00 | 00 00 00 00 00 00 00 00
                = 808, 145, 145, 1782235363, 0
```

### 4.3 Proof that `+520` is the member offset and `+528` its stored length

The structural invariant is: for each block, every live entry's `[position, position+stored)` lies
inside the block's member region `[previous descriptor end, this directory start)` and the positions
are strictly ascending in directory order.

- Checked on **all 466,329 live entries**. Failures: **1 entry** (2 check records) — a single
  **zero-length** entry (`dlc01_provinces.rda`, `.../activemapimage.png`, `position = 0`,
  `stored = 0`, `plain = 0`, mtime 1782237658). That entry has no bytes, so `0` is a legal position
  and `RdaConsole read` returns a 0-byte file for it. With that entry excluded:
  **466,328/466,328** inside-region and ascending.
- `position + stored ≤ file size` for **466,329/466,329** (`pos_oob` = 0).
- Byte-level confirmation on the 247 extracted members (§5).

### 4.4 Field verification on 247 entries across all 42 archives

Six entries per archive (first, 20 %, 40 %, 60 %, 80 %, last), chosen only if the path is the **last**
occurrence of that path in the whole build so that `RdaConsole read` resolves to the same archive.
247 sampled: 41 archives contributed 6 each and `infotips.rda` 1 (it holds exactly one entry). All
42 archives covered.

| archive | path (tail) | path NUL at | +520 | +528 | +536 | +544 | extracted | bytes equal |
|---|---|---:|---:|---:|---:|---:|---:|---|
| `cdlc01_graphics.rda` | `…/modules_straight/ground_01x01.bfg` | 232 | 792 | 600 | 600 | 1767798795 | 600 | yes |
| `cdlc02_graphics.rda` | `…/effects/animals/firefly_swarm_01.bfg` | 130 | 1,352 | 192 | 192 | 1779887038 | 192 | yes |
| `cdlc03_graphics.rda` | `…/mykonos_wall/mud_brick_wall_05.bfg` | 152 | 792 | 600 | 600 | 1787829218 | 600 | yes |
| `config.rda` | `…/console/achievements/achievements.xml` | 108 | 808 | 145 | 145 | 1782235363 | 145 | yes |
| `de_de0.rda` | `…/windows/de_de/1648518890.bnk` | 118 | 2,048 | 17,800,309 | 17,800,309 | 1791305602 | 17,800,309 | yes |
| `dlc01_graphics.rda` | `…/impact/impact_ground_big_01.bfg` | 134 | 1,320 | 4,976 | 4,976 | 1771408520 | 4,976 | yes |
| `dlc01_provinces.rda` | `…/dlc01_island_continental_01/activemapimage.png` | 272 | 808 | 2,265,737 | 2,265,737 | 1783684701 | 2,265,737 | yes |
| `dlc02_graphics.rda` | `…/confetti_petals_hippodrome_01.bfg` | 156 | 832 | 256 | 256 | 1782237772 | 256 | yes |
| `dlc03_graphics_01.rda` | `…/lighthouse_egypt_01.bfg` | 160 | 792 | 1,848 | 1,848 | 1789395948 | 1,848 | yes |
| `dlc03_graphics_02.rda` | `…/pbr_lighthouse_egypt_01_lod4_diff_0.dds` | 212 | 792 | 22,020 | 22,020 | 1789395948 | 22,020 | yes |

`+536` equals `+528` on every shipped entry (§5), so this table cannot prove **which** of the two is
"compressed" and which is "uncompressed". The assignment comes from the reader
(`RdaDirectory.cs:140-147`) and from the 1800 container, which is the same struct — that part is
**INFERRED from the reader, not distinguished by the data**.

**Modification time.** Across the 466,329 live entries `+544` spans
`1,424,772,280 … 1,792,399,084` = `2015-02-24T10:04:40Z … 2026-10-19T08:38:04Z`, all integers, none
negative, none zero. That is consistent with Unix seconds and is the only evidence available; no
independent source in the install states the epoch, so "Unix seconds" is **INFERRED**.

---

## 5. Compression, encryption, resident content: there is none in this build

> **Scope (corrected 2026-11-09).** This holds for the **42 outer archives**. It does **not** hold
> inside `.a7m` island bundles, where the directory blocks carry `flags = 1` and are zlib-deflated,
> and their members are zlib-deflated as well (`stored < unpacked`). See §1b — 173/173 bundles
> verified. The tables below count only the outer archives, so `flags = 1` reads 0 here for that
> population only.

### 5.1 Block flags (all 24,023 descriptors)

| flags | blocks | meaning (`RdaBlockFlags.cs:8-12`) |
|---:|---:|---|
| `0` | 776 | none |
| `8` | 23,247 | deleted (tombstone) |
| `1` | 0 | compressed |
| `2` | 0 | encrypted (XOR) |
| `4` | 0 | memory-resident |
| any other | 0 | — |

So the directory blocks are stored raw, and because `RdaMemberReader.Read` decodes a member with the
**block's** flags (`RdaMemberReader.cs:42`), no member in the shipped build is zlib-deflated or
XOR-masked.

### 5.2 Per-entry `+528` vs `+536`

**466,329/466,329 live entries have `compressed == uncompressed`**; 0 differ
(`compressed_eq` / `compressed_ne` in `probe.json`). Combined with §5.1, every member is stored
verbatim.

### 5.3 247 members extracted with the shipped reader

Command per member (the tool is unmodified):

```
tools\RdaConsole\bin\Release\net10.0\RdaConsole.exe read "<game>" "<virtual path>" <tmp file>
```

Comparison: extracted length against `+536`, and the extracted bytes against the **raw archive bytes
at `+520`** (head 64 B, tail 64 B, and full compare when `+528` == extracted length).

| result | count |
|---|---:|
| sampled (all 42 archives) | **247** |
| stored (block flags `0`) | **247** |
| deflated (block flags `1`) | **0** |
| XOR'd (block flags `2`) | **0** |
| length == `+536` | **247/247** |
| head + tail + full bytes identical to archive bytes at `+520` | **247/247** |
| raw bytes at `+520` begin with a zlib header (`78 01/9C/DA/5E`) | **0** |
| zero-length entry returns a 0-byte file | yes |

The last row matters: the "first bytes are `0x78`" test alone would have been a bad test — it never
fires here, but a stored member *could* start with `78 9C` by chance. The byte-for-byte comparison is
what proves "stored".

**7 further sampled members were reported `not found` by `RdaConsole read`** and were replaced. They
are not decode failures: all 7 are live in one archive and **tombstoned by a later patch archive**, so
the merged file system correctly removes them (§10).

---

## 6. Tombstones — the rule, corrected

`FORMAT-SURVEY.md` §2 says "flags `8` ×23,247 (each a one-entry tombstone)". The count and the
`entryCount == 1` part are right. The **"all fields zero"** form of the rule — the working assumption
this survey was asked to prove — is **false**: the 520-byte path field holds the path of the removed
file. Measured over **all 23,247** flag-8 blocks:

| property | result |
|---|---|
| `entryCount == 1` | 23,247/23,247 |
| `compressedSize == uncompressedSize == 560` | 23,247/23,247 |
| bytes `+520..+559` (all four u64 **and** the reserved 8) are zero | **23,247/23,247** |
| path field is non-empty and decodes as UTF-16LE | **23,247/23,247** |
| path field NUL-terminated with zero tail | **23,247/23,247** |
| exceptions | **0** |

Raw examples (`zz_patchfiles_200.rda`, block@3130187592):

```
path = data/base/graphics/celtic/buildings/production/marsh/reed/modules/maps/lod4/
       plnt_ut_tint_reed_plant_field_01x01_v1_lod4_diff.tga
pos = 0   comp = 0   uncomp = 0   mtime = 0   non-zero bytes = 128 (all in the path field)
```

So the correct rule is: **`flags == 8`, `entryCount == 1`, path present, four u64 fields zero**. The
path is what makes the tombstone useful — `RdaFileSystem.Merge` removes it by name
(`RdaFileSystem.cs:74-84`).

Further facts about the 23,247:

- all 23,247 tombstone paths are **distinct** (no path is tombstoned twice);
- they live only in the 5 patch archives that carry flag-8 blocks:
  `zz_patchfiles_150` 208, `_160` 3, `_161` 28, `_200` 20,405, `_300` 2,603, and 0 in the other 37;
- **411** of them are later re-added as live entries, so the merged view has **22,836** deleted paths
  — exactly the `Flags & 8` count published for `file_h.db` in `FORMAT-SURVEY.md` §3.

---

## 7. Path shape

### 7.1 Top-level prefix, per archive (live entries)

Only three roots exist in the whole build: `data/` **401,296**, `shared/` **64,570**,
`filebrowsercache/` **463** (sum 466,329 = live entries). No other first segment occurs — absence
claim over 466,329 paths.

34 of the 42 archives are 100 % `data/`. The exceptions:

| archive | data/ | shared/ | filebrowsercache/ |
|---|---:|---:|---:|
| `file_browse_patterns.rda` | 0 | 0 | 463 |
| `shared_configs.rda` | 0 | 46,110 | 0 |
| `zz_patchfiles_150.rda` | 4,005 | 2,475 | 0 |
| `zz_patchfiles_160.rda` | 247 | 2,072 | 0 |
| `zz_patchfiles_161.rda` | 1,164 | 35 | 0 |
| `zz_patchfiles_200.rda` | 4,939 | 1,355 | 0 |
| `zz_patchfiles_210.rda` | 243 | 434 | 0 |
| `zz_patchfiles_300.rda` | 8,939 | 12,089 | 0 |

The other 34 archives are 100 % `data/`, and no archive contains a `filebrowsercache/` entry except
`file_browse_patterns.rda`. Per-archive totals are also in `container-archives.csv`.

### 7.2 Extensions (live entries, 48 distinct values including "no extension")

| ext | n | ext | n | ext | n |
|---|---:|---|---:|---|---:|
| `.dds` | 132,685 | `.ifo` | 14,196 | `.fx` | 119 |
| `.wem` | 71,476 | `(none)` | 8,572 | `.json` | 130 |
| `.rdm` | 65,536 | `.lua` | 2,530 | `.a7me` | 89 |
| `.ctt` | 51,125 | `.fc` | 1,504 | `.a7t` | 70 |
| `.fxo` | 34,619 | `.png` | 519 | `.a7tinfo` | 70 |
| `.tmc` | 34,207 | `.dat` | 464 | `.a7te` | 56 |
| `.bfg` | 23,349 | `.rdp` | 437 | `.ani` | 37 |
| `.cfg` | 23,324 | `.xml` | 308 | `.txt` | 32 |
| `.bk2` | 182 | `.a7minfo` | 172 | `.portraitcam` | 29 |
| `.a7m` | 173 | `.fxh` | 154 | `.bnk` | 29 |
| `.fxm` | 23 | `.exr` | 27 | `.ttf` | 22 |
| `.hdr` | 14 | `.otf` | 12 | `.pfx` | 11 |
| `.ini` | 6 | `.ttc` | 5 | `.checksum` | 4 |
| `.a8s` | 3 | `.clip` | 2 | `.bat` `.db` `.md` `.bin` `.srt` `.portraitcamleft` `.portraitcamright` | 1 each |

`(none)` = 8,572 extensionless files: 8,571 under `data/ui/studio/generated/` (UI Studio documents
named by UUID) and 1 under `data/base/config/gui/` (`noext.py`). Extension counts are per **live**
entry, so a file that is live in one archive and tombstoned in a later one is counted here but not
in the merged view (§10).

### 7.3 Depth

Depth is defined as the number of `/` separators in the path (`data/x` = 1, `filebrowsercache/x` = 1).
Maximum over the build: **12**. The deepest paths are island payloads:

```
data/dlc03/provinces/egypt/islands/pool/egypt_island_quadrant_01_x0_y0/
egypt_dlc_03_valley_deco_12/_gamedata/egypt_dlc_03_valley_deco_12/normalmaps/0/10x0.ctt
```

(depth 12 also in `dlc03_provinces_01`, `dlc03_provinces_02`, `graphics_roman`, `graphics_skins`).
Per-archive maximum depth is in §8; `shaders.rda` is the shallowest at 4,
`file_browse_patterns.rda` at 1.

---

## 8. Every archive

All 42, sorted by file name. `flags` is the descriptor histogram; `first desc` / `last desc` are
descriptor offsets (not data offsets); `chain end` is the last descriptor's `next`, equal to the file
size in every row. Depth is §7.3. Source: `probe.json`, produced by `rda_probe.py`.

| # | archive | bytes | blocks | raw | live | flags | first desc | last desc | chain end | depth | top ext |
|---:|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---|
| 1 | `cdlc01_graphics.rda` | 2,404,430,979 | 11 | 1,862 | 1,862 | 0×11 | 1,268,232 | 2,404,430,947 | 2,404,430,979 | 11 | `.dds`, `.bfg` |
| 2 | `cdlc02_graphics.rda` | 1,553,813,899 | 11 | 4,331 | 4,331 | 0×11 | 4,183,744 | 1,553,813,867 | 1,553,813,899 | 11 | `.rdm`, `.dds` |
| 3 | `cdlc03_graphics.rda` | 2,275,111,911 | 11 | 827 | 827 | 0×11 | 492,584 | 2,275,111,879 | 2,275,111,911 | 11 | `.dds`, `.rdm` |
| 4 | `config.rda` | 170,847,848 | 1 | 194 | 194 | 0×1 | 170,847,816 | 170,847,816 | 170,847,848 | 5 | `.xml`, `.portraitcam` |
| 5 | `de_de0.rda` | 614,219,305 | 2 | 14,790 | 14,790 | 0×2 | 84,174,060 | 614,219,273 | 614,219,305 | 6 | `.wem`, `.bnk` |
| 6 | `dlc01_graphics.rda` | 3,380,709,146 | 11 | 1,586 | 1,586 | 0×11 | 937,728 | 3,380,709,114 | 3,380,709,146 | 10 | `.dds`, `.rdm` |
| 7 | `dlc01_provinces.rda` | 1,467,074,288 | 1 | 8,809 | 8,809 | 0×1 | 1,467,074,256 | 1,467,074,256 | 1,467,074,288 | 11 | `.dds`, `.ctt` |
| 8 | `dlc02_graphics.rda` | 804,043,425 | 11 | 590 | 590 | 0×11 | 3,297,304 | 804,043,393 | 804,043,425 | 9 | `.dds`, `.bfg` |
| 9 | `dlc03_graphics_01.rda` | 763,509,656 | 10 | 11,113 | 11,113 | 0×10 | 16,148,112 | 763,509,624 | 763,509,656 | 10 | `.rdm`, `.bfg` |
| 10 | `dlc03_graphics_02.rda` | 19,619,639,500 | 1 | 5,377 | 5,377 | 0×1 | 19,619,639,468 | 19,619,639,468 | 19,619,639,500 | 11 | `.dds` |
| 11 | `dlc03_provinces_01.rda` | 4,277,576,857 | 6 | 50,081 | 50,081 | 0×6 | 30,502,466 | 4,277,576,825 | 4,277,576,857 | 12 | `.ctt`, `.tmc` |
| 12 | `dlc03_provinces_02.rda` | 13,821,337,346 | 2 | 52,878 | 52,878 | 0×2 | 2,408,302 | 13,821,337,314 | 13,821,337,346 | 12 | `.dds`, `.png` |
| 13 | `en_us0.rda` | 554,054,435 | 2 | 14,791 | 14,791 | 0×2 | 83,387,659 | 554,054,403 | 554,054,435 | 6 | `.wem`, `.bnk` |
| 14 | `file_browse_patterns.rda` | 10,623,840 | 1 | 463 | 463 | 0×1 | 10,623,808 | 10,623,808 | 10,623,840 | 1 | `.dat` |
| 15 | `fr_fr0.rda` | 590,039,933 | 2 | 14,762 | 14,762 | 0×2 | 83,768,123 | 590,039,901 | 590,039,933 | 6 | `.wem`, `.bnk` |
| 16 | `graphics_celtic.rda` | 7,386,227,632 | 11 | 8,702 | 8,702 | 0×11 | 9,577,200 | 7,386,227,600 | 7,386,227,632 | 11 | `.dds`, `.rdm` |
| 17 | `graphics_engine.rda` | 85,348,722 | 12 | 177 | 177 | 0×12 | 42,384 | 85,348,690 | 85,348,722 | 7 | `.dds`, `.bfg` |
| 18 | `graphics_library.rda` | 9,103,667,214 | 12 | 20,919 | 20,919 | 0×12 | 19,396,768 | 9,103,667,182 | 9,103,667,214 | 11 | `.rdm`, `.bfg` |
| 19 | `graphics_misc.rda` | 11,470,160 | 12 | 42 | 42 | 0×12 | 57,088 | 11,470,128 | 11,470,160 | 6 | `.bfg`, `.cfg` |
| 20 | `graphics_portrait.rda` | 7,453,687,973 | 11 | 1,004 | 1,004 | 0×11 | 364,752 | 7,453,687,941 | 7,453,687,973 | 7 | `.dds`, `.rdm` |
| 21 | `graphics_roman.rda` | 28,078,532,503 | 11 | 20,925 | 20,925 | 0×11 | 23,279,616 | 28,078,532,471 | 28,078,532,503 | 12 | `.dds`, `.rdm` |
| 22 | `graphics_roman_celtic.rda` | 8,519,660,334 | 11 | 2,473 | 2,473 | 0×11 | 2,339,120 | 8,519,660,302 | 8,519,660,334 | 11 | `.dds`, `.rdm` |
| 23 | `graphics_skins.rda` | 1,454,335,830 | 11 | 1,676 | 1,676 | 0×11 | 3,595,672 | 1,454,335,798 | 1,454,335,830 | 12 | `.dds`, `.bfg` |
| 24 | `graphics_ui.rda` | 724,844,135 | 16 | 1,961 | 1,961 | 0×16 | 792 | 724,844,103 | 724,844,135 | 8 | `.rdm`, `.dds` |
| 25 | `infotips.rda` | 2,396,104 | 1 | 1 | 1 | 0×1 | 2,396,072 | 2,396,072 | 2,396,104 | 2 | `.bin` |
| 26 | `provinces_celtic.rda` | 4,657,783,160 | 1 | 30,810 | 30,810 | 0×1 | 4,657,783,128 | 4,657,783,128 | 4,657,783,160 | 11 | `.ctt`, `.dds` |
| 27 | `provinces_roman.rda` | 5,443,115,880 | 1 | 29,545 | 29,545 | 0×1 | 5,443,115,848 | 5,443,115,848 | 5,443,115,880 | 11 | `.dds`, `.tmc` |
| 28 | `script.rda` | 23,694,848 | 6 | 2,535 | 2,535 | 0×6 | 17,932,656 | 23,694,816 | 23,694,848 | 6 | `.lua`, `.a8s` |
| 29 | `shaders.rda` | 14,370,849,780 | 4 | 34,915 | 34,915 | 0×4 | 14,365,782,264 | 14,370,849,748 | 14,370,849,780 | 4 | `.fxo`, `.fxh` |
| 30 | `shared_configs.rda` | 5,332,969,344 | 4 | 46,110 | 46,110 | 0×4 | 136,786,408 | 5,332,969,312 | 5,332,969,344 | 10 | `.rdm`, `.bfg` |
| 31 | `sound.rda` | 864,207,139 | 2 | 10,023 | 10,023 | 0×2 | 261,375,166 | 864,207,107 | 864,207,139 | 5 | `.wem`, `.json` |
| 32 | `ui.rda` | 9,738,301,199 | 9 | 19,027 | 19,027 | 0×9 | 89,582,920 | 9,738,301,167 | 9,738,301,199 | 9 | `.dds`, `(none)` |
| 33 | `video.rda` | 18,557,506,468 | 2 | 135 | 135 | 0×2 | 18,557,497,756 | 18,557,506,436 | 18,557,506,468 | 6 | `.bk2`, `.srt` |
| 34 | `zh_cn0.rda` | 564,245,631 | 2 | 14,760 | 14,760 | 0×2 | 81,246,411 | 564,245,599 | 564,245,631 | 6 | `.wem`, `.bnk` |
| 35 | `zz_patchfiles_150.rda` | 2,686,708,356 | 251 | 6,688 | 6,480 | 0×43, 8×208 | 792 | 2,686,708,324 | 2,686,708,356 | 11 | `.rdm`, `.dds` |
| 36 | `zz_patchfiles_151.rda` | 39,228,733 | 62 | 55 | 55 | 0×62 | 792 | 39,228,701 | 39,228,733 | 11 | `.tmc`, `.dds` |
| 37 | `zz_patchfiles_152.rda` | 45,104,720 | 62 | 83 | 83 | 0×62 | 792 | 45,104,688 | 45,104,720 | 11 | `.tmc`, `.ctt` |
| 38 | `zz_patchfiles_160.rda` | 685,471,667 | 65 | 2,322 | 2,319 | 0×62, 8×3 | 792 | 685,471,635 | 685,471,667 | 10 | `.rdm`, `.bfg` |
| 39 | `zz_patchfiles_161.rda` | 536,016,044 | 101 | 1,227 | 1,199 | 0×73, 8×28 | 792 | 536,016,012 | 536,016,044 | 11 | `.ctt`, `.dds` |
| 40 | `zz_patchfiles_200.rda` | 3,142,266,792 | 20,478 | 26,699 | 6,294 | 0×73, 8×20,405 | 56,432 | 3,142,266,760 | 3,142,266,792 | 11 | `(none)`, `.dds` |
| 41 | `zz_patchfiles_210.rda` | 481,984,474 | 84 | 677 | 677 | 0×84 | 792 | 481,984,442 | 481,984,474 | 11 | `.rdm`, `.wem` |
| 42 | `zz_patchfiles_300.rda` | 18,074,594,108 | 2,698 | 23,631 | 21,028 | 0×95, 8×2,603 | 792 | 18,074,594,076 | 18,074,594,108 | 11 | `.rdm`, `.dds` |

Totals: 42 archives, 200,371,251,318 B, 24,023 blocks, 489,576 raw entries, 466,329 live entries,
23,247 tombstones, 446 empty blocks, 42/42 magic, 42/42 header zero, 42/42 chain ends at file size.

`zz_patchfiles_200.rda` deserves a note: 20,478 descriptors (73 `flags == 0`, 20,405 `flags == 8`),
but only 6,294 live entries. The tombstone directories cost 20,405 × 560 B = 11,426,800 B and the
descriptors 20,478 × 32 B = 655,296 B; the remaining ~3.13 GB is member data for the 6,294 live
files (RdaConsole `info` reports 3,126,593,829 stored bytes for them).

### 8.1 Which patch archive is which game version (main (Fable 5.2, Max), 2026-12-31)

The number of a patch archive reads as a game version: `150` is 1.5.0, `302` is 3.0.2. Nothing in an archive says so; the
reading was checked, on the user's word, against what the studio published: the release notes of the Anno Union
(`anno-union.com/updates/`) and the game's announcements on Steam (app 3274580, feed "Community Announcements"), both read on
2026-12-31. They are a lead for a reader and no value of the game; our program uses none of it. The date of an archive is that
of the newest file in it, as our patch finder tells it (`--ask patched 117 <word>`). Two archives more than in the table of
section 8 are installed today: 301 and 302.

| Archive | Newest file in it | Reads as | Anno Union: its page, dated | Steam: announced | Days from archive to Steam |
|---|---|---|---|---|---|
| `zz_patchfiles_150.rda` | 2026-04-07 | 1.5 | Patch 1.5, 2026-04-27; the notes give the release as 2026-04-30 | 2026-04-29 | 22 |
| `zz_patchfiles_151.rda` | 2026-05-05 | 1.5.1 | Patch 1.5.1, 2026-05-08; release 2026-05-11 | 2026-05-11 | 6 |
| `zz_patchfiles_152.rda` | 2026-05-19 | 1.5.2 | Patch 1.5.2, 2026-05-26 | 2026-05-27 | 8 |
| `zz_patchfiles_160.rda` | 2026-05-28 | 1.6 | Patch 1.6, 2026-06-16 | 2026-06-18 | 21 |
| `zz_patchfiles_161.rda` | 2026-06-24 | 1.6.1 | Patch 1.6.1, 2026-07-07 | 2026-07-08 | 14 |
| `zz_patchfiles_200.rda` | 2026-08-05 | 2.0 | Patch 2.0, 2026-08-18 | 2026-08-20 | 15 |
| `zz_patchfiles_210.rda` | 2026-08-28 | 2.1 | Patch 2.1, 2026-09-15 | 2026-09-17 | 20 |
| `zz_patchfiles_300.rda` | 2026-10-16 | 3.0 | Patch 3.0, 2026-11-02; release 2026-11-05, together with the third add-on | 2026-11-05 | 20 |
| `zz_patchfiles_301.rda` | 2026-11-18 | 3.0.1 | Patch 3.0.1, 2026-11-18 | 2026-11-18 | 0 |
| `zz_patchfiles_302.rda` | 2026-12-01 | 3.0.2 | Patch 3.0.2, 2026-12-09 | 2026-12-10 | 9 |

- **10 of 10 agree**: every archive has one published version with its number, in the same order, and no archive is newer than
  the announcement of its version. The installed program `Anno117.exe` was written on 2026-12-10, the day 3.0.2 was announced
  (it carries no version number of its own: its file properties are empty).
- **Published without an archive of its own**: Hotfix 3.0.1.1 (both sources, 2026-11-20), a hotfix for the launch problems
  of 1.5 (Steam, 2026-05-01; only its title was read), and every version before 1.5 (on
  Steam: 1.3 on 2025-12-16, 1.3.2 on 2026-01-29, 1.4 on 2026-02-19, 1.4.1 on 2026-03-05). What those changed lies in the base
  archives as they are installed today, so the patch finder cannot tell it apart. INFERRED, from there being no archive: the
  hotfix changed the program or the settings archive (`config.rda`, newest file 2026-11-27) and no other file.
- The settings (`assets.xml`) are not in a patch archive at all: `config.rda` holds one version, today's. What an older version
  said needs that version's own settings, as the user's of 2.0.
- What the notes of 3.0 say of aqueducts (told here in our words): an aqueduct has to go straight through a river or a cliff
  and may no longer end on one; laid ones stay. That is the rule read in today's program in
  `../runtime/ANNO117-OBJECT-CONDITION-BITS.md`, "On which ground a line may end".

---

## 9. `container-archives.csv`

One row per archive, 42 data rows, written by `rda_probe.py` from the same walk:

```
name,bytes,blocks,raw_entries,live_entries,flag0,flag8,first_descriptor,chain_ok
cdlc01_graphics.rda,2404430979,11,1862,1862,11,0,1268232,yes
...
zz_patchfiles_300.rda,18074594108,2698,23631,21028,95,2603,792,yes
```

- `flag0` counts descriptors with `flags == 0` **including** the 446 `entryCount == 0` blocks.
- `flag8` counts tombstone descriptors; `live_entries = raw_entries − flag8`.
- `first_descriptor` is the u64 at header `+0x310` (offset of the first 32-byte descriptor).
- `chain_ok` = the last descriptor's `next` equals the file size (42/42 `yes`).
- File: `docs/anno117/container-archives.csv`.

---

## 10. The merged view — and what it explains about `file_h.db`

`RdaFileSystem.Merge` (`RdaFileSystem.cs:69-89`) walks the archives in load order, sets
`dictionary[path]` for a live entry and `Remove(path)` for a tombstone. `RdaConsole` builds that
order as `Directory.GetFiles(maindata, "*.rda")` sorted by `Order()` then file name; no 117 archive
name starts with `data<digits>`, so the order is plain alphabetical.

Applying exactly that rule to the 489,576 walked entries (`merged.py`):

| quantity | value |
|---|---:|
| distinct paths in all container directories (live + tombstone) | 452,124 |
| paths live after the merge | **429,288** |
| paths deleted after the merge | **22,836** |
| live entries that a later tombstone removes (occurrences / distinct paths) | 1,951 / 1,891 |
| paths present live in more than one archive | 32,044 |
| duplicate live occurrences (466,329 − 431,179 distinct live paths) | 35,150 |

`22,836` is **exactly** the `Flags & 8` count that `FORMAT-SURVEY.md` §3 reports for `file_h.db`
(452,477 records, 22,836 tombstones). That is an independent confirmation that the tombstone flag
means "remove this path from the merged view", and that the index was written from the same merged
view.

Remaining differences against the index (for `02-INDEX.md`, not answered here):

- index records 452,477 vs 452,124 distinct container paths → **353** index paths have no container
  directory entry;
- index non-tombstone records 429,641 vs merged live 429,288 → **353** again;
- the index reports `Flags = 1` on **341** records, but no container block uses flag 1 (§5.1).

So the two views agree on tombstones to the record and disagree on ~353 paths. That is a
index-schema question, not a container question.

---

## 11. Corrections and limits of this document

**Correction to the working assumption.** The flag-8 tombstone entry is *not* all-zero — that form of
the rule (in the survey brief, and implied by "one-entry tombstone" in `FORMAT-SURVEY.md` §2) is
falsified. `entryCount == 1` and the four u64 are zero, but the 520-byte path field carries the
deleted path (23,247/23,247). Without the path the tombstone could not remove anything, and the
merged view's 22,836 deleted paths would not match `file_h.db`. The rule to write down is:
`flags == 8`, `entryCount == 1`, **path present**, `+520..+559` zero.

**What is measured vs inferred:**

| statement | status |
|---|---|
| strides 792 / 32 / 560 / 520, field offsets 520/528/536/544 | measured on 42/42 archives, 24,023 blocks, 489,576 entries |
| `+552..+559` zero | measured 489,576/489,576; meaning UNKNOWN |
| `+544` is Unix seconds | **INFERRED** (range 2015–2026, integer, plausible); no source states the epoch |
| `+528` compressed / `+536` uncompressed | **INFERRED from the reader**; the two are equal on every shipped entry so the data cannot separate them |
| all members stored, none deflated/XOR'd | measured: 0/24,023 blocks carry flags 1/2; 247/247 extracted members byte-identical to the raw archive bytes |
| 446 empty blocks are reserved slots | **INFERRED**; their purpose is UNKNOWN |
| alphabetical archive order is the engine's load order | **WRONG** (2026-12-27): it is the order of `ArchiveFiles` in `file_h.db`, unsorted (0x1480f6e00; end of `../managers/ANNO117-OPTIMIZATION-MAP.md`) |

**Absence claims and their scans.** "No compressed/encrypted/resident block": the 32-bit flag field
of all 24,023 descriptors in all 42 files was read. "No other top-level root": all 466,329 live paths
were split on `/`. "No entry has a non-zero `+552`": all 489,576 entries were read. "No archive uses a
stride other than 560": `uncompressedSize == entryCount × 560` on 24,023/24,023 blocks, and the byte
budget closes to 0 on 42/42 files.

---

## 12. Reproducing the numbers

Scratch folder: `%TEMP%\opencode\anno117\container\`.

| script | produces |
|---|---|
| `rda_probe.py` | `probe.json`, `container-archives.csv` — the whole §1–§8 walk (3.7 s warm, 56 s cold) |
| `merged.py` | `merged.json` — §10 merged view and the resampled member list |
| `member_verify.py` | `member-verify.json` — §5.3, 247 `RdaConsole read` calls (~5 min) |
| `info_crosscheck.py` | §12.1 — `RdaConsole info` vs `probe.json`, 42 archives |
| `per_archive_budget.py` | §1 per-archive budget identity, tombstone `csize`, intra-archive duplicates |
| `final_stats.py`, `gaps.py`, `minpos.py`, `tail8.py`, `entry_proof.py`, `tables.py` | §1 padding, §2 header padding, §4 field proofs, §8 table |

Core loop of `rda_probe.py` (the part that produces every number in §1–§8):

```python
HEADER, FIRST_BLOCK_POS, BLOCK, ENTRY, PATH = 792, 784, 32, 560, 520
BS = struct.Struct("<IIQQQ")          # flags, entryCount, compressed, uncompressed, next
ES = struct.Struct("<qqqq")           # +520 position, +528 stored, +536 plain, +544 mtime

hdr   = read_at(f, 0, HEADER)
first = struct.unpack_from("<Q", hdr, FIRST_BLOCK_POS)[0]   # +0x310
off, region_start = first, HEADER
while off < size:
    flags, count, csize, usize, nxt = BS.unpack(read_at(f, off, BLOCK))
    assert usize == count * ENTRY                     # 24,023/24,023
    assert nxt > off                                  # 24,023/24,023
    dir_start = off - csize                           # directory sits *before* its descriptor
    data = read_at(f, dir_start, csize)
    if flags & 1: data = zlib.decompress(data)        # never taken in this build
    for i in range(count):
        e = data[i * ENTRY:(i + 1) * ENTRY]
        pos, comp, unc, mt = ES.unpack_from(e, PATH)
        path = e[:PATH].decode("utf-16-le").split("\x00")[0]   # real script scans 2-byte aligned
        # live entry: region_start <= pos and pos + comp <= dir_start, ascending
    region_start = off + BLOCK                        # member region of the next block
    off = nxt
assert off == size                                    # 42/42
```

(The pasted loop is the shape of the walk; the full script additionally checks the 2-byte-aligned
NUL terminator, the zero path tail, the tombstone tail, and the position ordering. The numbers in this
document come from the full script, not from the excerpt.)

Verification commands:

```
python -I rda_probe.py
python -I merged.py
python -I member_verify.py
python -I per_archive_budget.py
tools\RdaConsole\bin\Release\net10.0\RdaConsole.exe info "<game>"
```

### 12.1 Independent cross-check with the shipped reader

`RdaConsole info` prints `RdaArchive.Files.Count` and the stored/plain byte sums.
`RdaArchive.Files` (`RdaArchive.cs:16-17`) runs the same `RdaFileSystem.Merge` over the single
directory, so tombstones are dropped. Compared with `probe.json` for all 42 archives
(`info_crosscheck.py`):

| comparison | result |
|---|---|
| `info` entry count == `live_entries` | **42/42** |
| `info` stored bytes == Σ`+528` of live entries | **42/42** |
| `info` stored == `info` plain (no compression) | **42/42** |

That is a second, independent reader agreeing with every per-archive count and byte total in §8.

### 12.2 `RdaConsole info` and tombstones

`info` reports the merged count, not the raw count: `zz_patchfiles_200.rda` prints 6,294, which is
`raw_entries 26,699 − flag8 20,405`. Use `container-archives.csv` when the raw/tombstone split
matters.

---

## 13. Evidence index

| claim | source |
|---|---|
| 42 archives, sizes | `os.path.getsize` / `Get-ChildItem` of `maindata`; `probe.json` `archives[].bytes` |
| magic, header zeros, `+0x310` | header `+0x00..+0x317`, 42 files (`probe.json` `magic_ok`, `hdr_zeros_0x13_0x30f`) |
| 24,023 descriptors, 32 B, flags, chain | block walk, `probe.json` `blocks_detail` |
| 489,576 entries, 560 B, offsets 520/528/536/544/552 | entry walk, `entry_proof.py`, `tail8.py` |
| 466,329 live, 23,247 tombstones, 446 empty blocks | entry walk, `probe.json` totals |
| byte budget closing to 0 | `final_stats.py` (global), `per_archive_budget.py` (per archive) |
| 247 members stored and byte-identical | `member-verify.json` (247 `RdaConsole read` runs) |
| 0 compressed / 0 encrypted / 0 resident blocks | 24,023 descriptors, flag field |
| tombstone rule | 23,247 flag-8 blocks, `probe.json` `tombstone_ok` = 23,247, `tombstone_bad_n` = 0 |
| merged view 429,288 / 22,836 | `merged.json`, merge rule `RdaFileSystem.cs:69-89` |
| `RdaConsole info` agrees on all 42 | `info_crosscheck.py`, 42/42 counts and byte sums |
| 22,836 == `file_h.db` tombstone count | `FORMAT-SURVEY.md` §3 (index walk, not re-derived here) |
| path roots, extensions, depth | 466,329 live paths, `probe.json` `top_prefix`, `ext_hist`, `max_depth` |

---

## 14. Open questions — for `GAPS.md`

These are the container questions this survey could not close. Each names what would settle it.

1. **353 index paths with no container entry.** `file_h.db` has 452,477 records; the containers hold
   452,124 distinct paths. What are the 353? A per-path join of the index's `FileName` records against
   `probe.json` would list them; if they are resident/memory files, they have no directory entry and
   their bytes must live in `file_h.db`.
2. **`Flags = 1` on 341 index records while no block uses flag 1.** Is 117's index `Flags` the 1800
   enum at all? Settle by reading the index record for a path known to be stored (e.g. a `.dds`) and
   comparing its `Flags` with the container block flags for the same path.
3. **Member padding rule.** 269,246/466,328 member starts are 2048-aligned, but the gaps take 2,048
   distinct values and total 310,971,735 B. What decides the alignment of a member? A per-file
   `(type, size, gap)` table over the 466,328 members would show whether it depends on extension or
   on the size class.
4. **446 zero-entry block descriptors.** They carry `entryCount = compressed = uncompressed = 0` and
   usually advance `next` by 32. Reserved for future patch inserts is INFERRED. Settle by finding a
   117 archive that was patched after shipping, or by reading the engine writer
   (`Rda_Write*` in `Anno117.exe`) to see whether it emits empty descriptors.
5. **`+552..+559`.** Zero in 489,576/489,576 entries. Reserved, or a fifth field that is always zero?
   The engine reader at `Rda_ReadHeader`/the directory parser would show whether the struct is 0x230
   with one unused u64 or 0x228 rounded up.
6. **Meaning of `+544`.** Range is 2015-02-24 … 2026-10-19 as Unix seconds, but nothing in the install
   states the epoch. A file with a known build date (the `.exe`'s link timestamp) compared with its
   entry's `+544` would confirm it.
7. **Why base archives have 1–12 blocks and patch archives thousands.** `zz_patchfiles_200` has 20,478
   descriptors; `graphics_roman` (28 GB) has 11. This looks like writer batching, not a size rule
   (28 GB / 11 blocks ≈ 2.5 GB per block, 3.1 GB / 20,478 ≈ 153 KB per block). Unknown.
8. **411 tombstone paths re-added live.** Tombstone-then-add is the patch mechanism, but is the order
   inside one archive significant? There is **no shipped example** of a live entry and a tombstone for
   the same path in the *same* archive (0 of 23,247 tombstone paths match a live path in their own
   archive, `same_archive_tomb.py`), so the engine's rule for that case is untested.
9. **Is alphabetical file-name order the engine's archive load order?** §10 assumes
   `RdaConsole.ArchivePaths` order. `RdaFileSystem.Build` takes whatever order the caller passes, and
   the engine's own order comes from `file_h.db`'s `ArchiveFiles` list (`02-INDEX.md`). If the two
   orders differ, a path that is live in one archive and tombstoned in another resolves differently.
   Compare `file_h.db` `ArchiveFiles` order with the alphabetical order.
10. **`ifo_checksum.db` = 3368597954.** Not container-related, but still unexplained (carried from
    `FORMAT-SURVEY.md` §7).
