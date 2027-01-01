# Anno 1800 Sound Map (Wwise banks and media)

Resource map for Anno 1800 audio: archive inventory, BNK chunk layout, WEM layout, engine I/O hook. Facts migrated from Old docs; leads until re-confirmed per AGENTS.md 3.

## Sound inventory
- Index file.db v3, 442,067 live files, 38 archives; .bnk 59 (568,273,175 B), .wem 70,997 (4,448,675,542 B), data/sound/ 71,259 files; 0 audio outside data/sound/; other exts there .json 65, .xml 65, .txt 63, none 7, .params 1, .dict 1, .bin 1 — [PROVEN] (data) — src: Old docs/anno1800/readers/SOUND-INVENTORY.md:5-31
- BNK = flat chunks tag[4]+u32 size+payload, unpadded; BKHD first at 0 in 59/59, no RIFF wrapper; BKHD +0x08 generator version, +0x0C bank id, +0x10 language id, rest NOT FOUND — [PROVEN] (data) / [NOT FOUND] — src: Old docs/anno1800/readers/SOUND-INVENTORY.md:37-48
- DIDX 12-byte records {media id, offset rel. DATA payload, size}; DATA payload at chunk+8; 15,066/15,066 records start RIFF; DIDX precedes DATA 52/52 — [PROVEN] (data) — src: Old docs/anno1800/readers/SOUND-INVENTORY.md:50-107
- Chunk tags: BKHD 59, HIRC 55, DIDX 52, DATA 52, INIT/STMG/ENVS/PLAT 2 each; HIRC/INIT/STMG/ENVS/PLAT contents NOT FOUND; BKHD tail bytes from +0x0C NOT FOUND; versions 0x84/0x86/0x87 — [NOT FOUND] — src: Old docs/anno1800/readers/SOUND-INVENTORY.md:62-92 **[Job 271, 2026-12-31: outdated lead: HIRC parsed (423 Init objects, 245 Fx etc), STMG parsed, chunk counts known (Job 35/244/264/271); see sound.md Job 271.]**
- BKHD tail bytes from payload +0x0C by version: 0x87 tails 10000000B20D0000 (18), ...000000000000 (13), ...(13), ...(11); 0x84/0x86 tails 00000000B20D0000... (2,1,1) — [NOT FOUND (meaning), bytes PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:735-745
- Per-bank table (59 banks with ids, language ids 393239870 root / 707930450 de_de / 2107347003 en_us / 1939382524 fr_fr / 213039998 ru_ru, chunk sizes, media counts) — [PROVEN] (data) — src: Old docs/anno1800/readers/SOUND-INVENTORY.md:115-175
- WEM RIFF/WAVE/fmt layout (fmt at 0x14 in 70,995/70,997); codecs 0xFFFF Vorbis(Wwise) 66,026 files, 0xFFFE PCM extensible 4,969 (fmt 24 bytes, cbSize 6, SubFormat GUID absent); no Opus — [PROVEN] (data) — src: Old docs/anno1800/readers/SOUND-INVENTORY.md:177-218
- Vorbis fmt tail NOT FOUND; 2 non-RIFF WEMs (1051291759.wem, 13000250.wem) NOT FOUND — [NOT FOUND] — src: Old docs/anno1800/readers/SOUND-INVENTORY.md:220-303
- 9,361 distinct DIDX media ids, only 42 name a shipped .wem: id spaces disjoint — [PROVEN] (data) — src: Old docs/anno1800/readers/SOUND-INVENTORY.md:257-258
- Engine side: Wwise CAkIOHookBlockingImpl::Open 0x14401a610 / 0x14401b400 — [LOCATED] — src: Old docs/anno1800/readers/MAINDATA-CENSUS-2026-11-27.md:34

