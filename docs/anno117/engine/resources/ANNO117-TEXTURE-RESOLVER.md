# ANNO 117 — texture resolver (Anno117.exe)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [Job 119 — installed build (2026-12-27): the short answer, PROVEN](#job-119--installed-build-2026-12-27-the-short-answer-proven)
- [0. Method and the tool gap this note closes](#0-method-and-the-tool-gap-this-note-closes)
- [1. The two format strings that exist in Anno117.exe](#1-the-two-format-strings-that-exist-in-anno117exe)
- [2. `%ls%d/%ls.dds` is the material-map builder, not a slice rule — PROVEN](#2-lsdlsdds-is-the-material-map-builder-not-a-slice-rule--proven)
- [3. The file-system loader (`CTextureManagerFS::LoadTexture`, installed `0x142392920`) — PROVEN](#3-the-file-system-loader-ctexturemanagerfsloadtexture-installed-0x142392920--proven)
- [4. Texture quality and mip selection (installed exe, job 119, PROVEN)](#4-texture-quality-and-mip-selection-installed-exe-job-119-proven)
- [5. UNKNOWN (residual, tried)](#5-unknown-residual-tried)
- [6. Viewer status and what to change (installed rule vs current Rust)](#6-viewer-status-and-what-to-change-installed-rule-vs-current-rust)
- [7. Left over](#7-left-over)
<!-- contents: end -->

> **Older build.** Addresses here are those of the Anno 117 exe with SHA-256 `12C74B5C...`, unless marked *installed*; `tools/Anno117.exe` and its database in this text mean that one too. Since 2026-12-25 `tools/Anno117.exe` in this project is the installed game (`4FCB96B3...`): look the code up again there before you use an address (AGENTS.md, section 7).

Game: **Anno 117 - Pax Romana** (`Anno117.exe`, PE 0x140000000..0x157203910). Everything below was read
from **Anno117.exe only**; no Anno 1800 address or rule is used as evidence (the 1800 pipeline was
only the hint for what to look for).

Labels: **PROVEN** = decoded instruction or a byte found in the shipped exe; **INFERRED** = says what
suggests it; **UNKNOWN** = not found, with what was tried.

## Job 119 — installed build (2026-12-27): the short answer, PROVEN

Build read: installed `Anno117.exe`, 390,386,168 bytes, 2026-12-10 16:23, SHA-256
`4FCB96B3706A1126615B8BEC855A00610F8E66C89C4C323BEBAD2FB73B9D9F65`. Every address in this block and in
§2.4, §2.5, §3 and §4 is this build. Code at addresses >= `0x1478ed000` is protected and was not read;
such targets are called UNKNOWN.

**What the texture manager does with a path** (`0x1426045e0` for MATERIAL input type 0x0E ->
`0x142603cb0` -> `LoadTexture 0x142392920`):

1. **Clean** (`0x142603ce0 -> 0x140413ea0`): ASCII lowercase, `\` -> `/`, leading `/` stripped unless
   `//`. One key: FNV-1a 64 of the cleaned path (`0x142603cfa..0x142603d34`), map `manager+0x1748`
   (`0x142603d8a`); a hit returns the same object and only sets state `+0x48` to 4 (`0x142603dae`).
   No folder, people or space rewrite.
2. **Made file name** (`0x142603ec2 call 0x142607f30`; wrapper `E9 7B DB 99 08` = jmp protected
   `0x14afa5ab0`): result copied to `texture+0x70` (`0x142603ec8..0x142603ee5`). The body is protected
   UNKNOWN. Shipped output convention for authored `.psd/.tga/.png` is `<stem>_0.dds` (see §2.4;
   38,963 live `_0.dds`; the plain exporter copy `0x142416ec0` proves the `_0.dds` suffix rule).
3. **Fallback order, at most two names**: tested only if bit 0 of `[0x14746f0c8]+0x74` (`0x142603eae`,
   initialised to 1 by engine ctor `0x1422ac12e`) is set: made name via `0x1403acaa0`
   (`0x1426040d3`); if absent, the cleaned path replaces `+0x70` (`0x142604190..0x1426041aa`). Then
   one existence/size test `0x1403ded60` (`0x1426041e2`, tail to protected `0x1480ece30`) sets `+0xa4`
   = size or 0 (`0x1426041e7..0x1426041ef`). If bit 0 is clear, only the made name is tested.
   **No `_1/_2`, no other suffix, no other folder.**
4. **Missing**: `+0xa4 = 0` -> `LoadTexture 0x142392920` fails the size test
   (`0x14239295a..0x142392968`: `lea eax,[rsi-1]; cmp eax,0x95fffff; ja`) -> failure logger
   `0x142392e80` ("Loading texture file {} failed" + newline), empty result, no bytes read; the binder uses
   the device DefaultTexture at `[0x1472e71c0]+0x298` (zero R8G8B8A8_UNORM, `0x142388520`). No
   substitute file.
5. **Quality picks mips inside the one file, not another file**: raw Texture level byte
   `[0x1472e71b0]+0x68` -> `+0x1e8` = 2/1/0 for levels 0/1/>=2 (`0x1422aa857..0x1422aa889`).
   `0x142608070` computes texture `+0xaa` (finest allowed mip index) and `+0xa9` (coarsest allowed)
   from `imageinfos.dat` record `+9` / mips, capped at 4 for arrays, own min `+0xa3` bits 1-2, `-1` if
   bit 3; quality is ignored for kind 9 and special `_lod4_` kind 4 rule; start mip
   `+0xa8 = min(manager+0x1730, +0xa9)` (`0x142604200..0x14260422a`) where `manager+0x1730 =
   manager+0x60+0x16d0` = 5/6/7 (`0x142400030`). Full rule: §4.


> **Evidence-base correction (2026-12-05; supersedes the 2026-11-30 "packed exe" note).** `Anno117.exe` is **not**
> packed in the sense that note claimed: Binary Ninja's view (view_1, `tools/Anno117.exe.bndb`) is the same file at
> the same addresses (BN reads `CEngineSettings` at `0x14555f918`, the address the PE section table gives). The
> "withdrawn" byte-scan VAs in §1 and §4 were correct all along — `%ls%d/%ls.dds` is at `0x14557d860` (UTF-16),
> `%ls_%04d.png` at `0x14556dbe0`, `TextureQuality` at `0x1456a3938` (PROVEN, BN read 2026-12-05; cross-check table
> `research/anno117/engine/tables/ANNO117-STRING-VA-CROSSCHECK.tsv`). The confusion came from quoting **Anno 1800**
> string addresses as "BN 117" addresses. The exe is protected at its entry and its section names are non-standard
> (`docs/anno117/engine/ANNO117-ENGINE-MAP.md` §1-§2), but file, BN and instruction addresses are one address space.
> One real consequence remains: code references live in sections the PE header does not mark executable, so
> `pe_xrefs.py` must be run with `--all-sections` to find them.

## 0. Method and the tool gap this note closes

Binary Ninja (view_1) exposes function xrefs and *data* xrefs, but **no code reference to an arbitrary
address**, and its indexed string list does not cover UTF-16. Both blocked the first attempts: the
`%ls...dds` formats and the texture-manager function-name strings have no usable reference in the MCP
surface.

Added for this job: **`tools/annore/pe/pe_xrefs.py`** (commit in this note's history). It parses the PE
section table, finds a string as ASCII and UTF-16LE, and scans the executable sections for the
instructions that reference the address — RIP-relative `lea`/`mov` (`48/4C 8D|8B`, modrm mod=00 rm=101)
and absolute `mov r64, imm64` (`48/49 B8..BF`). `--find "<string>"` locates and resolves it;
`--to 0xADDR` accepts a known VA. Output is `kind -> target file_off insn_va`, and `insn_va` feeds
`bn_step.py at <va>`.

## 1. The two format strings that exist in Anno117.exe

| String | Where | References | Meaning |
|---|---|---|---|
| `%ls%d/%ls.dds` (UTF-16) | `0x14557d860` (UTF-16; BN read confirms the bytes) | one: insn `0x14a68b90c` in `sub_14a68b810` (BN-resolved function; the format literal is PROVEN by its use there) | **PROVEN**: material-map name, see §2 |
| `%ls_%04d.png` (UTF-16) | `0x14556dbe0` (UTF-16; BN read confirms the bytes) | two: insns `0x14234987f`, `0x142349956` in `sub_142349500` | **PROVEN format**, consumer UNKNOWN; 117 slices some PNG sequences with a 4-digit index |
| `%ls_%d_%u_lod%u\n` (ASCII) | `0x14557ef20` | one: insn `0x1424136f1` in `sub_1424131b0` | **PROVEN**: a log/debug format (ends `\n`, sits next to `vn %f %f %f\n`), naming texture + int + uint + lod; not a path |

**No slice-format literal was found** for `_%u.dds`, `_%d.dds`, `%ls_%u.dds`, `%ls_%d.dds` — a byte search of the
whole shipped exe in both ASCII and UTF-16LE returns 0 occurrences, so the *literals* are **NOT PRESENT** (PROVEN,
2026-12-05; table `research/anno117/engine/tables/ANNO117-STRING-VA-CROSSCHECK.tsv`; Anno 1800 does have
`%ls_%u.dds` at its `0x14520d238`, so this is a real difference between the games). A suffix built in code
(number-to-string then append) remains possible, so the 117 split/slice rule stays **UNKNOWN** — but no longer
because of packing.

## 2. `%ls%d/%ls.dds` is the material-map builder, not a slice rule — PROVEN

`sub_14a68b810` (`0x14a68b810..0x14a68b9a4`) builds a name from its inputs:

- appends the literal `u"/materialmaps/"` (14 chars) — `sub_1423e5330`/`sub_1403a93d0`;
- then prefixes `u"matid"` when `arg4 != 0`, otherwise `u"matalpha"`;
- the `%ls%d/%ls.dds` format supplies `<prefix><int>/<leaf>.dds`.

Input -> output: (name in `arg2`, int level in `arg3`, flag `arg4`) -> one path of the shape
`<base>/materialmaps/matid|matalpha<N>/<leaf>.dds`. **Consumer (PROVEN, 2026-12-05):** `sub_1423fa4b0`
(`0x1423fa4b0..0x1423fa691`) — the terrain material-map loader. It builds **both** paths for the same material
record (flag 1 = `matid`, flag 0 = `matalpha`), creates both textures through `sub_142602b60`, and stores the two
texture objects at `arg1+0x18` and `arg1+0x20`; it is called from `sub_14a6dbc90`. This is terrain material-id /
material-alpha map naming, **not** the general `_N.dds` slice selection.

### 2.1 Load-by-path and the texture cache (PROVEN)

`sub_142602b60` (`0x142602b60..0x1426032bf`) is the manager's **load-texture-by-path** entry used by the
material-map loader and many other resource loaders:

1. it converts the UTF-16 path and computes **FNV-1a 64** over it (`0xcbf29ce484222325` offset basis,
   `0x100000001b3` prime — the loop is visible in the decompiled head);
2. it probes the cache map at **`CTextureManager+0x1748`** (`arg1[0x2e9]`, the map `+0x1748`/`+0x1750` in the
   decompiler's folded form) with the hash;
3. on a miss it calls the manager's virtual slot **`+0x110`** — vtable `0x14556bae8+0x110` = thunk `0x142392b60`,
   which jumps to `0x14a4f3510`. That function is a constructor of a 0x198-byte texture object (vtable
   `data_14556bfa0`, embedded sub-object at `+0xb0` with vtable `data_14556c070`, level/format fields at
   `+0x90..+0xa8`, default format constant `0x10000`).
4. the caller then fills/loads the object for the requested path. **Object population (PROVEN):** `sub_142602b60`
   sets the object's flag word at `+0x48` (`(old & ~3) | 4`, i.e. state 4), stores the path string at `+0x50`,
   copies the descriptor at `+0x90`/`+0xa0`, computes a secondary key with `j_sub_14ae41310` and stores it at
   `+0x70`. **Engine rule:** a path containing the substring **`graphics/portrait`** (`u"graphics/portrait"`, len
   0x11) forces the descriptor's format marker (`*(&desc+0xe) = 2`); the same override happens when the request
   descriptor's byte at `+0xd` equals **9**. The actual DDS byte fetch after this population is not yet traced
   (UNKNOWN — likely the streaming pump, engine vtable slot 9).

The neighbouring FS-interface slots are `+0xF8` = `LoadTexture` `0x1423917f0`, `+0x100` = `0x142392030`,
`+0x108` = request entry `0x1423927f0`, `+0x110` = the load-by-path create above, `+0x118` = `0x1423929e0`.
So 117 has **two** texture entry families: the queued request entry (`+0x108`) and the synchronous
load-by-path (`+0x110` + cache). The material-map loader uses the synchronous one.

**Cache structures on the new object (PROVEN):** after population the manager inserts the texture into
`+0x1748` (key = FNV-1a 64 of the path), into `+0x1788` (key = FNV-1a 64 of the object's `+0x70` secondary key),
and into an ordered set/tree at `+0x1ab0` keyed by the object pointer (`sub_1403ec600` + tree walk), i.e. a
residency/eviction index. The exact eviction policy is INFERRED (ordered by pointer, semantic UNKNOWN).

**Descriptor derivation and ready lists (PROVEN):** on a cache miss the loader derives the descriptor from the
resource header words `h0`/`h1`:

- format = `table[h0 & 0xf]`, table at **`0x145584a48`**; a second table at **`0x14558c7c0`** supplies the
  `+0xc` field;
- width = `(h0 >> 4) & 0x3fff`, height = `h0 >> 0x12`; depth = `h1 & 0x3fff`, mips = `h1 >> 0x16`,
  slices = `(h1 >> 0xe) - base`;
- descriptor bytes `+0x8 = 0xdfff`, `+0xb = 2`.

It then writes the secondary map at **`+0x1740`** (`j_sub_14a6e2d90`) and pushes a 16-byte record (object pointer +
state) into the vector at **`+0x1a28`** when `arg4 == 0`, or **`+0x1a40`** when `arg4 == 1` (the materialmap loader's
`matalpha`/`matid` flag). On a **cache hit** it only sets the cached object's `+0x48` state to 4. The actual byte
fetch/upload remains UNKNOWN.

**Correction on the lists:** `+0x1a28` is the base of an **array of four 0x18-byte vectors** (begin/end/cap), torn down
by `eh vector destructor iterator(&arg1[0x345], 0x18, 4)` in the manager destructor `sub_142600b30`
(`0x142600b30..0x142600c93`). `arg4 = 0` appends to element 0 and `arg4 = 1` to element 1 (the `matalpha`/`matid`
split); elements 2/3 belong to other texture classes (UNKNOWN). The same destructor clears the globals
`data_1472e1a78`, `0x147469618`, `0x147469610` and destroys the map at `+0x1740` through `sub_1423fe690`.

### 2.2 Concrete consumers of load-by-path (PROVEN)

**Volumetric clouds** — `sub_142484dd0` (`0x142484dd0..0x142485734`, called from `sub_1425704d0`) is the first fully
traced consumer of the synchronous path. It builds four texture paths under the shipped directory
**`data/base/graphics/engine/clouds`** (`0x142484f5c`/`0x142485234`):

| texture | path | stored at |
|---|---|---|
| base noise | `…/clouds/base_noise.dds` | `arg1+8` |
| erosion noise | `…/clouds/erosion_noise.dds` | `arg1+0x10` |
| curl noise | `…/clouds/curl_noise.dds` | `arg1+0x18` |
| cloud types | `…/clouds/cloud_types.dds` | `arg1+0x20` |

Each is requested with `sub_142602b60(nullptr, <path>, <descriptor>, 0)` — i.e. the cache-first load-by-path, flag 0
(the `matalpha` list). The same loader also creates the render targets `VolumetricClouds.SelfShadowCache` and
`VolumetricClouds.PrecipitationReadbackBuffer`. The descriptor carries a `0x1100` value in the field at
`*(&desc + 4)` (format/type field; the exact meaning is still UNKNOWN).

**Terrain compression** — `sub_1423de9d0` (`0x1423de9d0..0x1423dffb9`) is the terrain-compression pass assembler. It
loads the compute effect `data/shaders/fx/terrain_compress.fx` and creates/names its working textures through the
manager interface (the create slot `+0x110` and the neighbouring naming/registration slot `+0x118`), with these names:

`TerrainCompress.DownsampledTex`, `pDecompressedHeightTex`, `CompactedHeightTex`, `HeightTexBC4`, `NormalTex`,
`NormalTexBC1`, `NormalTexBC5`, `CompressedHeightTex`, `HeightMapUploadTmp`, `BC1MapUploadTmp`, plus the upload
buffers `TerrainCompressionUploadBuffer4`, `TerrainCompressionUploadBuffer8` and `ActiveMapUploadBuffer`. It reads the
shader constants `TERRAIN_COMPRESS_THREAD_GROUPS_X` / `_Y` (`0x1423dea1f` / `0x1423dea40`). So the texture manager is
also the engine's **working-texture allocator** for compute passes, not only a file-texture cache — a second, distinct
consumer family (the create/name sequence is decoded below).

**Working-texture creation sequence (PROVEN from `sub_1423de9d0`, first texture):**

1. the caller builds a fixed 17-byte descriptor in `var_1e8` = `10 02 10 02 01 00 01 00 ff ff 02 00 14 02 00 04 00`
   (width `0x0210`, height `0x0210`, format/mip fields `0xffff`, `2`, `0x0214`, `4`; exact field names UNKNOWN);
2. `[manager vtable +0x110](manager)` creates the texture object (0x198 bytes);
3. the name (`TerrainCompress.DownsampledTex`) is copied into the object's **`+0x70`** string — the same secondary key
   the manager hashes into its `+0x1740`/`+0x1788` maps, so `+0x70` is the texture's name;
4. the object's own virtual **`+0x70`** is called with the descriptor (`[object vtable+0x70](object, &desc, 0, 0, &arg)`)
   to create/initialize the resource, after setting `object+0xac = 1`;
5. on failure the loader restores `+0xac`, calls the object's vtable slot 0 with `1` (destructor), and stores null.

So the manager slot `+0x110` is only the **allocation**, while the resource creation is the texture object's own
virtual `+0x70`. The `+0x118` calls seen in other consumers are therefore not creation; their role is still UNKNOWN.

**Terrain material sets** — `rd3d::CTerrainManager::LoadMaterialSet` (`sub_1425fc8d0`
`0x1425fc8d0..0x1425fcebc`, source string `…\RenderEngine\Common\Manager\TerrainManager.cpp` at `0x1425fccff`)
calls `sub_1423f8b30` (`0x1423f8b30..0x1423f902d`), which iterates the material set's texture entries (range at
`+0x20..+0x28`, name at entry `+0x18`, unused flag at `+0x64`) and loads each one through the load-by-path
`sub_142602b60` with the descriptor family `0x10000 / 0xffff / 2 / 0x400 / 0x1e` (fields as in the materialmap
descriptor). **Engine fallback (PROVEN):** when an entry's name is empty, the loader substitutes the shipped defaults
from the pointer table at **`0x145581a00`**:

| index | default texture |
|---|---|
| 0 | `data/base/graphics/engine/default_diffuse.png` |
| 1 | `data/base/graphics/engine/default_height.png` |
| 2 | `data/base/graphics/engine/default_terrain_spec.png` |

Those three strings are the engine's own fallback textures for terrain material sets (they are `.png` shipped files,
not `.dds`), and the table at `0x145581a00` continues with further default/name pointers.

**Material-set definition (PROVEN)** — `sub_1423e34e0` (`0x1423e34e0..0x1423e3a71`) parses a material-set XML
document and reads these keys:

- `Terrain`, `Version` — document/version gate;
- `MaterialSetFileName` — the material-set file name; when absent the engine's default is
  **`data/base/graphics/library/environment/material_sets/default_materialset.xml`** (`0x1423e370d`);
- `ActiveMap`, `AllNormalMapLevels`, `TintMapLevels`, `CoarseHeightMap`, `CoarseDisplacementMap` — the map/texture
  slots the material set defines.

It is called from `sub_142479880`, `sub_142479950` and `sub_14247b0e0` (the material-set loading area), and its
parsed result feeds the texture-entry range that `sub_1423f8b30` later loads (the range at `+0x20..+0x28` with the
name at entry `+0x18`). So the terrain/model texture names are **data**, read from the material-set XML — not engine
constants.

**Model/interior textures (PROVEN)** — `sub_1425945a0` (`0x1425945a0..0x142594d6b`) is `CModelManager`'s
initialisation method. It creates the model allocators (`ModelVBAllocator`, `ModelIBAllocator`, 0xc8-byte objects), the
`cModelInstanceDataBuffer` / `cLastModelOrientationBuffer` buffers, loads `data/shaders/include/constants_model.fxh`,
and then loads model-level textures through the load-by-path:

| shipped path | stored as | shader-constant name |
|---|---|---|
| `data/base/graphics/engine/damage/damage_interior_diff.psd` | local result, registered under the lock at `*0x420` | `cDamageInteriorDiffTex` |
| `data/base/graphics/engine/interior/window_interior_wall_diff.psd` | manager `+0x1810` | `cWindowInteriorTex` |

Both use descriptor values `0x10000 / 0x207ffff / 0x1100 / 0x1e`, and the window texture is validated with the
object's format byte (`+0x9a == 4`) before use. So the model manager owns its own interior/damage textures directly,
separate from the material-set path — the model→material-set→texture link is still UNKNOWN.

**Environment / BRDF resources (PROVEN)** — `sub_142580530` (`0x142580530..0x14258126a`) allocates the 0x20138-byte
environment resource object, creates the shader constant **`cPrefilteredBRDF`**, builds the prefiltered BRDF mip data
with `sub_142583750` (levels `0x200`/`0x100`/`0x80` against roughness constants `0.35`, `0.26`, `0.17`, `-0.15`,
`-0.30`, `-0.45`), and loads two shipped textures through the load-by-path:

- `data/base/graphics/engine/lens/flares.psd` — lens-flare texture;
- `data/base/graphics/engine/brdf/prefiltered_environment_brdf.dds` — BRDF lookup texture.

This is the environment/lighting resource family (adjacent to the sky binder), another distinct consumer of the
manager.

### 2.3 Request-path summary (state, 2026-12-05)

One canonical view of how a texture reaches `CTextureManager` — each row is a proven stage unless marked otherwise:

| stage | function / address | status |
|---|---|---|
| material-set definition | `sub_1423e34e0` (XML: `Terrain`, `Version`, `MaterialSetFileName`, `ActiveMap`, `AllNormalMapLevels`, `TintMapLevels`, `CoarseHeightMap`, `CoarseDisplacementMap`) | PROVEN |
| terrain material set | `CTerrainManager::LoadMaterialSet` `sub_1425fc8d0` → `sub_1423f8b30` (entry range `+0x20..+0x28`, name `+0x18`) | PROVEN |
| engine fallback textures | pointer table `0x145581a00` → `default_diffuse.png`, `default_height.png`, `default_terrain_spec.png` | PROVEN |
| load-by-path | `sub_142602b60`: FNV-1a 64 of the path → cache `+0x1748`; miss → `[manager+0x110]` alloc → object vtable `+0x70` init | PROVEN |
| queued request entry | `[manager+0x108]` = `sub_1423927f0` → `TextureUsageList` `+0x60` → `Initialize` `sub_1423923c0` | PROVEN internal; external caller UNKNOWN |
| working textures | `[manager+0x110]` alloc + object `+0x70` init (`TerrainCompress.*`) | PROVEN |
| clouds | `sub_142484dd0` → four `…/engine/clouds/*.dds` | PROVEN |
| model interior/damage | `sub_1425945a0` → `damage_interior_diff.psd`, `window_interior_wall_diff.psd` | PROVEN |
| environment/BRDF | `sub_142580530` → `lens/flares.psd`, `brdf/prefiltered_environment_brdf.dds` | PROVEN |
| **model material-set textures** (diffuse/normal per material) | not found | **UNKNOWN** |
| DDS bytes after allocation | 0x142393920 -> 0x142473b30 (head: 0x14a1c2040) -> slot +0x78 | PROVEN 2026-12-25, installed exe; `ANNO117-01-CONTAINER.md` 0c point 14 |

### 2.4 From the name in a file to the name that is asked for (PROVEN, installed exe; extended job 119, 2026-12-27)

`0x142603cb0` (1889 B; called `sub_142602b60` in 2.1, old build) works with two names of a texture, not
with one:

1. **Cleaned name (+0x50).** `0x140413ea0` (`0x142603ce0 E8 BB 01 E1 FD`) makes ASCII `A..Z`
   lowercase (`0x140413f30..0x140413f4a`), replaces `\` by `/` (`0x140413f5d`), and strips leading
   separators unless the name starts with `//` (`0x140413f6f..0x1404140bf`). Nothing else: no space,
   skin, people or other folder rewrite. The copy is kept at +0x50 (`0x142603e74..0x142603e93`).
2. **Made file name (+0x70).** `0x142603ec2 E8 69 40 00 00 call 0x142607f30` returns a wstring that is
   copied to +0x70 (`0x142603ec8 lea rbx,[rdi+70h]`, `0x142603ee5 call 0x14038fed0`).
   `0x142607f30` starts `E9 7B DB 99 08` = jmp `0x14afa5ab0` (protected, >= `0x1478ed000`, not read ->
   its internal rule is UNKNOWN). The call site sets `r8=texture`, `rdx=&descriptor on stack`,
   `r9d=t6` (`0x142603ebb..0x142603ec2`); rcx is the cleaned-path pointer left from `0x142603e74`
   (per `short`). Shipped data: authored texture names ending `.psd`, `.tga`, `.png` load
   `<stem>_0.dds`; engine callers that pass `.../engine/default_diffuse.png`, `default_height.png`,
   `default_terrain_spec.png` (table `0x145581a00`) load the shipped `default_diffuse_0.dds`,
   `default_height_0.dds`, `default_terrain_spec_0.dds` (`files` in installed maindata: one file each).
   - Plain exporter duplicate `0x142416ec0` (six calls in the OBJ/MTL exporter `0x142414300`): if the
     name ends `.dds` -> kept (`0x1424171d9..0x142417209`); else if the exact original exists
     (`0x1403deaa0` at `0x142417289`) -> kept; else cut at the last `.` (`0x14241730e`) and append
     UTF-16 `_0.dds` (literal `0x145561298`, `0x1424173a0`). This proves the convention; it is the
     exporter, not proof of the protected loader body.
3. **Option bit and fallback order.** `t6 = byte [[0x14746f0c8]+0x74] & 1`
   (`0x142603ea7 48 8B 05 1A B2 E6 04`, `0x142603eae 44 0F B6 60 74`, `0x142603eb3 41 80 E4 01`).
   `+0x74` is initialised to dword `1` by the engine ctor `0x1422ac0c0` at `0x1422ac12e`
   (`C7 41 74 01 00 00 00`); no other plain writer found (the protected init target `0x14a206910`
   was not read -> UNKNOWN whether it rewrites the field). If `t6 == 0`
   (`0x14260409e 45 84 E4; 0x1426040a1 0F 84 08 01 00 00 je 0x1426041af`), the made name is used
   directly; no imageinfos lookup and no fallback. If `t6 != 0`:
   - `0x1403acaa0` asks whether the made name exists (`0x1426040d3 E8 C8 89 DA FD`; cuts the name at
     `|` first at `0x1403acb2b..0x1403acb39` -> `0x1403deaa0`). Yes -> its `imageinfos.dat` record is
     looked up (`0x142285a30` at `0x142604143`); if dword `[record+4] & 0x40000000`
     (`0x14260415b F7 46 04 00 00 00 40`), bit 3 is set in `+0xa3`
     (`0x142604175..0x142604188`); 0 of 151,975 shipped records have that bit.
   - No -> **the cleaned name of step 1 replaces +0x70** (`0x142604190 48 8D 57 50 ...`,
     `0x1426041aa call 0x14038fed0`) and no imageinfos record is used (`v33=0`).
4. **One existence/size test, no third name.** `0x1426041e2 E8 79 AB DD FD call 0x1403ded60` (tail
   -> protected `0x1480ece30`) tests the name at +0x70; `0x1426041e7 33 C9 84 C0 0F 45 4D D7
   89 8F A4 00 00 00` stores size or 0 in `+0xa4`. Missing -> size 0 -> §3 (failure log, DefaultTexture).
5. **Afterwards.** `0x1426041fb E8 70 3E 00 00 call 0x142608070` (§4), then `+0xa8` is picked
   (`0x142604200..0x14260422a`), descriptor dims are derived from the record when `v33 != 0` and
   `[record+0xc] & 0xfffffff != 0` (`0x142604231..0x142604312`). `0x142607f30` is called a second
   time at `0x142604323` (same `rdx/r8/r9`; return unused); the key at `[rbp-59h]` is inserted into
   map `manager+0x1740` with `texture+0x70` (`0x142604338 E8 03 B5 DF FF call 0x1423ff840` ->
   `0x14a886a90`), and a 16-byte record `{texture, -1}` is appended to the vector chosen by arg4
   (`+0x1a28` array, material path arg4=0; `0x142604341..0x142604375`).

**Shipped data checked (installed maindata index, live entries after tombstones):** 126,230 live
`.dds`; 38,963 end `_0.dds`; 38,951 of their stems have only `_0`, the other 12 are
`data/base/graphics/library/building_parts/roman/temp_test_data_textures/*` (12 stems with `_1.._4`,
48 files; no normal material uses siblings). 7,568 live `.dds` paths contain `_lod4_` (e.g.
`data/dlc03/graphics/egypt/buildings/3rd_party/lighthouse/maps/lod4/pbr_lighthouse_egypt_01_lod4_diff_0.dds`,
128x128 BC7, 8 mips, 22,020 B). 12 live stems have both `foo.dds` and `foo_0.dds` (e.g.
`data/base/graphics/library/ambient/planar_clouds/roman_01/quad0.dds` and `quad0_0.dds`); which one
the protected builder prefers for a `.dds` input is UNKNOWN. `imageinfos.dat` is 4,863,200 B =
151,975 x 32 B and covers 126,175 of 126,230 live `.dds` plus 431 `.png` (existing count, §4).

### 2.5 Installed manager identity, factory and vtable (PROVEN, job 119, 2026-12-27)

- **MT_TEXTURE id 3** is created by backend factory `0x14235a470` (from engine vtable +0x30; older doc
  `sub_142359340`), case 3 at `0x14235a5e2`:
  `B9 10 21 00 00 mov ecx,0x2110; 0x14235a5e7 E8 04 26 BC 02 call 0x144f1cbf0;
  0x14235a5f7 E8 34 71 2A 00 call 0x142601730; 0x14235a5fc 48 8D 05 1D 6A 21 03 lea rax,[0x145571020];
  0x14235a603 48 89 03 mov [rbx],rax`.
- Constructor `0x142601730` (1282 B) names itself `CTextureManager` (`0x1455a28e0`, used at
  `0x1426017de`), builds maps `+0x1740/+0x1748/+0x1788` and the four 0x18-byte vectors at `+0x1a28`,
  and publishes `[0x1472e7300]=this` at `0x142601c17` (`48 89 3D E2 56 CE 04`). The material path
  `0x1426045e0` loads that global and passes it to `0x142603cb0` (`0x1426046fe E8 AD F5 FF FF`). The
  factory also stores the same pointer at `[0x1472e71b8]` (`0x14235a689 48 89 1D 28 CB F8 04`).
- Primary vtable `0x145571020` (`0x14235a5fc`); secondary tables at object `+0x20` = `0x145570f70`
  (`0x14235a606..0x14235a60d`) and `+0x2090` = `0x145570ff0` (`0x14235a611..0x14235a618`). Key slots
  read from the installed table: `+0x90` `0x142525fe0`, `+0xa0` `0x142603620`, `+0xa8` `0x142603ac0`,
  `+0xb0` `0x142603690` `CTextureManager::UpdateEngineSettings` (name string `0x1455a2878`),
  `+0xb8` `0x142603c30`, `+0xf8` `0x142392920` `rd3d::CTextureManagerFS::LoadTexture` (name string
  `0x14557fef0`; slot at `0x145571118`), `+0x108` `0x142393920` request/bytes entry, `+0x110`
  `0x142393c90` thunk -> protected `0x14a686520` texture-object allocator (`0x142603dc1 FF 90 10 01 00 00
  call [rax+0x110]`).
- `CTextureManagerFS` is **not a second object**: its methods are slots on this vtable and use this
  object's fields (`+0x20a8` ready list, `+0x20c0` upload list, `+0x2108` in-flight bytes).
  `rd3d::CTextureManagerFS::Initialize` = `0x1423934f0` (name string `0x14557ffa0`);
  `LoadTexture::<lambda_3>` = `0x142392e80` (name string `0x14557fea8`).
- Older-build to installed addresses (old sections §1-§3): load-by-path `0x142602b60` ->
  `0x142603cb0`; ctor `0x1426005e0` -> `0x142601730`; backend factory `0x142359340` ->
  `0x14235a470`; LoadTexture `0x1423917f0` -> `0x142392920`; lambda_3 `0x142391d50` -> `0x142392e80`;
  Initialize `0x1423923c0` -> `0x1423934f0`; request entry `0x1423927f0` -> `0x142393920`; thunk
  `0x142392b60` -> `0x142393c90`; vtable `0x14556bae8` -> `0x145571020`.

*Viewer:* `Game::pick` (`rust/files/src/game.rs`): `_0.dds`, then the name itself. What its older
guesses answered: `docs/shared/engine/game-data-scan.md`, "What our search for a named file answers".
Current view and what to change: §6.

## 3. The file-system loader (`CTextureManagerFS::LoadTexture`, installed `0x142392920`) — PROVEN

Installed function-name strings (own assertion/logging paths):

| String | Address | Function |
|---|---|---|
| `bool __cdecl rd3d::CTextureManagerFS::LoadTexture(const struct r...` | `0x14557fef0` | `0x142392920` (1084 B; vtable slot `+0xf8` at `0x145571118`) |
| `rd3d::CTextureManagerFS::LoadTexture::<lambda_3>::operator ()` | `0x14557fea8` | `0x142392e80` (718 B) |
| `rd3d::CTextureManagerFS::Initialize` | `0x14557ffa0` | `0x1423934f0` (1059 B) |

`0x142392920(manager, request*, priority)` takes the texture object as `*request` (`t4 = [arg2]`;
`request+8` is an explicit mip index, `-1` = use `texture+0xa8`, `0x142392ac0..0x142392ad2`). The
texture object fields it uses (all installed instructions):

```
+0x90 word width, +0x92 height, +0x94 depth, +0x96 level count
+0x9a byte format, +0x9c flag/pointer, +0xa0..+0xa3 descriptor word (low byte data offset, flags)
+0xa4 dword file size (0 = missing; 0x14239295a 8B B7 A4 00 00 00)
+0xa8 byte start mip index (present), +0xa9 coarsest allowed, +0xaa finest allowed
+0xab byte; when set request+8 is copied to result+0x44 (0x14239299d..0x1423929a4)
+0x70 wide file name passed to the read request
```

- **Size / 150 MiB check** (`0x14239295a..0x142392989`): `8D 46 FF 3D FF FF 5F 09 77 1F` =
  `lea eax,[rsi-1]; cmp eax,0x95fffff; ja 0x142392989 (v3=0)`: size 0 or > 0x9600000 (150 MiB) is not
  read. In flight bytes `[manager+0x2108]`: `0x14239296a 8B 89 08 21 00 00; 03 CE; 81 F9 00 00 60 09;
  76 07` accepts if `used + size <= 0x9600000`, else returns false (refused, caller retries later).
- **Missing texture**: `0x1423929c2 85 F6 75 28 test esi,esi; jne 0x1423929ee`; zero-size path formats
  an empty record and calls `0x142392e80` at `0x1423929e4` (`E8 97 04 00 00`), which logs
  `"Loading texture file {} failed\n"` and pushes an empty result into the ready list at
  `manager+0x20a8`; no bytes are read and no other path is tried. The binder `0x142401c30` then binds
  the device DefaultTexture at `[0x1472e71c0]+0x298` (zero R8G8B8A8_UNORM, built by `0x142388520`);
  `0x142403130` fills all 0x8000 slots with it ([data-loading-speed.md](../data-loading-speed.md),
  "A texture file missing at the named path").
- **Valid texture**: the descriptor tests at `0x1423929ee..0x142392a71` select whether mip-tail reads
  apply; `0x142392ac0..0x142392b25` recompute full width/height/depth (`stored << current mip`), call
  the protected mip-offset helper `0x14a89c040` (UNKNOWN) and add the data offset `+0xa0`; if the
  offset is below the file size `+0xa4`, the read starts there (`+0x46=1`) else from 0 (`+0x46=0`).
  The read request is made through `0x1423b4050` at `0x142392cce` with the name at `+0x70`; finished
  bytes are decoded/uploaded (`0x142393920 -> 0x142473b30 -> 0x1423934f0`). Mip-tail details and the
  150 MiB retry queue are in [data-loading-speed.md](../data-loading-speed.md) line 15.

## 4. Texture quality and mip selection (installed exe, job 119, PROVEN)

**Setting to numbers.** Live renderer settings block = `[0x1472e71b0]`; raw Texture level is dword
`+0x68`. `0x1422aa410` writes `+0x1e8` (`0x1422aa857 8B 4B 68; ... 0x1422aa869 89 B3 E8 01 00 00;
0x1422aa878 C7 83 E8 01 00 00 01 00 00 00; 0x1422aa889 C7 83 E8 01 00 00 02 00 00 00`):

| raw Texture level `+0x68` | `+0x1e8` (mips skipped wanted) | budget `+0x148` | start index `+0x16d0` (`manager+0x1730`) | finer step `+0x16c8` | coarser step `+0x16cc` |
|---:|---:|---:|---:|---:|---:|
| 0 Low | 2 | 500 MiB | 7 | 3 | 4 |
| 1 Medium | 1 | 650 MiB | 6 | 4 | 3 |
| 2+ High..Ultra | 0 | 1,536 MiB | 5 | 5 | 2 |

The budget/step numbers are written by `CTextureStreaming::UpdateEngineSettings` `0x142400030` into
`manager+0x60` (`+0x16c8/+0x16cc/+0x16d0` at `0x14240028c..0x1424002a0`; arrays at `0x14240024c..0x142400281`;
budget at `0x142400175..0x14240019d`). `0x1422aa89b..0x1422aa8a4` sets changed-group bit `0x40` when
`+0x1e8` changed; `CTextureManager::UpdateEngineSettings` `0x142603690` reacts to that bit
(`0x1426036c2 F6 80 50 02 00 00 40; 0x1426036d3 E8 58 C9 DF FF call 0x142400030`): it walks the cached
textures, re-fetches `imageinfos.dat` for `.dds` names, calls `0x142608070` again (`0x1426039cd`) and
moves textures in the streaming lists (`0x1424025e0`/`0x1424028c0` at `0x142603a06`/`0x142603a14`).

**`0x142608070(size_or_unused, texture, record)`** (420 B, 113 instructions; called at `0x1426041fb` and `0x1426039cd`):

1. `d0` = highest mip index allowed as first loaded (how many finest mips may be skipped):
   - record present and `byte[rec+9] != 0xFF`: `d0 = byte[rec+9]` (`0x14260808f 41 0F B6 78 09;
     0x142608094 40 80 FF FF; 0x142608098 75 68`);
   - record present and `byte[rec+9] == 0xFF`: `m = ([rec+4] >> 14) & 0xff` (h1 mip count);
     if table `dword [0x140000000 + byte[rec+8]*4 + 0x55629B0] > 1`, `d0 = min(m-1,
     0x142285da0(width=(h0>>4)&0x3fff, height=h0>>18, depth=rec[4]&0x3fff, blocktable[format],
     m-1))`, else `d0 = m-1` (`0x14260809a..0x1426080ff`; `0x142285da0` halves dims while both stay
     multiples of 4). `h0 = dword [rec]`, `h1 = dword [rec+4]`;
   - no record: `d0 = 0`.
   - `byte[tex+0x9e] >= 2` (array/pictures) -> `d0 = min(d0, 4)` (`0x142608102..0x14260811a`).
2. `L = byte [[0x1472e71b0]+0x1e8]` (`0x142608124 48 8B 05 85 F0 CD 04; 0x142608130 0F B6 A8 E8 01 00 00`).
3. `kind = byte[tex+0x9d]`; if `kind == 4` and cleaned path at `tex+0x50` contains wide `_lod4_`
   (`0x1455a2670`; `0x14260815e 4C 8D 05 0B A5 F9 02; 0x142608168 call 0x144f24140`), then
   `d0 = min(d0, L+1)` (`0x14260817e 8D 45 01 .. cmovb`) and the quality skip is forced to 0
   (`dl=1` -> `0x1426081ae 40 32 ED xor bpl,bpl`).
4. If `kind == 9` (`0x142608197 80 BE 9D 00 00 00 09; ... je 0x1426081ae`) the quality skip is also 0.
5. **Final clamps** (`0x1426081b1..0x142608203`):
   - `own = (byte[tex+0xa3] >> 1) & 3`; `L_eff = L` (or 0 after steps 3/4);
   - `q = min(d0, max(L_eff, own))` (`0x1426081b1..0x1426081dd`, cmovb);
   - if `q != 0 && (byte[tex+0xa3] & 8)` -> `q -= 1` (`0x1426081e4 41 F6 C0 08; 0x1426081ea FE CA`);
   - `byte[tex+0xaa] = q` (finest mip index that may ever be loaded;
     `0x1426081fd 88 96 AA 00 00 00`);
   - `byte[tex+0xa9] = (byte[tex+0xa1] & 0x40) ? d0 : q` (coarsest allowed fallback;
     `0x1426081ec F6 86 A1 00 00 00 40; 0x1426081fa 0F 45 C8; 0x142608203 88 8E A9 00 00 00`).
   Materials set `+0xa1 bit 0x40` and `+0xa3` low nibble 0 in their descriptor (`0x1426046af..0x1426046f3`:
   `and byte [rsp+53h],0F0h`, `or al,5Eh`, `mov byte [rsp+52h],1Eh`), so for a material `+0xaa = q`
   (quality/own min) and `+0xa9 = d0`.

**Start mip inside `0x142603cb0`** (`0x142604200..0x14260422a`): `S = min(byte[manager+0x1730],
byte[tex+0xa9])`; if `(byte[tex+0xa3] & 8) && S != 0 && S == byte[manager+0x1730]` then `S--`; store
`byte[tex+0xa8] = S`. `manager+0x1730` is `manager+0x60+0x16d0` (5/6/7 above). When the imageinfos
record exists and `dword[rec+0xc] & 0xfffffff != 0`, dimensions/mips at `tex+0x90..+0xa3` are rewritten
shifted right by `S` (`0x142604253..0x142604312`; e.g. 2048x2048 at Low starts as 16x16 mip 7).

**No imageinfos record / header fallback** (`0x142285a30` lookup by FNV-1a of the lowercased path;
miss -> `0x142285290` opens DDS/PNG header and fills a temporary record): `byte[rec+9] = mip_count-1`
(`0x1422858e1..0x1422858e4`), then compares the last wide chars with UTF-16 `_0.dds` (`0x145561298`
at `0x142285915`); on mismatch `0x142285946 C6 47 09 00 mov byte [rdi+9],0`. So without a shipped
record, a non-`_0.dds` name never drops mips; a `_0.dds` name may drop up to mips-1. Header parse
failure produces a default record with `+9 = 0` (`0x142285d41`). `imageinfos.dat`: 4,863,200 B =
151,975 records x 32 B; 126,175 of 126,230 live `.dds` and 431 `.png` covered.

**Address correction:** older `data-loading-speed.md` line 37 quotes `0x142606fe0` for the quality
function. In the installed exe that address lies in `0x142606440` (a dev command writing
`TextureStatistics.xls`, string `0x1455a2440`); the installed quality function is `0x142608070` and its
`movzx ebp, byte [rax+0x1e8]` is at `0x142608130`. The older-build addresses in old notes must not be
applied to the installed exe.

> **[Job 221, added 2026-12-30 below `0x1478ed000`]** DefaultTexture `[device 0x1472e71c0]+0x298` built by `0x142388520` (zero 0x180-byte stack buffer, format 5 = R8G8B8A8_UNORM via table `0x14558dee0` index 5), material binder `0x142401c30` -> `0x1423a5910([device+0x298],255,255)` when `tex==0` or `q[tex+0x140]==0`, `0x142403130` fills 0x8000 slots, size-0 failure path `0x142392920` -> `0x142392e80`, and start-mip lines `0x142603cb0` (`0x14260421a..22a`, `0x142604253..318`) re-read and confirmed. Writer of `q[tex+0x140]` not found/re-traced = UNKNOWN. Settings table 5/6/7 and two-name lookup not re-read today. See `docs/shared/fixes/animation-and-feedback.md`, "Job 221" Anno 117 piece.

## 5. UNKNOWN (residual, tried)

- **Protected code (>= `0x1478ed000`, not read):** `0x14afa5ab0` (the made-name builder behind
  `0x142607f30`): exact transformation, handling of spaces/other characters, and whether a `.dds`
  input is kept or gets `_0.dds` when both `foo.dds` and `foo_0.dds` exist (12 live stems found);
  `0x1480ece30` (existence/size behind `0x1403ded60`); `0x14a686520` (texture-object allocator behind
  `0x142393c90`); `0x14a89c040` (mip-offset calculator in `LoadTexture`); `0x14a206910` (setup copy
  behind `0x1422b72b0`, not proven whether it touches `[0x14746f0c8]+0x74`); `0x14afcca60`,
  `0x14a6ddde0` (material initializer/loader).
- **Split-slice rule:** no `_%u`/`_%d` `.dds` format literal in the image (ASCII + UTF-16 search, 0
  hits); live data has only 48 files with `_1.._4` suffixes, all in 12 `temp_test_data_textures`
  stems (the skybox `_01`/`_04` names are tile ids, not suffixes); normal textures have no sibling
  files. The engine's 117 selection is mips inside one file. What the 12 test-asset siblings are
  for is outside normal play.
- **Cache eviction/residency index** (`+0x1ab0` ordered tree, `+0x1a28` four vectors) and upload
  mechanics are not needed for name/quality resolution; state/eviction policy UNKNOWN.
- **Fallback texture:** the `fallback` strings at `0x14536abc6`, `0x14536bc3a`, `0x145472c34`,
  `0x145472c75`, `0x145472e2c`, `0x145472f4a` are settings/JSON text; no texture path bound to them
  (the real missing-texture stand-in is the zero DefaultTexture, §3).

## 6. Viewer status and what to change (installed rule vs current Rust)

Current `Game::pick` (`rust/files/src/game.rs`) is still its own heuristic:

- `look_for`: exact/twin (data <-> shared), space->underscore fix, `data/graphics` ->
  `data/base/graphics` / `shared` root guesses, `nearest_level` (rdm/fbx only), `without_skin`,
  `of_another_people`; `shipped`: for picture endings adds `_0.dds`, `.dds`, `_1.dds`, `_2.dds` and
  the exact path.
- **Matches the engine:** for authored `.psd/.tga/.png` material names the engine's made name is
  `<stem>_0.dds` (38,963 live `_0.dds`; `default_*_0.dds`), and its one fallback is the cleaned exact
  path — so the normal `_0.dds` hit is not a lucky guess, it is the shipped convention (though the
  protected builder's body is UNKNOWN).
- **Not engine rules (should go for textures):** `_1.dds`/`_2.dds` probes (only 12 test stems have
  `_1.._4` siblings; 0 normal textures); folder/people/skin/space guesses (cleaner only lowercases,
  slashes, leading `/`; job 30 proved no people-folder rewrite); choosing any substitute when the
  engine would have size 0 and bind the zero DefaultTexture; root `data/graphics`/`shared` guesses.
  Ordering differs only for the 12 stems having both `foo.dds` and `foo_0.dds` (protected builder
  UNKNOWN).
- **Quality/mips:** `rust/files/src/fewer_sizes_117.rs` already matches the main size-out rule
  (level `+0x1e8` from `0x1422aa878/0x1422aa889`, `imageinfos.dat` byte +17, `_0.dds` suffix check,
  block-4 halving, `_lod4_` keep). Left over there: kind must be 4 for `_lod4_`; own min `+0xa3`
  bits 1-2; `-1` for bit 3; array cap 4; record flag `0x40000000` (0 shipped records); streaming
  start/coarsest/by-need is not built (static preview keeps full remaining chain; final steady-state
  detail bound is `+0xaa`, so at Low/Medium the game's texture is coarser than the full `_0.dds`).
  No per-quality file ladder is needed in 117 beyond the `_0.dds` name convention: 117 selects mips
  inside the one file (unlike Anno 1800's file ladder).

## 7. Left over

1. Protected targets above stay UNKNOWN until the user says otherwise; no plain-code path resolves
   the name transformation or the size check.
2. The old-build address conversions are in §2.5; check any old address against the installed exe
   before use. In particular `0x142606440`/`0x142606fe0` is the statistics command, not the quality
   function (`0x142608070`, `movzx` at `0x142608130`).
3. The viewer changes listed in §6 are for the main/Rust chat; this note changes no code.
