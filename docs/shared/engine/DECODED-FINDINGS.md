# Anno 1800 / Anno 117 old-docs decodings — consolidated extraction

Every technical decoding found in the archived Anno 1800 / Anno 117 documents, one row per fact,
extracted document-by-document and deduplicated. Rules, plans, TODOs, status notes and prose were
dropped on purpose: this table holds decodings only.

## Files

The generated tables are in `research/shared/decoded-findings/`.

| file | contents |
|---|---|
| `MASTER.tsv` | all 524 rows, sorted area → topic → source |
| `MASTER.jsonl` | the same 524 rows as JSON Lines |
| `<area>.tsv` | one table per area |
| `TOPICS.tsv` | area, topic, row count |
| `QA.tsv` | per-chunk parse results (rows kept / rejected) |

## Columns

| column | meaning |
|---|---|
| `area` | subsystem the decoding belongs to |
| `topic` | structure, function or feature the row is about |
| `fact` | the decoded fact, self-contained |
| `evidence` | addresses / instructions / offsets that establish it |
| `confidence` | PROVEN (instruction, bytes or measurement shown), MEASURED (live capture), INFERRED (reasoned) |
| `source` | document path (relative to the corpus root) and line |

## Provenance

- Corpus: the original is `C:/Users/vadim/Downloads/docs/docs` (755 Markdown files). The repository's byte-identical
  copy (`research/shared/decoded-findings/extraction/source/`) was verified 755/755 by SHA-256 and removed on 2026-12-05; the hashes remain in
  `research/shared/decoded-findings/extraction/source-manifest.tsv`.
- Corpus read: 755 Markdown files, 13.6 MB, in 50 chunks of at most 320 KB.
- One reader agent per chunk read its documents in full and wrote `research/shared/decoded-findings/extraction/rows/chunk-NN.jsonl`;
  `research/shared/decoded-findings/extraction/merge_extract.py` folds exact duplicates (normalised `fact`) and prefers the
  non-superseded document when the same decoding appears in both.
- Rows: 524 (INFERRED 4, MEASURED 37, PROVEN 483);
  524 rows carry explicit evidence, 0 duplicate rows were folded.
- The per-chunk rows remain at `research/shared/decoded-findings/extraction/rows/` (**1,435** rows). The merged `MASTER.tsv` has 524; **1,028 chunk
  rows are not present in MASTER**. Keep the rows as evidence until they are merged or explicitly rejected.

## Reading a row

`source` points into the corpus copy and `evidence` carries the raw proof the document itself gives
(addresses, instructions, offsets, values). A row with empty `evidence` is a value the document states
without instruction-level proof: treat it as INFERRED.
## Migrated findings (Old docs, docs-migration batches 02, 16, 24, 39, 41, 46)

Facts carried over from the Old-docs migration extracts, with their original evidence labels and src citations. Unless a line says otherwise they concern Anno1800.exe; labels marked LEAD are unconfirmed and must be proven in the exe before use.

### Anno1800.exe PE layout, .pdata and function bounds
- Anno1800.exe PE layout: .text RVA 0x1000 size 0x4ec8000 exec; .xtext RVA 0x4ec9000 size 0xf8b400 NOT exec (strings + vtables); .rdata 0x5e55000; .sxdata 0x64d4000; .sdata 0x6808000; .text1 RVA 0x682d000 size 0x131fc600 exec (protected/obfuscated); .data2 0x19a2a000; .data 0x19a52000 size 0x333200; exception dir RVA 0x19a52000 size 0x3330c0 = 279,568 entries; pe_refs.py does not scan .xtext — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:13-36,75-78
- Function starts from .pdata: unwind version 1, flags 0/2, none 3 (CHAININFO); .text1 scanned only with E8/E9 rel32 and REX 8D/8B patterns; extra encodings (non-REX lea, imm64) 0 extra hits for archive strings — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:26-71,350-352
- A .pdata begin is a function start only if the entry is not chained (UNW_FLAG_CHAININFO 0x4); a function's extent is the union of its chunks. Anno1800.exe has 279,568 .pdata entries, of which 66,456 are chained chunks; `pe_unwind.py` follows the chain to the real ENTRY (counted 2026-11-24) — [PROVEN (CORRECTIONS doc); LEAD (RULES doc)] — src: Old docs/audit/CORRECTIONS-2026-11-13.md:411-437; Old docs/RULES.md:14-16
  - Conflicting leads (from Old docs): ARCHIVE-PATH-CANDIDATES.md (superseded):26-71 reports unwind flags 0/2 and "none 3 (CHAININFO)", i.e. 0 chained entries, against the 66,456 chained entries above — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:26-71
