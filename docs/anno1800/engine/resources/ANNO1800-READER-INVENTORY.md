# Anno 1800: engine reader inventory (2026-12-02)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [Method (re-runnable, ~20 s)](#method-re-runnable-20-s)
- [Numbers](#numbers)
- [Largest gaps in graphics and island data (by shipped document uses)](#largest-gaps-in-graphics-and-island-data-by-shipped-document-uses)
- [Whole-engine reader map (2026-12-02)](#whole-engine-reader-map-2026-12-02)
- [Migrated findings from Old docs (2026-12-12)](#migrated-findings-from-old-docs-2026-12-12)
<!-- contents: end -->

Every element name the shipped Anno 1800 data uses, mapped to the Anno1800.exe code that reads it, and joined with what
the viewer source names. Source of truth for "which engine readers does the viewer still miss".

## Method (re-runnable, ~20 s)

1. `tools/re-scan/rda/rda_index.py` indexes all 34 archives; `rda_tag_census.py` lists every tag of every live text file
   (`.xml .cfg .prp .rdp .ifo .fc .fx ...`, memory-resident blobs included).
2. `tools/re-scan/rda/filedb_census.py` opens every island container (`.a7t/.a7m`, nested RDA archives) and the
   `.a7tinfo/.a7minfo/.a7te/.a7me` files, and reads both FileDB name-table layouts: 788 binary files, 1,440 documents,
   0 unread.
3. `tools/re-scan/serializers/tagxref.py` maps each name to every `lea reg, [rip+"name"]` in the exe, the function holding it, the
   destination field set before the reader call, and the reader. Strings and `lea` sites are indexed once.
4. `work/engine/join_readers.py` joins with the viewer source (a name counts as read when the source quotes it, or quotes
   its prefix for built names like `Center.x`).

Outputs (`work/engine/scan/`): `tag-xref-all.tsv` (36,307 reader rows), `missing-readers.tsv` (all),
`missing-readers-graphics.tsv` (graphics configs and island binary only).

## Numbers

| | Names |
| --- | --- |
| Shipped names (text + binary) | 12,123 |
| With an exe reader site | 9,252 |
| Not in the exe as a string | 558 |
| String present, no direct `lea` (read another way) | 2,313 |
| Named by the viewer source | 638 |
| Read by the exe, not by the viewer | 8,614 (6,135 reader functions) |
| - of which xml (assets, ambient, engine settings; mostly gameplay) | 8,341 |
| - of which graphics configs (`.cfg/.prp/.rdp/.ifo/.fc`) | 140 |
| - of which island binary (gamedata / rd3d) | 133 |

**Caveat:** the "viewer reads" match is by quoted name, so it over-reports missing readers. Example: `PropGrid` and
`FileNames` are read by the viewer through the path string `"PropGrid/FileNames"`, yet appear as missing. Check each
entry in the viewer before working on it.

## Largest gaps in graphics and island data (by shipped document uses)

| Reader | Tags the viewer does not read | What it is |
| --- | --- | --- |
| `0x141c9f530` | TexCoords.xyzw, FadeDuration, OnStreets, DetailAlphaRef, HasDetails, DetailDensity, DetailScaleRange, DetailTemplateFileName ... | prop/decal detail settings (35,660 uses) |
| `0x140ca9660` | MeshBoundingBox, Sequence, BuildBlocker, IntersectBox, FeedbackBlocker, Dummy, MeshHeightmap, QuayArea ... | `.ifo` object info: dummies, blockers, bounds (33,324) |
| `0x141dff700` | MeshBoundingBox, Sequence, IntersectBox, Dummy, MeshHeightmap, Spline | `.ifo` render-side reader (19,245) |
| `0x141e60ef0` | cSeparateAOTex, cHeightMap, cWindRippleTex, cNightGlowMap, cDyeMask | material texture slots (14,443) |
| `0x141f05280` | ForceHighResShadow, Indestructible, ForceZPrePass, EnableReflection | prop flags (12,694) |
| `0x14402f6c0`, `0x144030250` | Min/MaxPlayCount, Min/MaxPlayTime, ResetStartTime, m_IdleSequenceID, m_SequenceIds | feedback loop timing (9,618 / 8,073) |
| `0x141de8470` | HEIGHT_MAP_ENABLED, cHeightMap, cHeightFactor, cDiffuseOpacity, ARCTIC_SHADING_ENABLED, cIcyness, cSnowness | terrain-adapted material keys (9,492) |
| `0x14402e790`, `0x14402fb50`, `0x15889d050` | WalkSequence, Start/TargetDummyId, DummyGroup, SpeedFactor, RandomRadiusF, CenterDummy ... | feedback walk elements |
| `0x144031390`, `0x144032450` | m_Min/MaxScaleFactor, FadingMode, TimeOffset | feedback scale and fade elements |
| `0x141c931b0` | LocalWindDirection, LineSize, Gravity, AllowLocalWind, UniqueSimulation, CollisionIndex | cloth simulation (2,272) |
| `0x141e00980` | BBoxCenter, BBoxXExtents, BBoxZExtents | bounds |

**Conflicting leads (from Old docs)** - on `0x141dff700` (table above says `.ifo` render-side reader):
- Box (0x44): Position (0x145050fa8), Extents (0x1451129e0), Rotation (0x145102b20, defaults 0x145e64e7c..84), yaw; second serializer 0x141dff700 (caller 0x141e91a40) INFERRED exporter — [LEAD / INFERRED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1265-1267

Island binary (selected): `GameObjectManager` (`0x140884ba0`), `RandomlyPlacedThirdParties` / `PlayableArea`
(`0x1411748d0`), `EnvironmentGrid` (`0x1468d80f0`), `AreaLinks`, `AreaBuffs`, `ItemMap`, `IslandManager`, camera
`NearClip/FarClip/AspectRatio` (`0x141c6cbc0`). Full list: `missing-readers-graphics.tsv`.

## Whole-engine reader map (2026-12-02)

Every shipped name, by how Anno1800.exe reads it. Tools: `tagxref.py` (direct `lea` of the name), `name_tables.py`
(names held in pointer tables, with the functions that read each table: `work/engine/scan/name-tables.tsv`, 339
tables), `serializer_catalog.py` (9,475 serializer functions, `work/engine/scan/serializers/`), `schema_extract.py`
(the full tag tree under one serializer).

| File type | Names | Direct read | Name table | Not in the exe as a string | Open |
| --- | --- | --- | --- | --- | --- |
| `.xml` | 11,214 | 8,690 | 1,538 | 245 | 741 |
| `.cfg` | 390 | 200 | 11 | 179 | 0 |
| island `gamedata.data` | 189 | 178 | 0 | 5 | 6 |
| `.prp` | 167 | 33 | 2 | 131 | 1 |
| `.fc` | 115 | 109 | 0 | 6 | 0 |
| `.rdp` | 85 | 66 | 0 | 5 | 14 |
| island `rd3d.data` | 61 | 61 | 0 | 0 | 0 |
| `.ifo` | 51 | 51 | 0 | 0 | 0 |
| `.a7tinfo/.a7minfo/.a7me/.a7te` | 65 | 49 | 0 | 13 | 3 |

`.cfg` config registry (PROVEN): type names `0x145f047c0` (31 entries, ROOT..WATERWAVE_TRANSFORM); the list reader
`0x141c98090` reads `ConfigType`, creates the class (`0x141e5a9f0`, per-type pools) and calls vtable slot 7, the
class serializer. Config class vtables found by slot 1 = `mov eax, type; ret` (cluster `0x1451ea000..0x1451f4000`),
e.g. MODEL `0x1451ee458` -> `0x141cb04b0`, PARTICLE `0x1451ee3e8` -> `0x141cb6070`, DECAL `0x1451ef298` ->
`0x141c9f530`, LIGHT `0x1451ee738` -> `0x141ca2c40`, CLOTH `0x1451efdf0` -> `0x141c931b0`, ORIENTATION
`0x1451ee0e0` -> `0x141cb3630`, UNEVENTERRAIN `0x1451ed0f0` -> `0x141cbf1f0`. Per-type schemas:
`work/engine/scan/schemas/cfg-<TYPE>.tsv`.

Next: the "not in the exe as a string" names (`.cfg` 179, `.prp` 131: mostly material keys such as
`PARALLAX_ENABLED`, `cDiffuseColor`; INFERRED that the material reader matches them against the effect's own
parameter list from the shipped `.fxo`, reader `0x141e60ef0`), then one schema-driven viewer reader.

### Material keys come from the shader (PROVEN, 2026-12-02)

`MATERIAL` serializer `0x141ca8e70` reads `Name`, `ShaderID` (`ShaderIndex` in binary), `VertexFormat`,
`NumBonesPerVertex`, then the property block at `+0x70`. `sub_141ca86b0` asks the owner for the effect of that ShaderID
(owner vtable `+0xa8`) and `sub_141e7ba20` builds the block from that effect's parameter/define list (0x40-byte entries,
`NUM_BONES_PER_VERTEX` appended); `sub_141ec99b0` reads every entry by its own name (`sub_141ecd7f0`) and then
`DisableReviveDistance`. So the 179 `.cfg` / 104 `.prp` material key names absent from the exe (`*_ENABLED`, `cDiffuseColor`,
`Atlas`, `DetailMap`, ...) are read because the selected shader declares them: the reader's key list is the `.fxo`'s.

Old-doc evidence (field offsets and name-string addresses):
- 0x141ca8e70 reads Name (0x145050348 -> mat+0x20), ShaderID (0x1451eab80 -> +0x40), ShaderIndex (0x1451eabe8 -> +0x40 read variant), VertexFormat (0x1451eabd8 -> +0x48), NumBonesPerVertex (0x1451eac40 -> +0x68); then if mat+0x70 exists calls 0x141ec99b0 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2469-2481

Remaining non-exe names, by cause: `Loop0..2` built by `"Loop%d"` (`0x14402cea1`); `.rdp` "names" such as `oH0Nj` are
bytes of binary blobs, not tags; `.fx/.fxh` names are shader-source structs (the engine runs the compiled `.fxo`);
island `AnnoEditorLevel`, `Chunk`, `Column`, `ScenarioGuid`, `SourceMap`, `SourceLayerGrid*`, `MapSource` are editor
data with no game reader (NOT PRESENT to be confirmed per name).

### Material templates are parsed from the `.fx` source by an ANTLR grammar (PROVEN, 2026-12-02; corrects the section above)

- `CMaterialManager` (constructor `0x141e7a360`, global `[0x1462bc7a8]`, vtable `0x1452079a0`): template map at `+0x48`
  keyed by effect path; `sub_141e7ba20` copies a template into a MATERIAL (null on a miss).
- Effect paths: shader record table `0x145f246d0` (24-byte {id, display name, wide `.fx` path}), read by the `.cfg` MATERIAL
  `ShaderID` (`sub_141ca86b0`).
- Template build: manager slot 18 `0x141e7aab0` (rebuild) -> second interface vtable `0x145207a80` slot 6 `0x141e7a9f0`
  -> parser object at manager `+0x58` (class vtable `0x145206ae8`, created in slot 3 `0x141e7a5a0`) slot 3 `0x141ecb4a0`
  with the effect file bytes: preprocess (`sub_1423b03c0`), input stream "Input", **`ANTLRMaterialLexerNewSSD` +
  `ANTLRMaterialParserNewSSD`** (ANTLR3), then the tree walk (slot 1 `0x141ecb790`) fills the template.
- So the MATERIAL keys, types, defaults and `Category` groups are the `material { Category ...; define ... {...};
  Texture2D ... {...}; ... }` blocks of the shipped `.fx`/`.fxh` source after preprocessing. The keywords are in the
  ANTLR lexer tables, not plain strings (why `Texture2D`/`Category` are absent as strings). Viewer: MISSING - needs the
  material-block reader (grammar from the ANTLR tables / token names) and the preprocessor's include/define rules.

### Material effect source per config class (PROVEN, 2026-12-03)

- Config class vtable slot 20 = display name, slot 21 = the class's own effect path (`lea rax,[path]; ret`):
  CLOTH vtable `0x1451efdf0` (slot 7 `0x141c931b0`), slot 20 `0x141c37140` -> "Cloth", slot 21 `0x141c37150` ->
  `data\shaders\fx\cloth.fx` (`0x1451e37e0`); BILLBOARD vtable `0x1451f0258` -> "Billboard", `data\shaders\fx\billboard.fx`
  (`0x1451e3b68`; NOT PRESENT in the shipped archives). MODEL/DECAL have real functions there and use the ShaderID table
  `0x145f246d0`. This is why `.cfg` cloth materials carry `ShaderID 0`: the id is not used for them.
- Grammar literals (ANTLR3 C) end with `0xFFFFFFFF` (ANTLR3_STRING_TERMINATOR), e.g. `material` at `0x145f095e0`.
- Viewer: `EngineConfigType.OwnEffect` (read from slot 21), `EngineConfigLoader.EffectKeys`.
- cfg audit build 57: MATERIAL unread 208 -> 46. The 46 are keys the effect removes with `#ifdef` (e.g. `model_pbr.fx`
  defines `DISABLE_GLOSS_FACTOR`; `ALPHA_BLEND_ENABLED` only under `MODEL_ALPHA_BLEND_AVAILABLE`) - INFERRED dropped by
  the by-name lookup `sub_141ec99b0`; the engine's predefined defines (`sub_1423b03c0` caller) are not yet decoded.

### .cfg remaining unread keys - evidence (2026-12-03, cfg audit build 59)

- Effect preprocessing has **no predefined defines** (PROVEN): the parser `0x141ecb4a0` is called from `0x141e7a9f0` with
  (source, length, template, path); the preprocessor is built in `0x141e7a5a0` -> `0x1423aff50` with two callbacks only,
  and `0x1423b06e0` empties its macro table (+0x10) and include stack before each run. So a MATERIAL key behind an
  `#ifdef` the effect does not define is absent from the template; the 46 MATERIAL keys (ALPHA_BLEND_ENABLED 5,774, ...)
  are written by the files and not used by the engine.
- MODEL `Transformer` empty (242): PROVEN read as an empty list - `0x141e0f740` opens the tag (`0x1451ea458`,
  `0x14008b120`), reads its Config entries (`0x141e00980`), closes (`0x14008b280`). Viewer: EngineConfigLoader.
- MAIN `AdditionalData` (651, all empty) and LIGHT `NoFog`, `DoubleSided` (133): the strings are not in the exe (NOT
  PRESENT): no engine reader. LIGHT `Width`/`Height` (133, all 1.0): the strings exist but no reader in the LIGHT
  serializer tree `0x141ca2c40` uses them; all four come from the same 133 LIGHT nodes - unused by the engine.
- cfg audit: unread with an engine reader = 0. Remaining listed unread keys are engine-unused, each with its reason above.

### Material effect per owner class - corrected (PROVEN, 2026-12-03)

- The MATERIAL setup `sub_141ca86b0` calls its owner's vtable function at `+0xa8` (read from `0x141ca86ff: ff 90 a8 00
  00 00`) with the ShaderID; the returned path goes to the template copy `sub_141e7ba20`. Shapes (decoded at run time by
  `EngineEffectLookup`):
  - constant `lea rax,[path]; ret`: CLOTH `0x141c37150` cloth.fx, BILLBOARD `0x141c37130` billboard.fx (NOT PRESENT);
  - table walk: MODEL `0x141cb0260` records `0x145f24700..0x145f24850`, id < 0x15; DECAL `0x141c9f4a0` records
    `0x145f246d0..0x145f24700`, id < 3; stride from `add rax,0x18`, path at `+0x10`, a miss returns "" (`0x14504cd5c`).
- Correction: the earlier single "shader table at 0x145f246d0" merged DECAL's records with MODEL's (ShaderID 2 mapped to
  both decal_terrain.fx and model_glass.fx). Each class owns its range.

### .prp prop descriptor (PROVEN, 2026-12-03)

- Serializer `0x141f05280`: `Type` matched (exact) against the 9-entry name table `0x1451f17f0` (SimplePBR, Plant, Grass,
  Pebble, Arctic, Decal, Terrain, Decal Detail, Impostor), index at `+0x18`, no match = 9; VertexFormat `+0x238`,
  MeshFileName `+0x48`, flag bits `+0x21` (AlwaysVisible 1, Indestructible 2, ForceHighResShadow 4, ForceZPrePass 8,
  EnableReflection 0x10), `Material` or `Materials/Material`, `Colors/Count/Color%d.r/g/b` (alpha set to 1.0).
- Materials: `sub_141f06ef0` creates one per entry from the template of `0x1451fd340[type]` (wide paths: prop_simple_pbr,
  prop_plant, prop_grass, prop_pebble, prop_simple_pbr (Arctic), prop_decal, prop_terrain, prop_decal_detail,
  prop_impostor) via `sub_141e7ba20`, then `sub_141ec99b0`.
- `sub_141ec99b0` walks the template's entries (64-byte records at `+0x10`), starts each from the template value and reads
  only that entry's name (`sub_141ecd7f0`), then `DisableReviveDistance` (bit 0x20 of `+0x70`). Document keys the template
  lacks are never read. Component suffixes per value type (`sub_141ecd7f0` switch): int2/float2 `.x .y`, int3/float3
  `.x .y .z`, float4 `.x .y .z .w`, color `.r .g .b` (no alpha); literals `0x14520db80/dbfc/dc00/dc04`, `0x14520dc08/
  dbbc/dbc0`.
  Old-doc evidence: 0x141ecd7f0 switches on type entry[3] cases 0..10; vector components with suffixes .x 0x14520db80, .y 0x14520dbfc, .z 0x14520dc00, .w 0x14520dc04, .r 0x14520dc08, .g 0x14520dbbc, .b 0x14520dbc0 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2492-2503
- Viewer: `EnginePropSchema` (types, effects, tags from the exe), `EngineMaterialTemplate` + `FxMaterialTemplate` (the
  merge: file value, else the effect default), used by `PropDescriptor` (tint switches now from the merged material, no
  typed "Terrain"/"Plant" rule). `--cfg-audit` also audits every `.prp`: 3,405 files, 4,372 materials, 75 keys unread -
  all absent from their type's effect source (e.g. Plant cShadowNoise, SimplePBR cMetallic), so not read by the engine.
- Open: `prop_plant.fx` `cPropTintTex` and `prop_pebble.fx` `cPropNormalTex`, `prop_decal.fx` diffuse/normal have no
  default; when a file omits them the entry stays unset (reported NOT FOUND).

**Conflicting leads (from Old docs)** - name `0x141ca9ff0` as a material-key/flag reader; this doc holds that the keys come from the effect template via `sub_141ec99b0`:
- `.prp` reader `0x141f05280`: `MeshFileName` -> +0x48 (`FUN_140077c70`), `VertexFormat` -> +0x238 (`FUN_140077b40`), `Colors/Count/Color%d.r/g/b` stride 0x10 (`FUN_14008c250`), `Type` -> +0x18; material keys reader `0x141ca9ff0` (`DIFFUSE_ENABLED`, `HEIGHT_MAP_ENABLED`, `USE_DISPLACEMENT_MAPPING`, `ALPHA_BLEND_ENABLED`, `FUN_14004f950`); texture keys `cPropDiffuseTex`, `cModelDiffTex`, `cPropNormalTex`, `cModelNormalTex`, `cModelMetallicTex` (`FUN_141e60ef0`, `FUN_141cd5930`, 0x141cd5b20, 0x141cd5d10); `DOUBLE_SIDED` at 0x141cda081 in CLowPolyData::Add — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:569-576
- .prp 3,405 prop descriptors; 0x141f05280 Prop fields, 0x141ca9ff0 material flags, 0x141cda081 DOUBLE_SIDED, grammar tokeniser 0x14008eb40 + tree 0x14008c860 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:41

## Migrated findings from Old docs (2026-12-12)

Facts carried over from the old documentation (via `work/engine/docs-migration/extract/`). Labels are the old docs' own; LEAD entries are unconfirmed until re-proven in Anno1800.exe and the shipped files. Each line keeps its `src:` citation.

### From old-docs extract batch-01

- Old corpus artifact `engine-functions.tsv` had 279,568 function rows. `engine-corpus-index.tsv` had one row per named function (Ghidra) — [LEAD (old doc, unconfirmed)] — src: Old docs/PAYLOAD-AUDIT.md:189-190

### From old-docs extract batch-02

#### Shipped shader corpus / extracted data
- Shipped shader sources (.fx/.fxh) extracted by tools/annore/extract_shaders.py into reference/shaders/{1800,117}/data/shaders/{fx,include}/ (429 files) — [LEAD (old doc, unconfirmed)] — src: Old docs/REPO-LAYOUT.md:32,163-164
- HeightPageTerrain.cs:42 cites per-island page normal map path `pages/normalmaps/0/0x3.ctt` (island moderate_3rdparty06_01); citation stale, nearest copy workspace/loose-root-2026-11-07/moderate_3rdparty06_01 — [LEAD (old doc, unconfirmed)] — src: Old docs/REPO-LAYOUT.md:170,194-198
- Five FileDB island schema XMLs (Anno1800Island.{GameData,HeightPage,IslandInfo,MeshPage,Rd3d}.xml) cite workspace/filedb-port/infer-1800.txt, which never existed; schema provenance unrecoverable, claims backed only by shipped file.db tests — [LEAD (old doc, unconfirmed)] — src: Old docs/REPO-LAYOUT.md:171,199-202
- FileDB layout derived from the anno-mods/FileDBReader project (third-party; leads only) — [LEAD (old doc, unconfirmed)] — src: Old docs/REPO-LAYOUT.md:181

### From old-docs extract batch-07

#### PseudoXML (.cfg .prp .ifo .fc .rdp .a7me .a7te)
- 11 families: .ifo 10,206, .cfg 7,927, .prp 3,405, .fc 2,017, .rdp 307, .a7me/.a7te 351, .xml 415, .html/.svg 13 — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-02-PSEUDOXML.md:16
- Code cluster 0x14008a000–0x14008f000 — [CONFIRMED (location)] — src: Old docs/anno1800/ANNO1800-02-PSEUDOXML.md:17
- Escape table 0x14005cee0: & < > [ ] → &#38; &#60; &#62; &#91; &#93;, one FUN_1400505e0 call per pair — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-02-PSEUDOXML.md:18
- String-field accessor 0x14008a830; +0x91 read/write flag (same convention as FileDB accessor 0x140090960) — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-02-PSEUDOXML.md:19
- CDATA block: `CDATA[` (0x145050a04) + u32 length + payload + `]` (0x14504d394); arm 0x14008dfe0 — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-02-PSEUDOXML.md:20
- 24,262 of 24,643 files parse (98.5 %); .ifo/.cfg/.prp 21,538/21,538 — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-02-PSEUDOXML.md:21
- 0 of .cfg/.prp/.ifo/.fc contain `&#` — entity unescaping not needed — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-02-PSEUDOXML.md:22
- Engine walker: writer side 0x14008b280, 0x14008ce60, 0x14008d290, 0x14008e0c0, 0x14008e6d0, 0x14008e840; read side converts via 0x14008a330; tree builder FUN_14008c860, tokenizer FUN_14008eb40, CDATA test 0x14008f00c CMP R15D,0x6 — [OPEN] — src: Old docs/anno1800/ANNO1800-02-PSEUDOXML.md:23
- Tokeniser FUN_14008eb40: whitespace {9,0xA,0xD,0x20} (mask 0x100002600); tag < … first >; <? ?> skipped; ![CDATA[ raw (LAB_14008ee40); [CDATA + u32 LE length (0x14008f00c–0x14008f047, 0x14008f1a3–0x14008f261), 0x20000 block refill via stream vtable[0x18]; comments !-- (0x14008ca56 vs open 0x14008c915 / close 0x14008c908); trailing / arms pending empty tag; counters +0xa8, +0x128, +0x130, +0x134 — [LEAD (old doc)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1229-1233
- Tree FUN_14008c860 (called 0x14008c8b9): close iff token starts '/', last text wins, numbers via strtod FUN_14008bb90, iterative, no depth bound (stack FUN_140090f10) — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1234-1236
- Document FUN_14008a4e0 (0x140 B): +0x08/+0x10/+0x18 path vector, +0x20 node, +0x48 text/binary (FUN_14008c420), +0x91 r/w, +0x138 stream; node 0x38 B (&UNK_145050908, name, value, length −1, first child, next sibling, last child), pool +0xd0; accessors 0x14008c250, 0x14008b280, 0x140077b40, 0x140077d90, 0x1400903e0, 0x14008a330, 0x140090500 — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1236-1239
- Writer FUN_141d0b460: "</" 0x145050920, ">\r\n" 0x145050924, "</>" 0x145050930, "<" 0x14504d33c, ">" 0x14504d348, &gt; 0x14504d340, &amp; 0x14504d360 — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1239-1240
- Shipped grammar: .prp close `</>`, .cfg 2 files (airship.cfg, clipper.cfg) use named close; `<Name/>` self-closing: engine tokeniser strips trailing / and opens a second empty-named element — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1240-1242; Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:590-591
- Text census: 23,906 files, 2,177 paths (.cfg 808, .prp 234, .ifo 144, .fc 967, .a7te 12, .a7me 12); .ifo 10,204/10,206 carry Info/BoundingBox/MeshBoundingBox — [CONFIRMED (data)] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1255-1257
#### .ifo / .fc readers
- LoadFcFile 0x140ca74f0 (refs 0x140ca7861, 0x140ca7b45): FUN_14007ee90 open; .ifo → 0x140ca9660 (call 0x140ca7679); .fc → 0x140cab680 (0x140ca77ea); then 0x140cac0e0, 0x140cab4a0; other callers of 0x140ca9660: 0x140ca6af0 (ctor, vtable 0x14511b430), 0x140ca7ed0, 0x140ca8fa0 — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1258-1260
- .ifo parser (Info 0x145096790, FUN_1443d8d00): BoundingBox 0x145112900 (0x140ca98ac) → 0x140cab8f0 → +0x358, sphere +0x348/+0x354; MeshBoundingBox 0x145112970 (0x140ca9993) → +0x39c; DisableFeedbackArea 0x145112980 (FUN_14008be00); IntersectBox 0x145112958 → +0x68 stride 0x44; Dummy 0x145112968 → 0x140cac150, +0x2b0, 0x14402c6d0; blockers 0x1451126e0…0x145112790 (FUN_140cac2e0); Sequence 0x1450dcc00 (Looped 0x1451127e8) — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1260-1264
- .fc 0x140cab680: DummyRoot 0x1451129c0 → FUN_140cbb400 +0x2c8; SplineData 0x1451129d0 → FUN_140ce7230 +0x330; FeedbackDefinition 0x1451129a8 → vtable 0x14549a968 +0x340, 0x140cc91f0 (hasValue 0x145112a28) → 0x14402ca20: FeedbackConfigs 0x14549ab68 (FUN_1440374b0), ValidSequenceIDs 0x14549abe8 (FUN_141c27560); ActorNames NOT FOUND; post-load FUN_140cae1c0, FUN_140cabe00, name map +0x270; shootFront/Left/Right/Turret 0x1451127c0/d0/a0/b0, lists +0x2d0 — [LEAD / NOT FOUND] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1267-1271
- SequenceData 0x1410af0c0 (tag 0x1451440a8) → 0x14106a1c0: CurrentSequenceID 0x145144078 (−1), CurrentSequenceSpeed 0x145144198 (1.0), CurrentSequenceStartTime 0x145144178, IdleSequenceID 0x145144168, Dirty; getters 0x1423fc340/0x1423fc350/0x142839400 ICF-folded; movss [reg+0x354] at 0x141e61782, 0x141ed3959, 0x1446a1345 unclassified; consumer UNKNOWN — [LEAD / UNKNOWN] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1271-1275
#### PHX UI templates
- PHX + kind (pool 0x1454b0230); ids at 0x11, 0x65; strings `<u32 crc32><u8 len><0x01><text>` (FUN_1442bffd0, table 0x1454a1c50, poly 0xEDB88320); refs `<u8 X><0x01><u32 id><GUID>`; template 0x1454cfbf8; 6,357 templates, 16 kinds, 57,810 refs, 29 mismatches (PHXWI→PHXTS) — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1319-1323
#### Engine defaults
- LowPolyData MaxUV default (0,0) from R9 (0x141cd52ca–0x141cd52d0); OcclusionProbeVolume zeros as FUN_141efc0e0 (0x141cf1a70, [RBP-0x49] 0x141efc130/0x141efc134, XMM3 0x141efc15d); 24 grids without GridOriginRS — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1324-1326

### From old-docs extract batch-09

#### Island-bundle reader coverage (viewer vs engine)
- Field classes (2026-11-24): rd3d header fields 300-301 **a** (reach rendering); `MaterialIDs2`/`MaterialAlphas2`/`MaterialSetFileName` a; `CoarseHeightMap` a; `Levels/None/*` a; `TintMapLevels`/`AllNormalMapLevels` a sizes / b bitmaps; `GritMap2`, `SlushMap` a; `TintsMap` b; `GritMapWidth/Height` c; `ActiveMap` b; `Terrain/Flags` b; `Version` b; legacy `Nodes` c; `PropGrid` a; `WaterInfos`/`WaterFlow` a — [LEAD (old doc, viewer state)] — src: 07:887-896
- gamedata classes: `TerrainManager/HeightMap`, `WorldSize` b; `GlobalAmbientName` 301 a; `VegetationPropSetName` 240 a; `TimeOfDay` 28 a; `PlayableArea` b; `HasAirGrid`/`AirBlockerGrid` 27 b; `AreaManagerData/None/Data` a partly; `Water`/`RiverGrid` b; `StreetMap/*` b; `EnvironmentGrid`, `TreeMap`, `AreaIDs` b; `m_StaticTileGrid` b; `EditorSavedCameraStates` b; `CameraSequenceManager/*` 50, `SeasonManager/*` 94 b; `AnimalManager` b/c; `SpawnAreaPoints` b; `AmbientMoodGrid` c; others c — [LEAD (old doc, viewer state)] — src: 07:898-906
- Ranked unused list (impact × population): SequenceData ids, Mesh/DyeColor, Mesh/Flags/flags, QuestObject, ParticipantID, Terrain/ActiveMap, StreetMap, RiverGrid/Water, EditorSavedCameraStates, Terrain/Flags, BirdFlock/Herd, FeedbackController, TreeMap, SeasonManager, legacy Nodes — [LEAD (old doc, unconfirmed)] — src: 07:934-941
- Bundle audit runs: `--island-audit` 301 (300 PASS, 1 FINDING = benchmark fixture `data/sessions/_benchmark/islands/benchmark_island/benchmark_island.a7m` lacking `MinMeshLevel`/`HasMeshArray`); `--island-data-audit` 301, 297/111 paths; `--water-audit` all four grids 301/301; `BundleCensus --members` 301/301; `--bezier` 3,125 curves / 29,150 points; `--rd3d` 111 paths; `--info` 301 `.a7minfo`, 0 unreadable, 12 fields; no partial island — [MEASURED] — src: 07:951-966, 07:650-651
- Viewer ranked fix list 2026-11-10 (MapSize nullable/NOT FOUND, unread rasters, Bezier fields, `.a7minfo` fields, `WaterFlow` unused, `UsingSplitImageHeightMaps` unconsumed, `MeshPages` empty when `NodesPerMeshCluster == 0` silent, render flags unread, benchmark FINDING) — [LEAD (old doc, viewer)] — src: 07:1076-1083
- What the viewer must print: default in use -> `RenderOmission` with field + address (e.g. MaxMeshLevel 8 `0x141c72b70`); `Version` absent/!=2 -> NOT FOUND, refuse; `NodesPerMeshCluster` absent -> refuse; `UnitScale` absent/0 -> NOT FOUND; `CoarseHeightMap` absent -> regenerate by engine rule; MinY/MaxY -999 -> box substitution; `MaterialSetFileName` absent -> engine default `0x1451f5710`; prop Scale absent -> print, never 1; `Rotation90` 4 -> engine default 4 `0x141177d4d` — [PROVEN rule basis / viewer policy] — src: 07:676-681
- Reproduce: `python tools\annore\re\exe_bytes.py $exe 0x141c72ad3 0x141c72b70 0x141c72b5a 0x141c72b9f 0x141c72bcb 0x141c72589 --disasm 3`; `--f32` on `0x14550de70`; `RdaConsole filedb ... moderate_3rdparty06_01.a7m` — [PROVEN (method)] — src: 07:682-683
- Population scan table (Version 2 301/301; UnitScale 0.03125; MinMeshLevel 2 300/301; MaxMeshLevel absent; NodesPerMeshCluster 32; TintPageSize 512; HeightPageBorderTexels 8; MaterialSetFileName 203/301; CoarseHeightMap 2·world+1; TintsMap/GritMap2/SlushMap 100/100; prop AdaptTerrainHeight 258/301 384,173; Rotation90 0..3 4/71) — [MEASURED] — src: 07:653-666
- Viewer vs engine header diffs (2026-11-07): no Version check; MaxMeshLevel not read; UsingSplitImageHeightMaps not read; Flags not read; material/tint/grit sizes unused; TintsMap/GritMap/SlushMap/ActiveMap/Tints not read; per-node HasMesh collapsed; Levels matched by literal path vs engine positional (`0x141de384f`, `0x141e16c00`); LevelSizeX/Z trusted vs engine derives — [LEAD (viewer state at date)] — src: 07:483-498
- Viewer vs engine PropGrid (2026-11-07): viewer normalises separators; parallel arrays; Scale default not modelled; legacy Props not read; viewer rejects non-finite scales — [LEAD (viewer state)] — src: 07:309-320
- Proposed ledger rows: island root serializer missing; header defaults printed partial; NodesPerMeshCluster refuse missing; CoarseHeightMap regeneration missing; unread rasters partial; WaterFlow missing; legacy readers missing — [LEAD (old doc, unconfirmed)] — src: 07:4846-4862

### From old-docs extract batch-10

#### Config readers after boot
- Config readers found by RIP-relative operand scan (RefTo empty) over .text 0x140001000..0x144ec8fff and .text1 0x14682d000..0x159a29fff, validated on checksum.db load at 0x1400e0e7d — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:320-325
- Viewer order enginesettings→ambientsettings→material_sets→prop_sets→camera NOT supported by a call sequence; only enginesettings first proven — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:325-327
- enginesettings/default.xml 0x1451e4ac0: LoadEngineSettings 0x141c3f7b0 → ReadEngineSettingsXml 0x141c35170 (0x141c3f83f LEA, 0x141c3f858 CALL); path 0x1400e12e0 → 0x1400e1387 → FUN_1400df2d0 → 0x1400e14b6 CALL [RAX+0x10] (vtable 0x145054b38 slot 2 = 0x1400e2320; object built in main 0x14004de60) → 0x1400e2518 → CreateEngineSettingsConfig 0x141c43a10(_DAT_1462d6d58) → 0x141c43ac2 → 0x141c3f7b0; then 0x1400e153d CALL 0x1400e1800 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:331
- enginesettings/extended.xml 0x1451e4a60 chosen by 0x141c3f846 CMOVNZ when (bVar1 & 2)!=0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:332
- ambientsettings/ prefix 0x145051220: LoadAmbientSettingsDir 0x141dfc590 (enumerates FUN_1400c7800, loads via 0x141dfcc80/0x141dfdb50); refs 0x1403c052f/0x1403c054d in ReloadAmbientSettings 0x1403bfc40 (callers 0x1403c4348, 0x140455169, 0x140455b03, 0x14050a78c, 0x14051d0e5, 0x1405e3d64); 0x14031d96a/984 in SetAmbientSettingsDir 0x14031d960 = vtable 0x1450c2678 slot 1 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:333
- material_sets/terra_01.xml 0x1451f5710 (fallback set): 0x141dd5f60 (0x141dd66b6 LEA, 0x141dd66d1 CALL 0x14004e6a0); caller 0x141c63c20 at 0x141c63ea9 = case 0x84 SESSION_CREATE_EMPTY_ISLAND; second reader CTerrainIsland::SerializeBinary 0x141dd6890 default-material-set arm (0x141dd6ffb LEA, 0x141dd7020 CALL 0x14009da60), called from 0x141dbe0d1 and 0x141dbefac — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:334-335
- prop_sets/prop_sets.xml 0x14520b4f0: LoadPropSets 0x141e8ee40 = vtable 0x145206fd8 slot 3 (0x141e8f777 LEA, 0x141e8f792 CALL 0x14004e7f0, 0x141e8f79c CALL 0x14007ae70); object CreatePropSetsConfig 0x141e8e870, case 0xe of CreateConfigDocument 0x141c3dd70 (0x141c3e175); no direct caller — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:336
- camera.xml 0x1450e0d30: GetCameraConfigPath 0x1408f1ff0 = vtable 0x1450e8ef8 slot 53 returns literal only as fallback (live path FUN_140405750 at 0x1408f2056; else 0x1408f205d LEA/0x1408f2067 CALL 0x140051850); object CreateCameraConfig 0x1408ef680 from 0x1402a4d80 at 0x1402a5088; no code reading the path — [NOT FOUND] (read) — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:337
- LoadEngineSettings 0x28 loop builds 40 sub-documents via (*param_1+0x38)(param_1,i) then calls each slot 2; prop object primary vtable 0x145207908 slot 2 is stub 0x14006b010, LoadPropSets is slot 3 of secondary vtable 0x145206fd8 — not the orchestrator — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:339-342
- NOT FOUND: one function calling all five readers; direct caller of 0x141e8ee40 or 0x1408f1ff0; instruction reading camera.xml path; order among ambient/material/prop/camera — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:342-344
#### Island document readers (session load)
- FUN_14072f230: 0x14072f29a LEA 0x1450dda78 "gamedata.data" → 0x14072f2a6 FUN_140057310 → 0x14072f2b0 FUN_1400982f0 → 0x14072f3fc CFileIO_LoadAndHash → 0x14072f47a FileDb_ParseFooter → 0x14072f496 FUN_14088f4e0; gamedata read before rd3d — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:412-416
- FUN_14072f5c0 resolves session-data via 0x1402877a0, stores path at +0x90, tail-jmp 0x14072f611 → 0x140288470 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:417-418
- FUN_140288470 is a property setter, not a reader: stores path (+0x90), builds "rd3d.data" (UTF-16 0x1450763e0), 0x1400927b0 composes "<path>|rd3d.data" at run time (no literal), calls 0x140288620(param_1,tls,0x400), FUN_1400ea2a0, 0x141c59f70(ri,handle,-1,&full,0,0,x), 0x141c5a060(ri,handle,x); 0x140288620 other calls 0x14028ad10 (decode), [RAX+0x198], 0x14116dda0, 0x14499c6a4, 0x14116fcf0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:419-426
- Direction byte doc+0x40 (0x1400997c0: CMP byte [RCX+0x40],0 / JZ; 0x140099825 LOAD, 0x14009983a CALL 0x140098e50 STORE); LOAD set at 0x140099120 (0x1400991f2, 0x140099314), copy-ctor 0x1400983e0 (0x1400984ac), boot 0x1400e0e76; STORE 0x14009d090 (0x14009d2e7), 0x141ddcf40 (0x141ddd525); 0x141dd6890, 0x141de0c00, 0x141dde390 branch on it — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:906-910

#### PropGrid, .rdm, props on the same queue
- PropGrid (rd3d.data): 0x40-byte records — Index int32 default 0xffffffff, Position/Rotation/Scale +0x04/+0x10/+0x20 (Scale default 0,0,0), Color +0x2c (1,1,1,1), AdaptTerrainHeight +0x3c; Index = (found-base)/0x20 over sorted UTF-16 FileNames (written, not read) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:940-942
- .rdm reader 0x144287560 checks R,D,M byte by byte; 52 44 4D 01 hits only writer 0x1442883c1 and .text1 0x0f4ecef1; RTTI .?AVRDM 0x14603cbe0, .?AVBRDM 0x1462783c0 unreferenced; header 0x14, +0x08==0, +0x0C==4 (meaning UNKNOWN), first offset >=9; version byte swap 0x144283da0 (DAT_145f2e1a0); root capped 0x34, root+0x00 record capped 0x48; count at payload−8, stride payload−4; per-block bounds check — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1028-1033
- .rdm root fields → 0x144283ab0(obj+0x20), 0x144288e80 meta, 0x144288f40 blobToMat, 0x38→obj+0x90, 0x40→+0xa8, 0x38→+0xc0, 0x160→+0xd8 (skin/metaAnim UNKNOWN); entry 0x144287460 (0x14428a6e0 copy; 8 callers incl rd3d::CGhostObject::Init); writer 0x144288360 (*=0x14d4452, +0x04=0x14, +0x0C=4, count/stride 1/0x34 or swapped, payload 0x1C, strides 0x34/0x48/0x5c, 0x144283fd0(…,&DAT_145f2e940,1,ver)) — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1033-1037
- Prop mesh loader 0x141cd8a30: 0x14009deb0, parse, 0x14239bd60 bounds, extents × param_3+0x1c/+0x20/+0x24, cull 0x141cd8bc3 MOVSS [0x14550d794] (0.7f) / COMISS / JA 0x141cd8c26, then rd3d::CLowPolyData::Add 0x141cd9050 (5,970 B) per meshInfo — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1038-1041
- 0x141e91ed0 queues .prp (type 0) and .brp (type 1, rewriting L".prp" DAT_1451127f0 via 0x140054450) both at priority 0x60, no preference; dispatch 0x141e913d0 on job+0x50: 0 → 0x141f04220 + 0x141e37950(+0xc8); 1 → 0x141f044d0; >1 → 0x141f06560; .prp parsed by 0x141f05280; 0x141e919c0 appends .brp (0x1400525b0) — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1042-1045
- rd3d::OptimizeProps 0x141df4470: merge key mesh +0x38 (equality fallback 0x141f07120) and material +0x78; ≥2 → 0x141df3d90 + 0x141cbe7f0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-08-LOAD-SEQUENCE-STREAMING.md:1042

### From old-docs extract batch-13

#### 9.5 C5 — the per-thread message queue (primary in `ANNO1800-08-LOAD-SEQUENCE-STREAMING.md`)
- Queue = `[[0x1462d6d58]+0x70] + threadSlot*8`, `rd3d::CMessageQueue`, `0x88` bytes, vtable `0x1451f1a60` (12 slots dumped). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2536
- Slots (offsets, not opcodes): `+0x30` begin(opcode) `0x141c36620`; `+0x38` append(size,data) `0x141c36680`; `+0x40` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2537
- submit(flag) `0x141c366e0`. begin: reserve via `vtable+0x28`, `[q+0x24] = [q+0x20]`, header = opcode, `write += 8`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2538
- `count += 1` (`[q+0x08]`). submit: `hdr |= 0x4000000000000000` if flag; `hdr |= (write−start) << 9`. append: `u32 size` then — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2539
- bytes. Record = `u64 header = opcode(0..8) | totalBytes(9..61, includes header) | flag(62) | claimed(63)` + `{u32 n; byte[n]}…`. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2540
- Reader `0x141c36720` next(): opcode `hdr & 0x1ff`, deliver if bit 63 clear; bit 62 → set bit 63 and deliver; else skip by — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2541
- `hdr >> 9`. **CONFIRMED.** Drain `DrainRenderMessageQueue 0x141c45f30(manager,queue,slot,last)`: saves `+0xa0/+0xa8/+0x140`, — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2542
- resets read offset, snapshots and **restores** `count` (non-destructive), calls `ProcessRenderMessage 0x141c46150` per — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2543
- message via slot `+0x48`; if queue is the manager's `+0x158` object it iterates `FUN_141c36aa0` with `FUN_141e965f0` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2544
- between messages; `if (last) [[manager+0xb0]+slot*4] += 1`. Switch: `141c4616f CMP EDX,0x152`, `141c46175 JA 0x141c53638`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2545
- `141c4617d`, `141c46184 MOV EDX,[RCX+RAX*4+0x1c53648]`, `141c4618b`, `141c4618e JMP RDX` → table `0x141c53648`, 0x153 RVAs. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2546
- Handlers `rd3d::CRenderInterface::Process*` (`READER-COMMAND-STREAM.md` §5-§7): `0x81` session-create-terrain (3×u32), — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2547
- `0x83` session-load-island, `0x76` cut-tree. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2548

### From old-docs extract batch-15

#### Reader entry points and the FileDB/BBDom document layer
- FileDB 0x140098ec0…0x14009dca0, walker 0x140098930; 0x141dd11e0, 0x141dd8730; .dds 0x141db9090; rd3d header 0x141dd6890; session loader rdgs::CSessionLoaderJob::Execute → 0x14072f8c0 → FUN_1411762d0; CGameSessionLoader slot 12 0x1403654e0; grammar 0x14008eb40, 0x14008c860; material set 0x141d0a860 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:648
- Binary document reader FUN_14008c420 (4-byte node id, −1 pops a level, count, recurse); text reader FUN_14008c860 ('!' comments, '/' closing); attribute accessor FUN_1400903e0 (read/write by +0x91 flag); node open/close FUN_14008b120/FUN_14008b280; encoding selector FUN_141edac80 — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:98
- Typed helpers: ReadFloatProperty FUN_140090960, ReadBoolProperty FUN_140077d90, string reader FUN_14009da60, float/vector reader FUN_140099f60, descend FUN_140098f20 — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:153
- Text-first/binary-alternative extension list helper FUN_1400525b0 (used by .prp/.brp and .cfg/.bfg) — [PROVEN] — src: Old docs/anno1800/ANNO1800-22-UNREAD-FORMATS-SOUND.md:328
- Strings only: rdsdk::CInOutBinary::ReadFromFile 0x145050dd8, LoadResourceDirectImpl 0x1452a1048, rdsdk::CZipArchive::Open 0x145053110, rd3d::CSession::LoadIsland 0x1452010a8, LoadBinaryAdd 0x145112590, rdgs::CGUIDVariation::LoadFcFile 0x145112930 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:652
- Stream class vtable 0x145050238 slots [3] 0x140074c90 … [8] 0x1400757a0 (open, mode param), [9] 0x140075b10 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-21-PHX-UI.md:380

### From old-docs extract batch-16

#### .rdm mesh reader (corpus range_144280000_1442a0000.c)
- Root at +0x10, count +0x14, stride +0x18 (`0x144287560`, `0x144288360`); meta = root+0x04; meta +0x00 modelName, +0x04 vertIds, +0x08 indexFormat, +0x0C vertex, +0x10 index, +0x14 meshInfo (`FUN_144286700`, `FUN_144286be0`); count at payload-8, stride payload-4 (`FUN_144284610`); descriptor list 16-byte records semantic@0/type@4/interpretation@8/count@0xC (`FUN_144289e70`, `0x1423a4200`, `0x1423a4140`, `FUN_1423a4330`); type sizes table `DAT_1454daf50` = [1,1,2,2,4,4,2,4,8,4]; indexFormat payload first u32 = element type; meshInfo start@0/count@4/material@8 stride 0xC; boundsMin meta+0x1C, boundsMax meta+0x28 (`FUN_14239bd60`); used by `rd3d::CLowPolyData::Add` 0x141cd9050 — [LEAD (old doc, unconfirmed); audit labelled "proven"] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:551-561,630
- Packed-normal decode `2b/255-1` vs `(b-128)/127` both give dot 0.876, `2b/127-1` 0.639; interpretation at +0x24 (`LAB_1423adfd0`, `FUN_1423adfe0`, `FUN_14239c860`) not proven — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:563-564,1296,1314
- Model-name hop (`count==1 && stride!=1` follow u32) `FUN_144284850` — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:565
- .rdm version byte must be 1 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:631

#### .prp reader
- `cAlphaRef` and `GLOW_ENABLED`: 0 hits as strings in the whole exe (ASCII+UTF-16) though shipped .prp carries `<cAlphaRef>0.738000</>`; reader UNKNOWN — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:578-581
- `<stem>.prp` preference over declared file is not engine behaviour (0x141e91ed0) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:583

#### Ambient / quality settings readers
- Ambient graph: `pow(graph(t)*variance, 2.2)` in `FUN_141c719f0` (reads lVar7+0x1e4; `0x141e79570`; gamma constant `0x14550da78` = 0x400ccccd = 2.2f); graph interp `rgb*a` clamp at ends `FUN_141fc95f0`; local document `<Time>`/`AmbientVariance` (+0xa0)/`DiffuseVariance` (+0xc0)/`GlobalName`/`TimeEnabled` (+0x88) read by `FUN_141c70b20`; area crossfade `*(char*)(param_1+0x88)`, `+0x8c` missing in viewer — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:492,619-627
- Quality LOD rule `level = first i with dist^2 < d[i]^2`, 5 = not drawn (`FUN_141e50380`, DAT_1462bc5e8); 4 further decisions in same function (`+0x80`, `+0x9c`, 10000.0) omitted by viewer; compiled default LOD distances 20/60/140/200/400 cited to 0x141C720F0 (NOT FOUND in a later audit); `QualityLevel0..4`, `LODDistances/LOD0..4`, `ViewDistance`, `TerrainCacheSizeFactor` (1.05/1.15/1.25/1.40/1.55) in `enginesettings/default.xml`; tier names Low..UltraHigh INFERRED — [LEAD (old doc, unconfirmed); contradiction on 0x141C720F0] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:614-617,810,846,900,1275-1276
- Ambient tier vector at `settings+0x198` copied to `+0x90`? — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:854
- Camera preset `data/config/game/camera.xml` (path string 0x1450e0d30) read by 0x140b502e0 / 0x1413e57d0 (Height/Pitch/Fov/MinPitch/MaxPitch, zoom ladder; horizontal offset 0x1413e5abc) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:910,934,1153,1286
- Blue noise `data/graphics/effects/noise/blue_noise_32_0.dds` (string 0x14520a9c0), size 32 (constants.fxh:11) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1182,1271-1272
- Default material set `L"data/config/engine/material_sets/terra_01.xml"` in island `SerializeBinary`; 98 islands (moderate_*, community_*, campaign_moderate_*) name no set — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:692,991,1490,1620
- Eye adaptation constructor `FUN_141e83f50`; bloom fields BloomBias/BloomBrightness/PostBlur read from ambient document — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-25-VIEWER-LITERALS-AUDIT.md:1308

### From old-docs extract batch-17

#### FileDB document container (AGENT-ARCHIVE)
- Document object created FUN_1400982f0, destroyed FUN_140098580; mode byte +0x40 (0 write, 1 read), buffer +0x58, write cursor +0x70, id/name tables +0x48/+0x50 — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:160-163
- Strings FileDB/TypedDocument/BBDom absent from exe; "a7t" only ".a7tinfo" @1450ffb28 (refs FUN_14117a9b0, FUN_141179dc0); format has no magic, recognised by footer in FileDb_ParseFooter 140099120 — [NOT PRESENT per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:165-175
- Entry points: CFileIO_LoadAndHash 14009c4b0 (MD5 via 144416a40/a90/8e0; CFileTree_Load 14007d2a0 call 14007d2eb); V1 chunk walk FUN_140098930; V2 tree FUN_140098b30; LEB128 FUN_1400b2f00 (1-10 B); name tables FUN_14009bf10/FUN_14009c060; FileDb_SelectChunk 14009c350 (chunk stack +0x90); FUN_14009c2d0 lookup by id; name->id assign FUN_1400b1cc0 (FNV-1a 0xcbf29ce484222325/0x100000001b3, ++counter at +0x48); lookup FUN_1400b1f40 (0xffffffff absent) — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:179-191
- file.db loader CFileTree_Load 14007d2a0 -> CFileTree_ReadSections 14007db50 (FileTree, ArchiveFiles, LastArchiveFile, ResidentBuffers @145050540..570); mapinfo loader FUN_1411710e0 (mapinfo.info/*.a7minfo); gamedata.data loader FUN_14072f230 ("gamedata.data" @1450dda78 ref 14072f29a); MapTemplate read FUN_141171990 (PlayableArea @145150d90, GlobalAmbientName @145150dd0, HasWater, HasTerrain) — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:192-195
- V1 chunk: u32 payloadSize, u16 id, u16 0, payload, pad to 8; writers FUN_1400987a0, FUN_140098810 + FUN_140099560 pad; FileDb_WriteTag 140098f20 (size 0); FileDb_WriteEnd 140098ec0 (id 0 closes node) — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:199-211
- V1 names: chunk id 0x8000 carries UTF-16 node name; node ids from node table (counter 1), attribute ids from field table (counter 0x8000) via FUN_1400b18b0(alloc,1)/(alloc,0x8000); V2: node id is name id, 0x8001+ attributes — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:230-237
- No attribute type tag; width checked: FUN_140099a40 bool size 1; FUN_1400997c0/FUN_140099720 u32/f32 size 4; FUN_140099680 u64/f64 size 8; FileDb_ReadStringField 14009da60 / FileDb_ReadString 14009dca0 UTF-16 — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:239-250
- Tree traversal: FUN_140084920 dispatcher (write FUN_1400a1c80 "PathMap" + FUN_1400a2b00; read FUN_1400a1250 + FUN_1400a2100 FileMap); node ctor FUN_14009f460; bodies FUN_1400a3450/FUN_1400a34d0; enter chunk FUN_140099350; path node FUN_1400a09e0; ArchiveFile record FUN_14009eb20 fields FileName, ArchiveFileIndex, Position, CompressedSize, UncompressedSize, ModificationTime, <name @145050ffc>, ResidentBufferIndex; ArchiveFiles_At 14007d080 0x28-byte records — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:254-268
- V1 footer: last 24 B, u32 @len-4 == 0xFFFFFFFD (16-byte form 0xFFFFFFFE); file.db field-table offset 0x231e3ff8, section-table 0x231e4050; other fields (0x00657b96, two 8s) UNKNOWN — [PROVEN per old doc; partial UNKNOWN] — src: Old docs/.../testings/AGENT-ARCHIVE.md:272-284,423-424
- V2 footer: no sentinel (LAB_1400991c0), u32 @len-4 = name-table offset; colony01_m_01.a7tinfo len 830 -> 0x291; gamedata.data trailing 0x027CA4EE, 91 node names (GameSessionManager, SessionSettings, TerrainManager, HeightMap, IslandManager, ...) — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:286-293
- V2 body: u16 id; 0 = pop; id&0x8000 = attribute + LEB128 length + payload (no pad); else push node; re-emitted as V1 chunks; name table entries name\0 + u16 id; 0x07 count byte header INFERRED — [PROVEN body; header INFERRED] — src: Old docs/.../testings/AGENT-ARCHIVE.md:297-311,425-426
- a7tinfo decode: MapTemplate Size (0x680,0x680), PlayableArea (200,200,1464,1464), RandomlyPlacedThirdParties ElementCount 13 = 13 TemplateElement — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/AGENT-ARCHIVE.md:313-325
- Engine can write FileDB (FUN_140098e50 named field write, FUN_1400a1c80 PathMap write, FUN_1400b1cc0 name table) — [PROVEN per old doc] — src: Old docs/.../testings/AGENT-ARCHIVE.md:329-342
- rd3d.data string @1450763e0 (refs FUN_1411763e0, FUN_140288470); V1 vs V2 not verified — [UNKNOWN] — src: Old docs/.../testings/AGENT-ARCHIVE.md:429-430
#### Document name catalog (NAMES)
- Families: effect .fxo 56,832 docs (56 tags / 62 attrs), height page .ctt 52,547 (4/5), island gamedata.data 301 (110/68), island rd3d.data 301 (20/42), island/session info 394 (16/26), mesh page .tmc 26,339 (3/10), prop .brp 3,424 (6/24), session gamedata.data 93 (102/68); 0 unreadable — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/NAMES.md:11-22
- 215 distinct tag names with families (e.g. rd3d: ActiveMap, AllNormalMapLevels, BaseTextureData, CoarseHeightMap, FileNames, Flags, GritMap2, HasMeshArray, Instances, Levels, MaxYArray, MinYArray, Nodes, PropGrid, SlushMap, Terrain, TintMapLevels, TintsMap, WaterFlow, WaterInfos; tmc: GroundObjects, Meshes, map; ctt: Data, Deltas, Downsampled, HeightMap; brp: Data, LowPolyData, Materials, ProbeGrid, Prop, TextureSets; fxo: EffectFile, Techniques, Passes, RootSignature, RenderTargets0..7, *Shader/*Buffers/*SRVs ...) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/NAMES.md:24-242
- 223 distinct attribute names with families (rd3d: AdaptTerrainHeight, Color, GridWidth/Height, GritMapWidth/Height, HasMesh, HeightPageBorderTexels, Index, LevelSizeX/Z, MaterialAlphas2, MaterialIDBlockSize, MaterialIDs2, MaterialMapWidth/Height, MaterialSetFileName, MaxY, MinMeshLevel, MinY, NodeSize, NodeSizeWS, NodesPerMeshCluster, PageSize, Position, Rotation, Scale, TintMapWidth/Height, TintPageSize, UnitScale, UsingSplitImageHeightMaps, Version, bits, height, l, map, width, x, y, z; tmc: Coverages, FileName, ID, Indices, PositionsXZ, RotationsY, UsedMaterialBits, Vertices, height, width; ctt: QuantBits, ScaleFactor, height, map, width; brp: BoxMax/Min, DiffTexFileName, GlossTexFileName, MetalTexFileName, SH, IrradianceRed/Green/Blue, VoxelSizeRS, GridOriginRS, Occlusion, ...; fxo incl. Format, DynamicColor0..7, DynamicDepth, Predefined, Topology, StateBlockName0..3, TemplateName ...) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/NAMES.md:244-470
- Contradiction: FXO-RENDER-TARGETS found no Format attribute in one 882 KB fxo; NAMES lists Format in the effect .fxo family (dynamic branch per schema correction) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/NAMES.md:306; FXO-RENDER-TARGETS.md:60-61,108-110
- Contradiction: AGENT-SKIRT says chunk document has only Vertices/Indices/UsedMaterialBits; NAMES/tmc.xml list FileName/PositionsXZ/RotationsY/Coverages/ID (GroundObjects) also in .tmc — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/NAMES.md:277,301,324,372,394; AGENT-SKIRT.md:304-305

### From old-docs extract batch-19

#### DDS formats shipped (header census)
- Index file.db v3, 442,067 live files, 38 archives; .dds 160,374 files, 39,222,297,477 B, 0 unreadable — [PROVEN (game data census)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DDS-INVENTORY.md:7-9
- Format table: BC7_UNORM+mips 87,564; DXT1 1 mip 69,658 (all 512x512); DXT1+mips 2,562; BC4U+mips 423; DXT5+mips 62; BC7 1 mip 30; 32bpp 1 mip 22; DXT5 1 mip 17; q+mips 6; 8bpp+mips 5; q 1 mip 5; t 1 mip 4; 8bpp 1 mip 3; 32bpp+mips 3; BC7_SRGB+mips 2; t+mips 2; R8G8_UNORM 2; BC6H_SF16 2; DXGI #34 R16G16_FLOAT 1; R8G8B8A8_UNORM 1 — [PROVEN (game data census)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DDS-INVENTORY.md:11-32
- Odd fourCCs: R16G16_FLOAT = data/graphics/effects/brdf/prefiltered_environment_brdf.dds; 'q' = perlin_noise.dds, sky anno_panorama_diffuse/specular, daytimes panorama_*_diffuse/_specular (5+5); 't' = anno_panorama.dds, anno_panorama_large_with_sun.dds, daytimes panorama_{arctic_noon,dawn,night,noon}.dds — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DDS-INVENTORY.md:57-69
- q/t are Anno's own fourCCs for the sky panorama pair; no island material/tint/prop .cfg references them — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DDS-INVENTORY.md:71-72
- 8bpp files: environment/rainstreak.dds 16x526; noise/blue_noise_32_0.dds 32x32; noise/noise_3d.dds 64x64; water/coast_waves.dds 256; water/noise.dds 256; water/waves_001_0 512; waves_002_0 1024; waves_003_0 1024 — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DDS-INVENTORY.md:76-85
- BC6H_SF16 water/waves_small_xz/y.dds; R8G8_UNORM SMAA areas.dds/areas2x.dds; R8G8B8A8 damage_interior_diff_2.dds (INFERRED damage effect page) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DDS-INVENTORY.md:50-53
- All 301 island folders ship tintmaps/<level>/*.dds and meshes/<level>/*.tmc (and normalmaps); none ships zero tint or mesh pages — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DDS-INVENTORY.md:87-92
- Superseded by readers/DDS-READER.md (same measurement) — [note] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/DDS-INVENTORY.md:3
#### Native archive read path (mod-loader signatures re-derived)
- READ_FILE_FROM_CONTAINER = 0x14007f870 (298 instr, prologue 48 89 5C 24 08 4C 89 44 24 18 ... 48 81 EC E0 04 00 00) — [LEAD (signature confirmed in exe)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:18
- READ_INT64_FROM_XML_NODE 0x140090ab0; TOOL_ONE_DATA_HELPER_RELOAD_DATA 0x1415f8cb0; FILE_GET_FILE_SIZE 0x14007f5f0 (likely); READ_GAME_FILE 0x140074c90; tool-one helper global 0x1462bc268 — [LEAD (signature match)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:19-23
- FUN_14007f290(param_1, CFile* f): archive = *(0x1462bc1b8); path = f->vtbl[1](f) (GetFilePath); reads only if path non-empty && (f+0x4c & 1) && f+0x58 == 0 && !(f+0x48 & 0x1000000); calls 0x14007f870(archive, path, f+0x60, f+0x68, 0); logs "READ (R): '<path>'" (strings 0x1450505b0 / 0x145050588) when archive+0x10a — [LEAD (decompiled)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:28-39
- CFile in this build: data ptr +0x60, size +0x68, OS handle +0x58, flags +0x48 (bit 0x1000000) and +0x4c (bit 0); mod-loader file.h +0x80 buffer outdated — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:42-44
- Archive read only when no OS handle open -> loose files override archives — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:45-46
- Archive ctor FUN_14007c8d0 sets this+0x10a = ([0x1462bc1b0] != 0); main archive registers via FUN_140078a30(g,2,this,0,-1,0); [0x1462bc1b0] debug resource tracker (register sites 0x14006c137 type1, 0x14007c9c0 type2, 0x141c436b2 type3, 0x141e7f34d, 0x140078215, 0x1400e5d14; only write 0x141f7749c at shutdown); no creator -> trace always off in retail — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:47-57
- Global archive created at 0x141f76d97: _DAT_1462bc1b8 = FUN_14007c8d0(HeapAllocate(600), 0) (600 bytes) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:57-59
- FUN_14007f870: entry = FUN_140080f30(path); entry +0x00 archive index, +0x10 data offset, +0x18 size, +0x28 flags, +0x30 resident data; caller size must match; flags&4 resident; archive = *(*(global+0x70) + index*8); decode FUN_140075830 / FUN_140077110; no entry -> FUN_14007e480 opens otherwise and retries — [LEAD (decompiled)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:70-80
- Block decode FUN_140077110 flags: 8 deleted -> return 0; 4 resident memcpy from archive[0x7e]+offset; 1 compressed FUN_1400935e0 requires zlib header 78 01, 1 MiB input chunks, output cb FUN_140093a90, decrypt on the way when bit 2 (input cb 0x140093a00 = JMP 0x146855a60 in .text1, not read); 2 encrypted FUN_14006ba80 srand(0x71C71C71), XOR each u16 (size>>1) with rand(); srand 0x1443f7ad8 / rand 0x1443f7aac thread-local — [LEAD (decompiled)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:91-98
- Whether compressed+encrypted restarts key per 1 MiB chunk — [UNKNOWN; moot since 0 shipped] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:101-103
- file.db: 442,067 live records = 442,067 distinct paths, 0 duplicates; 606,849 deleted records; 38 archives data0.rda .. ru_ru0.rda; resident records 5,278 in 4 buffers; 441,372 stored, 695 compressed, 0 encrypted — [PROVEN (data census)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:84-87,100-101
- Largest compressed file data/dlc12/sessions/islands/pool/colony01/colony01_c_01/colony01_c_01.a7m|rd3d.data 19,622,197 B packed — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:103-105
- Engine requires file.db to match archives (edited .rda without regenerated file.db crashes, per RDAExplorer/FileDBGenerator docs) — [LEAD (third-party)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:84
- Source lead: magicalcookie/anno1800-mod-loader develop (2023-08-04) random_game_functions.cc, rdsdk/file.h; tools/annore/modloader_sigs.py — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/MODLOADER-SIGNATURES-2026-11-07.md:8-12
#### Boot order (PROJECT-AUDIT-SEQUENCE, corpus named.c)
- boot_load_filedb_and_config 0x1400e0db0: FUN_140051850(L"maindata/file.db") CFileTree_Load (abort if 0) -> L"maindata/checksum.db" rdgc::CGameClient::CheckFileIntegrity -> asset/assets.xml LoadXmlByPath -> asset/properties.xml -> asset/templates.xml -> FUN_140052fe0(L"maindata/benchmark.rda"); no engine.ini read in this function — [LEAD (decompiler corpus, not re-verified in BN)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-SEQUENCE.md:33-48,155
- .ctt = _CTT + u32 uncompressed size + zlib; .tmc = plain FileDB (all 63 + 26 pages) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-SEQUENCE.md:158
- Mesh page Vertices/Indices Type="Int16" List (Anno1800Island.MeshPage.xml:12,14), element count = bytes/2 — [LEAD (project schema)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-SEQUENCE.md:159
- Engine format strings for .ctt/.tmc/tintmaps folders and <x>x<y> naming (ENGINE-STREAMING.md:62-71) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-SEQUENCE.md:163
- Material-set XML dialect <Name>value</>; all 20 shipped material sets parse with it — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/PROJECT-AUDIT-SEQUENCE.md:164

### From old-docs extract batch-20

#### Viewer reader status vs engine (2026-11-07/10 snapshot)
- .rdm framing, meta offsets, descriptor record, type size table, bounds, meshInfo and vertex stride check are proven by 0x144287560, 0x144286700, 0x144286be0, 0x144289e70, 0x1423a4200, 0x1423a4140, 0x14239bd60, 0x1454daf50 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:364-367
- The viewer binds by semantic id and ignores interpretation@+8 (engine selects the converter on it). Latent; not reachable on the 730 shipped meshes — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:33,81-88
- Viewer meta-stride guard is 0x2C but it reads to 0x30 (needs >= 0x34). Latent (shipped stride is 92) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/READER-AUDIT.md:35,110-112
- Material keys never read by the viewer: PARALLAX_MAPPING_ENABLED (.cfg 5,037 files), HEIGHT_MAP_ENABLED (5,173), cHeightMap (4,011), cParallaxScale (5,106), SELF_SHADOWING_ENABLED (5,106), WIND_RIPPLES_ENABLED + cWindRipple* (.prp 857, .cfg 3,924), NIGHT_GLOW_ENABLED/cNightGlowMap (.prp 206, .cfg 5,700/1,175), PROP_TINT_ENABLED/cPropTintTex/Tiling/Intensity (.prp 486, 36 set to 1), cAlignToTerrainNormal (.prp 768). Census: READER-PRP-2026-11-10-census.tsv (493 element names) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-PROPS-2026-11-10.md:46-51,24
- DIFFUSE_ENABLED = 0 in 24 materials of 17 .prp files. cGlossinessFactor is in 225 .prp files, 82 of them != 1.0 (effect default 1.0, model_materials.fxh:89-96) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-PROPS-2026-11-10.md:52-53
- .cfg LIGHT blocks: 1,917 in 726 .cfg files, ClusteredShading = 1 in every one, none read. Fields: Diffuse.r/g/b/a, Range, Falloff, Theta, Phi, CastShadows, ClusteredShading, LightTexture, LensFlare, Volume, TextureVolume, ColorGraph, DAYNIGHT_TRANSFORM/FadeTime/TimeSlice/ApplyRandomOffset — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-LIGHTING-2026-11-10.md:185,202
- prop_sets.xml (data/config/engine/prop_sets/prop_sets.xml, 2,089 lines): 20 GroundTypes, 12 PropSets, 227 Prop specs (Radius, ThresholdMin/Max, GroundType, Probability, Min/MaxScaleFactor, AdaptTerrainHeight). Engine loader CPropSet::Load 0x141e03c50 (not decompiled). Not consumed by the viewer — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-PROPS-2026-11-10.md:85
- Terrain rd3d blocks not read by the viewer: TintsMap, TintMapLevels/BaseTextureData, AllNormalMapLevels/BaseTextureData (149,127,168 B each over 301 islands), SlushMap (37,281,792 B), ActiveMap (54,048 B; ActiveMapGridMaskCodec has no caller) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-TERRAIN-2026-11-10.md:186-258
- Fields read by the reference preview tool but not by the viewer: TerrainManager/HeightMap samples, WorldManager/Water, .a7minfo ActiveMapRect, object DynamicVariation/ConfigFilename (UTF-16) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/audit/VIEWER-VS-PREVIEW-AUDIT.md:339-346

### From old-docs extract batch-23

#### file.db reader and archive override
- file.db is a merged index: one record per path, `ArchiveFileIndex` names the archive; `LastArchiveFile` = name of last ArchiveFiles entry (maindata/ru_ru0.rda), not a per-file selector — [PROVEN (data + exe)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE-OVERRIDE.md:12
- Examples: assets.xml archive 33, 289,292,488 B, offset 0x4add8; fortress_square_01_02_lod1.rdm archive 16, 9,078 B, 0x11c41869e; waterfall_01.cfg archive 12, 6,600 B, 0x561247bc — [PROVEN (data, one version)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE-OVERRIDE.md:27
- assets.xml ships in 23 archives growing monotonically (data0 90,951,631 … data16 158,926,048 first with GUID 120243 … data33 289,292,488) — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE-OVERRIDE.md:35
- `FUN_14007db50` file.db reader: "ArchiveFiles" `0x145050550` (`14007ded7`), "LastArchiveFile" `0x145050560` (`14007dfab`, FileDb_ReadStringField `0x14009da60` into doc+0x88); count = (end-begin)/0x28 (ArchiveFiles stride 40 B, `14007e36e..14007e393`); 0xa8-B archive object per entry (`14007e402`, alloc `0x1443d5968`), array[index] (`14007e42d`), loop `14007e434` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE-OVERRIDE.md:58
- `FUN_14009eb20` reads one FileMap record: "ArchiveFileIndex" `0x145050f70` -> record+0 (`14009f377`, `0x140099720`); `0x145050fa8` -> +0x8 (Position, `0x140099680`); `0x145050f98` -> +0x10; `0x145050fd0` -> +0x18; `0x145050fb8` -> +0x20; callers `FUN_1400a2b00` (`1400a2e86`, `1400a3399`), `FUN_1400a34d0` (`1400a34fc`/`1400a3532`) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE-OVERRIDE.md:74
- ArchiveFileIndex optional, omitted when 0 — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE-OVERRIDE.md:87
- Accessor uses record+0 to index archive array — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE-OVERRIDE.md:97
- Offline packer writing file.db not in exe — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE-OVERRIDE.md:100
#### RDA container (engine readers)
- `Rda_ReadHeader 0x140076d80` 792-B (0x318) header, version string +0, u64 @+0x310 first block descriptor; `Rda_NextBlock 0x140076ea0` 32-B descriptors; `Rda_LoadBlock 0x140076f80`; `CArchive_ReadDirectory 0x14007e480` 0x230-B entries; `CArchive_Mount 0x14007f5f0`; `CFileIO_Open` `0x1400757a0 -> 0x14007ee90 -> 0x1400758d0` — [PROVEN (per old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE.md:9
- Block descriptor {u32 flags, u32 entryCount, u64 csize, u64 usize, u64 next (== file size ends)}; payload before descriptor: seek(tell - 0x20 - csize); optional XOR (`0x14006ba80`, seeded, not seen on shipped data) and zlib (`0x140093560 -> 0x140166520`) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE.md:22
- Directory entry 0x230: UTF-16 path +0, u64 offset +0x208, csize +0x210, usize +0x218, mtime +0x220; nested .rda handled; +0x228/+0x22C unknown — [PROVEN / UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE.md:36
- No .rda writer: "Resource File V2.2" once with 3 read refs; V3 / V2.0 absent; only CZipArchive::Save and SignResourceFile — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE.md:39
- FileDB V1 (file.db): chunks [u32 size][u16 id][u16 0] + payload + pad 8, footer ends 0xFFFFFFFD + two name-table offsets; `FileDb_ParseFooter 0x140099120 -> 0x140098930` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE.md:45
- FileDB V2 (.a7t, gamedata.data, .a7tinfo): u16 id + LEB128 length + payload, trailing u32 table offset; parsed `0x140098b30` + `0x1400b2f00` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE.md:49
- Contradiction: CAMERA-SEQUENCES calls the u16-id + varint layout "FileDB version 1" (.a6cam) while ENGINE-ARCHIVE calls it V2 and V1 the chunked file.db form — numbering differs between docs — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE.md:49
- Attributes untyped; readers enforce size: `FUN_140099a40` 1 B bool, `FUN_1400997c0`/`0x140099720` 4 B, `FUN_140099680` 8 B, `FileDb_ReadStringField 0x14009da60` UTF-16; writer `FileDb_WriteTag 0x140098f20`, `FileDb_WriteEnd 0x140098ec0`, `0x1400987a0`/`0x140098810`/`0x140098e50` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE.md:52
- Contradiction: MATERIAL-BLOCK-RULES cites FileDb_WriteTag at `0x141dd6ba5` (a call site inside the rd3d serializer, likely) vs function `0x140098f20` here — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE.md:56
- .a7t files are RDA V2.2 archives with one zlib gamedata.data (verified moderate_c_01.a7t, colony01_m_01.a7t); gamedata.data = FileDB V2 (91 node names incl. TerrainManager, HeightMap, IslandManager) — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE.md:61
- Compression: zlib only (`0x140166520`, "bad zlib header"/"zlib corrupt"), seeded XOR, 16-byte prefix flag; no LZ4/Oodle/Snappy/ZSTD — [PROVEN (per old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE.md:70
- Open: header bytes 0x104..0x30F, per-entry inflate wrapper, V1 trailer extras, V2 table-header byte, .a7te and rd3d.data variant — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE.md:88
- Skipped: viewer consequence paragraphs — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE-OVERRIDE.md:104-112, Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-ARCHIVE.md:74-82

### From old-docs extract batch-29

#### Generic FileDB field readers (WATER-ASSET-MAP)
- 0x140090960 named field accessor (+0x91 read/write flag), 0x1402b66a0 list-field dispatcher (+0x40 flag), 0x140099350 named-field resolver (index via 0x1400b1f40, nodes vector +0x88, count +0x78); write side FileDb_WriteTag 0x140098f20 / FileDb_WriteEnd 0x140098ec0 — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/WATER-ASSET-MAP-2026-11-24.md:251-274

### From old-docs extract batch-30

#### Island page loader chain
- FUN_141dbeeb0 = per-page island loader: builds paths via FUN_141dd96a0 (`<dir>/<level>/<x>x<y>`), "/normalmaps/" -> FUN_141dd00d0(page+0x4c0), "/tintmaps/" -> FUN_141dd00d0(page+0x5a0), ".tmc" gated by param_4 -> FUN_141ddcf40(page+0x148) — [PROVEN per old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-READER-CHAIN.md:18
- Contradiction: FUN_141ddcf40 is called the mesh "reader" here, later proven the .tmc SERIALIZER (`0x141ddd787 CALL 0x14009c9a0` rdsdk::CInOutBinary::WriteToFile, only caller island save) — [record both; serializer PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-READER-CHAIN.md:78
- .ctt chain: FUN_141dbe330 -> FUN_141dd7c70 -> FUN_141dcfb40 -> FUN_141f78490 -> FUN_141dcf910 -> 0x141dd11e0 -> FUN_141dd1b30 — [PROVEN per old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:339
- .tmc read path: 0x141ddcbe0 (FileDb_ParseFooter, sets doc+0x40=1 at 1400991f2) -> 0x141ddbe80 ("Meshes") -> 0x141e14700 -> LOAD arm 0x141e280e0 (141e14a09) -> 0x141ddecd0 (per cluster Indices/Vertices/UsedMaterialBits) -> 0x141e0ed00 (GroundObjects 0x70-byte records) -> 0x141e1fbe0 -> 0x141dea000 (per-field codec) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:357
- Correction: 0x141e238b0 is a writer (FileDb_WriteTag unconditional at 141e238f7; reached from 0x141e14700 STORE arm 141e14a44); the 0x159b3d5e4 reference is .pdata (dir3 RVA 0x19a52000 size 0x3330c0) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:362
- Contradiction: ISLAND-READER-CHAIN lists 0x141e238b0 ("map", (end-begin)/0x60 cluster records) in the read path — [record both; master's correction is later] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-READER-CHAIN.md:80
- FUN_141ddc8f0, FUN_141dde030, FUN_141dde330: mesh iteration/path (identified only); FUN_141dd00d0 builds L".ctt" path and dispatches decode — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-READER-CHAIN.md:48
- FUN_1411763e0 is NOT an rd3d reader: walks document list, filters vtable[8] ∈ {0,3,4}, fetches rd3d.data blob, hands it to a render job; FUN_140288470 is a property setter — [PROVEN per old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-READER-CHAIN.md:54
- Session entries: `rd3d::CRenderInterface::ProcessSessionCreateTerrain` 0x141c63620, `ProcessSessionCreateEmptyIsland` 0x141c63c20 (named in corpus) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-READER-CHAIN.md:57
- Contradiction: master falsified "0x141c63620 is a vtable slot" — it is .pdata RUNTIME_FUNCTION #74,578 of 279,568; reader-chain names it ProcessSessionCreateTerrain — [record both] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-PIPELINE-MASTER.md:467
- Height and tint pages share reader FUN_141dd00d0 (differ by directory and offset) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/ISLAND-READER-CHAIN.md:66
- Prop readers: FUN_141efe3b0 PropGrid; FUN_141f05280 .prp; FUN_141ca9ff0 material keys; .rdm reader 0x142397ba0 (found 2026-12-25; older text: NOT FOUND) — [PROVEN/NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/PROP-MODELS.md:629
- Material set `<Material>` reader 0x141d0a770; ground-material vector builder 0x141ddb400 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/island/MATERIAL-ID-SPACE.md:129

### From old-docs extract batch-31

#### Pseudo-XML and FileDB typed readers
- Pseudo-XML tokenizer FUN_14008eb40 (called from FUN_14008c860 at 0x14008c8b9) accepts element text starting `CDATA[` (0x14008f00c-0x14008f047), then LE u32 byte count (0x14008f1a3-0x14008f261), exactly that many raw bytes, then `]`; checked 48/48 payloads in 6 .rdp/.fc files; all 2,324 .rdp/.fc read with 0 failures — [LEAD (old doc CONFIRMED)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:216-220
- FileDB typed readers check chunk size first: CMP dword [RAX],0x4 at 0x140099780; 0x2 at 0x1400998c1; 0x1 at 0x140099aa1; 0x8 at 0x140238718; 0x10 at 0x140926e18 — [LEAD (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:283-286
- 59 field paths typed from serializers in `docs/anno1800/readers/data/ANNO1800-FIELD-TYPES-EXE.tsv` (now research/anno1800/old-docs/readers/data/...); typing by name is not the engine rule (`Position` read as float2, float3, int64 by different serializers) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:278-290
- `guid` fields int32: `guid` reaches 4-byte reader at 3 sites, `GUID` at 41; every shipped payload 4 bytes; 0 and -1 empty — [LEAD / MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:292-295
- Inferred schemas `IslandEditor.Formats/*.Schemas.*.xml` (359 paths from 93 islands) are leads not exe-confirmed; 132 island FileDB value paths lack schema type (56 named by C# reader, 76 none: camera sequences, North/SouthAmbientName, Terrain/Levels/*/Nodes/*, Prop/ProbeGrid/Data/*/Irradiance*|SH, Objects/*/GroupName|InternalID|ParentID, MapTemplate flags) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:225-233
- Data->exe index (`docs/anno1800/readers/data/ANNO1800-DATA-EXE-INDEX.tsv`, tools/annore/data_exe_index.py): 12,822 leaf names, 12,058 (94%) located at 31,805 code sites; unlocated 580 pseudo-XML, 188 JSON (Wwise bank info), 40 FileDB (e.g. `IsEnlargedTemplate` no string — hashed/built at run time) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:391-401
- Reproduced read sites: MinY/MaxY -> 0x140099860 (0x141ddeb32, 0x141ddeb48); HasMesh -> 0x140099a40; DiffTexFileName -> 0x14009da60 (0x141cd5221); GUID -> 0x140099720 (0x14040d54c ...); InternalID/ParentID -> 0x140708c60; NorthAmbientName -> 0x14009da60; VoxelSizeRS -> 0x140099ae0 — [LEAD (old doc "proven on the instructions")] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:402-405
- Most frequent callees with name in RDX: 0x140090840 (4,449), 0x14008c250 (3,893), 0x14008b280 (3,317), 0x140090960 (1,173), 0x14008cbc0 (1,003) = pseudo-XML field readers (types unidentified); FileDB readers 0x140099720 (611), 0x140099a40 (286) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:406-408
- data_exe_index fix: UTF-16 strings packed after ASCII need one NUL + even-offset check (`%ls_%u.dds` 0x14520d238 after "%d\t\0") — [method] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:536-540
#### Island object SequenceData serializer
- 0x1410af0c0 (`SequenceData` tag 0x1451440a8; read/write on stream +0x40) -> 0x14106a1c0: +0 CurrentSequenceID (0x145144078, default -1), +4 CurrentSequenceSpeed (0x145144198, default 1.0, float), +8 CurrentSequenceStartTime (0x145144178), +0x10 IdleSequenceID (0x145144168, default -1), +0x14 Dirty — [LEAD (old doc CONFIRMED field order)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:154-158,233
- Join of SequenceData +0/+0x10 with FeedbackDefinition +0x20 (ValidSequenceIDs): no code found — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:168-169
#### Engine defaults for missing fields
- LowPolyData missing `MaxUV` = (0,0) float2 passed in R9 (0x141cd52ca-0x141cd52d0) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:474-475
- OcclusionProbeVolume missing Dimensions/GridOriginRS/VoxelSizeRS read as zero in FUN_141efc0e0 (0x141cf1a70 writes 0,0,0; [RBP-0x49] zeroed 0x141efc130/0x141efc134; XMM3=0 at 0x141efc15d); 24 shipped prop grids lack GridOriginRS — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:475-478
#### Loader (reference following) results
- Reference rules: Exact (live file), TextureMip0 (cut at last `.`, append `_0.dds`), AssetGuid (object guid -> assets.xml Asset/Values/Standard/GUID -> Values/Object/Variations/Item/Filename), AssetNoGraphic, NotFound; file-name recognition still a value-shape rule (text starting `data/` with extension) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:244-254
- Nested FileDB v1 document in `GameSessionManager/AreaManagerData/None/Data` (v1 has no version sentinel; preceding sibling `ByteCount` equals payload length) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:256-260
- Island gate (136 islands): 71,407 Exact, 83,245 TextureMip0, 110,512 AssetGuid, 5,334 AssetNoGraphic, 24 NotFound (12 names); all-roots 301/301, 146,311 files, 24 distinct NotFound; genuinely absent: `world_fair_02_{diff,norm,metal}.psd` (campaign/buildings/uncle_island/construction_site.cfg), `data/graphics/ui/placeholder/fishshoal *.cfg`, `oilfire_anm.psd` — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:262-273,416-423,457-458
- `.rdm` meshes embed exporter `data/...` texture paths (13,142 across island roots; 6,716 ship, 654 not, mostly dev workspace paths dummy_andy/, dummy/tim/, lp/); engine loading of them not established — [MEASURED / UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:425-437
- `.psd` open failures in game log (`data/maps/grass_02_norm.psd`, cdlc14 water_plane_01_norm.psd) are wrong-folder references; stems ship as `_0.dds` elsewhere — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:526-530
- relative-names: 46 values not under data/; guid-valued fields: 146 non-guid-named paths with 4-byte values equal to GUIDs (e.g. `Residence7/ConsumptionStates` product GUID 120016) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:450-455
#### PHX UI templates (data/ui/studio/generated)
- PHX files: 5-byte tag `PHX` + kind (pool at 0x1454b0230); two ids u32 at 0x11 and 0x65; named strings `<u32 crc32(text)><u8 len><0x01><text>`; CRC-32 FUN_1442bffd0, table 0x1454a1c50 (poly 0xEDB88320, entry1 0x77073096); template refs `<u8 X><0x01><u32 id><GUID LE>` (v4 GUIDs); template path UTF-16 0x1454cfbf8 — [LEAD (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:368-381
- 6,357 templates, 16 kinds; 57,810 refs, 57,781 matching, 29 mismatches (PHXWI -> PHXTS carrying cd6d9d63, unexplained); 33,396 v4 GUIDs name no shipped template; record grammar (numbers, colours, X) not decoded — [MEASURED / UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:383-389
- `data/ui/studio/generated/{}scene` and `{}sceneconsole` at 0x1442357a5, 0x144235805 (call 0x140411a30; also 0x14422a315/0x14422a193); 177 *scene, 77 *sceneconsole files ship — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:342-345

### From old-docs extract batch-32

#### FileDB reference fields (ENGINE-REFERENCE-FIELDS)
- FileDB read APIs: FUN_14009da60 = FileDb_ReadStringField; FUN_140099f60 numeric/float/vector variant; FUN_1400b17a0 other variant; FUN_1400b1f40 find attribute/child; FUN_14009c350 select chunk — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:13
- Census occurrences of *FileName fields: Meshes/map/None/GroundObjects/None/FileName 7,105; Config/LowPolyData/TextureSets/None/DiffTexFileName 3,745, GlossTexFileName 3,561, MetalTexFileName 3,036; Prop/LowPolyData/TextureSets Diff/Gloss/Metal 606/459/458; PropGrid/FileNames (and /None) 602/574; Terrain/MaterialSetFileName 406; EffectFile/Shaders/None/PrecompiledBinaryFileName 96 — [PROVEN (game data census)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:20
- FUN_141cd51d0 (LowPolyData texture-set reader): DiffTexFileName tag 0x1451ec808 -> obj+0x00; GlossTexFileName 0x1451ec868 -> +0x20; MetalTexFileName 0x1451ec850 -> +0x40; MinUV 0x1451ec884 -> +0x60 via FUN_140099f60; MaxUV 0x1451ec87c — [PROVEN (decompilation, old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:33
- After reads, FUN_141cd51d0 builds "DiffAlphaData" and looks it up in an FNV-1a-64 hash map (seed 0xcbf29ce484222325, prime 0x100000001b3); texture set keyed by name — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:41
- DiffTexFileName read as UTF-16 confirmed: 0x141cd5221 loads name and calls 0x14009da60 (tools/annore/field_types.py) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:108
- GroundObjects/FileName path: FUN_141e0ed00 / FUN_141e162e0; FUN_14004f950(buf,0x145201db8 "GroundObjects"), FUN_1400b1f40 find child, FUN_14009c350 select chunk, then FUN_141e117d0 / FUN_141e24f50 / FUN_141e22cb0 read ground-object meshes — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:44
- Terrain header reader FUN_141dd6890 reads MaterialSetFileName (tag 0x1452013d8, LEA at 0x141dd7016) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:48
- Conclusion: fields ending FileName and FileNames lists hold paths, read as strings, resolved downstream (texture _0.dds naming rule separate) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:51
- Readers prove field is a string naming a file, not that the value is opened at that call site; texture manager opens downstream — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:89
- mapimage / activemapimage loads remain unproven (see ENGINE-IMPLICIT-LOADS-2026-11-24.md) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:92
- Terrain/TintMapLevels/BaseTextureData/{map,width,height} is a blob + dimensions, not a path; never followed — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:94
- Proposed rule set (follow *FileName, gated c*Tex only, no data/ shape test) NOT adopted: would drop cHeightMap (2,622), cSeparateAOTex (8,438), cloth and wind-ripple textures, MovieTexPath, TexturePath; every followed value is a shipped file (only extension-less-looking ones .a7me) — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:120
- Contradiction: §C said GUID exe read NOT FOUND (scan of 285 "GUID\0" VAs against string/vector/chunk APIs = 0 functions); later corrected: Objects/None/GUID read by 0x140ab200e LEA RDX,[0x1450580ec "GUID"], 0x140ab200b XOR R9D,R9D (default 0), 0x140ab2018 CALL 0x140099720 (4-byte reader, CMP dword [RAX],0x4 at 0x140099780) in FUN_140ab1fa0 (Objects serializer, also reads InternalID/ParentID) — [PROVEN (instruction, supersedes NOT FOUND)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:79,125
- Int readers: 0x140099720 (4-byte), 0x1400997c0, 0x140708c60 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:130
- Lowercase island guid in nested AreaManagerData documents: INFERRED int32 (schema + 4-byte size); 3 int-reader sites not tied to that serializer — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:130
- GUID census fields Objects/None/GUID, Streets/None/GUID, GameSessionManager/CameraSequenceManager/Sequence/Asset/GUID all 4 bytes — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:74

### From old-docs extract batch-32

#### Engine readers by log string (READER-EXE-TOOLS)
- String-named readers (string addresses, leads unless confirmed): rdsdk::CInOutBinary::ReadFromFile 0x145050dd8 (WriteToFile 0x145050e68); rdsdk::CResourceHandler::LoadResourceDirectImpl 0x1452a1048; rdsdk::CZipArchive::Open 0x145053110 (Save 0x145053038); rdsdk::CEXRLoader::Load 0x1452a6580; rd3d::CTerrainIsland::SerializeBinary 0x1452014f8 (confirmed, chain 0x141dd6890); rd3d::CSession::LoadIsland 0x1452010a8; halo::CSceneLoader::LoadSceneInternal lambdas 0x1454c4d40/0x1454c4de0; rdgs::CGameObjectMapSerializer::LoadBinaryAdd 0x145112590 (confirmed, gamedata.data); rdgs::CGameSessionLoader::LoadGameSessionInternal 0x1450c5d60; rdgs::CMetaGameObjectManager::SerializeBinary 0x1450f76b0; rdgs::CGUIDVariation::LoadFcFile 0x145112930 (.fc); rdgs::CGameToolOneDataHelper::LoadScenario/LoadScenarioFinalize 0x1450ff2a0/0x1450ff268; rd3d::CPostSequenceCompiler::ParseDefinesString 0x14520f618 (.pfx @defines); rdnet::CBufferedSerializer::Read 0x145057bd0 — [LEAD (old doc, unconfirmed) except confirmed rows] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-EXE-TOOLS.md:15
- Decoded entry points: .ctt CHeightPage::DeserializeCTT 0x141dd11e0, GetHeight 0x141dd8730; .tmc chain 0x141ddcbe0 -> 0x141ddbe80 -> 0x141e238b0 -> 0x141ddecd0; .dds 0x141db9090; .rdm FUN_144286700; .prp/.cfg 0x14008eb40 / 0x14008c860 / material set 0x141d0a860 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-EXE-TOOLS.md:34
- In-exe editor/tools: CToolOneManager 0x145077d30, SetVariable 0x1450c9c18, property 0x14516ab80; CToolOneManagerTextSource 0x145167ee8/0x145153148; CGameToolOneDataHelper 0x1450fef18; Scenario3_Editor 0x14506df50/0x14506d79c; EditorObject 0x1450d6218, AddToEditorObjectGrid 0x1452f3258, IncludeEditorObjects 0x1450feb18, EditorSavedCameraStates 0x1450e0eb8, EditorChunkID 0x14510d938, EditorFlag 0x14510d948; OpenBuildTools 0x145079580, ToggleBuildToolMode 0x145079de8; rdui::CTradeRoutesEditorObject 0x1453e4e58, rdui::CSessionTransferEditorObject 0x145443db8; Phoenix::Tools 0x14504e7d8 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-EXE-TOOLS.md:45
- Naming source: no PDB, RTTI names obfuscated; engine log strings are the naming source — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-EXE-TOOLS.md:8

### From old-docs extract batch-33

#### FileDb codec direction predicate (READER-GAMEDATA.md)
- Every FileDb codec has two arms selected by the mode byte at *(FileDb+0x40): mode==0 write arm (FileDb_WriteTag, FUN_140098f20, FUN_1400987a0, FUN_140099560, FileDb_WriteEnd); mode!=0 read arm (FUN_1400b1f40 name->id, FileDb_SelectChunk 0x14009c350, FUN_14009c2d0 element, FUN_140099350 next tag, FileDb_ReadString, FUN_14009db90) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:30
- Example opposite arms in FUN_141efe3b0: write arm 0x141efe678 CALL 0x140098f20; read arm 0x141efe52a..0x141efe5ec FNV-1a64 + tag-map probe + FileDb_SelectChunk — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:35
- FileDb_ParseFooter stores 1 into mode byte (0x1400991f2 MOV byte ptr [RBX+0x40],1; repeated 0x140099314); constructor FUN_1400982f0 (called at 0x14072f2b0) does not touch it; direction fixed by caller — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:39
- ghidra.ps1 role returns UNKNOWN for all functions except FUN_14072f230 (ROLE: READER via rdsdk__CInOutBinary__ReadFromFile + FileDb_ParseFooter) — [PROVEN] (tool output) — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:21
#### FileDb field type codes (READER-GAMEDATA.md)
- Tag record first int = type code (FUN_14009c2d0 -> *piVar6). code 1 -> FUN_140099a40 1 byte bool; code 4 -> FUN_1400997c0 int32; code 0xc -> FUN_14009a690 3xfloat; code 0x10 -> FUN_14009a690/FUN_140df5ac0/FUN_140df5bf0 4xfloat (quaternion, Color); code 0x18 -> FUN_14009a690 3xint64 each x 0.00024414062 (1/4096) quantised 3-vector — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:143
- Proof instructions: 0x14009ad6e CMP ECX,0xc / 0x14009ad73 CMP ECX,0x18 (FUN_14009a690); 0x140099820 CMP dword [RAX],4 (FUN_1400997c0); 0x140099aa1 CMP dword [RAX],1 (FUN_140099a40) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:154
- FUN_14118d5b0 generic string-array codec: read 0x14118d621 MOV EBP,[RCX+0x28] child count, FUN_1400c8440(vec,count), count x FileDb_ReadString; write FileDb_WriteTag, count strings, then 8-byte 0; element UTF-16 std::string stride 0x20 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:422
- Anonymous element tag "" is literal 0x14504cb43 (NUL byte) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-GAMEDATA.md:446
#### format inventory (counts from RdaConsole list --all over 38 .rda) (READER-INVENTORY.md)
- 441,373 files across 115 distinct extensions plus 6,439 extension-less files in 38 maindata .rda — [LEAD (old doc, unconfirmed; tool count)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:14
- .dds 160,374 textures; reader DdsHeader/DdsFormatTables/DdsTexture/GpuTextureDecode; format decision exe 0x141db9090 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:37
- .ctt 52,547 height pages; CHeightPage::DeserializeCTT 0x141dd11e0, GetHeight 0x141dd8730, UploadPages 0x141dd41c0, Materialize 0x141dd1b30 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:38
- .tmc 26,339 mesh pages; read entry 0x141ddcbe0, page handler 0x141e14700, per cluster 0x141e280e0, attributes 0x141ddecd0, vertex stride 0x141ddf2dd, index 0x141cf8770 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:39
- .rdm 23,790 prop meshes; FUN_144286700 + 5 addresses — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:40
- .cfg 7,927 configs; same grammar, 0x141d0a860 material-set loader — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:42
- .png 979; engine links stb_image (strings "bad png sig", "bad IHDR len", "outofmem") — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:43
- .a7m 301, .a7minfo 301, .a7t/.a7tinfo 93/93; FileDb_* primitives 0x140098ec0..0x14009dca0, node walker 0x140098930, footer 0x140099120 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:44
- .fx/.fxh 89/67 shader sources; .fxo 56,832 base / 605,409 all archives, tag list 0x8001 name, 0x8008 DXBC blob; 55,104 of 56,832 base-cache carry real DXBC — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:47
- .xml 415, .json 864, .rda 38, file.db 1 (v3, 442,067 live records, checksum verified) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:49,68
- Not read: .wem 70,997, .ifo 10,206, .bfg 7,885, .brp 3,424 (CLowPolyData 0x141cd9050), .py/.pyc 2,185/2,151, .fc 2,017, .rdp 307, .a7me 258, .bk2 90, .bnk 59, .lua 31, .ani 30, .ttf/.ttc 18/5 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:76
- Contradiction: old doc says viewer compiles shipped .fx sources rather than reading .fxo; AGENTS.md now requires binding compiled .fxo — [LEAD (old doc, superseded policy)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:79
- Open: .tmc GPU input layout (file stride 16; IA descriptor not located) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-INVENTORY.md:98
#### FileDb doc+0x40 setter sites (who decides direction) (READER-TMC-DIRECTION.md)
- Document constructor 0x1400982f0 (0x1400982f0..0x140098390) writes +0x00 vtable, +0x10=0x80, +0x18, +0x20, +0x28, +0x30, +0x38=0xffffffff, +0x68, +0x88..+0xd0, never +0x40; object 0xd8 B from FUN_1443d5968(0xd8) in 0x14009d090 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-TMC-DIRECTION.md:154
- Setters: 0x1400991f2 MOV [RBX+0x40],1 FileDb_ParseFooter (footer sentinel 0xFFFFFFFE path); 0x140099314 MOV [RBX+0x40],1 ParseFooter (path where (int)(uStack_28>>32) != -3); 0x1400984ac MOV [RBX+0x40],1 FUN_1400983e0 copy-constructor (LOAD); 0x14009d2e7 MOV [RDI+0x40],CL=0 FUN_14009d090 (STORE, doc handed to CInOutBinary job queue); 0x1400e0e76 MOV [RBX+0x40],1 boot_load_filedb_and_config 0x1400e0db0 (LOAD); 0x141ddd43c transient 1 then 0x141ddd525 MOV [RBP+0x50],0 in FUN_141ddcf40 (.tmc serializer STORE); 0x141ddd529 +0x42=1 — [PROVEN (scan of byte [reg+0x40] forms + FileDB module 0x140080000..0x1400b0000)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-TMC-DIRECTION.md:159
- ParseFooter sets 1 only on success, so flag also encodes "parse succeeded" — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-TMC-DIRECTION.md:185
- FUN_14009d090 sets +0x42=1, +0x43=1 (0x101), enqueues on owner's "Data Dependent Jobs" (+0xa0) or "Data Independent Jobs" (+0xb0) by param_3==1 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-TMC-DIRECTION.md:190
- +0x42/+0x43 meaning; FUN_1400983e0 copies +0x41..+0x43 from source — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-TMC-DIRECTION.md:347
- Four predicate forms: CMP byte [reg+0x40],0 (0x141e0ed1b, 0x141e1fbea, 0x141e23949, 0x141ddf181); CMP [reg+0x40],CL with XOR ECX,ECX (0x141ddbea7+0x141ddbeac); CMP [reg+0x40],DIL with EDI=0 (0x141ddecf6+0x141dded05, 0x141e14767); MOVZX/TEST AL,AL (0x141ddcc01+0x141ddcc05, host object) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-TMC-DIRECTION.md:31
- Pure primitives without +0x40 test: FileDb_WriteTag 0x140098f20 (appends 8-byte TLV *(u64*)(buf+cursor)=tagid<<32, advances doc+0x70); FileDb_WriteEnd 0x140098ec0 (8-byte zero TLV, decrements doc+0x78); FileDb_SelectChunk 0x14009c350; 0x1400987a0; 0x140098810; 0x1400b17a0 reader-only blob (tag lookup -> FUN_14009c2d0 -> resize by byte count -> memcpy) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-TMC-DIRECTION.md:59
- Polymorphic accessors: 0x1400997c0 (0x1400997dd), FileDb_ReadStringField 0x14009da60 (0x14009da86), FileDb_ReadString 0x14009dca0 (0x14009dcb5), PositionsXZ 0x140a76b90 (0x140a76ba9; doc text says 0x1400a76b90 typo), 0x140099720 width/height int — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-TMC-DIRECTION.md:67
- FUN_140099350 LOAD-side per-record guard hashes empty string, selects unnamed child — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-TMC-DIRECTION.md:350
- ghidra.ps1 role unusable on polymorphic chains: write primitives always contribute names — [PROVEN (method note)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-TMC-DIRECTION.md:310
- PE exception table: e_lfanew 0xE0, dir3 RVA 0x19A52000 size 0x3330C0 -> VA 0x159A52000..0x159D850C0; refs there are RUNTIME_FUNCTION not vtables — [PROVEN (shipped exe bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-TMC-DIRECTION.md:103
#### unread formats summary (READER-UNREAD-FORMATS.md)
- 9 extensions, 151,985 files, 14,723,362,665 B: .ifo text, .bfg binary, .brp binary, .fc text, .rdp text, .a7me text (no exe reader), .fxo binary, .wem, .bnk — [PROVEN (shipped bytes)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:538
- Call sites of .ifo/.fc/.rdp/.fxo readers not located (only .pdata) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-UNREAD-FORMATS.md:566

### From old-docs extract batch-38

#### Mod loader
- Mod loader native file-reading cross-check merged into ANNO1800-01-CONTAINERS-FILEDB.md — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/MODLOADER-SIGNATURES-2026-11-07.md:5

### From old-docs extract batch-39

#### Viewer file survey (2026-11-07)
- The survey checked 5,787 files and decoded 3,580. A file counts as decoded only when a repo reader parsed it (FileDB must re-encode byte-identically); riff, wwise-bnk and unknown are recognised by magic only — [PROVEN (tool output)] — src: Old docs/anno1800/audit/file-survey-2026-11-07/file-survey.md:351
- Decoded classes (reader: files in the install):
  - `.a6cam` filedb 1/1
  - `.a7m` rda 200/200 (301 files); `.a7me` xml (258); `.a7minfo` filedb (301)
  - `.a7t` rda 93; `.a7te` xml 93; `.a7tinfo` filedb 93
  - `.bfg` filedb (7,885); `.brp` filedb (3,424); `.tmc` filedb (26,339)
  - `.cfg` xml (7,927); `.ifo` xml incl. short-close `</>` (10,206); `.prp` xml short-close (3,405)
  - `.fc` xml incl. control-bytes / bare-& variants (2,017)
  - `.ctt` ctt>filedb (52,547); `.fxo` filedb (56,832)
  - `.dds` (160,374); `.png` (979); `.rdm` 183/200 (23,790)
  - `.mem_bnk` filedb 5; `.out` xml 1; `.portraitcam*` filedb; `.xml` (415)
  - [PROVEN (tool output)] — src: Old docs/anno1800/audit/file-survey-2026-11-07/file-survey.md:27-33,54,75-76,97,105,127,151,174,214-215,240-244,247,270,301,344
- `.rdp` (307 files): 25/200 decoded. Most are not well-formed XML (invalid name chars `�`, `#`, control bytes, `<`), so there is no reader for the real format — [PROVEN (failure)] — src: Old docs/anno1800/audit/file-survey-2026-11-07/file-survey.md:272-279
- No reader (recognised by magic only):
  - shaders: `.fx`/`.fxh` (HLSL text), `.fxb` (DXBC)
  - `.pfx` post-effect text (`data/config/engine/posteffects/post/*.pfx`; e.g. `default.pfx` starts `renderta…`)
  - video and audio: `.bik`/`.bk2`, `.bnk`, `.wem`
  - `.ani` (RIFF ACON cursors)
  - `.json` (infotips, soundbanks, `data/config/scenedata.json`)
  - `.lua` (dlc intro sequences)
  - `.dat` (imageinfos) and `.db` (animations.db)
  - `.sp` (`data/config/game/2052503.sp`, magic `8D 01 00 00 00 00 2F 73`)
  - `.checksum` (32-B hex text)
  - `.bin` (street tables and `lang.lm.bin`)
  - `.ttc`/`.ttf` fonts, plus Python lib/test files
  - [PROVEN (no reader)] — src: Old docs/anno1800/audit/file-survey-2026-11-07/file-survey.md:10-26,45,55-75,100-104,130-151,187-193,201-207,229-235,293
- No-extension files (6,439): `data/config/defaultstamp/*` start `78 DA` (zlib; no reader in the survey); `data/ui/studio/generated/*` are PHX* files — [PROVEN] — src: Old docs/anno1800/audit/file-survey-2026-11-07/file-survey.md:10-16

#### Reader defects and reader facts
- Hex-form placement scales: 626 of 45,813 scaled placements ship their scale as a raw 24-hex-digit FileDB float3 (e.g. `0000803F0000803F0000803F`). The bytes are little-endian, so that value is (1,1,1). `IslandPlacementAssets.TryParseHexFloats` assembles the groups big-endian, giving `2.35e-41`. Other examples: `F135473F…` reads as −8.98e29 (correct 0.7781668) and `67E5A93F…` as 2.17e24 (correct 1.327313). On `moderate_3rdparty06_01` the reader gives −8.98e29…1.20e9 where the file carries 0.148…17.904 — [PROVEN (game data)] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:143-167
- Contradiction: the generated island report says "0 of the hex-form placements therefore decode differently from the bytes the game ships", while SCALE-CROSSREF says "All 626 hex-form placements decode differently". Both are recorded; SCALE-CROSSREF gives the worked bytes — [contradiction] — src: Old docs/anno1800/audit/islands/moderate_3rdparty06_01.md:627-634; Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:154-155
- A placement without `<Mesh><Scale>`/`<Prop><Scale>` gets `Vector3.One` (`IslandGameObject.Read`, `Floats.Scale ?? 1`); this applies to 47,382 objects. The old doc calls it the "engine's" default, but the cited code is the viewer's — [LEAD (old doc, unconfirmed in exe)] — src: Old docs/anno1800/audit/islands/moderate_3rdparty06_01.md:622-625; Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:46
- `IslandSceneLoader.ReadPropGrid` exposes only the largest prefix the parallel prop-grid arrays support, so short arrays are invisible — [LEAD] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:184-187
- A comment in `IslandPropInstance` claims three shipped islands carry non-finite scales. The audit found 0 non-finite prop scales over 2,181,668 instances (rotations not checked) — [contradiction; audit PROVEN for scales] — src: Old docs/anno1800/audit/SCALE-CROSSREF-2026-11-07.md:180-183
- RDA directory entry: two u64 sizes at `+528`/`+536`, equal on every shipped entry examined (`RdaDirectory.cs:36-39`; 57,294 entries of data0/data1). The block descriptor (`RdaDirectory.cs:22-29`) carries block compressed/uncompressed sizes. V2.2 header 792 B, directory entry 560 B, block descriptor 32 B. Check on data20: 792 + 1,876×560 + 151×32 = 1,056,184 = file length − member bytes — [PROVEN (game data arithmetic)] — src: Old docs/anno1800/audit/RDA-DATA-12-22.md:43-60
- `file.db` per-path fields `ArchiveFileIndex` and `LastArchiveFileName` (`GameFileDatabase.cs:288,295`) — [LEAD (viewer code)] — src: Old docs/anno1800/audit/RDA-DATA-12-22.md:119-120
- `RdaFileSystem.Merge` overwrites by path in load order, so the last archive in file.db order wins. This is the viewer reader's behaviour and matches `--find`/file.db — [PROVEN for viewer; engine rule INFERRED] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:24-26,408-409
- A reader that trusts only the RDA block flags hands zlib bytes to the renderer for `.a7m` sub-entries (`flags Compressed`) and for `defaultstamp` members — [PROVEN] — src: Old docs/anno1800/audit/RDA-DATA-23-33.md:455-461

### From old-docs extract batch-42

#### FileDB (tool formats/filedb.py)
- MAGIC = -3 (v3), MAGIC_V2 = -2, ALIGN = 8; version by i32 at len-4 when len >= 16, else v1 (heuristic, v1 has no magic) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:254
- v2/v3 trailer '<IIIi' at len-16 = {tags_off, attrs_off, alignment (must be 8), -version}; v3 adds '<II' {0, nodes+1} before it; v1 ends with '<I tags_off' after two v1 name tables — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:276
- Name tables v2/v3: u32 count, count x u16 id, count UTF-8 NUL-terminated names; v1: varint count, per name `name\0` + u16 id — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:281
- Node stream v2/v3: '<iI' {size, nid} 8 B; v1: '<H' nid; nid 0 closes; nid < 0x8000 tag; nid >= 0x8000 attribute, payload size bytes padded to 8 (v2/v3) / varint size unpadded (v1); no array type (repeated tags) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:298
- All FileDB name strings UTF-8; attribute payloads untyped (consumer decides; MaterialSetFileName UTF-16LE) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:287
- Every shipped `.a7minfo` is FileDB v1; old viewer audit read all 301 (300 PASS + fixture finding) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:832
#### DDS
- DDS header: height,width u32 at 12; mip count u32 at 28; DXGI u32 at 128 iff bytes 84..88 == 'DX10'; BC7 DXGI 98, BC7_SRGB 99 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:368
- BC7 is the largest shipped class, 87,564 files (cites ANNO1800-05-TEXTURES-DDS-PNG.md) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:834
- Texture reference resolution in tool: literal -> `<stem>_0<ext>` -> `<stem><ext>` over .dds/.png/.jpg; 117/1800 refs name .psd, disk holds `_0.dds` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-FORMATS.md:448

### From old-docs extract batch-43

#### FileDB primitive family
- 0x1400b1f40 = field name -> u16 field id: FNV-1a 64-bit over the UTF-16 name bytes (offset basis 0xCBF29CE484222325 at 1400b2024, prime 0x100000001b3 at 1400b2033, loop 1400b2040/2044/2047), then map lookup 0x1400b2ac0 (call at 1400b205a); 0xFFFFFFFF = absent; id = *(u16*)(entry+0x30) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:35
- 0x1400b2ac0 = hash-map lookup by (name, hash), result compared against map end [RBP+0x10] — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:36
- 0x14009c350 = select chunk by tag id: walks nodes comparing *(short*)(node+0x10)+4, pushes match onto vector at +0x88, +0x78++; it does NOT select by name (earlier note corrected) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:37,163
- 0x140099350 = select chunk by name: string ctor 0x14004f950 (call 140099366) -> name->id 0x1400b1f40 (call 140099374) -> same walk; reads map at doc+0x48 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:38,157
- 0x14009da60 = read/write UTF-16 string field: read arm name->id->chunk 0x14009c2d0 -> FUN_1400516e0(str, chunk+2, *chunk>>1); chunk is {u32 size; bytes}; write arm 0x140098e50(...,len*2,...); uses map at doc+0x50 (field names) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:39,158
- 0x140099f60 = read/write float/vector field: chunk size 8 -> float2 copy from chunk+2, 0x10 -> 16-byte branch; absent -> *param_3 = param_4 (caller default) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:40
- 0x140099860 = read/write u16 field: 14009987e CMP byte [RCX+0x40],0 selects direction; read needs chunk size 2, copies (short)piVar3[2]; else *param_3 = param_4 (code default, source of reader-code-defaults.tsv) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:41
- 0x140090960 = named-field accessor, direction from +0x91 (140090983 CMP byte [RCX+0x91],0); read arm walks field list at [RCX+0x20], byte compare, then 0x14008bb90 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:42
- 0x140098f20 = WRITER emit tag (name->id 0x1400b1cc0, writes (u64)id<<32 at param_1+0x58, +0x70 += 8); 0x140098ec0 = FileDb_WriteEnd writer — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:22,43
- Field ids are FNV-1a 64 truncated to the u16 in the map; CRC-32 is the Phoenix UI registry hash, not FileDB — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:47
- Missing-field default is the caller's param_4 per call site, not zero — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:50
- Archive object +0x40 selects read vs write for field readers; +0x91 for the named accessor — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:54
#### FileDB record stream (dialect A) and tag parser 0x140098b30
- 0x140098b30(doc, buffer, size, header, outVector): u16 tag at cursor; tag>=0 -> 2 bytes, no payload; tag<0 -> length via FUN_1400b2f00; output record header {u32 len, u16 tag, u16 0} + payload zero-padded to 8 from zero buffer 0x1462bc1e8; tag 0 pops chunk; node linked at parent+0x18/+0x20, child count parent+0x28; depth cap 10,000; refused when *(int*)(header+0x14) != -1 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:59-76
- Shipped gamedata.data (moderate_3rdparty06_01.a7m, 685,240 B) first records: {len4,tag 0x8001}, {0,0x0002}, {0,0x0003}, {22,0x8002 "Moderate_01"}; no file header — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:80-92
- Byte-exact decode: 3,621 records, region 0..0xA6D28 (683,304 B) == u32 at size-0x10, 0 bad headers; tag<0x8000 length 0 in 2,515/2,515; tag>=0x8000 length>0 in 1,106/1,106 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:97-112
- Dialect-A trailer: [n-16]=record end, [n-12]=name-table offset, [n-8]=8, [n-4]=-2; table = u32 count, u16 ids[count], then count NUL-terminated UTF-8 names in same order; measured count 34 at 0xA7308, GlobalAmbientName index 4 -> id 0x8002 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:118-132
- Open: decompiled 0x140098b30 reads a short where the framing says u32 first field; not blocking — [UNKNOWN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:134
- CONTRADICTION: §1a/§1 says dialect A is {u32 len,u16 tag,u16 0} 8-byte framing; §9 says 0x140098b30 reads u16 tag + LEB128 varint length and the 8-byte {u16 tag,u32 len,u16 pad} is only the internal stored record. Record both — [INFERRED] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:90,2237-2241
#### FileDB name tables
- 0x14009bf10(map, mapArg, cursor) reads per-document name->id table: varint count via 0x1400b2f00, count >= 0xf0001 rejected; then UTF-8 NUL name + u16 id, inserted via 0x14009e0e0, id at entry+0x30; returns advanced pointer — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:140-147,2287
- 0x140099120 reads u32 at size-4, calls 0x14009bf10 twice (doc+0x48+8 = element names, doc+0x50+8 = field/attribute names); validates trailer end-8 (-3) and end-0x10 (-2), sets +0x40=1, +0x70=size, then 0x140098b30 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:150-158,441-443
- Field ids are not compiled in; each document ships its own two name spaces — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:149,160
#### Dialect B (tag/varint document)
- u16 tag; <0x8000 marker (0 ends chunk); >=0x8000 LEB128 varint length (0x1400b2f00, up to 10 bytes) + payload; layout [0,T1) records, T1 name table A (root), T2 name table B (attributes), end-4 u32 == T1 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2233-2289
- Byte tests EXACT on 6 samples: 0x0.tmc 21,615 B/7,174 rec (3+5 names); island gamedata.data 53,654/1,080 (72+24); colony01_s_02.a7tinfo 731/167 (7+6); barrel_pile_small_01.bfg 41/4 (1+1); umbrella_01.brp 129/12 (3+3); colony03_d_01.a7minfo 641/55 (6+8) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2250-2301
- Name tables: .tmc A Meshes(2)/map(3)/GroundObjects(4), B Vertices/Indices/UsedMaterialBits/height/width; .brp Prop/ProbeGrid/Data + VoxelSizeRS/GridOriginRS/Dimensions; .bfg Config/ConfigType; .a7minfo VersionList/Version/SlotObjects/ObjectMetaInfo/MapSource/ActiveMapGrid + FileVersion/SourceMap/FileTypeName/ActiveMapRect/bits/y/x/MapSize; .a7tinfo Config/Element/RandomlyPlacedThirdParties/MapTemplate/Type/TemplateElement + Size/Position/PlayableArea/ElementCount/ElementType/id — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2264-2312
- Payload tag 0x8000 has no name in any sample (sentinel) — [INFERRED] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2314
- Tag payload semantics belong to consumers 0x141ddbe80, 0x141dd6890 — [UNKNOWN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2320
#### FileDB document chain (file.db, gamedata.data)
- 0x1400e0db0 DB initialiser (.pdata 0xe0db0..0xe12d1): maindata/file.db 0x1450551f8 (site 0x1400e0e0d), maindata/checksum.db 0x1450551c8 (0x1400e0e7a), maindata/benchmark.rda 0x1450552e0 (0x1400e0f1d), data/config/export/... 0x1450510f0/0x145055280/0x145055220 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:183,431-433
- Raw scan correction: file.db UTF-16 at 0x14505520A, checksum.db UTF-16 at 0x1450551DA (no direct code ref); file_h.db exists in neither ASCII nor UTF-16 (composed); benchmark.rda absent as literal (contradicts the 0x1450552e0 row) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:500-505
- 0x14007d2a0 file.db reader -> 0x140079700 open/index, 0x1400982f0 document ctor, 0x14009c4b0 read, 0x140099120 parse; field ArchiveMap (built from immediates; string pool 0x145050530) looked up by inline FNV-1a64 (mask +0x38, buckets +0x20, strcmp, u16 id entry+0x30) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:434-449
- 0x14009c4b0 = rdsdk::CInOutBinary::ReadFromFile: stream 0x14009deb0/0x140074790, size via vtable+0x30 (=0x140075720), resize 0x140092240, read 0x140074e00; failure log 0x145050dd8, source path InOutBinary.cpp 0x145050e00 line 0x813 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:436-440,485
- 0x14072f230 opens gamedata.data: name 0x1450dda78; path join FUN_140057310/14004e7f0/14004e610 (sep 0x145050580)/1400923e0; doc ctor 0x1400982f0; read 0x14009c4b0; size>=4 -> 0x140099120; register 0x14088f4e0 with manager 0x1400ea2a0; two maps 0x1400b18b0 (buckets 1 and 0x8000, alloc 0x98); vtable+8 finalise; dtor 0x140098580 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2161-2191
- Wave-1 roles: 0x1400982f0 doc ctor (+0x40 read flag, +0x48/+0x50 maps); 0x140098930 post-parse; 0x14009e0e0 name-table insert; 0x14009f700 archive mount; 0x14007c870 archive member ctor (0xa8-byte entry); 0x140079700 file.db open/index — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2007-2014
#### RDA archive
- Magic "Resource File V2.2" at 0x145050360, load sites 0x140076df8, 0x14007e8fb, 0x140080124 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:173-176
- 0x140076d80 RDA header reader: vtable+0x18 read of 0x318 (792) bytes into +0x98; magic compare FUN_14004e8b0; on match param_1[0x80]=param_1[0x75]; returns 0 on bad magic — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:180
- 0x14007e480 mount/enumerate: member records stride 0x230 (560 B); name UTF-16 +0x000, offset +0x208, stored size +0x210, unpacked size +0x218, mtime +0x220; compression class (flags&0xf)==0; nested RDA detected by reading 0x104 bytes at offset and comparing to magic (FUN_1443f7b00); mount FUN_14009f700(param_1+0x28); failed nested log 0x14504fff0/0x14504ffa0 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:193-204
- 0x14007fd40 third magic site, 350-line body, not yet read — [UNKNOWN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:182,208
- Reference tool rda.pyc: FILE_PATH_BYTES=520, FLAG_COMPRESSED=1, ENCRYPTED=2, CONTIGUOUS=4, DELETED=8, V1_HEADER=260, LCG mul 214013 inc 2531011 (XOR keystream), V2.0/V2.2/V1.1 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-MODULE-INVENTORY.md:236
- rdsdk::CZipArchive::Open 0x144c1b650 (+0x40=2, vtable[+8] stream, FUN_1400cfbb0) and ExtractFile 0x1400ce6d0: zip-shaped containers (.a7s saves, mod overrides), separate from RDA — [PROVEN] (role of mod overrides INFERRED) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2123-2124,2145-2150
#### DDS
- 0x141db9090 DDS reader: cmp [rdx+8],4; cmp [rcx],0x20534444 at 141db90f7; needs >=0x80 bytes; copies 128-byte header; DX10 when fourCC 0x30315844, dxgiFormat at +0x80 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2043-2061
- Related: predicate 0x141fa3710, third check 0x141fcd480, writers 0x141c89cd0, 0x141fc9edb, 0x141fcce2b (emit magic + 0x7c) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2063-2065
- Sample 4,010/160,374: 0 bad magic, 0 header!=124, 0 zero dims; 860 non-POT; fourCC DX10 2,157, DXT1 1,816, BC4U 33, DXT5 3; DX10 dxgiFormat 98 (BC7_UNORM) 2,157/2,157 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2067-2078
#### CTT
- 0x141dcf910: size>7 and magic 0x5454435f "_CTT"; resize to u32 at +4 (unpacked size); decompress FUN_140166520 from +8; post-process FUN_141dd11e0; writer 0x141dd2540 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2085-2097
- Sample 1,314/52,547: 0 bad magic/short/zero size; 94,113,874 B -> 492,708,032 B (5.2x), consistent with zlib — [PROVEN] (zlib INFERRED) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2099-2100
#### RDM
- Writer 0x144288360 writes "RDM\x01" (0x14d4452) and qword 0x14 at +4; reader magic site 0x14fa624f1 in obfuscated .text1 — UNVERIFIABLE; sample 595: version 1 in 595/595 — [PROVEN] writer / [NOT FOUND] reader — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2104-2107
- 1x1_water_plane.rdm header: "RDM\x01", version 20 (0x14), 0, vertex count 4, 0x1c, mesh count 1 (834 B) — [INFERRED] field names — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1524-1536
- Reference tool rdmio: RDM_MAGIC b'RDM\x01\x14\x00\x00\x00', HEADER1_OFFSET=28, VERTEX_POINTER_INDEX=3, INDEX_POINTER_INDEX=4; rdmread TYPE_SIZES=(1,1,2,2,4,4,2,4,8,4), LETTERS 'PNGBTCWI', NO_INDEX=0xFFFFFFFF; rdmfix META_SIZE_NEW=92 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-MODULE-INVENTORY.md:238-239,319
#### PNG / image sniffer
- 0x141fa3710 dispatches on first 4 bytes: 0x474e5089 PNG -> 0x141fa4590/0x141fa4860; 0x1312f76 unidentified -> 0x141fa5020; DDS returns 0; FUN_141f9ead0 probe; no stbi/libpng strings (own decoder) — [PROVEN] (own decoder INFERRED) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:520-530
- PNG decoders call decode entry 0x141f8eb10 (width/height/pixels); chunk loop not decoded (979 files) — [UNKNOWN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2462-2464
#### PseudoXML
- CDATA binary leaf 0x14008dfe0: write "CDATA[" (0x145050a04, 6) + u32 len + payload + "]" (0x14504d394); read sets +0x88=1, +0x84 += 4+len; direction from +0x48 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:534-548
- Escape table 0x14005cee0 via FUN_1400505e0: & -> &#38; (0x14504d368), < -> &#60; (0x14504d370), > -> &#62; (0x14504d378), [ -> &#91; (0x14504d380), ] -> &#93; (0x14504d38c) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2329-2342
- String accessor 0x14008a830: +0x91 direction (same as FileDB 0x140090960); write escapes via 0x1400505e0 / 0x14008b060; read converts via 0x14008a330 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2344-2357
- Layer located in 0x14008a000-0x14008f000; writers 0x14008b280, 0x14008ce60, 0x14008d290, 0x14008e0c0, 0x14008e6d0, 0x14008e840 emit "</>"; engine tag/attribute walker NOT pinned — [NOT FOUND] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2327,2394-2397
- Population grammar test 24,643 files: .ifo 10,206/10,206, .cfg 7,927/7,927, .prp 3,405/3,405, .a7me/.a7te 351/351, .rdp 40/307, .fc 2,001/2,017, .xml 331/415, .html/.svg 1/13; total 24,262 (98.5%), 19,278,427 elements, 2,210,642 attribute values, depth 941; failures are CDATA binary payloads or real HTML/SVG — [PROVEN] (viewer-side parser) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2364-2390
- CONTRADICTION: §12 says PseudoXML 24,635/24,643 proven vs §10.4 24,262 — [UNKNOWN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2380,2458
#### .fxo (compiled shaders) define table
- .fxo is dialect-A FileDB; first section define table: tag 0x0001 opens, 0x8001 name UTF-8, 0x8002 value, 0x0000 closes; sample AA_SAMPLES=1, DIRECTX11, DISABLE_EYE_ADAPTATION=1, DS_VERSION=50, DX_VERSION=110, FX_VERSION=50 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2402-2413
- 285-variant sample: 468 distinct define names; TERRAIN_BAKED_TEX_SIZE=512 present in all 288 variants each of terrain, terrain_arctic, terrain_africa (864) and no other effect; PARALLAX_ENABLED, SELF_SHADOWING_ENABLED are bare flags — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2415-2438
- "20 / 7 / 3 / 1.5" parallax/self-shadow numbers in older text are unattributed; do not use — [UNKNOWN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2439-2442
- RDEF parse: 24-byte cbuffer entries, 40-byte variable entries; 182 precompiled .fxo, 87,164 rows, 24 cbuffers, 214 distinct (cbuffer,var,offset,size); outputs data/PRECOMPILED-SHADER-CBUFFERS.tsv, PRECOMPILED-CBUFFER-LAYOUT.tsv (cite research/anno1800/old-docs/readers/data/...) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:323-362
- 0x141eecb50 rd3d::CPostSequenceCompiler::ParseDefinesString: splits on space, '=', ',' — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2126,2154
#### Coverage of readers
- Of 442,067 files / 75.1 GiB: PROVEN reader 333,419 (75.4%, 58.1 GiB); LOCATED not decoded 24,769 (PNG, RDM); EXTERNAL library 75,507 (Wwise, Bink, Python, exe/dll); other 8,372 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2450-2455
- CONTRADICTION: census file says PROVEN 252,464 files (57.1%) / 49.2 GiB (65.5%) — [UNKNOWN] — src: Old docs/anno1800/readers/MAINDATA-CENSUS-2026-11-27.md:12
#### Assert-string name index
- Harvest: 397 source paths D:\Projects\Anno7\Source\..., 2,726 class/method names, 1,354 log messages, 69 path templates (data/ui/studio/generated/{} at 0x1454CFBF8), 58 EFT_/MT_/ST_/ET_ constants, total 4,604 (data/ENGINE-NAMES.tsv) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:370-377
- LEA site scan: 4,405 names with code site, 7,227 LEA sites, 6,190 followed by call, 164 consumer functions; biggest consumers 0x140130700 (1,789) and 0x140147040 (1,186) are assert/log machinery — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:385-400
- Wave-1 attribution withdrawn: 0x14005e6c0 formatting helper, 0x14006d660 +0xf8 guarded stub, 0x140130700 log sink (FUN_141fa5d10(...,5,0x20) + FUN_1401310e0), 0x140132260 allocs 0xe0 and calls sink — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:456-467
- IO cluster source paths: RDSdk\IO\InOut.cpp, InOutBinary.cpp, InOutJson.cpp, File\ZipArchive.cpp, ZipUtils.cpp, PictureLoader\EXRLoader.cpp, ImageFunctions.cpp, RenderEngine\Common\Terrain\StreamedTexture.cpp — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:406-415
#### MATERIAL serializer and shader-parameter block
- 0x141ec99b0 parameter block: vector of 0x40-byte entries, name entry+0x20 via 0x141eccda0, typed value 0x141ecd7f0; flag (param_1+0x70)>>5&1 = DisableReviveDistance (0x14520df58) — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2483-2490
- ADJUST_TO_TERRAIN_HEIGHT (0x1451eab50) is a shader-parameter name in this block, not a MATERIAL field; VERTEX_COLORED_TERRAIN_ADAPTION and TerrainAdaption are not image strings — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2505-2509
#### Lake property serializer
- 0x14105e000: LakeType -> lake+0x14 default 0 (FUN_140099a40); WaterColor (0x145128740) -> +0x18 default 0xFF0A5596 (FUN_1400997c0); RenderFlags (0x145127b10) -> +0x1c default 3; read arm takes default from document schema record (*piVar4==4 -> piVar4[2]), per file; second confirmation after FUN_140da6080 — [PROVEN] — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:1301-1322
#### Effect factory
- 0x14160a920 effect factory (EFT_PARTICLE), .rdp particle loader — [PROVEN] (role) — src: Old docs/anno1800/readers/ENGINE-READERS-CATALOG.md:2015
#### Reference-tool readers (leads)
- filedb.pyc: three layouts told apart by tail; MAGIC=-3, MAGIC_V2=-2, ALIGN=8; used for .a7m members gamedata.data/rd3d.data/.a7minfo and .tmc — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-MODULE-INVENTORY.md:234,397
- rdp117.pyc BLOBS P_Starts/P_Ends/P_Materials/T_Positions/T_Rotations/T_Scales/T_Colors, FRAME_TIME_MS=33.333336, MAX_FRAMES=256, MAX_MATERIALS=8 (Anno 117 .rdp) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/preview/PREVIEW-MODULE-INVENTORY.md:241

### From old-docs extract batch-45

#### R. The engine's own water readers and loaders (Anno 1800, 2026-11-24)
- Found from the exe without a JVM: every water-related string (555) → the `LEA` sites that load it (632) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9345
- → the `.pdata` function each sits in (299 functions), then the full field list of the key functions — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9346
- (`ghidra.ps1 whereis --func <addr>`). Each row below is the function, from its instructions. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9347
- R1. Ambient reader `0x141c70b20` — the `<Water>` block, 11 fields, in this order.** One serializer reads — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9349
- the whole ambient document; inside `Water` (open `0x141c71395 → 0x14008c250`, close `0x141c7148f → — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9350
- 0x14008b280`): `WaveAmplitude`, `WaveChoppiness`, `WaveSize`, `WindDamping` (float, `0x140090960`), — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9351
- `WaveSeed` (int, `0x1400903e0`), `ViewDepth` (`0x141c71418`), `LightDepth`, `Absorption`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9352
- `CausticsIntensity` (float), `WaterColorDeep`, `WaterColorShallow` (colour, `0x141c240f0`). Shipped data: — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9353
- 89 `AmbientArea` documents carry them (e.g. `ViewDepth` 11.1, `LightDepth` 8.8, `Absorption` 5.2, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9354
- `WindDamping` 0.28). **`ShallowWaterDepth` is not read here and has no string anywhere in the exe**; no — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9355
- Anno 1800 ambient file holds it (the viewer's `AmbientWater.cs`/`WaterSettings.cs` read it for 117). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9356
- The same function reads `GlowBrightness` and `NightGlowBrightness` (`0x141c7155b`, `0x141c71571`, float): — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9357
- the profile constant `GlowBrightness 4.59479` ("measured live, writer not recovered") is the engine's — [SUSPECT (capture)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9358
- value after this field, not a free constant — the step from the read field to `cbPerFrame+0x12C` is the — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9359
- next trace (`stores`/`callargs` on the per-frame packer), and until it is traced the constant stays as is. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9360
- R2. Water texture loader `0x141ec3510` — 9 fixed engine paths (UTF-16), in this order:** — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9362
- `data/graphics/effects/water/caustics.dds`, `.../water/foam01.psd` (→ `cWaterFoamMap`), — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9363
- `data/graphics/effects/noise/perlin_noise.dds`, `data/graphics/effects/environment/rainsplash2_bump.dds` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9364
- (→ `cWaterRippleBumpMap`), `.../water/duckweed.psd`, `duckweed_norm.psd`, `algae.psd`, `algae_norm.psd`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9365
- `particles_spray2.psd`. These are engine-named, so loading them by these paths is the engine's rule. The — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9366
- viewer names only `foam01`; `caustics.dds`, `perlin_noise.dds`, `rainsplash2_bump.dds`, `algae*` and — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9367
- `particles_spray2` are not loaded for water. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9368
- R3. Other water code, by function:** — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9370
- | function | role (from its strings) | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9372
- | `0x1402922e0` | island world grids: `Water`, `RiverGrid`, `AirBlockerGrid`, `FogOfWarGrid` (`0x1402b66a0` reads each) | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9374
- | `0x141e423e0` | inland water binds: `cInlandWaterClusterFlowTex`, `cWaterDuckweed(Norm)Map`, `cWaterAlgae(Norm)Map`, `cbInlandWater` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9375
- | `0x141ec2550` | ocean binds: `cWaterInfoMap`, `cPhysicalWavesMap0/1`, `cSmallWaveDisplacementMapXZ/Y`, `cLargeWaveDisplacementMap`, `cSmall/LargeWaveGradientMap` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9376
- | `0x141dedaa0` / `0x141ded750` / `0x141def950` | `underwater.xml` loader, `underwater_builder.fx` builder, underwater shading binds (§S5–S6) | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9377
- | `0x141c398e0`, `0x141d157b0`, `0x141daa620` | FFT resources and defines — generated at run time (class 9) | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9378
- | `0x141ec3b70` | `RT_WATER_PARTICLES_MAP_*` render targets (generated) | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9379
- | `0x141c389b0` | pass names: `Ocean water rendering`, `Render Inland Waters`, `Physical waves simulation`, `Inland Water SSR`, … | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9380
- Wave textures `waves_small_xz.dds` / `waves_small_y.dds` are UTF-16 strings at `0x1451f6580` / `0x1451f64d0`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9382
- with a per-slice template `waves_small_xz_%02u.dds` at `0x1451f65e0` that the viewer does not use yet. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9383
- `underwater_heightmap_quarter_0.dds` is **not** an exe string (the profile's path is not the engine's). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9384
- R4. The viewer switched to the engine's water inputs (2026-11-24).** — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9386
- `src/IslandEditor.Viewer/Water/EngineWaterTextures.cs` holds the 13 engine-named water textures (each — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9387
- with its UTF-16 string address and load site) and resolves them by the engine's name rule (named file, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9388
- else `<stem>_0.dds`, `FUN_141ec11f0`/`FUN_141ebca50`). The six literal paths the renderer had — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9389
- (`Dx12Viewer.Water.cs`, `Dx12Viewer.OceanFft.cs`) now come from it; `foam01.psd` → `foam01_0.dds` and — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9390
- `noise01.png` → `noise01_0.dds` resolve by the rule instead of being hand-written `_0.dds` names. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9391
- Every engine water texture no viewer pass binds is printed as `RenderOmission water.engine.<name>` with — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9392
- its exe evidence: `caustics.dds`, `rainsplash2_bump.dds` (`cWaterRippleBumpMap`), `duckweed`, `duckweed_norm`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9393
- `algae`, `algae_norm`, `particles_spray2` — all seven ship; binding them is the next renderer work. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9394
- `AmbientWater.Parse` prints any `<Water>` field nothing reads (deepseek's census found a 30-field legacy — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9395
- block in `local/screenshot_earth_bob.xml`); the engine's reader reads 11 and ignores the rest too. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9396
- `GameProfiles.Anno1800` `UnderwaterHeightMap` is now null (NOT FOUND): no exe string names — [NOT FOUND] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9397
- `underwater_heightmap_quarter_0.dds`; only the reference audit used it, and the water pass already reports — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9398
- the missing input as `water.patch.underwater`. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9399
- Ambient water: `AmbientWater` already reads all 11 fields of R1 from the island's own ambient document — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9400
- (89/89 local documents carry `<Water>`, deepseek's census `docs/anno1800/engine/WATER-AMBIENT-CENSUS-2026-11-24.md`). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9401
- Check: `moderate_l_01` renders (DX12, 320×180); its log shows the six bound textures resolved through the — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9403
- table and the seven unbound ones reported. Tests 563/565 (the 2 failures are the out-of-tree Agility tests). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9404
- R5. What the engine does with the seven textures the viewer does not bind (shipped shader sources, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9406
- `data/shaders/fx/water_ocean.fx`, `water_inland_water.fx`, `data/shaders/include/functions_water.fxh`).** — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9407
- | texture | use in the shipped shaders | verdict | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9409
- | `caustics.dds` | the `cWaterCausticsMap` code is commented out (`functions_water.fxh:173-194`); live caustics are computed (`CalculateWaterCausticIntensity`, `:104`) | loaded, never sampled — not binding it matches the game | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9411
- | `algae.psd`, `algae_norm.psd` | `ComputeAlgae` and all its calls commented out (`functions_water.fxh:283-291`, `water_inland_water.fx:546-563`) | loaded, never sampled — matches the game | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9412
- | `rainsplash2_bump.dds` | `ApplyRainRipples` samples it only when `cRainDensity > 0` (`functions_water.fxh:250-275`, `RAIN_RIPPLES_ENABLED`) | the viewer has no rain state, so the engine's branch would be skipped too | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9413
- | `particles_spray2.psd` | not in the water surface shaders | a spray particle texture | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9414
- | `duckweed.psd`, `duckweed_norm.psd` | **live** in `psLake` (techniques `LakeDefault`, `SwampDefault`): `ComputeDuckweed` (`functions_water.fxh:295-300`, coverage `waterInfos.b`), lit with the normal map (`water_inland_water.fx:568-579`); `psRiver` has none | **the real gap** — lakes and swamps only (`EditorObject/.../Lake` in 6 shipped island documents) | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9415
- The viewer prints each verdict on its `RenderOmission water.engine.<name>` line. Closing the duckweed gap means — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9417
- either porting the `psLake` duckweed block into the viewer's lake shading or running the shipped compiled lake — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9418
- shader; neither is done. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/water/ANNO1800-WATER.md:9419
