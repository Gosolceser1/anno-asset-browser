# Anno 1800 file types -> engine code map

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [How to read it](#how-to-read-it)
- [1. Every extension in the archives](#1-every-extension-in-the-archives)
- [2. The 41 load-request functions (callers of `sub_141f78490`) and the extensions they name](#2-the-41-load-request-functions-callers-of-sub_141f78490-and-the-extensions-they-name)
- [3. Island files (`.a7t`/`.a7tinfo`, `.a7m`/`.a7minfo`, `_gamedata` pages): how the engine picks, loads and places an island](#3-island-files-a7ta7tinfo-a7ma7minfo-_gamedata-pages-how-the-engine-picks-loads-and-places-an-island)
- [4. Model LOD streaming (`.rdm` levels)](#4-model-lod-streaming-rdm-levels)
- [5. Prop document loaders (`.prp` / `.brp`)](#5-prop-document-loaders-prp--brp)
- [6. Decode order (from this map)](#6-decode-order-from-this-map)
- [`.ifo` Dummy: storage and consumers (Anno 1800, 2026-12-02)](#ifo-dummy-storage-and-consumers-anno-1800-2026-12-02)
- [Shader variants: how the engine builds one (Anno 1800, PROVEN 2026-12-03)](#shader-variants-how-the-engine-builds-one-anno-1800-proven-2026-12-03)
- [Engine components and classes (Anno 1800, 2026-12-03)](#engine-components-and-classes-anno-1800-2026-12-03)
- [Frame constants (`cbPerFrame_Fill` 0x141e678a0) and the frame clock (Anno 1800, PROVEN 2026-12-03)](#frame-constants-cbperframe_fill-0x141e678a0-and-the-frame-clock-anno-1800-proven-2026-12-03)
- [Exe <-> data evidence graph (Anno 1800, 2026-12-03)](#exe---data-evidence-graph-anno-1800-2026-12-03)
- [Migrated findings from Old docs (Anno 1800, merged 2026-12-12)](#migrated-findings-from-old-docs-anno-1800-merged-2026-12-12)
- [`.ifo` object info: feedback areas and `MeshHeightmap` (job 47, 2026-12-27, installed Anno1800.exe)](#ifo-object-info-feedback-areas-and-meshheightmap-job-47-2026-12-27-installed-anno1800exe)
- [Job 77: how the floors of a skyscraper are stacked (Anno 1800, 2026-12-27, installed exe + shipped files)](#job-77-how-the-floors-of-a-skyscraper-are-stacked-anno-1800-2026-12-27-installed-exe--shipped-files)
- [Job 153 (Anno 1800, 2026-12-29, installed `Anno1800.exe` raw `short`/`code`/`bytes`/`refs`/`callers`/`text` + shipped strings; subagent 153A, parent raw-verified `0x1400a57fa`, `0x1400b53f0`, `0x1400a7310`, `0x1401923c0`, `0x14008080f`, `0x140080876`, `0x140080892`, `0x1400b7400`, `0x1400aae40`, about `0x1403c3d80`/`0x1400b7960`/`0x140171ac0`/`0x140194730`; scratch `job153` deleted): how the game's own mod loader mounts a mod in Anno 1800 — PROVEN unless marked](#job-153-anno-1800-2026-12-29-installed-anno1800exe-raw-shortcodebytesrefscallerstext--shipped-strings-subagent-153a-parent-raw-verified-0x1400a57fa-0x1400b53f0-0x1400a7310-0x1401923c0-0x14008080f-0x140080876-0x140080892-0x1400b7400-0x1400aae40-about-0x1403c3d800x1400b79600x140171ac00x140194730-scratch-job153-deleted-how-the-games-own-mod-loader-mounts-a-mod-in-anno-1800--proven-unless-marked)
<!-- contents: end -->

Anno 1800 only (Anno1800.exe, Ghidra `ghproj_anim`). Built 2026-11-30 by Claude from the game data, not from guesses: every extension the install's 38 archives hold (`work/engine/inventory-1800.tsv`: 34 `dataN.rda` + 4 language `.rda`, indexed by `file.db`), searched in the exe's data sections in ASCII and UTF-16 (`tools/annore/ghidra/ghidra_scripts/ext_refs.py`), each string's code references attributed to their `.pdata` function. Full rows: `ANNO1800-FILE-TYPE-ENGINE-MAP.tsv` (this folder) and `work/engine/decode/rs/ext-refs-1800.tsv`.

## How to read it

- A function that names an extension is a **lead** (INFERRED role) until decoded: it may be a reader, a resolver, a path builder, a debug/tool path or a crash-report list.
- **Load-request functions** are the 41 callers of the engine's async resource request `sub_141f78490` (43 call sites, PROVEN in Binary Ninja view_3). Each is one resource type's resolver/loader; an extension named inside one of them is the strongest lead.
- No exe string for an extension does **not** mean the engine ignores it: most paths come from game data (asset XML, `.cfg`, island documents) and reach a generic resolver. Those need the data reference chain (next step).
- Short tokens (`.0`, `.1`, `.2`, `.3`, `.g`) match version numbers and format strings as well as files; they are listed, not filtered.

## 1. Every extension in the archives

| ext | files | exe strings | functions naming it | in a load-request function | sample string |
|---|---:|---:|---:|---|---|
| `.dds` | 160,543 | 21 | 15 | - | `data/graphics/effects/sky/daytimes/panorama_noon_diffuse.dds` |
| `.wem` | 70,997 | 1 | 1 | - | `%u.wem` |
| `.fxo` | 56,832 | 2 | 6 | - | `.fxo` |
| `.ctt` | 52,547 | 1 | 3 | `0x141dcfb40` | `.ctt` |
| `.tmc` | 26,339 | 1 | 3 | `0x141dde030` | `%ls%d/%d%s%d.tmc` |
| `.rdm` | 23,856 | 4 | 4 | - | `.rdm` |
| `.ifo` | 10,207 | 1 | 3 | - | `.ifo` |
| `.cfg` | 7,928 | 1044 | 12 | `0x141e59210` | `data/graphics/portraits/narrative/campaign_portrait_01/campaign_portra` |
| `.bfg` | 7,886 | 1 | 2 | `0x141e59210` | `.bfg` |
| `(none)` | 6,953 | 0 | 0 | - | - |
| `.brp` | 3,438 | 1 | 2 | `0x141e91ed0` | `.brp` |
| `.prp` | 3,419 | 4 | 9 | `0x141e91ed0` | `.prp` |
| `.py` | 2,193 | 3 | 0 | - | `Injected by bindings_debug.py` |
| `.pyc` | 2,151 | 0 | 0 | - | - |
| `.fc` | 2,018 | 4 | 5 | - | `.fc` |
| `.xml` | 1,994 | 30 | 22 | `0x141e55bb0`, `0x141e8ee40` | `.xml` |
| `.png` | 994 | 45 | 27 | - | `icon.png` |
| `.json` | 904 | 10 | 23 | - | `activations.json` |
| `.data` | 695 | 5 | 3 | - | `d.data` |
| `.rdp` | 307 | 0 | 0 | - | - |
| `.a7minfo` | 301 | 1 | 2 | `0x141188cf0` | `.a7minfo` |
| `.a7m` | 301 | 1 | 2 | `0x141188cf0` | `.a7m` |
| `.a7me` | 258 | 0 | 0 | - | - |
| `.txt` | 246 | 10 | 7 | - | `data/config/game/vanilla.txt` |
| `.dectest` | 143 | 0 | 0 | - | - |
| `.a7tinfo` | 93 | 1 | 0 | - | `s.a7tinfo` |
| `.a7te` | 93 | 0 | 0 | - | - |
| `.a7t` | 93 | 1 | 8 | `0x1411892f0` | `.a7t` |
| `.bk2` | 92 | 1 | 2 | - | `.bk2` |
| `.fx` | 89 | 74 | 39 | `0x141e7acc0`, `0x141e8ee40` | `.fx` |
| `.fxh` | 67 | 21 | 22 | - | `.fxh` |
| `.bnk` | 59 | 3 | 10 | - | `.bnk` |
| `.js` | 35 | 0 | 0 | - | - |
| `.lua` | 31 | 8 | 10 | - | `data/script/benchmark/benchmark.lua` |
| `.portraitcamleft` | 30 | 0 | 0 | - | - |
| `.ani` | 30 | 1 | 1 | - | `.ani` |
| `.portraitcamright` | 27 | 0 | 0 | - | - |
| `.portraitcam` | 26 | 0 | 0 | - | - |
| `.pem` | 25 | 1 | 0 | - | `/../cert.pem` |
| `.exe` | 21 | 18 | 12 | - | `.exe` |
| `.ttf` | 18 | 0 | 0 | - | - |
| `.css` | 18 | 0 | 0 | - | - |
| `.bin` | 17 | 5 | 5 | - | `/lang.lm.bin` |
| `.html` | 16 | 2 | 0 | - | `/index.html` |
| `.less` | 14 | 0 | 0 | - | - |
| `.gif` | 14 | 2 | 0 | - | `.gif` |
| `.checksum` | 14 | 1 | 1 | - | `.checksum` |
| `.pfx` | 12 | 3 | 2 | `0x141e85590` | `data/config/engine/posteffects/post/default_post_gui.pfx` |
| `.fxb` | 12 | 0 | 0 | - | - |
| `.md` | 9 | 0 | 0 | - | - |
| `.rst` | 8 | 0 | 0 | - | - |
| `.bik` | 8 | 1 | 2 | - | `.bik` |
| `.au` | 8 | 0 | 0 | - | - |
| `.0` | 6 | 104 | 32 | - | `.0` |
| `.zip` | 5 | 8 | 6 | - | `.zip` |
| `.wav` | 5 | 0 | 0 | - | - |
| `.ttc` | 5 | 0 | 0 | - | - |
| `.mem_bnk` | 5 | 0 | 0 | - | - |
| `.aiff` | 5 | 0 | 0 | - | - |
| `.pck` | 4 | 0 | 0 | - | - |
| `.def` | 4 | 0 | 0 | - | - |
| `.bat` | 4 | 2 | 2 | - | `.bat` |
| `.woff2` | 3 | 0 | 0 | - | - |
| `.woff` | 3 | 0 | 0 | - | - |
| `.svg` | 3 | 1 | 0 | - | `.svg` |
| `.map` | 3 | 0 | 0 | - | - |
| `.eot` | 3 | 0 | 0 | - | - |
| `.aifc` | 3 | 0 | 0 | - | - |
| `.whl` | 2 | 0 | 0 | - | - |
| `.vbs` | 2 | 0 | 0 | - | - |
| `.pickle` | 2 | 0 | 0 | - | - |
| `.ini` | 2 | 4 | 4 | - | `engine.ini` |
| `.gitignore` | 2 | 0 | 0 | - | - |
| `.eslintrc` | 2 | 0 | 0 | - | - |
| `.db` | 2 | 2 | 1 | - | `maindata/checksum.db` |
| `.dat` | 2 | 1 | 1 | - | `data/config/engine/imageinfos/imageinfos.dat` |
| `.csv` | 2 | 0 | 0 | - | - |
| `.yml` | 1 | 0 | 0 | - | - |
| `.xbm` | 1 | 0 | 0 | - | - |
| `.webp` | 1 | 0 | 0 | - | - |
| `.voc` | 1 | 0 | 0 | - | - |
| `.types` | 1 | 0 | 0 | - | - |
| `.tmpl` | 1 | 0 | 0 | - | - |
| `.tiff` | 1 | 0 | 0 | - | - |
| `.tar` | 1 | 0 | 0 | - | - |
| `.sp` | 1 | 0 | 0 | - | - |
| `.sndt` | 1 | 0 | 0 | - | - |
| `.sgi` | 1 | 0 | 0 | - | - |
| `.sample` | 1 | 0 | 0 | - | - |
| `.ras` | 1 | 0 | 0 | - | - |
| `.pyw` | 1 | 0 | 0 | - | - |
| `.pypredef` | 1 | 0 | 0 | - | - |
| `.ps1` | 1 | 0 | 0 | - | - |
| `.ppm` | 1 | 0 | 0 | - | - |
| `.portraitcamlef` | 1 | 0 | 0 | - | - |
| `.pgm` | 1 | 0 | 0 | - | - |
| `.pbm` | 1 | 0 | 0 | - | - |
| `.params` | 1 | 1 | 1 | - | `feat.params` |
| `.out` | 1 | 0 | 0 | - | - |
| `.jpg` | 1 | 6 | 3 | - | `icon.jpg` |
| `.ico` | 1 | 0 | 0 | - | - |
| `.icns` | 1 | 0 | 0 | - | - |
| `.hcom` | 1 | 0 | 0 | - | - |
| `.g` | 1 | 11 | 8 | - | `<%s.g%05d>` |
| `.fish` | 1 | 0 | 0 | - | - |
| `.exr` | 1 | 0 | 0 | - | - |
| `.dll` | 1 | 83 | 17 | - | `kernel32.dll` |
| `.dict` | 1 | 1 | 0 | - | `/lang.dict` |
| `.ctypes` | 1 | 0 | 0 | - | - |
| `.csh` | 1 | 0 | 0 | - | - |
| `.crl` | 1 | 1 | 0 | - | `d.crl` |
| `.bmp` | 1 | 1 | 2 | - | `.bmp` |
| `.aif` | 1 | 0 | 0 | - | - |
| `.a6cam` | 1 | 0 | 0 | - | - |
| `.8svx` | 1 | 0 | 0 | - | - |
| `.3` | 1 | 10 | 11 | - | `TLSv1.3` |
| `.2` | 1 | 13 | 8 | - | `TLSv1.2` |
| `.1` | 1 | 24 | 31 | - | `127.0.0.1` |

## 2. The 41 load-request functions (callers of `sub_141f78490`) and the extensions they name

| function | extensions named in it | status |
|---|---|---|
| `0x1408c39b0` | - (path comes from its caller / data) | NOT decoded |
| `0x140ca6220` | - (path comes from its caller / data) | NOT decoded |
| `0x141188cf0` | `.a7m`, `.a7minfo` | island MapInfo load (decoded, section 3) |
| `0x1411892f0` | `.a7t` | `.a7t` -> `.a7tinfo` swap (decoded); template element reader NOT decoded |
| `0x141c35170` | - (path comes from its caller / data) | quality index (decoded) |
| `0x141c5d760` | - (path comes from its caller / data) | NOT decoded |
| `0x141db5130` | - (path comes from its caller / data) | NOT decoded |
| `0x141db5c30` | - (path comes from its caller / data) | NOT decoded |
| `0x141dbeb20` | - (path comes from its caller / data) | NOT decoded |
| `0x141dcfb40` | `.ctt` | NOT decoded |
| `0x141dde030` | `.tmc` | NOT decoded |
| `0x141dece80` | - (path comes from its caller / data) | TMMU drain (decoded, ledger) |
| `0x141e51500` | - (path comes from its caller / data) | NOT decoded |
| `0x141e55bb0` | `.xml` | NOT decoded |
| `0x141e59210` | `.bfg`, `.cfg` | .cfg + .bfg resolver (decoded: EngineModelResolver) |
| `0x141e7acc0` | `.fx` | NOT decoded |
| `0x141e7e190` | - (path comes from its caller / data) | NOT decoded |
| `0x141e7ee70` | - (path comes from its caller / data) | NOT decoded |
| `0x141e7f6f0` | - (path comes from its caller / data) | NOT decoded |
| `0x141e7fa10` | - (path comes from its caller / data) | NOT decoded |
| `0x141e80440` | - (path comes from its caller / data) | NOT decoded |
| `0x141e84d10` | - (path comes from its caller / data) | NOT decoded |
| `0x141e85590` | `.pfx` | NOT decoded |
| `0x141e8ee40` | `.fx`, `.xml` | NOT decoded |
| `0x141e91ed0` | `.brp`, `.prp` | .prp + .brp resolver (decoded: EngineModelResolver) |
| `0x141e92a90` | - (path comes from its caller / data) | NOT decoded |
| `0x141e98f90` | - (path comes from its caller / data) | NOT decoded |
| `0x141ebc2b0` | - (path comes from its caller / data) | texture quality re-resolve (decoded) |
| `0x141ec0ee0` | - (path comes from its caller / data) | texture request (decoded: EngineTextureResolver) |
| `0x141ee47e0` | - (path comes from its caller / data) | NOT decoded |
| `0x141f312f0` | - (path comes from its caller / data) | NOT decoded |
| `0x141f78140` | - (path comes from its caller / data) | NOT decoded |
| `0x141fbefc0` | - (path comes from its caller / data) | NOT decoded |
| `0x14203b760` | - (path comes from its caller / data) | NOT decoded |
| `0x142046dc0` | - (path comes from its caller / data) | NOT decoded |
| `0x1420470c0` | - (path comes from its caller / data) | NOT decoded |
| `0x142048260` | - (path comes from its caller / data) | NOT decoded |
| `0x1421a1c6a` | - (path comes from its caller / data) | NOT decoded |
| `0x142533110` | - (path comes from its caller / data) | NOT decoded |
| `0x14277a430` | - (path comes from its caller / data) | NOT decoded |
| `0x14427ca20` | - (path comes from its caller / data) | NOT decoded |

### Load-request functions: summary and per-function evidence

_Merged from `docs/anno1800/engine/ANNO1800-LOAD-REQUEST-FUNCTIONS.md` on 2026-12-01; content unchanged except heading levels._

Source: Binary Ninja MCP, view_3 (Anno1800.exe), read-only. Call shape:
`sub_141f78490(ctx, path, owner, kind, target, flags, mode)`; columns below are (kind, flags, mode).
Already-decoded callers (textures 0x141ec0ee0, .cfg/.bfg 0x141e59210, .prp/.brp 0x141e91ed0) are not repeated.
The full callsite list of sub_141f78490 (43 sites) was taken from bn_function_callers; arguments were read from the
instruction bytes just before each `call` (r9d = kind, `[rsp+0x28]` = flags, `[rsp+0x30]` = mode).

Labels: PROVEN = read in the code; INFERRED = suggested, reason given; UNKNOWN = not determined, what was checked is listed.

### Summary

| function | resource type | extensions | kind, flags, mode | label |
| --- | --- | --- | --- | --- |
| 0x1408c39b0 | path from object returned by sub_142026290 (+0xc0) | - | 0, 0x60, 0 | UNKNOWN type |
| 0x140ca6220 | graphics config (TZI object); caller enumerates `data/graphics/*.cfg` | .cfg | 0, 0x70, 0 | INFERRED (path built by sub_140ca8960, not read) |
| 0x141188cf0 | animation | .a7m -> .a7minfo | arg5^1 (0/1), 0x70, 0 | PROVEN |
| 0x1411892f0 | anim tree/set (VMT) | .a7t -> .a7tinfo | (arg5^1)+2 (2/3), 0x70, 0 | PROVEN |
| 0x141c5d760 | re-request of every entry of a global manager's map (+0x1e0), path entry+0x60 | - | 0, 0x61, 3 | UNKNOWN type |
| 0x141db5130 | shader sources by wildcard | *.fx, *.fxh | 0, 0x69, 3 | PROVEN |
| 0x141db5c30 | shader includes by wildcard | *.fxh | 0, 0x69, 3 | PROVEN |
| 0x141dbeb20 | path passed through from sub_141c63b60 (NFW/ZKS object) | - | 0, 0x70, 0 | UNKNOWN type |
| 0x141dcfb40 | terrain tile | .ctt | 0, 0x70, 1 | PROVEN |
| 0x141dde030 | terrain tile | .tmc | 0, 0x70, 0 | PROVEN |
| 0x141e51500 | path-keyed cache (map, pooled 0xb0 objects) | - | 0, 0x60, 0 | UNKNOWN type |
| 0x141e55bb0 | config XML | unit_scales.xml | 0, 0xd, 3 | PROVEN |
| 0x141e7acc0 | shader effects | data/shaders/fx/*.fx | 0, 0x71, 3 | PROVEN |
| 0x141e7e190 | path-keyed cache, BAAF class | - | 0, 0x60, 0 | UNKNOWN type |
| 0x141e7ee70 | per-LOD file (LOD 0..4) | `_lod0.` -> `_lodN.` | LOD+1, arg3\|0x60, 0 | PROVEN path; mesh INFERRED |
| 0x141e7f6f0 | deferred queue flush of 0x141e7fa10 (queue +0xb8/+0xc0, flag +0x110) | - | 1, 0x60, 0 | UNKNOWN type |
| 0x141e7fa10 | path-keyed cache, pooled 0xf0 objects; same manager as 0x141e7ee70/0x141e7f6f0 | - | 1, arg4\|0x60, arg4?3:0 | UNKNOWN type |
| 0x141e80440 | path-keyed cache | - | 2, 0x70, 0 | UNKNOWN type |
| 0x141e84d10 | post-effect by id | .pfx | 0, 0xd, 3 | INFERRED |
| 0x141e85590 | post-effects | data/config/engine/posteffects/*.pfx | 0, 0x60, 0 | PROVEN |
| 0x141e8ee40 | compute shader | prop_visibility.fx | 0, 0xd, 3 | PROVEN (ext) |
| 0x141e92a90 | per-LOD loop (5 slots) | - | LOD+2, arg3\|0x60, arg3?3:0 | INFERRED LOD resource |
| 0x141e98f90 | map walk over arg1[0x30] (virtual, no callers) | - | 1, 0x72, 0 | UNKNOWN type |
| 0x141ee47e0 | path-keyed cache (arg1[0xb]) creating render object (sub_141ebdc40) | - | 0, 0x60, 0 | UNKNOWN type |
| 0x141f312f0 | file by path, registered by post-effect id | .pfx | 0, 0xd, 3 | INFERRED |
| 0x141f78140 | generic wrapper | any | caller's kind, arg6\|0x60, arg6&1?3:arg7 | PROVEN |
| 0x141fbefc0 | file at arg2+0x48 (virtual, no callers) | - | 0, 0xd, 3 | UNKNOWN type |
| 0x14203b760 | path at object+0xb8, object at +0x15f8 | - | 0, 0x70, 0 | UNKNOWN type |
| 0x142046dc0 | two paths from asset property 0x398 (strings +0x20, +0x18) | - | 3, 0x70, 0 | INFERRED asset-defined file |
| 0x1420470c0 | creates 0x5768-byte object from path | - | 2, 0x70, 2 | UNKNOWN type |
| 0x142048260 | re-request of path at +0xd8 after CRC64 update | - | 1, 0x70, 0 | UNKNOWN type |
| 0x1421a1c6a | not a real function: its callsite is 0x14203b7d4, inside 0x14203b760 | - | (see 0x14203b760) | PROVEN mis-split |
| 0x142533110 | path from asset GUID 0x7a1ec (500204), char* at +0x128 | - | 0, 0x60, 0 | UNKNOWN type |
| 0x14277a430 | job dispatcher (virtual, no callers) | - | 0, 0x60, 0 | UNKNOWN type |
| 0x14427ca20 | lower-cased path with cache check | - | 0, 0x70, 0 | UNKNOWN type |

### Per-function evidence

#### 0x1408c39b0
Call 0x1408c3ae4: r9d=0, flags 0x60, mode 0, ctx `data_1462da2d8`. Path = sub_140232b70(obj+0xc0), obj from sub_142026290. Callers 0x1408bff90 (calls it when `+0x10c == -1`, next to sub_1408c3bc0 for `+0x118`), 0x1408c0a10. Type UNKNOWN.

#### 0x140ca6220
Call 0x140ca62fb (0, 0x70, 0). Allocates 0x3f8 TZI object. Caller 0x140ca6530 enumerates `u"data/graphics/*.cfg"` (sub_1400c79a0) and calls it once per file. Request path comes from sub_140ca8960(result) (not read), so .cfg is INFERRED.

#### 0x141188cf0
`u".a7m"` -> `u".a7minfo"` (sub_1400525b0); call 0x141188e46 (arg5^1, 0x70, 0). The sync branch loads directly via sub_1411710e0.

#### 0x1411892f0
Loop replaces `u".a7t"` with `u".a7tinfo"`; object 0xc0 bytes, VMT vtable; call 0x14118949d ((arg5^1)+2, 0x70, 0).

#### 0x141c5d760
Call 0x141c5d7fc (0, 0x61, 3). Disasm: rbp = global pointer (`mov rbp,[rip+..]` at 0x141c5d77a), map at rbp+0x1e0, owner r8 = rsi = rbp+8 (BN showed null), ctx r14 = another global. Caller 0x141c46150. Type UNKNOWN.

#### 0x141db5130 / 0x141db5c30
Wildcard enumeration, map lookup `arg1[8]`, call 0x141db53b0 / 0x141db5eb0 (0, 0x69, 3). Callers 0x141e9b040 (`data/shaders/fx/` + `*.fx`, `data/shaders/include/` + `*.fxh`) and 0x141e97d00 (`include/` + `*.fxh`).

#### 0x141dbeb20
Call 0x141dbee79 (0, 0x70, 0). Caller 0x141c63b60 only wraps a `char*` arg3 into a string; it does not show the extension. Type UNKNOWN.

#### 0x141dcfb40 / 0x141dde030
`u"%ls%d/%d%s%d%s"` + `u".ctt"`, call 0x141dcfcbe (0, 0x70, 1). `u"%ls%d/%d%s%d.tmc"`, call 0x141dde150 (0, 0x70, 0).

#### 0x141e51500 / 0x141e7e190
Same template: normalise path, map lookup, pooled object, request. Calls 0x141e51a7c and 0x141e7e6aa, both (0, 0x60, 0). Callers 0x14f915650 (obfuscated, compares "Line") and 0x141c8b9f0 (`arg1[8] = sub_141e7e190(arg1, &arg1[3])`). Type UNKNOWN.

#### 0x141e55bb0
`u"data/config/engine/unit_scales/unit_scales.xml"`, call 0x141e55ca6 (0, 0xd, 3).

#### 0x141e7acc0
`u"data/shaders/fx/*.fx"`, call 0x141e7b592 (0, 0x71, 3).

#### 0x141e7ee70 / 0x141e7fa10 / 0x141e7f6f0 / 0x141e92a90
0x141e7ee70: path sub_141e7ec80(name, LOD) replaces `u"_lod0."`; call 0x141e7f039 (LOD+1, arg3|0x60, 0).
0x141e7fa10: pooled 0xf0 objects (pool at +0x70). When arg4==0 and flag +0x110 was set, it queues (path, object) in vector +0xb8/+0xc0. Otherwise call 0x141e800dc (1, arg4|0x60, arg4?3:0). Callers 0x141cb5ff0 (`+0x88 = sub_141e7fa10(0, +0x68, 1, 0)`), 0x141cb6a60, 0x141e80f90.
0x141e7f6f0 pops that queue: call 0x141e7f783 (1, 0x60, 0).
0x141e92a90: same 5-slot LOD scan, call 0x141e92d06 (r9d = ebx+2, flags r12d|0x60, mode r12?3:0).
None of these show an extension. Mesh is INFERRED from `_lodN` only.

#### 0x141e80440
Call 0x141e809ec (2, 0x70, 0). Only caller 0x14f9c75a0 is in the obfuscated region. Type UNKNOWN.

#### 0x141e84d10 / 0x141e85590 / 0x141f312f0
0x141e85590 enumerates `u"data/config/engine/posteffects/*.pfx"`, creates `.?AVBABN` per id (sub_141e84ef0). Call 0x141e8582f (0, 0x60, 0).
0x141e84d10 call 0x141e84e3f (0, 0xd, 3) on sub_141e85380(id). 0x141f312f0 call 0x141f31368 (0, 0xd, 3) and registers sub_141e84ef0(path).
.pfx for these two is INFERRED: they share the id function, and I found no extension in them.

#### 0x141e8ee40
`u"data\\shaders\\fx\\prop_visibility.fx"` (sub_141e9b9b0); call 0x141e8f7e0 (0, 0xd, 3) with ctx `data_` global. That request is not shown to load the .fx.

#### 0x141e98f90
Call 0x141e99299 (1, 0x72, 0). No direct callers (vtable). Type UNKNOWN.

#### 0x141ee47e0
Map `arg1[0xb]` miss → sub_141ebdc40 render object; call 0x141ee4997 (0, 0x60, 0). Caller 0x141e438b0 passes a wide string at record+0xc94 (records 0xfb8 bytes, pool in +0x10..+0x40). Caller 0x141ee4120 not read. Type UNKNOWN.

#### 0x141f78140
Wrapper: `sub_141f78490(arg1, path, arg3, arg4, arg5, arg6|0x60, (arg6&1)?3:arg7)`.

#### 0x141fbefc0
State `+0x68` in {1,4}; call 0x141fbf022 (0, 0xd, 3). No direct callers. Type UNKNOWN.

#### 0x14203b760 / 0x1421a1c6a
Call 0x14203b7d4 (0, 0x70, 0) on rdi+0xb8, rdi = `+0x15f8`. BN lists 0x1421a1c6a as a caller at the same callsite 0x14203b7d4. 0x1421a1c6a has register/stack-only arguments, which shows it is a mis-split block. The real enclosing function is 0x14203b760. Callers 0x1400df2d0 and 0x140a67a90 (not read).

#### 0x142046dc0 / 0x1420470c0 / 0x142048260
One object family (path at +0xd8, second string at +0xf8).
0x142046dc0 fills both strings via sub_142039e80/ef0. These look up an asset by id (vfunc +0x18), then property 0x398 (sub_142033a90), and take the strings at +0x20/+0x18. Call 0x142047084 (3, 0x70, 0).
0x1420470c0: call 0x14204735a (2, 0x70, 2).
0x142048260: CRC64 (table data_1451fac20), call 0x1420484dc (1, 0x70, 0).
Callers of 0x142046dc0: 0x140a69160 (logs "DataUnloadEvent") and 0x142047430 (queue pump).
The file type is not named in the code. "Asset-defined file" is INFERRED from property 0x398.

#### 0x142533110
Asset GUID 0x7a1ec (500204) → sub_14201ed90 → char* at +0x128 → wide path (sub_142428c60). Call 0x1425331d3 (0, 0x60, 0). No direct callers. Type UNKNOWN (asset 500204 not checked against game data).

#### 0x14277a430
Call 0x14277a7da (0, 0x60, 0). No direct callers. Type UNKNOWN.

#### 0x14427ca20
Call 0x14427cef5 (0, 0x70, 0). Caller 0x14427dae0 passes the path at arg1+0x78. Type UNKNOWN.

## 3. Island files (`.a7t`/`.a7tinfo`, `.a7m`/`.a7minfo`, `_gamedata` pages): how the engine picks, loads and places an island

Anno 1800 only (Anno1800.exe, Binary Ninja view_1), decoded 2026-12-01 by Claude. Evidence labels: **PROVEN** (exe code
read, address given), **INFERRED** (what suggests it), **UNKNOWN**, **NOT PRESENT**. Viewer status: **EXACT / CLOSE /
APPROXIMATE / MISSING**. Engine class names come from the exe's own log/profiler strings (`rdgs::CMapGenerator::...`).

### Stage table

| # | Stage | Engine location | Inputs → outputs | Runs | Evidence | Viewer |
|---|---|---|---|---|---|---|
| 1 | Session map template | `.a7t` → `.a7tinfo` swap `0x1411892f0`; MapTemplate assets (`TemplateFilename`, `EnlargedTemplateFilename`, `TemplateRegion`) | session asset → `.a7tinfo` elements (`Position`, `MapFilePath`, `Rotation90`, `IslandLabel`, `RandomIslandConfig`, `MineSlotMapping`, `FertilityGuids`) | session creation | PROVEN (swap); element reading INFERRED from shipped data | CLOSE: `SessionDayTime` reads the templates for roles, placement and region; the viewer opens one island and does not run the generator |
| 2 | Island database: random pool | `sub_141188490` iterates the assets of template id `0x1c7` (RandomIsland) | `RandomIsland/FilePath` (UTF-16; a path holding `\|` is cut there) → exists check `sub_140080500` → config `sub_141179780` → MapInfo load | session creation (waits while the async DB state `+0x118` is not 3) | PROVEN | not run (no session); its fields drive File > Island versions |
| 3 | Pool config from the asset | `sub_141179780` | RandomIsland property (`sub_1423583b0` reader: `+0x10` FilePath, `+0x18` IslandRegion mask, `+0x1c` IslandDifficulty mask, `+0x20` IslandType mask, `+0x24` ThirdPartyParticipant, `+0x28` IslandBaseName, `+0x30` IslandSubRegion, `+0x34` ForcedRotation, `+0x36` AvoidIslandMoving, `+0x38` AllowedGameType, `+0x40` AllowedIslandTemplateLabel) → record `+0x60..+0x78` masks, `+0x80` base name, `+0xa0` template label (`sub_14116fdf0`) | per pool island | PROVEN | EXACT for the base name (below) |
| 4 | **Island base name** | `sub_141179780` | `IslandBaseName` when not empty, else the asset `Standard/Name` (`sub_141ffa5b0` → `+0x18`) cut before the first `"_river"` (`lea rdx` at `0x1411798c2`, find at `0x141179908`, kept only when the position is > 0: `test edi,edi / jle` at `0x14117991a`) | per pool island | PROVEN | EXACT: `SessionDayTime.ReadRandomIsland`, the `"_river"` text read from the exe at run time (`EngineConstant.LeaString`) |
| 5 | Enum tables | `0x14519ced0` IslandRegion (8), `0x1452d0ff0` IslandDifficulty (2), `0x1452d11e8` IslandType (6) | names → bit index | reader | PROVEN: `Meta, Moderate, Colony01, Arctic, Africa, Mod1, Mod2, Mod3` / `Normal, Hard` / `Normal, Starter, Decoration, ThirdParty, PirateIsland, CliffIsland` | shown as shipped text, not re-encoded |
| 6 | MapInfo (`.a7minfo`) load | `sub_141188cf0`: record `0x118` bytes (`sub_1411707a0`); sync `sub_1411710e0` (`.a7m` → `.a7minfo`, `sub_1400525b0`) or async request `sub_141f78490(.., arg5^1, 0x70, 0)` | `.a7m` path → MapInfo record (ActiveMapRect at `+0x50..+0x5c`) | per island | PROVEN | EXACT: `IslandCatalog.Read` uses the same `.a7m` → `.a7minfo` rule |
| 7 | Registration | `sub_141188fe0` | path map `db+0xa0` (insert only when the path is new: a second registration never replaces the first); pools by IslandType bit: Decoration → list `db+0x68`; ThirdParty → map `db+0x80` by participant (`+0x74`); PirateIsland → map `db+0x90` by participant; else → map `db+0x48` by size class `sub_1411713e0` (ActiveMapRect width/height against the 3 entries of asset `0x2f7`) | per island | PROVEN | not run |
| 8 | Template-file islands | `sub_14118a280` (lookup by path, else MapInfo load with base name `"pre_placed"`) | `MapFilePath` → record | session creation | PROVEN | the viewer opens such an island by its own record |
| 9 | Distribution order | `rdgs::CMapGenerator::DistributeIslands` `sub_14117c6f0` | template elements: fixed islands first (participant filter, "Added Island already placed in template"); starter slots beyond the allowed count turn normal; explicit islands `sub_14117d9c0`; random normal slots `sub_14117e400(.., 0)`; slot types 4 and 3 `sub_14117ebd0`; leftovers `sub_14117e400(.., 1)` | session creation | PROVEN (calls and order); slot-type names INFERRED | MISSING (no session generation in the viewer) |
| 10 | Random pick per slot | `sub_14117f590` | pool by slot size; drop candidates whose base name is already placed (set `+0x1438`); keep those matching slot type `+0x6c`, region `+0x60`, sub-region `+0x64`, game type `+0x70`, template label (`+0xa0`, slot label cut after its last `#`); difficulty `+0x68` → main pool, else "other difficulty" pool; already-placed records → "duplicate pool"; pick main, else other-difficulty, else duplicate, uniformly by `GetRandom` `sub_1411804a0` | per slot | PROVEN | MISSING (the viewer lists versions; it does not pick) |
| 11 | Add to slot | `rdgs::CMapGenerator::AddIsland` `sub_1411806f0` | rotation = template `Rotation90` 1..4 → 0..3, else `GetRandom(0,3)`; position from the slot; base name inserted in `+0x1438`, record in `+0x13b8` | per placed island | PROVEN | CLOSE: the session placement (`SessionDayTime.PlacementOf`) is read for fixed elements; rotation setter NOT FOUND for the island matrix |
| 12 | Island bundle | `.a7m` members `gamedata.data`, `rd3d.data` | FileDB documents | island load | PROVEN in earlier work (`GameLoader`) | EXACT path |
| 13 | Terrain pages | `FUN_141177b00`: `<bundle folder>/_gamedata/<bundle name>/`; `.ctt` `0x141dcfb40` (`%ls%d/%d%s%d%s`), `.tmc` `0x141dde030` | page folder → mesh/height pages | streaming | PROVEN | EXACT after 2026-12-01: `GameIsland.OpenCore` uses only this folder (the old all-pack fallback is removed; all 301 shipped islands have their pages there) |
| 14 | Placed objects | island `gamedata.data` placements → `assets.xml`; `Mesh/InitialVisibility`, `Mesh/OnlyVisibleInEditor` (`0x1422b25a0`) | object set of the record | island load | PROVEN | EXACT reader; the island stage (Options > Island stage) chooses what is drawn |
| 15 | Mine slots, fertilities, deco islands | `DistributeFertilitiesV2`, mine-slot randomization ("Island {}: Replace MineSlot Object ID {} with Mine GUID {}"), `DistributeDecorationIslands` | template `MineSlotMapping` / `FertilityGuids` → per-session mines and fertilities | session creation | PROVEN (strings + functions named); internals UNKNOWN | MISSING: the viewer shows the record's own mine slots, not the session's chosen mines |

**Visibility-transform state gate** (Binary Ninja reread 2026-12-02): `sub_141cca420` reads the transform's
`Conditions` at config +0x18. A zero condition is visible; otherwise it tests `dword [renderObject+0x34] & Conditions`
and hides the entry when the intersection is zero. This is separate from the island stage and
`Mesh/OnlyVisibleInEditor`. In run `d3591c89`, the 15 partial resident placements name `bucket_potato_01.prp`
under `VISIBILITY_TRANSFORM Conditions 2048`, while their current object mask is 0; those props are hidden by this
gate, not missing from the archive. `sub_141065f50` action kind 5 forwards two action values to
`sub_141c58f00`, whose direct object-state path performs a masked update at +0xac. The join from that action record
to the render-object mask at +0x34, and which gameplay action sets bit 2048 for these residents, remain NOT FOUND;
the static island viewer has no gameplay action to apply. Ghidra 12.3-DEV's read-only `verify` on
`sub_141cca420`, `sub_141065f50` and `sub_141c58f00` matches the Binary Ninja instruction streams; its imported
program SHA-256 matches `tools/Anno1800.exe` (`c323fd6be31bef2cfd30a80cc6585818ba01e99799dc48e47862ab5a150da1e7`).

### What this means for versions

- A **version** is a pool island that shares the engine base name (stage 4) with another: 42 groups in the shipped
  `assets.xml` (`<island>` + `<island>_river_01`), plus `scenario03_m_01` found only by folder (no RandomIsland asset links it).
- Stage 10 never places two islands with the same base name in one session, so a session holds one version of each
  island. Which one depends on the slot and the game settings (region, type, game type, difficulty, template label),
  then on `GetRandom`.
- **Nothing overwrites**: each version is its own `.a7m`, `.a7minfo` and `_gamedata/<own name>/` page folder; the
  registration (stage 7) keeps the first record for a path; the viewer opens a record by its exact path
  (`IslandCatalog.Find` matches the whole name) and its pages by stage 13 only.
- Template-file islands (all campaign islands) carry the base name `"pre_placed"` and are never chosen at random.

### Open

- Slot type numbering in stage 9 (values 1, 3, 4) against IslandType: INFERRED from the pool routing, not traced to the
  `.a7tinfo` reader.
- The meaning of `arg3+0x0c/0x0e/0x10/0x18` in stage 10 (session settings: region, sub-region, difficulty, game type):
  INFERRED from the bit widths (8, 2, 2, 3) matching the enum tables.
- Rotation matrix for the placed island (stage 11): `WorldIslandMap_AddIsland` 0x14f9918a0 calls
  `IslandTransform_Build` 0x141dea7c0 and copies the result to island `+0x30..+0x9f` (PROVEN 2026-12-02; see
  `ANNO1800-WATER-ENGINE-MAP.md` §2.5.3).

### How the engine organizes islands (2026-12-01, PROVEN unless marked)

- **MapInfo record** (`sub_141170980`, the `.a7minfo` reader; path rule `sub_1411710e0`: every `.a7m` in the path becomes
  `.a7minfo`, and a path without `.a7m` reads `<path>mapinfo.info`): `MapSize` +0x20 (valid only when both > 0),
  `DefaultSessionGUID` +0x28, `ActiveMapGrid` +0x30, `ActiveMapRect` +0x50 (x0, y0, x1, y1), `ObjectMetaInfo` +0xc0,
  `Version` +0x100.
- **Size class** (`sub_1411713e0`): asset 2002538 `MapGenerator/IslandSizes` (shipped Small 192, Medium 272, Large 384,
  MaxWidth/MaxHeight); the first of the three entries whose MaxWidth/MaxHeight hold the ActiveMapRect width (x1 - x0) and
  height (y1 - y0); none, or no asset: class 2. Random pools are keyed by it (`sub_141188fe0`).
- **Viewer** (`SessionDayTime.EngineGroup`, File > Open Island and the picker): pool island = `IslandRegion · size class ·
  IslandType`; template-placed island = the template's `TemplateRegion · template`. A MapTemplate asset without a region
  takes `properties.xml` `DefaultValues/MapTemplate/TemplateRegion` (`Meta`; the prologue and benchmark templates), the
  asset/template/default merge order being INFERRED as for `Mesh/InitialVisibility`. The pack/name-prefix grouping
  (audit VR-10) is removed. On the installed game all 301 records get a group; `scenario03_m_01` is named by no
  RandomIsland asset and no template (its `_river_01` version is the one a scenario template places).
- **Asset inheritance for RandomIsland**: `BaseAssetGUID X` = a new asset starting from X's values (own GUID and Name);
  `ScenarioBaseAssetGUID X` = asset X itself with the stated values replaced, inside that pack only. Example: the eoy21
  pack points asset 140786 (`colony01_d_01`, Colony01 Decoration) at `colony01_dggj_02.a7m`, so that file is a version of
  `colony01_d_01`; `colony01_dggj_03..11` inherit region/type/difficulty from 140786 but keep their own names. The
  reader keeps scenario overrides in a per-pack overlay, so a pack never changes the main game's record.

### Placed objects: graphic, skin, position, orientation (2026-12-01)

- **Graphic file** (`sub_140ca60e0`, PROVEN; callers pass the GUID and a packed skin-index/variation pair, e.g.
  `sub_140b2bc10` with `[obj+0xa0]`): no `Object` property (id `0x159`, getter `sub_14200fb90`) -> another property's
  single filename (`sub_142010d90` +0x18, not decoded); skin index > 0 -> skin GUID = `Object/Skins/SkinList` entry
  (`sub_140ab28d0`: index 0 = own GUID, n = list[n-1]) -> that `Skin` asset's `SkinVariations[variation]`, nothing when the
  variation is not below their count; skin index 0 -> `Object/Variations[variation]` below the count, else
  `[variation % count]`, the variation unsigned 32-bit. The island object reader (`sub_140c102a0`) reads `Variation` (+0x38)
  and turns `SkinGuid` into the 1-based SkinList position (`sub_140ab30a0`; not in the list -> 0 and the default
  variations). Viewer: `IslandAssetIndex.ResolveGraphic` (EXACT for the rule; skin asset records are read with the placed
  GUIDs). Audit VR-11 resolved; the former "SkinGuid selection is not resolved" gap is closed.
- **Object property layout** (`sub_1422fe460` reader, `sub_1422fe370` copy): `Type` +0x10 (7 names at `0x1452c50e8`),
  `Variations` +0x18 (Item/Filename, VectorElement/InheritedIndex), `Skins` -> +0x48 list, then AssignDefaultParticipant,
  DefaultParticipant, AddToObjectGroups, AddToEditorObjectGrid, PlacableInEditor, SelectableInEditor,
  IgnoreForMinimapGeneration, LoadFromDemoSavegame, LoadFromDemoMap.
- **Position**: on island load (`sub_140c102a0`) the object's `Position` goes through the island transform (`sub_14072b8a0`); **[Job 200, confirmed 2026-12-29: same transform on save (0x140c102a0 calls 0x14072b8a0; Direction adds area yaw 0x14072bc00 and wraps [0,2pi)); formula and full record field order in ANNO1800-OBJECT-STATE-MAP.md "Job 200".]**
  an asset with the `Collectable` property (id `0x17b`, getter `sub_142011d90`, class vtable `0x1452a8cf8`) first has x and z
  set to `floorf(v) + [0x14550d700]` (0.5; `addss` at 0x140c10c16 / 0x140c10c2f). Viewer: applied in
  `IslandPlacementAssets` (constant read from the exe), the property found on the asset's own Values or its template's
  Properties (`AssetMeshVisibility.HasProperty`).
- **Direction**: read with default 0 and rotated by the island transform (`sub_14072bc00`), stored at object +0x4c.
- **Mesh component** (`sub_141067810`, load branch): `Scale` default 1.0; `Orientation`, when stated, is read into +0x30 and
  rotated by the island transform (`sub_14072bc40`). With no `Orientation` the component keeps its constructor value: the
  Mesh constructor `sub_1410640a0` copies the 16 bytes at `0x145e64e78` (identity 0, 0, 0, 1) into +0x30 and sets Scale
  +0x40 = 1.0. The render description `sub_1410663d0` takes position from the owner object (+0x40/+0x48), rotation from
  mesh +0x30 and scale from mesh +0x40; `Direction` does not enter the mesh rotation. Viewer: the missing-Orientation
  fallback is that constructor value read from the exe (instruction checked at 0x141064142); the former yaw-from-Direction
  rule is removed (audit AP-14). No other writer of mesh +0x30 was found on the load path (INFERRED complete).

### Campaign islands: versions and stages (2026-12-01)

_Merged from `docs/evidence/ANNO1800-CAMPAIGN-STAGES-2026-11-29.md` (that file had only this correction; the original 2026-11-29 note was removed in commit 1d7a117 and is wrong where this section disagrees)._

**No campaign island ships a second stage; the stages are inside each record.**

Checked against the shipped data (map templates decoded with `SequenceCore --archive-cat` + `--doc-text` /
`--doc-save-all`, island records with `--dump-island`, asset fields from `assets.xml`).

**The burnt island is not a later stage of Izabel's island.** `campaign_chapter03_colony01.a7tinfo` places both at
once, at different positions: `Campaign_SA_IzabelIsland` (pool `colony01_3rdparty05_01`) at **(832,752)** and
`Campaign_SA_IzabelBurntIsland` (`campaign_colony01_burnt_island_01`) at **(608,872)**. Section 2's "two stages of
the same story island" is wrong: they are two islands on the same map.

**Every campaign folder holds one island file.** The shipped index has 301 `.a7m` files in 258 folders; the 43
folders with two files are all `<island>` + `<island>_river_01` pool islands (42 linked by the asset field
`RandomIsland/IslandBaseName`, plus `scenario03_m_01`). No campaign island has a sibling file, and no campaign island
has a `RandomIsland` asset.

**Why the campaign islands look like "after the war".** That is how they are authored for the chapter start:

| island | objects | hidden at start (`Mesh/InitialVisibility 0`) | authored war look |
|---|---:|---|---|
| `campaign_moderate_player01_01` | 466 | 95: 24 interactive ruins (`CQO_Ruins*`), 41 collectables, `CO_Tunnel_Entrance01`, 28 mining work-area slots | each ruin placed twice at the same spot and variation: `CQO_RuinsA` (hidden, interactive) + `CQO_RuinsA_Fake` (shown); both use `data/graphics/campaign/buildings/destruction/destruction_0*.cfg`; 842 `tree_dead_ground_01` props |
| `campaign_moderate_enemy01_01` | 4,748 | 33: rioters, refugees + rowboats, `CQO_FamilyMausoleum`, 22 slots | 807 `burned_trees/*` props |
| `campaign_colony01_burnt_island_01` | 324 | 0 | 368 `burned_trees/*` props |
| `campaign_colony01_atoll_01` | 219 | 6 hostages (`CQO_Jornalero_Hostages*`) | — |
| `campaign_colony01_prosperity_01` | 260 | 18: refugees, 14 slots | — |
| `campaign_colony01_la_isla_01` | 218 | 12 slots | — |
| `campaign_moderate_pyrphorians01` | 47 | 0 | — |
| `campaign_colony01_prologue` / `_deco` | 426 / 22 | 0 / 0 | — |

Props (`rd3d.data` `PropGrid`: Index, Position, Rotation, Scale, Color, AdaptTerrainHeight, Flags) carry no
visibility or stage field, so burnt trees and dead trees are part of every stage. The quest pieces are the only
staged content: a quest shows them with `ActionSetObjectVisibility` (for example selecting `CQO_RuinsA` shows
GUIDs 101353 and 101709 after 12 s).

**Viewer:** every placement is now resolved; `Options > Island stage` (`--stage everything|quest|start`) chooses
whether the objects the game hides are drawn (default `quest`: quest objects drawn, editor-only objects such as the
`CampaignBuildBlocker` placeholder cubes hidden; `everything` hides nothing). `File > Island versions` lists
the files `IslandBaseName` links to the open island (base / river).

### Terrain: rd3d header, mesh levels and what the viewer reads (2026-12-01, BN view of Anno1800.exe)

**rd3d `Terrain` header** - `rd3d::CTerrainIsland::SerializeBinary` `sub_141dd6890` calls `sub_141c72510(island+0xa4)`,
which reads, in order (struct offset = island offset - 0xa4; default in brackets):

| island | field | | island | field |
|---|---|---|---|---|
| +0xa4 | GridWidth | | +0xd0 | PageSize |
| +0xa8 | GridHeight | | +0xd4 | TintPageSize |
| +0xac | NodeSize | | +0xd8 | MinMeshLevel |
| +0xb0 | UnitScale (float) | | +0xdc | MaxMeshLevel [8] |
| +0xb4/+0xb8 | MaterialMapWidth/Height | | +0xe0 | NodesPerMeshCluster |
| +0xbc | MaterialIDBlockSize [4] | | +0xe4 | UsingSplitImageHeightMaps (bool) |
| +0xc0/+0xc4 | TintMapWidth/Height | | +0xe8 | HeightPageBorderTexels |
| +0xc8/+0xcc | GritMapWidth/Height | | +0xf0 | Flags |

Then the same function reads MaterialSetFileName (default `data/config/engine/material_sets/terra_01.xml`),
MaterialIDs2, MaterialAlphas2, TintsMap, GritMap2, SlushMap, ActiveMap, Tints, GritMap, AllNormalMapLevels,
TintMapLevels, CoarseHeightMap (generated by ray-casting when absent). Constructor defaults: `sub_141dd5980`.

**Finest mesh level** - `CreateTerrainQuadNode` `sub_141de21d0` (0x141de2237..0x141de2253):
`min = (sub_141eb74d0() && island+0xe4 UsingSplitImageHeightMaps) ? 0 : island+0xd8 MinMeshLevel`, `max = island+0xdc`.
`sub_141eb74d0` = CEngineSettings `[0x1462bc5e8]+0x179` != 0 and bit 2 of terrain-scene `[0x1462bc758]+0xb8` clear.
`+0x179` is written by the Terrain option applier `0x14f8dd560` (byte 1 of the `+0x178` word: tier 2 = 0x101,
tier 1 = 1, tier 0 = 0), so only the top Terrain tier lowers the floor to 0. The writer of `+0xb8` bit 2 is NOT FOUND
(the one byte-scan hit, `and byte [rbx+0xb8], 0xfb` at 0x144315457, is in an unrelated parser).
This `min` is the quadtree's build floor, not the node LOD currently selected for the camera: `sub_141de21d0`
continues the traversal and makes per-node decisions. The exact branch that selects the detailed bucket remains NOT FOUND
(below). Binary Ninja reread 2026-12-02 confirms the floor inputs at 0x141de2237..0x141de2253 and the gate's reads
at 0x141eb74e4/0x141eb7511; `tools/re-scan/pe/calls.py` finds the in-image callsites.

**Terrain passes** - colour `sub_141c39550`: bucket 2 -> technique 2 `TerrainDefaultDetailed` (Patch4, hsTerrain /
dsTerrain, fractional_odd up to 5, displaced by `cNodeHeightMap` = the `.ctt` page), bucket 0 -> 0 `TerrainDefault`,
bucket 1 -> 1 `TerrainDefaultSimple`; pre-pass `sub_141de4180` (skipped when `[0x1462d7748]+0x310` bit 15):
bucket 2 -> 6 `TerrainNormalsDepthDetailed`, buckets 0/1 -> 5 `TerrainNormalsDepth`; reflection `sub_141c39500`:
3 -> 7, 4 -> 8; shadow `sub_141c39400`. Which nodes go to bucket 2 is decided inside `sub_141de21d0` - NOT FOUND yet.

**Mesh pages on `ggj_l_01`** (meshes/0..9 = 144, 36, 9, 4, 1, 1, 1, 1, 1, 1 pages): levels 0 and 1 carry no geometry
(`Meshes/map/None` Vertices(0)/Indices(0) in every chunk) but do carry `GroundObjects` (one object per entry: ID,
FileName, PositionsXZ, RotationsY, Coverages - e.g. level-0 page 3x9 has 136, all underwater_plant_06/07); level 2 is
the first with geometry (4 WS nodes) and fewer ground objects (page 1x1: 27 batches). Level 9 is empty.

**Page sets (normal island +0x4c0, tint +0x5a0)** - configured by `sub_14f991d50` / `sub_14f9930f0` through
`sub_141dceec0`: +0x48 GridWidth, +0x4c GridHeight, +0x50 NodeSize, +0x58 UnitScale, +0x5c page size (PageSize /
TintPageSize), +0x60 format 0x21 (BC1), +0x65 = load `.ctt` (normal set with UsingSplitImageHeightMaps) instead of
`.dds`, +0x68 border (normal) / 0; folders island +0x530 `/normalmaps/`, +0x610 `/tintmaps/` (`sub_141dd7c70`).
Level entries (0x50 B, +0xb8) = {width, height, ...}: w0 = GridWidth / page size, then `(w+1)>>1` until 0
(24/12/6/3/2/1 on a 384 WS island). `BaseTextureData` (`sub_141dd0700` -> +0x90) is BC1 width x height blocks.
Lookup `sub_141dcfe00(set, out, node, ...)`: need = ceil(max(GridW, GridH) / NodeSize / 2^L) for node level L; the first
level with width <= need is requested (`sub_141dcfb40`, .dds via `sub_141ebca50` or .ctt via `sub_141f78490`); an absent
page walks to the next coarser level; with none, `sub_141dcf890` returns the set's +0xd0 texture (INFERRED: built from
BaseTextureData) or the 1x1 coarsest page. Session switch `sub_141e97340` preloads both sets' coarsest page.
Node draw `sub_141de4da0`: cbTerrainNode +0xf0..+0xfc = tint page offset/scale/ready, texture node +0xa0; TintPageSize <= 1
disables the streamed tint. `Terrain/TintsMap` (BC1, TintMapWidth/4 blocks per row) is uploaded whole by `sub_141ddac20`
- staged in the terrain scene's `[0x1462bc758]+0x1c8` texture and region-copied into the island's own texture at island
+0x4a8 (vtable +0x138); its shader name `cTerrainTintTex` is INFERRED. On `ggj_l_01`: TintsMap is one repeated block
(`1084ef7b00000000`, the neutral tint), tint BaseTextureData is real (99,247 distinct blocks), normal BaseTextureData
is all zero.

**Map images** - the game builds only `<bundle>/_gamedata/<name>/gamemapimage.png` (`sub_141177b00`), for the UI
(`sub_142696c10`, `sub_14274e1d0`, `sub_1427ea7c0`); the exe names neither `mapimage` nor `activemapimage` (editor
output). The viewer reads all of them in full and parses their headers (`IslandSceneLoader.ReadAllMapImages`).
Mesh levels 0/1/2 carry the same 1,222 ground-object positions (1,373 / 711 / 407 entries: finer nodes re-batch them).

**Viewer (2026-12-01):** reads all three rasters in full (`TerrainIslandRasters`); binds TintsMap as cTerrainTintTex for
props and plants; builds one tint atlas per shipped tint level (that level + coarser fill + tint base fallback) and binds
per terrain node the atlas of its engine tint level (`EngineTintPageLevel`, node L<=4 -> 0, 5 -> 1, 6 -> 2, 7 -> 3,
8 -> 4, 9 -> 5 on `ggj_l_01`); decodes mesh levels below the built floor in full and checks their ground objects
against the built level; applies the engine floor (top Terrain tier + UsingSplitImageHeightMaps -> 0, else
MinMeshLevel; terrain-scene +0xb8 bit 2 taken as clear, placeholder) and MaxMeshLevel (exe default 8, 0x141c72b70).

**Viewer read audit (run of 2026-12-01, trace.tsv)** - read in full: rd3d.data, gamedata.data, .a7m/.a7me/.a7minfo,
every `.ctt` (307/106/33/9/4/1), every `.tmc` geometry level 2..9, tint level 0 (440/440); opened only for a geometry
check: `.tmc` levels 0/1 (their ground objects are NOT read - the viewer takes ground objects from its finest geometry
level only); partly read: tint levels 1..5 (28/126, 7/35, 1/9, 0/4, 0/1 - the viewer draws level 0 everywhere);
never read: `mapimage*`, `gamemapimage*`, `activemapimage*` (.png/.dds; UI map images, no 3D consumer traced).

## 4. Model LOD streaming (`.rdm` levels)

_Merged from `docs/anno1800/engine/ANNO1800-MODEL-LOD-STREAMING.md` on 2026-12-01; content unchanged except heading levels._

Anno 1800 only (Anno1800.exe, Binary Ninja view_3), decoded 2026-11-30 by Claude. From the file-type map
(`ANNO1800-FILE-TYPE-ENGINE-MAP.md`): `.rdm` = 23,856 files; the per-LOD request function is `0x141e7ee70`.

### The streamer `0x141e7ee70(manager, model, flags)` (PROVEN)

- The model object has 5 LOD slots at `model+0x30`, `0xA0` bytes each, and one "level exists" byte per level at
  `model+8+i` (i = 0 finest .. 4 coarsest; **PROVEN, 2026-12-26:** written once from a file-existence probe, see
  below). It sets `model+0x350 = 4`, `model+0x351 = 0x100` on entry.
- Range: walking i = 4 down to 0, it tracks the finest (`ebx`) and coarsest (`r14d`) existing level and stops once
  `i <= [CEngineSettings+0x80]` (`mov rax,[0x1462bc5e8]; movsxd r8,[rax+0x80]`) and a level was found. So every existing
  level from the coarsest down to the settings floor is loaded; nothing finer than the floor.
- Levels outside the range, and levels whose `model+8+i` byte is 0, are released (`sub_141ed3c50`, slot flag `|= 1`)
  and **not requested** (`0x141e7f056` clears the slot and sets bit 0 of its flag). Each level inside it whose byte is 1
  and is not loaded yet is requested: path from `sub_141e7ec80(model->vfunc+8(), level)` (the `_lod0.` -> `_lodN.`
  rule), then `sub_141f78490(0, path, manager+8, kind = level + 1, slot, flags | 0x60, mode)`.
- The last call `0x141ed3850(model)` at `0x141e7f123` recomputes `model+0x350` = finest and `model+0x351` = coarsest
  **loaded** slot: it scans slots 0..4 for flag bit 0 set **and** `[slot+8] != 0` (`0x141ed3880 test byte [r9-8],1`;
  `0x141ed3890 cmp qword [r9],0`; flag `model+0x352` = 1), and their bounding box into `model+0x354..`.

### Which LOD files exist: probed once at registration (PROVEN, 2026-12-26)

A named `.rdm` that is not shipped is never requested; the engine checks the file system for all five level names of
the mesh before loading anything.

- The model constructor `0x141ed3620` zeroes the five bytes: `0x141ed363e mov dword ptr [rcx+8],0`,
  `0x141ed3641 mov byte ptr [rcx+0xc],0`.
- The shared setter `0x141e37550` (vtable slot +0x20 of the model class `0x1452064c8` and of the prop descriptor class
  `0x145205c88`; slot addresses `0x1452064e8` / `0x145205ca8`): `cmp edx,5 / jae ret / mov eax,edx /
  mov byte ptr [rax+rcx+8], r8b` — `0x141e37557 44 88 44 08 08` writes level `edx` (0..4) = `r8b`.
- The probe `0x141e37b10(object)` loops level 0..4: it loads the slot `+0x20` at `0x141e37b43` into `rbp`, calls
  `[vtable+0x18](object, &path, level)` to build the LOD file name, asks the virtual file system "is this file there?"
  `0x140080500` (`0x141e37bcd`, `0x141e37be7`), then calls the setter with `(object, level, exists)`:
  `0x141e37bee movzx r8d,bl / mov edx,edi / mov rcx,rsi / call rbp` at `0x141e37bf7`.
- Name builder in that probe: for a CModel, vtable +0x18 = `0x141ed3a30` → `0x141e7ec80(model name, level)`
  (`0x141ed3a5c`); for a prop descriptor, vtable +0x18 = `0x141f06e70` → `0x141e7ec80(prop name at +0x48, level)`
  (`0x141f06e8c`). The `0x141e7ec80` rule (all levels): name contains `_lod0.` (`0x14520b630`) → text before it +
  `_lod<N>.rdm` (`0x14520b640`); **no `_lod0.` and N = 0 → the name unchanged**; no `_lod0.` and N > 0 → stem before
  the last `.` + `_lod<N>.rdm`; no `.` → empty. No folder is added.
- When it runs: `0x141e37950` queues the object (`0x141e7da50` for a CModel; `0x141cbb380` for a prop with priority 3
  at `0x141cbb505..512`). Priority 3 calls `0x141e37b10` at once (`0x141e37a17`); otherwise the job
  `0x141f23df0` calls it (`0x141f23e02`) on the worker. The pump `0x141e37750` then calls object vtable +0x10 at
  `0x141e37880`: CModel `0x141e7dfd0` → `0x141e7ee70`; prop `0x141f06e50` → `0x141e92a90` (the prop's own 5-slot
  streamer: same `model+8+level` byte test at `0x141e92aeb`/`0x141e92be0`, same floor scan `0x141e92ad3..`, same
  `0x141e7ec80` request at `0x141e92d06`).

### A level that exists in the index but cannot be read (PROVEN)

If a requested level still fails (open/read fails: `0x1400750c0` returns 0 at `0x141f78dc2`; "Can't open the file" /
"File is empty"), the loader neither tries another level nor another path:

- `0x141f78c80`: failure logs via `0x14006c490` (unless request flag 0x40, which the streamer sets: `flags | 0x60`),
  calls owner vtable +0x68 at `0x141f78f92` (stub `0x14004ee00`), then at `0x141f78f95 xchg r15b,byte ptr [rdi+41h]`
  marks the request done and calls owner vtable +0x30 = `0x141e7e880`. There request `+0x40` (data present) is 0, so
  bytes = NULL, number `+0x50 = level+1 >= 1`, so it calls `0x141ed3b70(slot, NULL, path)` at `0x141e7e8e0`.
- `0x141ed3b70` resets the slot (`0x141ed3c50` at `0x141ed3b88`), sets `or byte ptr [rbx],1` at `0x141ed3bd3`, leaves
  `[slot+8] = 0` and returns false. No other slot or level is touched.
- On the next `0x141e7ee70` pass that slot has bit 0 = 1 and `[slot+8] = 0`, which is exactly the branch that resets
  and requests the **same** level again (`0x141e7efa5..0x141e7f039`): the same missing file is retried; nothing
  switches to another level.

### What is drawn when the chosen level is missing (PROVEN, 2026-12-26)
> **[Job 221A, added 2026-12-30; this section is WRONG/incomplete as written]** The loaded-range clamp is taken in **both** branches: the found-shipped branch `0x141cabd77` ends with `e9 b1 fe ff ff` at `0x141cabd83` -> `0x141cabc39`, the same clamp. So selected = `min(max(sel0, model+0x350), model+0x351)` always; a wanted level that is shipped but not loaded/failed is replaced by a level of the loaded range, which can be **coarser** than wanted. The section "Which LOD files exist" was confirmed 2026-12-30. See `docs/shared/fixes/animation-and-feedback.md`, "Job 221A".

The distance selector `0x141e50380` (props) / `0x141cc1f90` (models) returns a wanted level L = 0 (nearest, finest) ..
4 (farthest, coarsest), or 5 = cull; both clamp to `[CEngineSettings+0x80]` (least level). Neither reads the
existence bytes. Then:

- **Models, `0x141cabbd0`** (called from `0x141cab300` at `0x141cab315` and `0x141cad70f` at `0x141cad72c`): if bits
  4..6 of `[obj+0x5C]` are 5 (`and al,0x70 / cmp al,0x50`, `0x141cabbe0..e4`) the mesh is not drawn. Else it reads the
  model (`[obj+0xB0]` or `[[obj+0x10]+0xD0]`) and searches **from L down to 0 (towards finer levels)** for the first
  level with `model[8+level] != 0`: `0x141cabc20 cmp eax,5 / jae / cmp byte ptr [rax+r9+8],0 / jne 0x141cabd77 /
  sub eax,1 / jns` (`0x141cabc25..0x141cabc34`). If none is found it starts again from `max(L, model+0x350)` and
  clamps to `model+0x351` (`0x141cabc36..0x141cabc8b`); both are the **loaded** range from `0x141ed3880`. The result is
  stored in bits 4..6 of `[obj+0x5C]` (`0x141cabc62`, `0x141cabc8e`). So: wanted level if shipped; else the **closest
  finer** shipped level (largest index <= L with byte 1); if no level <= L is shipped, the **finest loaded** level
  (never a coarser level merely because it has a nearer index); no level at all → the chosen slot has no mesh and is
  not drawn (the draw iterates the slot's parts; slot+8 null also fails the check at `0x141cabcb0`).
- **Props, `0x141d82d40`**: after `0x141e50380`, the same downward search from L to 0 using the prop descriptor's
  bytes (`[rbx+rdx+8]`, `rbx = [rdi+0x30]`): `0x141d82e80 cmp ecx,5 / jae / cmp byte ptr [rbx+rdx+8],0 /
  jne 0x141d82e96 / dec ecx / sub rdx,1 / jns` (`0x141d82e85..92`); when no level <= L exists it keeps L
  (`0x141d82e94`). The level is stored in bits 3..5 of `[rdi+0x80]` (`0x141d82e98..`). The prop draw list builder
  `0x141f200c0` (via `0x141f08440` from passes `0x141f07ce0`/`0x141f07a90`) looks up slot `prop+0x88+L*0x58`
  (`imul rdi,r13,58h` at `0x141f202ae`, `0x141f202b2`) and **skips the prop when its buffer at slot+0x18 is null**
  (`0x141f202da cmp qword ptr [rdi+r15+0A0h],0 / je 0x141f2049a`). So a prop whose only shipped level is coarser than
  L is not drawn at that distance; unlike models, props have no finest/coarsest loaded clamp here.
- **Shipped examples:** `fortress_square_01_02.cfg` line 124 names
  `data\dlc06\graphics\buildings\storytelling\fortress\rdm\fortress_square_01_02_lod0.rdm`; the archives hold only
  `_lod1.._lod4` of that stem (`anno_research 1800 files ... fortress_square_01_02`: 6 files, no `_lod0`). Probe:
  bytes = {0,1,1,1,1}; `_lod0` never requested; wanted 0 falls back to level 1 (closest finer/loaded), wanted 1..4 use
  that level. `temple_kontor.cfg` and `3rd_party_nomad_kontor_building.cfg` are the same case for the one mesh the
  plan item counted. On the other side, 6 `.cfg` names lack the `_lod0.` marker although only `_lod0.rdm` is shipped
  (`main_castle` and others): the probe builds the bare name for level 0 and `<stem>_lod1..4.rdm` for levels 1..4, so
  their bytes are all 0 and the mesh is not drawn (the `_lod0.rdm` file is never tried for such a name).

### Which files are the levels of a mesh, and what if one is not shipped (PROVEN, 2026-12-26)

- **The name of a level** (`0x141e7ec80`): `_lod0.` (`0x14520b630`) is looked for from the end of the name (`0x141e7ece3`).
  With it, level N is what stands before it plus `_lodN.rdm` (`%ls_lod%u.rdm`, `0x14520b640`, `0x141e7edeb`). Without it,
  level 0 is the name itself (`0x141e7ed5e`) and the others are the name cut at the last `.` plus `_lodN.rdm`. So
  `kraken.rdm` has `kraken_lod1.rdm` to `kraken_lod4.rdm`; `kraken_lod0.rdm` is never tried. The name was made small
  and its `\` turned to `/` before (`0x141e7db1b` tolower, `0x141e7db36`), so `_LOD0` counts as `_lod0`.
- **Which are there** (`0x141e37b10`): for each of the five levels it makes that name (slot +0x18 of the mesh object,
  `0x141ed3a30`), cuts it at a `|`, asks the file system (`0x140080500`) and notes the answer in the byte `mesh + 8 + level`
  (slot +0x20, `0x141e37550`). The streamer above loads only those. `0x141ed3850` then writes the finest and the coarsest
  that are loaded to `+0x350` and `+0x351` (`0x141ed3880..0x141ed38c0`). **So the finest shipped level stands in for finer
  ones that are missing, and a mesh of which no level is shipped is not drawn.** No other name and no other folder is tried.
- **The shipped files say the same:** `quay_system_01_01_01_lod001.rdm` lies beside `..._lod001_lod1.rdm` to `..._lod3.rdm`.
- **Counted over the archives** (23,790 `.rdm`; 19,529 MODEL entries with 4,235 meshes, 3,374 props of `.prp` with 2,667):
  521 entries (157 meshes) and 479 props (290 meshes) have no `_lod0` in the name and have simpler meshes. 5 meshes begin
  with level 1 (`barrel_01`, `barrel_pile_small_02`, `fortress_square_01_02`, `wall_top_trim_01`,
  `heavy_02_small_kettles`), and one prop (`tree_dead_ground_02`).
- *Viewer:* `rust/files/src/mesh_levels.rs`. Which material each part of a level has:
  [ANNO1800-OPTIMIZATION-MAP.md](../managers/ANNO1800-OPTIMIZATION-MAP.md), 2.1.

### The floor: the Object option (PROVEN)

`CEngineSettings` (`[0x1462bc5e8]`, ctor `0x141c34cd0`) `+0x74` is option index 10 of the name table `0x145f046a0`,
the string `"Object"` (0x1450ea090). Its applier `0x14f8da980` writes:

| Object option | +0x80 finest streamed LOD | +0x88 | +0x8c |
|---|---|---|---|
| 0 | 2 (`0x1526a9f1c ^ 0x3149df8b`) | 50 | 3.0 |
| 1 | 1 (`0x1526a9f14 ^ 0xd3c14929`) | 60 (`0x1526a9f18 ^ 0x4d57412c`) | 2.5 |
| 2 | 0 | 70 (`0x1526a9f10 ^ 0xffac0f0e`) | 1.8 |
| 3 | 0 | 85 (`0x1526a9f0c ^ 0xffffffaa`) | 1.4 |
| other | 0 | 100 | 1.0 |

With no engine.ini preset the ctor leaves the option at `0x7fffffff`, so the default branch applies (floor 0).
The consumers of +0x88 and +0x8c are NOT traced.

### Viewer

`Dx12Viewer.Props.cs`: the distance rule (`0x141e50380`, ladder at settings+0xD4) picks a level, then it is clamped to
`ObjectQuality.FinestStreamedLevel` (this floor) before `PropLod.NearestShipped`. Status CLOSE: the clamp is the
engine's; which loaded level the draw takes when the distance level is not loaded yet (streaming latency) is not modelled.

**Job 31 (2026-12-26): `nearest_level` in `rust/files/src/game.rs` is not the engine's rule for Anno 1800.**
The engine picks the wanted level if its file exists, else scans only **downwards to finer** levels (largest existing
index <= wanted); only when none exists at or below the wanted level does a model take the finest loaded level
(`0x141cabbd0`), and a prop is not drawn. The viewer's sort by absolute distance `|level - wanted|` can pick a coarser
level when a nearer-in-index coarser level is shipped (e.g. wanted 2, levels {0,3}: engine takes 0, viewer takes 3).
Three more corrections: (1) level 0 of a name without `_lod0.` is the name itself, not `<stem>_lod0.rdm` — for the 6
shipped cfg names where only `_lod0.rdm` exists the game draws nothing while the viewer finds `_lod0`; (2) no `rdm/`
folder is added to a path in this game's rule (`0x141e7ec80` keeps the folder); (3) the prop draw skips an empty slot
(`0x141f202e3`) while a model falls back to the finest loaded level. Checked on shipped files: `fortress_square_01_02`
(only `_lod1..4`; engine draws `_lod1` at near distance, as the viewer does).

## 5. Prop document loaders (`.prp` / `.brp`)

_Merged from `docs/anno1800/engine/ANNO1800-PROP-DOCUMENT-LOADERS.md` on 2026-12-01; content unchanged except heading levels._

Anno 1800 only (Anno1800.exe, Binary Ninja view_3 + Ghidra `ghproj_anim`), decoded 2026-11-30 by Claude.

### Request (PROVEN)

- `0x141ddf610` walks the prop entries (stride 0x70) and calls the prop resolver `0x141e91ed0` with each entry's file
  name at `+8`, whatever its extension.
- `0x141e91ed0`: normalises the path, looks it up in the map at `+0xa8`; on a miss takes a prop object from the pool
  `sub_141f1cbd0(arg1+0x50)` (init `sub_141f06470`), then requests into that one object:
  - kind 0: the name as declared (`sub_141f78490(…, kind 0, obj, 0x60, 0)`);
  - kind 1: a copy with every `.prp` replaced by `.brp` (`u".prp"` 0x1451127f0 -> `u".brp"` 0x145202a88), same flags.
  A name that is already `.brp` is requested twice as `.brp` (nothing to replace).

### Parsers (PROVEN)

| function | input | reads | evidence |
|---|---|---|---|
| `0x141f04220` -> `0x141f05280` | text document | root `Prop`, then `MeshFileName` (0x145210458), materials, ... | the mode flag is set to 0 right before `if (flag) 0x14008c420 else 0x14008c860`, so it always takes the text parser; no `Prop` root -> `obj+0x20 |= 1`, returns 0 |
| `0x141f044d0` -> `0x141f05d00` | binary FileDB | `ProbeGrid` (0x1451ebc38), `LowPolyData` (0x1451ebc88) | the only code referencing both tags besides `0x141cc6140` (and `0x141cf1df0` for ProbeGrid) |
| `0x141f04df0` | - | writes a `Prop` document (serializer, editor/export side) | calls both parsers' counterparts; emits `Prop`, `</>\r\n` |

Shipped data: `tree_moderate_06_var1.prp` is text (`<Prop><Type>Plant</><MeshFileName>…_lod0.rdm</>…`);
`tree_moderate_06_var1.brp` is FileDB with only `Prop/ProbeGrid` (12 occlusion cells) and `Prop/LowPolyData`
(240 B vertices, 36 B indices, texture set, material).

### Consequence for a prop declared as `.brp` (INFERRED)

`moderate_3rdparty06_01`'s PropGrid declares `tree_moderate_06_var1.brp`. Kind 0 hands the binary `.brp` to the text
loader: no `Prop` root is found by the text tokenizer `0x14008c860` (it shows no binary detection in its first 50
lines), the object gets error bit `+0x20`, and no `MeshFileName` is read, so **no display mesh**. Kind 1 parses the
same `.brp` as FileDB: probes and the distance low-poly model only. INFERRED because the tokenizer's handling of binary
input was not followed to its end; the next check is a frame of that island in the game.

The viewer matches this today: the 6 instances are not drawn and are reported (`RO-PROP-DESCRIPTOR-RULE`); the former
viewer rule that opened the same-stem `.prp` was removed (commit `6f1ea83`). Not modelled: the `LowPolyData` distance
model for such a prop.

## 6. Decode order (from this map)

1. The 35 load-request functions marked NOT decoded: decompile each, record the resource type it loads (its extension, name rule, companion requests, fallback), most-files first.
2. Extensions with many files but no load-request link (`.wem`, `.ctt`, `.tmc`, `.rdm`, `.fc`, `.rdp`, `.data`): follow their referencing functions to the loader.
3. Data reference chain: which shipped document names each file, read by which engine reader.
4. Callers of the archive open path, to catch files no string or document names.

### Reader backlog (from the scene dependency audit)

_Merged from `work/engine/ANNO1800-READER-BACKLOG.md` on 2026-12-01; content unchanged except heading levels._

Source: run `b1eb7c0e` (campaign_colony01_prosperity_01), `dependencies.tsv` in the run folder - every file every
placed object / particle config declares, judged by the run's full trace (direct archive reads traced since a8dd2e1;
inspector/audit reads excluded since 2130f19). 1,126 declared files.

| Verdict | Count | Group | Next step |
|---|---|---|---|
| NEVER REQUESTED .rdm | 234 | alternative animation clips of units/buildings (foreman idle/talk/walk, resident cheer/buy/dance, crane work) | animation selection decode (agent, docs/anno1800/engine/rendering/ANNO1800-ANIMATION-SELECTION.md) - then mark clips the current state does not need as "not needed in this state" |
| NOT LOADED .psd | 11 | `*_mask.psd` night-glow / dye masks: ShaderID 8 parts with NIGHT_GLOW_ENABLED find "no shipped variant" and fall back to the generic prop shader | find why the model_pbr variant lookup misses that define set |
| NEVER REQUESTED .psd | 12 | `*_height.psd` parallax height maps (HEIGHT_MAP_ENABLED / PARALLAX) | parallax path not implemented |
| NOT LOADED .rdm | 11 | harbor crane / building work+idle clips, 1x1 ground decal mesh | animation decode; ground decal: placement path |
| NEVER REQUESTED .rdm (props) | 2 | bucket_potato_01_lod0.rdm (4 objects), decal_grass_single_01.rdm (24) | trace why their .prp is never instanced |
| NEVER REQUESTED .rdp | 4 | riot_torch, firefighter spray - gameplay-state effects | expected in a still scene |
| NOT LOADED .prp | 2 | - | check |
| FAILED .psd | 1 | - | check |

Other open items found this session:
- Object Info window keeps the process alive after the main window closes (thread is IsBackground = true; cause not found).
- ObjectConfigInspector ANIMATION note says "pose composition blocked on inverse-bind" - stale (model_pbr plays clips).

## `.ifo` Dummy: storage and consumers (Anno 1800, 2026-12-02)

| Step | Function | Rule | Evidence |
| --- | --- | --- | --- |
| Read | `sub_140cac150` (from `.ifo` reader `0x140ca9660` at `0x140ca9ae0`) | box via `Read_Extents_Name_Position_cab8f0` into a 0x60-byte record (name string `+0x00`, box `+0x20..+0x4c`); pushed into the vector at object-info `+0x2b0/+0x2b8` | PROVEN |
| Transformer | `sub_14402c6d0` reads it; the rule is in `sub_140cac150` | optional 0x1c-byte block at dummy `+0x50` (box reader `sub_141e0f740`); after reading, if its first byte has bits `& 9` and dummy `+0x58` is 0, `+0x58 = 4` (`.ifo` only) | PROVEN |
| Group | `sub_140cac0e0` -> `sub_140cabe00`, also `sub_140cae1c0` (model node tree at `+0x2c8`, dummies `+0x38`, children `+0x20`) | key = name cut after `find_last_not_of("0123456789_")` (`sub_1400559e0`), i.e. trailing digits and `_` stripped; map at object-info `+0x270`, list at group `+0x40` | PROVEN |
| Group order | `sub_140cac0e0` | clears map `0x140cba360`; first `sub_140cae1c0(+0x2c8)` appends each `.fc` node's dummies `+0x38` then children `+0x20` depth-first; then `.ifo` vector `+0x2b0..+0x2b8` dummies in document order via `sub_140cabe00`; each dummy appended to group vector `+0x40..+0x50` in that order | PROVEN |
| Group lookup | `sub_140cace80` | FNV-1a key (`sub_140cba710`: seed `0x811C9DC5`, prime `0x01000193`), map find `0x140cd6180` compares hash and exact bytes (`0x1443d8d00`); returns the group list, or empty list `0x1462c2668` | PROVEN |
| Group query | `sub_140cac9e0` | query key at r8 (16-byte string view), arg5 byte at caller stack `+0x20`; if arg5 == 0 returns group list in stored order; if arg5 != 0 copies and sorts by dummy name (`sub_140ce1e70`, comparator `0x14004e920`); each dummy written as 0x2C-byte output record, count at output `+0x44C`; turret caller `0x1418e69f0` passes arg5 = 0 (`0x1418e6a5d`) | PROVEN |
| Dummy lookup | `sub_140cac880` | group by the stripped name, then exact name match | PROVEN |
| Consumers | 26 callers of `sub_140cac880`, 15 of `sub_140cace80`, 11 of `sub_140cac9e0` | names loaded beside the calls: `entrance`, `railroad`, `bird_land`, `cage`, `connector_front/back_1`, `joint_front/back`, `groundbase`, `nextFloor`, `infolayer`, `first_person_cam`, `SpeakerPosition`, `irrigation_connector`, `watersupply_connector`, `shootFront/Left/Right/Turret` (`sub_140cab4a0`, stored at `+0x2d8`) | PROVEN (names), INFERRED (each caller's role) |

Result: every found consumer of the game-side `.ifo` dummies is a gameplay anchor (entrances, rail and quay joints, ship
weapons, floors, connectors, camera). None is in the feedback range (`0x14402xxxx`). Feedback actors do **not** take
their start points from these dummies; their placement source is still UNKNOWN (next: the `.fc` `DummyGroup` /
`StartDummyId` readers `0x14402e790`, `0x14402fb50`). Viewer: MISSING, by design: nothing is wired until a render
consumer is proven. `nextFloor` and `groundbase` are the first rendering-relevant candidates.

Feedback side (tagxref): `StartDummyId` -> `+0x48`, `TargetDummyId` -> `+0x4c` (int reader `0x140090840`, in
`0x14402e790` and `0x14402fb50`); `DummyGroup` read by `0x14402e790` (readers `0x14008b120`, `0x1449979e0`);
`CenterDummy` -> `+0x8` (`0x144031a00`). These are integer ids, not `.ifo` names: feedback walks address the `.fc`
file's own dummies (PROVEN for the field types; the id -> position resolver is UNKNOWN, next to decode).

### `.fc` DummyRoot dummies (Anno 1800, decoded 2026-12-02)

| Item | Function | Rule | Evidence |
| --- | --- | --- | --- |
| Root | `0x140cab680` -> `sub_140cbb400` -> `sub_140ce1d50` | `DummyRoot` into object-info `+0x2c8` (the same record as the `.ifo` dummies) | PROVEN |
| Group node (0x58 bytes) | `0x14402c2a0` | `Name` +0x00, `Groups` +0x20 (child groups), `Dummies` +0x38, `Id` +0x50 | PROVEN |
| Dummy (0x60 bytes, same layout as `.ifo`) | `0x14402c4d0` via `sub_1440389c0` | `Name` +0x00, `Position` +0x20, `Orientation` +0x2c (x,y,z,w), `Extents` +0x3c, `RotationY` +0x48, `Id` +0x4c, Transformer ptr +0x50, `HeightAdaptationMode` +0x58 (new record zeroes +0x48..+0x59: default 0) | PROVEN |
| RotationY fallback | `0x14402c664..0x14402c674` | no `RotationY` -> `Direction * [0x14550d450] * [0x14550db50] / [0x14550de34]` | PROVEN (code); NOT PRESENT in data (all 50,542 shipped dummies have `RotationY`) |
| Transformer | `sub_14402c6d0` | reads the optional Transformer only. The `flags & 9` and mode 0 -> `HeightAdaptationMode = 4` rule is in the `.ifo` path `sub_140cac150`, not in the `.fc` path | PROVEN |
| Grouping | `sub_140cae1c0` | `.fc` dummies join the same name-group map (`+0x270`) as `.ifo` dummies | PROVEN |
| Walk element | `0x14402e790` | `StartDummy` +0x70, `TargetDummy` +0x90 (names), `StartDummyId` +0x48, `TargetDummyId` +0x4c, `DummyGroup` +0x60, `WalkFromCurrentPosition` +0xb0, `UseTargetDummyDirection` +0xb1 | PROVEN |
| Id -> dummy | - | none: the runtime resolves dummies by name only (below). `DummyId`, `StartDummyId`, `TargetDummyId` are read but no runtime consumer was found | NOT FOUND (consumer) |

Shipped-data census (2,018 live `.fc`, `fc_census.py`): 50,542 dummies, every one with `RotationY` and `Orientation`;
7,481 with a `Transformer`; `HeightAdaptationMode` 1: 31,261, 0: 17,556, 3: 1,291, 2: 362, 4: 6, missing: 66;
dummy ids unique in every file (0 files with duplicates). Walk/state elements: `StartDummyId`/`TargetDummyId` 50,602,
`StartDummy`/`TargetDummy`/`DummyGroup` 25,092, `DummyId`/`DummyName`/`StartDummyGroup` 19,628.

Viewer gaps: `FeedbackDocument` does not read the Transformer block (7,481 dummies; its consumer is not decoded yet).

### Feedback actor spawn and placement (Anno 1800, decoded 2026-12-02)

| Step | Function | Rule | Evidence |
| --- | --- | --- | --- |
| Spawner | `sub_140ed4ab0` | per FeedbackConfig: unless flag `+0xb8 & 1`, roll `rng(100)` (`sub_140cdaa00`, RNG at context`[9]+0xc`) `<= CreateChance` (+0xb0); count = own dummies of the DummyRoot child group whose `Name` = `MultiplyActorByDummyCount` (+0x88), else the name-group of that key (`sub_140cace80`); without it `sub_14402b6e0` = uniform int in [`ActorCount`, max(`ActorCount`, `MaxActorCount`)]. Each actor gets a track; track `+0x8` = index 0..count-1, `+0x38`/`+0x68` = config, `+0x18` = context | PROVEN |
| Runner | `sub_144033e10` (`rdlf::CFeedbackTrack::TickFeedback`) -> `sub_14402cda0` | runner `+0x58..+0x88` = 48-byte copy of the track context, `+0xc4` = track index, then the DefaultState applier `sub_144032940` | PROVEN |
| DefaultState | `sub_144032940` -> context slot 6 `0x140ed52a0` | loop config: DefaultState at `+0x10` (`DummyName` +0x10, `DummyId` +0x30, `SequenceID` +0x34, `ForceSequenceRestart` +0x38, `Visible` +0x39, `FadeVisibility` +0x3a, `ResetToDefaultEveryLoop` +0x3b, `StartDummyGroup` +0x40). Place: `StartDummyGroup` set -> name `"%s_%d"` (group, track index; index -1 -> group alone); else / not found -> `DummyName`; both via slot 1. Not found -> slot 3 (path by name; first point, yaw = atan2 of the first segment). Still not found -> object position (slot `0xc0`) and yaw (slot `0xc8`). Then `SequenceID != -1` -> actor vtable `+0x20` (sequence, time, ForceSequenceRestart) | PROVEN |
| Name lookup | slot 1 `0x140ed6140` / `0x140ed69a0` -> `sub_140cac880` | empty name -> not found. Found: position = dummy +0x20, yaw = dummy `RotationY` +0x48; world: `x' = x cos a - z sin a + ox`, `y' = y + oy`, `z' = z cos a + x sin a + oz`, yaw = `fmod(a + RotationY, 2pi)`, `a` = object yaw (slot `0xc8`), no scale | PROVEN |
| Group slot 2 | `0x140ed62e0` | `DummyGroup` blob = int count + child indices into the DummyRoot tree; random dummy of that group. Shipped data: all 25,092 blobs are `-1 -1 -1` (count -1), so this path never runs | PROVEN (code), NOT PRESENT (data) |
| Walk | `0x14402eb70` / `0x14402ea10` | start = slot 1 with `StartDummy` (+0x70) unless `WalkFromCurrentPosition`; target = slot 1 with `TargetDummy` (+0x90) when `DummyGroup` count is -1, else slot 2 | PROVEN |
| Actor create | slot 7 `0x140ed45f0` | random entry of `GuidVariationList` (+0x08) when no forced variation (context`[0xa]`) or flag `+0xb8 & 0x10`; else the entry whose GUID = forced, or `AssetGroupNames` (+0x20) | PROVEN (not yet used by the viewer) |

Data census (2,018 `.fc`): 19,628 DefaultStates; 10,433 set `StartDummyGroup` (9,032 with matching `<group>_<n>` dummies,
1,401 without); 12,181 have an empty `DummyName`; 7,327 name an existing dummy, 120 a name that is not in DummyRoot (may be
an `.ifo` dummy or a path).

Viewer (`FeedbackActors.Expand`, build39): count, `StartDummyGroup_<i>` / `DummyName` placement over the .fc and .ifo
dummies, yaw + `RotationY`, no scale - CLOSE. Not reproduced and counted in the log: the engine RNG (CreateChance roll, the
count draw: the lower bound is spawned, the actor pick: the first entry is drawn), the path fallback (slot 3). Verified on
1 island (moderate_3rdparty02_01, run 643df988): 232 actors (217 before), positions of dummy-placed actors unchanged, 143
actors with no name and no group at the object position (as the engine starts them; their walk is not simulated).

## Shader variants: how the engine builds one (Anno 1800, PROVEN 2026-12-03)

- Variants are `<global hash>_<MD5 of the .fx source>_<local define hash>.fxo`. The archive ships a cache
  (`data/shaders/cache`); the game compiles what it lacks on first use and stores it in
  `Documents\Anno 1800\shaders\precompiled` (182 variants on the test machine, all with global hash
  `1322b0adf14ac311be950389d1a13dc9`, the same set the viewer selects).
- The `.fxo` header carries the macros it was built with (global: `DIRECTX12`, `DISABLE_EYE_ADAPTATION`,
  `DISABLE_GLOBAL_ILLUMINATION`, `DISABLE_CLUSTERED_SHADING`, `DISABLE_LSAO_SAMPLING`, `HDR_ENABLED`, `MSAA_ENABLED`,
  `SHADER_QUALITY`, `SHADER_LEAN`, `USE_COMPLEX_LIGHTING`, `AA_SAMPLES`, `*_VERSION` = `*_5_1`; then the local set) and
  the entry name. Every compiled blob is DXBC shader model 5.1 without a debug chunk.
- Compiler: `d3dcompiler_47.dll` `D3DCompile`, imported through a copy table that the `.debug$P` stub fills
  (`0x159a3b143`: IAT `0x159a44190` -> `0x144ec90b8`; `D3DReflect` IAT `0x159a44188` -> `0x144ec90b0`). Binary Ninja shows
  no refs to the IAT for that reason. Calls: `0x141d2a7aa` and `0x141d4e331`
  (`D3DReflect`: `0x141d22cc0`, `0x141d2aaa5`, `0x141d46797`, `0x141d4ee28`).
- Arguments at both calls: `pDefines` = NULL (`xor r9d, r9d`), `pInclude` = NULL, `pEntrypoint` = `"main"`
  (`0x14506b9bc`), `Flags1` = `0x8010` at `0x141d2a780` (OPTIMIZATION_LEVEL3 | PACK_MATRIX_COLUMN_MAJOR; the second site
  passes `esi`), `Flags2` = 0, target from the object. So the engine's effect front end (ParserEngine, `EffectFilePass12`)
  writes a self-contained HLSL source per shader (includes inlined, defines applied, engine syntax `technique` /
  `renderstateblock` / `shared` / `root_descriptor12` / uniform technique arguments translated, entry renamed `main`).
- DX12 compile `sub_141d4e1a0` (call 0x141d4e331): stage = object +0x68 (0 vs, 1 hs, 2 ds, 3 gs, 4 ps, 5 cs); feature
  level `[+0x200]` < 0xb000: not compiled; 0xb000..0xbfff: `*_5_0` and flags 0x8010; >= 0xc000: `*_5_1` and flags
  0x208010 (OPTIMIZATION_LEVEL3 | PACK_MATRIX_COLUMN_MAJOR | ALL_RESOURCES_BOUND). Source = string `arg2`, source name =
  `arg1+8`, entry `"main"`, bytecode to `arg1+0x78`. The DX11 compile `sub_141d2a680` (call 0x141d2a7aa) uses `*_5_0` and
  0x8010. Next: the caller that builds `arg2` (the engine's HLSL generator), reached through the vtable.
- Global define builder `sub_141e98260`: `RD_FX_VERSION`, `SHADER_QUALITY`, `SHADER_AA_SAMPLES`, `MSAA_ENABLED`,
  `AA_SAMPLES`, `SHADER_LEAN`, `ENABLE_TOOL_DEBUG_SHADERS`, and `DISABLE_EYE_ADAPTATION` (added unless the list at
  `[arg1+0x58]+8` names it, `sub_141db4800` at `0x141e98c45`). With it set, `posteffect_aa_bloom.fx` skips the exposure
  buffer and `eye_adaptation.fx` (loaded lazily by `sub_141d9f240`) is never compiled: exposure is `cExposure` alone.
- Open: port the source generator, then prove it by compiling a cached variant's define set and comparing the DXBC
  byte for byte. Needed for `harbor_04/05` (model_pbr DYE_MASK + METALLIC + PARALLAX + `cUseLocalEnvironmentBox`) and any
  other set that neither cache holds.

### Effect file front end: the complete workflow (Anno 1800, 2026-12-03)

The `.fx` front end is ANTLR3 (C target) with the ANTLR3 C runtime linked in and exported by name (PE export table,
`tools/re-scan/pe/pe.py exports()`: `antlr3dfapredict` 0x141fdeba0, `antlr3LexerNew` 0x141fddbc0, `antlr3ParserNew`
0x14fa4b100, `ANTLR3_TREE_ADAPTORNew` 0x14fa494f0, `antlr3StringStreamNew` 0x14fa43250, `antlr3CommonTokenStreamNew`
0x14fa44540, rewrite streams 0x141fdf040.., 70 in all). Grammar file named in the exe:
`RenderEngine\Common\EffectFile\Grammar\ANTLREffectFile.g`; a second grammar `Common\Material\Grammar\ANTLRMaterial.g`.
Every function below is dumped whole (Pseudo C + disassembly) in `work/engine/decode/effect-grammar/` (`functions/` from
`tools/binja/queries/dump_ctor_slots.py`, `preprocessor/` from `tools/binja/queries/dump_callees.py`, caller trees from
`tools/binja/queries/caller_tree.py`).

| Stage | Code (PROVEN) | What it does |
| --- | --- | --- |
| Owner | shader manager per API: RTTI `ZEP` (vtable 0x1451f2fa0, installed by the DX12 device init `sub_141d378e0`), `ZIN` (0x1451f4648, DX11 device init `sub_141d1d0b0`), base `ZIO` = `CShaderManager` (0x1452072d8, ctor `sub_141e97670`: `CShaderIncludes`, `CShaderFiles`; `InitDirectories` 0x141e9a040) | slot +0xc0 builds the effect file object (`sub_141d59dd0` -> `ZFA`, `sub_141d2ed90` -> `ZHL`, both derive from `ZAH` 0x1451eaa88 built by `sub_141cdde10`); slot +0xb8 (`sub_141d59d30`) builds the DX12 compile object `ZFB` (0x1451f38f0, slot +0x30 = compile `sub_141d4e1a0`) |
| Effect description | `sub_141cdd660` (strings `EffectFile`, `GlobalDefines`, `LocalDefines`, `GlobalResourceConstants`, `LocalResourceConstants`, `LocalConstantBuffers`) | reads the effect's define and constant lists; called from `sub_141cdc5c0` and from the shader manager (`sub_141e9ca70`) |
| Parse driver | `sub_141cde4f0` (effect object vtable +0x18) | 1 load + preprocess (below) into `this[9]`; 2 free the previous recognizers (`this[0xd]` string stream, `[0xe]` token stream, `[0xf]` lexer, `[0x10]` parser); 3 `antlr3StringStreamNew(src, 4 = 8-bit, len, "Input")`; 4 `ANTLREffectFileLexerNewSSD`; 5 `antlr3CommonTokenStreamNew` with the lexer as token source and `+0x80` = `sub_141fdcb60`; 6 `ANTLREffectFileParserNewSSD`; 7 parser slot +8 = top rule `sub_141f41860`: fails if the returned tree is null or the lexer or parser error count (`state+0x34`) > 0; 8 vtable +8 = tree walk; 9 error list `this[0x11..0x12]`: empty -> `sub_141daea10` on every object in `this[0x1a..0x1b]` |
| Preprocessor | `sub_141cde7c0` -> engine preprocessor (`ParserEngine\Preprocessor\Preprocessor.cpp`, 0x1423aff50..0x1423b6560): ctor `sub_1423aff50` (two callback objects, RTTI `ZAM`/`YXC` and `ZAN`/`YXU`), define `sub_1423b3d90` (called for each 64-byte name/value entry of two define lists), run `sub_1423b03c0` (source, length, include root `*(this+0x30)+8`), dtor `sub_1423b0260` | its own rules, from its error strings: `#define` names only UPPERCASE_NAMES with digits; include depth at most 10; `#if` expressions numeric only, a complex macro is treated as 0; function macros with argument count checks; a name cannot be both a function macro and a simple define; every `#if` must close. Directive handler `sub_1423b08a0`, lexer `sub_1423b4640`, include `sub_1423b0f10`, define `sub_1423b1220`/`sub_1423b1660`, macro expansion `sub_1423b21e0`/`sub_1423b2980`, expressions `sub_1423b2e60`/`sub_1423b3220`/`sub_1423b27b0` |
| Lexer | `ANTLREffectFileLexerNewSSD` 0x141f37280 (export) | context 0x358 bytes; slots 2..0x68 = 103 token rules (10 are thunks into `.text1`, followed), slot 0x68 `sub_141f40ad0` = `mTokens`, also lexer +0x48. Token choice: cyclic DFA at 0x145f068a8 (decision 16, description 0x145210570 = 96 lexer token alternatives; eot 0x145213030, eof 0x1452121d0, min 0x145217ea0, max 0x145211050, accept 0x145219010, special 0x145214920, transition table next) run by `antlr3dfapredict`. Keyword/operator literals are 0xFFFFFFFF-terminated int32 strings at 0x145f04eb0..0x145f06c10 |
| Parser | `ANTLREffectFileParserNewSSD` 0x141f411b0 (export) | context 0x290 bytes; slots 2..0x4d = 76 rule functions `sub_141f41860`..`sub_141f597f0` (2 thunks into `.text1`); output = AST (`ANTLR3_TREE_ADAPTORNew`); token names 0x145f084e0 (152 entries, `<invalid>` .. `EF_WS`, installed at recognizer state +0x48). Top rule loop (description 0x14521c130, grammar line 213): `( global_variable \| constant_buffer \| resource \| rootsig \| method \| structure \| enumeration \| technique \| render_state_block \| sampler_state_block \| material_definition \| EF_SEMICOLON )*`. Rule names used in rewrites: `work/engine/decode/effect-grammar/rule-strings.tsv` (61 rules, 53 token streams) |
| Tree walk | `sub_141cdee10` (effect object vtable +0x10) | switch on node type - 0xb (0x77 cases, table `0x141ce0a7c`); children through the node vtable (+0x70 child i, +0x88 count, +0xa0 type, +0xb8 text); fills the effect: globals (`+0xd8` / `+0xf0` lists), constant buffers, resources, root signature, structs, enums, methods, techniques/passes, render and sampler state blocks (`Unknown state name`, `Invalid render state block flag`), precompiled references (`sub_141ce97a0`: `precompiled("file")`, keys must be unique) |
| Generate + compile | per shader entry `sub_141ce0f80` (from `sub_141cdc9f0` <- `sub_141cdc7f0` <- `sub_141cdc5c0` <- `sub_141cddd90`, object `ZAI` 0x1451eabb0 slot +0x10) | symbol collection `sub_141cea6c0`, sort `sub_141cec590`, key `sub_141cec710`, printers `sub_141ce4f00`/`sub_141ce4cb0`/`sub_141ce7400`; then `D3DCompile` (DX12 `sub_141d4e1a0`, DX11 `sub_141d2a680`) |
| Material grammar | `ANTLRMaterialLexerNewSSD` 0x141f59ac0, `ANTLRMaterialParserNewSSD` 0x141f5c280 (57 tokens `MTK_*`, table 0x145f09bc0, DFA 0x145f097e8), driver `sub_141ecb4a0` (class `ZRN` 0x145206ae8) | built by the material manager `sub_141e7a5a0` (`CMaterialManager`; per API `ZFU`/`ZHR`/`ZHO`) |

Viewer port status: MISSING (plan `work/engine/ANNO1800-EFFECT-COMPILER-PORT.md`). The port reads the DFA tables, token
names and literals from the exe at run time; the rule functions are code and are ported from the dumps.

## Engine components and classes (Anno 1800, 2026-12-03)

- Build paths in the exe: `D:\Projects\Anno7\Source\Components\` GameSession (`rdgs`), RenderEngine (`rd3d`; `Common`,
  `DirectX11`, `DirectX12`, `Windows`), RDSdk (`rdsdk`), RDNet, PlatformServices (`rdps`), GameUI (`rdui`), GameClient
  (`rdgc`), SoundEngine (`rdse`, Wwise `AK::`), ParserEngine, TextEngine, LocalFeedback, ToolOneDefinitions, Halo,
  RDBloomberg; `D:\Projects\AnnoEngine\Source\ExternalComponents\Ubiservices`. Linked: Bink, NVIDIA Aftermath, AMD GPU
  services, Lua, Python, zlib, TBB, Simplygon.
- RenderEngine source files named in the exe include `PostEffect\PostSequenceCompiler/Lexer/Parser.cpp` (the `.pfx`
  scripts in `data/config/engine/posteffects/post/`), `MessageQueue.cpp` (render messages), `Manager\ShaderManager.cpp`,
  `DirectX12\EffectFile\EffectFilePass12.cpp`, `Terrain\SessionTerrain/TerrainIsland/StreamedTexture.cpp`,
  `DistanceCluster\LowPolyData.cpp`, `Renderer\Cloth/Particle/MiscRenderer.cpp`, `Manager\UndiscoveredManager.cpp`.
- Section layout: `.text` 79 MB, `.xtext` 16 MB, `.text1` 320 MB (protected code), `.debug$P` (import copy stub).
- RTTI: 22,427 classes with vtables (`tools/re-scan/tables/rtti_census.py` -> `work/engine/rtti-classes.tsv`); every type name is
  obfuscated to 3-4 letters. Real names come from the `ns::CClass::Method` strings their functions use
  (`tools/binja/queries/class_names_from_strings.py` -> `work/engine/rtti-class-names.tsv`) or a name the constructor stores
  (`RFP` = SessionCameraManager, ctor `sub_1408ef680`).
- Render messages: async 339 (dispatcher `sub_141c46150`, names `0x1451f0d10` + 8*id), query 25 (dispatcher
  `sub_141c53ba0`, jump table `0x141c549f0`, names `0x1451f0c40`; `ANNO1800-RENDER-QUERIES.tsv`). Package format and
  every sender: `tools/binja/scans/render_package.py` -> `work/engine/render-package.tsv` (219 of 339 senders found by the
  immediate pattern).

### Managers (Anno 1800, 2026-12-03)

Census: every string naming a manager (class, `ns::CClass::Method`, or `...Manager.cpp` path) and every instruction that
loads it, in one pass (`tools/re-scan/managers/manager_census.py` -> `ANNO1800-MANAGERS.tsv`, 449 names); each user resolved to
its function and the vtables that function installs (`tools/binja/queries/manager_resolve.py` ->
`ANNO1800-MANAGERS-RESOLVED.tsv`, 1020 functions). Namespaces: `rdgs` (game session, 64 managers named with methods: Area*,
Session*, Meta*, Quest, Trade, Incident, Military, ...), `rd3d` (render; named with methods: CCommandManager12,
CSessionManager, CShaderManager, CShaderManager12, CStatisticsManager, CUndiscoveredManager), `rdnet`, `rdps`, `rdui`. Render engine managers
(PROVEN by constructor + call site):

| Manager | Constructor | Own vtable (RTTI) | Created by |
| --- | --- | --- | --- |
| CModelManager | `sub_141e7d1f0` | BADA 0x1452077f0 / 0x145207870 | `sub_141c3dd70` (render engine slot 0x1451f18f8) |
| CParticleManager | `sub_141e7f150` | BACZ 0x145207528.. | `sub_141c3dd70` |
| CPropManager | `sub_141e8e870` | BACW 0x145206fd8.. | `sub_141c3dd70` |
| CClothManager | `sub_141e504a0` | BADY 0x145208ab8 / 0x145208b38 | `sub_141c3dd70`, DX12 device init `sub_141d378e0`, DX11 `sub_141d1d0b0` |
| CCollisionManager | `sub_141e52010` | BADX 0x145208928 | `sub_141c3dd70` |
| CPostEffectManager | `sub_141e83f50` | BACT 0x145207b00 / 0x145207c00 | `sub_141c3dd70` |
| CTextureManager (ITextureManager) | `sub_141ebaf30` | ZIH 0x145206860 / 0x1452068e0 | device init DX12 `sub_141d378e0`, DX11 `sub_141d1d0b0` |
| CShaderManager | `sub_141e97670` | ZIO 0x1452071f0 / 0x1452072d8 | device init DX12 / DX11 |
| CMaterialManager | `sub_141e7a360` | ZHO 0x1452079a0 / 0x145207a80 | device init DX12 / DX11 |
| CCommandManager12 | `rd3d::CCommandManager12::PreCreate` 0x141d55a80 | ZFL 0x1451f1db0 | vtable slot 0x1451f34f0 |
| CSessionManager (rd3d) | `rd3d::CSessionManager::CreateSession` 0x141e96c20 | ZOX 0x1451fa4e0 | `rd3d::CRenderInterface::ProcessSessionCreate` 0x141c63200 <- `rdgs::CMetaGameManager::CreateSessionContext` <- `rdgs::CGameSessionLoader::LoadGameSessionInternal`; and render message dispatcher `sub_141c46150` |
| CStatisticsManager | `BenchmarkStopped` 0x141eb11b0 | NDP/NDQ | console/Python `benchmarkStarted` binding |

All rd3d managers share the base vtables `ZJS` 0x145207908 and `REZ` 0x1452a4d98 (installed first in each constructor).
The game-side session managers (World, Weather, Environment, Highlight, StreetOverlay, Slot, GameSession, ...) are built
together in `sub_1402a4d80`.

## Frame constants (`cbPerFrame_Fill` 0x141e678a0) and the frame clock (Anno 1800, PROVEN 2026-12-03)

`rdi` is the cbuffer base, so each store offset is the RDEF offset. State = `[[0x1462bc7d0]+0x4d60]` (session state,
constructor `sub_141dbaf40`). Values without a writer outside the constructors are the constructors' values.

| Field | Store | Source |
|---|---|---|
| cTimer (+0x00) | 0x141e679ad | state +0x48..+0x54 (frame clock below) |
| cRealTimer (+0x10) | 0x141e679b7 | renderer `[0x1462d7748]` +0x3d8..+0x3e4 (same rule on the unpaused real clock) |
| cScreenReflectFrameCounter (+0x10c) | 0x141e6811b | renderer +0x3e8, `inc` per frame at 0x141c4173b |
| cWetness (+0x110) / cRainDensity (+0x114) | 0x141e68045 / 0x141e68091 | clamp(state +0xba0 / +0xba4 + weather +0x14 / +0xc, 0, [0x14550d868]); state = Atmosphere `<Wetness>`/`<Rain>` (+0x3b8/+0x3bc, +0xa0 area offset), constructor 0 (`sub_14f901e30` 0x14f901fa9); weather terms 0 (`sub_141e73650`) |
| cUndiscoveredColor (+0x120) | 0x141e681bb | terrain manager +0xb8 object: pow(+0x8/+0xc/+0x10, [0x14550da78]) x xmm10, +0x18 (not yet ported) |
| cLgtCamBoundActive (+0x14c) | 0x141e68262 | light +0x138 = (state +0x30 >> 1) & 1 (`LightSingleton_UpdateFrame` 0x141e79570); state +0x30 = 0 (0x141dbb08a) |
| cLgtDirectionBound (+0x150) | 0x141e68272 | light +0xc8 = state +0x780 = ambient `<LightDirection>` copy (+0x6e0) |
| cSlushTilingRec/AlphaSharpness/Slope (+0x1dc..) | 0x141e684ab.. | `[0x1462bc758]` +0x16c.. from `sub_141eb8a70`: 1/SlushTiling, SlushAlphaSharpness, SlushSlope (material set +0x160.. via runtime +0x438..), initial 1, 0, 0 (0x141eb8ad9) |
| cOverride*, cLightingDisplayMode, cFilmicToneMapEnabled, cSunCamAmbientFactor/AngleSharpness | 0x141e68528..0x141e685d5 | debug block `[0x1462bc6e8]`, constructor `sub_141d887f0`: all 0 except colour (0.5,0.5,0.5) and sun-cam 1.0, 1.0 |
| cLeafTint / cTrunkTint (+0x2c0/+0x2d0) | 0x141e67ac9 / 0x141e67a8f | state +0x7b8 / +0x7c8 = ambient `<LeafTint>`/`<TrunkTint>`; absent = `CAmbientSettings` constructor `sub_14f906fc0` (0x14f907057.., 0x14f90707f..; GrassTint 0x14f9070a7/0x14f9070b1) |
| cAirQuality / cWaterQuality (+0x2cc/+0x2dc) | 0x141e67a40 / 0x141e67a5b | state +0x4d28 / +0x4d2c / [0x14550dde8]; constructor 100 (0x141dbb0db / 0x141dbb0e5); air sign byte +0x129 initialiser NOT FOUND |

Frame clock `sub_141c44be0`: state +0x3c = game ms delta (+0x34 - +0x38), +0x4c = delta / 1000, +0x48 = accumulated
seconds wrapped at `[0x14550df60]` (3600) with `floorf`, +0x50 = +0x34 / 1000, +0x54 = 0; the game clock +0x34 starts
at 3,600,000 ms (session constructor 0x141dbb08d). The ocean wave clock (`0x141daa5b0`) adds +0x3c / 1000 x 0.1, so it
runs on game milliseconds. Viewer: `Dx12Viewer.ShippedPlants.cs` writes all of the above (except cUndiscoveredColor,
cProbeTexOriginGS, cGIFactor, the debug cursor fields, cMtxViewProjInvOrigin, cRenderPassHints, cbShadow.cVecShadowVPD*).

### Render engine (`rd3d`) classes named in the exe (2026-12-03)

54 classes are named by `rd3d::CClass::Method` log/assert strings (`work/engine/rd3d-names.txt`); 17 of them are tied to
their obfuscated RTTI class through the strings their virtual functions use (`work/engine/rtti-class-names.tsv`). Also
named, free functions of the cfg optimizer: `rd3d::OptimizeCfg`, `OptimizeFileConfig`, `OptimizeProps`,
`OptimizePropContainers`, `OptimizeTransformers`, `IsRedundantTransformer`, `IntegrateOrientationTransformer`.

| Class | Methods named in the exe | RTTI (obfuscated) |
|---|---|---|
| `rd3d::CAftermath` | CreateCrashReport | - |
| `rd3d::CAmdGpuServices` | InitLibrary | - |
| `rd3d::CBinkMovie` | Suspend, Wakeup | - |
| `rd3d::CBreadcrumbBuffer12` | Report | - |
| `rd3d::CByteAddressBuffer11` | Create | ZIY |
| `rd3d::CCPUDescriptorPool12` | AllocateCPUDescriptor, Create | - |
| `rd3d::CClothEdgeTessellator` | TessellateEdges | - |
| `rd3d::CClothRenderer` | ResizeClothSimVertexSB, UpdateClothSimVertexSB | - |
| `rd3d::CCommandAllocatorPool12` | GetNewCommandAllocator | - |
| `rd3d::CCommandContext12` | CreateBuffer, CreateTexture | - |
| `rd3d::CCommandList12` | Create | - |
| `rd3d::CCommandManager12` | Create, PreCreate | ZFM |
| `rd3d::CCommandQueue12` | Create | - |
| `rd3d::CConfigMaterialTransformData` | ValidateMaterialNames | - |
| `rd3d::CConstantBuffer12` | CreateStaticConstantBuffer | - |
| `rd3d::CDescriptorHeap12` | Create | - |
| `rd3d::CDevice3D` | OnPresentFailed, Reset | ZDX |
| `rd3d::CDevice3D11` | Create, GetAdapter, Reset, SetupSwapChain | ZJA |
| `rd3d::CDevice3D12` | Create, CreateDevice, CreateFrameBuffers, Reset, SetupSwapChain | ZFP |
| `rd3d::CDynamicResourcePool12` | Allocate, Create | - |
| `rd3d::CEffectFilePass12` | CreateGraphicsPipelineStateObject, DebugCheckRenderTargetFormat | - |
| `rd3d::CFence12` | Create | - |
| `rd3d::CFrameBuffer11` | Create | ZJB |
| `rd3d::CFrameBuffer12` | Create | ZFQ |
| `rd3d::CGPUInfo` | DetermineFastestAdapter | - |
| `rd3d::CGUIFontWin` | Create, Release | ZHY |
| `rd3d::CGhostObject` | Init | - |
| `rd3d::CIndexBuffer11` | Create | ZIT |
| `rd3d::CLowPolyData` | Add | - |
| `rd3d::CMessageQueue` | Resize | ZEA, ZED |
| `rd3d::CMiscRenderer` | UpdateDecalOutlines | - |
| `rd3d::COutputWindow` | Create | - |
| `rd3d::CParticleRenderer` | FillParticleStructuredBuffers, GetParticlePerConfigBuffer, GetParticlePerConfigDataBuffer, GetParticlePerDrawCallBuffer | - |
| `rd3d::CPermanentGPUDescriptorPool12` | AllocateGPUDescriptors | ZFT |
| `rd3d::CPhoenixRenderer` | BeginBackgroundBlur, BeginBlink, BeginBlur, BeginColorization, BeginDistanceField, BeginDropShadow, BeginGlow, BeginIslandShading, BeginMatrixTransform, BeginRendering, BeginTextureScroll, BeginWorldPositioning, EndBackgroundBlur, EndBlink, EndBlur, EndColorization, EndDistanceField, EndDropShadow, EndGlow, EndIslandShading, EndMatrixTransform, EndRendering, EndTextureScroll, EndWorldPositioning, RenderGeometry, RenderSprites, SetAlphaTest, SetBlendMode, SetPretransformedMatrix, SetRenderMode, SetSoftMaskParams, SetTexture | - |
| `rd3d::CPostSequenceCompiler` | GetGlobalTexture, MarkError, ParseDefinesString | - |
| `rd3d::CPostSequenceLexer` | MarkError | - |
| `rd3d::CPostSequenceParser` | MarkError | - |
| `rd3d::CRenderEngine` | BeginFrame, Create, DefineRenderPassIO, TestDevice | - |
| `rd3d::CRenderInterface` | DumpUGLUTLeaks, ProcessSessionCreate, ProcessSessionCreateEmptyIsland, ProcessSessionCreateTerrain, ProcessSessionDelete, ProcessSessionDeleteTerrain | - |
| `rd3d::CSession` | DoFinalizeLoading, LoadIsland, ProcessResource | ZOX |
| `rd3d::CSessionManager` | CreateSession, ReleaseSession | - |
| `rd3d::CSessionTerrain` | CreateVegetateMask | - |
| `rd3d::CShaderManager` | InitDirectories | - |
| `rd3d::CShaderManager12` | GetD3DRootSignature | - |
| `rd3d::CStaticResourcePool12` | Allocate, Create | - |
| `rd3d::CStatisticsManager` | BenchmarkStopped | - |
| `rd3d::CStreamedTexture` | UpdateBaseTextureData | - |
| `rd3d::CStructuredBuffer11` | Create | ZIR |
| `rd3d::CTerrainIsland` | SerializeBinary | - |
| `rd3d::CTexture12` | CreateViews | - |
| `rd3d::CTransientGPUDescriptorPool12` | AllocateGPUDescriptor, AllocateGPUDescriptors | - (not ZFN: inlined into it from TransientGPUDescriptorPool12.inl) |
| `rd3d::CUndiscoveredManager` | Create | BADK |
| `rd3d::CVertexBuffer11` | Create | ZIP |

## Exe <-> data evidence graph (Anno 1800, 2026-12-03)

Built by `tools/re-scan/tables/xref_graph.py work/engine/scan work/engine/scan/graph` from the existing scan outputs
(`rda_tag_census.py`, `tagxref.py`, `filedb_census.py`, missing-readers). Loadable TSVs, both directions:

- `xref-tags.tsv`: data -> exe. One row per shipped tag: source (text / FileDB), files, extensions, reference count,
  reader functions, class, label.
- `xref-functions.tsv`: exe -> data. One row per reader function: tags it consumes, and how many of them it leaves unread.
- `xref-edges.tsv`: every tag-string reference site (string, site, function, field offset, reader). 36,307 edges.

Classes over 12,158 shipped names (11,882 text tags + FileDB names):

| Class | Count | Label | Meaning |
| --- | --- | --- | --- |
| direct | 6,162 | PROVEN | the reader stores the value to a decoded field offset |
| dynamic | 3,036 | INFERRED | the exe references the tag string, but no field store is decoded (table- or registry-driven) |
| no-consumer | 2,925 | INFERRED | a known reader lists the tag as unread in shipped documents (`missing-readers.tsv`) |
| not a tag | 35 | PROVEN | census regex false positives: HLSL comment and declaration text, binary bytes in `.fx/.fxh/.rdp` |

Coverage limits (listed, not drawn):
- maindata inventory (2026-12-03, `rda_index.py` now takes every `*.rda`; `work/engine/scan2/rda-index.tsv`,
  1,147,414 entries): data0..data33 (1,076,562 entries, unchanged since the text census) plus the 4 language archives
  `de_de0` (17,735), `en_us0` (17,723), `fr_fr0` (17,701), `ru_ru0` (17,693). PROVEN from their directories: each holds
  only `data/sound/generatedsoundbanks/windows/<lang>/`: localized Wwise `.wem` voice files plus bank `.bnk/.json/
  .txt/.xml` metadata for banks 1648518890, 4028561937 (and 2949497804 except en_us). Consumer: the Wwise sound
  path (`.wem` row above, `%u.wem` at 0x14401b400); no engine text tags, so nothing for the tag census.
- `maindata/file.db` (589 MB) and `maindata/checksum.db` (32 bytes, a 32-character hex digest in ASCII): both paths
  are UTF-16 strings in the exe at 0x1450551c8 / 0x1450551da (`maindata/checksum.db`, beside a "File corruption
  detected" string) and 0x14505520a (`maindata/file.db`). file.db is the FileDB index of the archives (header u32
  0,2,0,3,0,4,8,0x8000 ...; the FileDB node format is in `filedb-census.tsv`). The exe functions that use these strings
  are UNKNOWN until the `string_users.py` job (232608-b313897a) returns; the checksum reader's role (an integrity
  check of file.db) is INFERRED from the neighbouring string only.
- Binary formats (`.rdm .dds .wem .a7m* .rd3d` ...) are linked by extension only (table above), not by field.
- The per-function lifecycle (read -> parse -> resolve -> load -> init -> runtime -> render) is traced only for the
  subsystems in the other MAP docs; `dynamic` rows need their registry tables walked (`name_tables.py`,
  `serializer_catalog.py`) before they can be promoted to PROVEN.
- Reader integration: no Code Reader exists yet. The graph is delivered as data for a future reader: join
  `xref-tags.tsv` (key `tag`) and `xref-functions.tsv` (key `function`) through `xref-edges.tsv` (`tag` <-> `function`).

## Migrated findings from Old docs (Anno 1800, merged 2026-12-12)

Facts carried over from the Old docs migration extracts. Labels and src citations are kept as written; every item is a lead until confirmed in Anno1800.exe and the shipped files (AGENTS.md 3). Where an item disagrees with the sections above, the sections above stand and the item is a conflicting lead.

### Old: Shader cache / format leads
- `.fxo` cache filename: hash1 constant; hash2 = MD5 of `.fx` bytes for 96.96% of shipped set; hash3 rule reproduced byte-exactly on 2,976 shipped files — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:298-299
- 18 bytecode-less `.fxo` families, all classified — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:300
- `.rdm` reader addresses taken from Anno1800.exe sha256 `c323fd6b…50da1e7` — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:382
- PHX class table and header grammar from exe — [LEAD (old doc, unconfirmed)] — src: Old docs/INDEX.md:365

### Old: Loader map (no central extension registry)
- Method: raw PE scan for `.<ext>\0` ASCII/UTF-16 + RIP-relative LEA; no central registry; extensions feed path builders via find/replace FUN_140055750 / FUN_140054450 / FUN_1400525b0 (names INFERRED) — [CONFIRMED / INFERRED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1077-1082
- .a7m/.a7minfo strings 0x145150d18/0x145150d28, FUN 0x1411710e0 (761) and 0x141188cf0 (738), LEA 0x141171137/0x141171169, plus mapinfo.info — [CONFIRMED path] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1088
- .a7t/.a7tinfo 0x1450ffb40 (.a7tinfo also 0x1450ffb28): `rdgs::CSessionLoaderJob::LoadTemplate` 0x14072f8c0 (3445), `CMapGenerator::GetRandomTemplate` 0x141179dc0, 0x140263a60, 0x140a71a50, FUN_14117a9b0; LEA 0x14072f989 — [CONFIRMED owner] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1089, :940-941
- .cfg/.ifo/.prp/.fc strings 0x145112640/800/7f0/7e0 → `CGUIDVariation::GetFilenames` 0x140ca8960 (1080), LEA 0x140ca8a12/a25/a5a/c88 — [CONFIRMED builder] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1090
- .cfg→.bfg 0x145202a98 in 0x141e59210 (2397 B, `test_data/`) and 0x141e5ed70; then FUN_141f78490 load [INFERRED]; LEA 0x141e59a29, 0x141e5ed93 — [CONFIRMED rename] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1081, :1091
- .prp→.brp 0x145202a88: 0x141e919c0 FUN_1400525b0(str,".prp",".brp") (".prp" 0x1451127f0) unconditional, only caller 0x141f051c7; 0x141e91ed0; LEA 0x141e919e3/0x141e923c9 — [CONFIRMED]; caller conditionality [OPEN] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1092, :1157-1158
- .rdm 0x1451f6270; "%ls_lod%u.rdm" 0x14520b640; "_fusedprop%02d_lod%d.rdm" 0x1452021b0; functions 0x141e914d0, 0x141e7ec80, 0x141df2d80; LEA 0x141e9162f, 0x141e7edeb, 0x141df2e43 — [CONFIRMED path] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1093
- _lod rule: 0x141e7ec80(out,name,lod) cuts at "_lod0." 0x14520b630, formats "%ls_lod%u.rdm" at 141e7edeb; 0x141e7e8f0 rewrites _lod1.._lod4.; a name without _lod0. is itself level 0 (2026-12-26, "Which files are the levels of a mesh") — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1158-1160
- .ctt 0x1452018d8: 0x141dcfb40, writer 0x141dd00d0, 0x141dd1d50; format "%ls%d/%d%s%d%s"; LEA 0x141dcfc40/0x141dd1d65 — [CONFIRMED path] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1094
- .tmc "%ls%d/%d%s%d.tmc" 0x145201d38: 0x141ddc8f0, 0x141dde030, 0x141dde330; LEA 0x141ddc98b — [CONFIRMED path] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1095
- .ifo 0x145112800: 0x140cadec0, 0x141dff5a0 — [INFERRED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1096
- underwater.xml: 0x141dedaa0 (5701 B) reads Objects/FileName/Chance/SplatHeightmaps, LEA 0x141dee77d — [CONFIRMED strings] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1097
- .fxo/.fx/.fxh: 0x14520b868, "*.fxo" 0x14520bb10, ".fxh" 0x145051208; 0x141e9b240, 0x141e9b580, 0x141e9c410, 0x141e9ca70, 0x141e97d00, 0x141e99440, 0x141e9b040 — [INFERRED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1098
- .pfx data/config/engine/posteffects/*.pfx 0x141e85590 (LEA 0x141e855c7) — [INFERRED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1099
- .wem/.bnk "%u.wem" 0x1454993a0: CAkIOHookBlockingImpl::Open 0x14401b400 (also 0x14401a610) — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1100
- .bk2 0x14520d980: 0x141ebd920, 0x144228d30 — [INFERRED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1101
- .ani "%ls_%04d.png" 0x1451f62d0 in 0x141d0ccf0; .png 0x14509c348 UI 0x1403cc520/0x140e38805/0x14276b280/0x14285c5c0 — [INFERRED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1102-1103
- .xml 0x1450510b8: 0x1400a3ac0 (mod loader, "Load {} from {}", export.bin), 0x1403527c0 settings — [INFERRED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1104
- .lua 0x1450c8ff0: 0x1407633e0; writer CGamePlayRecorder::SaveRecording 0x140f54b20 — [CONFIRMED writer] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1105
- .fc ASCII 0x1450647cc: 0x140173e60, 0x140174260 — [INFERRED] **[Job 158, confirmed 2026-12-29: addresses stand; 0x140173e60 reader dispatcher (export.bin -> 0x1401b54c0, extension .fc -> {1b2e30}, else text XML 0x140174f90+0x1401759f0); 0x140174260 writer dispatcher (export.bin -> 0x1401b7250+0x1401b6ce0, .fc -> 0x1401b3510 CDATA repack, else 0x14017e820/0x14017d2e0); see "Job 158".]** — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1106
- .dds only full paths (waves_small_xz.dds in 0x141d16800), no keyed loader; .rdp/.data/.a7me/.pem/.fxb/.a6cam/.portraitcam no bare string — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1107-1108
- Level-3 openers: .dds 0x141db9090; .ctt 0x141dd11e0 (GetHeight 0x141dd8730, UploadPages 0x141dd41c0, Materialize 0x141dd1b30); .tmc 0x141ddcbe0, 0x141e14700, 0x141e280e0, 0x141ddecd0 (stride 141ddf2dd, index 141cf8770); .rdm FUN_144286700 / 0x144287560; .prp 0x141f05280, 0x141ca9ff0, 0x141cda081; .cfg 0x141d0a860; .data 0x14009c4b0 — [LEAD (old doc, mixed labels)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:956-973, :1060-1062
- Implicit loads: X.a7m → X.a7minfo (FUN_1411710e0); <folder>/_gamedata/<name>/gamemapimage.png (FUN_141177b00, "/_gamedata/" 0x145150e20, "/gamemapimage.png" 0x145150df8); meshes/<level>/<x>x<y>.tmc (FUN_141ddc8f0, level [RBX+0x14] 141ddc966, x [RBX+0xc] 141ddc96d, y [RBX+0x10] 141ddc96a); mapimage.png/activemapimage.png no literal — [CONFIRMED / NOT FOUND] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1150-1155
- TextureMip0 rule: FUN_141ec11f0 "%ls_%u.dds" 0x14520d238, index 0 from FUN_141ebca50 (141ebd3c5 XOR R8D,R8D) — [LEAD (old doc)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1130-1131
- DLC roots: 0x142046a60 stores 23 roots (dlc01–12, dm, cdlc04/05/06, eoy21, …) at this+0x138; search code not found — [CONFIRMED / OPEN] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1160-1161
- Build-time template `{}/rdm/{}_decal_detail{:0>2}_lod{}.rdm` at 0x141dfed15 in range of Config/ConfigOptimizer.cpp, `rd3d::OptimizeFileConfig` 0x141df5250, `rd3d::OptimizeProps` 0x141df4790 — [INFERRED build-time]; note RDM doc gives OptimizeProps 0x141df4470 (contradiction recorded) — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1162-1164; Old docs/anno1800/ANNO1800-04-RDM-MESH-SKELETON.md:543
- data/ui/studio/generated/{}scene / {}sceneconsole (0x1442357a5, 0x144235805, call 0x140411a30; 0x14422a315/0x14422a193) — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1165
- Session functions: LoadIsland 0x141dbeb20, DoFinalizeLoading 0x141dbf970, ProcessResource 0x141dbdec0, SerializeBinary 0x141dd6890 — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1166-1167
- Root gamedata.data opener FUN_14072f230 ("gamedata.data" 0x1450dda78, ref 14072f29a); mapinfo FUN_1411710e0; MapTemplate FUN_141171990 (PlayableArea 0x145150d90, GlobalAmbientName 0x145150dd0, HasWater, HasTerrain); rd3d.data UTF-16 0x1450763e0 opened at 0x1411764b6 in FUN_1411763e0 (also FUN_140288470) — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:800, :883-886
- Field typing: typing by name is not the engine rule (`Position` is float2/float3/int64 in different serializers); 59 paths in ANNO1800-FIELD-TYPES-EXE.tsv — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1171-1175
- Data→exe index: 12,822 names, 12,058 located at 31,805 sites; MinY/MaxY → 0x140099860 (0x141ddeb32/48); HasMesh → 0x140099a40; DiffTexFileName → 0x14009da60 (0x141cd5221); GUID → 0x140099720 (0x14040d54c); InternalID/ParentID → 0x140708c60; VoxelSizeRS → 0x140099ae0; frequent readers 0x140090840, 0x14008c250, 0x14008b280, 0x140090960, 0x14008cbc0 — [CONFIRMED (tool)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1179-1187
- Object guid int32 (`guid` 3 sites, `GUID` 41 at the 4-byte reader); 0/−1 skipped — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1144
- Open: per-extension resource factory; .dds/.rdp loader and .ifo parser by extension — [OPEN] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1114, :1422-1423


### Old: PropGrid (`rd3d.data`) layout
- `0x141efe3b0` body `0x141efe3b0..0x141efed12`: FNV-1a64 probe `0x141efe52a MOV RCX,-0x340d631b7bdddcdb`, loop `0x141efe550` (`IMUL RCX,0x100000001b3`), `0x141efe564 AND RDX,[R14+0x38]`, `*(ushort*)(node+0x30)` tag id, -1 -> return 1; read `0x141efe65b CALL 0x14009c350`; write `0x141efe678 CALL 0x140098f20` — [PROVEN] — src: 07:242-245
- Read body: `0x141efe6e9 FUN_14009ccc0(param_2,"FileNames")` (exists?, literal `0x1452103d8`), `0x141efe703 FUN_14118d5b0(param_2,"FileNames",grid+0x18)`, `0x141efe70f LEA R8,[RBX+0x48]`, `0x141efe716 CALL 0x141f1f460` ("Instances" `0x1452103e8`), `0x141efe71b >>6`, `0x141efe727 ADD dword [R14+0x238],EAX` (session prop counter); legacy (no FileNames) `0x141efe73b CALL 0x141f2c2a0` read "Props" 0x58 stride, `0x141efe742 CALL 0x141f2c420` write, `0x141efe74e MOV RAX,0x2e8ba2e8ba2e8ba3` (/0x58), `0x141efe769`; `0x141efe770 LEA RCX,[R14+0x220]` append grid to `session+0x220..+0x230` — [PROVEN] — src: 07:247-253
- PropGrid object 0x60 bytes (`FUN_1443d5968(0x60)` `0x141efe689`/`0x141efe68e`, ptr RBX `0x141efe693`): +0x00/+0x08/+0x10 `vector<Prop>` legacy stride 0x58; +0x18/+0x20/+0x28 `vector<std::string>` FileNames stride 0x20; +0x30/+0x38/+0x40 third vector UNKNOWN; +0x48/+0x50/+0x58 `vector<Instance>` stride 0x40 — [PROVEN / UNKNOWN] — src: 07:255-263
- `FileNames` generic string-array codec `0x14118d5b0`: read `0x14118d621 MOV EBP,[RCX+0x28]` child count, `FUN_1400c8440(vec,count)`, count × `FileDb_ReadString`; write `FileDb_WriteTag`, strings, 8-byte 0; UTF-16 stride 0x20 (`Rd3d.xml` declares `PropGrid/FileNames/None` Utf16) — [PROVEN] — src: 07:265-267
- `Instances` `0x141f1f460`: `0x141f1f4a3 CALL 0x1400b1f40` + SelectChunk, `0x141f1f4db MOV EBX,[RCX+0x28]` count, resize stride 0x40, loop `0x141f1f533 FUN_141f346e0`; `0x141f346e0`: element tag `""` (`0x14504cb43`, anonymous), write `0x141f34737`, read `0x141f3470c FUN_140099350` — [PROVEN] — src: 07:269-271
- Instance element `0x141f366e0`: +0x00 `Index` int32 default -1 (`0x141f366f0 LEA RDX,[0x14510382c]`, `0x141f366f7 mov r9d,-1`, `FUN_1400997c0`); +0x04 `Position` 3×float default (0,0,0) (`0x141f3671f LEA RDX,[0x145050fa8]` -> `FUN_14009a690`); +0x10 `Rotation` quaternion default (0,0,0,1) (`0x141f36735 LEA RDX,[0x145102b20]` -> `FUN_140df5ac0`; identity `0x140df5b3c mov [rdi+0xc],0x3f800000`); +0x20 `Scale` 3×float default (0,0,0) (`0x141f36745`/`0x141f36753` zero stores, `0x141f3675b LEA RDX,[0x145127b08]`); +0x2c `Color` 4×float default (1,1,1,1) (`0x141f3676a` -> `FUN_140df5bf0` hardcodes "Color" `0x140df5c05 LEA RDX,[0x14511f2f0]`; `0x140df5c6f..0x140df5c83`); +0x3c `AdaptTerrainHeight` 1 byte default 0 (`0x141f3677d LEA RDX,[0x1451ea018]` -> `FUN_140099a40`, `0x141f36791 jmp`) — [PROVEN] — src: 07:272-281, 07:640-644
- Element without Scale collapses the prop (default 0); Position/Scale omitted when (0,0,0) (`0x14009adee..0x14009ae17`); Rotation/Color always written (`0x140df5b53`/`0x140df5c9a`); no `Flags` on a prop instance — [PROVEN] — src: 07:283, 07:644-646
- `Index` -> FileNames written at save time by binary search over sorted FileNames (write path `0x141efea8d` mesh object `[RAX+0x30]`, `0x141efeaf2 LEA R12,[RDX+0x28]` descriptor string, `0x141efeaaa` Index=-1, Position `0x141efeab2`/`0x141efeabd`, Rotation `0x141efeac4`, Scale `0x141efead2`/`0x141efead8`, Color `0x141efeadf`, AdaptTerrainHeight `0x141efeae8`, `0x141efeb04 SAR RDI,5`, binary search `0x141efeb10`, `0x141efeb26 CALL 0x140054040`, `0x141efeb74 MOV [R13],R14D`); on load `Index` copied verbatim — not validated or remapped — [PROVEN] — src: 07:283-289
- No engine validation of non-finite transforms (`0x141efeab2...`) — [PROVEN (absence in path)] — src: 07:320
- Descriptor reader `FUN_141f05280` reads "MeshFileName" (`0x145210458`, `0x141f0542c` -> `FUN_140077c70(param_2,"MeshFileName",desc+0x48)`) plus "VertexFormat", "AlwaysVisible", "Indestructible"; `FileNames[i]` -> `.prp`/`.brp` descriptor -> MeshFileName -> `.rdm` (MeshFileName read PROVEN; FileNames->descriptor step INFERRED) — [PROVEN / INFERRED] — src: 07:289-292
- Legacy `Props` element `0x141f367a0` (0x58): +0x00 "FileName" string (`0x141f367ca LEA RDX,[0x145050f88]`, `0x141f367d4 CALL 0x14009da60`; empty default `0x141f367b0`/`0x141f367bc`), Position +0x20, Rotation +0x2c, Scale +0x3c, Color +0x48 (`0x141f3685a JMP 0x140df5bf0`); 0x20+0xc+0x10+0xc+0x10 = 0x58; read only when FileNames absent; 0 shipped users — [PROVEN] — src: 07:294-298, 07:4862
- Renderer feed: `rd3d::CSession::ProcessResource` `0x141dbdec0`: `0x141dbe0d1 CALL 0x141dd6890` (`CTerrainIsland::SerializeBinary(*(rbx+0xf8), rbx+0x20)`), `0x141dbe0f2 CALL 0x141e0dae0` (R8=`*(rbx+0x100)`), `0x141dbe10b CALL 0x141e0db60` (R8=`*(rbx+0x108)`), `0x141dbe143` container `[RBX+0x110]` must exist, `0x141dbe160 CALL 0x141efce70` pre-check, `0x141dbe16d MOV RAX,[0x1462d7748]`, `0x141dbe174 TEST byte [RAX+0xe4],0x10` render feature bit, `0x141dbe17b JZ 0x141dbe195` grid skipped when clear, `0x141dbe188 CALL 0x141efe3b0` — [PROVEN] — src: 07:300-305
- Downstream by string (consumer instruction UNKNOWN): `FUN_141f05280` (MeshFileName), `FUN_141f03c00` ("PropMeshVB" `0x145210448`), `FUN_141f07da0` ("cbProp" `0x1452104f8`), `FUN_141f087a0` ("ENABLE_PROP_SHADOW_GPU_CULLING"); nothing in the gamedata chain touches the renderer; O5 consumer of `session+0x220` UNKNOWN — [PROVEN strings / UNKNOWN consumer] — src: 07:305-307, 07:4790
- Census: PropGrid 2,181,668 instances over 15,927 file slots (287/301 islands; 14 empty grids are valid islands); `AdaptTerrainHeight` 258/301 ×384,173 written only when true; Scale ≈0.83..1.1, 0 non-finite; 653 distinct props (early report); `.brp` FileNames 78 occurrences — [MEASURED] — src: 07:1214, 07:1226-1236, 07:646, 07:1095, 07:3037, 07:2772, 07:3018
- B11 early report: 14 islands declare no prop files; 2 (`colony01_m_06`, `colony01_m_06_river_01`) name `rock_coast_0{1,2,3}.prp` not in index — they resolve to shipped `.brp` twins — [INFERRED (early report)] — src: 07:2991-3009, 07:3018

### Old: File-reference fields
- `FUN_14009da60` = `FileDb_ReadStringField`; `FUN_140099f60`, `FUN_1400b17a0` numeric/other variants — [PROVEN] — src: 07:803
- Census of reference fields: `Meshes/map/None/GroundObjects/None/FileName` 7,105; `Config/LowPolyData/TextureSets/None/DiffTexFileName` 3,745, `GlossTexFileName` 3,561, `MetalTexFileName` 3,036; `Prop/LowPolyData/TextureSets/None/...` 606/459/458; `PropGrid/FileNames` 602/574; `Terrain/MaterialSetFileName` 406; `EffectFile/Shaders/None/PrecompiledBinaryFileName` 96 — [MEASURED] — src: 07:803-807
- `FUN_141cd51d0` LowPolyData texture-set reader: `DiffTexFileName` (`0x1451ec808`) +0x00, `GlossTexFileName` (`0x1451ec868`) +0x20, `MetalTexFileName` (`0x1451ec850`) +0x40, `MinUV` (`0x1451ec884`)/`MaxUV` (`0x1451ec87c`) via `FUN_140099f60`; then "DiffAlphaData" in FNV-1a 64 map; `0x141cd5221` -> `0x14009da60` UTF-16 — [PROVEN] — src: 07:809-812
- `FUN_141e0ed00`/`FUN_141e162e0` read `GroundObjects` (`0x145201db8`) via `FUN_14004f950`, `FUN_1400b1f40`, `FUN_14009c350`, then `FUN_141e117d0`/`FUN_141e24f50`/`FUN_141e22cb0` read ground-object meshes — [PROVEN] — src: 07:813-814
- Material slots `FUN_141cd5d10` branch on `param_2[1]`: mode 0 `DIFFUSE_ENABLED` (`0x1451eac70`) + `cModelDiffTex` (`0x1451ea598`) +0x00, `NORMAL_ENABLED` (`0x1451ec8f0`) + `cModelNormalTex` (`0x1451ec8e0`) +0x20, `METALLIC_TEX_ENABLED` (`0x1451ec918`) + `cModelMetallicTex` (`0x1451ec900`) +0x40; mode 1 `cPropDiffuseTex` (`0x1451ec948`) +0x00; pairs at `0x141cd5d4a`/`0x141cd5d5b` call `0x141cd5d7b`, `FUN_141cd6000` (flag lookup `FUN_141ecca20`, empty name when bool +0x20 is 0); only caller `FUN_141cd9050` ("Unexpected material index {} in '{}'") — [PROVEN] — src: 07:817-822
- 3,948 shipped `.prp` materials name `cPropDiffuseTex` without `DIFFUSE_ENABLED` (flag in 10 `.prp`); loader records `DisabledByFlag` (9,915 references) and still follows; proposed rule "only *FileName + gated c*Tex" not adopted (would drop `cHeightMap` 2,622, `cSeparateAOTex` 8,438, cloth/wind-ripple, `MovieTexPath`, `TexturePath`); `Terrain/TintMapLevels/BaseTextureData/{map,width,height}` never followed — [MEASURED] (C13) — src: 07:822-826, 07:4772

### Old: Implicit loads — UTF-16 naming templates
- `/_gamedata/` `0x145150e20` used by `FUN_141177b00` (`0x141177b54`), `FUN_141dd96a0` (`0x141dd9705`); `/gamemapimage.png` `0x145150df8` (`0x141177bfa`); `/meshes/` `0x145201d60` (`FUN_141ddcd00` `0x141ddcd73`, `FUN_141ddc8f0` `0x141ddcf86`); `%ls%d/%d%s%d.tmc` `0x145201d38` (`FUN_141ddc8f0` `0x141ddc98b`, `FUN_141dde0f0`, `FUN_141dde370`) -> `.../meshes/<level>/<x>x<y>.tmc`; `.a7m`/`.a7minfo` `0x145150d18`/`0x145150d28` (`FUN_1411710e0` `0x141171137`/`0x141171169`, `FUN_141188cf0`) — [PROVEN] — src: 07:836-842
- `FUN_141177b00` (0x1a3 bytes): base from island +0x40 (`FUN_1400883d0`), `FUN_140088a30`, `FUN_140088700`, `FUN_140051850(buf,&UNK_145150e20)`, `FUN_14004e610`, `FUN_14004e7f0`, append `&UNK_145150df8` length 0x11; examples `data/sessions/islands/pool/moderate/moderate_l_01/_gamedata/moderate_l_01/meshes/0/0x0.tmc`, `data/dlc01/.../moderate_3rdparty06_01/_gamedata/moderate_3rdparty06_01/gamemapimage.png` — [PROVEN] — src: 07:844-847
- `FUN_141ddc8f0` runs on island destroy (releaser); page requester is `FUN_141dde030` (also `0x141dde330`) — [PROVEN] (C11) — src: 07:848-849, 07:4770
- Whole-level rule: whole when `(int)(NodeSize·2^L·UnitScale + 0.5) >= 128` (`CMP EAX,0x80`, 0.5 = `0x3F000000`) or last level, else streamed (`0x141ddcdf7..0x141ddce27`); `moderate_l_01` 7/8/9 whole, 0-6 streamed; 136/136 islands: 302 whole-level pages, 948 streamed levels — [PROVEN] — src: 07:849-851
- `mapimage.png`, `activemapimage.png` have no literal — follow explicit references only — [NOT FOUND] (O24) — src: 07:852, 07:4809

### Old: Files per island and shared families
- Per island (moderate_c_01): `.a7m` 1; `rd3d.data` 1; `gamedata.data` 1; `.a7minfo` 1; `meshes/<L>/<x>x<y>.tmc` 775; `normalmaps/<L>/<x>x<y>.ctt` 1,787; `tintmaps/<L>/<x>x<y>.dds` 2,933; no other families; `.mem_bnk` 5 in `data/dlc06/sessions/islands/membnks/` (sound); no `.a7me`, map image or separate water grid inside island folders — [MEASURED] — src: 07:869-883
- Archive-wide: 442,067 files, 38 archives, `file.db` v3; 258 island folders; 301 `.a7minfo`; 394 `gamedata.data` (301 island + 93 `.a7t` session worlds); 301 `rd3d.data`; `--verify-all` 442,067 ok, 80,587,678,611 B — [MEASURED] — src: 07:860, 07:973, 07:1090-1091, 07:1121
- Medium island: `.ctt` 63 / `.tmc` 26; models 244 / 3,459 instances on one island; `.rdm` 23,790; `.dds` 160,374; shaders 156 source (89+67), 56,832 `.fxo` — [MEASURED] — src: 07:1138-1140
- Shared families: `.dds` 160,374 (93,885 outside island folders); `.wem` 70,997 (Wwise); `.fxo` 56,832; `.ctt` 52,547; `.tmc` 26,339; `.rdm` 23,790; `.ifo` 10,206 (`<Info>` BoundingBox/Position/Rotation, no reader); `.cfg` 7,927; `.bfg` 7,885 (binary geometry blob); `.brp` 3,424 (FileDB prop descriptor); `.prp` 3,405; `.py` 2,185; `.pyc` 2,151; `.fc` 2,017 (`<DummyRoot><Groups>` XML); `.png` 979; `.json` 864; `.data` 695; `.xml` 415; `.rdp` 307 (particle/effect); `.a7m` 301; `.a7minfo` 301; `.a7me` 258; `.txt` 242; `.dectest` 143 — [MEASURED] — src: 07:2805-2828
- `.brp` and `.prp` share stems; viewer prefers `.prp` — [LEAD (old doc, unconfirmed)] — src: 07:2814
- Declared engine inputs in viewer profile `GameEngineTextureSet` (`foam01.psd`, `noise_tex_3_16.png`, `noise01.png` not in index; `noise_3d.dds`, `underwater_heightmap_quarter_0.dds` present, unread); `default.pfx` never read at run time — [MEASURED / LEAD] — src: 07:2832-2846
- 98,318 reference occurrences have no viewer reader (by family: `.cfg`->`.png` 29,506; `.cfg`->`.rdm` 22,446; `.cfg`->`.psd` 21,622; `.prp`->`.psd` 15,026; `.prp`->`.png` 5,899; `.cfg`->`.prp` 3,483; `materialset.xml`->png/psd 336); 104 fields carry a game path; 250,907 followed; largest `Config/Models/Config/Animations/Config/FileName` `.rdm` 21,459 — [MEASURED] — src: 07:1094-1104
- Material-set slush/subsurface textures: `SlushDiffuseTexture`/`SlushNormalTexture`/`SlushHeightTexture` 101 each + `SubSurfaceTexture` 33 — [MEASURED] — src: 07:1104, 07:2767-2777
- Every field that names a file (ISLAND-REFS 2026-11-07 table: family, field, ext, occurrences, followed-by-viewer), e.g. cfg `Config/PropContainers/Config/Props/Config/FileName` .prp 28,568; prp `Prop/MeshFileName` .rdm 25,383; cfg `Config/Models/Config/Animations/Config/FileName` .rdm 21,448; prp `cPropDiffuseTex` 19,533; cfg `cModelDiffTex` 17,537; cfg `cSeparateAOTex` .png 17,373; cfg `Config/Models/Config/FileName` 17,096; rd3d `PropGrid/FileNames/None` .prp 15,849; `cModelNormalTex` 14,849; prp `cPropNormalTex` 13,438; cfg `Config/Files/Config/FileName` .cfg 13,433; ... cloth (`Config/Clothes/Config/FileName` 959, `cClothDiffuseTex`, `cClothNormalTex`, `cClothRippleTex`, `cClothDyeMask`), decals (`Config/Decals/...`, `DetailTemplateFileName` .prp 3,467), `cNightGlowMap` 815, `cModelSpecOcclusionTex` (no shipped shader reads it), `cPropTintTex` 364 (Plant effect only), `cPropArcticSpecTex`, `cPropTerrainArcticSpecTex`, `cWaterDetailTex`/`cWaterDetailNormTex`/`cWaterFlowTex`, `cSubSurfaceTex`, `Config/Lights/Config/LightTexture` 18; ambient.xml `DiffuseCubePath0..2`, `SpecularCubePath0..2`, `SkyBoxPath`, `SkyBoxPathNight`, `LUTTexturePath` 177 — [MEASURED; "followed" column is viewer state, LEAD] — src: 07:2692-2797
- Shader gates cited for unfollowed keys: `DISABLE_SEPARATE_AO_TEXTURE`, `ENABLE_MODEL_WIND_RIPPLES`, `DISABLE_NIGHT_GLOW`, `DISABLE_DYE_MASK`, `NORMAL_MAP_ENABLED`; parallax `cHeightMap` in `include/model_materials.fxh:17` — [LEAD (old doc, unconfirmed)] — src: 07:2698-2771

### Old: Content layers
- `data\script` 4,850 files 70,091,825 B: CPython 3.5 `lib\` (2,078 .py, 2,053 .pyc, pip 8.1.2, requests 2.11.1, jira 1.0.7, tlslite 0.4.9), `pydevd\` 191, 29 Anno files 45,934 B — [MEASURED] — src: 07:1125
- `data\config` 417 files: `assets.xml` 289,292,488 B; `properties.xml`+`templates.xml` 2,076,316; `gui\texts_*.xml` 13; `engine\` 154 / 1,039,041; `http\` 78; `portraitcam\` 84; `street\` 47; `game\` 5; `online\` 2; `defaultstamp\`+`scenedata.json` 17; `data\infotips` 788 (one JSON per GUID) — [MEASURED] — src: 07:1126-1127
- `engine\`: `ambientsettings\` 27 global + 89 local; `material_sets\` 19 (`terra_01.xml` 11,606 B); `posteffects\post\` 12; `prop_sets\prop_sets.xml` 61,715; `enginesettings\default.xml`/`extended.xml` 7,731; `underwater\underwater.xml` 1,788; `unit_scales\unit_scales.xml` 6,080; `animations.db` + `imageinfos\` 328,432 — [MEASURED] — src: 07:1129-1131
- Ambients census (8): south_america_caribic_01 123, Moderate_01 88, Colony_02 35, DLC03_01 32, Moderate_01_warm 16, Colony_02_scenario02 5, Colony_02_new_sb_horizon_bright 1, DLC03_02 1; vegetation sets (6): Colony 110, Moderate 64, Colony02 32, Arctic 27, None 4, DLC10_Scenario02 3 — [INFERRED (early report)] — src: 07:3050-3082
- Shared dependencies (LINKAGE early report): island-local refs 148,544; shared 220,664 (3,618 distinct); 0 missing; `prop_sets.xml` and `m_default_spec_0..4.dds` on 301 islands; terrain texture pool dds chains `_0.._4` — [INFERRED (early report)] — src: 07:3237-3448
- Rule stated by the source: parameters from `data\config`, semantics from the exe, geometry from the bundle and `data\graphics` — [LEAD (old doc, unconfirmed)] — src: 07:1142-1143

### Old: FileDB name catalog (NAMES early report)
- Families: `effect .fxo` 56,832 docs, 56 tags / 62 attributes; `height page .ctt` 52,547, 4/5; island gamedata 301, 110/68; island rd3d 301, 20/42; island/session info 394, 16/26; `mesh page .tmc` 26,339, 3/10; `prop .brp` 3,424, 6/24; session gamedata 93, 102/68; 0 unreadable; 215 distinct tags, 223 attributes — [INFERRED (early report)] — src: 07:3510-3522, 07:3741
- `.fxo` tag set: ComputeShader/Buffers/SRVs/UAVs, ConstantBuffers, Constants, ConstantsSRV/UAV, Desc, DomainShader*, EffectFile, Elements, GeometryShader*, GlobalBinding, GlobalConstantBuffers, GlobalDefines, GlobalResourceConstants, GlobalsSRV/UAV, HullShader*, Inputs, LocalConstantBuffers, LocalDefines, LocalResourceConstants, Parameters, Passes, PixelShader*, RenderStateBlocks, RenderTargets0..7, RootSignature, SamplerStateBlocks, ShaderStages, Shaders, StateBlocks, States, Techniques, TemplateConstantBuffers, VertexLayout, VertexShader*; attributes include BindGlobalDescriptorTable, BindMaterialDescriptorTable, BindPoint, ByteCode, ByteCodeSize, DynamicColor0..7, DynamicDepth, NumGlobalConstantsCB/SR, NumMaterialConstantsCB/SR, PrecompiledBinaryFileName, PrecompiledShaderFileName, RangeCount/Index/Offset, Register, RegisterSpace, ResourceBindFlag, ResourceSlot, ResourceStates, RootFlags, RootSignatureName, ShaderRegister, SourceHash, StateBlockName0..3, TableIndex/Offset/Type, TemplateName, Topology, UniformParameterValues, Visibility — [INFERRED (early report)] — src: 07:3553-3720, 07:3755-3943
- `.ctt` tags `Data`, `Deltas`, `Downsampled`, `HeightMap`; attrs `QuantBits`, `ScaleFactor`, `width`, `height`, `map`; `.tmc` tags `GroundObjects`, `Meshes`, `map`; attrs `Coverages`, `FileName`, `ID`, `Indices`, `PositionsXZ`, `RotationsY`, `UsedMaterialBits`, `Vertices`, `width`, `height`; `.brp` tags `Data`, `LowPolyData`, `Materials`, `ProbeGrid`, `Prop`, `TextureSets`; attrs `BoxMax`, `BoxMin`, `Color`, `DiffAlphaData`, `DiffTexFileName`, `Dimensions`, `Flags`, `GlossFactor`, `GlossMetalData`, `GlossTexFileName`, `GridOriginRS`, `Indices`, `IrradianceBlue/Green/Red`, `MaxUV`, `MetalTexFileName`, `MinUV`, `Occlusion`, `SH`, `TexSetIdx`, `Type`, `Vertices`, `VoxelSizeRS` — [INFERRED (early report)] — src: 07:3522-3966

### Old: Boot read order
- 0x1450551f8 = UTF-16 maindata/file.db (file offset 0x50547f8, .xtext); uStack_60 32-byte buffer receives MD5 (0x14009c4b0); file.db read before any maindata\*.rda and config XML — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:67-69
- Order: 1 maindata/file.db 0x1450551f8 0x1400e0e29→0x14007d2a0 (failure → return 0, boot aborts); 2 maindata/checksum.db 0x1450551c8 0x1400e0e85→0x1400e0450 LoadFileWithHash (call 0x1400e0e99); 3 assets.xml 0x1450510f0 0x1400e0eb3→0x1400e01a0 LoadXmlByPath (0x1400e0ec0); 4 properties.xml 0x145055280 (0x1400e0eda/0x1400e0ee7); 5 templates.xml 0x145055220 (0x1400e0f01/0x1400e0f0e); 6 maindata/benchmark.rda optional 0x1450552e0 0x1400e0f28→0x140052fe0, split on | at 0x1400e0f50..0x1400e0fd1, then 0x140080500/0x14007e480; direct mount 0x1400e10a6 call 0x14007e480 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:79-88
- Extra calls: 0x1400e0e48/0x1400e0e54 → 0x140082410 twice on [obj+0x110] after file.db; 0x1400e0e65 → 0x1400813a0 when byte[obj+0x1b0]!=0; 0x1400e105c/0x1400e107c → 0x140080500 (VFS_Exists) in benchmark block — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:89-92
- Viewer GamePathTable (GameProfiles.cs) lists assets/templates/properties in catalogue order, not engine call order — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:92-93
- CFileTree_Load 0x14007d2a0: 0x140079700 probe → 0x1400982f0 reader ctor → CFileIO_LoadAndHash 0x14009c4b0 (loads via 0x14009deb0; MD5 init 0x144416a40 / update 0x144416a90 / final 0x1444168e0; hashed as loaded) → FileDb_ParseFooter 0x140099120 → ArchiveMap (0x145050530) lookup at 0x14007d33b → CFileTree_ReadSections 0x14007db50 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:95-98
- What LoadFileWithHash does with the digest (compare/log) — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:100-102
### Old: file.db sections and archive mount
- 0x14007db50 requests FileTree (0x145050540, id 3, 0x14007de8f), ArchiveFiles (0x145050550, id 6, 0x14007ded7), LastArchiveFile (0x145050560, field 0x8009, 0x14007dfab), ResidentBuffers (0x145050570, id 7, 0x14007e000); ArchiveMap id 2 looked up by 0x14007d2a0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:106-108
- Mount loop 0x14007e3f9..0x14007e437: alloc 0xa8 CFileIO node (0x14007e402/0x1443d5968), 0x14007d080 ArchiveFiles[index] = [vfs+0x50]+index*0x28, 0x14007c870 open archive; vector order — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:109-116
- Shipped ArchiveFiles (file.db offset 0x1b62cd30): data0..data33.rda, de_de0, en_us0, fr_fr0, ru_ru0 (38); LastArchiveFile repeats ru_ru0.rda at 0x1b62d920; names stored verbatim UTF-16, 0x14007c870 → 0x1400757a0 copies, then 0x14007ee90 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:118-121
- Bounded builder UTF-16 maindata/{}{}.rda 0x1450c5e18 (file off 0x50c5418) in 0x140728380(param_1,u16 index): rejects index>10, 0x40-byte record [global+0x518+index*0x40] via 0x140232b70, formats via 0x140411770, 0x140079700(path,0x8000000); only caller 0x140727d80 at 0x140727ec8 (index<0xb, [global+0x524+index*0x40]; called from 0x1403f0d58, 0x1407281db, 0x140728499, 0x1407284b8, 0x14249a777) — language/selection path, runtime table — [PROVEN] (purpose INFERRED) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:121-126
- 0x14007db50 polymorphic on byte[obj+0x40]: ==0 WRITE arm (0x140098f20 "FileTree" → 0x140084920 → 0x140098ec0 WriteEnd → "ArchiveFiles" → 0x140084980 per 0x28 record); else READ arm (HashMap_Find(obj+0x48, FNV1a64(name)), FNV 0xcbf29ce484222325/0x100000001b3, 0x14009c350 SelectChunk, 0x140084920, 0x140084a20 per record). Section id u16 at entry+0x30 of name→id map; 0x140098f20 (obj,name) → 0x1400b1cc0(obj+0x48,name) appends (id<<32). Boot runs read arm; 0x14007db50 does not call 0x14007e480 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:128-134
### Old: file.db container format
- BlueByte FileDB v3 (08 00 00 00 FD FF FF FF; v2 = FE FF FF FF), 589,185,296 bytes; records u32 length, u32 id (8-byte header u32 len,u16 tag,u16 0), payload padded to 8; id<=0 closes, id>=0x8000 attribute, else opens a tag — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:141-143
- Footer (last 16 bytes at 0x231e4100): 0x231e3ff8 section table offset, 0x231e4050 field table offset, 8, sentinel 0xFFFFFFFD; 0x140099120 reads last 0x18 bytes, also accepts 0xFFFFFFFE; 0x140098f20 FileDb_WriteTag mirror writer — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:143-146
- v1 (up to GU 12): u16 id, 7-bit lengths, unpadded, dictionary name\0+u16 id, int32 offset at -4; v2/v3: -32 zero 8 B, -24 u32 0,u32 nodeCount, -16 tag offset, -12 attribute offset, -8 magic; dictionaries u32 count,u16 ids[count], NUL names padded to 8 (sources RDAExplorer wiki, FileDBReader wiki, BBStructureParser_V1/V2.cs, VersionDetector.cs, xforce xml_filedb_reader.cc, AnnoMods.BBDom) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:146-153
- Section table 0x231e3ff8: count 6, ids 2,3,6,4,5,7 = ArchiveMap (header 0x00, empty), FileTree (header 0x08, body 0x10..0x1b62cd30, 459 MB), ArchiveFiles (0x1b62cd30), PathMap, FileMap (ids 4/5 also dir/child tags), ResidentBuffers (0x1b62d950) — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:155-158
- Field table 0x231e4050 (11): 0x8001 FileName, 0x8002 ArchiveFileIndex u32, 0x8003 Flags u32, 0x8004 Position u64, 0x8005 CompressedSize u64, 0x8006 UncompressedSize u64, 0x8007 ModificationTime u64 Unix s, 0x8008 ResidentBufferIndex u32, 0x8009 LastArchiveFile, 0x800A Size u32, 0x800B Buffer; 0x8000 structural Name — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:158-161
- First bytes: len=0 tag=2, len=0 tag=3, len=0 tag=4 dir "data", len=8 tag=0x8000 "data" (first string offset 32), tag=1, tag=4 "addon01" (len=14); pairs are {payloadLength, tagId}; list ends with zero-length 0x0000. Earlier brief assumption (child count/flags/id/size) wrong — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:161-164
- Grammar: directory := tag4 Name tag1 tag5 {entry} tag0; file := Name tag1 FileName [ArchiveFileIndex] [Flags] [Position] [CompressedSize] [UncompressedSize] [ModificationTime] [ResidentBufferIndex] tag0 — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:166-168
- Tag counts: 0x0000 1,106,447; 0x0001 1,068,118; 0x0004/0x0005 19,164 each; 0x8000 1,068,155; 0x8001 1,048,916; 0x8002 1,043,532; 0x8003 612,822; 0x8004 442,032; 0x8005/0x8006 442,035; 0x8007 441,372; 0x8008 3,412; 0x8009/0x800A/0x800B 1 each — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:168-171
- Leaf example 0x94680: english.txt → data/blacklists/english.txt, ArchiveFileIndex 16, Position 568314216, sizes 2746, time 1612286036 — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:171-173
- PathMap node carries two anonymous 0x8000 attributes (never rebuild paths by concatenation); 17,093 of 1,048,916 records wrapped in FileMap; FileName (UTF-16LE, no terminator) is the only authoritative path — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:173-175
- Counts (filedb_layout_probe.py): 1,048,916 file records, zero duplicate paths; Flags=8 tombstones 606,849; Flags=4 resident 5,278; Flags=1 695; no Flags 436,094; no ArchiveFileIndex 5,384 (= data0.rda); live 442,067 = 441,372 flat + 695 nested *.a7m|gamedata.data / |rd3d.data; node count u32@-20 6,650,774 = nodes + root; content end 0x231E3FF8. Correction: earlier "7,757,227 records" = 6,650,773 nodes + 1,106,454 terminators — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:183
- Omission rule: numeric attributes written only when non-zero (absent = 0); residency = Flags & 4; absent ResidentBufferIndex = buffer 0 (5,278 resident, 3,412 with index, 1,866 .cfg in buffer 0) — [PROVEN] (data; AnnoRDA FileSystemWriter.cs) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:184-186
- Tombstone: 0x140080500 computes ~(byte)(*(uint*)(entry+0x28)>>3)&1 — bit 3 set ⇒ not existing (example balancing.xml, index 13, Flags=8) — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:187-188
- Resident bodies at 0x1b62d960: 0x1b62d970 41,817,526 B <Config><ConfigType>MAIN; 0x1de0ef50 52,332,121 binary 02 00 01 80; 0x20ff75d8 18,036,182 <Info><BoundingBox>; 0x2212abd8 17,535,987 <DummyRoot><hasValue>1 — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:189-191
- Lookup: assets.xml → index 33, Position 306648, size 289292488, time 1731330697; 3rd_party_jailer.xml omits index, Position 92807, size 2724 — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:191-194
### Old: RDA reader
- Rda_ReadHeader 0x140076d80 reads 0x318 = 792 bytes, compares "Resource File V2.2" (0x145050360) — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:196-197
- Rda_NextBlock 0x140076ea0: block header in reader +0x3c0 flags, +0x3c4 count, +0x3c8 compressed, +0x3cc uncompressed, +0x3d0/+0x3d8 next; Rda_LoadBlock 0x140076f80: 0x230-byte entries path +0x000 (520 B), +0x208 offset, +0x210 compressed, +0x218 uncompressed, +0x220 time; shipped archives uncompressed (+0x210==+0x218), 57,294 entries in data0/data1 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:198-202
- 0x14007e480 parses directory into resolved 0x38-byte entries (stores 0x14007e7de..0x14007e821): +0x00 index, +0x08 Position = base+[r14+0x208], +0x10/+0x18 sizes, +0x20 time, +0x28 Flags, +0x2c nested index, +0x30 CArchive*; inserts via 0x14007e862 call 0x14009f700 PathTrie_Insert — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:202-205
- .a7m container = RDA V2.2 holding rd3d.data + gamedata.data: header 0x318, u64 first-block offset at +0x310 (0x140076d95/6d9c/6da5, 0x140076e5b); block 0x20 B at 0x140076ee2; payload stored before its header (blockOffset − storedSize), zlib when flags&1 (0x140076ffb); entry 0x230 (0x14007e6bf); fetch VFS_Stat → PathTrie_Find; zlib member must begin 78 01 (0x140093859/385f), drops 2+4 Adler bytes (0x140093865) — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:898-903
- Positive control colony03_d_02.a7m: block @0x21a3 → payload @0x2179 (42 B) → 560 B → gamedata.data at 0x318; tools/rda_entry.py reads 51,889 entries data10.rda, 66,422 data22.rda — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:903-905
### Old: Archive priority and VFS
- 0x14009f700 stores seven qwords into slot from 0x1400a0db0(param_1+0x18,…) without existence test — last insert wins; PathTrie_Find 0x14009fb60 lowercases (0x41..0x5a +0x20), splits on / (0x145050418), returns node+8 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:207-209
- Insert sites: 0x14007e862 + self-recursions 0x14009f98b, 0x14009f9dc (zero E9, zero absolute pointers to 0x14007e480); no comparator of archive numbers; ArchiveFiles vector order is the priority (0 data0 … 37 ru_ru0) — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:210-216
- Shipped duplicates resolve to highest: data/blacklists/english.txt → index 16, Position 568,314,216; enginesettings/default.xml (data0, data11, data19) → 19, Position 3,800 — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:211-215
- VFS_Open 0x140080740 (378 B): singleton 0x1462bc1b8 (0x140080763); gate 0x1400822d0(vfs,path) (0x14008076a); if vfs+0x252 (0x140080780) mod overlay 0x1400a9dc0(vfs+0x198,wstring) (0x140080808/0x14008080f); else/miss 0x14007f5f0 (0x140080873/876); vfs+0xc8 (0x14008087e) disables disk fallback 0x1400808c0 (0x140080892) — order mod overlay → archive trie → disk — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:218-223
- Same overlay-first shape: VFS_Exists 0x140080500 (0x1400a9b20), VFS_Stat 0x140080910 (0x1400aa0c0, then trie → 0x14007d080, entry +0x08 Position, +0x18 size, +0x28 Flags), VFS_Size 0x140080e20 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:223-225
- Disk fallback: 0x1443f9bf8 3-byte jmp 0x1443f8fb0 thunk to static CRT _stat64i32; 0x1400808c0 bool(void*,const std::string&,int64_t*) (sub rsp,0x50 — BN shows 0x30; 0x1400808e5 call; 0x1400808ee movsxd rax,dword[rsp+0x34]) — st_size 32-bit sign-extended, ≥4 GiB loose file would wrap — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:225-230
- Trie at obj+0x28 (0x14007e862, 0x140081230); lookup callers 0x14008067a, 0x140080b74, 0x140080e9e, 0x140081230 (in 0x140080f30), 0x14401bc07; 0x14007e480 callers 0x1400e10a6 (boot benchmark), 0x14007f6ad (in 0x14007f5f0), 0x14007fb5b (in 0x14007f870), 0x14007ea7b (recursion) — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:231-234
- 0x14007f5f0 open-by-path: hit → *out=entry[0x18]; miss → split, temp CArchive (0x14007c8d0, 608 B), 0x14007e480, recurse, destroy (0x14007ce60). Nested separator | : 0x140092650(path,&outer,&inner,1), 0x14009269a cmp word [r10],0x7c — maindata/data0.rda|inner/path — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:234-237
- CFileIO vtable 0x145050238: +0x18 read 0x140074c90, +0x20 seek 0x140075550, +0x30 length 0x140075720, +0x40 open 0x1400757a0 (CreateFileW-shaped 0xc0000000,1,0,2,0x8000080), +0x48 close 0x140075b10 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:239-241
- ModManager strings (file offsets): ModManager.cpp 0x509b050, "Loading mod {} / {}: {}..." 0x509b108, mods1/mods 0x509b118/0x509b11c, C:\Projects\Anno7\Game\mods\{} 0x54d9298, "{}: modinfo.json: {}" 0x5050cc0, fields ModID, CreatorName, DeprecateIds, ModDependencies, LoadAfterIds, ModName/English, IncompatibleIds, Category/English (0x5050d38..0x5050dd8). Mod-to-mod sort — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:243-247 **(confirmed 2026-12-29 — Job 153:** ModManager strings still stand; current virtual addresses in job 153 below; Mod-to-mod sort now PROVEN `0x140171ac0`/`0x140172900`/`0x140172160`/`0x140171280`.)**
- checksum.db = 5c95022cd1c0dc28055f03187bc14774; MD5(file.db)=4e72cc883480ea26b719089537dd6981; MD5(data0.rda)=a1f5a8a7a7f294cf47f7c19a2269aab6; formula md5(hex(md5(file.db))+"\r\n"+salt), salt 5443083368c9be33b50e3fdb3a8fa287 at exe file offset 0x5054758 (same block as wide checksum.db 0x50547DA, file.db 0x505480A) reproduces checksum.db — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:249-253
- AnnoRDA audit (commit a53cc5f): adopted Generator.cs, FileSystemWriter.cs omission rules, FileSystemReader.cs grammar, FileSystem.cs OverwriteWith (later wins); rejected FileSystemTags.cs ids (Position=0x8003…Flags=0x8007, wrong for this game), v1-only reader, FileMapContentsState — [INFERRED] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:255-260
- Editor mapping (viewer side): GameBootSequence.Run↔0x1400e0db0; GameFileDatabase.Open↔0x14007d2a0 (parse 1,744 ms); GameFileChecksum.Verify↔0x1400e0450; asset steps↔0x1400e01a0; RdaFileSystem.FromFileDatabase↔0x14007f5f0; RdaFileSystemReader↔0x14007c870; viewer has no mod overlay (largest difference). RdaConsole gameindex: live=442,067 deleted=606,849 resident=5,278 buffers=4 archives=38; camera.xml archive 25, 529,166,871, 6,563; 3rd_party_01.cfg resident 0, 5,801; 3rd_party_01.ifo resident 2, 1,405 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:262-276
- Viewer RdaDirectory constants HeaderSize 792, FirstBlockOffsetPosition 784, BlockHeaderSize 32, EntrySize 560, PathSize 520 (hardcode candidates) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:197-198


### Old: Material set XML, prop_sets.xml, tint DDS, .ctt
- Extracted material-set .fc is already FileDB text (<MaterialSet><ShaderType>); FileDB binary readers reject it — [LEAD (old doc, unconfirmed)] — src: T10:369-371
- Tint .dds header written by rdsdk__WriteBC1ImageToDDS 0x141fccaf0 (one 128-byte write `0x141fcceb8`): "DDS " (`0x141fcce2b`), dwSize 0x7c, dwFlags 0x83007 (incl. undocumented 0x2000), dwHeight/Width = blocks*4, dwPitchOrLinearSize = wBlocks*8 (row pitch 1024, not surface size), dwDepth 0, dwMipMapCount=param_3, ddspf.dwSize 0x20, DDPF_FOURCC, "DXT1", dwCaps 0x04001000 (DDSCAPS_TEXTURE + engine bit 0x04000000); payload descriptors 0x28 B back-to-back (mip count = (end-begin)/0x28 via 0x6666666666666667 multiply at `0x141dd02e2`) — [PROVEN instructions] — src: T10:1315-1323
- 741 shipped tint .dds under packages\**\tintmaps\, 1 distinct header, every file 131,200 B (128 + 512*512/2); no conversion: raw BC1 in, "DXT1" -> enum 0x21; no DX10 header, no per-mip padding — [PROVEN data] — src: T10:1323-1325
- .ctt container: "_CTT" (0x5454435f) + size + zlib + FileDB; loader FUN_141dcf910 (inflate FUN_140166520, decode FUN_141dd11e0); normalmaps hold 0 .dds / 584 .ctt, tintmaps 741 .dds / 0 .ctt — [PROVEN] — src: T10:859, T10:1311-1313, T10:1337-1338
- Shipped .dds population 3,942: DX10 2,255 (all dxgiFormat 98), DXT1 1,310, BC4U 367, DXT5 5, uncompressed 5; exe string scan "DDS " 8, "DXT1" 3, "DXT5" 2, "DX10" 6, ".dds" 1, ".ctt" 0, "Resource File V2.2" 1 over 272,536 functions — [PROVEN data] — src: T10:1338-1340
- prop_sets.xml (data/config/engine/prop_sets/, abbreviated </> dialect) ships in 9 archives; data25 copy 61,715 B is the resolved one (data0 21,864 B lacks Medium); 12 PropSets, 15 GroundTypes (engine index order), 227 Props, 68 distinct FileNames of which 22 test_data (46 shipped .prp) — [PROVEN data] — src: V11:117-126
- CONTRADICTION: 2026-11-07 doc said 5 PropSets / 9 GroundTypes (older archive copy) — settled 12/15 — src: V11:699, V11:1144
- .prp <VertexFormat> string (P4h_N4b_G4b_B4b_T2h) is authoring metadata: 0 exe hits for "P4h_N4b", control "C4u_C4c_C4c" found at 0x1451e37d0 — [PROVEN] — src: V11:738-740
- .prp <Colors>: one entry per palette colour, authored n/255; packed into cbProp data3.x; .prp without <Colors> leaves quiet NaN 0x7fc00000 — [PROVEN shader]; observed values — [SUSPECT (capture)] — src: V11:450-462, V11:1099
- prop_sets.xml example <Prop> fields — [PROVEN data] — src: V11:143-144

### Old: Shipped config / texture files referenced by render code
- data/config/engine/ambientsettings/{local,global}/*.xml (ambient/atmosphere), data/config/engine/posteffects/default.pfx and post/*.pfx, data/config/engine/prop_sets/prop_sets.xml, data/graphics/effects/brdf/prefiltered_environment_brdf.dds, data/graphics/effects/noise/{blue_noise_32,noise_tex_3_16,noise01}.png + noise_3d.dds (shipped as `_0.dds` mip-0 suffix), data/graphics/effects/color_grading/*.png (12), data/graphics/effects/smaa/areas.dds/areas2x.dds (unread), weather_0.dds, weather1..4_0.dds, cloud_layer_0..4.dds, data/shaders/binaries/{fsr,rcas}_dx12_*.fxb, data/graphics/effects/**/*.rdp (no reader) — [PROVEN (game data)] — src: Old docs/anno1800/ANNO1800-14-LIGHTING-ATMOSPHERE-POST.md:155-163,641,723-735,743,886-887,1110,1143; Old docs/anno1800/ANNO1800-12-PROPS-RENDER.md:761,770
- Engine loads `.png` paths but archive ships `<stem>_0.dds` (mip-0 suffix rule) — [PROVEN (old doc)] — src: Old docs/anno1800/ANNO1800-14-LIGHTING-ATMOSPHERE-POST.md:730-735
- Prop .prp (text `<Prop>`) vs .brp (binary runtime twin, FileDBReader brp.xml) — [LEAD] — src: Old docs/anno1800/ANNO1800-12-PROPS-RENDER.md:140-143,161

### Old: 11.E5 Evidence — rendering assets (source `anno1800/rendering/RENDERING-ASSETS-2026-11-12.md`)
- **17076 distinct paths.** — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2974
- vegetation · 9028 · 1,350,243,332 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2975
- decals · 5995 · 1,011,408,069 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2976
- sky · 751 · 432,271,971 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2977
- particles · 831 · 319,744,996 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2978
- lighting · 1606 · 291,538,460 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2979
- post · 766 · 140,528,102 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2980
- fog · 91 · 8,602,731 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2981
- shadow · 267 · 5,004,651 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2982
- ambient · 218 · 711,526 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2983

### Old: 11.E5 Evidence — rendering assets (source `anno1800/rendering/RENDERING-ASSETS-2026-11-12.md`) / ambient (7)
- `data/shaders/fx/probe_gi.fx` (6,416 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2984
- `data/shaders/include/functions_scattering.fxh` (6,087 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2985
- `data/shaders/include/functions_ambient_occlusion.fxh` (1,024 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2986
- `data/shaders/include/functions_probe.fxh` (894 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2987
- `data/shaders/include/constants_probe.fxh` (403 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2988

### Old: 11.E5 Evidence — rendering assets (source `anno1800/rendering/RENDERING-ASSETS-2026-11-12.md`) / decals (7)
- `data/shaders/fx/decal_pbr.fx` (22,705 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2989
- `data/shaders/fx/decal_terrain.fx` (8,679 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2990
- `data/shaders/fx/decal_generate_detail.fx` (4,014 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2991
- `data/shaders/fx/model_decal.fx` (3,659 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2992

### Old: 11.E5 Evidence — rendering assets (source `anno1800/rendering/RENDERING-ASSETS-2026-11-12.md`) / lighting (7)
- `data/shaders/fx/light.fx` (44,201 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2993
- `data/shaders/include/functions_pbr_lighting.fxh` (16,410 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2994
- `data/shaders/include/functions_light.fxh` (8,477 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2995
- `data/shaders/include/functions_oren_nayar_lighting.fxh` (4,020 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2996
- `data/shaders/include/functions_tree_lighting.fxh` (2,987 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2997

### Old: 11.E5 Evidence — rendering assets (source `anno1800/rendering/RENDERING-ASSETS-2026-11-12.md`) / particles (3)
- `data/shaders/include/functions_particle.fxh` (32,442 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2998

### Old: 11.E5 Evidence — rendering assets (source `anno1800/rendering/RENDERING-ASSETS-2026-11-12.md`) / post (25)
- `data/shaders/fx/posteffect_aa_bloom.fx` (18,304 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2999
- `data/shaders/fx/posteffect_lensflare.fx` (15,255 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3000
- `data/shaders/fx/posteffect_vignette.fx` (15,003 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3001
- `data/shaders/fx/posteffect_ssr.fx` (11,409 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3002
- `data/shaders/fx/posteffect_snowdrift.fx` (9,624 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3003
- `data/shaders/fx/posteffect_depth_of_field.fx` (9,235 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3004
- `data/shaders/fx/posteffect_mirage.fx` (7,992 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3005
- `data/shaders/fx/posteffect_worldend.fx` (7,374 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3006
- `data/shaders/fx/posteffect_godrays.fx` (7,189 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3007
- `data/shaders/fx/debug_post.fx` (6,576 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3008
- `data/shaders/fx/model_impostor.fx` (6,172 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3009
- `data/shaders/fx/posteffect_cas.fx` (6,010 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3010
- `data/shaders/fx/posteffect_blur.fx` (5,838 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3011
- `data/shaders/fx/posteffect_motionblur.fx` (5,695 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3012
- `data/shaders/fx/posteffect_fisheye.fx` (4,224 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3013
- `data/shaders/include/posteffect_dof_blur.fxh` (3,689 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3014
- `data/shaders/fx/posteffect_radialblur.fx` (3,681 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3015
- `data/shaders/fx/posteffect_debugview.fx` (3,589 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3016
- `data/shaders/fx/posteffect_overdraw.fx` (3,013 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3017
- `data/shaders/fx/posteffect_colorgrade.fx` (2,443 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3018
- `data/shaders/fx/posteffect_colorize.fx` (2,107 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3019
- `data/shaders/include/constants_impostor.fxh` (665 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3020
- `data/shaders/include/functions_impostor.fxh` (262 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3021

### Old: 11.E5 Evidence — rendering assets (source `anno1800/rendering/RENDERING-ASSETS-2026-11-12.md`) / shadow (3)
- `data/shaders/include/functions_shadow.fxh` (21,530 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3022

### Old: 11.E5 Evidence — rendering assets (source `anno1800/rendering/RENDERING-ASSETS-2026-11-12.md`) / sky (2)
- `data/shaders/include/functions_sky.fxh` (4,237 B) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3023

### Old: 11.E5 Evidence — rendering assets (source `anno1800/rendering/RENDERING-ASSETS-2026-11-12.md`) / Full inventory
- `data/rendering-assets-1800.csv` — one row per path: `path, bytes, family, subsystems, keywords`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3024

### Old: .rdp particle effect (307 files, 54,715,740 B)
- Text `<Tag>value</>` + binary blobs `"CDATA[" u32 n, n bytes, "]" "</>" CRLF`; u32 = payload length; 2,184 blobs all valid; writer/reader FUN_14008dfe0 (literal 0x145050a04) — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:111
- Header is ordered: FrameCount (+0x04, 0x14520e578), FrameTime (+0x08), Looped (+0x0c), ParticleCount, SelfOcclusion (+0x41), Lighting (+0x40), DoSort (+0x0d), Invincible (+0x0e), MaxSH (+0x44, w first, 35 files), MaxScale (+0x10), Center (+0x14), Extents (+0x20), TexturePath/NormalMapPath optional, Materials — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:151
- FrameCount accepted only <= 0x100 (0x141edb004 CMP R8D,0x100); shipped max 250 — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:170
- Materials: ViewAligned, Order, ColorBoost, Refractive, WaveParticle, LineType, LineTiling, LineLength, MovieFPS, MovieTexPath, cropUVWH (w first), Additive; 470 blocks; runtime record 0x68 B (FUN_141ede250) — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:175
- Per tick T_Positions 6 B (3×u16 normalised Center±Extents), T_Rotations 3, T_Scales 3, T_Colors 4 (engine checks at 0x141edb1b2/1ff/23f/2b6); T_Occlusion 4 (35 files, no engine check found); per particle P_Starts u16, P_Ends u16, P_Materials u8 packed into 6-B records by FUN_141ede250 — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:193
- Engine allocates particleCount × FrameCount × 4 B dense texture (0x141edb35e..0x141edb3a6); tick indexing (75 vs 69 TotalTickCount) UNKNOWN; byte→float divisor OPEN — [PROVEN alloc / UNKNOWN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:210
- Loader FUN_141edac80: leading "RDM" → binary RDM path (FUN_1442872f0/FUN_144287460, first record +0xd8); else text path; then FUN_141edc370 → FUN_141ede250 → FUN_141edb0f0 (tick arrays, GPU upload) — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:230
- Contradiction: text path parser — 11-07 says selector picks FUN_14008c860 when *(puVar13+9)==0; 11-10 says FUN_14008a4e0 builds doc, +0x91 read mode, FUN_14008c420 parses — OPEN — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:889
- ".rdp" string absent from exe (ASCII + UTF-16, 0/0); named by owning .cfg PARTICLE entries which carry emitter fields (Transformer, TimeScale, WindImpact, ReceiveShadows, SoftParticlesEnabled, EarlyPass, IsEmitterBound, UseDepthBias, Color, Alpha, TextureAtlas) — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:237
- Render side: particle.fx; constants_particle.fxh cParticlePosition/Color/Rotation/Scale/BornTex, cbParticleOffsets, cParticlePerConfig/PerConfigData/PerDrawCall; functions_particle.fxh decode mad(sample,2,-1)*ParticleExtents (:597-605), rotation :618, scale × ParticlePerInstanceScaleMax :641, born ×255 :292-294; pass "Particles After Transparent" 0x1451e3c30; defines 0x1451eb2c0–0x1451eb458 (PARTICLE_ADDITIVE … PARTICLE_WAVE_PARTICLE) — [PROVEN (shipped shader + strings)] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:257
- Public guide rdp.xml: T_Colors BGRA; ticks Σ(P_Ends−P_Starts)%FrameCount+1 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:732

### Old: .brp binary prop (3,424 files)
- FileDB doc; v1 27 / v2 2,767 / v3 630; tree Prop/ProbeGrid (Dimensions i32×3, GridOriginRS f32×3, VoxelSizeRS 1.0 everywhere, Data/None × nx·ny·nz with Occlusion/IrradianceRed/Green/Blue/SH float4) + LowPolyData in 606 files; grid rule 3,424/3,424 — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:276
- FUN_141e919c0 extension list text ".prp" (0x1451127f0) first, ".brp" (0x145202a88) alternative; also used by CreateTerrainMeshInstanceGroup 0x141e923c9; one object load = .ifo + (.prp|.brp) + .rdm (FUN_141e91a40 calls <Info> reader at 0x141e91d2d) — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:322
- Loader FUN_141e91ed0 (FUN_141f78490 request; FUN_141e0f390; RB-tree insert FUN_141ceeaa0 at +0xb8 keyed by 64-bit id); chain FUN_141da6d90 → FUN_141ddf610 → FUN_141e91ed0; consumer CSessionProbeGrid INFERRED (no address) — [PROVEN / INFERRED] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:336
- Per-voxel reader FUN_141f365f0: 64-B record Occlusion +0x00 (0x14520ffe0), IrradianceRed +0x10, Green +0x20, Blue +0x30; become volume textures ("Occlusion Probe Texture") — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:343
- LowPolyData: Vertices stride 20 (float3 pos + 8 undecoded bytes), Indices u16, BoxMin/BoxMax, Flags u32, Materials/None (Color, TexSetIdx, Type, GlossFactor), TextureSets/None (UTF-16 Diff/Gloss/MetalTexFileName, MinUV/MaxUV, DiffAlphaData, GlossMetalData); far-LOD distance-cluster system rd3d::CLowPolyData::Add 0x141cd9050, LowPolyDataPoolCS 0x14520a640; shader model_lowpoly.fx — [PROVEN layout parts / vertex bytes 12..19 UNKNOWN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:361
- Viewer reads occlusion only (OcclusionProbeVolume.cs cites 0x141efc0e0/0x141f36607); irradiance and LowPolyData dropped — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:350

### Old: .bfg binary config (7,885 files)
- FileDB doc v1 46/v2 6,559/v3 1,280; 30 node paths; children of Models/Particles/… carry only ConfigType; ProbeGrid 5,779; LowPolyData 5,133 = 92.2% of bytes; VoxelVolume 812; mirrors .cfg config counts (MODEL 2-per on airship not established) — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:382
- Footer [offset A][offset B][8][terminator] shared with .brp (0xfffffffe) and .fxo (0xfffffffd); version/offset meaning INFERRED, not traced — [INFERRED] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:394
- Resolver FUN_141e5ed70 (".cfg" 0x145112640 first, ".bfg" 0x145202a98 alternative); FUN_141e59210 replaces all .cfg→.bfg; loader FUN_141e5edf0 from FUN_141e570d0 (virtual call slot +8, FUN_141e571b0, map insert +0xc8), from FUN_141e5d7f0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:424
- Tags LowPolyData 0x1451ebc88, DiffTexFileName 0x1451ec808, TextureSets 0x1451eca10, PropContainers 0x1451ea3e8, VoxelVolume 0x1451eb6b8; FUN_141cc6140 descends LowPolyData; FUN_141cd51d0 texture set (+0x00/+0x20/+0x40 names, MinUV +0x60, MaxUV +0x68), FNV-1a-64 lookup of inline payload; FUN_141efc0e0 VoxelVolume reader — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:476
- Correction: earlier ".bfg carries part tree / no mesh" and ".brp probe-only" wrong on population — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:884

### Old: .ifo building info (10,206 files)
- Real XML `<Info>` with closing tags; elements BoundingBox, MeshBoundingBox, FeedbackBlocker, Dummy, IntersectBox, BuildBlocker, QuayArea, WaterBlocker, MeshHeightmap, Transformer, Sequence, Spline… with file counts — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:497
- FUN_141dff5a0 appends ".ifo" (0x145112800) at 0x141dff638; reader FUN_141dff700 reads BoundingBox → this+0x08, MeshBoundingBox +0x58, IntersectBox +0xa8+i, Dummy +0xc0+i via FUN_141e0f600; box record FUN_141e00980 (Flags, BBoxCenter, BBoxXExtents, BBoxZExtents); FUN_140ca9660 blocker half; vocabulary block 0x1451126e0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:552
- rdgs::CGUIDVariation::GetFilenames composes variant names "{}/rdm/{}_decal_detail{:0>2}_lod{}.rdm" (0x145202a30) — [PROVEN string] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:580
- Dummy engine use, Direction/UnevenBlocker/ExtraBlocker/PathBlocker geometry OPEN — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:900

### Old: .fc, .a7me, .fxo, .sp
- .fc text <DummyRoot>; reader FUN_140cab680 (DummyRoot 0x1451129c0 → +0x2c8, SplineData 0x1451129d0 → +0x330, FeedbackDefinition 0x1451129a8 → +0x340); path-set builders FUN_140ca8960, FUN_140cadec0 (".fc" 0x1451127e0); not traced to draw — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:608
- .a7me <AnnoEditorLevel> chunk manifest; absent from exe (exhaustive scan) — [NOT PRESENT] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:636
- .fxo FileDB v3 EffectFile (GlobalDefines/LocalDefines, Shaders with DXBC, states, CBs, Techniques/Passes, RootSignature); cache indexer FUN_141e9b580 (".fxo" 0x14520b868, name L"%hs_%hs_%hs"); entry readers FUN_141e9c410/9ca70/9d350/9d6e0; glob "*.fxo" 0x14520bb12 — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:641
- .fxo hash summary: hash1 1322b0adf14ac311be950389d1a13dc9 in 56,832; hash2 MD5 of source 55,104 (96.96%); 18 families × 96 bytecode-less; hash3 MD5(stem|variant|GlobalDefines|LocalDefines) on 2,976, 52,128 OPEN; MD5 funcs 0x144416a40/0x144416a90/0x1444168e0, producer 0x141e99c20, name 0x141e99d80 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:638
- .sp (1 file data/config/game/2052503.sp, 409 B): u32 length prefix, no decompressor works, ".sp" absent from exe — identity UNKNOWN — [UNKNOWN / NOT PRESENT string] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:657
- .a7t/.a7te/.a7tinfo not covered — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:907

### Old: .cfg ShaderID / decals (public cross-check section)
- 7,927 .cfg, 6,850 with <ShaderID>, 13 ids; (ShaderID, VertexFormat) over 27,588 blocks, 36 pairs — a correct map keys on the pair; id 1 uses P3f_N3f_G3f_T2f_T1f_T1f_T1f in 3,463/3,503 (refutes "1 = Model"); ids 4/5 unmapped in viewer (490 files); id 6 TextureAtlas confirmed; id 8 Model/Default 5,627 files — [PROVEN (game data)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:719
- Addon .cfg schema containers (Models, Clothes, Files, PropContainers, Particles, Lights, Decals, Sequences); PropGrid rotation stored x,z,y,w; comma decimals — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:763

### Old: Sound (Wwise)
- CAkIOHookBlockingImpl::Open 0x14401b400 builds L"%u.bnk" (0x14549936c) / L"%u.wem" (0x1454993a4); AK::SoundEngine::LoadBank 0x1449e9c00/0x1449e9d00, PrepareBank 0x1449ebbc0/0x1449ebcb0; wrapped by rdse::CSoundEngine; no render use — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:683
- .bnk flat chunks tag+u32 size; BKHD first (version 0x87/0x86/0x84, bank id, language id); DIDX 12-B records (media id, offset into DATA payload, size); 15,066/15,066 media start RIFF; HIRC/INIT/STMG/ENVS/PLAT and BKHD tail NOT FOUND — [PROVEN / NOT FOUND] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:705
- .wem RIFF/WAVE, fmt at 0x0C; 0xFFFF Wwise Vorbis 66,026 files, 0xFFFE PCM extensible 4,969; 2 non-RIFF .wem; DIDX media ids mostly disjoint from .wem names (42 of 9,361) — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:754

### Old: PHX summary pointer
- PHX family 6,357 files under data/ui/studio/generated/ — see ANNO1800-PHX-UI-MAP; census also: .pyc magic 3350, .ttf 18, .json 855 — [PROVEN] — src: Old docs/anno1800/ANNO1800-21-PHX-UI.md:45


### Old: RDA V2.2 archive — reader functions (Anno1800.exe, image 0x140000000..0x15a056920, entry 0x159a40020, 430,808,600 B)
- `0x140076d80` = rda header read: `(*(*arg1+0x18))(arg2, &arg1[0x13], 0x318) == 0x318`, then compares `"Resource File V2.2"` via std::string helper `0x14004e8b0` against header image at `rcx+0x98`; on success `arg1[0x80] = arg1[0x75]` (flag at 0x80; 117 has it at 0x7d) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/RE-NAMES.md:17; Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:109-111
- `0x14007fd40` = rda header write: `memset(rbp-0x3c0, 0, 0x318)` then `lea r9,[0x145050360]` magic assign; only caller `0x14007f3e0` (call at `0x14007f551`) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/RE-NAMES.md:18; ARCHIVE-PATH-CANDIDATES.md (superseded):127,303
- `0x145050360` = string `Resource File V2.2` (bytes `52 65 73 6f 75 72 63 65 20 46 69 6c 65 20 56 32 2e 32`); exactly 3 refs: `lea 0x140076df8` (header read), `lea 0x14007e8fb` (in 0x14007e480), `lea 0x140080124` (header write) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/RE-NAMES.md:19,56-63
- `0x140076ea0` (entry#1600, 0xd4) = 0x20-byte descriptor/record read: `mov rdi,[rbx+0x400]` position; `call [rax+0x30]` end check (exhausted -> return 0); `call [rax+0x20]` seek; `lea rdx,[rbx+0x3c0]`; `0x140076ee2 mov r8d,0x20`; `0x140076eeb call [rax+0x18]` read; next position = record `+0x18` (`[rbx+0x3d8]`); bounds: record+0x04 u32 <= 10,000,000 (`0x989680`), +0x08 and +0x10 u64 <= 0xffffffff; returns `rbx+0x3c0`. Only 1 match of pattern `41 B8 20 00 00 00` + `FF 50 18` within 24 B over .text/.text1 (878 sites scanned) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:176-209; RE-NAMES.md (superseded):20
- Record field meanings (+0x00 untouched; +0x04 count?; +0x08/+0x10 offset/length?) — [NOT FOUND / UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:204-207,326-328
- Archive stream ctor `0x140076290`: vtable `0x145050388` stored at `0x1400762ab/0x1400762b2`; zeroes 0x318 header image copied to `this+0x98`; record area `this+0x3c0..0x3e0`; read position `this+0x400` = 0 (`0x140076383`). Callers `0x14007e4c1`, `0x14007f8e2`, `0x14007ff01` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:138-152,126
- Archive vtable `0x145050388` slots: +0x00 `0x1400763c0`; +0x08 `0x140056210`; +0x10 `0x140074950`; +0x18 `0x140074c90` read(dst,size)->bytes (proven by two call sites 0x140076d95..da8 size 0x318 and 0x140076ee2..eeb size 0x20); +0x20 `0x140076680` seek(this,pos,0); +0x28 `0x1400766a0`; +0x30 `0x1400766c0` size/end; +0x38 `0x140075c00`; +0x40 `0x140076620` predicate (`jmp 0x14684dbd0`); +0x48 `0x140076650` calls SignResourceFile `0x14006bae0` — [PROVEN for +0x18; others LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:154-172; RE-NAMES.md (superseded):39-40 ("reported, not re-verified")
- Predicate `0x14684dbd0` (.text1, entry#270719): `call 0x1400757a0`; `test dword [rbx+0x48],0x10000000`; returns 1 — [INFERRED] (.text1 needs independent confirmation) — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:256-273
- `0x14007e480` (entry#1710, 0xa0f): only caller of header read (`0x14007e648`) and of 0x140076ea0 (`0x14007e65a`, `0x14007ebee`); sequence ctor `0x14007e4c1` -> `0x140075830` copy stream state -> `0x14007e5c8` vtable+0x40 predicate -> `0x14007e648` header -> `0x14007e65a` first record -> `0x14007e674` `0x140076f80` directory tables; also positioned read at `0x14007e8e8` into `[rbp+0x470]`, `cmp rbx,0x104`, magic memcmp `0x1443f7b00`, and `0x14007edf6 call 0x14006bae0` SignResourceFile. Direction (open vs save) — [NOT FOUND: direction not established]; selecting flag not traced — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:211-235,329-331; RE-NAMES.md (superseded):22-28,47-52
- Callers of 0x14007e480: `0x14007ea7b` (self), `0x14007f6ad` (in 0x14007f5f0), `0x14007fb5b` (in 0x14007f870), `0x1400e10a6` (in 0x1400e0db0) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:121
- `0x140076f80` (entry#1601, 0x18c) directory-table read: `call [rax+0x28]` @0x140076fe7, seek @0x140077016, reads @0x140077029 / 0x140077099; buffers `[rcx+0x3b8]`, `[rbx+0x3f0]`, `[rbx+0x3e0]`, `[rbx+0x410]`; calls `0x140093560` — [PROVEN offsets; buffer meanings NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:237-254
- Caller-side open sequence `0x1400e0db0` (entry#3060, 0x521): `0x1400e0e65 call 0x1400813a0` mount; `0x1400e0e99 call 0x1400e0450` CheckFileIntegrity; `0x1400e0ec0 call 0x1400e01a0` (x3); `0x140080500` x2; `0x1400e10a6 call 0x14007e480`. Only caller `0x1400e12e0` (entry#3061), whose only caller is entry#3051 `0x1400de180..0x1400df2cf` — [INFERRED: "best guess for OPEN", labelled guess] — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:275-288,315-317
- `0x1400813a0` (entry#1725, 0x769) mount/directory loader: constructs stream `call 0x140074790` @0x1400813d2, joins path with '/', uses vtable +0x48/+0x18, calls generic open `0x14007f3e0` (137 callers) @0x14008170f; only caller 0x1400e0db0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:290-294
- Rejected as open path: `0x1400e0450` rdgc::CGameClient::CheckFileIntegrity (refs "File corruption detected" @0x1400e0d85, hash string `5443083368c9be33b50e3fdb3a8fa287` @0x1400e0499, GameClient.cpp path); `0x142046d20` DRM/client integrity ("Please use the verify function..."); `0x14006bae0` rdsdk::CCryptUtils::SignResourceFile (refs @0x14006bb93, "Can't write to the resource file\n" @0x14006bbbc, CryptUtils.cpp @0x14006bb7a); `0x140076a10` reached only from write path (calls 0x14006ba30, 0x140080e20, 0x1400778b0) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:296-305
- String VAs: `File corruption detected` 0x1450551a8 (2 refs); `Failed to read the file` NOT PRESENT (0 ASCII, 0 UTF-16); `Failed to read data` 0x144f07c10 (1 ref at 0x14464e5c2, ARPA/language-model subsystem, unrelated); `Can't write to the resource file\n` 0x14504e138; `rdsdk::CCryptUtils::SignResourceFile` 0x14504e0c0; `ResourceFile` 0x14504e0d8 (0 refs) — [PROVEN / NOT PRESENT] — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:80-94,321-325
- No E9 thunk to 0x140076d80; RVA 0x40076d80 occurs once (its .pdata entry) and never as u64; computed-pointer call not excluded — [PROVEN (absence for direct/32-bit table encodings)] — src: Old docs/anno1800/archive/superseded-2026-11-27/ARCHIVE-PATH-CANDIDATES.md:135-136,332-335
- RDA format constants (viewer RdaDirectory.cs cites): header 792 (0x318), 784 (0x310, `Rda_ReadHeader` +0x310), record 32 (0x140076ea0), directory entry 560 (0x230; 0x14007e480), path 520, block offsets 520/528/536/544, 8 unidentified bytes per 560-byte entry — [LEAD (old doc, unconfirmed); 8 bytes UNKNOWN] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1035,1053-1058,1401
- Doc defect: ENGINE-BOOT-ORDER.md §8 RDA directory entry offset `+0x220` vs RdaDirectory.ReadEntry (measured on data0/data1.rda, 57,000/57,294 entries) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1119-1120
- RDA XOR key stream: `srand(0x71C71C71)` (= 1908874353; `MOV ECX` at file 0x6B095, `FUN_14006ba80`), MSVC rand multiplier 214013 (0x343FD), increment 2531011 (0x269EC3), `>>16 & 0x7FFF` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1039,1060-1063,1124
- Shipped archive flags census: 0 (plain) 5,163; 8 (deleted) 606,981; encrypted/zlib branch not exercised by shipped data (612,148 total) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1418-1421
- file.db census: 442,067 live, 606,849 tombstones, 5,278 resident, 38 archives (data0..data33 + de_de0/en_us0/fr_fr0/ru_ru0) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1413,1431-1432

### Old: FileDB / checksum
- `"maindata/file.db"` string 0x1450551f8 (file 0x50547F8), referenced from boot 0x1400e0db0; `checksum.db` 0x1450551c8 (file 0x50547DA); salt `5443083368c9be33b50e3fdb3a8fa287` (file 0x5054758), 32 B; `benchmark.rda` 0x1450552e0 used at 0x1400e0f28 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1065,1072-1076,1181
- FileDB footer: sentinel 0xFFFFFFFE (0x140099120) / 0xFFFFFFFD; footer word at len-8; tag table at len-0x10, attribute table len-0x0C; minimum 8+24 (0x140098f20) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1042-1043,1066-1069
- FileDB `None` attribute id 32768 / tag id 1, `FUN_1400988b0`; NoneTagId/NoneAttributeId — [UNKNOWN] (no shipped None-named node checked) — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1041,1397,1427
- FileDB field readers by width 1/2/4/8: `FUN_140099a40`, `0x1400997c0`, `0x140099680`, `0x14009da60` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1080
- FileDB versions accepted 1,2,3 (viewer); island page FileDB: v1 u16 id, v2/3 int32 size + int32 id, 0x8000 attribute flag, 7-bit length — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1168,1179,1358
- Schema types (Int16/UInt16 etc.) in viewer FileDB schemas are inferred from data, not from engine; round-trip byte-identical does not validate types — [INFERRED] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1393-1395
- Boot read order assets -> properties -> templates (`boot_load_filedb_and_config` 0x1400e0db0, corpus named.c:9890/9893/9896) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1451,1483
- Wrong symbol: GameFileDatabase.cs cites "CFileIO_LoadAndHash (0x140…)" but corpus names 0x14009c4b0 differently — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1406

### Old: DDS
- Engine DDS reader: magic 0x20534444 checked at 0x141db90f7; header 124 at 0x141db9179; flag checks 0x141db926b/0x141db927c/0x141db928a; 0x141db92ff; pixel-format bit-count branches 0x141db9601 (0x40/0x20), 0x141db9612 (0x18), 0x141db9623 (0x8), 0x141db9633; engine accepts DXGI per `0x141db9090`; engine format->DXGI 45-dword table `DAT_1451f5920` (file 0x51F4F20) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1093-1108,1126
- UI icon textures: asset names `…/ai_01.png`; archive holds `ai_01_0..3.dds` (256/128/64/32, 9/8/7/6 mips, BC7_UNORM DXGI 98; 87,556/22,020/5,636/1,540 B); pages are separate textures each with own full chain — [PROVEN (game data)] — src: Old docs/anno1800/CUSTOM-NPC.md:386-389,668
- `rdsdk::CImageInfos::GetInfo` (string 0x1452a58a8 loaded at 0x141fcdef1): on cache miss calls 0x141fcd480 which opens the literal .png path; logs "Could not load image" after "Failed to open file"; shipped icons never log it so info comes from a cache — [PROVEN addresses; cache INFERRED] — src: Old docs/anno1800/CUSTOM-NPC.md:787-792

### Old: .ctt / .tmc / island pages
- `.ctt` = `_CTT` + u32 uncompressed size + zlib, header size 8; `.tmc` = plain FileDB (`Meshes/map/None/Vertices`, `Indices` Int16 lists, `UsedMaterialBits`); vertex stride 16 (0x141ddecd0; 0x141ddf2dd/0x141ddf2e3, 0x141cf8770) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:905,1165-1167,1486-1487,1580
- `.ctt` delta `ScaleFactor[3]` table at 0x1451fd3b0 (file 0x51FC9B0) = 2048/1024/512; `QuantBits[3]` at 0x1451fd3c8 (file 0x51FC9C8) = 6/7/8; ctt reader 0x141dd11e0; verified on 3 shipped pages (`2048/q6`, `1024/q7`, `512/q8`) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1031-1033,1084-1085,1122
- Height-map delta QuantBits/ScaleFactor formula — [NOT FOUND] (2026-11-07 matrix; contradicts the table-proven decode above, record both) — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1613
- `GroundObjects` content NOT DECODED; WaterInfos/WaterFlow layout NOT FOUND; `.a6cam` channel order NOT FOUND; `.a7t` names no material set — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1615-1618
- `.a7minfo` `ActiveMapRect` order is `x0, y0, x1, y1` (interleaved) over 301 files (reference preview read `<4i` x0,x1,z0,z1) — [LEAD (old doc, unconfirmed)]; data `research/anno1800/old-docs/engine/engine-a7minfo-activemaprect.tsv` if copied — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:717,729
- Compiled shaders `data/shaders/cache/*.fxo`: FileDB `EffectFile`, Global/LocalDefines, `Shaders/None` (Name, ByteCodeSize, SourceHash, ByteCode); sample 48/48 DXBC, 0 DXIL (other 520,560 nodes unchecked) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1587,1619
- Portrait `.cfg` (ai_01.cfg 8,270 B): 1 MODEL (ai_01.rdm), 1 MATERIAL, 9 ANIMATION; `.portraitcam` binary 132 B; every shipped portrait and quest building ships `.cfg` + `.ifo` + `.bfg` siblings (missing `.bfg` logs "not found" and building never loads) — [PROVEN (game data + live log)] — src: Old docs/anno1800/CUSTOM-NPC.md:380-384,473-478,783-786

### Old: .ctt wrapper
- .ctt file = "_CTT" + u32 uncompressed size + zlib stream (78 01); example 35,946 B -> 375,128 B; RDA block flags 0 stored raw; FileDBReader failed because it was handed the wrapper ("bytesize was larger than bytes left to read") — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:336-353
- Pipeline: strip 8 bytes -> zlib -> FileDB document -> FileDBReader -c 2 -i ctt.xml (1,142,089-byte XML) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:355-362
- Engine: _CTT check at 0x141dcf963, u32 at 0x141dcf96b, inflate at 0x141dcf99e — [LEAD (old doc, unconfirmed)] — src: Old docs/.../DECODED-ISLANDS-STUDY.md:364-365
- CHeightPage::DeserializeCTT 0x141dd11e0, single caller 0x141dcf9bd — [LEAD (old doc, unconfirmed)] — src: Old docs/.../PROMPT-SEQUENCER-READER.md:50-51
- Island .a7m begins "Resource File V2.2": RDA with exactly two entries rd3d.data and gamedata.data — [PROVEN per old doc; reconfirm] — src: Old docs/.../PROMPT-SEQUENCER-READER.md:34-35
- .tmc chain 0x141ddcbe0 -> 0x141ddbe80 -> 0x141e238b0 -> 0x141ddecd0 -> 0x141e0ed00, not direction-gated; vertex 16 B: uint16 xyz, uint16 u, unorm8 normal, byte v-lo, unorm8 tangent, byte v-hi; indices uint16 — [PROVEN per old doc; reconfirm] — src: Old docs/.../PROMPT-SEQUENCER-READER.md:55-58
- .tmc stride 16 from CTerrainMeshPage::Deserialize 0x141ddecd0: 141ddf2dd TEST AL,0xf / 141ddf2e3 SHR RDX,0x4 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../HARDCODE-SWEEP.md:52
- rd3d block-map words/block 8/4/4 (GritMap2 64x64x8, SlushMap 64x64x4, TintsMap 128x128x4) measured on moderate_3rdparty06_01 rd3d.data — [SUSPECT (capture)] — src: Old docs/.../HARDCODE-SWEEP.md:59
- RDA format "Resource File V2.2" magic — [LEAD (old doc, unconfirmed)] — src: Old docs/.../HARDCODE-SWEEP.md:60
### Old: FileDBReader community schemas (FILEDBREADER-SCHEMAS) — leads only, confirm against exe readers
- 14 schemas in anno-modding-tools extension FileDBReader/FileFormats: a7tinfo, ctt, FcFile, FcFile_2070, infotip, infotip_117, internalfiledbtest, Island_Gamedata, Island_Gamedata_V2, Island_RD3D, listtest, map_Gamedata, rdp, tmc — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/FILEDBREADER-SCHEMAS.md:8-17
- ctt.xml: Default Int32, InternalCompression, Downsampled/map UInt16 list, Data/map Byte list, ScaleFactor Single; QuantBits Int32 default; viewer bug Int16 read fixed (page 3x5 moderate_3rdparty06_01 range 31,535..37,847) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/FILEDBREADER-SCHEMAS.md:22-49
- tmc.xml: FileName String, PositionsXZ Single list, RotationsY Byte list, Coverages Byte list (GroundObjects), UsedMaterialBits Int32, Indices Int16 list, Vertices Int16 list — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/FILEDBREADER-SCHEMAS.md:51-64
- Contradiction: tmc.xml UsedMaterialBits Int32 vs DECODED-ISLANDS-STUDY must read as uint32 (mask) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/FILEDBREADER-SCHEMAS.md:58; DECODED-ISLANDS-STUDY.md:181-182
- Island_RD3D.xml: all non-Flags map Int16 list; FileNames/None and MaterialSetFileName UTF-16; MaterialIDs2/MaterialAlphas2 Int32 lists; UnitScale Single; UsingSplitImageHeightMaps Boolean; AllNormalMapLevels/.../Flags/map and TintMapLevels/.../Flags/map Byte; AdaptTerrainHeight Boolean — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/FILEDBREADER-SCHEMAS.md:66-84
- Island_Gamedata_V2.xml (5,686 B): GlobalAmbientName, VegetationPropSetName UTF-8, HeightMap/HeightMap UInt16, WorldSize/PlayableArea Int32 lists, AreaManagerData/None/Data InternalCompression Version 1, Sequence/Name, AllKeyframes Value/TangentIn/TangentOut, View/*, Projection/NearClip, Breakable/SameWeightFirstLastTangents (camera sequences in gamedata.data) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/FILEDBREADER-SCHEMAS.md:86-113

### Old: Shaders and DDS
- .fxo in data/shaders/cache/*.fxo: FileDB EffectFile, GlobalDefines/LocalDefines, Shaders/None (Name, ByteCodeSize, SourceHash, ByteCode); 48/48 dumped blobs DXBC SM5, 0 DXIL (sample only; 520,560 other nodes unchecked) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/VIEWER-SUPPORT.md:66
- DDS: DDS_HEADER + optional DXT10; BC6H used by water wave pages — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/VIEWER-SUPPORT.md:65
### Old: Families identified
- .rdp (307, 54.7 MB) particle effect document, header pseudo-XML <FrameCount>, <FrameTime>, <Looped>, <ParticleCount>, <SelfOcclusion>, <Lighting>, <DoSort>; 304 under graphics/effects/particles/ — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ARCHIVE-SCAN-2026-11-07.md:395
- .a6cam (1, 6,764 B) FileDB binary meta background camera; .g ANTLR grammar (grammar TCD;) in data/config/gui/; .bin 17: 15 street/decal mask blobs data/config/street/*.txt.bin (512 B), UI infotips FileDB export (1.98 MB) **[Job 186, confirmed 2026-12-29: FileDB dialect A; see ANNO1800-ARCHIVE-FILEDB-MAP.md "Job 186".]**, speech-to-text language model (29.2 MB) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ARCHIVE-SCAN-2026-11-07.md:396
- .a7m/.a7t containers: only member names rd3d.data (301) and gamedata.data (394 = 301 islands + 93 .a7t); .a7t carries world-scale HeightMap and no rd3d.data — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ARCHIVE-SCAN-2026-11-07.md:420
- .brp binary Prop 3,424 (3,398 paired with .prp; 26 lone e.g. rock_coast_01..03 whose document is only Prop/ProbeGrid SH probes); .bfg binary Config 7,885 (7,848 paired; 37 lone, 2 sampled hold ConfigType/PropContainers/ProbeGrid only); where engine gets rock_coast geometry INFERRED .tmc ground objects — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ARCHIVE-SCAN-2026-11-07.md:472
- Mixed families: 65 of 864 .json are Wwise bank metadata, 65 .xml soundbank docs, some .png CEF icons — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/ARCHIVE-SCAN-2026-11-07.md:513

### Old: RDA V2.2 container
- Header: "Resource File V2.2" compared in Rda_ReadHeader 0x140076d80, header size 0x318 (792), u64 first block descriptor at +0x310 (784); V3/V2.0 strings do not exist in the image — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:58-60
- Block descriptor 32 B {u32 flags, u32 count, u64 csize, u64 usize, u64 next} (Rda_NextBlock 0x140076ea0); resident prefix 16 B (2 x u64) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:34,61-62
- Directory entry 560 B (0x230) with UTF-16 path 520 B (260 chars), CArchive_ReadDirectory 0x14007e480; count x 560 validated vs block uncompressed size — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:63-64
- Entry fields +520 Position, +528 CompressedSize, +536 UncompressedSize, +544 ModificationTime (Unix secs, e.g. 1526811513); +528 == +536 on all 57,000 data1.rda entries; contradicts ENGINE-BOOT-ORDER.md §8 (which put ModificationTime +0x218 and UncompressedSize +0x220) — [PROVEN (measured data, 57,294 entries); contradiction recorded] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:66,185-195
- XOR key stream: srand(0x71C71C71) `MOV ECX,0x71C71C71` at file offset 0x6B095 in FUN_14006ba80, MSVC rand LCG 214013 / 2531011, (state>>16)&0x7FFF — [PROVEN (bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:37,72-76
- Savegame container uses same envelope (792 header, 32 descriptor, next at +24), zlib CMF 0x78 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:127-132
### Old: FileDB
- "maindata/file.db" built from wide string 0x1450551f8 (file 0x50547F8) in boot_load_filedb_and_config 0x1400e0db0 — [PROVEN (bytes) / LEAD for function] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:82
- FUN_1400988b0 creates dictionaries with bases 1 (tags) and 0x8000 (attributes); "None" reserved — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:39,48
- Footer: FileDb_ParseFooter 0x140099120 accepts sentinels -2 (0xFFFFFFFE) and -3 (0xFFFFFFFD); footer word 8 at len-8; tag table at len-0x10, attribute table at len-0x0C (v2/v3); min document 32 (8-byte chunk header from FileDb_WriteTag 0x140098f20 storing (u64)tag<<32 + 24-byte footer); v1 has no sentinel, last u32 = table offset — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:40-41,83-87,108-109
- Typed accessors: FUN_140099a40 (1 B), 0x1400997c0 (4 B), 0x140099680 (8 B), FileDb_ReadStringField 0x14009da60 (UTF-16) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:110
- checksum.db path string 0x1450551c8 (wide at file 0x50547DA); salt ASCII 5443083368c9be33b50e3fdb3a8fa287 (32 hex) at file 0x5054758, 130 B before marker — [PROVEN (bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:95-99
### Old: DDS loader
- Engine tests DDS magic at 0x141db90f7; requires only 0x80 bytes (0x141db9179); flag tests 0x141db926b/0x141db927c/0x141db928a; legacy format tests CMP 0x41/0x20 at 0x141db9601, 0x40/0x20 at 0x141db9612, 0x18 at 0x141db9623, 0x8 at 0x141db9633; max(1,value) for mip/depth/array at 0x141db92ff; DX10 switch at 0x141db9090 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:138-147,158
- EngineFormatToDxgi table DAT_1451f5920 (file 0x51F4F20), 45 dwords: 0,55,45,20,40,88,28,31,29,87,65,61,49,88,85,46,62,56,54,57,41,42,34,16,17,6,7,10,12,2,3,24,26,71,72,74,75,77,78,80,83,95,96,98,99 — [PROVEN (bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:159
- Exe size 430,808,600 B — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:19
- Skipped: tool-rule literal rows and build chatter — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-FORMATS.md:42-46,161-168,199-204
### Old: Island bundle / pages / sequence formats (HARDCODE-SEQUENCE)
- Compressed page magic `_CTT` (5F 43 54 54) + u32 uncompressed size = 8-byte header — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:65-66
- Mesh page vertex stride / index width 2: 0x141ddf2dd, 0x141ddf2e3, 0x141cf8770 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:67
- FileDB node stream: v1 u16 id; v2/3 int32 size + int32 id; 0x8000 attribute flag; 7-bit length — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:68
- file.db is FileDB v2/v3 (GameFileDbFormat declares [1,2,3]) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:79
- .a7minfo MapSize = two int32; .a7tinfo elements: 2-float position, byte rotation, int32 fertility; .a7minfo/.a7m/.a7me with EditorFile, FileVersion — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:73-74,96
- FileDB float3/float4 payload stored as 3/4 little-endian f32 as 8 hex digits each (24/32 chars) in placement data — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:72
- Boot: optional benchmark.rda engine literal 0x1400e0f28 / UTF-16 0x1450552e0; boot documents file.db, checksum.db, assets.xml (~289 MB) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:85,97,107
- Camera document data/config/game/camera.xml, exe literal 0x1450e0d30; camera preset reader offsets 0x140b502e0 (Height/Pitch/Fov/MinPitch/MaxPitch) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:48; HARDCODE-VIEWER-REST.md:266
- Shipped camera default preset 9: height 60, pitch 0.875 rad, MinPitch -0.375, MaxPitch 1.4, vertical FOV 0.55 rad — [LEAD (data, run log)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:319
- .prp/.brp twin is shipped behaviour (ENGINE-STREAMING.md §3) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:98
- Archive order: no shipped field marks base vs patch; file.db ArchiveFiles order only; island colony01_m_06 bundle and all 417 pages in data24.rda; 98 islands have pages in an archive later than their bundle (old fixed-22 metric said 116; ARCHIVE-ORDER.md:73 stale) — [LEAD (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:30-39,147-159
- .a7m nested members: gamedata.data + rd3d.data observed, two members is corpus observation, not an engine rule — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:43
- Engine streaming budget 80 MiB (ENGINE-STREAMING.md:252-259) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:104
- blue_noise_32_0.dds engine path literal 0x14520a9c0 (cBlueNoiseTex base mip); BLUE_NOISE_TEX_SIZE 32 (constants.fxh:11) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-SEQUENCE.md:86; HARDCODE-VIEWER-REST.md:245-246
- RDM mesh descriptor vocabulary storage/semantic enums 3/5/6/7, 0..4, index elementType default 3 (FUN_144286700:5037-5055) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:275
- RDM packed-normal decode `2/255 - 1` divisor UNKNOWN, inferred from shipped normals (mean dot 0.876 vs 0.639) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:276,300
- Shipped sky cube: 16x16 RGBA16F, FourCC 0x71 — [LEAD (verified from the file)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:289
- DDS engine loader 0x141db9090 handles 0x30315844 (DX10) and DXGI 70-84 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/HARDCODE-VIEWER-REST.md:248
### Old: Core/Formats audit facts (PROJECT-AUDIT-CORE)
- Island bundle .a7m is itself an RDA with header "Resource File V2.2" (first 23 bytes of moderate_3rdparty06_01.a7m) — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:98-99
- RDA directory entry 560 B = path[520] + 4 x int64; bytes 552..559 never read, 00 x8 in all sampled records (data0.rda 0-3; data8.rda flags=4 and flags=0 blocks) — [UNKNOWN field (padding or unset)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:291-299,420
- Path field terminates at first zero UTF-16 word — [PROVEN (round-trip)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:301-309
- Block header: flags u32, count u32, stored size i64, entry-array size i64 (= count*560), next i64; first block offset int64 at 784 — [PROVEN (measured data0/data8)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:429-432
- Block-flag census over all 38 archives (612,148 blocks): 0 plain 5,163; 4 resident 4; 8 deleted 606,981; 1 compressed 0; 2 encrypted 0 — [PROVEN (data census)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:386-395
- Contradiction/level difference: MODLOADER audit reports file.db records 441,372 stored + 695 compressed, 0 encrypted (record flags), while this block census finds 0 compressed blocks — the compressed data is reached via file.db record flags, not RDA block flags (INFERRED) — [both sides recorded] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:396-398; MODLOADER-SIGNATURES-2026-11-07.md:100-101
- Resident records: Offset = Position, StoredSize = Size = UncompressedSize, Flags none, absent ResidentBufferIndex = buffer 0, absent ArchiveFileIndex = 0, Flags bit 2 = resident (ENGINE-BOOT-ORDER.md:304-310); data8.rda flags=4 block entries offset 0, 5801, ... stored = size (offsets into decoded buffer) — [PROVEN (data) + LEAD addresses] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:279-289
- file.db index: 442,067 live, 606,849 tombstones, 5,278 resident, 38 archives (data0..data33 + de_de0, en_us0, fr_fr0, ru_ru0), md5 4e72cc88...; archive-directory merge 436,789 archive-backed + 5,278 resident = 442,067, stale 0 missing 0 — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:366-367,437-440
- checksum.db formula md5(hex(md5(file.db)) + "\r\n" + salt), salt 5443083368c9be33b50e3fdb3a8fa287, expected 5c95022cd1c0dc28055f03187bc14774 — Verified; salt heuristic (32 hex chars within 4,096 B before wide "checksum.db") generalisation unproven — [PROVEN (this install)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:433-436,421
- Corpus symbols: 0x14007db50 CFileTree_ReadSections; 0x140099120 FileDb_ParseFooter; 0x14009c4b0 rdsdk::CInOutBinary::ReadFromFile ("Loads a file (14009deb0) and computes its MD5"); viewer name CFileIO_LoadAndHash is wrong — [LEAD (corpus names)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:318-331
- file.db is v3 on this install; no v1/v2 island document observed — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:85-90
- FileDB schemas (Anno1800Island.*.xml) types inferred from 93 vanilla islands (workspace/filedb-port/infer-1800.txt, missing); round-trip guard proves bytes, not types (Int16 vs UInt16 ambiguity) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:237-264
- Round-trip moderate_3rdparty06_01: gamedata.data 685,240 B, rd3d.data 1,334,376 B, byte-identical — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:252-256
- Terrain/CoarseHeightMap/map is Int16 because sampler 0x141dd8730 reads signed 16-bit (HEIGHT-PAGE.md:29-35) — [LEAD (cited)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:262-263
- FileDB "None" node naming: GameFileDatabase ListId = 1, FirstAttributeId/StringId = 32768; no shipped island doc writes a node named None — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:266-277,419
- Height page fields HeightMap/Deltas/None/ScaleFactor and QuantBits declared in Anno1800Island.HeightPage.xml; HeightPageTerrain.Reconstruct formula withdrawn (HEIGHT-PAGE.md:127-128) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-CORE.md:199-203
### Old: Shader cache .fxo and FileDB census (PROJECT-AUDIT-TOOLS)
- .fxo effect documents under data/shaders/cache/; paths EffectFile/Shaders/None and EffectFile/GlobalDefines; shader node attributes ByteCode, ByteCodeSize, SourceHash — [LEAD (tool reads shipped document)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-TOOLS.md:363-368,383,399-402
- FileDbDiff README claims: 1,048,916 records, path_name_mismatches 0, 441,372 flat entries, 606,849 tombstones, 695 nested, 70,852 locale files — [LEAD (reproducible by script)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-TOOLS.md:483-487
- Archive set: 34 dataN.rda (data0..data33) plus locale archives — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-TOOLS.md:463-475
- Sound tree data/sound/ — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-TOOLS.md:437-440

### Old: .rdm mesh reader (engine FUN_144287560)
- .rdm root reader is FUN_144287560 @0x144287560 (entry FUN_144287460). Root fields: +0x10 root offset, +0x14 count, +0x18 stride. Evidence: corpus range_144280000_1442a0000.c:5529-5536; writer 0x144288360 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:54,62
- meta = root+0x04. The loop reads the block at root+0x04 and calls FUN_144288e80 per element (0x144287560 corpus :5592-5603) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:63
- meta record layout: +0x00 modelName, +0x04 vertIds, +0x08 indexFormat, +0x0C vertex, +0x10 index, +0x14 meshInfo. Read by FUN_144286700 @0x144286700: param_3[3] -> meta+0x44 vertexCount, param_3[4] -> meta+0x48 indexCount. Writer FUN_144286be0 @0x144286be0 writes the same six fields in the same order — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:64
- Every block has its count at payload-8 and its stride at payload-4 (FUN_144284610 @0x144284610:3160-3163) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:65
- Descriptor list: u32(vertIds payload) -> a (count,stride) container of 16-byte records. FUN_144289e70 @0x144289e70 copies count x 0x10 bytes into meta+0x20. Vertex stride = sum of sizeTable[rec+4] x rec+0xC (FUN_1423a4200 @0x1423a4200:28) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:66
- Descriptor record: semantic @+0, type @+4, interpretation @+8, count @+0xC. The semantic is matched against the shader's input declaration in FUN_1423a4330 @0x1423a4330:47. type/count are used at 0x1423a4200:28 and 0x1423a4140:69. On all 730 measured files the semantics are 0,1,2,3,4,... in order — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:67
- Vertex type -> byte-size table at DAT_1454daf50 = [1,1,2,2,4,4,2,4,8,4] for ids 0..9 (hex dump). Ids 3/5/6/7 give 2/4/2/4 bytes — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:68
- The first u32 of the indexFormat payload is the element type: FUN_144286700:4994-5003 copies a 20-byte record and stores its first dword at meta+0x40. The writer 0x144286be0:5179 matches — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:69
- meshInfo element (0xC bytes): start @+0, count @+4, material @+8. Copied into meta+0x60 (FUN_144286700:5037-5055). rd3d::CLowPolyData::Add @0x141cd9050 reads that vector at meta+0x60 (renderer.c:132872) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:70
- Bounds: FUN_14239bd60 @0x14239bd60:123-156 takes mins at meta+0x7C/+0x80/+0x84 and maxes at meta+0x88/+0x8C/+0x90. These come from record +0x1C..+0x30 (FUN_144286700:4899-4903) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:71
- Format-name byte counts were checked against bytes: tree_city_cypress_01_lod0 descriptor [1,5,6,1] <-> .prp N4b; [5,5,2,1] <-> C4b. That mesh decodes as P4h_N4b_G4b_B4b_T2h_C4b_C4b — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:72,402
- Population of 730 .rdm files: version 1 on 730/730; root stride 48 (508 files) or 52 (222); meta stride 92 (730); element type 3 (730); descriptor types {5,6,7}; interpretations {0,2,4,6}; meshInfo (1,28) on 708 and (2,28) on 22 — [PROVEN] (game data, 730-file sample) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:74-76
- The engine picks the per-component converter from interpretation (descriptor+0x08) in FUN_14239c860 @0x14239c860 (out_cvt2.c:96-118): cases 1/2/4/5 -> LAB_1423adfd0; case 6 -> FUN_1423adfe0. Interp 6 is the only packed path. Measured: 717 meshes store the normal as (type 5, interp 6) and 4 as (type 7, interp 0). Interp 2 is the colour interpretation (C4b channels on 129 meshes) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:81-85
- Packed-vector decoder FUN_1423adfe0 = 2x/127 - 1, with divisor 127.0f at 0x14550de04 (DIVSS @0x1423adfd0/0x1423adfe0). Inverse FUN_1423ae020 = (x*0.5+0.5)*127, using 0.5f at 0x14550d700. It belongs to the LowPolyData converter (0x141cd9050), not to the prop draw — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:91
- Prop normal decode 2b/255-1: UNKNOWN, no instruction found. Geometry test on a 204-vertex cypress: mean dot(vertexN, faceN) is 0.876 for 2b/255-1 and for (b-128)/127, but 0.639 for 2b/127-1. The data rejects /127 but cannot separate 2b/255-1 from b/127-1 (difference <= 0.008). The prop vertex shader was not located — [UNKNOWN] / measurement [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:91-101; also DELIVERY-PROPS-2026-11-10.md:148 (mean |v| 2.63 under 2b/127-1)
- Model-name block: FUN_144284850 @0x144284850:3316-3329 copies count elements of 1 byte each with a stride advance. For the shipped (count 1, stride 28) block, the engine's ModelName is a single byte. The viewer's hop to u32(payload) (0x1AB -> 0x1CF, count 25, stride 1) is a heuristic, not engine behaviour — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:115
- The index element type has two shipped values: 3 = u16 and 5 = u32 — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:370-372
- Skin semantics: W = BLENDWEIGHT and I = BLENDINDICES (engine table 0x1451fd4a0). Skin block at root+0x0C, skeletonIndex at meta+0x18. 612 .rdm carry W and 2,787 carry I. The skin block layout is UNKNOWN (1 record x 32 B -> 15 x 84 B observed) — [INFERRED] / layout [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-PROPS-2026-11-10.md:72,185
- Second UV set (two T descriptors): 157 .rdm files (pattern 0123445 on 133, 01234455 on 12). Engine: model_common.fxh:163 TexCoord2; functions_pbr.fxh:45-53 — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-PROPS-2026-11-10.md:73
- Multi-record .rdm: 415 files / 3,911 meshes carry meta records 1..N (120 files / 1,139 meshes reachable). The engine allocates one mesh per record (chunk-18.c:138832, :139023-139050) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-PROPS-2026-11-10.md:74
- On 21,450/21,450 files the vertex stride equals the descriptor sum, so there is no hidden per-vertex stream. 0 .prp/.cfg carry any cVtxAnim* key. VAT is NOT PRESENT in Anno 1800 shipped data; 2,340 metaAnim clip files exist — [PROVEN] (census) / VAT [NOT PRESENT] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-PROPS-2026-11-10.md:75,180
- max index < vertex count holds on 21,450/21,450 shipped files — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-PROPS-2026-11-10.md:77
- LOD ladder <stem>_lod0..4.rdm: 20,117 of 23,790 .rdm paths carry _lodN. Engine naming 0x141e7ec90, selection 0x141e50380, nearest shipped level 141d82e80..96, 141e503b1 (mov ebx,5). 165 _lodN_<suffix> files; 615 stems have a hole in the ladder — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-PROPS-2026-11-10.md:71
- Reader populations from file.db: .prp 3,405, .cfg 7,927, .rdm 23,790 — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-PROPS-2026-11-10.md:22
### Old: .prp prop descriptor (engine FUN_141f05280 / FUN_141ca9ff0)
- Root fields are read by FUN_141f05280 @0x141f05280: MeshFileName -> param_1+0x48 (FUN_140077c70, renderer.c:502739); VertexFormat -> param_1+0x238 (FUN_140077b40, renderer.c:502738); Colors/Count/Color<i>.r/g/b stored at +i*0x10 (FUN_14008c250 "Colors", renderer.c:502896/502899); Type stored as an index at param_1+0x18 from a 9-entry name table — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:123,130-134
- Per-material keys are read by FUN_141ca9ff0 @0x141ca9ff0 (renderer.c:101851). Names are built with FUN_14004f950: "cOpacity", "DIFFUSE_ENABLED", "HEIGHT_MAP_ENABLED", "USE_DISPLACEMENT_MAPPING", "ALPHA_BLEND_ENABLED" (renderer.c:101861-101918). The engine's cutout key is ALPHA_BLEND_ENABLED / alpha-to-coverage (0x141ca9ff0:101900-101930) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:147-157
- Texture-key literals exist in the image at file offsets cPropDiffuseTex 0x51EBF48, cModelDiffTex 0x51E9B98, cPropNormalTex 0x52097D0, cModelNormalTex 0x51EBEE0, cModelMetallicTex 0x51EBF00. cModelMetallicTex is referenced from FUN_141e60ef0, FUN_141cd5930, 0x141cd5b20 and 0x141cd5d10. cModelNormalTex/cPropNormalTex appear as call literals at renderer.c:129459,129554,129637,397978 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:135
- DOUBLE_SIDED is referenced by rd3d::CLowPolyData::Add @0x141cda081 (renderer.c:132562) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:136
- cAlphaRef, GLOW_ENABLED and cEmissiveColor are NOT FOUND in Anno1800.exe: 0 ASCII and 0 UTF-16LE hits over all 430,808,600 bytes. "AlphaRef" has 1 hit (0x51EA646) inside DetailAlphaRef; GLOW occurs only in PHOENIX_BEGIN_EFFECT_GLOW. The keys do ship in data (cypress_tree_01.prp <cAlphaRef>0.738000</>) — [NOT FOUND] (exe) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:142-146
- CONTRADICTION: DELIVERY-PROPS says DOUBLE_SIDED, cShadowAlphaRef, GLOW_ENABLED and cEmissiveColor are "read, delivered" by the viewer. READER-AUDIT says the last two are absent from the exe. The effect declares cEmissiveColor with default 2.0 (model_materials.fxh:277-286) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-PROPS-2026-11-10.md:147; audit/VERIFY-ARCHIVE-SCAN-2026-11-07.md:102
- ALPHA_REF 0.3 is the SimplePBR cutout threshold (include/model_materials.fxh:39) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:152-153
- Every shipped .prp closes every element with a bare </> (XDocument rejects this) — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:137
- The engine queues .prp and .brp as two jobs of different type at the same priority (0x141e91ed0), so it has no .prp preference — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:166
- Shipped prop art is a three-resolution split mip chain <stem>_{diff,norm,height}_{0,1,2}.dds (_0 1024 px with 11 mips, _1 512, _2 256). Which level the engine selects is not established — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:187-191
- 22 of 730 meshes have a second meshInfo instance with material = 1 — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:181
### Old: Session map triple (.a7t/.a7te/.a7tinfo)
- .a7t is an RDA V2.2 archive ("Resource File V2.2" at offset 0, 792-byte header) with one zlib-compressed member gamedata.data. Its FileDB V2 root is GameSessionManager. All 92/92 have gamedata.data and 0 have rd3d.data — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:42,58-66
- .a7te is plain XML (CRLF, UTF-8) <AnnoEditorLevel>: FileVersion 3, Dimensions X/Z (2048 or 1920), ChunkSize 64x64, Chunks/Column/Chunk ids (a chunk-residency list). It uses the same schema as the island .a7me — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:43,73-94
- .a7tinfo is a FileDB V2 document with root MapTemplate [Size(8), PlayableArea(16), ElementCount(4)], RandomlyPlacedThirdParties, TemplateElement[ElementType(4)]/Element... — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:44,211-224
- .a7tinfo Element has three shapes. A: Position(8), MapFilePath UTF-16, Rotation90(1), IslandLabel, FertilityGuids, RandomizeFertilities, MineSlotMapping, RandomIslandConfig; 26 templates (campaign/scenario/DLC/_benchmark). B: Position, Size(2), Difficulty, Config/Type[id(2)]; 67 templates (maps/pool). C: Position, Locked(1), Size(2). Population: 93 .a7tinfo, 176 island elements, 176 resolved, 0 missing — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:161-175,297-299
- Shape A links a session to an island by path (MapFilePath), not by GUID — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:175-183
- Open: PlayableArea (4 floats) is min/max or min/size — UNKNOWN. FertilityGuids semantics — UNKNOWN. .a7te chunk ids were checked only on 3 files — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/SESSION-MAP-ARCHIVES-2026-11-07.md:306-312
### Old: Other formats identified by bytes
- .rdp: 307/307 begin with <FrameCount> (pseudo-XML particle/effect documents; no viewer reader). Engine consumers: particle.fx, constants_particle.fxh, functions_particle.fxh — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VERIFY-ARCHIVE-SCAN-2026-11-07.md:67; docs-audit/DELIVERY-PROPS-2026-11-10.md:96
- .bin has 17 files = 15 + 1 + 1: quay.txt.bin (512 B, 00 03 00 03 01 00...), infotips/export.bin (04 00 00 00 01 80 00 00...) **[Job 186, confirmed 2026-12-29: bytes match FileDB dialect A, first record InfoTipCount 993; see "Job 186".]**, lang.lm.bin ("Trie Language Mo...") — [PROVEN] (game data) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VERIFY-ARCHIVE-SCAN-2026-11-07.md:68
- .a6cam: one file, data/config/game/meta_background_camera.a6cam, bytes 02 00 01 80 0A "Sequence 2" — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VERIFY-ARCHIVE-SCAN-2026-11-07.md:69
- .g: tcd.g begins "grammar TCD;" — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VERIFY-ARCHIVE-SCAN-2026-11-07.md:70
- .sp is unidentified: bytes 8D 01 00 00 00 00 2F 73...; u32 397 = 409 - 12 (a length prefix). No .sp string among 110,261 exe strings — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VERIFY-ARCHIVE-SCAN-2026-11-07.md:71
- out_gamedata.data is the extracted gamedata.data member of an .a7m/.a7t bundle (FileDB V2) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/CLEANUP-DEEPSEEK-2026-11-07.md:48-49


### Old: Unread families: .rdp / .brp / .bfg / .ifo / .sp (READER-UNREAD)
- Families: .rdp 307 files 54,715,740 B; .brp 3,424 / 17,465,765 B; .bfg 7,885 / 317,830,958 B; .ifo 10,206 / 48,972,924 B; .sp 1 / 409 B (ARCHIVE-SCAN-2026-11-07: 442,067 records, 121 families) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:8-23
- Exe used: Anno1800.exe sha256 c323fd6be31bef2cfd30a80cc6585818ba01e99799dc48e47862ab5a150da1e7 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:43-45
- .rdp container: text with `<Tag>value</>` scalars and blobs `CDATA[` + u32 LE payload length + bytes + `]` + `</>` + CRLF; all 2,184 blobs length == payloadLength-4; writer `FUN_14008dfe0` emits literal 0x145050a04 "CDATA[", u32 from attr +0x18, payload from +0x10, byte at 0x14504d394 ']'; read arm (+0x48 flag) at 0x14008e010-0x14008e033 — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:68-101
- .rdp header order (order-driven, 4 variants): FrameCount (+0x04 u32, 0x141edaef7 lea 0x14520e578, FUN_1400903e0), FrameTime (+0x08, 0x1450c5910), Looped (+0x0c, 0x1451127e8), ParticleCount (0x141ede2aa lea 0x14520e130 in FUN_141ede250), SelfOcclusion (+0x41, 0x14520e4b0), Lighting (+0x40, 0x14515fb68), DoSort (+0x0d, 0x14520e4c0), Invincible (+0x0e, 0x14520e4c8; absent 3 files), MaxSH (w first then xyz, +0x44, 0x14520e078; 35 files), MaxScale (+0x10, 0x14520e4a0), Center (+0x14..+0x1c, 0x1451c1460), Extents (+0x20..+0x28, 0x1451129e0), TexturePath optional (188), NormalMapPath (3), Materials — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:103-129
- FUN_141edac80 rejects FrameCount > 0x100 (0x141edb004 CMP R8D,0x100); shipped max 250 — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:131-134
- .rdp Materials: Material{ViewAligned, Order, ColorBoost, Refractive, WaveParticle, LineType, [LineTiling], [LineLength], [MovieFPS], [MovieTexPath], [cropUVWH w,x,y,z order], Additive}; runtime record 0x68 B (FUN_141ede250 material*0x68); per-particle material index u8 (max 256 INFERRED) — [PROVEN record size (old doc); 256 limit INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:136-156
- Per-tick arrays size checks in FUN_141edb0f0: T_Positions 6 B/tick (0x141edb1b2), T_Rotations 3 (0x141edb1ff, LEA R15D,[R14+R14*2] at 0x141edb1d0), T_Scales 3 (0x141edb23f), T_Colors 4 (0x141edb2b6); T_Occlusion 4 B/tick in 35 MaxSH files (no engine check found) — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:158-169
- Per-particle P_Starts u16, P_Ends u16, P_Materials u8 packed by FUN_141ede250 into stride-6 record (+0 u16, +2 u16, +4 byte); divide-by-6 magic 0x2aaaaaaaaaaaaaab at 0x141edb371 — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:171-183
- Dense texture: 0x141edb39e MOVZX FrameCount u16 at +0x04; 0x141edb3a3/3a6 packs count<<16|frameCount; allocates particleCount*FrameCount*4 B; tick indexing rule vs TotalTickCount (69 vs spans 75 on sample) UNKNOWN — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:185-194,678-680
- .rdp tag census 42 names (counts) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:196-203
- FUN_141edac80 branches on content: length >=3 (0x141edacc4), bytes 'R','D','M' (0x141edacce/d7/e1); text path FUN_14008a4e0 + flag +0x91 + FUN_14008c420; binary RDM path FUN_1442872f0, FUN_144287460, first record +0xd8; then FUN_141edc370 -> FUN_141ede250 -> FUN_141edb0f0 (tick arrays + GPU upload); string ".rdp" not in exe — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:205-220
- .rdp named from .cfg PARTICLE entries (e.g. effects/animated/waterfall_01.cfg -> particles/water/waterfall_foam.rdp) with emitter fields Transformer/ORIENTATION_TRANSFORM, TimeScale, WindImpact, ReceiveShadows, SoftParticlesEnabled, EarlyPass, IsEmitterBound, UseDepthBias, Color, Alpha, TextureAtlas — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:215-238
- Particle shaders: data/shaders/fx/particle.fx; constants_particle.fxh (cParticlePositionTex, cParticleColorTex, cParticleRotationTex, cParticleScaleTex, cParticleBornTex Texture1D, cbParticleOffsets, cParticlePerConfig, cParticlePerConfigData, cParticlePerDrawCall); functions_particle.fxh decode position mad(s,2,-1)*ParticleExtents (:597,601,605), rotation mad(s,2,-1) (:618), scale s*ParticlePerInstanceScaleMax (:641), born/lifespan cParticleBornTex.r/.b*255 (:292-294) — [PROVEN (shipped shader)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:242-249
- Pass "Particles After Transparent" string 0x1451e3c30; defines 0x1451eb2c0-0x1451eb458: PARTICLE_ADDITIVE, PARTICLE_ENABLE_SELF_OCCLUSION, PARTICLE_ENABLE_LIGHTING, PARTICLE_USE_SHADOWMAP, PARTICLE_MESH_PARTICLE, PARTICLE_REFRACTIVE, PARTICLE_STATIC_VOLUME_LINE, PARTICLE_MARCHING_VOLUME_LINE, PARTICLE_WAVE_PARTICLE — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:258-262
- .rdp u16/u8 normalisation divisor (255/256/65535) not read from upload code — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:681-683
- .brp = FileDB doc (v1 27, v2 2,767, v3 630; 129 B..8,755,432 B): Prop/ProbeGrid{Dimensions int32x3, GridOriginRS float3, VoxelSizeRS float (1.0 all), Data/None x(nx*ny*nz) with Occlusion / IrradianceRed/Green/Blue / SH float4}; Prop/LowPolyData in 606 files; example rock_coast_01.brp 3x6x3 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:271-310
- FUN_141e919c0 builds extension list ".prp" (0x1451127f0) then ".brp" (0x145202a88) -> FUN_1400525b0 resolver: text .prp first, .brp alternative; same literal at CreateTerrainMeshInstanceGroup 0x141e923c9; FUN_141e91a40 calls <Info> reader FUN_141dff700 at 0x141e91d2d -> one object load = .ifo + (.prp|.brp) + .rdm — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:312-328
- Probe voxel reader FUN_141f365f0: four 16-byte attrs into 64-byte record +0x00/+0x10/+0x20/+0x30, names 0x14520ffe0 Occlusion, 0x14520fff0 IrradianceRed, 0x14520ff50 IrradianceGreen, 0x14520ff60 IrradianceBlue; UI labels 0x14520ff70/0x14520ffa0 "Occlusion Probe Texture"/"Irradiance Red Probe Texture" -> volume textures; viewer cites 0x141efc0e0 / 0x141f36607 — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:330-345
- Irradiance R/G/B 4 coefficients per channel = SH order-1 — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:351-353
- LowPolyData: Vertices stride 20 (float3 pos +0, bytes 12..19 UNKNOWN), Indices u16, BoxMin/BoxMax float3, Flags u32, Materials/None{Color 16, TexSetIdx 4, Type, GlossFactor}, TextureSets/None{Diff/Gloss/MetalTexFileName UTF-16LE, MaxUV/MinUV, DiffAlphaData, GlossMetalData}; shader data/shaders/fx/model_lowpoly.fx UnpackVertexInput on VSInModel (model_base.fxh); psDefault uses vertex colour only — [PROVEN layout partly; bytes 12..19 UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:356-373,489-492
- Distance-cluster subsystem strings: rd3d::CLowPolyData::Add 0x1451ec240, ...\Common\DistanceCluster\LowPolyData.cpp 0x1451ec2d0, LowPolyDataPoolCS 0x14520a640, "LowPolyData Count: %d" 0x14520c800 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:375-377
- .bfg = FileDB (v1 46, v2 6,559, v3 1,280; 30 node paths): Config/ConfigType, DamageImpacts/NumDamageImpacts, ProbeGrid (5,779), LowPolyData (5,133 files, 292,975,648 B = 92.2 %), Models/Config -> VoxelVolume (812: VoxelDimensions, VoxelStartOS, VoxelSizeOS, Voxels), Particles, Sequences, PropContainers, Decals, Files, Lights, Clothes, Collisions, Billboards (children carry only ConfigType) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:381-411,459-465
- FUN_141e5ed70: extension list ".cfg" (0x145112640) then ".bfg" (0x145202a98) -> FUN_1400525b0 — model config resolved .cfg first, .bfg alternative — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:413-423
- .bfg section counts mirror .cfg ConfigType counts for PARTICLE/LIGHT/SEQUENCE/PROPCONTAINER (airship, waterfall_01); MODEL not 1:1 (airship 7 vs 14) — [UNKNOWN for MODEL] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:439-457
- Tag strings: 0x1451ebc88 LowPolyData, 0x1451ec808 DiffTexFileName, 0x1451eca10 TextureSets, 0x1451ea3e8 PropContainers, 0x1451eb6b8 VoxelVolume; FUN_141cc6140 (0x141cc697f lea LowPolyData -> FUN_140098f20); FUN_141cd51d0 texture set: FUN_14009da60 DiffTexFileName +0x00, 0x1451ec868 GlossTexFileName +0x20, 0x1451ec850 MetalTexFileName +0x40, FUN_140099f60 0x1451ec884 MinUV +0x60, 0x1451ec87c MaxUV +0x68; FNV-1a-64 (0xcbf29ce484222325, *0x100000001b3) hash of "DiffAlphaData"/"GlossMetal" into texture registry; FUN_141efc0e0 VoxelVolume reader hashes "VoxelSizeRS" — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:467-481
- .ifo: ASCII XML CRLF starting <Info>; elements BoundingBox, MeshBoundingBox, FeedbackBlocker, Dummy, DisableFeedbackArea, Direction, IntersectBox, BuildBlocker, PriorityFeedbackBlocker, UnevenBlocker, MeshHeightmap (StartPos, StepSize, MaxHeight, Width, Height, Map), Transformer (Flags, BBoxCenter, BBoxXExtents, BBoxZExtents), QuayArea, InvisibleQuayArea, WaterBlocker, PathBlocker, ExtraBlocker, AirBlocker, Sequence/Id/Duration/Looped/Speed, Spline/ControlPoint/SegmentLength/Point; Position xf/yf/zf, Rotation quaternion xf..wf — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:498-550
- FUN_141dff5a0 appends ".ifo" (0x145112800 UTF-16) at 0x141dff638 via FUN_14004e610; <Info> reader FUN_141dff700 reads BoundingBox (0x145112900 -> this+0x08), MeshBoundingBox (0x145112970 -> +0x58), IntersectBox (0x145112958 -> +0xa8 array), Dummy (0x145112968 -> +0xc0 array) via FUN_141e0f600; FUN_140ca9660 reads blockers (0x140ca98ac BoundingBox, 0x140ca9a27 IntersectBox, 0x140ca9e62 FeedbackBlocker) — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:552-572
- Blocker string block 0x1451126e0..: FeedbackBlocker, PriorityFeedbackBlocker 0x1451126f0, BuildBlocker 0x145112704, PathBlocker 0x145112714, UnevenBlocker 0x145112724, QuayArea 0x145112734, AirBlocker 0x145112744, WaterBlocker 0x145112758, MeshHeightmap 0x145112768, InvisibleQuayArea 0x145112778, ExtraBlocker 0x145112790; then ".fc" 0x1451127e0, ".prp" 0x1451127f0, ".ifo" 0x145112800; rdgs::CGUIDVariation::GetFilenames 0x1451128e0 (GuidVariation.cpp 0x145112810); format "{}/rdm/{}_decal_detail{:0>2}_lod{}.rdm" 0x145202a30 — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:573-589
- Dummy semantics beyond storage (attachment points) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:595-599
- Semantics of Direction, UnevenBlocker, ExtraBlocker, PathBlocker geometry — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:687-688
- .sp: one file data/config/game/2052503.sp 409 B; u32[0]=397=size-12; entropy 5.07; no zlib/deflate/gzip/bz2/lzma; ".sp" UTF-16 and ASCII 0 hits in exe; identity UNKNOWN — [NOT FOUND (exe ref) / UNKNOWN (identity)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:610-644
- Corrections to ARCHIVE-SCAN-2026-11-07.md: .bfg not "probe only" (5,133 carry LowPolyData); 606 .brp carry LowPolyData (27 lone .brp are probe-only); .rdp self-contradiction (no reader exists); .ifo editor inputs — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:648-672
- Viewer: OcclusionProbeVolume.cs reads Prop/ProbeGrid occlusion only, sums into cOcclusionProbeTex (Dx12Viewer.OcclusionVolume.cs:98 omission); never tries .bfg (:57); irradiance and LowPolyData dropped — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:341-354,434-437
- .brp ProbeGrid worked example rock_coast_01.brp: Dimensions 3x6x3 = 54 SH records of 16 B (first 0x3eafe068,0xbdd55e52,0x3d5c2800,0xbd12053f), GridOriginRS (-1.1919,-1.5645,-1.4268), VoxelSizeRS 1.0 — [PROVEN (game data)] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:316-318
- Probe attribute name block dump address 0x14520ff30 (0xd0 bytes); .rdp tag vocabulary block 0x14520e040 (0x80) — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:226,346
- .rdp tag vocabulary string block at 0x14520e040 (0x80 bytes); probe voxel attribute names at 0x14520ff30 (0xd0 bytes) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:719
- Byte-scan hit 0x152645385 is a mov imm32, not a reader — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:333
- Byte-scan hit for the ".prp" literal at 0x152645385 is a mov r32,imm32 immediate, not a reference (not counted) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:326

### Old: Camera sequence (.a6cam, FileDB v1)
- Bindings: Lua session.startSequence(id) (bench.lua, benchmark.lua), Python Anno6.GameEvents.onCameraSequenceEnd (bench.cpython-35.pyc), Lua event.OnCameraSequenceEnd; exe strings startSequenceByAsset, startIslandSequence, recordCameraSequence, forceSequenceCamera, CameraSequenceEventIdentifier.cameraSequenceID, MyCameraSequenceID — [PROVEN (data/strings)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/CAMERA-SEQUENCES.md:18
- Benchmark ids 7 postcard, 8 medium, 9 far, 10 close, 11 zoomout, 12 close_v2, 13 medium_v2, 14 far_v2 — [PROVEN (lua comments)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/CAMERA-SEQUENCES.md:33
- camera_sequences.bin: 8 paths in _editordata/_mapdata, all tombstones (Flags & 8) — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/CAMERA-SEQUENCES.md:46
- Only live .a6cam: data/config/game/meta_background_camera.a6cam (6,764 B, sequence id 2); strategic_view_*.a6cam (6) tombstones — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/CAMERA-SEQUENCES.md:52
- FileDB v1 layout: u16 id; 0 = close; >= 0x8000 attribute (7-bit varint length + payload); else open tag; last 4 bytes i32 offset of tag dictionary; dictionary 7-bit count then (name '\0' u16 id), attribute dictionary follows — [PROVEN (file decode)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/CAMERA-SEQUENCES.md:70
- Vocabulary: tags CameraSequence, CamerasAtTime, Cam, AllKeyframes, Asset, SequenceAction, Action, animationStarts; attributes Name, SequenceID, Length, AnchorPos, CamCount, AssetCount, ActionCount, ID, Time, Value, TangentIn, TangentOut, Interpolation, ManualTangentMode, GUID, id, variation, ActionType, TimeTick, Begin, TextureFilename — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/CAMERA-SEQUENCES.md:84
- Decoded content: Name "Sequence 2", SequenceID 2, Length 725 ms, CamerasAtTime 178,5, AnchorPos zero, CamCount 1, AssetCount 2 (GUID 1000290, 1000291), ActionCount 6 (ActionType 2, vignette PNGs); keyframe = Time u32 ms, Value f32, TangentIn/Out 2xf32, Interpolation u8, ManualTangentMode u8; dev paths F:\Projekte\ANNO6\Game\... — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/CAMERA-SEQUENCES.md:90
- Channel order of AllKeyframes (anonymous tags id 1) NOT FOUND; pos/rot guess INFERRED only — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/CAMERA-SEQUENCES.md:117
- Scenario sequence scripts: 27 live Lua files (7,748 B) under scenario maps (dlc10/11/12, eoy21 ggj); call session.daytime, game.createLerpFX, ts.Weather.ForcePreset, ts.Season.SetEnabled, ts.HideUndiscoverVisuals, render.setRenderEnableFlag(RenderEnableFlagType.EFT_UNDISCOVERED), game.ConditionManager.registerTrigger; Python intro_sequence_*.py tombstones — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/CAMERA-SEQUENCES.md:167
- data\script\flow: level/trigger/@condition/@delay(ms) scheduler; no shipped subclass — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/CAMERA-SEQUENCES.md:185


### Old: Boot chain to first maindata read
- PE entry point 0x159a40020 in section `.xtls`; stub runs a relocation loop and `jmp 0x159a3f000` — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:39
- Protected entry body 0x159a3f000 is obfuscated/VM-style code, not analyzable without unpacking — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:40
- Game `main` 0x14004ddb0: reads __argc/__argv (0x1443e9718, 0x1443e9720), scans command line, calls 0x1400de180 at 0x14004de53 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:41
- Game init 0x1400de180 (4,431 B) calls 0x1400e12e0 at 0x1400de9cf; load step 0x1400e12e0 (1,188 B, separate function) calls boot 0x1400e0db0 at 0x1400e1387 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:42-43,70
- Edge protected entry 0x159a3f000 -> 0x14004ddb0: NOT FOUND (0 E8 callers, 0 absolute 8-byte pointers); `main` identified by argc/argv use only — [NOT FOUND] — src: Old docs/E/ENGINE-BOOT-ORDER.md:46,779
- Boot function 0x1400e0db0 (1,313 B, 0x1400e0db0-0x1400e12d1) is first game function naming a maindata file; `lea rdx,[0x1450551f8]` at 0x1400e0e0d -> string build call 0x140051850 at 0x1400e0e18 -> 0x14007d2a0 at 0x1400e0e29 — [PROVEN (old doc, A, Capstone re-disassembly 2026-11-08)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:50-72
- 0x1450551f8 = UTF-16 `maindata/file.db` (file offset 0x50547f8, section .xtext); uStack_60 = 32-byte buffer receiving MD5 of loaded file — [PROVEN (old doc, A/B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:58-60
- file.db is read before any maindata\*.rda and before any config XML; if it fails boot function returns 0 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:62,98,1250
- Binary Ninja inline string hints on 0x1400e0db0 are wrong: BN labels 0x145051040 as properties.xml and 0x145052520 as templates.xml; real bytes are "({}, {}) from {}" and binary data; real operands 0x145055280 / 0x145055220 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:74-78
- Extra calls in boot body: 0x140082410 called twice on [obj+0x110] at 0x1400e0e48/0x1400e0e54 right after file.db opens; 0x1400813a0 at 0x1400e0e65 conditional on byte[obj+0x1b0]!=0; 0x140080500 (VFS_Exists) at 0x1400e105c/0x1400e107c inside benchmark block — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:80-86
- 0x1400e10a6 `call 0x14007e480` is the direct benchmark.rda mount — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:88

### Old: Ordered boot reads (linear, no reordering branch)
- 1 `maindata/file.db` @0x1450551f8, 0x1400e0e29 -> 0x14007d2a0 (CFileTree_Load) — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:98
- 2 `maindata/checksum.db` @0x1450551c8, 0x1400e0e85 -> 0x1400e0450 (LoadFileWithHash; decompiled call shown at 0x1400e0e99), only after file.db succeeded — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:99,1210
- 3 `data/config/export/main/asset/assets.xml` @0x1450510f0, 0x1400e0eb3 -> 0x1400e01a0 (LoadXmlByPath; decompiled site 0x1400e0ec0) — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:100,1211
- 4 `properties.xml` @0x145055280, 0x1400e0eda -> 0x1400e01a0 (decompiled 0x1400e0ee7) — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:101,1212
- 5 `templates.xml` @0x145055220, 0x1400e0f01 -> 0x1400e01a0 (decompiled 0x1400e0f0e) — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:102,1213
- 6 `maindata/benchmark.rda` @0x1450552e0, 0x1400e0f28 -> 0x140052fe0 (decompiled 0x1400e0f35), then 0x140080500 / 0x14007e480; string split on `|` at 0x1400e0f50..0x1400e0fd1 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:103,1214
- Order is assets -> properties -> templates; viewer GamePathTable (GameProfiles.cs) lists assets, templates, properties (different, catalogue order) — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:105,757
- Open: what LoadFileWithHash does with the digest (compare/log) not read; everything after 0x1400e0f35 (enginesettings, ambientsettings, material_sets, prop_sets, camera.xml) read from untraced functions — [UNKNOWN] — src: Old docs/E/ENGINE-BOOT-ORDER.md:1259-1263
- CFileIO_LoadAndHash 0x14009c4b0 hashes file.db as it loads it (0x14009deb0 load, MD5 init 0x144416a40 / update 0x144416a90 / final 0x1444168e0) — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:402,1243-1246

### Old: file.db named sections read by the engine
- 0x14007d2a0 requests named sections; ArchiveMap @0x145050530 id 2 looked up at 0x14007d33b; FileTree @0x145050540 id 3 (0x14007db50 at 0x14007de8f); ArchiveFiles @0x145050550 id 6 (0x14007ded7); LastArchiveFile @0x145050560 field 0x8009 (0x14007dfab); ResidentBuffers @0x145050570 id 7 (0x14007e000) — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:109-117
- 0x14007d2a0 body: 0x140079700(path,0) probe -> 0x1400982f0 reader ctor -> 0x14009c4b0 load+MD5 -> requires >=4 and 0x140099120 footer -> ArchiveMap lookup — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:388-399
- Archive mount loop in 0x14007db50 at 0x14007e3f9..0x14007e437: alloc 0xa8-byte CFileIO node (0x1443d5968), 0x14007d080 ArchiveFiles[index], 0x14007c870 open archive, store in [r15][index] — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:119-136
- 0x14007d080 = [vfs+0x50] + index*0x28 (ArchiveFiles vector, 0x28-byte stride) — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:138,440-445
- Shipped ArchiveFiles list = 38 entries: maindata/data0..data33.rda, de_de0, en_us0, fr_fr0, ru_ru0; parsed at file.db offset 0x1b62cd30; LastArchiveFile (0x8009) = maindata/ru_ru0.rda at 0x1b62d920 — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:140-151
- Boot archive names are stored verbatim in file.db (no `data%d.rda` format); 0x14007c870 -> 0x1400757a0 copies -> 0x14007ee90 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:157
- Separate format-based builder: UTF-16 `maindata/{}{}.rda` at 0x1450c5e18 (file off 0x50c5418); 0x140728380(param, u16 index) rejects index>10, reads 0x40-byte record at [global+0x518+index*0x40] (0x140232b70), formats via 0x140411770, calls 0x140079700(path,0x8000000); only caller 0x140727d80 at 0x140727ec8 (checks index<0xb, table [global+0x524+index*0x40]); 0x140727d80 called from 0x1403f0d58, 0x1407281db, 0x140728499, 0x1407284b8, 0x14249a777 — language/selection wrapper, not boot list; table runtime-populated — [PROVEN (old doc, A); table contents UNKNOWN] — src: Old docs/E/ENGINE-BOOT-ORDER.md:159-165
- 0x14007db50 is direction-polymorphic on byte[obj+0x40]: ==0 write arm (0x140098f20 "FileTree", 0x140084920 fields, 0x140098ec0 WriteEnd, 0x140098f20 "ArchiveFiles", 0x140084980 per 0x28 record); else read arm: HashMap_Find(obj+0x48, FNV1a64(name)) basis 0xcbf29ce484222325 prime 0x100000001b3, 0x14009c350 SelectChunk, 0x140084920 read, 0x140084a20 per record — [PROVEN (old doc, BN Pseudo-C + callee set)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:406-432
- Section id is uint16 at entry+0x30 of name->id hash map at obj+0x48; 0x140098f20 real signature (obj, const char* name), resolves via 0x1400b1cc0(obj+0x48,name), appends (id<<32) — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:425-428
- 0x14007db50 requests FileTree, ArchiveFiles, LastArchiveFile, ResidentBuffers in that order; does not call 0x14007e480 nor 0x14009f700 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:434,438
- PathMap/FileMap are not requested as top-level sections by 0x14007d2a0/0x14007db50 — [NOT FOUND] — src: Old docs/E/ENGINE-BOOT-ORDER.md:859

### Old: file.db container format (BlueByte FileDB v3)
- Stream of 8-byte headers {u32 payloadLength, u16 tag, u16 reserved 0} + payload, next header = align8(8+len); list ends with zero-length tag 0x0000; no child counts stored — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:173-197
- First bytes: len0 tag2 (ArchiveMap), len0 tag3 (FileTree), len0 tag4 (dir "data"), len8 tag0x8000 Name "data" at 0x20, tag1 separator, tag4 "addon01"... — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:185-194
- Footer at 0x231e4100: section table offset 0x231e3ff8, field table offset 0x231e4050, version/count 8, sentinel 0xFFFFFFFD — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:204-214
- 0x140099120 FileDb_ParseFooter reads last 0x18 bytes, accepts sentinel 0xFFFFFFFD and alternate 0xFFFFFFFE; 0x140098f20 FileDb_WriteTag stores (u64)tag<<32 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:216
- Section table: count 6, ids 2,3,6,4,5,7 = ArchiveMap, FileTree, ArchiveFiles, PathMap, FileMap, ResidentBuffers; FileTree body 0x10..0x1b62cd30 (459 MB); ArchiveFiles header 0x1b62cd30; ResidentBuffers header 0x1b62d950; ids 4/5 are schema names reused as dir/child-list markers — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:220-237
- Field table count 11: 0x8001 FileName (UTF-16), 0x8002 ArchiveFileIndex u32, 0x8003 Flags u32, 0x8004 Position u64, 0x8005 CompressedSize u64, 0x8006 UncompressedSize u64, 0x8007 ModificationTime u64 Unix s, 0x8008 ResidentBufferIndex u32, 0x8009 LastArchiveFile UTF-16, 0x800A Size u32, 0x800B Buffer raw; 0x8000 Name is structural, not in table — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:241-264
- Tag counts from whole-file walk: 0x0000 1,106,447; 0x0001 1,068,118; 0x0004 19,164; 0x0005 19,164; 0x8000 1,068,155; 0x8001 1,048,916; 0x8002 1,043,532; 0x8003 612,822; 0x8004 442,032; 0x8005/0x8006 442,035; 0x8007 441,372; 0x8008 3,412; 0x8009/0x800A/0x800B 1 each — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:270-291
- Grammar: directory := tag4 Name tag1 tag5 {entry} tag0; file entry := Name tag1 FileName [ArchiveFileIndex][Flags][Position][CompressedSize][UncompressedSize][ModificationTime][ResidentBufferIndex] tag0 — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:295-302
- PathMap node carries two anonymous 0x8000 attributes (do not rebuild path by concatenation); 17,093 of 1,048,916 records wrapped in a FileMap node; FileName is authoritative — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:304,1068-1073
- Example leaf at 0x94680: english.txt / data/blacklists/english.txt, ArchiveFileIndex 16, Position 568314216, sizes 2746, mtime 1612286036 — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:308-318
- 1,048,916 file entries, all distinct FileName, zero duplicate paths — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:321
- Stats: Flags=8 tombstones 606,849; Flags=4 resident 5,278; Flags=1 695; no Flags 436,094; no ArchiveFileIndex 5,384 (=data0); live records 442,067 — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:325-339
- Omission rules: absent ArchiveFileIndex = 0 (data0.rda; no record stores 0); absent ResidentBufferIndex = buffer 0; all record attrs written only when non-zero (AnnoRDA FileSystemWriter) — [PROVEN (old doc, B + external writer)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:341,1060,1152-1155
- Flags bit3 (0x8) = deleted/tombstone, proven by 0x140080500: `~(byte)(*(uint*)(entry+0x28)>>3)&1`; example data/addon01/config/game/asset/balancing/balancing.xml ArchiveFileIndex 13 Flags 8 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:343-353
- Flags bit2 (0x4) = memory-resident; residency must be read from Flags&4; 3,412 carry ResidentBufferIndex, other 1,866 are .cfg in buffer 0 — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:341,1181-1185
- Flags & 1 = zlib (file rules doc) — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-FILE-RULES.md:19
- ResidentBuffers at 0x1b62d950: 4 bodies: 0x1b62d970 41,817,526 B `<Config>` ; 0x1de0ef50 52,332,121 B binary (02 00 01 80); 0x20ff75d8 18,036,182 B `<Info><BoundingBox>`; 0x2212abd8 17,535,987 B `<DummyRoot>` — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:363-376
- ResidentBufferIndex -> path mapping call site not traced — [NOT FOUND] — src: Old docs/E/ENGINE-BOOT-ORDER.md:378,861
- Reads via resident: .cfg -> resident 0, .ifo -> resident 2 (e.g. 3rd_party_01.cfg size 5,801; .ifo 1,405) — [PROVEN (old doc, B, editor read)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:1132-1133
- Published format: V1 (to GU12) u16 id, 7-bit lengths unpadded, footer int32 tag offset; V2/V3: footer -32 zero, -24 {u32 0,u32 nodeCount}, -16 tag offset, -12 attr offset, -8 magic; V2 magic 08 00 00 00 FE FF FF FF, V3 08 00 00 00 FD FF FF FF; id<=0 closes, >=0x8000 attribute padded to 8; dictionary u32 count, u16 ids, NUL names padded to 8 — [INFERRED (external spec, verified against file)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:956-983
- Verified on install: size 589,185,296, v3, nodeCount 6,650,774 (root counted), walk 6,650,773 nodes, 1,106,453 tags / 5,544,320 attributes / 1,106,454 terminators; "7,757,227 records" earlier figure = nodes+terminators (wrong) — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:989-1021
- Example record assets.xml: ArchiveFileIndex 33, Position 306648, size 289,292,488, mtime 1731330697 — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:1049-1055
- 442,067 live = 441,372 flat RDA-directory entries + 695 nested `*.a7m|gamedata.data`/`|rd3d.data` records not listed in RDA directories — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:1122-1124
- AnnoRDA library tag ids (Position=0x8003...) are wrong for this game; AnnoRDA implements v1 only; bind by name — [PROVEN (old doc, B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:1164-1177
- file.db is same container family as gamedata.data, rd3d.data, export.bin, .tmc, .ctt, .fc **[Job 186, confirmed for export.bin only 2026-12-29: FileDB dialect A; other kinds not checked here; see "Job 186".]** — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:938-941

### Old: checksum.db
- checksum.db = md5(hex(md5(file.db)) + "\r\n" + salt); salt ASCII "\r\n5443083368c9be33b50e3fdb3a8fa287" at exe file offset 0x5054758 next to wide `checksum.db` (0x50547DA) and `file.db` (0x505480A); checksum.db content 5c95022cd1c0dc28055f03187bc14774; md5(file.db)=4e72cc883480ea26b719089537dd6981 — [PROVEN (old doc, B + recomputation)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:758,857,1114-1119,1146-1151
- Engine comparison code in LoadFileWithHash not located — [NOT FOUND] — src: Old docs/E/ENGINE-BOOT-ORDER.md:857,1259

### Old: RDA directory parse and path trie
- 0x14007e480 parses RDA directory: header via 0x140076d80, block chain 0x140076ea0/0x140076f80, 0x230-byte entries; stores at 0x14007e7de..0x14007e821; calls PathTrie_Insert 0x14009f700 at 0x14007e862 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:449-471
- Resolved in-memory entry 0x38 B: +0x00 u32 ArchiveFileIndex, +0x08 u64 Position (base + entry offset), +0x10 CompressedSize, +0x18 UncompressedSize, +0x20 ModificationTime, +0x28 u32 Flags, +0x2c u32 nested archive index, +0x30 CArchive* — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:475-485
- RDA 0x230 entry: path +0x000 (520 B UTF-16), Position +0x208, CompressedSize +0x210, UncompressedSize +0x218, ModificationTime +0x220; shipped archives uncompressed (+0x210==+0x218 on data0/data1 57,294 entries) — [PROVEN (old doc, A/B)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:487
- 0x14009f700 insert is unconditional overwrite of 7 qwords at map slot (0x1400a0db0(param+0x18)) — last-insert-wins; lowercases 0x41..0x5a +0x20 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:493-506
- 0x14009fb60 lookup: lowercases, splits on `/` (UTF-16 at 0x145050418), walks trie at param+8, returns node+8 or 0 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:506
- 0x14009f700 callers: only 0x14007e862 plus self-recursion 0x14009f98b, 0x14009f9dc — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:552
- Trie lookup 0x14009fb60 callers: 0x14008067a, 0x140080b74, 0x140080e9e, 0x140081230 (in 0x140080f30), 0x14401bc07; trie at obj+0x28 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:612-614
- 0x14007e480 callers: 0x1400e10a6 (boot, global VFS, benchmark.rda), 0x14007f6ad (temp in 0x14007f5f0), 0x14007fb5b (temp in 0x14007f870), 0x14007ea7b (recursion); exhaustive incl. E9 and pointer scans — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:615,792
- How the 38 dataN.rda entries reach global trie vfs+0x28 is NOT traced (narrowed, still open); RVA-pointer hypothesis falsified (hits are .pdata Begin fields); remaining candidates: computed indirect call or insert inside obfuscated .text1 — [NOT FOUND] — src: Old docs/E/ENGINE-BOOT-ORDER.md:622-625,781-810
- Mount loop virtual route: 0x14007c870 -> CFileIO vtable 0x145050238 slot 0x40 = 0x1400757a0 -> 0x14007ee90 stream open (CreateFileW-shaped 0xc0000000,1,0,2,0x8000080); neither calls 0x14007e480 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:793-797
- CFileIO vtable 0x145050238: +0x18 read 0x140074c90, +0x20 seek 0x140075550, +0x30 length 0x140075720, +0x40 open 0x1400757a0, +0x48 close 0x140075b10 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:875
- 0x14007f5f0 is open-by-path: hit -> *out=entry[0x18]; miss -> split path, temporary CArchive (0x14007c8d0, 608 B), 0x14007e480(&tmp,outer), recurse 0x14007f5f0(&tmp,inner), destroy (0x14007ce60) — nested archive support — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:617-620,781
- Nested-archive separator is `|` (U+007C): 0x140092650(path,&outer,&inner,1) scans first pipe at 0x14009269a `cmp word ptr [r10],0x7c`; e.g. `maindata/data0.rda|inner/path` — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:627-633

### Old: Path resolution and priority
- 0x140080910 VFS_Stat: trie lookup at vfs+0x28 -> ArchiveFiles[entry[0]], out Position (+0x08), UncompressedSize (+0x18), Flags (+0x28); no archive scan — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:517-527
- 0x140080e20 VFS_Size returns UncompressedSize, falls back to filesystem size — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:527,667
- Shipped FileTree points duplicates at highest dataN: blacklists/english.txt copies in data4/10/14/16 -> index 16; enginesettings/default.xml copies data0/11/19 -> index 19, Position 3,800 — [PROVEN (old doc, B+C)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:533-543
- Priority rule: ArchiveFiles vector order + last-insert-wins; no comparator; no separate priority table — [PROVEN (old doc, A); comparator NOT FOUND] — src: Old docs/E/ENGINE-BOOT-ORDER.md:549-557,737-739,865

### Old: VFS_Open and mod overlay
- VFS singleton 0x1462bc1b8 (load at 0x140080763; .rdata+0x4671b8 BSS) — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:596,853
- VFS_Open 0x140080740 (378 B): gate 0x1400822d0(vfs,path) -> if byte vfs+0x252 overlay 0x1400a9dc0(&vfs+0x198, wstring) at 0x14008080f -> archive 0x14007f5f0(vfs,path,out) at 0x140080876 -> if byte vfs+0xc8 return (fs fallback disabled) -> 0x1400808c0 _stat64i32 fallback at 0x140080892 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:580-604
- Overlay-first in all resolvers: VFS_Exists 0x140080500 uses 0x1400a9b20(vfs+0x198); VFS_Stat 0x1400aa0c0(vfs+0x198); VFS_Size same — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:656-659
- 0x1400808c0 signature bool(void* vfs unused, const std::string& path, int64_t* outSize); _stat64i32 via thunk 0x1443f9bf8 -> CRT 0x1443f8fb0 (statically linked); st_size movsxd 32-bit (wraps >=4 GiB); BN shows `sub rsp,0x30` but bytes are 0x50 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:663-688
- BN Pseudo-C loses rsi base in 0x140080740 (prints nullptr / absolute offsets); use disassembly for global-dependent calls — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:638-652
- ModManager strings: source path ModManager.cpp (file off 0x509b050), "Loading mod {} / {}: {}..." 0x509b108, mods1/mods 0x509b118/0x509b11c, build-machine mods path 0x54d9298, "{}: modinfo.json: {}" 0x5050cc0, modinfo fields ModID/CreatorName/DeprecateIds/ModDependencies/LoadAfterIds/ModName/English/IncompatibleIds/Category/English 0x5050d38..0x5050dd8 — [PROVEN (old doc, B strings)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:567-574
- Mod-to-mod sort function not traced — [NOT FOUND] — src: Old docs/E/ENGINE-BOOT-ORDER.md:690,863 **(PROVEN 2026-12-29 — Job 153:** mod-to-mod sort traced: `0x140171ac0` graph, `0x140172900` DeprecateIds, `0x140172160`/`0x140171280` topo order normal then late ("*" in LoadAfterIds), lexical std::map ready tie-break; see Job 153 below.)**

### Old: RDA header and block chain
- 0x140076d80 Rda_ReadHeader reads 0x318=792 bytes, compares with "Resource File V2.2" (0x145050360); HeaderSize 792, FirstBlockOffsetPosition 784 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:698-709
- 0x140076ea0 Rda_NextBlock: reads 32-byte block header; reader fields +0x3c0 flags, +0x3c4 entry count, +0x3c8 compressed size, +0x3cc uncompressed size, +0x3d0/+0x3d8 next block offset — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:713-732
- 0x140076f80 Rda_LoadBlock loads/decompresses one block, exposes 0x230 records — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:734
- Older extractor note: RDA header at +0x310, XOR key 0x71c71c71 — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-LIGHTING.md:421-423

### Old: Viewer loader vs engine
- Viewer: GameFileDatabase.Open -> GameFileChecksum.Verify -> RdaFileSystem.FromFileDatabase -> GameArchiveFiles.Build; fallback directory scan regex `^data(?<order>\d+)\.rda$` excludes locale archives; lookup sorted array OrdinalIgnoreCase vs engine trie; no mod overlay in viewer — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-BOOT-ORDER.md:747-771,1102-1108
- Old mapping editor->engine: GameBootSequence.Run = 0x1400e0db0; CArchive_Mount 0x14007f5f0 -> RdaFileSystem.FromFileDatabase; CFileIO_OpenNode/VFS_Open 0x14007c870 -> RdaFileSystemReader — note: 0x14007f5f0 is open-by-path (not mount) per §6.0, contradiction in old doc naming — [LEAD (old doc, unconfirmed); contradiction recorded] — src: Old docs/E/ENGINE-BOOT-ORDER.md:1277-1287,617

### Old: File classes and path rules (ENGINE-FILE-RULES)
- Resolution rule: virtual path -> file.db record -> archive at Position, CompressedSize -> zlib if Flags&1, resident if Flags&4 — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-FILE-RULES.md:15-20
- File class counts: assets 8 xml (515 MB); ambient local 89, global 27; material_sets 19; prop_sets 1 (62 KB); engine config 140; island .a7m pool 127 / DLC 152; .cfg 3,360; .prp 1,525; .rdm 10,104; .bfg 3,315; .ifo 4,366; .tmc 26,339; .ctt 52,547; .rdp 307; .dds 160,374; shaders 57,000; sound 71,259 — [PROVEN (old doc, file.db count)] — src: Old docs/E/ENGINE-FILE-RULES.md:29-54
- Field->path: ambient local by island ambient name -> ambientsettings/local/<name>.xml (301/301 resolved); material set by name -> material_sets/<name>.xml; prop_sets.xml single; camera fixed data/config/game/camera.xml boot literal file off 0x50E0330; island bundle data/sessions/islands/pool/<region>/<island>/<island>.a7m containing gamedata.data, rd3d.data; sound banks data/sound/generatedsoundbanks/windows/<lang>/*.bnk (59 banks, 70,997 .wem) — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-FILE-RULES.md:58-68
- Material-set trap: 19 files, mostly developer leftovers (terra_01, south_america_01, colony02_01, arctic_01_test real; rest test sets); take name from island/session data — [PROVEN (old doc, file list)] — src: Old docs/E/ENGINE-FILE-RULES.md:72-87
- Engine-side order of material set/prop set/camera reads still being traced — [UNKNOWN] — src: Old docs/E/ENGINE-FILE-RULES.md:97
- Failure assets in file.db: data/graphics/effects/failure/ failure_config.bfg/.cfg/.ifo, failure_mesh.rdm, failure_texture_0..4.dds, test_data_* equivalents — [PROVEN (old doc, file.db)] — src: Old docs/E/ENGINE-DEBUGGING.md:71-81

### Old: .cfg ShaderID, DECAL node, .rdp format (src ENGINE-PUBLIC-CROSSCHECK.md)
- .cfg population: 7,927 .cfg read, 0 failures, 6,850 with <ShaderID>, 13 distinct ids, 156,481,998 decoded bytes (= .cfg total in FORMAT-INVENTORY.md); histogram research/anno1800/old-docs/engine/engine-cfg-shaderid.tsv — [PROVEN (old: full game-data scan)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:161
- ShaderID 2: 165 occurrences in 163 files: glass buildings (cGlassReflectivity 0.653 markethall / 0.800 pedestriancrossing) and Terrain-Baked decals (cDiffuseOpacity 0.3 in sampled files, HEIGHT_MAP_ENABLED, NORMAL_ENABLED, ARCTIC_SHADING_ENABLED, ICE_SNOW_ENABLED) — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:164
- DECAL nodes (2,570 files with <Decals>, 3,573 nodes): Terrain 3,497 all ShaderID 1 drawn via decal_pbr.fx; Terrain-Baked 67 all ShaderID 2 baked via vsBakeDecal/psBakeDecal; Vehicle 7 id 1; Projected 2 id 1. Contradiction: Terrain-Baked cDiffuseOpacity stated 0.3 (sample) and 0 ("cDiffuseOpacity 0 + normal map only bakes the normal") — record both — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:176
- ShaderID 4: 16 files (river mine pump, tunnel, digging hole); ShaderID 5: 474 files (schooners, irrigation channels, effects); both P4h position-only cutouts (addon names MineCutout/Cutout) — [PROVEN (vertex format)] / names [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:187
- Viewer vs addon model_shaders_by_id: 0 Cloth/Cloth; 1 Model vs Decal (addon confirmed: 3,463/3,503 id-1 materials P3f_N3f_G3f_T2f_T1f_T1f_T1f, matches decal_pbr.fx input); 2 Glass; 4 -/MineCutout; 5 -/Cutout; 6 TextureAtlas vs Destruct (viewer confirmed: airship.cfg TEXTURE_ATLAS_ENABLED=1); 7 Water/Liquid; 8 Model/Default (5,627 files); 9 Flipbook viewer-only; 14,16,17 Interface viewer-only; 18 LowPoly/Mockup — [PROVEN (game data) where counted] / names [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:199
- (ShaderID, VertexFormat) cross-tab of 27,588 material blocks (36 pairs, research/anno1800/old-docs/engine/engine-cfg-shaderid-vertexformat.tsv): 0 P3f_N3b,T2f 1,258/1,263; 1 P3f_N3f_G3f_T2f_T1f_T1f_T1f 3,463/3,503; 2 packed 86 + unpacked P3f_... 67 (165); 4 P4h 15/16; 5 P4h 472/575; 6 P4h_N4b_G4b_B4b_T2h 602/619; 8 P4h_N4b_G4b_B4b_T2h (+_I4b) 13,957 + 6,461 => family must key on the pair — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:213
- Community guide labels ShaderID 0 cloth (guides/clothes.md:91) and 8 model (guides/rdm_animations.md:340) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:162
- .cfg top-level containers (addon S8): Models, Clothes, Files, PropContainers, Particles, Lights, Decals, Sequences; DECAL node fields ConfigType DECAL, Type, DetailTemplateFileName (.prp), OnStreets, FadeDuration, HasDetails, DetailMeshEmpty, TexCoords.x/y/z/w (UV rect), DetailAlphaRef, DetailDensity, DetailColorKey, DetailColorTolerance, DetailScaleRange; plane size Extents.x/y/z placed by Transformer/Config[ORIENTATION_TRANSFORM] Position/Rotation; Detail* suggests procedural detail scatter (unproven) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:367
- Addon id 1 "Decal" may mean model-decal material (prop_decal), not DECAL ConfigType — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:421
- .rdp particles: 307 files, 54.7 MB, first bytes <FrameCount>141</><FrameTime>33.333332</><Looped>1</>; FileDBReader rdp.xml + guide: P_Starts/P_Ends UInt16, P_Materials Byte, TotalTickCount, T_Positions Int16 -32767..32767 -> -1..1 x Extents (relative to <Center>), T_Rotations Byte 0..255 -> 0..360°, T_Scales Byte 0..255 -> 0..1 x MaxScale, T_Colors Byte BGRA (ColorARGB in tool XML is reorder); ticks = Σ(P_Ends-P_Starts) % FrameCount + 1; not read by viewer; community-only until tested on all 307 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:245
- O5 particle GPU buffers ParticlePerConfigData (max 128 types), ParticlePerConfig, ParticlePerDrawCall (512 systems); textures ParticleBornTex, ParticleColor/Position/Rotation/ScaleTex, ParticleMovieTex — [SUSPECT (capture)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:87
- model_vertex_anim.fx ships in 1800; S3 two-animation-texture technique is Anno 117, not proof for 1800 — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-PUBLIC-CROSSCHECK.md:118

### Old: .rdm reader/writer
- Magic 52 44 4D 01 appears only at 0x1442883c1 (writer) and coincidental 0x0f4ecef1; orphan RTTI .?AVRDM (0x14603cbe0), .?AVBRDM (0x1462783c0) unreferenced — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-STREAMING.md:374-381
- Writer FUN_144288360: magic 0x14d4452, +0x04=0x14, +0x08=0, +0x0C=4, +0x10 first payload 0x1C, +0x14 count, +0x18 stride 0x34, endianness switch by version byte; blocks stride 0x34, 0x48, 0x5c; calls FUN_144283fd0(payload,count,&DAT_145f2e940,1,version) — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-STREAMING.md:385-409
- Reader FUN_144287560 ParseRdm: size>=0x14; swap FUN_144283da0(&hdr,&DAT_145f2e1a0,ver,1); per-byte R,D,M; +0x04==0x14; +0x08==0; +0x0C==4 (meaning UNKNOWN); first offset >=9; root copy capped 0x34; count at payload-8, stride at payload-4; root+0x00 capped 0x48; bounds-checked — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-STREAMING.md:413-454,644-646
- Root fields: +0x00 -> FUN_144283ab0(obj+0x20); +0x04 FUN_144288e80 (meta); +0x08 FUN_144288f40 (blobToMat); +0x0C 0x38-B -> obj+0x90; +0x10 0x40-B -> obj+0xa8; +0x14 0x38-B -> obj+0xc0; +0x18 0x160-B -> obj+0xd8; skin/metaAnim mapping unknown — [LEAD]/[UNKNOWN] — src: Old docs/E/ENGINE-STREAMING.md:459-470,647-650
- Entry FUN_144287460 copies buffer (FUN_14428a6e0), calls reader; 8 callers incl rd3d::CGhostObject::Init and 0x141cd8a30 — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-STREAMING.md:472-474
- Version byte 0 -> byte-swapped (0x144287560 decomp line 5573) — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-STREAMING.md:598-601
- Prop mesh loader 0x141cd8a30: FUN_14009deb0 read, parse, bounds FUN_14239bd60, extents * param_3+0x1c/+0x20/+0x24; skip when product < 0.7 (0x141cd8bc3 MOVSS [0x14550d794]=0x3F333333; COMISS; JA 0x141cd8c26); CLowPolyData::Add 0x141cd9050 per meshInfo — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-STREAMING.md:478-510
### Old: .prp / .brp
- 0x141e91ed0 queues .prp (type 0) then rewrites L".prp"->L".brp" (DAT_1451127f0; neighbour L".ifo") and queues type 1, both priority 0x60; helper 0x141e919c0 appends .brp — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-STREAMING.md:518-547
- Dispatch 0x141e913d0 on job+0x50: 0 -> FUN_141f04220 + FUN_141e37950(this+0xc8); 1 -> FUN_141f044d0(job+0x58); >1 -> FUN_141f06560(...,type-2,...); .prp parsed by FUN_141f05280 (MeshFileName, VertexFormat, Colors, Materials) — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-STREAMING.md:531-543
- .brp internals not decoded — [UNKNOWN] — src: Old docs/E/ENGINE-STREAMING.md:651-652
- rd3d::OptimizeProps 0x141df4470 merges by mesh ptr +0x38 (equality FUN_141f07120) and material id +0x78; >=2 -> FUN_141df3d90 representative, FUN_141cbe7f0 merge — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-STREAMING.md:551-567
- No material binding found in draw; CLowPolyData::Add 5,970 B not read in full — [UNKNOWN] — src: Old docs/E/ENGINE-STREAMING.md:653-656

### Old: .cfg object configs population (CFG-AUDIT)
- 7,927 .cfg files / 156,481,998 B in retail maindata; all parse with viewer reader (ObjectConfig.Read over PropNode.Parse), 0 failures; 7,221 carry drawable node (MODEL/PROP/FILE), 668 only non-drawable ConfigType; 38 are single MAIN node with bounding box only (extent 0.5) e.g. data/graphics/emptydummy/emptydummy.cfg, irrigation_channel_empty_01.cfg family — [PROVEN (game data census via viewer reader)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CFG-AUDIT.md:8-20
- 24 distinct ConfigTypes, 396 distinct tag names, 4,135,054 tag occurrences — [PROVEN (census)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CFG-AUDIT.md:21-23
- Occurrences per ConfigType (total/read/structure/other): MATERIAL 1,236,631/377,821/145,410/713,400; PROP 731,542/574,783/104,506/52,253; SEQUENCE 536,846/0/55,534/481,312; ORIENTATION_TRANSFORM 452,419/370,161/82,258/0; MODEL 221,045/39,203/78,752/103,090; ANIMATION 186,000/0/74,400/111,600; MAIN 174,390/0/37,324/137,066; PARTICLE 129,929/0/17,538/112,391; DECAL 108,704/0/12,873/95,831; FILE 76,498/12,943/38,325/25,230; PROPCONTAINER 69,839/0/32,683/37,156; COLOR_TRANSFORM 61,818/15,811/12,425/33,582; LIGHT 58,164/0/5,746/52,418; VISIBILITY_TRANSFORM 21,545; ANIMATION_TRANSFORM 18,577; CLOTH 15,803; (root) 7,927; BONELINK_TRANSFORM 7,458; DAYNIGHT_TRANSFORM 7,194; DAMAGE_TRANSFORM 4,263; DISTANCESCALE_TRANSFORM 3,360; COLLISION 2,487; UNEVENTERRAIN_TRANSFORM 1,668; OBJECTLINK_TRANSFORM 904; BILLBOARD 43 — [PROVEN (census)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CFG-AUDIT.md:42-74
- Viewer reads (not engine-proven consumers): MAIN ConfigType; MODEL FileName, Materials/Material, Transformer; MATERIAL cModelDiffTex, DIFFUSE_ENABLED, cModelNormalTex, cModelMetallicTex, NORMAL_ENABLED, METALLIC_TEX_ENABLED, cDiffuseColor.r/g/b, cAlphaRef, CUT_OUT_WATER, CUT_OUT_TERRAIN, ALPHA_BLEND_ENABLED, cGlossinessFactor, GLOW_ENABLED, cEmissiveColor.r/g/b, Name; PROP FileName, Position/Rotation/Scale; FILE FileName, Transformer; ORIENTATION_TRANSFORM Position/Rotation/Scale; COLOR_TRANSFORM StartInvisible, ApplyAlways, State/Color.a; CLOTH counted only — engine reader for each tag NOT traced — [LEAD (viewer) / UNKNOWN engine consumer] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CFG-AUDIT.md:25-40
- MATERIAL tags not consumed (occurrences): ShaderID 27,591; VertexFormat 27,591; NumBonesPerVertex 27,591; TerrainAdaption 27,046; ADJUST_TO_TERRAIN_HEIGHT 26,921; VERTEX_COLORED_TERRAIN_ADAPTION 25,762; ABSOLUTE_TERRAIN_ADAPTION 24,833; cUseTerrainTinting 24,736; cUseLocalEnvironmentBox 24,494; cEnvironmentBoundingBox.x/y/z/w 24,494; DYE_MASK_ENABLED 22,006; DisableReviveDistance 21,316; cTexScrollSpeed 20,748; NIGHT_GLOW_ENABLED 20,736; SEPARATE_AO_TEXTURE 20,734; cSeparateAOTex 20,646; HEIGHT_MAP_ENABLED 20,031; WATER_CUTOUT_ENABLED 20,016; cParallaxScale 19,964; SELF_SHADOWING_ENABLED 19,964; PARALLAX_MAPPING_ENABLED 19,889; WIND_RIPPLES_ENABLED/cWindRippleTiling/Speed/NormalIntensity/MeshIntensity 15,603; cHeightMap 13,702; cWindRippleTex 10,254; cOpacity 5,381; cNightGlowMap 1,942; LINEAR_SHADOW_INTERPOLATION_ENABLED, cModelShadowBias, EXCLUDE_FROM_SSR_ENABLED, LATE_PRE_DEPTH, cDynamicEnvironment 1,313; cMetallic, cAmbientOcclusion 1,301; cSpecularColor.rgb, LOGO_ATLAS_ENABLED, RimEffect, cRimColor.rgb, cRimIntensity, Ripples, RIPPLES_ENABLED, cRippleTiling, cRippleNormalIntensity 1,258; cClothDiffuseTex 1,250; cRippleSpeed 1,233; Atlas, INVERSE_LOGO_COLORING 1,206; cClothNormalTex 1,186; SCAO_ENABLED 861; SPEC_OCCLUSION_TEX_ENABLED, SPEC_OCCLUSION_USE_2ND_UV 796; cUseTerrainGrit 700; cClothRippleTex 652; TEXTURE_ATLAS_ENABLED 609; cAdjustToTerrainHeight 574; cClothDyeMask 464; cMetallicLowPoly 449; cGlow 446; cModelSpecOcclusionTex 433; cDyeMask 313; water-model keys (cFlowNormalIntensity, cWaterTexScale, cWaterDistortion, cWaterDepthFade, cWaterDepth, cWaterFoam, VERTEX_COLOR_FOAM, FLOW_MAP_ENABLED, cFlowSpeed, DETAIL_MAP_ENABLED) 217; cWaterDetailTex, cWaterDetailNormTex 215; cBaseReflectivity, FlowMap, OceanWaveTexture, USE_SMALL_WAVE_TEXTURE, cSmallWaveTexScale, DetailMap 212; cWaterFlowTex 192; cGlassReflectivity 85; cDiffuseOpacity, cHeightFactor 67; Arctic, ARCTIC_SHADING_ENABLED, ICE_SNOW_ENABLED, cIcyness, cSnowness 43; ATLAS_ENABLED, cPerpendicularFade 10; Damage, DAMAGE_IMPACTION_EFFECT, CLOUDS_ENABLED 6; planet-water keys (General, cDiffuseTex, PLANET_WATER_NORMAL_ENABLED, cNormalTex, cShallowFade, Reflection, ATMOSPHERE_REFLECTION_ENABLED, cHorizonColor.rgb, cZenithColor.rgb, cPlanetCloudTex, cCloudTexScale, cCloudSpeed, cCloudReflectParallax, SunSpecular, MANUAL_SUN_SPEC_ENABLED, cSunSpecAzimuthAngle/PolarAngle, Foam, FOAM_ENABLED, cFoamMaskTex, cFoamTileTex, cFoamTiling, cFoamDistortIntensity/Speed, Waves, WAVE_NOISE_TEX_ENABLED, cWaveNoiseTex, WAVE_TEXTURE_USES_2ND_UVS, cWaveAngle/Stretch/Speed, WaveScales, cWaveTotalScale, cWaveScaleA/B/C, WaveHeights, cWaveTotalHeight, cWaveHeightA/B/C) 5; cDiffuseColorLowPoly.rgb, cGlossinessLowPoly, cGlowLowPoly 3; cNumFrames, cFrameDuration, FRAME_BLEND_MODE, cBlendDuration, cTexScrollSpeed.x/y 2; planet keys (cTintColor.rgb, cGlassDistortion, Planet, PLANET_ENABLED, cTexCoordScale/Ratio, cPlanetTintColor.rgb, cNightGlowIntensity, cPlanetDayDiffTex, cPlanetNightDiffTex, cPlanetNormalGloss, cPlanetHeight, PARALLAX_ENABLED, cPlanetDistance, cParallaxStrength, Clouds, cCloudsHeight, cCloudHeightTex, cCloudAnimationSpeed, cCloudTintColor.rgb, cCloudMovementSpeed, cCloudLightingDepth/Falloff, cMaxCloudLightingPuffyness, cCloudLightingPuffynessFalloff, cCloudLightingIntensity) 1 — engine consumers not traced — [PROVEN (presence) / UNKNOWN consumer] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CFG-AUDIT.md:78-271
- MAIN tags (7,927 each): RenderPropertyFlags, Center.xyz, Extent.xyz, Radius, Mass, Drag, MeshCenter.xyz, MeshExtent.xyz, MeshRadius; SimplygonFlags 1,656; AdditionalData 651 — [PROVEN (census)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CFG-AUDIT.md:273-295
- Unconsumed by family: SEQUENCE 481,312; ANIMATION 111,600; PARTICLE 112,391; DECAL 95,831; LIGHT 52,418; CLOTH 10,887; VISIBILITY 12,927; DAYNIGHT 4,796; ANIMATION_TRANSFORM 15,719; BONELINK 4,972; DAMAGE 3,045; DISTANCESCALE 2,400; OBJECTLINK 452; UNEVENTERRAIN 834; COLLISION 1,431; BILLBOARD 25; PROPCONTAINER 37,156 (variation selection) — [PROVEN (census)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CFG-AUDIT.md:297-317
- Tool: IslandViewer --cfg-audit -> cfg-files.csv, cfg-tags.tsv, cfg-tags-by-type.tsv, cfg-configtypes.tsv — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/CFG-AUDIT.md:367-374

### Old: .a7m (RDA 2.2) container
- Header 0x318 bytes; u64 first-block offset at +0x310; only magic and that offset consumed (0x140076d95/6d9c/6da5, 0x140076e5b) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:273
- Block 0x20 bytes: u32 flags, u32 entryCount, u64 storedSize, u64 uncompSize, u64 next (0x140076ee2) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:274
- Payload stored before its header at blockOffset − storedSize; zlib when flags&1; inflates to entryCount × 0x230 (0x140076ffb) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:275
- Entry 0x230 bytes: name wchar_t[260] +0, offset u64 +0x208, compSize +0x210, uncompSize +0x218 (0x14007e6bf) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:276
- Fetch: VFS_Stat 0x140080910 -> PathTrie_Find 0x14009fb60 (names lower-cased) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:277
- zlib member must begin `78 01` (0x140093859/385f); drops 2 header + 4 Adler bytes (0x140093865) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:278
- Positive control: colony03_d_02.a7m block @0x21a3 -> payload @0x2179 (42 B) -> 560 B -> gamedata.data offset 0x318; tools/rda_entry.py reads 51,889 entries from data10.rda, 66,422 from data22.rda — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:280
### Old: .ctt height page file
- Layout: 4-byte magic `_CTT` (5F 43 54 54) + u32 LE uncompressed size + zlib (header 78 01, level 1) FileDB v1 document; no checksum/trailer; all 63 pages of example island: 374,861 B declared == actual; earlier brief's `5F 42 54 54` magic is wrong — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PAGES.md:31
- Engine: `_CTT` check 0x141dcf963, u32 0x141dcf96b, inflate 0x141dcf99e; FileDBReader fails on unwrapped file ("bytesize was larger than bytes left to read") — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:342
- Document: root HeightMap; tags HeightMap, Downsampled, Deltas, Data (None implicit id 1); attributes width, height, map, ScaleFactor, QuantBits; Downsampled 66x66 UInt16; Deltas 3 x None{Data{528²/264²/132² bytes}, ScaleFactor, QuantBits}; tag-dict offset 374,764 — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PAGES.md:57
- Folder named `normalmaps` but document root is HeightMap — [MEASURED, naming only] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PAGES.md:217
- Size 374,861 B constant explained by 66²·2 + 528² + 264² + 132² + FileDB tags — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PAGES.md:212
### Old: .tmc mesh page file
- No container: stored bytes are the FileDB v1 document directly (all start `02 00`, root Meshes; tags Meshes, map, GroundObjects; attrs width, height, Vertices, Indices, UsedMaterialBits); Meshes{width 32, height 32, map 1024 None chunks{Indices, Vertices, UsedMaterialBits, GroundObjects}}; tag-dict offset 21,528 on first page — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PAGES.md:84
- Example sizes: meshes/2/0x0.tmc 488,864 B / 244,432 Int16 vertex values (=30,554 verts) and 289,794 B / 144,897 index values; meshes/0/0x0.tmc empty grid; per-level byte totals in run output — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PAGES.md:111
### Old: FileDB version detection, grammar, direction
- Version: last 8 bytes `08 00 00 00 FE FF FF FF` = v2, `08 00 00 00 FD FF FF FF` = v3, else v1; v1 last 4 bytes = tag-dictionary offset — [LEAD (from AnnoMods.BBDom VersionDetector, third-party)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PAGES.md:131
- Node grammar v1: uint16 id, terminator uint16 0, attribute id ≥0x8000 + 7-bit length + bytes; v2/3: int32 size + int32 id, 8 zero bytes terminator, content padded to 8; tag ids 1..0x7FFF, 0 closes — [LEAD (third-party parser)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PAGES.md:142
- FileDB direction byte at doc+0x40: int accessor 0x1400997c0 `CMP byte [RCX+0x40],0` / JZ 0x14009982c; !=0 LOAD (MOV EDI,[RAX+0x8]), ==0 STORE (CALL 0x140098e50) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:286
- Setter of doc+0x40: LOAD sites FileDb_ParseFooter 0x140099120 (1400991f2, 140099314), copy-ctor FUN_1400983e0 (1400984ac), boot 1400e0e76; STORE sites FUN_14009d090 (14009d2e7), FUN_141ddcf40 (141ddd525); ctor body 0x1400982f0 never writes it — [PROVEN per §6] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:367
- Contradiction: §2 of the same doc says the setter of doc+0x40 is UNKNOWN — [record both] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:297
- Tolerant pseudo-XML tokeniser for .cfg/.prp tests only the first byte of a close tag (FUN_14008c860) — [LEAD (old doc citation)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/OBJECT-CONFIG.md:224
### Old: .prp prop descriptor
- Grammar: `<Name>value` with every element closed by bare `</>`; no attributes, no self-closing, no XML declaration; UTF-8, CRLF; lists via repeated children (`Materials/Material`, `Colors/Count`+`Color<i>.r/g/b`) — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:78
- Engine reader FUN_141f05280: VertexFormat std::string -> +0x238; MeshFileName -> +0x48; AlwaysVisible bit0 of +0x21; Indestructible bit1 of +0x21; Colors: Count -> +0x260, Color%d.r/g/b -> *(+0x258)+i*0x10+0/4/8 (16-byte stride); materials vector +0x68..+0x70 each via FUN_141ec99b0; Type int at +0x18, name table PTR_DAT_1451f17f0 9 entries — [PROVEN field mapping; direction predicate param_2+0x91 INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:160
- Material keys read by name in FUN_141ca9ff0 via FUN_141ecca20 ("DIFFUSE_ENABLED", "cOpacity", "HEIGHT_MAP_ENABLED", "USE_DISPLACEMENT_MAPPING", "ALPHA_BLEND_ENABLED", …) stored at fixed offsets — [LEAD (offsets not listed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:182
- Element census over 98 .prp: Type Plant 42/SimplePBR 31/Terrain 25; root flags AlwaysVisible, Indestructible, ForceHighResShadow, ForceZPrePass (35), EnableReflection (11); Colors Count 0 for SimplePBR/Terrain, Plant 0..5; common/Plant-only/Terrain-only material key groups (full list in source) — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:91
- `<VertexFormat>` string (`P4h_N4b_G4b_B4b_T2h`) is authoring metadata: ASCII scan of Anno1800.exe for "P4h_N4b" = 0 hits; control "C4u_C4c_C4c" (terrain format) at 0x1451e37d0 — [PROVEN (absence scan)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ENGINE-VEGETATION-IMPL.md:132
- Contradiction: FUN_141f05280 stores VertexFormat into +0x238, while the exe scan shows the format string is never parsed — [both can hold; record both] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:167
- Texture paths are authoring .psd/.png paths; viewer resolves stem + `_0.dds` only; 79/79 resolve on example island — [LEAD (viewer rule, no engine reader traced)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:431
### Old: .rdm mesh
- Framing: 0x00 "RDM"+0x01 (LE) / 0x00 (BE); 0x04 u32 0x14; 0x08 0; 0x0C 4; 0x10 root payload offset 0x1C; 0x14 root count; 0x18 root stride 48/52; blocks `u32 count; u32 stride; payload`, pointer fields are absolute offsets with block header at offset−8; fileSize = 0x14 + Σ(8+count*stride), verified on 3 meshes — [MEASURED, old doc (no engine reader found)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:192
- Root record: +0 exportInfo, +4 meta, +8 blobToMat, +0xC skin, +0x10 metaAnim — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:236
- meta (stride 68/92): +0 modelName, +4 formatIdentifiers, +8 indexFormat, +0xC vertex, +0x10 triangleList, +0x14 meshInfo, +0x18 skeletonIndex i32, +0x1C boundsMin f32x3, +0x28 boundsMax, +0x34 u32[10] unknown (68-byte variant 4); bounds match decoded vertices 98/98; mesh origin = placement point — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:246
- Vertex descriptor (VertId stride 24: +0 container offset, +4 u8 shaderId) -> 16-byte descriptors: semantic (0 P,1 N,2 G,3 B,4 T,5 C,6 W,7 I), storage (3 u16, 5 u32, 6 f16, 7 f32), interpretation (0 float, 2 weights/colour, 4 colour, 6 packed normal), component count — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:269
- Formats: P4h_N4b_G4b_B4b_T2h stride 24 (56 props); +C4b_C4b stride 32 (42 props); cross-checked by third-party rdm4-bin — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:285
- indexFormat stride 20 (u32 elementType 3=u16, 5=u32); triangleList; meshInfo stride 28 {startIndexLocation, indexCount, material}; blobToMat stride 28 -> mat stride 48 {nameString, pngString} = exporter leftovers, do not drive shading — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:312
- Uniform across 98 prop meshes: rootStride 48, metaStride 92, skeletonIndex −1, u16 indices, 1 meshInfo, blobToMat count 1 — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:330
- Engine .rdm reader location: FOUND 2026-12-25: 0x142397ba0 -> 0x144287460 (see ANNO1800-ARCHIVE-FILEDB-MAP.md, chain step 10); older text: NOT FOUND (corpus grep for RDM/.rdm/lod0/MeshInfo/TriangleList/0x4d4452 = 0 hits; byte-pattern scan not done) — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:605
- meta+0x34 unknown words; C4b channel meaning on Plant meshes — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:612
### Old: .brp
- FileDB v2 document: Prop/ProbeGrid{Dimensions(12), GridOriginRS(12), VoxelSizeRS(4)}, ProbeGrid/Data/None{Occlusion(16)}, Prop/LowPolyData{Vertices, Indices, BoxMin, BoxMax, Flags}, LowPolyData/TextureSets/None{DiffTexFileName, MaxUV, DiffAlphaData, GlossMetalData}, LowPolyData/Materials/None{Type, GlossFactor, Color, TexSetIdx} — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:350
- LowPolyData vertex stride 20 (f32 xyz + 4 varying + 4 zero), no UV; fidelity varies (12-vertex impostor cross vs full 692-vertex copy) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:375
- `rd3d::CLowPolyData::Add` 0x141cd9050 (…\DistanceCluster\LowPolyData.cpp); CSessionProbeGrid constructed in FUN_141dbd4b0; .brp written by FUN_141e919c0 (appends L".brp"), caller FUN_141f04df0 brackets with FileDb_WriteTag/WriteEnd — [LEAD (corpus citation)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:392
- 26 .brp ship alone with only ProbeGrid; whether engine draws .prp mesh or .brp LowPolyData when both exist UNKNOWN; ProbeGrid semantics and consumer UNKNOWN; LowPolyData bytes 12..19 UNKNOWN — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:606
### Old: .dds textures
- tree_moderate_var05_01_diff_0.dds: DX10 header, dxgiFormat 0x62 BC7_UNORM, 1024², 11 mips; `_1.dds` = same chain from mip 1; 20 trailing bytes unexplained — [MEASURED / UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:449
### Old: .cfg object config
- MODEL material keys: DIFFUSE_ENABLED, cModelDiffTex, NORMAL_ENABLED/cModelNormalTex, cDiffuseColor.r/g/b, cAlphaRef, CUT_OUT_WATER/CUT_OUT_TERRAIN, VertexFormat, ShaderID; Transformer ORIENTATION_TRANSFORM (Position, Rotation quat, Scale) on MODEL — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/OBJECT-CONFIG.md:301
- Cutout volumes: MATERIAL with CUT_OUT_WATER=1 (e.g. quay_system_02_element_02_cutout_lod0.rdm, ShaderID 5, VertexFormat P4h) erases water; no texture keys; 34 of 1,198 placements on example island — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/OBJECT-CONFIG.md:244
- Example island material census over 142 configs / 225 MODEL nodes: 6 materials with no `cModelDiffTex`, 2 with `DIFFUSE_ENABLED` != 1, 167 with `NORMAL_ENABLED=1`, 135 with `METALLIC_TEX_ENABLED=1` — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/OBJECT-CONFIG.md:66
- Cutout placements breakdown (34): 26 x `quay_system_02_element_1x1_var_04.cfg`, 2 x 2x4 quay element (`quay_system_02_element_02_var_02.cfg`), 4 x `terrain_cutout_sphere.cfg` (`sphere.rdm`, no diffuse key), 2 x `small_feedback_ship_01_a.cfg`/`_d.cfg` — [MEASURED, old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/OBJECT-CONFIG.md:120
- Black cutout slabs cause: `P4h` mesh has no `T` UV, so UV (0,0); old binder used the first `cModelDiffTex` (`quay_system_02_01_diff_0.dds`) whose texel (0,0) is (0,0,0,255) — [MEASURED, old doc (viewer DDS reader)] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/OBJECT-CONFIG.md:105
- One .cfg may hold several MODEL nodes with different materials; also names anim/*.rdm and *_cloth.rdm clips; a material with only cDiffuseColor/cGlossinessFactor/cMetallicLowPoly/cGlow (1x1_ground_decal_01, ShaderID 18, Scale 21.838013) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/OBJECT-CONFIG.md:236
- Engine LOD sibling selection rule UNKNOWN; viewer LodSibling.Resolve picks the next shipped _lodN (fortress_square_01_02_lod1..4 ship without lod0) — [UNKNOWN / viewer rule] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:611

### Old: Engine extension -> loader map (LEA scan, 2026-11-24)
- Exe: `Bin\Win64\Anno1800.exe` 430,808,600 bytes, image base 0x140000000 — [LEAD (old doc; re-check against current exe)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:3
- Method: raw PE scan for `.<ext>\0` ASCII and UTF-16, then RIP-relative LEA refs in .text/.xtext/.text1 mapped via .pdata; finds LEA refs only (not MOV-loaded/computed) — [method] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:5-15
- No central extension registry/switch found; each extension consumed by a subsystem path builder doing find/replace: FUN_140055750 = find substring, FUN_140054450 = replace range, FUN_1400525b0 = compare/replace pair (names INFERRED) — [NOT FOUND (registry) / INFERRED (helper roles)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:17-32
- `.cfg -> .bfg`: `0x141e59210` (2397 B, recursive, `test_data/`) and `0x141e5ed70` (127 B), string `.bfg` 0x145202a98, `.cfg` 0x145112640; LEA 0x141e59a29, 0x141e5ed93; then load via FUN_141f78490 (INFERRED) — [LEAD (CONFIRMED rename per old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:26-27,41
- `.prp -> .brp`: string 0x145202a88; functions 0x141e919c0 (127 B), 0x141e91ed0 (1665 B); LEA 0x141e919e3, 0x141e923c9 — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:42
- `.a7m/.a7minfo`: 0x1411710e0 (761 B), 0x141188cf0 (738 B); rename then FileDB open `FUN_14009c4b0` + `mapinfo.info` — [LEAD (path CONFIRMED, loader body INFERRED)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:28,38
- `.a7t/.a7tinfo` string 0x1450ffb40 W: `rdgs::CSessionLoaderJob::LoadTemplate` 0x14072f8c0 (3445 B; LEA 0x14072f989), `rdgs::CMapGenerator::GetRandomTemplate` 0x141179dc0, 0x140263a60, 0x140a71a50 — [LEAD (owner via log string)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:39
- `.cfg/.ifo/.prp/.fc` strings 0x145112640/800/7f0/7e0: `rdgs::CGUIDVariation::GetFilenames` 0x140ca8960 (1080 B) — companion-name builder (.cfg->.ifo, .prp->.ifo, .fc); LEA 0x140ca8a12/a25/a5a/c88 — [LEAD (path builder, not loader)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:40
- `.rdm` 0x1451f6270, `%ls_lod%u.rdm` 0x14520b640, `_fusedprop%02d_lod%d.rdm` 0x1452021b0: LOD path builders 0x141e914d0, 0x141e7ec80, 0x141df2d80 (LEA 0x141e9162f, 0x141e7edeb, 0x141df2e43); decoder not traced — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:43
- `.ctt` 0x1452018d8: 0x141dcfb40, 0x141dd00d0 (writer), 0x141dd1d50; page path `%ls%d/%d%s%d%s` (+ .dds); LEA 0x141dcfc40, 0x141dd1d65; reader 0x141dd11e0 — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:44
- CONTRADICTION: 0x141dd00d0 named `.ctt` writer here, but `CStreamedTexture::BakeLevels` called on the tint level struct in TINT-COMPOSITION — [LEAD (both old docs)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:44; island/TINT-COMPOSITION.md:300
- `.tmc` `%ls%d/%d%s%d.tmc` 0x145201d38: 0x141ddc8f0, 0x141dde030, 0x141dde330; LEA 0x141ddc98b; reader chain from 0x141ddcbe0 — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:45
- `.ifo` 0x145112800: 0x140cadec0, 0x141dff5a0 (LEA 0x140cadf22, 0x141dff638) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:46
- Underwater: 0x141dedaa0 (5701 B) reads `data/config/engine/underwater/underwater.xml` (`Objects/FileName/Chance/SplatHeightmaps`); LEA 0x141dee77d — [LEAD (strings CONFIRMED)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:47
- Shaders: `.fxo` 0x14520b868, `*.fxo` 0x14520bb10, `.fxh` 0x145051208; functions 0x141e9b240, 0x141e9b580, 0x141e9c410, 0x141e9ca70; 0x141e97d00, 0x141e99440, 0x141e9b040 (cache enumerate/load, include resolver); LEA 0x141e9b2ae, 0x141e9b5c2 — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:48
- `.pfx` `data/config/engine/posteffects/*.pfx` enumerator 0x141e85590 (LEA 0x141e855c7) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:49
- `.wem` `%u.wem` 0x1454993a0, `%u.bnk`: `CAkIOHookBlockingImpl::Open` 0x14401b400 (Wwise IO hook; LEA 0x14401b6f9, 0x14401b700); `.bnk` also 0x1449e9a10.. — [LEAD (log string)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:50
- `.bk2` 0x14520d980: 0x141ebd920, 0x144228d30 (.bik/.bk2 Bink); `.ani/.png` 0x1451f62d0: cursor loader 0x141d0ccf0 (`.cur/.ani/.png`, `%ls_%04d.png`); `.png` 0x14509c348: 0x1403cc520, 0x140e38805, 0x14276b280, 0x14285c5c0 (UI) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:51-53
- `.xml` 0x1450510b8: mod loader 0x1400a3ac0 (`Load {} from {}`, `export.bin`; LEA 0x1400a485e), GameSettings 0x1403527c0 — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:54
- `.lua` 0x1450c8ff0: 0x1407633e0; 0x140f54b20 = writer `CGamePlayRecorder::SaveRecording` (LEA 0x140f54bcf) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:55
- `.fc` ASCII 0x1450647cc: 0x140173e60, 0x140174260 (`export.bin`; LEA 0x140173ffe) — [INFERRED] **[Job 158, confirmed 2026-12-29: 0x140173e60 reader dispatcher -> .fc reader 0x1401b2e30 (CDATA-aware); 0x140174260 writer dispatcher -> .fc writer 0x1401b3510; export.bin branch 0x1401b54c0 / 0x1401b7250 **[Job 186, confirmed 2026-12-29: export.bin reader/writer branches stand; see "Job 186".]**+0x1401b6ce0; see "Job 158".]** — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:56
- `.dds`: only inside full paths (e.g. `waves_small_xz.dds` in 0x141d16800 OceanSimulator); generic texture loader not keyed by extension — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:57
- `.rdp`, `.data`, `.a7me`, `.pem` (only `/../cert.pem`), `.fxb`, `.a6cam`, `.portraitcam`: no bare string — [NOT FOUND in scan] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:58
- Open: per-extension resource factory not found; next callee FUN_141f78490 and FileDB open FUN_14009c4b0; `.dds`, `.rdp`, `.ifo` parsers not found — [NOT FOUND / UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:71-76
- Viewer coverage then: engine loads but viewer did not decode .bfg, .ifo, .fc, .a7t, .fxh, .wem/.bnk, .bk2, .ani, .lua, .fxb, .a6cam, .portraitcam, .pem — [LEAD (viewer state)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:60-69
- .bk2 reference is LEA at 0x141ebda14; .ani/.png reference LEA at 0x141d0ce36 — [INFERRED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1101-1102
- .bk2 (Bink video) loader `0x141ebd920` references the extension string by LEA at `0x141ebda14` — INFERRED — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:51
- .ani/.png cursor loader `0x141d0ccf0` (`%ls_%04d.png`) references the extension string by LEA at `0x141d0ce36` — INFERRED — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:52
### Old: Install-wide format facts (SEQUENCE-FIRST)
- Shaders: 56,832 compiled `.fxo` / 9.2 GB under `data/shaders/cache/` (not only the 33 files in Documents\Anno 1800\shaders) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/process/SEQUENCE-FIRST.md:121-122
- Audio: Wwise statically linked (no AkSoundEngine64.dll); 59 `.bnk` / 568 MB, 70,997 `.wem` / 4.4 GB, per language — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/process/SEQUENCE-FIRST.md:118-119
- Python 3.5 ships as source: 2,187 `.py` + 2,151 `.pyc` under `data/script/`; 2,078 CPython stdlib, 191 PyCharm debugger, 27 Anno files (flow, benchmark, system, support, predefs); Lua 5.3 embedded in exe — [MEASURED; Lua INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/process/SEQUENCE-FIRST.md:124-128
- `.rdm` animation unit 32 bytes = 4x4 rotation + 3x4 translation + 1x4 time (rdm4 converter layout) — [LEAD (third-party tool)] — src: Old docs/anno1800/archive/superseded-2026-11-27/process/SEQUENCE-FIRST.md:114-116
- Boot document order: engine.ini -> file.db -> checksum.db -> assets -> properties -> templates; then session -> island pool -> per-island; island: gamedata.data -> rd3d.data -> .tmc pages -> .ctt mips — [LEAD (old target pipeline; engine order not exe-proven here)] — src: Old docs/anno1800/archive/superseded-2026-11-27/process/SEQUENCE-FIRST.md:27-35,67-68
### Old: .ifo / .fc readers (MAINDATA-MAP Level 4b, project ghproj_ifo)
- `.ifo` = XML `<Info><BoundingBox>` per-object bounds (BoundingBox and MeshBoundingBox: Position, Rotation quaternion xf..wf, Extents), 10,204 of 10,206 files; `.fc` = XML `<DummyRoot>` feedback definitions (Groups/Dummies attachment points, SplineData, ActorNames, FeedbackDefinition/FeedbackConfigs, ValidSequenceIDs) — [MEASURED (data census)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:72-73,99-100
- Loader `0x140ca74f0` owns log string `rdgs::CGUIDVariation::LoadFcFile` 0x145112930 (refs 0x140ca7861, 0x140ca7b45): GetFilenames 0x140ca8960 -> FUN_14007ee90 opens each file -> FUN_14008c860/FUN_14008c420 builds tree; `.ifo` tree -> 0x140ca9660 (call 0x140ca7679); `.fc` tree -> 0x140cab680 (call 0x140ca77ea); then 0x140cac0e0 (index dummies), 0x140cab4a0 (weapon dummy lists); other callers of 0x140ca9660: 0x140ca6af0 (CGUIDVariation ctor, vtable 0x14511b430), 0x140ca7ed0, 0x140ca8fa0 — [LEAD (old doc "CONFIRMED", decompiled)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:104-114
- `.ifo` parser 0x140ca9660: enters `Info` (FUN_14008c250, "Info" 0x145096790), name compare FUN_1443d8d00; BoundingBox (0x145112900, cmp 0x140ca98ac) -> 0x140cab8f0 -> CGUIDVariation+0x358, +0x348 centre copy, +0x354 = 0.5·|max-min| (sphere radius); MeshBoundingBox (0x145112970, 0x140ca9993) -> +0x39c; DisableFeedbackArea (0x145112980) bool via FUN_14008be00; IntersectBox (0x145112958) -> vector +0x68 stride 0x44; Dummy (0x145112968) -> 0x140cac150 0x60-byte dummy -> vector +0x2b0 (extra fields 0x14402c6d0); BuildBlocker, PathBlocker, FeedbackBlocker, PriorityFeedbackBlocker, UnevenBlocker, QuayArea, AirBlocker, WaterBlocker, MeshHeightmap, InvisibleQuayArea, ExtraBlocker (0x1451126e0..0x145112790) polygon lists via FUN_140cac2e0 (0x40-byte entries); Sequence (0x1450dcc00) list with `Looped` 0x1451127e8 — [LEAD (old doc CONFIRMED)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:116-128
- Box record 0x44 bytes (stores of 0x140cab8f0): +0 Position xyz (`Position` 0x145050fa8), +0xC Extents (0x1451129e0), +0x18 min = P-E, +0x24 max = P+E, +0x30 Rotation quaternion (0x145102b20; defaults 0x145e64e7c..84, w=1.0), +0x40 yaw = atan2 of rotated axis wrapped [0,2pi); min/max axis-aligned (rotation not applied) — [LEAD (old doc CONFIRMED)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:130-133
- Second `Info` serializer 0x141dff700 (refs 0x141dff730, 0x141dff743): +8 BoundingBox, +0x58 MeshBoundingBox, +0xa8 IntersectBox, +0xc0 Dummy stride 0x50; only caller 0x141e91a40 emits via stream vtable +0x10 -> writer/exporter — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:135-138
- `.fc` parser 0x140cab680 branches on tree +0x91 (read/write): DummyRoot (0x1451129c0) -> FUN_140cbb400 -> +0x2c8; SplineData (0x1451129d0) -> FUN_140ce7230 -> +0x330; FeedbackDefinition (0x1451129a8) -> new 0x40-byte object (vtable 0x14549a968) at +0x340 via 0x140cc91f0 (`hasValue` 0x145112a28) -> 0x14402ca20: FeedbackConfigs (0x14549ab68) -> +8 (FUN_1440374b0), ValidSequenceIDs (0x14549abe8) -> +0x20 (FUN_141c27560); +0x38 = 1 when any config has [cfg+0xb8] & 4 — [LEAD (old doc CONFIRMED)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:140-147
- `.fc` ActorNames string: NOT FOUND (whole-memory scan) — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:148
- Post-load 0x140cac0e0 indexes +0x2c8 and every +0x2b0 dummy into name map +0x270 (FUN_140cae1c0, FUN_140cabe00); 0x140cab4a0 collects dummies of groups shootFront/Left/Right/Turret (0x1451127c0/d0/a0/b0) into four 12-byte position lists from +0x2d0 (dummy +0x20) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:150-152
- Consumers: getters 0x1423fc340 (lea rax,[rcx+0x348]), 0x1423fc350 (+0x370), 0x142839400 (+0x358) are ICF-folded generic getters; culling/picking attribution UNKNOWN; `movss xmm,[reg+0x354]` at 0x141e61782, 0x141ed3959, 0x1446a1345 unclassified; blocker polygons feed build/path grids (INFERRED); shoot* dummies = projectile origins (INFERRED) — [UNKNOWN / INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:160-173
- Text-format census (engine tree rule FUN_14008c860: tag starting with `/` pops, else opens): 23,906 files (.ifo,.fc,.cfg,.prp,.a7te,.a7me), 0 failures, 2,177 distinct paths (.cfg 808, .prp 234, .ifo 144, .fc 967, .a7te 12, .a7me 12); table `docs/anno1800/readers/data/ANNO1800-TEXT-FORMAT-CENSUS-2026-11-24.tsv` (now research/anno1800/old-docs/...) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:86-97
- SequenceData consumer next step: callers of 0x1423fc340 in 0x14286a000..0x142876000 (Ghidra project ghproj_ifo) — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1275
- Open question: the 20 direct callers of `0x1423fc340` lie in `0x14286a000..0x142876000`; decompile one to classify them (next step, unresolved) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:172
- <Info> reader FUN_141dff700: IntersectBox (string 0x145112958) parsed via FUN_141e0f600 into this+0xa8+i (lea at 0x141dff85f); Dummy (0x145112968) into this+0xc0+i (lea at 0x141dff9df) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-UNREAD-2026-11-10.md:567-568
### Old: Name rules (path derivation)
- `.prp -> .brp`: 0x141e919c0 copies path and calls FUN_1400525b0(str, ".prp", ".brp") (".brp" 0x145202a88, ".prp" 0x1451127f0), replace-all, unconditional in that function; only caller 0x141f051c7 (conditionality not checked); archive: 3,405 .prp (3,398 with .brp sibling, 7 .prp-only), 3,424 .brp (26 without .prp); `rocks_coast/rock_coast_01..03.prp` named but only .brp ships — [LEAD / MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:266-267,322-325
- `.rdm` LOD names: 0x141e7ec80(out, name, lod) cuts at "_lod0." (0x14520b630) if present, else at last `.` for lod != 0; lod == 0 returns unchanged; else formats "%ls_lod%u.rdm" (0x14520b640, at 141e7edeb); 0x141e7e8f0 rewrites _lod1.._lod4. to _lod0.; callers' first lod not checked; examples: heavy_02_small_kettles.rdm ships only as eoy21 `_lod0`; dlc06 wall_top_trim_01 only _lod0-_lod2; fortress_square_01_02 only _lod1-_lod4 — [LEAD / MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:268-269,326-329,419-423
- DLC roots: 0x142046a60 stores 23 root strings (data/dlc01-dlc12, data/dm, cdlc04/05/06, data/eoy21, six not read) at this+0x138; search code not found; archive has 28 roots holding graphics/ — [LEAD / NOT FOUND (search)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:330-332
- `{}/rdm/{}_decal_detail{:0>2}_lod{}.rdm` loaded at 0x141dfed15 in code range of `Config/ConfigOptimizer.cpp` (`rd3d::OptimizeFileConfig` 0x141df5250, `rd3d::OptimizeProps` 0x141df4790); archive 1,169 `_decal_detail*` .rdm, 1,149 .prp, 1,148 .brp, 104 .ifo; build-time naming rule INFERRED — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:334-341
- Engine-name site table `data/ENGINE-NAME-SITES.tsv` (old readers data; see research/anno1800/old-docs) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:334

### Old: FileDB v3 document format (READER-FILEDB)
- rdsdk::CInOutBinary::ReadFromFile 0x14009c4b0 is generic file I/O + MD5 log (FUN_14009deb0, FUN_140159d10, FUN_14006c490), stores size at this+0x70; not the format reader — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:30
- boot_load_filedb_and_config 0x1400e0db0: "maindata/file.db" (UTF-16, 0x1450551f8) -> CFileTree_Load 0x14007d2a0 -> CFileTree_ReadSections 0x14007db50; "maindata/checksum.db" (0x1450551c8) -> LoadFileWithHash 0x1400e0450 (thunk; layout UNKNOWN) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:49
- Primitives: FileDb_WriteTag 0x140098f20 (header u32 size; u16 id; u16 0; interns via FUN_1400b1cc0); FileDb_WriteEnd 0x140098ec0 (8-byte zero); node walker FUN_140098930; FileDb_SelectChunk 0x14009c350 (child id at node+0x10 -> +4); FileDb_ReadByte 0x14009b810 (tag 1); FileDb_ReadString 0x14009dca0 (UTF-16, len bytes, chars len/2, payload chunk+8); FileDb_ReadStringField 0x14009da60; FileDb_ParseFooter 0x140099120; FUN_1400988b0 creates dicts with bases 1 and 0x8000; table readers FUN_14009c060/FUN_14009bf10 (not decompiled) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:62
- Footer last 24 bytes: -0x18 u32 reserved 0; -0x14 node count incl root; -0x10 tag-table offset; -0x0C attribute-table offset; -0x08 u32 = 8 (meaning UNKNOWN); -0x04 sentinel 0xFFFFFFFD; alternate 16-byte variant when u32 at len-4 == 0xFFFFFFFE (layout UNKNOWN); no version field, no header, no checksum in document — [PROVEN / UNKNOWN parts] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:81
- Dictionaries: u32 count, u16 id[count], NUL-terminated single-byte names; positional pairing, ids permutation; tag ids 1..0x7FFF (1 = implicit root "None"), attribute ids 0x8000..0xFFFF; file.db tag table at 0x231e3ff8 (ArchiveMap, FileTree, ArchiveFiles, PathMap, FileMap, ResidentBuffers), attribute table 0x231e4050 (FileName, ArchiveFileIndex, ModificationTime, Flags, Position, UncompressedSize, ResidentBufferIndex, CompressedSize, LastArchiveFile, Size, Buffer) — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:113
- Node stream: record u32 size; u16 id; u16 0; value padded to 8; next = off + 8 + ((size+7)&~7); id 0 pops level; 1..0x7FFF tag (size 0 in all 1,107,472 shipped); >=0x8000 attribute; untyped (type from schema, accessor by name); walker aborts above 10,000 nesting levels — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:144,383
- Byte-exact walks: maindata/file.db 589,185,296 B, 6,650,774 nodes, depth 28, 1,106,453 tags, 5,544,320 attributes; colony01_d_06 gamedata 199,016 B, 2,323 nodes, depth 9; island example GlobalAmbientName 0x8002 "south_america_caribic_01" UTF-16, FileVersion 0x8001 = 8, PlayableArea 0x8003 0,0,128,128, WorldSize 0x8004 128,128, Width/Height 0x8005/0x8006 = 257 — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:185
- Interning: FNV-1a 64 over name bytes in CFileTree_ReadSections (bucket = hash & mask at +0x38, buckets +0x20 stride 0x10, id u16 at entry+0x30); write path assigns next id from dict+0x48 (0x141ddecd0 "Vertices" arm: 141ddf0c3..141ddf0f5, insert 0x1400b2b40); lookup 0x1400b1f40 (0x141ddf263), intern 0x1400b1cc0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:210
- .a7m is RDA V2.2 container (Rda_ReadHeader 0x140076d80, 792 B), colony01_d_06.a7m first block 15403, block flags 1 count 1 comp 44 uncomp 560 next 75367; FileDB docs are its members — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:250
- Contradiction: READER-CONTAINER-AND-TINT gives colony01_d_06 u64@0x310 = 0x3c2b (=15403, consistent) — consistent; note "+784" in §6.7 = 0x310 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:264,494
- Open: non-ASCII name encoding; non-zero tag size meaning; checksum.db layout; BBDom "version 1 = compressed" wrapper not in engine — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:475
### Old: .prp / .cfg pseudo-XML
- .prp Prop serialiser FUN_141f05280 (read flag param_2+0x91): Type 0x145058714 vs 9-entry table 0x1451f17f0 (SimplePBR, Plant, Grass, Pebble, Arctic, Decal, Terrain, "Decal Detail", Impostor) index at +0x18 default 9; VertexFormat 0x1451eabd8 +0x238; MeshFileName 0x145210458 +0x48; AlwaysVisible 0x1451eb220 bit0 +0x21; Indestructible 0x145210468 bit1; ForceHighResShadow 0x1452103f8 bit2; ForceZPrePass 0x145210410 bit3; EnableReflection 0x145210420 bit4; Material 0x1451f5dd8 tried first then Materials 0x145173f50; Colors 0x1451ea3dc; Count 0x145070220 +0x260; Color%d.r/.g/.b 0x1451ea3d0/0x1451e9fa8/0x1451e9f98 stride 0x10, w=1.0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:292
- Material flag reader FUN_141ca9ff0: cOpacity 0x1451eabf8 +0x60; DIFFUSE_ENABLED 0x1451eac70 +0x61; cModelDiffTex 0x1451ea598 +0x62; HEIGHT_MAP_ENABLED 0x1451eac58 +0x63; USE_DISPLACEMENT_MAPPING 0x1451eac98 +0x64; ALPHA_BLEND_ENABLED 0x1451eac80 bit0 +0x65 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:313
- Document object FUN_14008a4e0 (0x140 B): +0x08..0x18 parent-path vector; +0x20 current node; +0x48 0 text / 1 binary (FUN_141d0a860 chooses FUN_14008c860 or FUN_14008c420); +0x91 read flag; +0x138 byte stream; node pool +0xd0; counters +0xa8 elements, +0x128 nodes, +0x130 name bytes, +0x134 value bytes; node 0x38 B: +0 type desc 0x145050908 (NEF::vftable), +8 name, +0x10 value, +0x18 value len (-1 NUL), +0x20 first child, +0x28 next sibling, +0x30 last child — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:327
- Tokeniser FUN_14008eb40: whitespace {9,10,13,32}; tag '<' to first '>'; text to next '<'; <? ?> skipped; ![CDATA[ ... ]]> raw; [CDATA + u32 LE length + payload binary (0x20000 block refill via stream vtable 0x18); trailing '/' arms pending empty tag — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:351
- Tree builder FUN_14008c860: close iff token starts '/' (name never compared, LAB_14008c908); text sets current node value (last wins); <!-- --> skipped (0x14008ca56); other '!' tokens open tags; stray close with empty stack -> text; numbers strtod (FUN_14008bb90); no depth cap; self-closing <Name/> not equivalent (inferred) — [PROVEN / INFERRED self-closing] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:367
- Writer FUN_141d0b460 (.cfg loader) literals "</" 0x145050920, ">\r\n" 0x145050924, "</>" 0x145050930, "<" 0x14504d33c, ">" 0x14504d348, &gt; 0x14504d340, &amp; 0x14504d360 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:393
- Accessors: 0x14008c250 descend by name, 0x14008b280 leave, 0x140077b40 string, 0x140077d90 bool, 0x1400903e0 int, 0x14008bb90 float, 0x14008a330 node value (string or hex), 0x140090500 root; 0x141d0a860 .cfg material-set loader; 0x141edac80 prop-model/.rdm loader — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:438
- Data: 262 extracted .prp (of 3,405): close form </>, <Materials> in 262/262, singular 0, depth 4; .cfg 2 sampled (airship.cfg, clipper.cfg) named close tags, depth 7, CRLF — [PROVEN (game data sample)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FILEDB.md:386
### Old: Compiled shaders .fxo (READER-FXO)
- Container: flat 4-byte-aligned tagged records (u32 tags 0x8001..0x8008): 0x8001 name (define or entry point); 0x8002 define value; 0x8003 profile/annotation; 0x8004 16 B four u32 (UNKNOWN); 0x8005 12 B three u32 (UNKNOWN); 0x8006 8-byte hash + u32; 0x8007 size pair (DX12) or DXBC blob (DX11); 0x8008 DXBC blob (DX12); DXBC size at +24, chunk count +28 — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FXO.md:23
- Naming <hash1>_<hash2>_<hash3>.fxo: hash1 constant 1322b0adf14ac311be950389d1a13dc9 (salt), hash2 per entry-point family, hash3 per define set; hash inputs UNKNOWN (not MD5 of .fx path) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FXO.md:114
- Population: data1.rda 56,832 .fxo live (9,202,344,272 B), 55,104 with DXBC, 329,472 shader records; data19/22/24 carry 48,288/50,208/50,688 0-byte tombstones; data33 none — only data1 live — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FXO.md:133
- Contradiction: "maindata ships 605,409 .fxo files" vs FORMAT-INVENTORY 56,832 live .fxo — record both (605,409 likely counts tombstones/all records) — [record both] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FXO.md:14; FORMAT-INVENTORY.md:16
- Sample 1322b0ad…_841c580b…_8600c8cb….fxo (882,408 B) 56 DXBC blobs (vsGhost, psGhostDepth, psGhostSolid, gsGhostLines, psGhostLines, psDiffuseHighlight, vsConstructionShadow …) ps_5_1/vs_5_1; first shader record at 0x548 — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FXO.md:19
- .fxo loader: string "*.fxo" at 0x14520bb10 referenced at 0x141e9b2ae; containing function not decompiled; DXBC 5.0 vs 5.1 mix (water_reflection metadata ps_5_0/vs_5_0) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-FXO.md:158

### Old: LowPolyData block (.brp Prop/LowPolyData, .bfg Config/LowPolyData) (READER-LOWPOLYDATA.md)
- FUN_141cd6b50 block reader: builds "Vertices" as SSO (0x7365636974726556, size 8, cap 15), FNV-1a-64 lookup (0xcbf29ce484222325, *0x100000001b3) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:150
- FUN_141cc6140 descends: 0x141cc697f lea rdx,[0x1451ebc88] -> FUN_140098f20(doc,"LowPolyData") — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:151
- FUN_141cd51d0 texture set: 0x1451ec808 DiffTexFileName +0x00, 0x1451ec868 GlossTexFileName +0x20, 0x1451ec850 MetalTexFileName +0x40, 0x1451ec884 MinUV +0x60, 0x1451ec87c MaxUV +0x68, then DiffAlphaData/GlossMetalData by FNV — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:152
- rd3d::CLowPolyData::Add 0x141cd9050 writes same 20-byte record at run time into *(RCX+0x20) stride 0x14 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:153
- Module RenderEngine/Common/DistanceCluster (source path ...\Common\DistanceCluster\LowPolyData.cpp at 0x1451ec2d0); functions 0x141cd2240, 0x141cd3010, 0x141cd3a30, 0x141cd6b50, 0x141cd9050, 0x141cdb240 in neighbourhood; block = distance-cluster geometry, not a render LOD — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:155
- Block layout: Vertices 20*n; Indices 2*m u16 (m%3==0); BoxMin/BoxMax f32x3 exact union of positions; Flags u32 (meaning NOT FOUND); TextureSets/None x k (DiffTexFileName UTF-16LE, [GlossTexFileName, MetalTexFileName], [MinUV 8], MaxUV 8, DiffAlphaData, GlossMetalData); Materials/None x k (Type 1, [GlossFactor 4], Color 16 f32x4, TexSetIdx 4) — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:162
- GlossFactor and MinUV optional (cypress_tree_02.brp no GlossFactor; cypress_tree_02, baobab_tree_large_01 no MinUV) — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:174
- DiffAlphaData 1,360 B = BC3 32x32 4-mip chain; GlossMetalData 680 B = BC1 32x32 4-mip chain; matches atlas targets cDstTexDiffAlpha BC3, cDstTexGlossMetal BC1 — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:181
- Vertex 0x14: +0 f32 x, +4 y, +8 z; +0x0c u16 u (0x141cd989e TRUNC(clamp(uv,0.015625,0.984375)*65535)); +0x0e u16 v (0x141cd98ab); +0x10 u16 not established (0x141cd98af stores 0xffff; 0x141cda4dd stores bitIndex>>5); +0x12 u16 not written — [PROVEN; +0x10 UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:188
- Positions model-local metres same frame as .rdm (baobab_tree_large_01: 534 of 1,902 vertices bit-exact match) — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:200
- uv = MinUv + (stored/65535)*(MaxUv-MinUv), verified with MaxUV=(1,0.625) on baobab; MinUV!=0 arm — [PROVEN for MinUV=0 (shipped bytes); MinUV!=0 INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:207
- +0x10 non-zero on 53,558 of 67,689 .brp vertices in 416 files; rejected as normal encodings (2b/255-1, (b-128)/127, R10G10B10A2, octahedral) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:226
- Flags = 2 on every block examined; CLowPolyData::Add ORs its own +0x98 bits (0x8 at 0x141cd913c, 0x20 at 0x141cd9f47, &UNK_1451ebf80[param_6] at 0x141cda691) on a different object — [UNKNOWN meaning] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:231
- 0xa8-byte runtime material record (stride 0x141cda23e +=0xa8), consumed by atlas allocator FUN_141e71830(uVar16,record,0) at 0x141cda26a, keyed by FUN_141cd5070; +0x20 compared to 1 and +0x38 to 0 at 0x141cd9f47 guard; fill site NOT FOUND (sweep of 0x141cd9050, 0x141cd51d0, FUN_141e71830/FUN_141e72ba0/FUN_141e725d0) — [PROVEN stride/consumer; meaning UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:234
- Population: 11,309 .brp+.bfg scanned; 8,429 carry LowPolyData; 4,358 non-empty (606 .brp, 67,689 vertices); 595 .brp whose .prp names .rdm, 472 with >=1 bit-exact match — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:244
- Trees mostly impostor crosses (cypress_tree_02 12v/36i; tree_fir_01_var0 20v/30i; tree_moderate_0x_varN 12-13v/18-36i), three crossed quads doubled for double-siding; real meshes tree_moderate_05_var1 692v/1,764i, baobab_tree_large_01 1,902v/2,259i — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:251
- Empty blocks: dlc03 icebergs/iceberg_01.bfg 368 B and cdlc05 canal/irrigation_channel_3way_01.bfg 10,728 B have Vertices(0) Indices(0); iceberg_01.brp 38,632 B has no LowPolyData (ProbeGrid only) — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-LOWPOLYDATA.md:259
### Old: .rdm (consolidation doc; no tool run when written - all facts second-hand) (READER-RDM.md)
- Population 23,790 files, 1,349,965,932 bytes (1.68% of maindata bytes) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:34
- Magic RDM + version byte + u32 0x14 header size: 52 44 4d 01 14 00 00 00; version 1 in 730/730 sampled; root stride 48 (508 files) or 52 (222); meta stride 92 (0x5c) 730/730; element type 3; descriptor storage types {5,6,7}, interpretations {0,2,4,6}; meshInfo (1,28) in 708 files, (2,28) in 22 — [LEAD (old doc, sample of 730; extractor not in repo)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:35
- One .rdm format serves static props, skinned props and animation clips (17 of 200 sampled are clips with null root+0x04 meta) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:43,230
- Exe sha256 c323fd6b...50da1e7 — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:23
- Address map: allocator/factory 0x1442872F0 (199 B, fan-in 8; called before parse at 0x141edac80); parse entry 0x144287460 (212 B, copies bytes to local vector via FUN_14428a6e0, calls 0x144287560); reader 0x144287560 (3,162 B, ParseRdm(obj,buffer,size,name)); per-meta handler 0x144288E80 (root+0x04 elements); blob->material handler 0x144288F40 (root+0x08); block framing helper 0x144284610; meta decoder 0x144286700 (1,246 B; param_3[0..5] -> meta+0x44/+0x48/+0x40/+0x60); descriptor-list reader 0x144289E70 (count x 0x10 -> meta+0x20); descriptor size/count 0x1423A4200, 0x1423A4140 (sizeTable[rec+4]*rec+0xC); semantic matcher 0x1423A4330 (matches param_5[0] vs shader declaration); bounds builder 0x14239BD60 (meta+0x7C..+0x90); vertex size table .xtext 0x1454DAF50 = [1,1,2,2,4,4,2,4,8,4] ids 0..9 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:51
- Writers (never cite as readers): root writer 0x144288360 (2,004 B, first store *puVar2 = 0x14d4452 header); meta writer 0x144286BE0 (1,183 B, same six fields same order) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:65
- Direction decided by call tree (no doc+0x40 predicate): prop mesh loader 0x141cd8a30 calls 0x144287460 right after FUN_14009deb0 returns file bytes — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:86
- Header checks (0x144287560): size >=0x14; FUN_144283da0(&hdr,&DAT_145f2e1a0, hdr>>0x18, 1) byte-order swap by version byte; bytes 'R','D','M'; +0x04 == 0x14; +0x08 == 0; +0x0C == 4; first payload offset >= 9 — [LEAD (old doc, decompile quoted)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:101
- Format chosen by content: at 0x141edac80 first three bytes tested for RDM, else XML/.rdp path; no extension test recorded — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:122
- Block framing: count u32 at payload-8, stride u32 at payload-4; root record copy cap 0x34, root+0x00 block cap 0x48; all reads bounds-checked, truncated -> empty block — [LEAD (old doc, decompile quoted)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:126
- Root fields are payload offsets: +0x00 one record cap 0x48 -> FUN_144283ab0(obj+0x20); +0x04 meta list via FUN_144288E80; +0x08 blob->material via FUN_144288F40; +0x0C 0x38-byte records -> vector obj+0x90; +0x10 0x40-byte -> obj+0xa8; +0x14 0x38-byte -> obj+0xc0; +0x18 0x160-byte -> obj+0xd8 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:151
- meta record: +0x00 model name; +0x04 vertex-id list -> meta+0x20; +0x08 index format -> meta+0x40 (first dword of 20-byte record); +0x0C vertex block -> meta+0x44 vertexCount; +0x10 index block -> meta+0x48 indexCount; +0x14 meshInfo list -> meta+0x60 ({start@0,count@4,material@8} per 0xC); bounds meta+0x1C/+0x28 from record +0x1C..+0x30 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:173
- Vertex descriptor 16 B: +0 semantic, +4 type, +8 interpretation, +0xC count; stride = sum sizeTable[type]*count; type 3->2 B, 5->4, 6->2, 7->4 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:193
- 0x1423A4200 selects per-component converter from interpretation; interp 6 = packed path (only proven); 1/2/4/5 share LAB_1423adfd0; type 5 interp 2 occurs on 129 meshes for C4b colour; 717 meshes type 5 interp 6, 4 type 7 interp 0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:209,258
- Only packed-vector decoder recovered: 2x/127-1 (divisor 127.0f at 0x14550de04) belongs to LowPolyData converter; viewer's 2f/255-1 has no instruction — [UNKNOWN (divisor for .rdm)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:222
- root+0x14 vs root+0x18 = skin vs metaAnim — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:228
- Animation-clip .rdm 0x160 record at root+0x18 candidate — [UNKNOWN / not proven] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:233
- Citation defect: READER-AUDIT.md:57 cites ENGINE-STREAMING.md:344-358 for root writer; correct lines :50 and :380 — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-RDM.md:73
### Old: shared document layer (text + binary encodings) (READER-UNREAD-FORMATS.md)
- Binary document reader FUN_14008c420: 4-byte node id, -1 pops a level (*(int*)(param_1+0x8c) -= 1), count, recurse — [PROVEN (decompile)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:57
- Text document reader FUN_14008c860 tokenises '!' comments and '/' closing tags — [PROVEN (decompile)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:58
- Attribute accessor FUN_1400903e0 read+write: *(char*)(param_1+0x91)==0 write branch (FUN_14008b120 open node, FUN_14008b3e0, FUN_14008b280 close), else read walks param_1+0x20 children with strcmp — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:59
- Encoding selector FUN_141edac80: if *(char*)(puVar13+9)==0 text FUN_14008c860 else *(u32*)(puVar13+0x8c)=0 and binary FUN_14008c420 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:61
- Binary container [u32 length][u32 tag 0x8001...][payload]; 16-byte footer [offset A][offset B][8][terminator]; terminator 0xfffffffd for .bfg/.fxo, 0xfffffffe for .brp (version 3 vs 2 INFERRED); A/B as trailing-table offsets INFERRED (.brp 0x78 lands at name blob) — [PROVEN (shipped bytes) / interpretation INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:136,572
- lea scan: all REX 8D /r=101 in .text/.xtext/.text1 decoded, self-checked against FUN_141e919c0 prologue — [PROVEN (method)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:589
- Unread-format header example [0x000016f1][0x00033780][0x000337f8][8][0xfffffffd] (two file offsets) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:144
### Old: .ifo (10,206 files, 48,972,924 B, text <Info>) (READER-UNREAD-FORMATS.md)
- Path builder FUN_141dff5a0 appends ".ifo" (0x145112800 UTF-16, lea at 0x141dff638) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:87
- Body FUN_141dff700: FUN_141e0f600 "BoundingBox" (param_1+8), then MeshBoundingBox, IntersectBox, Dummy, Sequence, Spline — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:88
- Box record FUN_141e00980: Flags 0x145050ffc, BBoxCenter 0x145202ab8 (+4), BBoxXExtents 0x145202aa8 (+0xc), BBoxZExtents 0x145202b28 (+0x14) via FUN_141e00740 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:89
- airship.ifo census: BoundingBox, MeshBoundingBox, DisableFeedbackArea, IntersectBox x3, Dummy x10, Sequence x3 (Id, Duration, Looped, Speed); boxes Name/Position/Rotation/Extents xf/yf/zf/wf — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:103
- FUN_141dff700 code caller not found (only .pdata 0x159b3b9b8) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:112
### Old: .bfg (7,885 files, 317,830,958 B, binary) (READER-UNREAD-FORMATS.md)
- FUN_141e5ed70 replaces ".cfg" (0x145112640, lea 0x141e5eda8) -> ".bfg" (0x145202a98, lea 0x141e5ed93) via FUN_1400525b0; FUN_141e59210 replaces all occurrences (renderer.c:391904; lea 0x141e59a29); loader FUN_141e5edf0 (1,649 B) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:156
- Chain FUN_141e5d7f0 (+0x2c8) -> FUN_141e570d0 (+0x15) -> FUN_141e59210; FUN_141e570d0 virtual call (*(*plVar4+8)), FUN_141e571b0, map insert param_1+0xc8 — [PROVEN (xrefs)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:162
- .bfg = binary twin of .cfg (airship.cfg 86,544 B vs .bfg 211,176 B); field list not decoded — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:171
### Old: .brp (3,424 files, 17,465,765 B, binary) (READER-UNREAD-FORMATS.md)
- FUN_141e919c0 replaces ".prp" (0x1451127f0, lea 0x141e919f8) -> ".brp" (0x145202a88, lea 0x141e919e3) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:217
- Loader FUN_141e91ed0: FUN_141f78490(...,1,...,0x60,0) async request; on completion FUN_141e0f390 and FUN_141ceeaa0(param_1+0xb8,...) red-black tree insert keyed by 64-bit id — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:218
- Caller FUN_141ddf610 (+0x1e7) called from FUN_141da6d90 (+0x187) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:222
- Contents Prop/ProbeGrid [Dimensions, GridOriginRS, VoxelSizeRS] + Occlusion per voxel, Prop/LowPolyData; dirt_01.brp ASCII runs Prop|Data|ProbeGrid|GridOriginRS|Dimensions|VoxelSizeRS; probe grid feeds CSessionProbeGrid — [PROVEN (shipped bytes) / consumer LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:205,227
### Old: .fc (2,017 files, 64,914,725 B, text <DummyRoot>) (READER-UNREAD-FORMATS.md)
- Reader FUN_140cab680: FUN_140cbb400(.., "DummyRoot" 0x1451129c0, param_1+0x2c8); SplineData 0x1451129d0 bracket FUN_140ce7230 (param_1+0x330); FeedbackDefinition 0x1451129a8 bracket FUN_140cc91f0 (param_1+0x340) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:260
- Path-set builders FUN_140ca8960, FUN_140cadec0 (lea 0x140ca8c88, 0x140cadf88 -> ".fc" 0x1451127e0) also reach .cfg, .prp, .ifo — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:261
- Debug strings ".fc file exists<br>" 0x145120308, ".fc file does not exist<br>" 0x145120380 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:285
- Contents: Groups of Dummies with Position/Orientation/Extents (e.g. animal_0 at (-0.182953,-0.351562,0.154986)); feedback definition — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:274
### Old: .rdp (307 files, 54,715,740 B, text <FrameCount>) (READER-UNREAD-FORMATS.md)
- Reader FUN_141edac80: FUN_1400903e0 FrameCount 0x14520e578 (+4); FUN_140090960 FrameTime 0x1450c5910 (+8); MaxScale 0x14520e4a0 (+0x10); FUN_140077d90 Looped 0x1451127e8 (+0xc); also SelfOcclusion 0x14520e4b0, Lighting 0x14515fb68, DoSort 0x14520e4c0, Invincible 0x14520e4c8, MaxSH 0x14520e078, Center 0x1451c1460, Extents 0x1451129e0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:311
- Leading 'R','D','M' (param_3>=3) sends buffer to FUN_1442872f0 + FUN_144287460 .rdm reader; else XML path — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:312
- ".rdp" 0 ASCII / 0 UTF-16 hits in 430,808,600-byte exe; selected by content — [NOT FOUND (scan)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:335
- lightning_loop_v01.rdp: FrameCount 141, FrameTime 33.333332, Looped 1, ParticleCount 24, MaxScale 0.401433, Materials (ViewAligned, Additive, Refractive, LineType, MovieFPS, MovieTexPath), CDATA arrays P_Starts, P_Ends, P_Materials, T_Positions, T_Rotations, TotalTickCount 1206 — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:327
- FUN_141edac80 call site — [UNKNOWN (only .pdata)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:566
### Old: .a7me (258 files, 169,564 B) (READER-UNREAD-FORMATS.md)
- AnnoEditorLevel manifest (FileVersion 3, Dimensions 128x128, ChunkSize 64x64, Chunks columns) — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:367
- a7me, .a7me, AnnoEditorLevel: 0 ASCII and 0 UTF-16 hits in exe — [NOT PRESENT (exhaustive scan)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:381
### Old: .fxo (56,832 files, 9,202,344,272 B) (READER-UNREAD-FORMATS.md)
- Footer [0x0fb8][0x10c8][8][0xfffffffd]; payload starts with define names AA_SAMPLES, DIRECTX11, DISABLE_EYE_ADAPTATION, DISABLE_GLOBAL_ILLUMINATION, DS_VERSION, DX_VERSION — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:419
- Cache indexer FUN_141e9b580 (lea 0x141e9b5c2 -> ".fxo" 0x14520b868, map insert param_1+0xe0); entry readers FUN_141e9c410, FUN_141e9ca70, FUN_141e9d350, FUN_141e9d6e0 (leas 0x141e9c81b, 0x141e9d021, 0x141e9d3c6, 0x141e9d756); L"%hs_%hs_%hs" preceding literal; glob L"*.fxo" 0x14520bb12 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:428
- FileDB v3 EffectFile root: GlobalDefines/LocalDefines, Shaders (name, stage, SourceHash, ByteCodeSize, ByteCode DXBC), render/sampler states, cbuffers, Techniques/Passes, DX12 RootSignature — [LEAD (old doc; via ShaderAudit)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:435
- Contradiction: verdict "NOT NEEDED, compile .fx sources with DXC" conflicts with AGENTS.md §5 (bind compiled .fxo, no hand HLSL) — [LEAD (superseded policy)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:447
### Old: .wem / .bnk (audio) (READER-UNREAD-FORMATS.md)
- .wem RIFF/WAVE fmt wFormatTag 0xffff Wwise Vorbis; CAkIOHookBlockingImpl::Open 0x14401b400 formats L"%u.bnk" / L"%u.wem" (literal 0x1454993a4, near "rdse::CSoundEngine::Init"); AK::SoundEngine::LoadBank 0x1449e9c00, 0x1449e9d00; PrepareBank 0x1449ebbc0, 0x1449ebcb0; L"%u.bnk" 0x14549936c; immediate ".bnk" at 0x144a0cd4c (mov [r15+rbx],0x6b6e622e); ".bnk" + "Bus ID %i not found in Init bank." 0x144f79914 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:466,516
- .bnk BKHD (len 0x14, version 0x87), DIDX, DATA, HIRC — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:507
- Sound engine init region 0x1454993d0 (L"%u.bnk", "rdse::CSoundEngine::Init") — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:474

### Old: .ctt height-page format (src T/RD3D-TERRAIN.md)
- ChunkLoadCTT 0x141dcf910 checks magic 0x5454435f "_CTT" in blob at cell+0x38, calls DeserializeCTT 0x141dd11e0 with cell+0x58 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TERRAIN.md:392-395
- Delta 0x30: +0x00 w (tag DAT_14509636c), +0x04 h (tag DAT_14512aaac), +0x08 count, +0x10 vector<u8> map (tag DAT_145202ba4 "Data"), +0x28 ScaleFactor, +0x2c QuantBits (FileDb "QuantBits", default 8) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TERRAIN.md:428-440
- Loader: nLevels = deltas/0x30; only accepts >2 (exactly 3 deltas + 1 base); Pages.resize(n+1) via FUN_141e069c0; Pages.back() = Downsampled int16; Pages[k].data[i] = (u16)delta[k].map[i] << 8; ScaleFactor[k] -> +0x70+4k, QuantBits[k] -> +0x7c+4k — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TERRAIN.md:442-462
- Layout: Downsampled int16[w0>>3][h0>>3]; Deltas[3] {int32 w, int32 h, u8 map[w*h], float ScaleFactor, int32 QuantBits}; Pages 0..2 full/half/quarter u16 = map<<8; Pages[3] int16 downsampled — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TERRAIN.md:464-471
- Reconstruction "empirically verified, given as ground truth, not re-derived": fine_raw = -32768 + upsample(Downsampled) + sum_levels (delta_byte - 2^(QuantBits-1)) * ScaleFactor / 2^QuantBits, 1/256 units, coarsest-first; page origin (pageX*PageSize - HeightPageBorderTexels, ...) — [LEAD (old doc, unconfirmed; not exe-derived)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TERRAIN.md:473-480
- Writer 0x141dd2540 exact inverse; 0x141dd00d0 chooses .dds vs .ctt per ChunkLevels enabled (this+0x65), name "%ls%d/%d%s%d%s"; roots "/normalmaps/", "/tintmaps/" — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TERRAIN.md:482-485,166-167

### Old: .fxo container (FileDB v3)
- .fxo is a FileDB v3 document: EffectFile / GlobalDefines/None [Name,Value]; LocalDefines/None [Name]; Shaders/None [Name, Values, Type, Type, NextType, SourceHash, ByteCodeSize, ByteCode]; RenderStateBlocks/None [Name]+States/None [Type,Value]; SamplerStateBlocks/None same; Local/GlobalResourceConstants; Local/Global/TemplateConstantBuffers; Techniques (Passes, VertexShader, PixelShader, RenderTargets0..7, StateBlocks, ConstantBuffers); RootSignature (RootSignatureName, RootFlags, TableType, Ranges, Visibility, Register, Space, ShaderRegister, RegisterSpace, ResourceStates) — [LEAD (old doc, unconfirmed)] game data — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/SHADER-DECODE.md:39
- ByteCode is DXBC; SourceHash links to .fx/.fxh; define table includes DIRECTX12/DIRECTX11, DX11 and DX12 variants separate entries — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/SHADER-DECODE.md:60
- Example data/shaders/cache/1322b0ad...fxo (882,408 B): 62 shaders, 732,848 B bytecode, stages gs/ps/vs, 25 defines (AA_SAMPLES=8, DIRECTX12, DISABLE_EYE_ADAPTATION=1, DS/FX/GS/HS/PS/VS_VERSION=51, DX_VERSION=120, HDR_ENABLED, MSAA_ENABLED=1, PREZ_NORMAL_RT_ENABLED, RD_FX_VERSION=0_131, SHADER_AA_SAMPLES=2, SHADER_LEAN=1, SHADER_QUALITY=1, USE_COMPLEX_LIGHTING, *_max=*_5_1, SKINNING_ENABLED, ADJUST_TO_TERRAIN_HEIGHT), 2,848 nodes; shaders vsGhost, psGhostDepth, psGhostSolid, gsGhostLines, psGhostLines, psDiffuseHighlight, vsConstructionShadow ...; 62/62 disassemble with fxc — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/SHADER-DECODE.md:66
- cbGhost: cGhostParam0..3[4] at 0/64/128/192 (Param0 unused); cbCamera: cCamPosition 0, cMtxViewProj 336 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/SHADER-DECODE.md:88
- 56,832 live .fxo files in install — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/SHADER-DECODE.md:111
- No Anno-specific .fxo decoder exists; FileDBReader has 21 interpreters, none for .fxo — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/tools/SHADER-DECODE.md:16
### Old: Container and reader status (gap ledger 2026-11-27)
- file.db -> .rda: 792-byte header, 560-byte members, nested by content; 442,067/442,067 verified — [LEAD (old doc, unconfirmed); ledger 'proven'] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:13
- FileDB v2/v3 dialect A {u32 len, u16 tag, u16 0}, trailer -2/-3 (3,621 records byte-exact); FileDB v1 dialect B u16 tag, LEB128 len, two name tables, u32 at end-4 (6/6 samples) — [LEAD (old doc, unconfirmed); ledger 'proven'] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:14
- Root gamedata.data opener 0x14072f230; island document CTerrainIsland::SerializeBinary 0x141dd6890 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:16
- Typed field readers: string 0x140077b40, file 0x140077c70, int 0x1400903e0, float 0x140090960, bool 0x140077d90, float-with-default 0x140099ae0 (incl. fixed-point x1/4096 and Direction/LastDirLogic deg->rad), child 0x14008c250 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:18
- PseudoXML (.cfg .prp .ifo .rdp .fc): CDATA arm 0x14008dfe0, escape table 0x14005cee0 (& < > [ ] -> &#38; &#60; &#62; &#91; &#93;), string accessor 0x14008a830 (+0x91 direction) proven; leads: tree builder FUN_14008c860, tokenizer FUN_14008eb40, CDATA test 0x14008f00c CMP R15D,0x6 — [PROVEN per old doc (partial) / LEAD for walker] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:19
- No shipped .cfg (7,927), .prp (3,405), .ifo (10,206), .fc (2,017) contains '&#' — [LEAD (old doc, unconfirmed)] data scan — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:20
- CORRECTED 2026-12-25: the .rdm reader is 0x142397ba0 -> 0x144287460; older text: - .rdm reader in obfuscated .text1 — exe reader MISSING — [NOT FOUND] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:21
- PHX record grammar, PNG decoders MISSING; session vtable+0x68 callback (island document reader) MISSING — [UNKNOWN] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:22
- .bfg: 7,839 v2/v3 (302.9 MiB) + 46 v1 (0.2 MiB) by trailer; baked voxel lighting (Occlusion, Irradiance*, Voxel*, DamageImpacts) + LowPolyData (mesh, materials, texture sets, atlas); 7,848 .cfg/.bfg pairs — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:24
- file.db per-field decoder in exe, checksum.db layout, imageinfos.dat key names, per-extension loader for .dds/.rdp/.ifo MISSING; 2052503.sp unknown — [UNKNOWN / NOT FOUND] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:26
### Old: .cfg object configs
- ConfigType table (31) 0x145f047c0, list reader 0x141c98090, factory 0x141e5a9f0, base serializer 0x141c96fc0; 20 per-type serializers proven + 6 inferred, fields cover 19 types (7,927 files, 261,955 nodes) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:36
- MODEL, DECAL, CLOTH, BILLBOARD serializers MISSING (FUN_141c9f530 lead); MATERIAL shader parameters (209 tags incl TerrainAdaption, ADJUST_TO_TERRAIN_HEIGHT, VERTEX_COLORED_TERRAIN_ADAPTION, *_ENABLED, cModel*Tex) not read by MATERIAL serializer; MATERIAL parameter block 0x141ec99b0/0x141ecd7f0 — [UNKNOWN] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:39
- ShaderID -> effect: records {u64 id, char* name, wchar_t* path} stride 0x18 at 0x145f246d0 (accessors 0x141c9f480, 0x141c9f4a0); 0 cloth, 1 decal_pbr, 2 decal_terrain (DECAL) / model_glass (MODEL) by owner, 4 model_volume_cutout, 5 model_cutout, 6 model_decal, 7 model_water, 8 model_pbr, 9 model_frame_cycle, 14 Icon, 16 model_planet, 17 model_planet_water, 18 Low-Poly; open: 0 (no record), 2 ambiguity, 14/18 unconfirmed — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:42
- model_glass recipe from shipped source: FORCE_ALPHA_BLEND (:29), premultiplied sbModelGlassAlpha (:231-252), alpha = lerp(mean(fresnel),1,opacity) with cGlassReflectivity F0 (:9-23, :208-211), WATER_REFRACTION_ENABLED (:46) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:41
- SEQUENCE Track, MAIN AdditionalData, LIGHT Width/Height/NoFog/DoubleSided MISSING; .cfg+.bfg merge leads OptimizeFileConfig 0x141df5130, CLowPolyData::Add 0x141cd9050 — [UNKNOWN] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:43
- BONELINK: .rdm joints are inverse bind poses; mirrored joints open — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:45
- VISIBILITY/DAMAGE condition bits: creation-time mask 0x141064f09 -> OBJECT_SET_CONDITIONS (0x50) poster 0x141c58f00 mask 0xffffffff (Mesh/Conditions); gameplay producers 0x140ad76c0 (call 0x140ad782d) and 0x140ad7b60 (bit 1<<cl, call 0x140ad7d7c; other arm OBJECT_DELETE 0x4a) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:47
- DAYNIGHT_TRANSFORM reader 0x14f91acf0; effect MISSING — [UNKNOWN] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:51
- Decal mesh grid rule 0x141e6a490 (exe HAVE) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:58
- MODEL ADJUST_TO_TERRAIN_HEIGHT adapt mode 1: y + h(xz) - objectY (functions_terrain.fxh:295-305); ABSOLUTE/VERTEX_COLORED variants and 6.9 fixed-point objectY clamp open — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:116
- DISABLE_GLOSS_FACTOR in model_pbr.fx:8, model_decal.fx:10, prop_simple_pbr.fx:23 (skips model_common.fxh:532-535); MODEL_CULL_MODE CCW (model_common.fxh:21-22/:678) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:115
### Old: Textures and shaders (ledger)
- Engine DDS header reader + EFormat<->DXGI tables 0x141db9090, 0x1451f5920, 0x145f04a70; verbatim block upload 0x141d3def2, 0x141d3e011, 0x141d3e1b1 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:209
- .fxo cache name rule hash1/hash2/hash3: 8,736/55,104 reproduced, 58 families; 18 bytecode-less layout families -> constant headers; global define state machine +0x50/+0x68; predefined render-target formats not in .fxo nor pso_cache.xml — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:215
- terrain_compress.fx BC5 layout OPEN — [UNKNOWN] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:214
- .rdm: descriptor interpretation/second C, packed-vector rule, skin W/I/skeletonIndex, exportInfo .rmp classifier MISSING; multi-sub-mesh meta records (kontor_colony01_01_lod0..2) — [UNKNOWN] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:185
- .rdp document reader FUN_141edac80; parser identity c860 vs c420 OPEN — [UNKNOWN] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:201
- PHX header parse 0x1441034c0, kind dispatch 0x1441037a0 (19 kinds); class descriptors .rdata 0x145F26748..0x145F2B3A8 (6,357 files) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:314


### Old: `.cfg` ConfigType loader (exe)
- ConfigType name table: 31 `char*` at `0x145f047c0`: ROOT 0, FILE 1, MODEL 2, CLOTH 3, PROPCONTAINER 4, PARTICLE 5, BILLBOARD 6, DECAL 7, LIGHT 8, COLLISION 9, SEQUENCE 10, MAIN 11, MATERIAL 12, ANIMATION 13, COLLISIONSHAPE 14, PROP 15, LOD_TRANSFORM 16, ANIMATION_TRANSFORM 17, DAMAGE_TRANSFORM 18, DESTRUCTION_TRANSFORM 19, COLOR_TRANSFORM 20, BONELINK_TRANSFORM 21, OBJECTLINK_TRANSFORM 22, ORIENTATION_TRANSFORM 23, PHYSICS_TRANSFORM 24, VISIBILITY_TRANSFORM 25, DISTANCESCALE_TRANSFORM 26, RENDERFLAG_TRANSFORM 27, DAYNIGHT_TRANSFORM 28, UNEVENTERRAIN_TRANSFORM 29, WATERWAVE_TRANSFORM 30 — [PROVEN (old doc "CONFIRMED", ptrstr)] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:147
- Which of those kinds the shipped files use, counted in all 7,927 `.cfg` (2026-12-26): PROP 52,253, ORIENTATION_TRANSFORM 41,129, ANIMATION 37,200, SEQUENCE 27,767, MATERIAL 27,591, MODEL 19,603, FILE 12,944, PROPCONTAINER 9,248, MAIN 7,927, PARTICLE 5,869, VISIBILITY_TRANSFORM 4,309, DECAL 3,573, COLOR_TRANSFORM 3,414, LIGHT 1,917, ANIMATION_TRANSFORM 1,429, CLOTH 1,251, BONELINK_TRANSFORM 1,243, DAYNIGHT_TRANSFORM 1,199, DAMAGE_TRANSFORM 609, DISTANCESCALE_TRANSFORM 480, UNEVENTERRAIN_TRANSFORM 417, COLLISION 352, OBJECTLINK_TRANSFORM 226, BILLBOARD 5 (hacienda `storage_module_01`, three laboratories, `celebration_ornament_annoversary`; all five have 0 points and 0 colours, so there is nothing to draw). In no file: LOD_TRANSFORM, DESTRUCTION_TRANSFORM, PHYSICS_TRANSFORM, WATERWAVE_TRANSFORM and RENDERFLAG_TRANSFORM; these need no reader in the viewer - [PROVEN, by counting]
- `<Config>` list reader `0x141c98090`: its read arm (`+0x91`) reads `<ConfigType>` and matches it against the table (`0x141c98388..0x141c983fc`). It then calls the factory `FUN_141e5a9f0(registry, index, owner)` and `vtable[+0x38](obj, archive)` — [PROVEN (old doc CONFIRMED)] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:148
- Factory `0x141e5a9f0` = `switch(index)` with per-type pools (registry offset / object size): ROOT `+0x37b0`/0x158, FILE `+0x3820`/0x98, MODEL `+0x3a18`/0x1a0, CLOTH `+0x3a88`/0x100, PROPCONTAINER `+0x3af8`/0x98, PARTICLE `+0x38c8`/0x118, BILLBOARD `+0x39a8`/0xe8, DECAL `+0x3bd8`/0x110, LIGHT `+0x3938`/0xf8, COLLISION `+0x3b68`/0x78, SEQUENCE `+0x3c48`/0x60 — [PROVEN (old doc CONFIRMED)] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:149
- Shared base serializer `0x141c96fc0`: the read arm matches `<ConfigType>` to the table; the write arm writes `table[vtable[+8]()]`. It has 28 callers, which are the per-type serializers — [PROVEN (old doc CONFIRMED)] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:150
- The `.bfg` binary twin stores `ConfigType` as the index, e.g. `3rd_party_questobject_lighthouse.bfg` `Config/Models/Config/ConfigType = 2` (MODEL) — [PROVEN (game data)] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:151
- Rule: vtable slot `+0x38` holds the per-type serializer and slot `+0x8` returns the type index. Field readers: string `0x140077b40`, file `0x140077c70`, int `0x1400903e0`, float `0x140090960`, bool `0x140077d90` — [PROVEN (old doc CONFIRMED)] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:153-155
- FILE: serializer `0x141ca1540`, vtable slot `0x1451ee8c8`, getter `0x1400d0b60 MOV EAX,1`; fields Name s, FileName f, AdaptTerrainHeight b — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:157
- PROPCONTAINER: `0x141cbea50`, slot `0x1451ede48`, getter `0x1402b0f00 MOV EAX,4`; Name, VariationEnabled b, VariationProbability i, AllowYScale b, AdaptTerrainHeight b — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:158
- PARTICLE: `0x141cb6070`, slot `0x1451ee420`, getter `0x140401930 MOV EAX,5`; Name, FileName, TimeScale, WindImpact, ReceiveShadows, SoftParticlesEnabled, EarlyPass, IsEmitterBound, UseDepthBias, UseVeryHighDepthBias, AdaptTerrainHeight, DelayFadeOut, AlwaysVisible, DarkenAtNight, Color (reader `0x141c240f0`), Alpha, TextureAtlas — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:159
- LIGHT: `0x141ca2c40`, slot `0x1451ee770`, getter `0x1407d1d60 MOV EAX,8`; Type i, Name, Diffuse.rgba, Range, Falloff, Theta, Phi, CastShadows, Volume, GraphDuration, ColorGraph, LightTexture, ClusteredShading, BaseOffset, TextureVolume, LensFlare, AdaptTerrainHeight — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:160
- COLLISION: `0x141c949a0`, slot `0x1451ef548`, getter `0x1407d2170 MOV EAX,9`; Name, AdaptTerrainHeight, CollisionType, Extents.xyz, Length, Radius — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:161
- SEQUENCE: `0x141cc8330`, slot `0x1451ecae0`, getter `0x1401e3d60 MOV EAX,0xa`; SequenceID i, Looped b, Speed r, DisableEffects b, RestartEffects b — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:162
- MAIN: `0x141cc5e30`, slot `0x1451ee5d0`, getter `0x1407d3510 MOV EAX,0xb`; RenderPropertyFlags, SimplygonFlags, Center.xyz, Extent.xyz, Radius, Mass, Drag, MeshCenter.xyz, MeshExtent.xyz, MeshRadius. A second slot `0x1451ed9a8` returns 0 — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:163
- MATERIAL: `0x141ca8e70`, slot `0x1451ee568`, getter `0x140842c20 MOV EAX,0xc`; Name, ShaderID i, ShaderIndex i, VertexFormat s, NumBonesPerVertex (reader `0x141c24310`) — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:164
- ANIMATION: `0x141c8ba80`, slot `0x1451effd0`, getter `0x1407d36a0 MOV EAX,0xd`; FileName f, LoopCount i, Scale r — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:165
- COLLISIONSHAPE: `0x141c95020`, slot `0x1451ef4e0`, getter `0x1407d4610 MOV EAX,0xe`; Name — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:166
- PROP: `0x141cba7b0`, slot `0x1451ee2d0`, getter `0x1407d4af0 MOV EAX,0xf`; FileName, Position.xyz, Rotation.xyzw, Scale.xyz, Flags i — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:167
- LOD_TRANSFORM: `0x141ca3cd0`, slot `0x1451eec78`, getter `0x1401ed2b0 MOV EAX,0x10`; Conditions, MinLODLevel i, IsDistanceDependent b — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:168
- DESTRUCTION_TRANSFORM: `0x141ca0420`, slot `0x1451ef160`, getter `0x1407d4c90 MOV EAX,0x13`; Conditions, Params — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:169
- COLOR_TRANSFORM: `0x141c95780`, slot `0x1451ef390`, getter `0x140841b70 MOV EAX,0x14`; Conditions, ApplyAlways, StartInvisible, State{Color.rgba, Time, Condition, Multiply} — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:170
- ORIENTATION_TRANSFORM: `0x141cb3630`, slot `0x1451ee118`, getter `0x1407d3730 MOV EAX,0x17`; Conditions, Position.xyz, Rotation.xyzw, Scale r — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:171
- PHYSICS_TRANSFORM: `0x141cba480`, slot `0x1451ee268`, getter `0x1401ed3a0 MOV EAX,0x18`; Conditions — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:172
- VISIBILITY_TRANSFORM: `0x141ccb370`, slot `0x1451ecf88`, getter `0x1409e09f0 MOV EAX,0x19`; Conditions, AnimationTime r, AnimationMode — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:173
- RENDERFLAG_TRANSFORM and UNEVENTERRAIN_TRANSFORM share serializer `0x141cbf1f0`; slots `0x1451edde0` / `0x1451ed128`; getters `0x1407d5a70 MOV EAX,0x1b` / `0x1407d3790 MOV EAX,0x1d`; Conditions, Flags i — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:174
- WATERWAVE_TRANSFORM: `0x141ccb850`, slot `0x1451ec610`, getter `0x1407d6f60 MOV EAX,0x1e`; Conditions, WaterWaveVisibility — [PROVEN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:175
- Getter `0x140068c00 XOR EAX,EAX` (index 0 / base) sits behind `0x141c99d40` (MaterialLODInfos), `0x141c9b7c0`, `0x141cca630` (Conditions only) and the base `0x141c96fc0` slot `0x1451efa70`. Their concrete types are NOT FOUND — [NOT FOUND] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:177-179
- Assigned by field content only (vtable slot in `.text1`, unresolved): `0x14f914ad0` BONELINK (Conditions, ModelID, SkeletonID, BoneID); `0x14f918080` DAMAGE (Conditions, StartDamage, EndDamage, StartScale, EndScale); `0x14f91acf0` DAYNIGHT (Conditions, FadeTime, ApplyRandomOffset, TimeSlice); `0x14f91dfb0` DISTANCESCALE (Conditions, ScaleStart/End, DistanceStart/End); `0x14f920a60` OBJECTLINK (Conditions, ModelID); `0x14f9141c0` (Conditions, Rotation.xyz, RotationSpeed, Oscillation, Spring*, Alignment) is the ANIMATION_TRANSFORM candidate — [INFERRED] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:181-186
- Census of the shipped `.cfg` files with viewer `--cfg-audit` (`src/IslandEditor.Viewer/EngineConfig/`): 7,927 documents, 261,955 config nodes. PROP, ORIENTATION, ANIMATION, FILE, PROPCONTAINER, PARTICLE, VISIBILITY, COLOR, COLLISION, UNEVENTERRAIN, BONELINK, DAYNIGHT, DAMAGE, DISTANCESCALE and OBJECTLINK (52,253 … 226 nodes) have 0 unread tags. ANIMATION_TRANSFORM (1,429 nodes) has 0 unread after adding `0x14f9141c0` (its 11 fields = the 11 shipped tags) — [PROVEN (game data census)] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:190-197
- Unread tags: SEQUENCE (27,767 nodes) `Track` 40,828 (a nested list, reader not traced); MAIN (7,927) `AdditionalData` 651; LIGHT (1,917) `Width`/`Height`/`NoFog`/`DoubleSided` 133 each (a light subtype, not traced) — [UNKNOWN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:198-200
- MATERIAL (27,591 nodes) has 209 unread tags (`TerrainAdaption`, `ADJUST_TO_TERRAIN_HEIGHT`, `VERTEX_COLORED_TERRAIN_ADAPTION`, `cDiffuseColor.*`, `*_ENABLED`, `cModel*Tex`, …). These are shader parameters/defines read by another path, which is not found — [NOT FOUND] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:201
- Serializers NOT FOUND for MODEL (19,603 nodes; `Name`, `FileName`, `IgnoreRuinState`, `MaterialLODInfos`, `Transformer`), DECAL (3,573), CLOTH (1,251) and BILLBOARD (5). They are not among the 28 base callers and likely chain through a parent class (FILE/PROPCONTAINER pattern) — [NOT FOUND] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:202-203,261-262
- Contradiction: the DECAL reader `FUN_141c9f530` (called "DECAL node reader" in the old ANNO1800-CFG-DECALS.md) is not among the 28 callers of `0x141c96fc0`. Open: whether it is the DECAL serializer reached through a parent, or a decal consumer. Lead: search refs to `0x141c9f530` for a vtable `+0x38` slot whose `+0x8` getter returns 7 — [UNKNOWN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:249-252
- Contradiction: MODEL count 19,603 (engine `<Config>` list reader only) vs 20,824 (`audit/READER-PRP-2026-11-10.md`). The difference of 1,221 is a counting scope. The engine-table loader gave output identical to the previous reader on 7,927/7,927 files — [INFERRED] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:253-257
- How `.cfg` and `.bfg` combine: the `.bfg` has `ConfigType`, `ProbeGrid` and `LowPolyData` but no `FileName`. Candidate functions `0x141e5ed70` / `0x141e5edf0` are not analysed (decompile was in `%TEMP%\claude\fdb-trace\bfg.c`) — [UNKNOWN] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:263-264
- `rd3d::OptimizeFileConfig` `0x141df5130` sits right after `0x141df4970`, the fourth user of the ConfigType table (`0x141df4b18`), so the `.bfg` may be this optimizer's shipped output. Related names: `rd3d::CLowPolyData::Add` `0x141cd9050` (the `.bfg` LowPolyData block) and `rdsdk::CResourceHandler::LoadResourceDirectImpl` `0x141f78c80` (the generic load the `.bfg` path is handed to). Names come from `docs/anno1800/readers/data/ENGINE-NAME-FUNCS.tsv` (.pdata) — [INFERRED] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:265-269
- **The readers of MODEL, CLOTH, BILLBOARD and DECAL are found (PROVEN, installed exe, 2026-12-26; corrects "Serializers NOT FOUND for MODEL ..." and the DECAL line above, and the next one).** All four call the reader of their parent class `0x141c99d40` first (slot 7 of table `0x1451ef8a0`), which reads three lists of `<Config>` (`+0x18`, `+0x30`, `+0x48`; the last are the materials) and `MaterialLODInfos` (`+0x60`). Which is which tells slot 1 of their table (their number in the names at `0x145f047c0`):
  - MODEL, 2: table `0x1451ee458` (`0x140401a50`), reader `0x141cb04b0`: `Name`, `FileName`, `IgnoreRuinState` and one more list of `<Config>`.
  - CLOTH, 3: table `0x1451efdf0` (`0x140401a60`), reader `0x141c931b0`: `Name`, `FileName`, `AdaptTerrainHeight`, `UniqueSimulation`, `AllowLocalWind`, `LocalWindDirection`, `WindStrength`, `Gravity`, `LineSize`, `CollisionIndex`.
  - BILLBOARD, 6: table `0x1451f0258` (`0x1401b8630`), reader `0x141c8ea80`: `Name`, `Points`, `Colors`.
  - DECAL, 7: table `0x1451ef298` (`0x1407c6580`), reader `0x141c9f530`: `Type`, `Name`, `Extents`, `TexCoords`, `OnStreets`, `FadeDuration`, `HasDetails` and the other `Detail...` tags.
  - Which material each part of a mesh level has by `MaterialLODInfos`, and who asks: `docs/anno1800/engine/managers/ANNO1800-OPTIMIZATION-MAP.md`, 2.1.
- `0x141c99d40` (MaterialLODInfos, getter 0) is a method of `rd3d::CConfigMaterialTransformData`; `ValidateMaterialNames` `0x141c9a070` is its neighbour — [INFERRED (name table only)] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:270-271
- A `.cfg` is a full scene graph: `fuel_station_test.cfg` (135,867 B) has 318 ConfigType nodes: MAIN → 7 FILE containing 9 MODEL, 14 MATERIAL, 87 PROP, 84 PROPCONTAINER, 1 DECAL, 2 LIGHT, 2 PARTICLE, 2 SEQUENCE, 105 ORIENTATION_TRANSFORM, 4 VISIBILITY_TRANSFORM — [PROVEN (game data)] — src: Old docs/anno1800/audit/RDA-DATA-12-22.md:492
- Shipped MAIN `RenderPropertyFlags` samples: 131456 (`3rd_party_01.cfg`), 134348928 (`cultural_01_module_01.cfg`, `construction_site.cfg`, `bench_01.cfg`), 201458304 (`airship.cfg`). `hacienda_ornaments_arcade_01.cfg` adds `SimplygonFlags 0` — [PROVEN (game data)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:811; Old docs/anno1800/audit/RDA-DATA-12-22.md:231,666,1126; Old docs/anno1800/audit/RDA-DATA-23-33.md:107,275
- `3rd_party_01.cfg` MATERIAL sample: ShaderID 8, VertexFormat `P4h_N4b_G4b_B4b_T2h`, `METALLIC_TEX_ENABLED 0`, `cMetallic 0`, `cAmbientOcclusion 1`, `cUseTerrainTinting 0`, `cUseTerrainGrit 0`, `SEPARATE_AO_TEXTURE 0`, `NIGHT_GLOW_ENABLED 0`, `DIFFUSE_ENABLED 0`/`NORMAL_ENABLED 0` with `default_model_*` fallbacks, `cDiffuseColor 0.85`, `cGlossinessFactor 1`, `cAlphaRef 0.5`, `cOpacity 1` — [PROVEN (game data)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:810-819

### Old: MATERIAL ShaderID -> model effect (data-side)
- Matched by a distinctive define declared in exactly one shipped `data/shaders/fx/model_*.fx`:
  - ShaderID 6 (619 materials): `TEXTURE_ATLAS_ENABLED` → `model_decal.fx`
  - ShaderID 9 (2): `FRAME_BLEND_MODE` → `model_frame_cycle.fx`
  - ShaderID 7 (217): `FLOW_MAP_ENABLED`, `cWater*Tex` → `model_water.fx`
  - ShaderID 4 / 5 (16 / 575): `CUT_OUT_TERRAIN` → `model_cutout.fx` / `model_volume_cutout.fx` (which is which is not split)
  - ShaderID 16 (1): `PLANET_ENABLED` → `model_planet.fx`
  - ShaderID 17 (5): `FOAM_ENABLED` → `model_planet_water.fx`
  - ShaderID 8 (20,611): general set → `model_pbr.fx` (the default family)
  - ShaderID 0 (1,263): `cCloth*Tex` → cloth effect
  - ShaderIDs 1, 2, 14, 18 (3,506 / 165 / 162 / 449): not matched
  - This is a data match, not the engine's table — [INFERRED] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:223-239
- `model_decal.fx`: `#define FORCE_ALPHA_BLEND`, `USE_ALPHA_REF` commented out (:2-3); technique `sbModelDecals` = `ZWriteEnable FALSE` + `PREMULT_ALPHA_BLEND_STATES` (:76-80); `ApplyDepthBias(…, 0.01)` (:57). The viewer draws ShaderID 6 MODELs in a blended decal pass (`PropModel.ModelDecal`). Before that it alpha-tested them at 0.3 with depth write, which drew the harbor dirt stains (`landscape/terrain/decals/harbor/*.cfg`, `plane.rdm`) as dark speckles — [PROVEN (shipped .fx source); viewer mapping INFERRED] — src: Old docs/anno1800/engine/ANNO1800-CFG-CONFIG-DISPATCH-2026-11-27.md:241-245

### Old: File magics / container formats (from bytes)
- `.a7m`, `.a7t`: magic `52 65 73 6F 75 72 63 65 20 46 69 6C 65 20 56 32 2E 32` = `Resource File V2.2` (same family as `.rda`); the container holds `gamedata.data` + `rd3d.data` — [PROVEN (game data)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:214; Old docs/anno1800/audit/RDA-DATA-23-33.md:548
- `.a7minfo`, `.a7tinfo`: FileDB v1, first bytes `08 00 00 00 01 80 00 00` — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:215; Old docs/anno1800/audit/RDA-DATA-23-33.md:550
- `.a7me` / `.a7te`: plain XML `<AnnoEditorLevel>` + CRLF (editor side-car) — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:216; Old docs/anno1800/audit/RDA-DATA-23-33.md:549
- `data/ui/studio/generated/*` (no extension): `50 48 58 53` = `PHXS`, a compiled Phoenix UI scene (`phoenix_gui.fx` is the matching shader). There are also `PHXWI`/`PHXIM`/`PHXEN`/`PHXSC`/`PHXTS` variants. They fail `--doc-tree` (not FileDB) — [PROVEN (magic); meaning INFERRED] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:217,441-443; Old docs/anno1800/audit/file-survey-2026-11-07/file-survey.md:11-16; Old docs/anno1800/audit/RDA-DATA-23-33.md:562
- `.rdm`: `52 44 4D 01` = `RDM\x01`, version field `0x14` (20). Used for meshes and for animation (`portraits/<name>/anim/*.rdm`, `aquarium_work.rdm`). 17 of 200 surveyed files are animation clips ("root+0x04 meta payload is null") — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:218,822-825; Old docs/anno1800/audit/RDA-DATA-23-33.md:344-345; Old docs/anno1800/audit/file-survey-2026-11-07/file-survey.md:270-271
- `.bk2`: `4B 42 32 6A` = `KB2j`, version `0x00090030`, width 0x780 at +0x14, height 0x438 at +0x18, `0x7530` at +0x1C (frame count INFERRED) — [PROVEN magic; +0x1C INFERRED] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:219,494-497
- `.dds`: legacy `DDS_PIXELFORMAT` or `DX10` header. UI atlases are BC7 (`dxgiFormat 98`) with a full mip chain (sample `icon_pruning_material_1_0.dds`: 128×128, 8 mips, dwFlags 0x000A1007, resourceDimension 3, arraySize 0) — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:220,436-440
- `.cfg` / `.ifo` / `.prp`: XML `<Config>`, `<Info>`, `<Prop>`. `.ifo` = `BoundingBox`/`MeshBoundingBox` (`Position`, `Rotation` quaternion, `Extents`) — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:221,820-821; Old docs/anno1800/audit/RDA-DATA-12-22.md:232
- `.fc`: XML `<DummyRoot>` (placement/anchor tree) — [PROVEN magic; meaning INFERRED] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:556
- `.ctt`: magic `5F 43 54 54` = `_CTT`, a compressed texture page. The format is not decoded; the survey decodes it as `ctt>filedb`. Contradiction on its role: "height pages" (RDA-DATA-00-11 §3.7) vs "normal-map pages" (12-22 §13.3; the folder is `normalmaps/<level>/`) — [PROVEN magic; role contradictory] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:551; Old docs/anno1800/audit/RDA-DATA-00-11.md:694-695; Old docs/anno1800/audit/RDA-DATA-12-22.md:1194; Old docs/anno1800/audit/file-survey-2026-11-07/file-survey.md:97
- `.bfg`, `.tmc`, `.brp`: start `00 00 00 00 02 00 00 00 …` (geometry container family); the survey decodes `.bfg`/`.brp`/`.tmc` as FileDB — [PROVEN (magic + FileDB decode)] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:553; Old docs/anno1800/audit/file-survey-2026-11-07/file-survey.md:54,75,301
- `.bnk` `42 4B 48 44` = `BKHD` (Wwise bank); `.wem` `00 04 02 00` (RIFF WAVE); `.png` `89 50 4E 47` — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:557-560
- `data/config/engine/animations.db` (22,576 B): magic `DA 01 00 00 DA 21 90 D3`, custom binary, not FileDB; format not identified — [UNKNOWN] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:190-191,624
- `data/config/engine/imageinfos/imageinfos.dat` (305,856 B, live copy in data33): not FileDB (`--doc` fails). Header `AF D1 58 56 89 8E F6 15`; records begin `01 40 40 00 1C 00 00 00` with a repeated `90 2B 06 00` (405,392). A 28-byte stride is INFERRED from the 0x1C field — [UNKNOWN / INFERRED stride] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:395-398,621-623
- `data/config/defaultstamp/{the_old_world,the_new_world,the_arctic,enbesa}/default/*` (16 files in data27): zlib `78 DA`, inflate to FileDB (314 → 1,616 B) with `RailwayInfos/StreetInfo` rows, i.e. the per-building default street layout — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:250-252
- `data/config/street/*.txt.bin` (e.g. `crossingdecal.txt.bin`, 512 B, magic `00 03 00 03 00 01 00 01`): no reader. `data/config/street/ornamentlake_var.txt` is a text table `S <id> <from> <to> <weight>` — [UNKNOWN (.bin) / PROVEN (text form)] — src: Old docs/anno1800/audit/file-survey-2026-11-07/file-survey.md:59-62; Old docs/anno1800/audit/RDA-DATA-23-33.md:300-301
- `.prp` sample `grass_moderate_01.prp` (985 B): `<Prop><Type>Grass`, VertexFormat `P4h_N4b_G4b_B4b_T2h_C4b_C4b`, `MeshFileName …/grass/rdm/grass_earth_02_lod0.rdm`, AlwaysVisible 0, Indestructible 0, ForceHighResShadow 0, `Materials/Material` with `cPropDiffuseTex …_diff.psd`, `cDiffuseColor 1.1/1.052549/0.953333`, `cAlphaRef 0.01` — [PROVEN (game data)] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:1377-1384
- `.fxo` cache names are three hex hashes joined by `_` (read as shader × define-set × permutation hash) — [INFERRED] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:353-355,1410-1411
- data1 shader set: 89 `.fx` (1,357,107 B), 67 `.fxh` (927,294 B), 12 `.fxb` (FSR1/2 + RCAS, DX11/DX12, fp16/fp32, DXBC magic; 92,576 B), 56,832 `.fxo`. There are no shaders in data12..33 — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-00-11.md:353-358; Old docs/anno1800/audit/RDA-DATA-23-33.md:70-72; Old docs/anno1800/audit/file-survey-2026-11-07/file-survey.md:137

### Old: Shared file families (census)
- Family counts: .dds 160,374 (93,885 outside islands), .wem 70,997, .fxo 56,832, .rdm 23,790, .ifo 10,206 (`<Info><BoundingBox>`), .cfg 7,927, .bfg 7,885 (binary Config, baked voxel GI unconsumed), .brp 3,424, .prp 3,405, .fc 2,017 (`<DummyRoot><hasValue>…<Groups>`), .a7me 258 (`<AnnoEditorLevel>`), .rdp 307, .a7m/.a7minfo 301, .data 695, .tmc 26,339, .ctt 52,547; no island document names .ifo/.bfg/.fc — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:236-255
- Profile GameEngineTextureSet (water foam, noise, noise2, noise3D, underwater height map) and default.pfx unresolved; blue_noise_32_0.dds and data/graphics/effects/brdf/prefiltered_environment_brdf.dds referenced — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/island/ISLAND-REFERENCE-COVERAGE.md:117-123, :257-260
- F2: `0x14006ba80` described as seeded-XOR (`srand(0x71c71c71)` + 16-bit rand) vs checksum when flags&2 — UNRESOLVED — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:347-352
- F16/F19/F20 count disagreements: path-scoped (.cfg 3,360/.prp 1,525/.rdm 10,104/.bfg 3,315/.ifo 4,366 under data/graphics) vs whole index; .fxo 605,409 records incl. 0-byte tombstones vs 56,832 live in data1.rda; 441,373 vs 442,067 live records (694 gap unexplained, likely 695 .data) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:443-475
- Old index: .rda header 0x318, 32-byte block descriptors, 0x230 directory entries; .fxo hash3 = MD5(stem|variant|GlobalDefines|LocalDefines) (8,736 containers/58 families); .rdm read path `0x144287460`→`0x144287560` (`0x144288E80`/`0x144288F40`/`0x144286700`/`0x144289E70`), writers `0x144288360`/`0x144286BE0`, descriptor size table `.xtext 0x1454DAF50`; DDS format decision `0x141db9090`; cbTerrainNode producer `0x141de4da0` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/INDEX.md:58, :88, :191, :195, :211

### Old: Shipped inputs named by the reference tool's 3D editor pipeline (tool data use, not engine consumers)
- Model-config shader ids: BANNER_SHADER = 28 (camera-facing cards / tree crowns), WATER_SHADER = 7 (translucent water parts) — tool classes them as shipped model-config ids — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-EDITOR-PIPELINE.md:259
- Model config parts carry diffuse, normal, color, flow (uv scroll), flipbook (frames, duration), position/rotation/scale, nested `files` (tool recursion cap 4) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-3D-VIEW.md:984
- Grade LUT: EXR named by ambient `<LUTTexturePath>` in data/base/config/engine/ambientsettings/amb_roman_01.xml; 32x32x32 HDR cube; tool PQ-encodes BT.2020 colour *0.02, *(31/32)+0.5/32 before lookup (tool's spec reading, engine unverified) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-EDITOR-PIPELINE.md:501
- Island object marker classes seen by tool: PositionMarker, AudioSpots, Herd, Flock, DummySequenceAsset, StaticBlockingObject, FeedbackGridModifier, MapExitBlocker — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-EDITOR-PIPELINE.md:592
- Ocean `<Water>` constants in amb_roman_01.xml (WaterColorDeep, WaterColorShallow, ScatterColor, ScatterStrength, AbsorptionShallow, ShallowWaterDepth, AbsorptionSmoothness, ViewDepth); RIVER/LAKE constants in tool are typed "from vanilla's objects", not re-measured — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-EDITOR-PIPELINE.md:715
- Tool island export: heights float32 (base64), width, samples_per_tile = 2 (1 when (w-1)//2 > 512), HEIGHT_UNITS = 4.0 reader constant — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-EDITOR-PIPELINE.md:161
- Tool "game_light" Roman-day constants (gamelook SUN_ELEVATION 58, SUN_DIFFUSE, SKY_*, SH9, AMBIENT_FACTOR 0.7, EXPOSURE 0.55) and LOOK2070 have no shipped source (self-declared inferred) — [UNKNOWN] — src: Old docs/anno1800/preview/PREVIEW-EDITOR-PIPELINE.md:719

### Old: Asset XML, .cfg, .prp, .rdm (reference tool readers)
- Asset sources: data/config/game/assets.xml, data/config/dlc_*/assets.xml, addondata/config/balancing/*_assets.xml; templates data/config/game/templates.xml; properties.xml — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:484
- Asset fields: `Template`, `Values/Standard/GUID`, `Values/Standard/Name`, `BaseAssetGUID`; inheritance values = deep_merge(base, own) with empty override not clearing base; template properties as defaults (e.g. MaxHitpoints template 300) — tool semantics, engine unverified — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:471
- 117 cfg vocabulary: DIFFUSE_ENABLED, cModelDiffTex, cDiffuseColor.r/g/b, NORMAL_ENABLED, cModelNormalTex; tool typed shader ids MODEL 8, DECAL 1, CUTOUT 5, PLANT 22, GLASS 6, WATER 7, BANNER 28, FRAME_CYCLE 9, LOD_LEVELS 5 (converter constants, not shipped-read) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:586
- `.prp` tags: MeshFileName, cPropNormalTex/cModelNormalTex, cPropDiffuseTex/cModelDiffTex, cDiffuseColor.r/g/b (tool regex reader) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:602
- `.rdm`: magic 'RDM', 20-byte header b'RDM\x01\x14\x00\x00\x00', consts 'PNGBTCWI', 0xFFFFFFFF; blocks preceded by (count, item_size); pointers absolute, absent = 0; records shorter than engine struct zero-filled, longer cut "as the game copies it" (tool claim) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:619
- `.rdp` (117): tagged text `<Tag>value</>` with CDATA[<u32 len><bytes>]; engine replays stored simulation (tool claim) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:628
- 2070 .cfg structure (m_Config, m_ConfigType MODEL/MATERIAL/EFFECT/FILE/CLOTH/LIGHT/TERRAINDECAL/SEQUENCE/INSTANCING_*) — Anno 2070, out of 1800 scope — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:523
- rd3d/gamedata fields read: `WorldManager/Water` bit grid (land/water) in GameSessionManager — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:233

### Old: maindata census
- 442,067 shipped files, 75.1 GiB, 117 extensions, 40 archives + .a7m members (SequenceCore --find) — [PROVEN] — src: Old docs/anno1800/readers/MAINDATA-CENSUS-2026-11-27.md:3-11
- CONTRADICTION: other docs say 38 archives — [UNKNOWN] — src: Old docs/anno1800/readers/SOUND-INVENTORY.md:5
- Four container dialects: A FileDB stream (gamedata.data root, .a7minfo, .bfg, .brp), B u16-tag stream (.tmc, per-island gamedata.data, .data, .a7tinfo, .mem_bnk, .portraitcam*), PseudoXML (.ifo .cfg .prp .rdp .fc .a7me .a7te .xml .out .html .svg), RDA V2.2 (.a7m, .a7t); classification is a 256-byte header heuristic, only A validated; fxo and one .a7minfo are false positives — [INFERRED] — src: Old docs/anno1800/readers/MAINDATA-CENSUS-2026-11-27.md:14-27
- CONTRADICTION: census lists .a7minfo/.bfg/.brp in dialect A, catalog §9 proves .a7minfo/.bfg/.brp samples dialect B, and §15.1 says 7,839/7,885 .bfg are dialect A, 46 dialect B — [PROVEN] (both sample sets) — src: Old docs/anno1800/readers/MAINDATA-CENSUS-2026-11-27.md:20; Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2233,2733-2735
- Per-family readers: .dds 160,374 PROVEN 0x141db9090 (+sniffer 0x141fa3710); .wem 70,997 LOCATED Wwise CAkIOHookBlockingImpl::Open 0x14401a610/0x14401b400; .fxo 56,832 PARTIAL 0x141e9a040; .ctt 52,547 PROVEN 0x141dcf910 + inflate 0x140166520; .tmc 26,339 PROVEN chain 0x141ddcbe0->0x141ddbe80->0x141e238b0->0x141ddecd0; .rdm 23,790 LOCATED writer 0x144288360; .bfg 7,885 PROVEN; .brp 3,424; .py/.pyc python35.dll; .png 979 LOCATED 0x141fa4590/0x141fa4860; .data 695 (A root 0x14072f230, B inside .a7m); .xml 415 ambient 0x141c70b20, CDATA 0x14008dfe0; .rdp 307 LOCATED 0x14160a920; .a7m 301 PROVEN nested RDA 0x14007e480; .a7minfo 301; .a7t 93; .a7tinfo 93; .bk2 90 bink2w64.dll; .fx 89 ParseDefinesString 0x141eecb50; .fxh 67; .bnk 59; .fxb 12 DXBC — [PROVEN]/[LOCATED as stated per row] — src: Old docs/anno1800/readers/MAINDATA-CENSUS-2026-11-27.md:33-78
- NOT YET (no reader) families: .ifo 10,206, .cfg 7,927, (none) 6,439, .prp 3,405, .fc 2,017, .json 864, .a7me 258, .txt 242, .dectest 143, .a7te 93, .lua 31, .ani 30, .pem 25, .exe 21, .ttf 18 and the remaining small families (full table lines 33-149) — [NOT FOUND] — src: Old docs/anno1800/readers/MAINDATA-CENSUS-2026-11-27.md:39-149
- CONTRADICTION: .fxb count 12 in census vs 287 in catalog §16 — [UNKNOWN] — src: Old docs/anno1800/readers/MAINDATA-CENSUS-2026-11-27.md:78; Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2786
### Old: Small families decoded from bytes
- .fc (2,017) feedback document PseudoXML: DummyRoot, Dummies, Groups, actor sequences, DefaultState — [PROVEN] (data) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2782
- .checksum (14) = 32-char MD5 hex (assets.xml.checksum 4be99e01...) — [PROVEN] (data) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2783
- .a7me (258) AnnoEditorLevel: FileVersion, Dimensions X/Z, Chunks, ScenarioGuid; .a7te (93) same schema at map scale (X 1408/2048) — [PROVEN] (data) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2784-2785
- .fxb raw DXBC (RDEF, SC chunks) e.g. rcas_dx11_fp32.fxb, fsr_dx12_fp16.fxb; .ani RIFF ACON cursor; .pem test certs; .dectest Python decimal fixtures — [PROVEN] (data) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2786-2789
### Old: .cfg / .bfg split
- 7,848 props ship .cfg and .bfg with same stem; .bfg airship.bfg (211,176 B, table 0x337F8) 14 fields ids 0x8001..0x800E: ConfigType, NumDamageImpacts, DamageImpacts, Occlusion, IrradianceRed/Green/Blue, Dimensions, GridOriginRS, VoxelSizeRS, VoxelDimensions, VoxelStartOS, VoxelSizeOS, Voxels = voxel irradiance/occlusion volume — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2728-2763
- docks_lighthouse_01_2x2.bfg (53,536 B) 22 fields incl Vertices 0x8009, Indices 0x800A, BoxMin 0x8014, BoxMax 0x8015, DiffAlphaData 0x800D, GlossMetalData 0x800E, Diff/Gloss/MetalTexFileName, MaxUV, Color, TexSetIdx, Type, Flags — two .bfg shapes ship — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2832-2839
- airship.cfg (86,544 B) 13 Config blocks: ConfigType, FileName, Flags, Position.x/y/z, Rotation.x/y/z/w, Scale.x; doc-level RenderPropertyFlags, Radius, Mass, Drag — [PROVEN] (data) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2767-2773
- 0x141df5130 = rd3d::OptimizeFileConfig (ConfigOptimizer.cpp 0x1452022b0, "Integrated file config '{}'" 0x145202428, name 0x145202538): if +0x94 clear and child +0x88, count via 0x141cc6b20(child,10,...), integrate 0x141df4f30 when count<2 or (second-count)<4 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2805-2817
- 0x141cd9050 = rd3d::CLowPolyData::Add (name 0x1451ec240, LowPolyD... path 0x1451ec2d0, "Unexpected material index..." 0x1451ec260, cDiffuseColor 0x1451eab70, cGlossinessFactor 0x1451ec9b0, ENABLE_ARCTIC_SHADING 0x1451ec930, DISABLE_PLANT_GLOSSINESS 0x1451ec990, DOUBLE_SIDED 0x1451ec9d8) — [PROVEN] names / role [INFERRED] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2819-2845

### Old: File families
- .bfg Config/LowPolyData: vertices, indices, BoxMin/Max, flags, material, UTF-16 texture names. 5,133 files, 92 % of 317 MB, stride 20. Used for fused/distant props — [LEAD (old doc, unconfirmed)] — src: Old docs/audit/RUNTIME-DELIVERY.md:103
- .brp: 3,424 files, each with occlusion + irradiance RGB — [LEAD (old doc, unconfirmed)] — src: Old docs/audit/RUNTIME-DELIVERY.md:104
- rd3d.data blocks on the sample island:
  - AllNormalMapLevels/BaseTextureData 149 MB.
  - TintMapLevels/BaseTextureData 149 MB.
  - TintsMap 149 MB.
  - SlushMap 37 MB.
  - About 484 MB of the header payload is unread by the viewer.
  - [LEAD (old doc, unconfirmed)] — src: Old docs/audit/RUNTIME-DELIVERY.md:91,105-108
- Engine textures: foam01_0.dds, caustics.dds, perlin_noise.dds, noise_3d.dds; noise01_0.dds is used for clouds — [LEAD (old doc, unconfirmed)] — src: Old docs/audit/RUNTIME-DELIVERY.md:127-129; Old docs/audit/ISLAND-DRESSING-AND-WATER-GAPS-2026-11-12.md:93
- .prp keys: DIFFUSE_ENABLED, cGlossinessFactor, cAlignToTerrainNormal, PARALLAX_MAPPING_ENABLED, SELF_SHADOWING_ENABLED, WIND_RIPPLES_ENABLED, NIGHT_GLOW_ENABLED, PROP_TINT_*. Census: 3,405 .prp + 7,927 .cfg, 493 element names (research/anno1800/old-docs/audit/READER-PRP-2026-11-10-census.tsv) — [PROVEN (data census)] — src: Old docs/audit/RUNTIME-DELIVERY.md:118; Old docs/audit/INDEX.md:88
- 47 MODELs declare CUT_OUT_WATER/CUT_OUT_TERRAIN. There are 23,790 .rdm files — [LEAD (old doc, unconfirmed)] — src: Old docs/audit/RENDER-GAPS-2026-11-10.md:60; Old docs/audit/INDEX.md:90
- Water assets: 13 shaders, 184 effect docs, 286 textures, 22 effect meshes. Rendering paths: 17,076 (vegetation 9,028, decals 5,995, lighting 1,606, particles 831, post 766, sky 751, shadow 267, ambient 218, fog 91) — [LEAD (old doc, unconfirmed)] — src: Old docs/audit/INDEX.md:38-39

## `.ifo` object info: feedback areas and `MeshHeightmap` (job 47, 2026-12-27, installed Anno1800.exe)

- **Two `.ifo` readers, same tags (PROVEN).** Gameplay object-info reader `0x140ca9660` reads the `.ifo`
  `<Info>` object (`0x14008c250(arg2,"Info",1)`): `BoundingBox` (`0x145112900`), `MeshBoundingBox`
  (`0x145112970`), `DisableFeedbackArea` (`0x145112980`, len 19), `IntersectBox` (`0x145112958`), `Dummy`
  (`0x145112968`), `BuildBlocker` (`0x145112708`), `PathBlocker` (`0x145112718`), `FeedbackBlocker`
  (`0x1451126e0`), `PriorityFeedbackBlocker` (`0x1451126f0`), `AirBlocker` (`0x145112748`), `WaterBlocker`
  (`0x145112758`), `UnevenBlocker` (`0x145112728`), `QuayArea` (`0x145112738`), `InvisibleQuayArea`
  (`0x145112778`), `ExtraBlocker` (`0x145112790`), `Sequence` (`0x1450dcc00`) and `MeshHeightmap`
  (`0x145112768`). Render-side reader `0x141dff700` (called from `0x141e91a40`) reads `BoundingBox`,
  `MeshBoundingBox`, `IntersectBox`, `Dummy`, `Sequence`, `Spline` and `MeshHeightmap`; its `MeshHeightmap`
  branch is at `0x141dffdad` (`e8 4e 8f 5d 02`, compare), stores/updates the pointer at render-object `+0x138`
  (`0x141dffe0c`) and calls `0x14f5c7a20(arg2, q[+0x138])` -> `0x141e01d00`; the export/reader writer
  `0x141e01d00` is the same function (called from `0x141e0061c`, `0x140cc91b3`, `0x14f5c7a36`).
- **Area tags (PROVEN, gameplay reader `0x140ca9660`).** `DisableFeedbackArea` is matched at `0x140ca99e4`
  (call to byte-exact compare `0x1443d8d00`, len check `v9 == 19`), then `0x140ca99f6` does
  `lea r8,[rbp+0x430]; mov rdx,[rbx]; mov rcx,r14; call 0x14008be00` (XML bool/int out-reader) at
  `0x140ca9a00`. `IntersectBox` uses box reader `0x140cab8f0` (0x44-byte box: Position `+0`, Extents `+0xC`,
  plus rotation; pushed per box); `BuildBlocker`, `PathBlocker`, `FeedbackBlocker`, `PriorityFeedbackBlocker`,
  `AirBlocker`, `WaterBlocker`, `UnevenBlocker`, `ExtraBlocker`, `QuayArea` and `InvisibleQuayArea` use record
  reader `0x140cac2e0` and append records (`QuayArea` record stride 0x40 via `0x140cc6db0`/`0x140cc5e30` at
  `0x140caa4d2..0x140caa4ec`, same for `InvisibleQuayArea` at `0x140caa5fa..0x140caa614`). `Sequence` reads
  `GUID` (`0x14506b84c`), `Duration` (`0x145102b58`), `Looped` (default 0 via `0x140077d90`) and `Speed` and
  stores into object-info `+0x28`. The destination field of the `DisableFeedbackArea` bool is not visible in the
  short (out buffer at stack `rbp+0x430`), so the record field is UNKNOWN.
- **`MeshHeightmap` object layout (PROVEN, `0x141e01d00` + `0x141e23200` + `0x141c271c0`).** Both readers
  allocate a 0x40-byte object (`0x1443d5968(0x40)`, init `+0x18..+0x38 = 0`, `+0x10 = 0.3f`:
  `0x140caa871 c7 40 10 9a 99 99 3e` = `0.300000012f`; gameplay stores it at object-info `+0x3e8`, render side
  at `+0x138`). Reader `0x141e01d00`:
  - `StartPos` (`0x1451e1de8`): two floats via `0x141c271c0` (`0x141e01d2f`), reading tags `x`/`y`
    (`0x1450509b8`/`0x1450509bc`) into object `+0x00` and `+0x04`.
  - `StepSize` (`0x145202b60`): the same two-float reader into object `+0x08` and `+0x0c`
    (`0x141e01d42`).
  - `MaxHeight` (`0x145202b50`): float reader `0x140090960` into object `+0x10` (`0x141e01d55`), default 0.3f.
  - Child `Heightmap` (`0x145202738`, `0x14008b120`/`0x14008b280` around `0x141e01d74..0x141e01dc9`) ->
    `0x141e23200` into object `+0x18`: `Width` u32 at `+0x18` (`0x140090840`, `0x141e23234`), `Height` u32 at
    `+0x1c`, `Count` u32 at `+0x20 = Width * Height` (`0x141e23327 89 46 08`), and a float vector at
    `+0x28..+0x38` (`begin/end/cap`) filled by `0x141e29130` from the `<Map>` child (`0x1450948e4`, len 3: reads
    `arraysize` via `0x1400903e0`, then each item as a float via `0x14008bb90` and pushes it; in writer mode it
    sets `count = Width * Height`). So the height grid is a row-major `Width x Height` list of raw floats starting
    at `StartPos`, stepping `(StepSize.x, StepSize.z/y)` per cell, with `MaxHeight` as a separate float (the
    consumer/scaling of MaxHeight and float range is UNKNOWN; not read by `0x141e01d00` beyond storing it).
- **Viewer impact (PROVEN).** The viewer never presents the `.ifo` `MeshHeightmap` grid or the feedback-area
  boxes/blockers (`DisableFeedbackArea`, `QuayArea`, blockers) as a gameplay overlay; the model itself is
  unaffected. To draw the grids the viewer would read `Width`, `Height`, `StartPos`, `StepSize`, `MaxHeight`
  and the `Width*Height` floats as above, and the area boxes from the box/record readers; draw them only in an
  opt-in diagnostic overlay. UNKNOWN: the `DisableFeedbackArea` destination field, the consumer of
  `MeshHeightmap` (which gameplay/debug UI draws the grid), and the float height normalization/scaling.


## Job 77: how the floors of a skyscraper are stacked (Anno 1800, 2026-12-27, installed exe + shipped files)

- **(a) The fields.** Asset property `CPropertyFloorStackOwner` (tables `0x1452edc70`/`0x1452edc78`, factory case 285 of `0x141feb9b0`: `0x141fedf08 b9 a8 00 00 00 e8 56 7a 3e 02 ... e8 bf 76 25 00` = alloc 168 bytes, ctor `0x1422455e0`): layout from `0x142245810`, copy `0x1422456c0`, clone `0x142246000`: `+0x00` vtable `0x1452edc70`; `+0x08` owner entity; `+0x10` i32 `FloorCount` (`0x142245857 lea rdx,[0x1452de8b8] "FloorCount"`, `0x142245861 call 0x140090840`); `+0x18`, `+0x38`, `+0x58` three 0x20-byte `Components` (`0x142245869 lea rdx,[0x1452de888] "Components"`, `0x142245873 call 0x14008c250`, names table `0x1452d1f58`, `0x1422458f8`) for **`BigFloor` (+0x18), `MediumFloor` (+0x38), `TinyFloor` (+0x58)**; each component: `+0x00` `FloorIcon` string (`0x14209f130` in `0x142244d00`), `+0x08` vector `FloorVariations` begin/end/cap at `+8/+0x10/+0x18` (16-byte items: `+0` `FloorCFG`, `+8` `RoofCFG`; reader `0x1422449c0` at `0x1422449da`/`0x142244a13`); `+0x78` i32 `UpgradeTargetGUID` (read at `0x14203bb16 i[r10+0x78]`); `+0x80` vector `AddFloorCost` 8-byte entries `{i32 Ingredient, i32 Amount}` (`0x142245dd4`); `+0x98` u8 `ShowDirt` (`0x142245ed7`); `+0x9c` i32 `DestructionDelayPerFloor`; `+0xa0` i32 `DestructionDurationPerFloor`. Defaults `properties.xml`: UpgradeTargetGUID 0, AddFloorCost {Ingredient 0}, DestructionDelayPerFloor 100, DestructionDurationPerFloor -75.
- **Runtime stack component** (building component fetched with id 285 via `building.vt3(...,285,create)`, e.g. `0x140ed2d24/2f`, `0x140da54e8`): `+0x08` owner building; `+0x10/+0x18/+0x20` vector of 16-byte floor entries (`+0` u16 type 0/1/2 or 0xffff, `+4` i32 render-object id, `+8` f32 floor height, `+0xc` f32 top y); `+0x28` roof entry (type `+0x28`, id `+0x2c`, height `+0x30`, top y `+0x34`); `+0x38` i32 current/last type; `+0x3c/+0x40/+0x44` `nextFloor` dummy x,y,z (overwritten at `+0x40` by total height); `+0x40` f32 total height = `+0x34 + +0x30` (`0x140d595b8 f[arg1+0x40]=f[arg1+0x34]+f[arg1+0x30]`).
- **(b) Which floor file at which place and how many.** 8 shipped assets carry `FloorStackOwner`/`FloorCount`: `601888` tier04_level01 (1), `601889` level02 (2), `601890` level03 (3); `601882` tier05_level01 (1), `601883` level02 (2), `601884` level03 (3), `601886` level04 (4), `601891` level05 (5). Each level file lists all types for all skins: tier04 assets have 8 `FloorVariations` per type, tier05 7 (tier04 72 CFG + tier05 105 = 177, matches `about FloorCFG` 177); e.g. tier04_01 `BigFloor` includes `residence_tier04_01_02.cfg`..., `MediumFloor` `_03.cfg`, `TinyFloor` `_04.cfg`, each with `..._roof.cfg`. Buildings `1010346 residence_tier04` `UpgradeTargetGUID 601888`, `1010347 residence_tier05` -> `601882`; chain `601888->601889->601890` and `601882->601883->601884->601886->601891->(none)`. Stack build **`0x140d58820`** (called from `0x140d58750`, `0x140d58800`, `0x140d59740` upgrade copy, `0x141515080`): resolves property from owner (`q[q[arg1+8]+0x18]` -> `0x14200bf90`), reads `FloorCount` (`i[r1+0x10]` at `0x140d58876`), keeps/rebuilds entries up to that count; each new floor type starts from previous type (0 = BigFloor first), each next floor has ~50/101 chance to step one size down (0 Big -> 1 Medium -> 2 Tiny, capped 2; RNG `0x141fa9710`, check `(x*101)>>32 >= 50`, `0x140d58afc..0x140d58b1f`); variation index = building field `i[owner+0x38]` (`t1` in `0x140d58ea0`), bounds-checked against list `(end-begin)>>4 > t1` else skipped; `0x140d58ea0(arg1, entry, type, 0, currentY, comp338)` takes variation item `begin + t1*16` and reads `FloorCFG` at `+0` (arg4 == 0), creates render object `0x1400962f0`, sets entry height/top y (`0x140d5900c f[arg2+0xc]=arg5`, `f[arg2+8]=height`), caller advances current y by `v20 + f[entry+8]`; base y of first floor = `0x140d599a0(owner, q[owner+0x30], 0)` = building own `nextFloor` dummy y (`0x140d588f4`).
  - **confirmed 2026-12-27** (checks, read again in the installed exe): file `FloorVariations[number of the building's own variation]` of the floor type (`0x140d58f02..0x140d58f86`; with no such number no floor is drawn), floors from bottom to top, x and z of a floor always 0 (`0x140d5901f`), type 0 to 2 with a step up at 50 of 101 (`0x140d58b19`).
  - **Left out: the first floor rolls too.** The type begins at 0 and the roll stands before every floor, the first one not excepted (`0x140d58af7..0x140d58b1f`). So the first floor is a `BigFloor` in 51 of 101 cases and else a `MediumFloor`.
  - **2026-12-27, shipped files:** the ground floor of a level is its own file: `601888` shows `residence_tier04_01_01.cfg`, not the `residence_tier04_01.cfg` of `1010346`, and its list has as many as the lists of the floors (8 and 7), in the same order. That the number at building `+0x38` counts in this list is INFERRED from that.
- **(c) Height of each floor.** `0x140d599a0` (119 B): `0x140d599c7 lea rdx,[0x145120208] "nextFloor"`, `0x140d599df call 0x140cac880(arg2,&s_18,arg3)` looks the dummy up in the cfg/ifo (`0x140cac880`), returns `f[r1+0x24]` = dummy Position.y; if cfg object null returns 0; when dummy missing (`r1 == 0`): if `q[arg2+0x68] != q[arg2+0x70]` returns `f[q[arg2+0x68]+0x28]`, else `f[arg2+0x3c4]` (bbox/extent fields, INFERRED meaning). The dummy is in the `.ifo`, not `.fc` (`about nextFloor`: 92 `.ifo` files); example `residence_tier04_01_02.ifo` `nextFloor` Position y = **1.873558** (x -0.03008489, z 0.3086748); `residence_tier04_01_02_roof.ifo` y = **0.3439944** (x 0.02442074, z 0.5554483).
  - **confirmed 2026-12-27:** `0x140d599a0`, y of `nextFloor`, not scaled. All 36 floor files and all 36 roof files that the 177 entries name have that dummy in their `.ifo`, so what the game does without it is never needed; a file without it is to be reported.
- **(d) Roof.** In `0x140d58820` at `0x140d58ce8..0x140d58dde`: `v68` = type of topmost floor entry (`w[q[arg1+0x18]-0x10]`, else 0xffff), `v67` = its top y. If top floor type differs from current roof type (`w[arg1+0x28]`) or its top y changed or roof id == -1: release old roof id via `0x14106b4a0(r3, id, 2, 0, 1)`, set id -1/type 0xffff, then if `v68 != 0xffff` call `0x140d58ea0(arg1, arg1+0x28, v68, 1, v67, r3)` — arg4 == 1 selects **`RoofCFG` (+8 of the same `FloorVariations[t1]` item of the top floor type)**; placed at y = v67 (top of the last floor), its own height from RoofCFG's `nextFloor` dummy. `0x140d595a0` sets total height = last top y + roof height (`+0x40`), and if the roof cfg has a `nextFloor` dummy its position is stored at `+0x3c/+0x40/+0x44` (infolayer uses `f[+0x40] + 0.3` in `0x14104b190` at `0x14104b2fc`/`0x14104b3f4`). No roof when the stack is empty. `ShowDirt`/`Destruction*` are read but not in the stacking loop.
  - **confirmed 2026-12-27:** the `RoofCFG` of the topmost floor, same type and number, at the top of that floor (`0x140d58cf0..0x140d58dd9`).
- **Viewer impact:** `rust/files/src/` reads only the ground floor today; the reader needs the fields above plus the runtime rules: type starts Big and can step down 50/101 per floor, variation index `i[owner+0x38]`, per-floor height from `nextFloor` dummy y (fallback extent), roof from top floor's RoofCFG at top y.
- **UNKNOWN / inferred:** class name of runtime component 285 and cfg fallback field meaning (`+0x3c4`, `+0x68/+0x70`) are INFERRED; raw `code` bytes for `0x140d58ea0`/`0x140d599a0` should be re-read by builder for byte-for-byte citation.


## Job 153 (Anno 1800, 2026-12-29, installed `Anno1800.exe` raw `short`/`code`/`bytes`/`refs`/`callers`/`text` + shipped strings; subagent 153A, parent raw-verified `0x1400a57fa`, `0x1400b53f0`, `0x1400a7310`, `0x1401923c0`, `0x14008080f`, `0x140080876`, `0x140080892`, `0x1400b7400`, `0x1400aae40`, about `0x1403c3d80`/`0x1400b7960`/`0x140171ac0`/`0x140194730`; scratch `job153` deleted): how the game's own mod loader mounts a mod in Anno 1800 — PROVEN unless marked

**Short answer.** `CModManager::MountLocalMods 0x1403c3d80` registers up to three mod roots in order: game-folder `mods1` (if dev flag `int[(*( *(0x1462d5b98)+0x40))+0x24] != 0`) else `mods`, `<Documents>\Anno 1800\mods`, and (when mod.io manager is on) one mod.io storage path (flag 0); it opens `<Documents>\Anno 1800\log\mod-loader.log`, then `0x1400bfc40` → `LoadMods 0x1400a5160` scans roots, builds the dependency graph, orders mods, mounts/paches files and commits XML docs. A mod may be a folder or a `.zip`; `-`/`.`-prefixed root entries are skipped. `modinfo.json` (optional in 1800; ModID falls back to folder/base name) reads `Version`, `ModID`, `CreatorName`, `Image`, `DeprecateIds`, `LoadAfterIds`, `ModDependencies`, `IncompatibleIds`, localized `ModName/<lang>` and `Category/<lang>`; it does **not** read `Anno` (117 only), `Description`, `Options` or `Scripts`. Disabled mods come from top-level `-`/`.` prefix, `<root>\activations.json` `disabledIds`, and the profile/activation lists (`profile+0x138` disabled strings / `+0x108` active mod.io ints); mod.io lists persist through SDK keys `localMods`/`modIOMods`. Ordering is two phases (normal, then late where `LoadAfterIds` contains `"*"`), duplicate `ModID` keeps the highest 3-part `Version`, `DeprecateIds` redirects old IDs, and within a phase Kahn topological order over `LoadAfterIds` with a `std::map` ready set keyed by ModID (lexicographic tie-break). Later mod in that order wins when two mods or a mod and the game have the same non-XML path (overlay consulted before archive and disk); `.xml` patch files run ModOps in order on the current document and the final document is committed to overlay. 1800 ModOps types are only `add`, `addNextSibling`, `addPrevSibling`, `remove`, `replace`, `merge`, plus `Group`/`Include`; `append`, `prepend`, `Asset`, `MaxRepeat`, `Property` and `$auto` are NOT PRESENT in 1800.

### Address / byte table (what each place does, viewer use, find-again)

| Address / bytes today | What the code does in the engine | Viewer use (`rust/files/src/mods.rs`) | Find again after update |
|---|---|---|---|
| `0x1403c3d80` (1573 B); strings `0x14509bb08` `"mods1"`, `0x14509bb18` `"mods"`, `0x145051028` `"mod-loader.log"` | `CModManager::MountLocalMods`: opens the file log sink, registers the mod root folders into the VFS overlay manager (`vfs+0x198`), then calls `0x1403bfc40` (reload/mount). Guard: `byte[arg1+0x62]==0 && int[arg1+0x38]==1`. | Root list/order and log path. | strings `"mods1"`, `"mods"`, `"mod-loader.log"`; `call 0x1400a39c0` at `0x1403c3fbf/406c/4164/4238`. |
| `0x1403c3f5d` / `0x1403c3f91` / `0x1403c403c` | Reads `int[(*( *(0x1462d5b98)+0x40 ))+0x24]`; if **non-zero** registers `"mods1"`, else `"mods"` (relative game folder), flag `1`. | First root: game-folder `mods/` (or dev `mods1/`). | `lea rdx,"mods1"/"mods"`; global `0x1462d5b98`. |
| `0x1403c40d2`–`0x1403c40e0` (`0x140a71930`, `"Anno 1800"` `0x1450c5e70`) | Builds `<user documents>\Anno 1800\mods` and registers it with flag `1`. | Second root: Documents mods folder. | string `"Anno 1800"` + `"mods"`; calls `0x1400a39c0`. |
| `0x1403c41da`–`0x1403c4238`; `0x1403b3a00` | If `int[arg1+0x3c]==1` (mod.io manager on), gets one path from mod.io manager (`0x1403b3a00`) and registers it with flag `0`; else `0x1403bf590` clears local list. | Third root: mod.io/storage mods (flag 0 = selected by numeric id). | call `0x1403b3a00` / `0x1403bf590`; flag byte at root entry `+0x20`. |
| `0x140a71220` + `0x1403c3e2c..0x1403c3ec2`; `0x14016faf0` | Builds `<Documents>\Anno 1800\log\mod-loader.log`, joins with `0x140086240`, installs the log sink (`0x140170300` → `0x14016f810` → `0x14019a310`). | Log path, and log format `[%Y-%m-%d %T.%e] [%^%l%$] %v` (`0x145064708`). | string `"mod-loader.log"` `0x145051028`, `"log"` `0x14504e2a0`. |
| `0x1400a39c0` (246 B) | Appends a root entry `{std::string path, byte flag}` to overlay-manager vector at `+8..+0x10` (stride `0x28`). | Folder scan list. | `call 0x1400a39c0` (only 4 sites, in `0x1403c3d80`). |
| `0x1400a5160` (8072 B) | `LoadMods(overlayMgr, activeIdSet, disabledStrSet)`: scans every root, builds dependency graph, sorts, loads/paches mods, applies files, commits XML docs, logs `"Load mods"` / `"No active mods available"` / `"Loading complete"`. | Core mount algorithm. | strings `"Load mods"` `0x1450510c8`, `"No active mods available"` `0x145051148`, `"Loading complete"` `0x145051288`; call from `0x1403bfdd9`. |
| `0x1400a57fa` bytes `66 83 eb 2d 66 83 fb 01 0f 86` | Checks first wide char of a root child name; if `'-'` (`0x2d`) or `'.'` (`0x2e`) the entry is **skipped** (manual disable prefix `-` proven). | Skip disabled/hidden top-level entries. | bytes at `0x1400a57fa`. |
| `0x1400b53f0` (4162 B) | Constructs a mod record for a folder or `.zip`: directory (`0x1400b02b0` stat kind==3) accepted; regular file (`0x1400bdb10` kind==2) only if extension `.zip` (`0x1400bd9e0` + `0x1400b3820`), opens `CSortedZipArchive` (`"CSortedZipArchive"` `0x145051620`); logs `"Invalid characters in path: {}"` (`0x145051638`) / `"Failed to open zip archive: {}"` (`0x145051678`, level 4). | Folder/zip mod discovery. | strings above; calls `0x1400b02b0/0x1400bdb10/0x1400cdbe0`. |
| `0x1400b6440` (3072 B) | Lists nested mods (child subfolders/archives of a mod/collection folder) into vector; nested records get parent pointer `+0x1f0` and inherit numeric id `+0x1c8` (`0x1400b6cb6`, `0x1400b6cd8`). | Nested mods / collection folders. | calls `0x1400b53f0` (`0x1400b6c49`), `0x1400b7960` (`0x1400b6c5d`). |
| `0x1400b7960` (6236 B) | Reads `<mod>/modinfo.json` (or inside zip via `0x1400b9830`/`0x1400b4ff0`), parses JSON (`0x1400d1390`), reads fields (table below), logs errors `"modinfo.json of {} has errors"` (level 4, `0x1400b8a6f`) and `"{}: modinfo.json: {}"` (`0x1400b91c0`, level 4); if no/empty ModID copies base name from record `+0x08` (`0x1400b7cfb`, `0x1400b89be`). | `modinfo.json` model. | strings `"modinfo.json"` `0x145051698`, error strings above; field addresses below. |
| `0x1400b72b0` (323 B) | Checks a path has `modinfo.json` (dir) or ends with `.zip` (`0x1400b0370`, `0x1400b3820`); used via table entry `0x1400bc530`. | Candidate test helper (also `.zip` allowed). | strings `"modinfo.json"`, `".zip"` `0x145051658`. |
| `0x1400b7400` (523 B) | Active test: if nested (`+0x1f0`) recurse on parent; else if `byte[mod+0x90]!=0` (scanned root, flag 1) active iff ModID (`+0xd8`) **not** in string set `arg3`; else (flag 0 root) active iff numeric id `+0x1c8` is in int set `arg2` (`0x14004e920` map search). | Enable/disable rules. | call sites `0x1400a58f1`, `0x1400a59cf`, `0x1400a5d96`, `0x1400a3b7c`. |
| `0x1400aae40` (2685 B); strings `0x145051308` `"activations.json"`, `0x145051340` `"disabledIds"` | Reads `<root>/activations.json` via VFS, JSON-parses it, reads string array `disabledIds` into a set. | Per-root disabled ModIDs. | strings at `0x145051308/0x145051340`; call `0x1400a541c/0x1400a542a`. |
| `0x1403c17f3`; global `0x14640f1e8` | Creates user/mod profile object (424 B) at `[0x14640f1e8]`. `0x1403bd550` (`0x140e5cf50`) reads `+0x108` vector<int> active local mod ids; `0x1403bf200` (`0x1400ba940`) reads `+0x138` vector<string>; `0x1403bf1b0` (`0x140e5d2c0`) reads `+0x120` vector<string>; `0x140e5b0c0` Lua mod.io bindings (`getLocalMods`, `getLocalActivations`, `setLocalActivations`, …); `0x1403bed60` writes `"localMods"`/`"modIOMods"` into mod.io SDK user data (`0x1448a13f0`, `0x14489ea20`, `0x141446e70`). | Where active/disabled lists live. | global `0x14640f1e8`; strings `"localMods"` `0x145170f40`, `"modIOMods"` `0x145170f00`; offsets `+0x108/+0x120/+0x138`. |
| `0x140171ac0` (1686 B) | Adds one mod to dependency graph: key=ModID (`arg4`), fields path/name, parsed Version 3 ints (`0x140170be0`), duplicate ModID keeps higher Version; scans LoadAfterIds (`arg7`) for `"*"` (late flag → node `+0x90`); adds DeprecateIds (`arg6`) edges in graph `+0x18` (`0x170d80` via `0x171ff0`). | Ordering graph. | call `0x1400a5ee4/0x1400a6154`; `"*"` compare `0x140171bc7`. |
| `0x140172900` (1023 B) + `0x140172d00` (287 B) | Resolves DeprecateIds: looks up node ModID (`+0x80`) in deprecation map, replaces/redirects old ID to the deprecating mod record. | DeprecateIds behavior. | calls `0x140172d00`; map at graph `+0x18`. |
| `0x140172160` (1774 B) + `0x140171280` (2112 B) + `0x140170f80` (519 B) + `0x140170d80` (510 B) | Produces ordered mod list: first non-late nodes in dependency order, then late nodes; topological order over LoadAfterIds edges, ready set is ordered `std::map` (lexicographic key order among ready mods); appends 0x98-byte per-mod apply records. | Final load/apply order. | calls `0x1400a65d5`, `0x1400a6b51`; `0x140171280` used at `0x140172489/0x140172566`. |
| `0x1400a3ac0` (5543 B) | Applies one mod: checks active + logs `"Load {} ({}, {}) from {}"` (level 2, `0x145051038`), checks ModDependencies (`+0x188`, warning `"{} is missing a dependency: {}"` `0x145051088`, level 3, `0x1400a41d9`), checks IncompatibleIds (`+0x1a0`, error `"{} is incompatible with: {}"` `0x145051068`, level 4, `0x1400a44ca`), walks all mod files (`0x1400b9e30`), lowercases paths, dispatches `.xml`→`0x1400a85a0`, `.lnk`→link entry, else overlay replacement entry (`0x1400acf30`). | Per-mod file mounting. | strings above; `.xml` `0x1450510b8`, `.lnk` `0x1450510a8`. |
| `0x1400a85a0` (1464 B) + `0x1400a7310` (4739 B) + `0x1400a8db0` (2428 B) | Patch path: loads target document through cache map `manager+0x70` (`0x1400a7310`, strips `.xml` for `.cfg.xml`/`.fc.xml`/`.export.bin.xml`, skips `.include.xml`, warning `"{} Can't find file to patch: {}"` `0x145051320` level 3 **[Job 158, partly WRONG 2026-12-29: literal is `export.bin.xml` (no leading dot); warning only mode 1/2 (export.bin.xml/.fc.xml, at 0x1400a7d8f); .include.xml skipped silently; mode 0 (.cfg.xml/ordinary .xml) missing target is silent null at 0x1400a84eb; finalizer stores bytes at overlay entry +0x70 and clears doc +0x78; .cfg is text PseudoXML parsed by 0x14017e1b0, not FileDB; see "Job 158".]**); loads mod file via directory/zip lambda; `0x140194730` collects ModOps; `0x140193320` executes each; final pass `0x1400a8db0` serializes every cached/patched doc (`0x140174260`) and commits it into the VFS overlay (`0x1400acf30` at `0x1400a92dc`), and flags shader/ambient paths (`.fxh`/`.fx`/`.fxs`, `data/config/engine/ambientsettings/`). | XML patch lifecycle & commit. | strings `".include.xml"` `0x1450512c0`, `".export.bin.xml"` `0x1450512a0`, `".cfg.xml"` `0x1450512f0`, `".fc.xml"` `0x1450512e0`, `.fx*` `0x145051200..0x145051270`. |
| `0x1401923c0` (1078 B) | Maps ModOp `Type`/attribute to enum: `Include`/`Group`→7; `"add"`→1; `"addNextSibling"`→2; `"addPrevSibling"`→3; `"remove"`→4; `"replace"`→5; `"merge"`→6; else 0 (logs invalid). Strings `0x145065508/550/540/280/538/530`, `Group` `0x14506550c`, `Include` `0x145065518`. Case-sensitive compare (`0x1443f1810` = `strcmp`). **WRONG, 2026-12-29: `0x1443f1810` goes on to `0x1443f17d4`, which turns A-Z into a-z on both sides before it compares: `AddNextSibling` and `Add` are the same as the small ones (62 changes of the installed mods say them so). The list of types: confirmed 2026-12-29.** | Every supported ModOp type; `append`/`prepend`/`Asset` type **NOT PRESENT**. | lea/call pairs at `0x140192523..0x140192618`. |
| `0x140194730` (4997 B) | `ApplyModOps(doc, ctx)`: root must be `<ModOps>` (errors `"Failed to get root element"` `0x145065288`, `"Doesn't contain ModOps root node"` `0x145065318`); walks children: skips any element carrying attribute `"Skip"` (`0x145065754`, presence only), reads `GUID` (immediate `0x44495547`) / `Template` (`0x1450655a8`), rejects both (`"Cannot supply both \`Template\` and \`GUID\`"` `0x145065728`), clones per GUID/Template lookup (`0x1401968f0/0x196a90/0x196d60`), handles `Group` (recursive, ops appended to group context), handles `Include` attribute `"File"` (`0x145065720`/`0x14018db70`), logs `"Include file missing or empty: "` `0x145065700`. | ModOps file interpreter. | strings above; calls `0x14018f810` (`0x140194eaa/0x140195016/0x140195625`). |
| `0x14018f810` (2147 B) | Builds ModOp execution context: reads attributes `Path` (`0x145065354`), `Condition` (`0x145065348`), `AllowNoMatch` (`0x145065390`), `Content` (`0x145065388`), keeps element/children for `ModOpContent`; calls `0x1401923c0` for Type; propagates DO-NOT-SKIP/attributes. | Attribute parsing. | lea strings at `0x14019531f` etc.; calls `0x1401923c0` (`0x14018fc17`). |
| `0x140190230` (1982 B) | Compiles Path/Content/Condition expression: handles XML entities, `@<GUID>` lookup, builds XPath strings `//Template[Name='%s']` (`0x1450654d0`), `//Asset[Values/Standard/GUID='%d']` (`0x1450654e8`), `//Assets[Asset/Values/Standard/GUID='%d']` (`0x1450653a0`), `//Asset/Values[Standard/GUID='%d']` (`0x145065460`), `//Values[Standard/GUID='%d']` (`0x145065420`), appends `/*`/`self::node()` (`0x145065520`); error `"Failed to construct speculative path lookup: \""` `0x1450653d0`. **Confirmed 2026-12-29 (`0x140191e4d` to `0x14019214d`): whole path = `//Asset[Values/Standard/GUID='n']` or `//Template[Name='x']`, then `/` unless the path begins with one, then the path, without a `/` at its end; `/` alone becomes `/*`. In a `Condition` or `Content` (`0x14018f0e2`) the asset is only put before a path that begins with one `/`; one with `//`, or with none, means the whole file. A `~` before it keeps the asset all the same.** Sets doc/lookup kind `+0xa8` (1 generic, 2/3/4 asset forms, 5 template). | Target lookup (`GUID=`, `Template=`, `@GUID`), XPath compile. | strings at `0x1450653a0..0x145065520`; `strchr '&'` at `0x140190298`, `@%d` `0x145065380`. |
| `0x140193320` (4807 B) | Executes one ModOp: condition check (`0x140196550`), type 7 recurses `Group` children (`+0x260..+0x268`, stride `0x278`); evaluates `Content` (`0x18f2c0`) or inline children, enforces `"ModOps with 'Content' attribute must be empty or contain '<ModOpContent />'"` (`0x145065650`), selects target nodes by XPath from `Path` (`0x18f2c0`), logs `"No matching node for Path \"{}\""` (`0x1450656e0`) unless `AllowNoMatch` else detailed `"No matching node for Path \""` (`0x1450656c0`), applies op: 1 `0x14017e4d0`, 2 `0x14017e5e0`, 3 `0x14017e6f0`, 4 `0x14017e7d0`, 5 add-after + remove-old (`0x14017e5e0`+`0x14017e7d0`), 6 `0x140195dd0` merge. **Confirmed 2026-12-29, and more exactly: `replace` puts each new node right behind the old one, so several come out the other way round. `merge` with one element of the target's own name is laid over the first child of that name of the target's parent, else over the target itself. A `Content` that finds nothing: the change is left out. With words in the ModOp the whole body is copied once for each node found, and the first `ModOpContent` in it becomes that node.** | ModOp execution semantics. | `Looking up {}` `0x145065638`; logs via `0x140196870` / `0x14018e7f0`. |
| `0x140195dd0` (1912 B) | `Merge(target, source)`: recursive by child element tag name; matching children recurse (`0x14019640b/41f`), unmatched source child appended to target (`0x140174630`/`0x14017ddd0`), attributes copied (`0x140195ac0`). **Confirmed 2026-12-29: the n-th source child of a name goes over the n-th child of that name in the target (exact names); a text over the text; a text at the beginning is left out when something follows it.** | `merge` behavior. | calls `0x14019640b/0x14019641f`. |
| `0x140196550` (579 B) + `0x1401991a0` | Evaluates `Condition` on target document; leading `!` negation handled in `0x18e9b0` (`+0x19`); `#ModID` conditions stored as set `+0xe0`, checked against active-mod map (arg4 = overlay manager `+0x50`); mismatch logs `"Condition not matching {} in {} ({}:{})"` (`0x145065760`) and skips op. | `Condition`, `#modid`. | string `0x145065760`; `0x1991a0` call at `0x140196760`. |
| `0x140192800` (1067 B) / `0x140192c30` (586 B) | Resolves lookup attribute `"Asset"` (`0x145065574`) / `Values`/`Standard`/`GUID` and `"Template"` (`0x1450655a8`) by name in `Templates` (`0x145065598`). | `GUID=`/`Template=` helper resolution. | strings `Asset`, `Template`, `Templates`, `Standard`. |
| `0x14008080f` bytes `e8 ac 95 02 00`; `0x140080876` `e8 75 ed ff ff`; `0x140080892` `e8 29 00 00 00` | `VFS_Open 0x140080740`: overlay (`0x1400a9dc0`) first → archive mount/path (`0x14007f5f0`) → loose disk stat (`0x1400808c0`); same overlay-first in Exists/Stat per map. | Any mod file beats game file. | bytes at `0x14008080f/876/892`; `0x140080740` callers. |
| `0x1400aad50` (228 B) + `0x1401705c0` (329 B) + `0x14018e7f0/0x14018e8d0` (213 B each) | Logging helpers: `0x1400aad50` → `0x1401705c0(logger, 2, msg)`; `0x14018e7f0` → `0x140198300(..., 3, ...)` (warning `"{}: {} ({}:{})"` `0x145065308`); `0x14018e8d0` → level 4 (error). | mod-loader.log messages/levels. | calls and strings above. |

### (a) Folders searched, order, ZIP

**PROVEN, order added to the VFS overlay manager (`0x1403c3d80`, mounted by `0x1403bfc40` → `0x1400a5160`):**
1. Game folder: `mods1` if `int[(*( *(0x1462d5b98)+0x40 ))+0x24] != 0`, else `mods` (relative path; flag `1`) — `0x1403c403c` / `0x1403c3f91`.
2. `<user documents>\Anno 1800\mods` (`0x140a71930` with `"Anno 1800"` + `"mods"`; flag `1`) — `0x1403c40d2..0x1403c4164`.
3. Only if `int[arg1+0x3c]==1` (mod.io manager enabled): path from mod.io manager `0x1403b3a00` (flag `0`); else `0x1403bf590` clears (no third root) — `0x1403c41c4..0x1403c4238`.
4. `0x1403c1d20()` initialises file lists, then `0x1403bfc40(arg1)` runs `0x1400a5160` (log `"Load mods"`), then reloads ambient settings (`0x141dfc590( "data/config/engine/ambientsettings/" )`).

**Per root scan (`0x1400a5160`):**
- Root must exist and be a directory (`0x1400b0310`, stat kind `3`), else skipped.
- Directory entries are filtered: names whose first char is `'-'` or `'.'` are skipped (`0x1400a57fa`: `66 83 eb 2d 66 83 fb 01 0f 86 ...` — **PROVEN**; this is the manual `-mod` disable).
- A child is a mod package if it is a directory (`0x1400b02b0` stat kind 3) **or** a regular file whose extension is `.zip` (`0x1400bdb10` kind 2 + `0x1400bd9e0`/`0x1400b3820`; archive object `CSortedZipArchive` `0x145051620`). So **mods may be folders or `.zip`; zip is supported for 1800** — **PROVEN**.
  **Local ZIP gate confirmed 2027-01-02, Files (Codex desktop, Astra, Extra High).**
  The installed Anno 1800 executable (430,808,600 bytes, SHA-256 prefix
  `C323FD6BE31BEF2C`) matches the research copy. Both mod folders and direct ZIP
  candidates have an acceptance route. This concerns the local search only.
  1. `0x1403bfdd9` calls the `Load mods` scan. At `0x1400a5885` it calls the
     constructor above, skips a false result at `0x1400a588c` and reaches the
     collection scanner at `0x1400a590a` on the accepted route. The nested call
     at `0x1400b6c49` checks the same result at `0x1400b6c50` before calling
     the `modinfo.json` reader at `0x1400b6c5d`.
  2. The ordinary status result at `0x1400b03b1–bd` is
     `2 + ((attributes >> 4) & 1)`. Directory kind 3 at `0x1400b02e7`
     leads to the success path at `0x1400b5b1f`. For regular kind 2 at
     `0x1400bdb47`, the constructor compares the extension to `.zip`
     at `0x1400b5b51`. Refind by the unique
     `E8 CA DC FF FF 84 C0 74 04 B3 01`, which saves true in BL on a match.
     A false result exits through `0x1400b5b7a`.
  3. The second status check at `0x1400b5bb4` reaches the archive constructor
     on kind 2. Refind by `CSortedZipArchive` at `0x1400b5edf`.
     `0x1400b5fd2` calls the opener, which calls the `cannot open zip file`
     routine at `0x1400cdc66`. `test al,al` and `sete bl` at `0x1400b5fd7–d9`
     set BL on failure. Zero BL at `0x1400b6074` leads to success
     (`B0 01` at `0x1400b6333`). Failure reaches `Failed to open zip archive: {}`
     at `0x1400b619b`.

  `rust/files/src/mods_on.rs` and `mods.rs` can therefore keep considering
  local archives for Anno 1800. `disk.rs` supplies the viewer's own reader.
  UNKNOWN whether the local game opener supports ZIP64, individual packing
  variants or any particular downloaded archive. Subscription installation
  and live mounting were outside this check.

  **Local ZIP count versus subscription archives.** Shows (Codex desktop,
  Astra, Extra High), 2027-01-02 traced these paths. Files (Codex desktop,
  Astra, Extra High), confirmed 2027-01-02 against the same installed build.

  - The local opener at `0x1401c4f00/08` calls the footer and directory readers
    in that order. The first calls the backwards search at `0x1401bd8a0`.
    Refind its classic end comparison by `81 BC 24 ?? ?? ?? ?? 50 4B 05 06`
    at `0x1401bd9f6`. The entry count at +0xa is read as two bytes
    (`0x1401bd902–0f`), the offset at +0x10 as four (`0x1401bd926–33`).
    No ZIP64 count substitution was seen on this route.
  - That count does **not** bound the next loop. At `0x1401bd308–12` it seeks
    to the dword offset. The call at `0x1401bd320` repeats until false
    (`84 C0 0F 84` at `0x1401bd325`). With a good stream the central header
    mismatch at `0x1401c52d8–e0` (`41 81 7D 00 50 4B 01 02`) takes the
    seek-back and false return at `0x1401c5551–56`. Entries append or grow
    the vector at `0x1401bd401–43d`, looping back at `0x1401bd687/6c4`.
    After a successful open, `0x1400b6302` calls the entry consumer.
    At `0x1400b4e4a–5b`, `n = i32((end[+0x40] - begin[+0x38]) >> 4)`
    in 16-byte entries. It skips nonpositive n. Otherwise it uses indices
    0 through n−1 (`0x1400b4e7b`, index shifted by four at `0x1401bd0d1`,
    `FF C7 3B FE 0F 8C` loop at `0x1400b4fb4`). Thus 65,535 is no proven
    cutoff here. Per-member ZIP64 extensions and larger offsets remain UNKNOWN.
  - Separate installer path. The parser at `0x14064670a` distinguishes ZIP64
    from classic end signatures (`41 81 F8 50 4B 06 06 74 ?? 41 81 F8 50 4B 05 06`,
    one match). It writes flag +0x68 at `0x140646749`. At `0x140646c41–8d`
    it reads count, directory bytes and offset as three qwords from +0x20/28/30
    for ZIP64 or word/dword/dword from +0xa/c/10 otherwise, storing +0x48/50/58.
    Calls at `0x14064696a` and `0x140648202` enter `ExtractAllToFolder`, with
    a call to `InstallOrUpdateMod` at `0x1405f57f5`. The subscribe endpoint
    and success text have separate references at `0x14000c77c` and
    `0x1404a25d0`. No live subscription or complete download route tested.

  Neither game parser is used in `disk.rs`. This distinction explains why
  successful preview cannot promise game-side installation.
- A folder that is a collection/nested container is descended by `0x1400b6440`; nested mods get parent pointer `+0x1f0` and inherit numeric id `+0x1c8`. If it has no nested mods, the folder itself is parsed by `0x1400b7960` (modinfo.json optional for 1800; ModID falls back to base name `+0x08`).
- `0x1403b3a00` path (mod.io flag 0) is read and its returned path is a single folder; exact internal layout of that mod.io storage is **UNKNOWN** (not traced).

### (b) Every field of `modinfo.json` read, and what turns a mod on/off

`0x1400b7960` (JSON via `0x1400d1390`; missing/wrong types become `"{} is missing"` `0x145053518` / `"{} must be a simple value"` `0x1450534e0` / `"{} must be an array"` `0x145053500` recorded into the mod error map `+0x1b8`; files/errors logged level 4):

| JSON key | Record offset | Reader call | What it decides |
|---|---|---|---|
| `Version` (required; string) | `+0xb8` | `0x1400b7c49` (`0x1400d1620` arg4=1) | Missing → `"Version is missing"`. Used in duplicate-ModID pick (highest version kept, `0x171ac0`) and log `"Load {} ({}, {}) from {}"` (default `"unversioned"`, `0x145051058`). |
| `ModID` (required; string) | `+0xd8` | `0x1400b7c69` | Identity for ordering, deprecation, dependencies, `#ModID` conditions, disabledIds. Empty/missing → copied from base name `+0x08` (`0x1400b7cfb`, `0x1400b89be`). |
| `CreatorName` (string) | `+0x98` | `0x1400b7c2c` | Metadata only (no loader behaviour). |
| `Image` (string) | `+0x138` | `0x1400b7c86` | Metadata; if absent tries `icon.png`/`icon.jpg`/`banner.jpg`/`banner.png` (strings `0x1450517e8`, `0x145051818`, `0x145051870`, `0x145051860`); `data:` base64 handled for UI. |
| `DeprecateIds` (array of strings) | `+0x158` | `0x1400b7ca0` (`0x1400d17c0`) | IDs replaced by this mod; deprecation map edges (`0x171ac0`), redirects old IDs to this mod (`0x172900`/`0x172d00`). |
| `LoadAfterIds` (array of strings) | `+0x170` | `0x1400b7cba` | Ordering edges; entry `"*"` marks late phase (`0x171ac0` node `+0x90`). |
| `ModDependencies` (array of strings) | `+0x188` | `0x1400b7cd4` | Required deps; missing → warning `"{} is missing a dependency: {}"` (level 3); does **not** order. |
| `IncompatibleIds` (array of strings) | `+0x1a0` | `0x1400b7cee` | Active matching mod → error log `"{} is incompatible with: {}"` (level 4); does **not** unload. |
| `ModName/English` + localized `ModName/<Lang>` | `+0xf8` and locale map | `0x1400b7d34`, loop `0x1400b7d64` `"ModName/{}"` `0x1450517a8` | Display name (UI only). Languages tried (`0x145051a00..0x145051a50`): English, French, Polish, Russian, Spanish, German, Chinese, Taiwanese, Japanese, Korean, Italian. |
| `Category/English` + localized `Category/<Lang>` | `+0x118` and locale map | `0x1400b7d51`, loop `0x1400b826d` `"Category/{}"` `0x1450517d8` | Category (UI only). |

Not read by 1800 loader: `Anno` (no reader in `0x1400b7960`; that is 117), `Description`, `DLCDependencies`, `GuidRanges`, `ModioResourceId`, `Options`/`Scripts` (117-only) — **NOT FOUND** in 1800 loader strings/functions.

**What turns a mod off / where active list is kept (PROVEN):**
- Manual prefix: top-level folder/zip name starting `'-'` (or `'.'`) skipped (`0x1400a57fa`).
- For scanned roots (flag 1: game `mods`, Documents `mods`): active iff its **ModID** is **not** in the merged disabled string set = `profile+0x138` vector<string> (from `[0x14640f1e8]` via `0x1403bf200`, built to set by `0x1404215a0`) ∪ each root's `<root>\activations.json` `disabledIds` string array (`0x1400aae40`; string `"activations.json"` `0x145051308`, `"disabledIds"` `0x145051340`; called twice at `0x1400a541c/0x1400a542a`; one copy merged with profile set at `0x1400a5430..0x1400a557d`). Active test `0x1400b7400` (flag `+0x90`).
- For flag-0 roots (mod.io storage from `0x1403b3a00`): active iff numeric id `+0x1c8` is in the active-int set built from `profile+0x108` (`0x1403bd550` → `0x1403e5cf50` → `0x140421480`) — `0x1400b7561..0x1400b75b2`.
- Nested mods: active follows parent (`+0x1f0` recursion in `0x1400b7400`).
- In memory the user activation state is the profile object `[0x14640f1e8]` (created `0x1403c1750`): `+0x108` active local mod ids (ints), `+0x138` disabled/activation strings, `+0x120` active strings; `+0xd8..+0xe0` installed mod.io records (168 B stride). Persistent local lists: `<root>\activations.json` (`disabledIds`, read at mount; writer **NOT FOUND** in exe) and mod.io SDK user data (`0x1403bed60` writes `"localMods"`/`"modIOMods"` JSON keys via `0x1448a13f0`/`0x14489ea20` → `0x141446e70`; mod.io SDK file path **UNKNOWN**). Lua mod.io bindings `0x140e5b0c0` (`getLocalMods`, `getLocalActivations`, `setLocalActivations`, `setActivations`, …).

### (c) Order mods are laid over game files, and who wins

**Whole order (PROVEN structure by `0x140171ac0` → `0x140172900` → `0x140172160` → `0x140171280`):**
1. Every active mod (including nested) enters graph keyed by `ModID`; if two mods have same ModID, **higher 3-part Version wins** (equal replaces/keeps deterministically) — `0x171b77..0x171b91`.
2. `DeprecateIds` redirects old ModID → deprecating mod (`0x172900`, lookup `0x172d00`) so LoadAfter/Require using the old ID resolve to the new mod. **WRONG, 2026-12-29: nothing is redirected. `0x140172900` makes the list of mods anew before they are put in order and leaves out each whose ModID is a key of that map (`0x140172962`, `0x140172969`); a mod that wants the old ID behind it then finds nobody. Used by `rust/files/src/patch/order.rs`.**
3. Mods with `"*"` in `LoadAfterIds` are late phase (node `+0x90`); `0x172160` emits **all normal-phase mods first**, then **all late-phase mods** (nodes with computed late flag `+0xd0`; propagation of `"*"` to dependents is **INFERRED/UNKNOWN** — not fully traced).
4. Within each phase: topological order over `LoadAfterIds` prerequisites (`0x170f80` adds edge key=current key → list of prerequisite strings via `0x170d80`; `0x171280` Kahn/DFS). **WRONG, 2026-12-29 (read again in `0x140172160`, `0x140171280`, `0x140171190`): there is no ready set. It is depth first: the keys are gone through in their order (twice, seen later that day: first only those with something in `LoadAfterIds`, then the rest; `0x1401714bc` leaves the others out in the first round, and the game's `mod-loader.log` shows it), and before a mod come those of its `LoadAfterIds` that were not put yet. In the normal phase the key is the third thing handed to `0x140171ac0` (calls `0x1400a5ee4`, `0x1400a6154`): the name of the mod's folder, not its ModID; mods with the same one stay in the order of their ModIDs. The late phase goes by the ModIDs. The flag `+0xd0` is the late flag `+0x90` of the record itself, so nothing hands `*` on.** Ready set is an ordered `std::map` keyed by node key string (ModID), so among mods with no pending prerequisite the **lexicographically smallest ModID** is emitted first (effective alphabetical tie-break; proven map structure, key=ModID from `0x171ac0`).
5. Circular dependencies: undefined order (`0x171280` has cycle/overflow guards only); missing referenced ModID in LoadAfter: no warning, ignored.
6. `0x1400a6920` stores total count `(s_a10-s_a18)/152` at `[0x1462bc204]`; `0x1400a6acc` increments current index `[0x1462bc200]`; UI progress text `"Loading mod {} / {}: {}..."` (`0x14509bad0`) formatted in `0x1403c5c40` sent via `0x141c5a8b0([0x1462d7730], ...)` (loading-progress text, not log file).

**Laying over files (`0x1400a3ac0` per mod in that order):**
- Files are walked recursively (directory iterator for folders; zip listing `0x1400b9e30` for zips), path lowercased (`0x140053610`), `\`→`/`.
- Non-`.xml`, non-`.lnk` file → overlay entry at that virtual path (e.g. `data/...`, `addondata/...` if present) via `0x1400acf30(manager+0x70, …)`; content handle points at the mod file/zip entry. **Later mods overwrite the same overlay key ⇒ last in sorted order wins**; any mod overlay entry is consulted **before** archive trie and loose disk (`VFS_Open 0x140080740`: overlay `0x1400a9dc0` → archive `0x14007f5f0` → disk `0x1400808c0`, bytes at `0x14008080f/876/892`).
- `.lnk` file: path is link source, file text is target path; creates overlay redirect entry (`0x1400b7770` read target, `0x1400ad0b0` sets entry +0x48/+0x68/redirect fields). **confirmed 2026-12-29**.
- `.xml` file → patch path only (see d): target document is loaded through cache `manager+0x70` (`0x1400a7310`), using current VFS content (so it sees game file **or earlier mods' result**), patched in order, then every cached document is re-serialized (`0x140174260`) and committed into overlay by `0x1400a8db0` (`0x1400acf30` at `0x1400a92dc`). So two mods patching the same XML compose in sorted order, and the final VFS overlay supplies the result before the game archives.
- Pre-loaded base docs before patches (`0x1400a661f..0x1400a66dd`): `data/config/export/main/asset/assets.xml` (`0x1450510f0`), `data/config/gui/texts_english.xml` (`0x1450511c0`), `data/config/gui/texts_german.xml` (`0x145051170`). Other docs (`templates.xml` at `data/config/export/main/asset/templates.xml`, other texts, `.cfg`/`.fc`) load lazily on first patch.

### (d) How a mod's `assets.xml` (and texts/templates) is applied; every ModOp type/attribute

**Patch document detection (`0x1400a85a0` + `0x1400a7310`):**
- A mod file whose path ends `.xml` is always handled as an XML document, never blindly copied. `0x1400a7310` maps virtual path for target: `.export.bin.xml` → strips `.xml`; `.cfg.xml` → target `.cfg` (FileDB binary ↔ XML DOM via `0x140173e60`/`0x140174260`) **[Job 158, WRONG in part 2026-12-29: literal is `export.bin.xml` (no leading dot); `.cfg` is text PseudoXML `<Config>`, read by 0x14017e1b0 (0x140174c80/0x140174f90/0x1401759f0 pugixml flags 116) and written by 0x140174260 generic branch 0x14017e820 -> 0x14017d2e0, NOT FileDB binary and not via 0x140173e60 (that dispatcher only handles mode 1/2: export.bin -> 0x1401b54c0, .fc -> 0x1401b2e30); .fc.xml -> .fc via 0x140173e60/0x1401b2e30 and 0x140174260/0x1401b3510 (CDATA repack); see "Job 158".]**; `.fc.xml` → target `.fc`; `.include.xml` → returns null (include-only helper); other `.xml` (assets.xml, templates.xml, texts_*.xml) → same path.
- Target doc fetched from cache map `manager+0x70` (`0x1400a7310`): on miss reads current virtual file via `VFS_Exists/Open` (`0x140080500/0x14007ee90`), parses FileDB binary or text XML (`0x14017e1b0`/`0x140173e60`), caches; miss logs `"{} Can't find file to patch: {}"` (`0x145051320`, level 3) prefixed by mod `+0x28`, returns null → patch skipped. **[Job 158, WRONG in part 2026-12-29: mode 0 (.cfg.xml/ordinary .xml) uses only 0x14017e1b0 text XML decode+parse and on missing/read-fail returns null silently (0x1400a84eb, no log); that log (0x1400a7d8f, mod prefix arg4+0x28 or empty) fires only in mode 1/2 (export.bin.xml/.fc.xml); no FileDB binary reader is called in this target path; see "Job 158".]**
- Mod patch file loaded through a mod-file reader (folder/zip lambda; `vt2` call `0x1400a872e`), parsed as XML.
- `0x140194730` gathers ModOp contexts; requires root name exactly `ModOps` (`"Doesn't contain ModOps root node"` `0x145065318`, `"Failed to get root element"` `0x145065288`, level 4 through `0x14018e8d0`). A `.xml` root that is not `ModOps` therefore logs the error and changes nothing (**PROVEN in code**; external "other files replace" holds for non-XML files; XML is patch-only in 1800).
- Each op executed with `0x140193320(op, targetNodeHolder, activeModsMap=manager+0x50)`; `manager+0x50` is the map of loaded mod keys used by `#ModID` conditions (filled at `0x1400a6740`). After all mods, `0x1400a8db0` commits every cached doc to overlay and flags shaders (`.fx`/`.fxh`/`.fxs`) and `data/config/engine/ambientsettings/` paths for reload.

**ModOp types (`0x1401923c0` enum):**
- `Add` (`"add"`, enum 1): insert content as children of each matched node (`0x14017e4d0`).
- `AddNextSibling` (`"addNextSibling"`, 2): insert content after matched node (`0x14017e5e0`).
- `AddPrevSibling` (`"addPrevSibling"`, 3): insert content before matched node (`0x14017e6f0`).
- `Remove` (`"remove"`, 4): delete matched node (`0x14017e7d0`).
- `Replace` (`"replace"`, 5): add content as next sibling then delete old node (`0x14017e5e0` + `0x14017e7d0`).
- `Merge` (`"merge"`, 6): recursive merge by child tag name; matching children recurse (`0x140195dd0`), unmatched source children appended to target, source attributes copied (`0x140195ac0`).
- `Group` / `Include` (treated as type 7 by `0x1401923c0` via attribute presence; Group children executed via `0x140194730`/`0x140193320` recursion).
- Unknown type string → enum 0, logs invalid ModOp type (`0x140192710`).
- **NOT PRESENT in 1800:** `append`, `prepend`, `Asset` as types, `MaxRepeat` (text search: only unrelated `MaxRepeatTime` `0x14549b110`). Case-sensitive exact spellings above.

**Target selection:**
- `Path` (`0x145065354`): XPath 1.0 expression evaluated by `0x14018f2c0` → `0x140186b20` on target doc. Supports `@<number>` lookup syntax compiled by `0x140190230` into `//Asset[Values/Standard/GUID='<n>']/<rest>` (also `//Assets[Asset/Values/Standard/GUID='...']`, `//Asset/Values[Standard/GUID='...']`, `//Values[Standard/GUID='...']`, `//Template[Name='...']` depending on target document kind `+0xa8`: 1 generic, 2/3/4 asset/values shapes, 5 templates). **WRONG, 2026-12-29, for `@`: `@<n>/<rest>` becomes `//Values[Standard/GUID='<n>']/<rest>` (`0x140190b48`, kind 2), not `//Asset[...]`, which is what the attribute `GUID` gives (`0x140191e9a`, kind 1); `@` is read only where the change has no `GUID` (`0x140190754`). Used by `rust/files/src/patch/ops.rs`, `numbered`; found again by the text `@%d`.**
- `GUID="<n>"` attribute (read `0x194a22`): creates per-GUID op with implicit asset GUID lookup (`0x1968f0`/`0x196a90`); `Template="<name>"` (`0x194aa9`): implicit template-name lookup (`0x196d60`); supplying both → error `"Cannot supply both \`Template\` and \`GUID\`"` (`0x145065728`). Multiple GUIDs may be listed (split by `0x14018dc30`).
- `Property` helper attribute: **NOT FOUND** in 1800 (community lists it 117/2070 only).
- `AllowNoMatch` (`0x145065390`): presence sets ctx `+0xb8`; when target match is empty, suppresses the mod warning (`0x193e35` branch logs only verbose `"No matching node for Path \"{}\""` via `0x196870`/`0x198f00`; without it builds detailed `"No matching node for Path \""` `0x1450656c0` + path and writes error/warning via `0x14018e7f0`).
- `Content` attribute (`0x145065388`): evaluated as XPath/expression (`0x18f2c0` on ctx `+0x170`), result node-set substituted for each `<ModOpContent />` in children; if `Content` is present the ModOp must be empty or contain only `<ModOpContent />`, else error `"ModOps with 'Content' attribute must be empty or contain '<ModOpContent />'"` (`0x145065650`). Without `Content`, inline child nodes of `<ModOp>` are the content. Errors formatted `"{}: {} ({}:{})"` (`0x145065308`) = file/context, message, line:col.
- `Condition` attribute (`0x145065348`): XPath/expression evaluated before op; passes on non-empty node-set (leading `!` negates, `0x18e9b0` sets `+0x19`; `#mod-id` checks loaded-mod map `manager+0x50`, with `!` negation; `@GUID` lookup works inside); mismatch skips op and logs `"Condition not matching {} in {} ({}:{})"` (`0x145065760`). Same conditions on `Group`/`Include`.
- `Skip` attribute (`0x145065754`): presence alone on any child of `<ModOps>` skips it (value ignored; `0x140194930..0x1401949b9`).
- `Include File="..."` (`0x145065700`, attribute name `File` `0x145065720`): same as Group but child ops loaded from another XML file; path resolve: leading `/` (string `0x145050448`) strips to mod-root-relative; otherwise relative to including file (`0x140197500` + `0x140086240` + `0x1400bdef0`); missing/empty doc → logs `"Include file missing or empty: <path>"`; cycles/nesting depth not explicitly bounded in 1800 read (recursion guard **UNKNOWN**).
- `ModOpContent` (`0x1450656a0` `.//ModOpContent`) and `ModOpTemp` (`0x1450656b0`) are engine internal temp nodes (`0x1874c0`), not user op types.

**Texts and templates:** identical generic path. A mod supplies an XML file with root `<ModOps>` at the game virtual path (`data/config/gui/texts_<lang>.xml` for texts; `data/config/export/main/asset/templates.xml` for templates (`0x145055220`)). Target doc loaded via `0x1400a7310` cache (FileDB binary **[Job 186, 2026-12-29: for export.bin the FileDB-binary-to-DOM statement is true (mode 1, `0x1401b54c0`); see "Job 186".]** → DOM), ModOps applied by `0x140193320` (texts use `//Values[Standard/GUID='...']` lookup kind; templates use `Template="Name"` → `//Template[Name='Name']`, kind 5, `0x192c30`), then `0x1400a8db0` serializes and commits patched FileDB back to overlay. **[Job 158, WRONG in part 2026-12-29: in this loader call target docs are text XML parsed by 0x14017e1b0 (pugixml 0x1401759f0) and written back by 0x14017e820/0x14017d2e0, not FileDB binary; see "Job 158".]** No separate text/template code path exists — same engine, only lookup forms/doc kind differ.

### (e) What is logged to `mod-loader.log` (PROVEN messages, levels, format)

- File: `<Documents>\Anno 1800\log\mod-loader.log`, created/attached by `0x1403c3d80` → `0x14016faf0`; logger format `0x145064708` `[%Y-%m-%d %T.%e] [%^%l%$] %v`.
- Numeric levels used: `2` info, `3` warning, `4` error (proven call arguments; level names inferred from message content/format).
- Info (level 2): `"Load mods"` (`0x1450510c8`), per mod `"Load {} ({}, {}) from {}"` (`0x145051038`), `"Loading complete"` (`0x145051288`), `"No active mods available"` (`0x145051148`).
- Warnings (level 3): `"{} is missing a dependency: {}"` (`0x145051088`), `"{} Can't find file to patch: {}"` (`0x145051320`), `"{}: {} ({}:{})"` XML warning channel (`0x14018e7f0`, e.g. `"No matching node for Path ..."` when AllowNoMatch not set, `"Condition not matching {} in {} ({}:{})"` via separate logger `0x1991a0`), `"Failed to construct speculative path lookup: \""`-style lookup diagnostics, `"Speculative path failed to find node with path {} {}"` (`0x1450652d0`).
- Errors (level 4): `"modinfo.json of {} has errors"` (`0x1450517f8`), `"{}: modinfo.json: {}"` (`0x1450516c0`), `"Invalid characters in path: {}"` (`0x145051638`), `"Failed to open zip archive: {}"` (`0x145051678`), `"{} is incompatible with: {}"` (`0x145051068`), `"Doesn't contain ModOps root node"` (`0x145065318`), `"Failed to get root element"` (`0x145065288`), `"Cannot supply both \`Template\` and \`GUID\`"` (`0x145065728`), `"Include file missing or empty: "` (`0x145065700`), `"ModOps with 'Content' attribute must be empty or contain '<ModOpContent />'"` (`0x145065650`), `"No matching node for Path \""` / `"No matching node for Path \"{}\""` (`0x1450656c0/6e0`), JSON field errors `"{} is missing"` (`0x145053518`), `"{} must be a simple value"` (`0x1450534e0`), `"{} must be an array"` (`0x145053500`), `"{} can only contain simple values"` (`0x145053528`).
- Debug/verbose (`0x198f00`): `"Looking up {}"` (`0x145065638`), `"Time: {}ms {} ({}:{})"` (`0x1450655e8`), `"Speculative path failed..."`.
- Not in `mod-loader.log` (progress UI text source): `"Loading mod {} / {}: {}..."` (`0x14509bad0`, `0x1403c5c40` → `0x141c5a8b0`).

### What viewer (`rust/files/src/mods.rs`) can rely on

Use: root order + flags, `activations.json disabledIds` + profile lists, folder/zip discovery, `-` skip, `modinfo.json` fields (ModID/Version/LoadAfterIds/DeprecateIds/ModDependencies/IncompatibleIds), version-highest dedupe, two-phase topological order with lexical ready-map tie-break, overlay replacement last-wins, XML patch engine (all types/attributes above), target doc cache + final FileDB commit, mod-loader.log values. Must implement files/extraction without hard-coded game values beyond proven formats (all names/paths above are engine strings, not copied data).

### Lead confirmations / old-doc marks

- **confirmed 2026-12-29:** old `ANNO1800-FILE-TYPE-ENGINE-MAP.md:1237/1721` (`ModManager` strings, `modinfo.json` fields) still stand (current virtual addresses `0x1450…`); old line 1722 "Mod-to-mod sort function not traced — NOT FOUND" is now **PROVEN** (`0x140171ac0`, `0x140172900`, `0x140172160`, `0x140171280`).
- **confirmed 2026-12-29:** `.lnk` in code (`0x1400a3ac0`, path `0x1450510a8`); GUID-range claim from community is not read by the loader.
- **NOT PRESENT in 1800:** `Anno` modinfo check, `Options`/`Scripts`, ModOp `append`/`prepend`/`Asset`, `MaxRepeat`, `Property` attribute, `$auto`. **[Job 158, confirmed 2026-12-29: `text "$auto"` = 0; additionally `.ifo.xml` absent (`text "ifo.xml"` = 0); ModOp types/attributes 0x1401923c0/0x14018f810/0x140194730 contain only the set above; see "Job 158".]**

### Open / UNKNOWN / NOT FOUND

- Exact path and file name of mod.io SDK user data storing profile lists (`localMods`/`modIOMods`) — **UNKNOWN** (written through SDK `0x141446e70`; profile object fields `+0x108/+0x120/+0x138` proven).
- Writer of `<root>\activations.json` in exe — **NOT FOUND** (only reader `0x1400aae40`).
- Exact late-phase propagation from a late mod to mods that load after it (`+0xd0` setup) — **UNKNOWN** (only `"*"` flag at `+0x90` proven).
- `0x1403b3a00` mod.io storage folder internal layout / how zip entries and nested folder order inside a `CSortedArchive` are ordered for duplicate paths within one mod — **UNKNOWN**.
- Exact trigger/recursion guard for `Include` cycles in 1800 — UNKNOWN; exact Merge match tree beyond tag-name recursive match — INFERRED from code flow.