- In these protected images the .pdata begin is reliable but the recorded end can fall inside the body; extents must come from flow analysis — [LEAD (old doc, unconfirmed)] — src: Old docs/RULES.md:17-18
- Relocated/obfuscated code lives in `.text1` and the 0x14f.../0x154... ranges in both exes; control flow there is UNVERIFIABLE (obfuscated) — [LEAD (old doc, unconfirmed)] — src: Old docs/RULES.md:75-77
- Leaf vtable targets may lack a RUNTIME_FUNCTION, so a .pdata gap does not prove there is no function — [PROVEN] — src: Old docs/audit/CORRECTIONS-2026-11-13.md:155-172
- VAs are nine hex digits; a truncated address resolves to unmapped memory — [PROVEN] — src: Old docs/audit/CORRECTIONS-2026-11-13.md:23-25

### Anno1800.exe instruction-level examples (cited as audited)
- 0x141da700e `MULSS XMM2,[RAX+0xbc]` (reads float at object +0xbc) — [LEAD (old doc, unconfirmed)] — src: Old docs/RULES.md:11
- No writer of `+0xbc` found in the decompiled corpus; byte scan `.. 89 .. bc 00 00 00` over .text gave 4 hits, all unrelated — [NOT FOUND] (scan as recorded, unconfirmed) — src: Old docs/RULES.md:36-37
- 0x141ed52c8 is a MOVABS, the IMUL that uses it is at 0x141ed52d2 — [LEAD (old doc, unconfirmed)] — src: Old docs/RULES.md:58
- 0x141c38a2d is `MOV RCX,RBX`; the CALL is at 0x141c38a30 — [LEAD (old doc, unconfirmed)] — src: Old docs/RULES.md:58-59
- Record-size division: magic 0xb21642c8590b2165 with SAR 6 -> divisor 92 (0x5c) — [LEAD (old doc, unconfirmed); site address not given] — src: Old docs/RULES.md:63-64
- `ADD RBX,0x58` at 0x141f07a58 is the stride of a different array (not the 0x5c record) — [LEAD (old doc, unconfirmed)] — src: Old docs/RULES.md:64-65
- 0x14550df24 = 1200.0 float constant, used as COMISS + JA + MOVAPS = min(h, 1200) (a height cap) — [LEAD (old doc, unconfirmed); consumer function not named] — src: Old docs/RULES.md:69-71
- Hidden XOR-scrambled constant: 8 bytes at 0x1526aa0d8 XOR 0x2e6415376063ed2f = 0x6666666666666667 (a /40 division magic) — [LEAD (old doc, unconfirmed)] — src: Old docs/RULES.md:72-74
- A "10,000-unit" band compared against squared distances is 10,000 m^2 (100 m) — [LEAD (old doc, unconfirmed); band/function not named] — src: Old docs/RULES.md:27-28
- Audit 2 (2026-11-15): 3 wrong claims of ~390 checked, all Anno 1800 (address one instruction off, decompiler reading quoted as bytes, value from a nearby loop) — [LEAD (old doc, unconfirmed)] — src: Old docs/RULES.md:51-53
- Open: old docs must state the exe SHA of the build each address belongs to — [UNKNOWN] — src: Old docs/RULES.md:84

### RE method caveats and tool lessons
- `pe_vtable.py` dumps non-vtables: for 0x140076d80 its "slot" 0x159a56af4 is .pdata entry 1599 ((0x19a56af4-0x19a52000)/12 = 1599; triple {0x140076a10,0x140076d7e,0x14583e0c8}); 0x14007e480 -> 0x159a57028 entry 1710; 12-byte stride = RUNTIME_FUNCTION, 4-byte RVAs in data = relative vtable — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/RE-NAMES.md:30-37; ARCHIVE-PATH-CANDIDATES.md (superseded):336-341
- Same algorithm in 117 but different layout; addresses must not be cross-used — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/RE-NAMES.md:10-13
- BN display can hide real address (`data_1450509ec[4]` -> 0x1450509fc); decompiler propagates `movss xmm3,[const]` as immediate; BN data_xrefs misses RIP-relative LEA (Ghidra byte scan found 39 refs) — [PROVEN] — src: Old docs/anno1800/BEZIERPATH.md:104-105,110-112,158-160
- BN Pseudo-C can drop register bases (shows nullptr/absolute offsets) and give wrong inline string hints; confirm with disassembly / encoded disp32 — [PROVEN (old doc)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:74-78,638-652
- Capstone renders small immediates decimal; parse with int(tok,0); take function bounds from .pdata — [PROVEN (old doc)] — src: Old docs/E/ENGINE-INPUT-ACTIONS.md:342-348
- 4-byte RVA hits in .data are .pdata Begin fields (false positives) — [PROVEN (old doc)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:799-806
- Stage cause codes 1-10: 1 not read ... 9 engine-generated, 10 not installed — [LEAD (method)] — src: Old docs/audit/RUNTIME-DELIVERY.md:19-34

### Exe identity, function population and tooling facts
- Anno1800.exe 430,808,600 B, PE timestamp 1731336610, sha256 c323fd6b…50da1e7; .pdata 279,568 RUNTIME_FUNCTION entries; string inventory 110,261 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/PERFORMANCE.md:3059-3066
- Ghidra project body sizes are all 1 byte (213,148 stubs); .pdata is the trustworthy size; 289/742 Ghidra functions differ from .pdata by >32 B (e.g. 0x141da64b0 .pdata 82 B vs 1,168 B); no-.pdata leaves `0x141da4c90`, `0x141da5010`, `0x141daf4f0`; `FUN_141c44f20` bad instruction data — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1369-1397, :1729-1734
- F17/F18: function population quoted as 279,568 (.pdata), 213,148/213,155 (Ghidra), 272,473/272,338/272,536; "named functions" 2,866 symbols vs 3,560 vs 5,121 — no canonical figure — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:451-462
- Old index facts: RTTI 30,000 descriptors (28,122 .?AV + 1,715 .?AU + 163 other), 24,963 vtables / 22,427 types, 38,493 base edges, depth-0 667; Phoenix registry 155 entries FNV-1a (132 Storm + 21 Phoenix + 2 roots); 1,155,392 E8 calls / 761,622 edges; 762 + 35 imports, 374 exports; .rdata 6,811,648 virtual / 4,453,888 raw, .sxdata 3,358,720 / 512 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:62-64, :73, :364-372, :546-547
- Name-overlay trap: Ghidra names.json was applied to both games; 1800 names on 117 addresses are invalid (bytes at 0x141de21d0 differ) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1958-1972

### Engine source tree (log-scope path strings)
- Log functions set obj+0xa8 = &path string; 1800 has 866 distinct `Source\` paths: Components 393 (`D:\Projects\Anno7\Source\Components\`), ExternalComponents 464 (Anno7 168 + AnnoEngine 296), roots D:\Projects\Anno7 (397), C:\Projects\Anno7 (164), D:\Projects\AnnoEngine (296), E:\Projects\Anno7 (1); 59 RenderEngine paths — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1596-1614
- RenderEngine path string addresses (e.g. RenderInterface.cpp `0x1451e5050`, Device3D.cpp `0x1451ec020`, SessionManager.cpp `0x14520bd80`, ShaderManager.cpp `0x14520b8f0`, PropRenderContext.cpp `0x145210480`, PostSequenceCompiler/Lexer/Parser `0x14520f460`/`9a0`/`0x145210320`, Session.cpp `0x145200f70`, DX12 Device3D12.cpp `0x1451f7a30`, CommandManager12 `0x1451f8dd0`, ShaderManager12 `0x1451f8fb0`, Texture12 `0x1451f9200`, DX11 Device3D11 `0x1451f6a30`, EffectFile grammar `0x14521a9b0`/`0x14521d6e0`, Material grammar `0x14525f8f0`/`0x14529ff60`) — full tree in source — [PROVEN (old doc) string addresses] — src: Old docs/anno1800/engine/PERFORMANCE.md:1630-1685
- CONFIRMED file↔function pairs: MessageQueue.cpp→0x141c363d0; RenderEngine.cpp→0x141c3f7b0/0x141c40930/0x141c40ce0; StatisticsManager.cpp→0x141eb11b0; ConfigOptimizer.cpp→0x141df4470/0x141df4970; TerrainIsland.cpp→0x141dd6890; SessionTerrain.cpp→0x141dcd7b0; StreamedTexture.cpp→0x141dd0dc0; UndiscoveredManager.cpp→0x141ec1fa0; ModelRenderContext.cpp→0x141ed6e90 — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1687-1693

### Anno 1800 vs Anno 117 render model
- 1800 is forward; 117 is deferred (psTerrainDeferred, gbuffer.fxh, ZEnable water, ocean_simulation.fx). 117 terrain: NodesPerMeshCluster 32, MaxMeshLevel 12, MaterialMapWidth = GridWidth/4, PageSize 512, UnitScale 0.03125; blocks CoarseDisplacementMap, NumMaterialCoverageLevels, Fog (8,192 B) — [LEAD (old doc, unconfirmed)] — src: Old docs/audit/RUNTIME-DELIVERY.md:43-56

### Config documents (game data, look inputs)
- Ambient settings: `GlobalAmbientInfo` files under `ambientsettings/global/` and `local/` — [PROVEN (game data); consumer not traced] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:262-265; Old docs/anno1800/audit/RDA-DATA-12-22.md:230,326,491,1248-1251; Old docs/anno1800/audit/RDA-DATA-23-33.md:147-148
  - time-keyed `AmbientGraph` ({t, c.r/g/b/a}), `DiffuseGraph`, `SunColorGraph`
  - `Atmosphere`: `ScatteringStartGraph`, `ScatteringIntensityGraph`, `ScatteringFallOffGraph`, `HorizonColorGraph`, `HorizonFallOffGraph`, `ZenithColorGraph`
  - `moderate_global__.xml` has a 7-point AmbientGraph at t = 0, 0.162444, 0.199702, 0.5, 0.727273, 0.852459, 1.0
  - `moderate_global_day_night.xml` has 12 entries; `global.xml` is the fallback
  - data12..22 hold 56 of them (14 global, 42 local)
- `enginesettings/default.xml`: five `QualityLevel` blocks, each with ViewDistance, ObjectViewDistance, TerrainCacheSizeFactor, MinimumObjectSizeInPixels, PropFadeDistanceMultiplier and a 5-entry `LODDistances` ladder (from the superseded data0 copy) — [PROVEN (game data, superseded copy)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:266-268
- `camera.xml` — [PROVEN (game data)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:269-272; Old docs/anno1800/audit/RDA-DATA-23-33.md:180-184
  - presets ID −1…14: Height 10→135, Pitch 0.875, MinPitch −0.375, MaxPitch 1.40, Fov 0.675→0.50
  - `Settings`: MinZoomPreset, MaxZoomPreset, DefaultPreset 9, ZoomDuration, MouseRotSpeed, MinFromHeight
  - also EdgeScrollingSpeed, GamepadPanningSpeed
  - a header comment says campaign movies end on zoom IDs 9 (normal) and 2 (simple)
- `unit_scales.xml`: `UnitScale` rows (Inhabitants ScaleStart 2.0 → ScaleEnd 1.3 over DistanceStart 60 → DistanceEnd 15; Wildlife; Quest_Units; …), each with `Path` roots, including `data/dm/graphics/quest/new_quest_units` — [PROVEN (game data)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:273-275; Old docs/anno1800/audit/RDA-DATA-23-33.md:149-151
- Wwise `soundbanksinfo.json`: SchemaVersion 12, SoundbankVersion 135, Platform Windows; the live copy is 97,994,431 B (data33) — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:898-904; Old docs/anno1800/audit/RDA-DATA-23-33.md:211-213,382
- A superseded stub names the `cbPerFrame` fill function `0x141e678a0`; the content was merged into the old ANNO1800-14-LIGHTING-ATMOSPHERE-POST doc — [LEAD (old doc title)] — src: Old docs/anno1800/engine/ANNO1800-CBPERFRAME-FILL.md:1-5

### Superseded stubs (merge targets, 0 facts each)
- MATERIAL-SET-CROSS-REFERENCE, TERRAIN-BAKE-PORT, TERRAIN-BAKE → ANNO1800-10-TERRAIN-MATERIALS-BAKE-TINT; SCATTERING-PRODUCERS, SCATTERING-VIEWER-STATUS, TERRAIN-SSAO-SPEC → ANNO1800-14; SHADER-DEFINE-TABLE, SHADER-SOURCE-MAP, TERRAIN-DEFINES-RE → ANNO1800-06-SHADERS-FXO; VIEWER-GAME-PICKER → ANNO1800-18; WATER-* (6) → water/ANNO1800-WATER; CFG-AUDIT, OBJECT-CONFIG → ANNO1800-03; CONTENT-LAYERS, ISLAND-DATA-AUDIT, ISLAND-OVERWRITES, SESSION-AUDIT-maps, SESSION-STUDY-colony01_l_01 → ANNO1800-07; ENGINE-VEGETATION-IMPL → ANNO1800-11; GROUND-OBJECTS, HEIGHT-PAGE, ISLAND-PAGES, TERRAIN-VERTEX-TRANSFORM → ANNO1800-09; ISLAND-PIPELINE-MASTER, ISLAND-READER-CHAIN, STREAMING → ANNO1800-08; MATERIAL-ID-SPACE → ANNO1800-10; PROP-MODELS → ANNO1800-04 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/*.md:5, Old docs/anno1800/island/*.md:5
