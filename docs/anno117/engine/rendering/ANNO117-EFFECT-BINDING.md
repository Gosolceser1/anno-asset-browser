# Anno 117 - effect binding (.fxo root signatures, bindings, DXIL)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. What the file holds](#1-what-the-file-holds)
- [2. Root signature (PROVEN)](#2-root-signature-proven)
- [3. Names and registers](#3-names-and-registers)
- [4. Constant-buffer layouts](#4-constant-buffer-layouts)
- [5. Viewer status (2026-12-09, one island: celtic_island_3rdparty_trader_01)](#5-viewer-status-2026-12-09-one-island-celtic_island_3rdparty_trader_01)
- [6. Post-effect values (Anno117.exe)](#6-post-effect-values-anno117exe)
<!-- contents: end -->

**Which viewer.** Names like `Dx12Viewer`, `RO-...` and files ending in `.cs` belong to the old viewer (IslandEditor), which is not in this project.
What does that work today: `rust/render/src/bloom_117.rs`, `rust/render/src/grade.rs`, `rust/render/src/eye.rs` (section 5 is wholly of the old one).

> **Older build.** Addresses here are those of the Anno 117 exe with SHA-256 `12C74B5C...`, unless marked *installed*; `tools/Anno117.exe` and its database in this text mean that one too. Since 2026-12-25 `tools/Anno117.exe` in this project is the installed game (`4FCB96B3...`): look the code up again there before you use an address (AGENTS.md, section 7).

How Anno117.exe turns a shipped `.fxo` (DX12 node schema, DXIL blobs) into a D3D12 root signature, and how
the viewer reads it. Decoded 2026-12-09 for the post chain; the rule applies to every 117 effect. 1800 differs:
its `.fxo` stores the D3D12 parameters directly (`RootSignature/Parameters`).

## 1. What the file holds

`Techniques/None` (one per file, named) holds:
- `RootSignature{RootFlags, GlobalTableIndex}`
  - `DescriptorTables/None{None=key}/None{Visibility, NumDescriptors, Ranges/None{None=kind}/None{EntryOffset, NumDescriptors}, Entries}`
  - `RootConstants`
  - `BindlessTables`
- `Passes/None` holding:
  - `Shaders/None{Name, SourceHash}`;
  - `StateBlocks{StateBlockName0..}`;
  - `ConstantBuffers` / `ConstantsSRV` / `ConstantsUAV` / `GlobalsSRV` / `GlobalsUAV`, each entry carrying `ShaderBinding{TableIndex, TableOffset, RangeIndex, RangeOffset}`.

No register or space is stored anywhere. Dump any container with
`SequenceCore --fxo-tree117 <game> <archive path>`; that dump also prints each blob's PSV0 registers.

## 2. Root signature (PROVEN)

| Step | Function | Rule |
|---|---|---|
| serializer | `sub_1423cc120` | range value record: `EntryOffset` at +0, `NumDescriptors` at +4 |
| serializer | `sub_1423cc1d0` | table: `Ranges` +0, `Entries` +0x18, `Visibility` +0x30, `NumDescriptors` +0x34, `Flags` +0x38 |
| serializer | `sub_14a482f60` | root: `RootFlags`, `DescriptorTables`, `RootConstants`, `GlobalTableIndex`, `BindlessTables`, `UseStaticSamplers`, `m_UseMaterialIndexRootConstant` |
| per pass | `sub_1423806c0` | each table becomes (kind, NumDescriptors) pairs in file order, plus the table's visibility. `EntryOffset` is not used. Tables are passed in file order. |
| kind map | `sub_142390730` | kind becomes (class, sub-kind): 0→(0,4) 1→(0,0) 2→(0,3) 3→(0,2) 4→(0,1) 5→(0,6) 6→(1,0) 7→(1,3) 8→(1,2) 9→(1,1) 10→(0,5) |
| ranges | `sub_144991610` | `RangeType` = CBV (2) for sub-kind 4, SAMPLER (3) for sub-kind 5, otherwise the class (0 SRV, 1 UAV). Offset = APPEND. Base register = running sum of the table's earlier counts. |
| serialize | `sub_144994620` | `RegisterSpace` = the table's position in the list. Root constants come first (32-bit constants, register = index, space 0x400). Graphics flags = `0x1` + `DENY_*` for every stage no table is visible to (start 0x3e; visibility v clears bit `1<<v`, 0 clears all). Calls `D3D12SerializeRootSignature` v1.0. |
| cache | `sub_14a4de8d0` | caches by hash. Root kind from flag bits: 1→0, 2→1, 4→2. That these flags are the file's `RootFlags` is INFERRED. |

Check against `posteffect_resolve_darken` (PSV0):
- VS: `b0 space0`.
- PS: `b0 space0`, `b0 space1`, `t1..t3 space1`.
- The rule gives table 0 (space 0): CBV b0..5, SRV t6..54, SRV t55..72, UAV u73..74, u75, u76.
- It gives table 1 (space 1, pixel only): CBV b0, SRV t1..3.

Viewer: `FxoRootSignature117` (Formats/Effects), used by `FxoDocument.ReadTechnique` for the 117 schema.
What it does not yet build is listed in `FxoTechnique.RootSignatureUnread`: root constants, bindless tables, and non-graphics roots. Static samplers: see §6.4 (`ShippedPipelines.EngineStaticSamplers117`).

## 3. Names and registers

Because base register = running offset and space = table index, a binding's register is its `TableOffset`
and its space its `TableIndex`. This follows from §2; the binding code itself is not traced.

## 4. Constant-buffer layouts

Each `Global/Local/TemplateConstantBuffers` entry carries `Name`, `Size` and `Constants/None/Desc{Name, Type, Count}` in
declaration order, with **no offsets**.

- **Type codes:** matched in the shipped data, the `.fxo` Type code against the same name's declaration in the shipped
  `data/shaders/include/*.fxh`: 01 float, 02 float2, 03 float3, 04 float4, 05 int, 09 uint. 0E/0F are resources.
- **Offsets:** they follow the HLSL packing rule, and the packed end rounded to 16 must equal `Size`. Check: `cbPostEffect`
  packs to 0x70, the stored size.
- **Viewer:** `FxoConstantLayout117`, exposed as `FxoDocument.ConstantBuffers117`. A buffer with an unmatched code or a size
  mismatch goes into `ConstantBuffers117Rejected`.

## 5. Viewer status (2026-12-09, one island: celtic_island_3rdparty_trader_01)

| Piece | Status |
|---|---|
| finding the variant | `LoadSingleVariant117` over `FxoIndex117`. The global build is chosen by a printed viewer rule. |
| root signature | EXACT per §2 (graphics, tables only). D3D12 accepts it; the debug layer reports no errors. |
| vertex input | from DXIL `ISG1` (`DxilShader.ReadInputs`) |
| binding names | per §3, from the pass bindings. Table CBVs written: `cbPostEffect`, `cbPerContext`. |
| cbuffer layouts | per §4 |
| `cPostGlobalColor` | the scene colour. The binding is INFERRED from the name. |
| `cPostGlobalAlpha` / `cPostGlobalStencil` | MISSING (null views, reported) |
| cbuffer values | `cbPostEffect`: `cDarkeningFactor`, `cUsedLUTTextures`, `cLUTWeights` **[Job 199, 2026-12-29: installed writer of cUsedLUTTextures/cLUTWeights is 0x1425bafe0 (called from 0x1425b6ae0), not old sub_1425b9e90; see "Job 199".]** (§6.2, §6.3). `cbPerFrame`: 9 of 160 fields written (§6.5); the rest stay 0 and are counted in the log (`RO-FRAME117`). The file-level cbuffers are bound by their `GlobalBinding` (table, offset). |
| post-effect switches | §6.1. The chain ResolveDarken → ColorGrade → Tonemap runs. |
| static samplers | §6.4: s0..s12 from the exe table. The address/filter meaning is PROVEN; the D3D12 translation is INFERRED. |
| result | The post chain outputs the tone-mapped scene (back buffer 0.45/0.47/0.47 for scene colour 1.28/1.48/1.56). The frame is still one flat colour, because the 117 scene renderer (Deferred117) is not built: the scene colour itself is uniform. |

## 6. Post-effect values (Anno117.exe)

### 6.1 Flags

- **Names and bit order:** `sub_1425b8580` registers 13 flag names into post renderer +0xce8.. (slot order): cBlur, cDof, cMotionBlur, cColorize, cWorldEnd, cRadialBlur, cVignette, cFishEye, cMirage, cHeat, cTiltShift, cColorGrade, cToneMap.
- **Per frame:** `sub_1425b9e90` sets flag i to 1.0 when bit i of `~[+0xda4] & mask` is set.
- **Mask:** `[[+0x3dc8]+0x3608]` (`sub_1425b5990` 0x1425b5a89).
  - It is 0 at session start (`sub_142428010`).
  - Gameplay commands 0x168 and 0x16a set or OR bits (`sub_1422db4f0` / `sub_1422db620`). Their callers pass 0x4, 0x10, 0x20, 0x80, 0x100 and 0x400; none passes 0x1000 (cToneMap).
  - `sub_142473910` sets bit `[0x142473c74]` (11, cColorGrade) while a colour-grading LUT entry is active.
- **cToneMap is not a mask bit:** 0x1425ba885..0x1425ba8c3 set it to (engine `[0x147469840]+0x3c0 == 0`), then to 0 when `[[0x1472e1a40]+0x1e8]` is set.
  - Engine +0x3c0 is 0 from the constructor (0x1422b535c), is set to 1 by `sub_1422b7ac0` only when it is given no session, and is cleared at the end of every render frame (0x1422b8660).
  - The second byte is 0 from its constructor (0x14ac80137); its later writers are not traced (INFERRED 0).
  - So cToneMap = 1 in a running session.

### 6.1a Normal play and who raises the 13 bits (installed exe, 2026-12-26)

The addresses in §6.1 above are from an older build. In the installed `Anno117.exe` (2026-12-26):

- **Names / slots / bit values (PROVEN):** registration in `0x1425b96d0` (flag ids stored into `[postRenderer+0xCE8+i*4]`, e.g. `mov [rdi+0CE8h],eax` at `0x1425b97ba`): 0 `cBlur=0x1`, 1 `cDof=0x2`, 2 `cMotionBlur=0x4`, 3 `cColorize=0x8`, 4 `cWorldEnd=0x10`, 5 `cRadialBlur=0x20`, 6 `cVignette=0x40`, 7 `cFishEye=0x80`, 8 `cMirage=0x100`, 9 `cHeat=0x200`, 10 `cTiltShift=0x400`, 11 `cColorGrade=0x800`, 12 `cToneMap=0x1000`. 13 names in total.
- **Mask holder (PROVEN):** the local actor/context object is `[0x14746F610]+0x40`; `[[0x14746F610]+0x3DC8]` points at the current local context (set to self+0x40 or a resolved actor by `0x1422c07e0`, stores at `0x1422c0928` / `0x1422c09d9`). Mask = dword `[context+0x3608]`; one-frame mask = `[context+0x360C]`; effect parameters start at `+0x3610`.
  - Session start `0x142429160` (called from `0x1424287a0`): `or dword [obj+0x3600], 0x11C8` then `[obj+0x3608] = 0`.
  - Per-frame one-frame clear `0x1425d6f90` (vtable `0x145596000` slot 0): `[context+0x3608] &= ~[context+0x360C]; [context+0x360C] = 0; byte[context+0x3CDD] = 0`.
- **Writers (PROVEN):**
  - Command **0x168 SET mask**: sender `0x1422dc620` (`mov edx,168h` at `0x1422dc682`; sends actor `-1` and the mask; per-channel serializer when present, else direct); direct handler `0x1422f0a90` (`[obj+0x3608] = r8d` at `0x1422f0ae2`).
  - Command **0x16A OR mask**: sender `0x1422dc750` (`mov edx,16Ah` at `0x1422dc7b3`; payload actor, mask); direct handler `0x1422f0b60` (`or [obj+0x3608], r8d` at `0x1422f0bb2`).
  - OR one-frame (`+0x3608` and `+0x360C`): handler `0x1422f0af0` (`or [rax+3608h],r8d; or [rax+360Ch],r8d` at `0x1422f0b42/0x1422f0b49`); sender is in scrambled code (not mapped to a command id).
  - REMOVE mask: handler `0x1422f0bc0` (`not r8d; and [rax+3608h],r8d` at `0x1422f0c12..0x1422f0c15`), reached through protected sender `0x1422dc880 -> 0x14a2e4d20 -> 0x1422f0bc0`.
  - SET parameters: handler `0x1422f0c20` (jump to protected `0x14a3af070`), reached through protected sender `0x1422dc9b0 -> 0x14a2e53c0 -> 0x1422f0c20`.
  - Command-stream dispatcher `0x1422c0ae0` reads ints (`0x142332e00`) and calls the same handlers (`0x1422c8d4c` SET, `0x1422c8d8c` OR-one-frame, `0x1422c8dcc` OR, `0x1422c8e0c` REMOVE, `0x1422c8e5c` params, `0x1422c8e83` query).
- **Per-frame renderer use (PROVEN):** `0x1425b6ae0` loads `[[0x14746F610]+0x3DC8]` and `[+0x3608]` (`0x1425b6bd3`) and calls `0x1425bafe0`. `0x1425bafe0` computes `active = (~[renderer+0xDA4]) & mask` (`andn` at `0x1425bb0cd`), then for i=0..12 sets flag i (`[renderer+0xCE8+i*4]`) to 1.0 if bit i is set else 0.0 (`0x1425bb0f0..0x1425bb146`); byte `+0xFAD` is set when any active bit except index 0x0B is set. `[renderer+0xDA4]` is the forced-off bit mask.
- **cColorGrade (bit 11, `0x800`) (PROVEN):** mask bit 11 is set/cleared every call of `0x142474a60` (frame/sky update; called from `0x1425d6c00`): it checks the LUT records (count `rbp`; entries `[rsi+0x18]` and `[rsi+0x28]`; entry word `[rax] != 0` sets `r14b=1`), then `bts ecx,0Bh` / `btr eax,0Bh` and stores `[rdi+0x3608]` at `0x142474da1..0x142474dcb`. So cColorGrade = 1 while a colour-grading LUT entry is active. Separately the renderer forces the cColorGrade flag slot `0xD14` to 0 at `0x1425bb983..0x1425bb9cb` when `[engine]+0x3BF != 0` and (`[engine]+0x384 & 4` or `[engine]+0x3C2 != 0`), with `engine = [0x14746F0C8]`.
- **cToneMap (not a mask bit) (PROVEN):** in `0x1425bafe0` (`0x1425bb9d5..0x1425bba47`) slot `0xD18` is set to `1.0` when `byte[[0x14746F0C8]+0x3C0] == 0`, else 0; then set to 0 when `byte[[0x1472E7298]+0x1E8] != 0`. Engine `+0x3C0` is 0 from constructor `0x1422b535c`, set to 1 only by `0x1422b7ac0` when given no session, cleared at frame end `0x1422b8660`; the second byte is 0 from constructor `0x14ac80137` (later writers not traced, INFERRED 0). So cToneMap = 1 in a running session.

**Normal-play classification (installed exe + shipped data):**

| Bit | Name | Raiser (address) and values | Normal play? |
|---|---|---|---|
| 0x1 | cBlur | none found | no |
| 0x2 | cDof | CPhotoModeManager `0x143106190`: SET mask includes bit 1 when byte `[obj+0x725] != 0` (PhotoMode `DoFEnabled`, settings asset 159808; defaults in PhotoModeFeature 77789: DoFAperture 2, FocusDistance 100, FocalLength 225); sends params for 0x2 via `0x1422dc9b0`. Camera-sequence action "Depth Of Field": table 0x14577d1a8 slot 12 `0x143cb9f20` (OR 0x2, actor `[rdx+0xC]`, channel `[rdx+8]`), created by `0x143cba140` (string "Depth Of Field"). | no (photo mode / camera sequence) |
| 0x4 | cMotionBlur | Camera-sequence action "Motion Blur": table 0x14577d290 slot 12 `0x143cba800` (OR 0x4), created by `0x143cba140` (string "Motion Blur"). Also camera-sequence/scene method `0x143c7f920` (slot 10 of table 0x14577af48) sends params + OR 0x80 and params + OR 0x4. | no |
| 0x8 | cColorize | Sewer/underground view `0x142d0acc0`: looks up asset 142880 "Config Build Mode" (id 0x22E20); if `byte[rdi+0x1D0] != 0 && byte[r14+0x41] != 0` it calls sender `0x1422dc620` (channel 5, actor -1, mask 8 = **SET mask to 8**), else `0x1422dc880` (REMOVE 8). Callers: `0x1442d06a0` / `0x1442d07d0` (CSessionSewerManager), `0x142d09f60` ("Prototype Underground View Active"), `0x143517210`. | yes, only while the sewer/underground layer view is active (sets the whole mask to 0x8; colour overlay per BuildmodeFeature) |
| 0x10 | cWorldEnd | `CCameraSequenceManager::OnCameraSequenceStartGame` `0x143159c40` calls `0x1438c7dc0(this, true)` -> OR 0x10 at `0x1438c7e18..0x1438c7e2b`; stop branch calls `0x1422dc880` REMOVE 0x10 at `0x1438c7e6a..0x1438c7e7d`; stores `[this+0x9C]`. | no (camera sequence) |
| 0x20 | cRadialBlur | App-lifecycle GUI-state step `0x140e80b70` (called from `0x140e85fa0` on entering the game-session GUI state): OR 0x20 (channel 1, actor -1) at `0x140e80d46..0x140e80d5c`; removed by `0x140e80e70` -> `0x1422dc880` (channel 1, actor `[rdi+0x28]`, 0x20) at `0x140e80f22..0x140e80f34`. | transition only (session entry / load-in), not persistent gameplay |
| 0x40 | cVignette | none found | no |
| 0x80 | cFishEye | World-map manager class (`0x142d3c900`, vtable 0x1456d04c0 slot 49 `0x142d3e560`) reads WorldMapConfig 500475 (id 0x7A2FB) via `0x142a12310`: block `0x142d3e623..0x142d3e6ed` sends params 0x80 (strength field `[rbx+0xA8]` = `FishEyeStrength`, and `[rbx+0xB0]` = `WindDirection` in degrees × 0.0174532924) and OR 0x80. The guard at `0x142d3e619..0x142d3e61d` is `vcomiss xmm6(=0), xmm2(=strength); jb 0x142d3e6f2` -> block runs only when `FishEyeStrength <= 0`. Shipped asset 500475 has `FishEyeStrength 0.15` (>0), so the block is skipped and the world map does **not** raise 0x80 with shipped data. Also `0x143c7f920` ORs 0x80 (camera sequence/scene, not normal play). | no in shipped normal play (world map accepts only <=0; camera-series path is cinematic) |
| 0x100 | cMirage | Environment/region preset applier `0x1438c7a00` (called from `0x1507229a0` and `0x1438fd8c0`, table 0x145763ed0) calls `0x142dca690` at `0x1438c7b0c` with strength `[rcx+0xA0]`. `0x142dca690` sends params 0x100 (struct field +0x664 = strength; constants 200/100/0.5/0.25 etc.) and calls OR 0x100 when `|strength - 0| >= 1e-6` (`0x142dca7c0..0x142dca7f6`), else REMOVE 0x100 via `0x1422dc880` (`0x142dca7ef`). Shipped province asset 149679 "Province Egyptian Aegyptus" (SessionModerate) sets `MirageEffectIntensity 1` (assets.xml line 1674072; reader `0x14280ac80` stores it at `[session+0x108]` via `0x14042e8e0` at `0x14280c102..0x14280c127`); that value reaches the preset record at `0x1438c79e0..0x1438c79e6` (`mov eax,[rax+108h]; mov [rbx+0A0h],eax`), PROVEN 2026-12-26. Also Lua `CEnvironmentManager:SetMirageEffect/ChangeMirageEffect` `0x14423f5e0` -> `0x142dca690` (scripts/console). | yes in Egypt (Aegyptus) province, strength 1; values = mirage intensity |
| 0x200 | cHeat | none found | no |
| 0x400 | cTiltShift | CPhotoModeManager `0x143106190`: SET mask includes bit 0x400 when byte `[obj+0x727] != 0` (PhotoMode `TiltShiftEnabled`, settings asset 159808; defaults PhotoModeFeature 77789: TiltshiftBlurRadius 1, FocusAreaSize 0.3; AccountSettings 21334: 0.5 and 0.45); sends params 0x400 via `0x1422dc9b0` with the lens/tilt-shift struct built at `0x1431062a5..0x14310639b` from `[obj+0x708..0x718]` and the settings node; the manager ctor `0x143105000` holds the PhotoModeFeature/weak self (`[0x14746EF10] = this+8`), and `0x144498e80` reads `[+0x725]` under the "CPhotoModeManager" log name. Also `0x142e82fa0` (deferred task `0x142e48e70`, invoked from `0x142e25110`, used by camera-sequence start/stop and by the DOF-action teardown `0x143cba110`) sends params 0x400 and OR 0x400 when `byte[rcx+1] != 0 && byte[rcx] == 0` (i.e. node bool set and `byte[[0x140a9b720]+0x748] == 0`), values from three setting nodes (`[obj+0x78]+0x10+0x288/0x290/0x298`); otherwise REMOVE 0x400. | no (photo mode / camera sequence restore) |
| 0x800 | cColorGrade | Set/cleared in the mask by `0x142474a60` while a LUT entry is active (details above); renderer force-off gate at `0x1425bb983..0x1425bb9cb`. | yes in normal play when LUT active (default gameplay LUTs; run chain ColorGrade -> Tonemap) |
| 0x1000 | cToneMap | Not a mask bit: `1.0` when `[engine]+0x3C0 == 0` (true in a running session), forced 0 when `[[0x1472E7298]+0x1E8] != 0` (details above). | yes, always in a running session |

- **Normal play shown in 117:** cToneMap (always), cColorGrade (active LUT), cMirage (Egypt/Aegyptus, `MirageEffectIntensity 1`), cColorize (sewer/underground view), and cRadialBlur as a one-shot on entering the game session. Never raised in normal play: cDof, cMotionBlur, cTiltShift (photo mode / camera sequences), cWorldEnd (camera sequence), cFishEye (world-map block requires `FishEyeStrength <= 0`; shipped value 0.15 skips it). No raiser at all found: cBlur, cVignette, cHeat.
- **Tilt shift is also an option of the player:** `Options.TiltShiftEnabled` in the menu "GameplaySettings" (asset 501073). It is off by default
  (properties.xml line 10246 gives no value), so normal play does not show it.
- **The shimmering air (cMirage), whole (PROVEN in the installed exe and its files, 2026-12-26):**
  - *Files:* `data/base/config/engine/posteffects/mirage.pfx` makes one picture `new(0.125, 0.125, RF_R8)` and draws twice with
    `data/shaders/fx/posteffect_mirage.fx`: first how much shimmering air lies on the way to each dot, then the scene, pushed by noise.
  - *Order in the picture:* sharpening (`0x142654ed0`, called `0x14264df57`), then the chain of `default.pfx` (`0x1425b92f0`, called
    `0x14264dfe2`) with this pass in it, then bloom ("Bloom", `0x1422ae024`).
  - *When not:* `0x1425b62f0` sets the bit in the mask of what is forced off for this picture (`bts r8d,8` at `0x1425b658c`) when the camera
    looks up or down by more than 0.55 (`vcomiss` at `0x1425b656b` with [`0x146323B1C`]) or when the byte for night `[+0x3DC8]+0x3C85` is set
    (`0x1425b6583`). No option of the player switches it: the start value of that mask is 0 (`0x1425b4334`), and the menus have no such row.
  - *Noise:* `data/base/graphics/engine/noise/noise_3d.dds`, 64 x 64 x 64 with seven sizes; its name is loaded at `0x1425638dd` (`mov r8d,2Ch; lea rdx`).
  - *What the shader does (posteffect_mirage.fx):* begins 20 m away, reaches up to 3 m above the terrain and never over the sea (terrain below 0.5),
    at most 0.5 of its mask; the push is at most 0.0025 of the height of the picture up and down; a mask under 0.2 leaves the dot as it is, so
    nothing nearer than about 27 m moves. `cDayNight.x` takes it away toward the night.
  - *OPEN:* how the size of a picture of a .pfx is rounded (at 3840x2160, 2560x1440 and 1920x1080 an eighth comes out whole).
  - *Viewer:* `rust/files/src/shimmer_117.rs`, `rust/render/src/shimmer_117.rs`, `rust/render/shaders/shimmer_117.glsl`; `--still shimmer` leaves
    it out. CLOSE: the ground around an object is flat land up to the horizon there, as no island is loaded.
    Seen 2026-12-26: `temple_sobek.cfg` along the ground from 37 m, with and without: 6.94 % of the dots differ, at most 236 of 255; from higher up
    1.17 and 0.17 %; `lighthouse_egypt_01.cfg` from 14 m: nothing, as the air begins at 20 m. Time on the card at 3840 x 2160 (RTX 4090, two starts each),
    for all that follows the light: 2.16 and 2.17 ms with it, 2.09 and 2.10 ms without, so 0.07 ms.
- **Not requested here:** the other 117 passes themselves (the job asks only the first question for 117).

### 6.2 cDarkeningFactor

`sub_1425b9e90` 0x1425b9f2a..0x1425b9f8c: **[Job 199, older build, 2026-12-29: in installed exe 0x1425b9e90 lies inside 0x1425b96d0; installed post writer 0x1425bafe0; see "Job 199".]** cbPostEffect +88 = render state `[+0x1b0]`, replaced by `[0x14631ef30]` (1.0) when the list `[+0x230]` equals `[+0x238]`. That the list is empty without a build grid is INFERRED.

### 6.3 Colour-grading LUT (`rd3d::CPostColorGrading`)

- **Registration:** `<LUTTexturePath>` goes to ambient +0x538, which `sub_1422eb9c0` passes to `RegisterLUTTexture` (`sub_142649ec0`). **[Job 199, older build, 2026-12-29: installed handler 0x1422ecaf0 at 0x1422ecc3d calls 0x14264b010 (source/symbol strings confirm); normalisation (lowercase, backslash->slash, strip leading / unless //, non-.exr -> neutral_lut.exr) confirmed; see "Job 199".]** That function lower-cases the path, maps `\` to `/`, and replaces anything not ending in `.exr` with `data\base\graphics\engine\color_grading\neutral_lut.exr`.
- **Table build:** `sub_14266d350` allocates 0x80000 bytes (32³ float4). `sub_14264a7a0` decodes the EXR to float RGBA (`sub_14229b8a0`). **[Job 199, WRONG addresses/older build, 2026-12-29: installed 0x14266d350 inside 0x14266cf10, 0x14264a7a0 inside 0x14264a370, 0x14229b8a0 inside 0x14229a380; texture creation is 32x32x32 via protected 0x14af8edb0; decode callbacks protected >=0x1478ed000 -> decode/fallback UNKNOWN; see "Job 199".]**
  - If decoding fails, or the image is narrower than `[0x14264a805]` (0x400) or shorter than `[0x14264a814]` (0x20), every float is `[0x14631ef30]` (1.0).
  - Otherwise rows 0..31 × the first 1024 pixels are copied in order, with alpha = 1.0.
- **Shipped files:** the session LUTs are uncompressed half-float scanline EXRs. `celtic_01_hdr.exr` is a 3314×1688 screenshot with the chart top-left. The portrait LUTs use PIZ (compression 4), which the viewer reader refuses. **[Job 199, partly confirmed/not rechecked, 2026-12-29: neutral_01_hdr.exr and roman_01_hdr.exr compression 0; roman is 3174x1688 not 3314; celtic/portrait not extracted today; functions.fxh:688 LinearColorToLUTCoords confirmed; 1024x32 layout confirmed; see "Job 199".]**
- **Layout:** the chart has G down the rows and B across the 32-pixel tiles, which matches `LinearColorToLUTCoords`' (r,g,b) = (x,y,z) (functions.fxh:688). The GPU upload pitch is not traced (INFERRED). **[Job 199, confirmed 2026-12-29: functions.fxh:688-691 LinearColorToLUTCoords and chart layout confirmed; see "Job 199".]**
- **Viewer:** `ExrImage` (Formats/Images) reads the file. `ColorGradingLut.LoadExr117` builds the table, uploaded as an R32G32B32A32_FLOAT Texture3D. **[Job 199, old viewer names, 2026-12-29: Rust today files/src/color_table_117.rs + render/src/grade.rs (Texture3D RGB16F/RGB32F); see "Job 199".]**
- **Two tables and their weights (PROVEN, installed exe 2026-12-26):** `0x142519a50(manager, ambient, weight)` pushes `{weight, path}` records into the post-grading list at `[manager]+0x3598` (`0x140b22d30`). **[Job 199, partly WRONG, 2026-12-29: list is view V+0x35e8 (arg1 is saved V+0x50); two-table formula confirmed with top-3 sort/truncation and primary-only area/weather records; see "Job 199".]** It reads `<LUTTexturePath>` at ambient `+0x538` and `<LUTTextureTwoPath>` at ambient `+0x638`; the blend is used when renderer `[0x1472E72F0]+0xF84 != 0` (set to 1 only by the renderer constructor `0x1425b3b90` at `0x1425b4210`, so on in every run), the second path is non-empty, and `[0x14746F0C8]+0x3bc != 2`. With `t = [[0x14746F610]+0x3DC8]+0x3C80` (time of day, 0..1, 0.5 = noon) and the four limits renderer `+0xF74..+0xF80` = 0.18, 0.22, 0.79, 0.81 (constructor defaults, no other writer found): `w(t)` is 0 at night, rises linearly over 0.18..0.22, is 1 over 0.22..0.79, falls linearly 0.79..0.81, 0 after; `<LUTTexturePath>` gets `w * preset weight`, `<LUTTextureTwoPath>` gets `(1-w) * preset weight`. The full rule and addresses are in `docs/shared/engine/shaders-117-1800.md`, "Colour grading tables".

### 6.4 Static samplers (`UseStaticSamplers`)

- **Passing (old note, protected code):** `sub_14a4de8d0` (0x14a4dea5d..) passes 13 descriptions from device
  +0x990, with space 0 (0x14a4de9a6); description i goes to register s[i], visibility ALL. Those addresses are
  >= `0x1478ed000` and were not read for this job.
- **Installed table (PROVEN, 2026-12-27):** in the installed `Anno117.exe` the 13 records lie at `0x145571860`
  (a second copy at `0x14558fb10`), stride 0x20. Each record is **a name pointer at +0** (qword, e.g.
  `0x145571860 -> 0x145571758 "cPointClampSampler"`) followed by the 24-byte state at +8:
  +8 filter (0 point, 1 linear, 2 anisotropic), +9..+0xb address U/V/W, +0xc border colour index,
  +0xd comparison, +0xe max anisotropy (word), +0x10/+0x14/+0x18 floats LOD bias/min/max, +0x1c padding.
  The old address `0x14556c8c8` is not this table in the installed exe (it is pointer/vtable data), and
  `0x144994620` lies inside `0x144994370` (a zero-fill loop of the root-signature serializer), not in a
  sampler builder. The fields start at `0x145571868` / `0x14558fb18`, which is why `app/engine_sampler.py` uses
  those two addresses with entry stride 0x20 and count 13.
- **Registers s0..s12 = table order (PROVEN order; register assignment rule from the old note):**

  | reg | name (+0) | filter +8 | U,V,W +9..+b | border +0xc | cmp +0xd | maxAniso +0xe |
  |---|---|---|---|---|---|---|
  | s0 | `cPointClampSampler` | 0 point | 1,1,1 | 0 | 0 | 8 |
  | s1 | `cPointWrapSampler` | 0 point | 0,0,0 | 0 | 0 | 8 |
  | s2 | `cPointMirrorSampler` | 0 point | 2,2,2 | 0 | 0 | 8 |
  | s3 | `cLinearClampSampler` | 1 linear | 1,1,1 | 0 | 0 | 8 |
  | s4 | `cLinearWrapSampler` | 1 linear | 0,0,0 | 0 | 0 | 8 |
  | s5 | `cLinearMirrorSampler` | 1 linear | 2,2,2 | 0 | 0 | 8 |
  | s6 | `cLinearBorderSampler` | 1 linear | 3,3,3 | 0 | 0 | 8 |
  | s7 | `cAnisoClampSampler` | 2 aniso | 1,1,1 | 0 | 0 | 8 |
  | s8 | `cAnisoWrapSampler` | 2 aniso | 0,0,0 | 0 | 0 | 8 |
  | s9 | `cAnisoMirrorSampler` | 2 aniso | 2,2,2 | 0 | 0 | 8 |
  | s10 | `cAnisoBorderSampler` | 2 aniso | 3,3,3 | 0 | 0 | 8 |
  | s11 | `cLinearClampCmpSampler` | 1 linear | 1,1,1 | 0 | 6 | 8 |
  | s12 | `cLSAOSampler` | 1 linear | 0,0,3 | 0 | 0 | 8 |

  All 13 have LOD bias `0.0f`, min LOD `0.0f` and max LOD `FLT_MAX` (`0x7f7fffff`, bytes `ff ff 7f 7f` at
  record +0x18). Address field meaning follows directly from the names: **0 wrap, 1 clamp, 2 mirror, 3 border**
  (e.g. `cLinearBorderSampler` bytes `01 03 03 03`, `cLSAOSampler` bytes `01 00 00 03` = linear, wrap, wrap,
  border). All entries carry max-anisotropy word 8; only the four filter-2 rows use it.
- **Name lookup (PROVEN):** `0x142378cb0` (vtable `0x1455715e8` slot 0) scans the 13 names in the copy at
  `0x14558fb10` (base loaded at `0x142378d29`, loop 0..12 at `0x142378d30..0x142378d75`, byte-exact compare via
  `0x1451e6f50`), computes `index*32 + 0x145571860` (`0x142378dfc..0x142378e07`), and tests the comparison byte
  `[record+0xd]` at `0x142378e13 80 7f 0d 00`: comparison != 0 builds the type string `SamplerComparisonState`
  (`0x14557fc18`) else `SamplerState` (`0x14557fc28`). So s11 (`cLinearClampCmpSampler`) is the one comparison
  sampler (cmp=6), and the other 12 are ordinary samplers.
- **Result:** s0..2 point clamp/wrap/mirror; s3..6 linear clamp/wrap/mirror/border (s3 = `cLinearClampSampler`);
  s7..10 anisotropic x8 clamp/wrap/mirror/border; s11 linear clamp with comparison 6; s12 linear wrap,wrap,border
  (`cLSAOSampler`).
- **Shipped shader use (PROVEN, extracted `data/shaders/include/*.fxh`):** shaders refer to these names directly
  in `SAMPLETEXTURE*` calls: `cLinearWrapSampler` 136 uses, `cLinearClampSampler` 71, `cAnisoWrapSampler` 53,
  `cPointClampSampler` 25, `cLinearMirrorSampler` 24, `cLinearBorderSampler` 20, `cAnisoMirrorSampler` 10,
  `cLinearClampCmpSampler` 10, `cAnisoClampSampler` 3, `cLSAOSampler` 1; no hit in the include files for
  `cPointWrapSampler`, `cPointMirrorSampler`, `cAnisoBorderSampler` (not counted outside `include/`).
- **Viewer impact (PROVEN):** `app/engine_sampler.py` reads the two installed field addresses and validates all
  13 entries, but `max_anisotropy()` returns only the largest filter-2 max anisotropy (8); it never exposes
  U/V/W address modes, border colour, comparison or LODs. The Rust renderer has no static-sampler state table
  (`rust/render/src/gl.rs` only creates GL sampler objects; comments mention `cLinearClampSampler`). The viewer
  must map a sample's named engine sampler to its GL wrap mode (wrap -> REPEAT, clamp -> CLAMP_TO_EDGE,
  mirror -> MIRRORED_REPEAT, border -> CLAMP_TO_BORDER with border colour index 0, inferred transparent black)
  and use s11's compare mode for `cLinearClampCmpSampler`; otherwise textures repeat where the game clamps,
  mirrors or borders (e.g. `cLinearClampSampler`, `cLinearBorderSampler`, `cLSAOSampler`).
- **Not traced / UNKNOWN:** the final conversion to D3D12 (`j_sub_1544e85b0`, protected >= `0x1478ed000`) is
  obfuscated, so the D3D12 enum numbers and border-colour/comparison enum names for raw values 0/6 are INFERRED
  from the API; the old builder `sub_14a4df390` (protected) was not read in the installed exe; exact register
  assignment rests on the old note and the table order.

### 6.5 cbPerFrame (writer 0x142564bd0, staged at +0x80)

Corrected 2026-12-27 for the installed exe: the writer is 0x142564bd0 (called by 0x142564460), its block begins at `rcx+80h` (0x142564bf5). `sub_142563a80` and
the addresses 0x1425648.. to 0x142564a.. in this table are of an older build and were not looked up again. Check of the layout: cWeathermapScale at +0x284
(0x14256574f).

| Field | Source |
|---|---|
| `cSunAO`, `cAOIntensity`, `cSOIntensity` (+0x70, +0x74, +0x78) | +0x28c, +0x290, +0x294 of `[[0x14746f610]+0x3dc8]` (0x1425653a1 to 0x1425653c0); `cSOIntensity` becomes 0 when byte +0x1e7 of the object in rcx is set (0x1425662fb to 0x142566304) |
| `cDepthBiasFactor` (+0x7c) | **PROVEN:** `vmovss [rdi+7Ch],xmm0` at 0x14256634e (C5 FA 11 47 7C). 1.0 (0x146323cb0, in xmm7 since 0x142564ef3), or **2.0** (0x146324018) when bit 35 of `[0x14746f0c8]+0x220` is set (0x142566323 to 0x142566344). The word begins as 0 (constructor, 0x1422ac25e); the general command that adds switches to it takes the mask as its argument (0x1422c0f5e, the one that takes them away 0x1422c0fa1), and no code was found that sets bit 35 by itself. So it is **1.0** in the ordinary view. That the bit belongs to the first-person view is INFERRED from the remark in constants.fxh:85. Anno 1800 has 0.2 in the place of 2.0. |
| `cSampleCount` | renderer vtbl+0x168 |
| `cBackBufferSize` | back-buffer u16 +0x70/+0x72, each at least 1 |
| `cRenderBufferSize` | vtbl+0xd0 |
| `cInvGammaAdjusted` / `cGammaAdjust` | 0x142564a8a.. |
| `cExposure` | `[[0x147469d70]+0x9c]` (0x14256492d). That this is the ambient `<Exposure>` is INFERRED. |
| `cTonemapLowEdge` / `cTonemapLowPower` | `[[0x1472e1a70]+0xf50/+0xf54]`, bound to the `globals.xml` tags `TonemapLowEdge` / `TonemapLowPower` by `sub_14ad42480` (0x14ad424b9 / 0x14ad424ea). |
| `cGlobalFlags` | 0 in the viewer: SDR output (`GCF_USE_HDR` clear) and no eye-adaptation buffer (`GCF_EYE_ADAPT` clear). `GCF_USE_NEW_TONEMAPPING` (byte +0xf85) gives the same SDR path (tonemap.fxh:129-167). |
>
> **Job 215, 2026-12-30:** the `cExposure` row above is of an older build. In today's `Anno117.exe`, `0x142565982` sets `t18 = q[0x14746f608]`; `0x142565a7c 41 8b 87 9c 00 00 00` loads `i[t18+0x9c]` and `0x142565a84 89 87 d0 00 00 00` stores it at `[rdi+0xd0]` (cbPerFrame block starts `rdi+0x80`, so block offset `+0x150` = `cExposure`). Link to ambient `<Exposure>` (record `+0x414`; Roman/Celtic 0.55, Egypt 0.28) stays INFERRED; the object `q[0x14746f608]` also supplies `LightFactor` `+0x130` and `NoRTAmbientFactor` `+0xa8`. Unshaded factors use `[6] = max(cMinExposure, newExposureDirectUnclamped)`, not `[0]`; blueprint goes through the whole post chain (see Job 215 in `ANNO117-06-SHADERS.md`).

### 6.6 Eye adaptation (`CPostEffectManager`, `MT_POSTEFFECT` id 0x26) — installed exe + shipped 117 shaders (2026-12-27)

All addresses below are the installed `Anno117.exe` (`4FCB96B3...`) unless marked otherwise; older notes
(`0x1426525f0`, `0x1425b3f80`, `0x14251e500`) belong to another build. Code at addresses `>= 0x1478ed000` was not read
and is listed under UNKNOWN.

**Registration and order (PROVEN).** `0x1422aca10` registers `"Compute Eye Adaptation"` (`0x145565a80`) at
`0x1422ae01f` through `0x1422b5170(arg1, 0x1d, 0x26, 0x1422aed60, name, 0)`: pass id `0x1d`, manager-table slot `0x26`
(38, `MT_POSTEFFECT`), callback `0x1422aed60`, which simply jumps to `0x142653740` (`0x1422aed60 0x142653740(arg1..arg4)`).
Inside the pass body `0x142653740` opens the scope `"Eye Adaptation"` (`0x1455a54f0`, `0x1422aa8e0` at `0x1426537a5`). In
the post chain it runs after `Post Effects` and before `Bloom` (`ANNO117-RENDER-CORE.md` line 266).

**Manager, defaults and the enable switch (PROVEN).**

- `CPostEffectManager` ctor `0x1425b3b90` (called from factory `0x1422b5600` at `0x1422b5e5e`, type 38), vtable
  `0x145596fc0`; it stores the singleton at `[0x1472e72f0]` (`0x1425b42a5`). It zeroes `+0xc30..+0xc58`
  (`0x1425b3f64..0x1425b3f73`), sets `+0xca0 = +0xca4 = 1.0` (`0x1425b3fb1`, `0x1425b3fbb`), qword `+0xca8 = 0x3f800000`
  (`+0xca8 = 1.0`, `+0xcac = 0.0`, `0x1425b3fc5`) and byte `+0xcb0 = 1` (`0x1425b3fd0`).
- Virtual slot 3 `0x1425b50d0` runs once from engine Create `0x1422b6310`, which loops the 49 managers at `ctx+0x90` and
  calls slot 3 (`call [rax+18h]` at `0x1422b6dd0`); afterwards Create opens
  `data/base/config/engine/globals.xml` (`0x1422b6ef0`, string `0x14556e250`). Slot 3 writes the defaults
  (`0x1425b51c2..0x1425b5220`) and returns `al = 1`:

| manager field | bytes | value | meaning / reader |
|---|---|---|---|
| `+0xc30` (byte) | `c6 87 30 0c 00 00 01` (`0x1425b51c2`) | 1 | eye adaptation enabled; pass gate and `GCF_EYE_ADAPT` |
| `+0xc34` (float) | `3F4CCCCD` (`0x1425b51c9`) | 0.8 | image scale: read as `f[eye+0xc]` in `0x14251fae0` (`manager+0xc28+0xc`) to crop the measured image to 80% of the target |
| `+0xc38` (float) | `C1400000` (`0x1425b51d3`) | -12.0 | `cHistogramMin` |
| `+0xc3c` (float) | `40800000` (`0x1425b51dd`) | 4.0 | histogram maximum; `cHistogramRange = +0xc3c - +0xc38 = 16.0` |
| `+0xc40` (float) | `3E4CCCCD` (`0x1425b51e7`) | 0.2 | `cHistogramFilterMin` (skip darkest 20%) |
| `+0xc44` (float) | `3F666666` (`0x1425b51f1`) | 0.9 | `cHistogramFilterMax` (keep until 90%) |
| `+0xc48` (float) | `3F800000` (`0x1425b51fb`) | 1.0 | `cMinExposure` |
| `+0xc4c` (float) | `42200000` (`0x1425b5205`) | 40.0 default | `cMaxExposure`; overridden by `globals.xml` line 96 `EyeAdaptionMaxExposure 12` (protected reader `0x14aead800`, thunk slot `0xd0` `0x1425b91d0` -> `0x14042e8e0` writes `[arg1+0xc4c]`; callback wiring inside protected code UNKNOWN) |
| `+0xc50` (byte) | `c6 87 50 0c 00 00 01` (`0x1425b520f`) | 1 | `cProgressive` |
| `+0xc54` (float) | `3F800000` (`0x1425b5216`) | 1.0 | `cAdaptationSpeedUp` |
| `+0xc58` (float) | `3F4CCCCD` (`0x1425b5220`) | 0.8 | `cAdaptationSpeedDown` |

- `COptionsManager` has Lua option `EyeAdaptionEnabled` (`0x1457c1b78`, schema `0x14443e640`): singleton
  `q[0x14746ec58] = obj+8` (ctor `0x142e1cce0`, `0x142e1cd6d`), word `[obj+0x280]` zeroed at `0x142e1d0f6`; getter
  `0x14446bf00 -> 0x144497b80` reads byte `[obj+0x280]`, setter `0x14446bf50 -> 0x144410e50` writes it. No plain rendering
  reader of `obj+0x280` was found; whether a script or protected path copies it into `manager+0xc30` or `V+0x28` bit 0 is
  UNKNOWN.

**Gating (PROVEN).** In `0x142653740`: load manager `[0x1472e72f0]` (`0x14265375f`), test byte `[manager+0xc30]`
(`0x142653774..0x14265377c`, `je 0x142653c27`), then test byte `[V+0x28] & 1` (`0x142653790 F6 41 28 01`,
`V = [[0x14746f610]+0x3dc8]`; fails -> `0x142653c27`). If gated off, execution returns without the closing scope call
`0x1422aaad0`. After the gate it requires effect `[manager+0xc60]` with `byte[effect+0x155] != 0` (`0x1426537dd..7ed`),
target `[manager+0x5a8]`, buffers `[manager+0xc68]`, `[manager+0xc70]`, `[manager+0xc78]`, and pass resources resolved
byte `[pass+0x238] != 0` (`0x1426537f3..81e`); any missing -> return via `0x142653c21` (`0x1422aaad0`).

**Resources and image window (PROVEN).**

- Per-frame manager slot `0x50` `0x1425b6670`: if byte `[manager+0xc30] != 0` (`0x1425b66a7`): if `q[manager+0xc60] == 0`
  (`0x1425b66ae`) call release `0x14251fc50(manager+0xc28)` then create `0x14251f650(manager+0xc28)`; then call
  `0x14251fae0(manager+0xc28)` (`0x1425b66c3`); if `q[manager+0xc80]` (global `cExposureBuffer` wrapper) exists, bind
  `q[manager+0xc78]` through wrapper `vt2(wrapper, q[manager+0xc78], 3, 0, 0xFF, 0)` (`0x1425b66f8`). When disabled
  (`0x1425b66da`), unbind the global slot with zeros (`vt2(wrapper, 0, 0, 0, 0xFF, 0)`).
- Create `0x14251f650`: load `data/shaders/fx/eye_adaptation.fx` (`0x14558d260`, `0x140391720` at `0x14251f6a8`,
  `0x1425deb40` at `0x14251f6ee`, stored `q[arg1+0x38]` = `manager+0xc60` at `0x14251f6f3`); look up global
  `"cExposureBuffer"` (`0x14558d3b0`) via `0x142564a30([0x1472e72c8], name)` (`0x14251f750..76c`) into `manager+0xc80`
  (`+0x58` of the eye subobject); create three GPU buffers through the factory at `[0x1472e71f8]` (method `+0xf0`:
  `t2 = q[q[q[0x1472e71f8]]+0xf0]`, called `t2(q[0x1472e71f8], &desc, ..., 0)`):
  - A `[manager+0xc68]`: per-tile histograms, `numTilesX * numTilesY * 256` bytes (64 `uint` bins per 32x32 tile; flags
    `0x7710`, `0xe000120`, `4`; `0x14251f770..815`);
  - B `[manager+0xc70]`: merged histogram, `64 * 4 = 256` bytes (`0x14251f873` `s_a8 = 4 * 64`; same flags;
    `0x14251f8a9..8f1`);
  - C `[manager+0xc78]`: exposure buffer, `384` bytes = 96 floats: zeroed via `0x1451e6bb0(buf+4, 0, 380)`, then
    `[0] = 1.0f` (`i[buf] = 1f` at `0x14251f993`; `0x14251f967..0x14251f9f7`).
- Update `0x14251fae0(manager+0xc28)` computes the measured rectangle from the current view target:
  `t = [renderer+0x560]`, resource `q[t+8]` else `q[t+0x48]`; dimensions from target `+0x70/+0x72` (when
  `byte[target+0x88] & 0x20`, scaled by engine `[0x14746f0c8]+0x318` and `+0x31c` and rounded `+0.5`);
  each dimension clamped to at least 1 (`0x14251fb66`). With `scale = f[eye+0xc] = f[manager+0xc34] = 0.8`:
  `imageSize = (int(W*0.8), int(H*0.8))` -> `manager+0xc90/+0xc94`, `imageOffset = ((W-imageSize.x)/2, (H-imageSize.y)/2)`
  -> `manager+0xc88/+0xc8c`, `numTiles = (ceil(imageSize.x * 0.03125), ceil(imageSize.y * 0.03125))` (`0.03125` at
  `0x146323870`; tile 32) -> `manager+0xc98/+0xc9c` (`0x14251fbb1..fc28`). Values are stored only when imageSize
  changes; then per-tile buffer A is resized through wrapper `vt16(+0xc68, 0, numTilesX*numTilesY*64, eye)` (`0x14251fc3e`).
  If there is no view target the function returns without updating. So the histogram covers the **central 80% x 80%** of
  the target (e.g. 3840x2160 -> 3072x1728 at offset 384,216; 96x54 tiles), at full target resolution.

**Pass bindings and `cbHistogram` (PROVEN).** Resource lookup helper `0x142650210` (called from protected `0x14ac6b680`)
resolves in the pass object: `cImageTex -> pass+0x248`, `cPerTileHistogramsOut -> +0x250`, `cPerTileHistogramsIn ->
+0x258`, `cMergedHistogramOut -> +0x260`, `cMergedHistogramIn -> +0x268`, `cExposureOut -> +0x270`, and `cbHistogram`
into the pass constant-buffer list -> `pass+0x240`; it sets `pass+0x238 = 1` only when all are present.
`0x142653740` binds `cImageTex` to target texture `q[target+8]` (`0x142653859..0x142653877`), binds both per-tile views to
`manager+0xc68`, both merged views to `manager+0xc70`, and `cExposureOut` to `manager+0xc78`
(`0x14265387a..91c`; `pOut` and `pIn` of a pair use the same resource). It then builds the 0x44-byte `cbHistogram` at
`pass+0x278` (`0x14265391f..0x142653a4f`) and uploads it through the pass constants object `[pass+0x240]` (`r8d = 0x44` at
`0x142653aab`, `call [rax+0x48h]` at `0x142653aba`; copy path `0x142653ac1..b31`; dirty flag `pass+0x141`).

| `cbHistogram` offset | field | source in `0x142653740` (installed) | shipped default / value |
|---|---|---|---|
| `+0x00` | `cImageOffset` (`uint2`) | `q[manager+0xc88]` (`0x142653942..949`) | computed, central 80% |
| `+0x08` | `cImageSize` (`uint2`) | `q[manager+0xc90]` (`0x14265394c..953`) | computed, 80% of target |
| `+0x10` | `cNumTiles` (`uint2`) | `q[manager+0xc98]` (`0x14265395a..961`) | computed, ceil(size/32) |
| `+0x18` | `cHistogramMin` (float) | `f[manager+0xc38]` (`0x142653968..96d`) | -12.0 |
| `+0x1c` | `cHistogramRange` (float) | `f[manager+0xc3c] - f[manager+0xc38]` (`0x142653975..97e`) | 16.0 |
| `+0x20` | `cHistogramFilterMin` (float) | `f[manager+0xc40]` (`0x14265398c`) | 0.2 |
| `+0x24` | `cHistogramFilterMax` (float) | `f[manager+0xc44]` (`0x14265399a`) | 0.9 |
| `+0x28` | `cMinExposure` (float) | `f[manager+0xc48]` (`0x1426539aa`) | 1.0 |
| `+0x2c` | `cMaxExposure` (float) | `f[manager+0xc4c]` (`0x1426539ba`) | default 40 -> `globals.xml EyeAdaptionMaxExposure 12` |
| `+0x30` | `cProgressive` (int) | `(byte[manager+0xc50] != 0)` (`0x1426539c4..9cd`) | 1 |
| `+0x34` | `cAdaptationSpeedUp` (float) | `f[manager+0xc54]` (`0x1426539d3..9d9`) | 1.0 |
| `+0x38` | `cAdaptationSpeedDown` (float) | `f[manager+0xc58]` (`0x1426539e1`) | 0.8 |
| `+0x3c` | `cExposureTarget` (float) | formula below (`0x1426539e7..a41`) | 0.18 at every hour |
| `+0x40` | `cExposureTargetRange` (float) | `f[manager+0xcac]` (`0x142653a49..a4f`) | 0.0 |

`cExposureTarget` assembly (`V = [[0x14746f610]+0x3dc8]`; `0.18f` at `0x146323994`, `1.0f` at `0x146323cb0`):
`0.18 * ( f[V+0x3c9c] * f[manager+0xca8] + f[V+0x3c94] * f[manager+0xca0] + (1 - f[V+0x3c9c]) * (1 - f[V+0x3c94]) *
f[manager+0xca4] )`. `V+0x3c94` is the day factor (1 in day, 0 at night) and `V+0x3c9c` the night factor (0 in day, 1 at
night), both written by day/night classification `0x142475780(V)` (called from `0x142474a60`; ramps 0.1 wide at
`0x1463238f4`; see `ANNO117-06-ATMOSPHERE.md` "Day/night classification"). `+0xca0`, `+0xca4`, `+0xca8` are all 1.0 from
the ctor and `+0xcac` is 0.0 with no other writer found in plain code (protected writers UNKNOWN): pure day/night target is
`0.18`. **Corrected (renderer chat, 2026-12-27):** it is `0.18` in the ramps too. `0x142475780` counts both factors from the
same moment s of sunrise or sunset, but to opposite sides: at sunrise day = clamp((t - s) / 0.1), night = clamp((t - s) / -0.1)
(`0x142475ada`, `0x142475b10`; at sunset the other way round, `0x1424759e0`). So one of them is always 0, and
`d * 1 + (1 - d) * 1 = 1`. An earlier text here took both for 0.5 at once (0.225); that never happens.

**Three dispatches (PROVEN).** `0x1424fe000(effect, technique, countX, countY, divX, divY)` resolves the pass
(`0x1424e9790`/`0x1424e9870`), dispatches `ceil(countX/divX), ceil(countY/divY), 1` (`0x1424fe0ef`) on device context
`q[thread+0x88]+0x180`:

| call at | technique | arguments (`r8d`, `r9d`, stack `+0x20`, `+0x28`) | shader |
|---|---|---|---|
| `0x142653b5a` | 0 | `numTiles.x` (`[manager+0xc98]`), `numTiles.y` (`[manager+0xc9c]`), 1, 1 (`0x142653b34..b5a`) | `csPerTileHistogram`, `numthreads(32,32,1)` (technique `ComputePerTileHistograms`) |
| `0x142653bb3` | 1 | `numTiles.y * numTiles.x`, 1, 64, 1 (`0x142653b89..bb3`) | `csMergeHistograms`, `numthreads(64,1,1)` (technique `MergeHistograms`) |
| `0x142653beb` | 2 | 1, 1, 1, 1 (`0x142653bca..beb`) | `csCalculateExposure`, `numthreads(1,1,1)` (technique `CalculateExposure`) |

Between dispatches the callback calls vtable slots `+0xA8` / `+0x1D8` on `r15` (`0x142653b5f..b83` after dispatch 0,
`0x142653bb8..bc4` after dispatch 1; barriers/pipeline state, not decoded). After dispatch 2 it clears a qword at
command-list `+0x1B0` (`0x142653c0d`) and calls `0x142316f20(r15)` (`0x142653c1b`, command submit/pop). On any early
exit inside the pass scope it calls `0x1422aaad0` (`0x142653c21`). No explicit clear of `cMergedHistogramOut` appears in
`0x142653740`; `csMergeHistograms` accumulates with `InterlockedAdd`, so the buffer must start each frame at zero
(where/whether the resource wrapper or another stage clears it is UNKNOWN; viewer must clear it before the merge).

**Shipped shader math (`data/shaders/fx/eye_adaptation.fx`, `include/constants_eye_adaptation.fxh`, `include/defines.fxh`):**

- Constants: `HISTOGRAM_NUM_BINS 64`, `HISTOGRAM_TILE_SIZE 32`, `HISTOGRAM_VIS_OFFSET 32`;
  `GetLuminance = dot(rgb, float3(0.299, 0.587, 0.114))` (`LUMINANCE_CHANNEL_WEIGHTS` in `defines.fxh`).
- `GetHistogramBin(col)`: `uint bin = uint(64 * saturate((log2(GetLuminance(col)) - cHistogramMin) / cHistogramRange));
  return min(bin, 64);` — as shipped the top clamp is 64 although the array has 64 entries (0..63), so a luminance at or
  above the top edge (`2^4 = 16`) produces bin 64; copied literally, it is an out-of-range groupshared index. Note this
  quirk when matching parity.
- `csPerTileHistogram` (32x32x1): `localIndex = gtID.x + gtID.y*32`; `tileIndex = gID.x + gID.y*cNumTiles.x`; thread 0
  clears `groupshared uint histogram[64]`, sync; if `dtID.x < cImageSize.x && dtID.y < cImageSize.y`, fetch
  `cImageTex[cImageOffset + dtID.xy]` (sample 0, comment "#MSAA Only using sample 0 here"), `InterlockedAdd` into the
  tile bin; sync; thread 0 writes `cPerTileHistogramsOut[tileIndex*64 + i] = histogram[i]`.
- `csMergeHistograms` (64x1x1): if `dtID.x < cNumTiles.x*cNumTiles.y`, for each of 64 bins reads
  `cPerTileHistogramsIn[dtID.x*64 + i]`, `WaveActiveSum(count)`, and if `count > 0 && WaveIsFirstLane()` does
  `InterlockedAdd(cMergedHistogramOut[i], count)` (requires zeroed destination, see above).
- `csCalculateExposure` (1x1x1):
  - `numSamples = cImageSize.x * cImageSize.y`; `filterSamplesMin = round(numSamples * cHistogramFilterMin)`;
    `filterSamplesMax = round(numSamples * cHistogramFilterMax)`.
  - Walk bins 0..63, `binSamples = cMergedHistogramIn[i]`; remove dark prefix against `filterSamplesMin` (also subtracting
    from `filterSamplesMax`), then clip the bright tail to remaining `filterSamplesMax`; accumulate
    `avgLogLuminance += (cHistogramMin + (i+0.5) * (cHistogramRange/64)) * binSamples`; divide by
    `max(numUsedSamples, 1)`.
  - `newExposureDirect = cExposureTarget / exp2(avgLogLuminance)`; save `newExposureDirectUnclamped`; clamp
    `newExposureDirect` to `[cMinExposure, cMaxExposure]` (`[1.0, 12.0]` shipped).
  - Target band: `changeFac = cExposureOut[0] / newExposureDirect`; if `changeFac > 1`:
    `changeFac = max(changeFac - cExposureTargetRange, 1); newExposureDirect = cExposureOut[0] / changeFac`; else
    `changeFac = min(changeFac + cExposureTargetRange, 1); newExposureDirect = cExposureOut[0] / changeFac`. With shipped
    `cExposureTargetRange = 0` this leaves `newExposureDirect` unchanged.
  - Progressive (`cProgressive != 0`): `lastExposure = cExposureOut[0]`; `adaptSpeed = (exposure > lastExposure) ?
    cAdaptationSpeedDown : cAdaptationSpeedUp` (i.e. **0.8 when brightening/rising, 1.0 when falling**);
    `diff = max(exposure/lastExposure, lastExposure/exposure)`;
    `fac = 1 - exp(-0.6 * (diff - 0.7) * cRealTimer.y * adaptSpeed)` (`cRealTimer.y` = `deltaRealTime` of `cbPerFrame`);
    `exposure = lastExposure + (exposure - lastExposure) * fac`. (`adaptSpeed` is the field named `SpeedDown` for going
    up and `SpeedUp` for going down.)
  - Outputs into the 96-float buffer (`cExposureOut`, 384 bytes; same resource as global `cExposureBuffer`):
    `[0] = exposure` (final), `[1] = newExposureDirect` (after band), `[2] = max(filterMin, 0)`, `[3] =
    min(filterMax, 1)`, `[4] = (avgLogLuminance - cHistogramMin) / cHistogramRange`, `[5] =
    (log2(cExposureTarget / exposure) - cHistogramMin) / cHistogramRange`, `[6] = max(cMinExposure,
    newExposureDirectUnclamped)`, `[7] = min(cMaxExposure, newExposureDirectUnclamped)`; `[16+i]` (`i = 0..63`) =
    `cMergedHistogramIn[i] / (numSamples * 0.5)` (debug bars) when `VISUALIZE_HISTOGRAM` is on (`RENDERENGINE_LEAN` is
    not defined in the shipped source). Indices 8..15 and 80..95 stay zero. Buffer is created with `[0] = 1.0`, so a fresh
    run starts at exposure 1.0. `cExposureBuffer` is declared as `shared global_table StructuredBuffer<float>
    cExposureBuffer : register(SB_SRV_REG6)` (`constants.fxh:331`) and is bound every frame (when enabled) to the same
    `[manager+0xc78]` buffer through wrapper `[manager+0xc80]`.

**Consumers and global flags (PROVEN).**

- `tonemap.fxh:107-174` `Tonemap(color, screenPos, applyEyeAdapt, isHDR)`: if `applyEyeAdapt`, `color.rgb *=
  cExposureBuffer[0]` first; then `exposure = cExposure`; if HDR `exposure *= (1 + cHDRExposure)`; `color.rgb *= exposure`;
  clamp `>= 0`; `FixLows`, `ApproxACES`/`Scherzinger`/`ApproxACES2020` chosen by `GCF_USE_NEW_TONEMAPPING` and HDR, then
  `FixBanding`. `posteffect_tonemap.fx` calls `Tonemap(inputColor, screenPos, useEyeAdapt = GCF_EYE_ADAPT, isHDR =
  GCF_USE_HDR)`; `composite.fx:91` and `phoenix_gui.fx:1593` also call `Tonemap` with the flag. `light.fx:963-965` (bloom)
  multiplies its exposure by `cExposureBuffer[0]`; `deferred_shading.fx:169`, `overlay.fx:210`, `upscaling.fx:114/144`,
  `pathtrace.fx` (`1383`, `4597`, `4759`, `4763`) also read `GCF_EYE_ADAPT`/`cExposureBuffer`. So the eye multiplier is
  applied to linear scene colour before the ambient `<Exposure>` (`cExposure`, §6.5 INFERRED link) and the tone curve.
- Unshaded helpers in `functions_eye_adaptation.fxh`: `GetUnshadedExposureFactor()` = `1` if `!GCF_EYE_ADAPT` else
  `1 / cExposureBuffer[6]`; `...Instant()` = `1 / cExposureBuffer[0]`; `...InstantClampedToMax()` = `1 /
  cExposureBuffer[7]`; `GetUnshadedExposureFactorSessionBased()` = if `GCF_EGYPT_SESSION` then
  `InstantClampedToMax()` else `Instant()` (comment: "The egypt session is very bright. This leads to outlines that are
  very dark so we added this hack."). These feed `borderline.fx`, `outlines.fx`, `gradient_circle.fx`, `misc*.fx`,
  `ghost.fx`, `debug.fx`, `functions_particles.fxh:229` (and `ANNO117-06-SHADERS.md` line 932 for the path tracer).
- `GCF_EYE_ADAPT = 1<<1` (`2`) in `cbPerFrame` (`cGlobalFlags` at writer buffer `+0x124`, block offset `+0xa4`), writer
  `0x142564bd0`: `cl = (byte[manager+0xc30] != 0 && (byte[V+0x28] & 1) != 0)` is computed at
  `0x142565c42..0x142565c61`; in the branch where byte `[arg1+0x70] != r14b` (`0x142565c63..c67`), `or eax, 2`
  (`0x142565cb0`, bytes `83 C8 02`) / `and eax, 0FFFFFFFDh` (`0x142565cb5`, `83 E0 FD`) and store `[arg1+0x124]`
  (`0x142565cb8`). The same `manager+0xc30 && (V+0x28 & 1)` gates the pass body (`0x142653774..794`).
- `GCF_EGYPT_SESSION = 1<<12` (`0x1000`) and `GCF_ALBION_SESSION = 1<<11` (`0x800`), same writer with
  `Q = [[0x1472e7260]+0x20]`: `Q != 0 && byte[Q+0xd6] == 3` sets Albion bit 11 (`cmp 0x142566076`;
  `bts eax,0Bh` `0x14256610d` / `btr eax,0Bh` `0x142566113`, store `0x142566117`); `Q != 0 && byte[Q+0xd6] == 4` sets
  Egypt bit 12 (`cmp 80 B9 D6 00 00 00 04` at `0x1425660af`; `bts eax,0Ch` `0x14256616b` / `btr eax,0Ch`
  `0x142566171`, store `0x142566175`); bit 13 comes from helper `0x142553160` returning `Q+0x70` (`[[Q+0x70]+0x268] != 0`,
  `bts/btr` at `0x1425661d0/0x1425661d6`). So an Egyptian session gives `GCF_EGYPT_SESSION = 1`; Roman/other sessions give 0.
  (`Q+0xd6` writer and enum definition UNKNOWN; the mapping 3 = Albion, 4 = Egypt is read off the flag names and the
  condition.)
- `V+0x28` is the view-flags dword/byte written by render-stream command **66 (`0x42`)** in dispatcher `0x1422c0ae0`:
  case 66 at `0x1422c247f..0x1422c24f6` resolves the target view (`0x1422cb1b0(arg1, index, 10)` when an index >= 0 is
  given, else fallback view `[0x14746f610]+0x40`) and stores the command's value into `i[target+0x28]` (`mov [rax+28h],
  ebx` at `0x1422c24f6`). No plain static writer of bit 0 was found besides this; the sender of command 66 is not traced
  (protected/scrambled). Bit 1 of `V+0x28` is used separately for the camera-bound sun (`ANNO117-06-ATMOSPHERE.md` §9).

**Egyptian vs Roman (PROVEN engine data + shipped ambient XML; INFERRED only where stated).**

- Same eye adaptation code and defaults in both sessions: same manager ctor/slot 3 values, target 0.18 at every
  hour, max exposure 12, min 1, histogram -12..4, filter 0.2..0.9, progressive 1.0/0.8. The only
  session-dependent eye-adaptation difference
  is `GCF_EGYPT_SESSION` (bit 12, `Q+0xd6 == 4`) which makes `GetUnshadedExposureFactorSessionBased()` use
  `cExposureBuffer[7]` = `1 / min(12, unclamped)` for Egyptian sessions instead of `cExposureBuffer[0]` = `1 / exposure`;
  they differ only when the unclamped target is below `cMinExposure = 1.0` (bright scenes: `[0] = 1` while `[7] = raw < 1`,
  giving a larger unshaded/highlight factor; for raw >= 1 they are equal). `generated_grass.fxh:490` also tests
  `GCF_EGYPT_SESSION` for the Egyptian grass albedo colour.
- Shipped ambient files (`data/base/config/engine/ambientsettings/`, extracted copies read read-only): `amb_egypt_01.xml`
  has `<Exposure>0.28</>` vs `amb_roman_01.xml` `<Exposure>0.55</>`; both `<ToneMappingEnabled>1</>`,
  `<ToneMappingMaxLinear>0.7</>`, `<ToneMappingWhite>1.7</>`, LUTs `roman_01_hdr.exr` / `neutral_01_hdr.exr`. Egypt lighting
  values in these samples: `<SunStrength>50.697</>`, `<MoonSkyStrength>0.198</>`,
  `<GroundAlbedo>0.82,0.65,0.47</>`, `<MieScaleHeight>695.439</>`,
  `<RayleighScattering>0.01568628,0.1176471,0.509804</>`, `<CamYRotOffset2>1.9896754</>`; Roman:
  `<SunStrength>15</>`, `<MoonSkyStrength>0.17</>`, `<GroundAlbedo>0.439216,0.756863,0.866667</>`,
  `<MieScaleHeight>1200</>`, `<RayleighScattering>0.058,0.135,0.331</>`, `<CamYRotOffset2>-2.443461</>`.
- Eye adaptation can only **brighten** a frame: `cMinExposure = 1.0` and seed `[0] = 1.0`, so `cExposureBuffer[0] >= 1.0`
  always; frames whose trimmed geometric-mean luminance is already above 0.18 (average log2 luminance above
  `log2(0.18) ~= -2.47`) get raw exposure below 1 and clamp to 1.0. A brighter Egyptian frame therefore gets no darkening
  from eye adaptation; only the darker side can be lifted, up to 12x. Egypt's brighter look in the viewer cannot be
  evened out by eye adaptation lowering Egypt — any evening comes from lifting the darker side. The static `<Exposure>` is
  separate and multiplies after the eye multiplier in tonemap; its link to `cExposure` is INFERRED in §6.5. `cMirage`
  (bit 0x100) is on in Egypt per §6.1 but does not alter exposure.

**Viewer impact (PROVEN state; work needed).** Today `cGlobalFlags` in the viewer is 0 (§6.5), so `GCF_EYE_ADAPT` is
clear: `Tonemap` skips the `cExposureBuffer[0]` multiply, no `cExposureBuffer` SRV (register `SB_SRV_REG6`) is bound, and
all unshaded factors return 1. The Rust files `rust/files/src/eye_117.rs` and `rust/render/src/eye.rs` implement an
approximate eye: `eye_117::read` reads the installed slot-3 defaults at `0x1425b51d3..` and the 0.18 factor at
`0x142653a39`, plus `EyeAdaptionMaxExposure` from `globals.xml`; `eye.rs` reads the scene back as 96x60 pixels
(`glReadPixels` / PBO fence, at most every 0.05 s while moving, snaps when still) and applies its own `wanted`/`step`
rules. That is **CLOSE/APPROXIMATE**, not EXACT. To match the engine:

1. Measure the **central 80% x 80%** of the current view target at full resolution (`imageSize = int(W*0.8), int(H*0.8)`,
   offset centred; `0.8` from `manager+0xc34` read at `0x14251fae0`), not the whole frame and not 96x60 nearest samples;
   the game bins every pixel in 32x32 tiles (32x32x1 groups, tiles ordered `gID.x + gID.y*numTiles.x`) into 64 log2
   luminance bins over `[-12, 4]` with weights `(0.299, 0.587, 0.114)`, using `min(bin, 64)` as written (viewer clamps
   to bin 63).
2. Merge 64-bin per-tile histograms into one 64-bin histogram (zero the 256-byte merged buffer before merging each frame;
   the merge shader uses `InterlockedAdd`), then apply the shipped exposure math: trim to 20%..90% of `numSamples` by
   counts (`round(numSamples * filter)`), average bin centres weighted by remaining counts divided by
   `max(numUsedSamples, 1)`, `raw = target / exp2(avgLogLuminance)`, `clamped = clamp(raw, 1.0, 12.0)` with `12` from
   `globals.xml` and `1.0` from slot-3 defaults, target band (0), then progressive
   `fac = 1 - exp(-0.6 * (diff - 0.7) * dt * adaptSpeed)` with `dt = cRealTimer.y`, `adaptSpeed = 0.8` when rising and
   `1.0` when falling, seed `[0] = 1.0`; use the exact day/night target
   `0.18 * (nightFactor*ca8 + dayFactor*ca0 + (1-nightFactor)*(1-dayFactor)*ca4)` from `V+0x3c94/0x3c9c` and
   `manager+0xca0/ca4/ca8` (all 1.0 in shipped data, so 0.18 at every hour).
3. Keep the full 96-float exposure buffer and expose `[0]` (final), `[6] = max(1, raw)`, `[7] = min(12, raw)`, plus
   debug `[2..5]`, `[16..79]`; bind it as `cExposureBuffer` (global SRV slot 6) and apply `color.rgb *=
   cExposureBuffer[0]` inside tonemap before `cExposure` and before bloom/tonemap consumers (`tonemap.fxh:107-174`,
   `light.fx:963-965`).
4. Set `GCF_EYE_ADAPT` only when `manager+0xc30 && (V+0x28 & 1)`; for the Egyptian session set `GCF_EGYPT_SESSION` (from
   `Q+0xd6 == 4` in engine, section/template value in the viewer) and switch the session-based unshaded factor to
   `1 / cExposureBuffer[7]` instead of `1 / cExposureBuffer[0]`; keep other unshaded consumers on
   `1 / cExposureBuffer[6]` when eye adapt is on (else 1).

**UNKNOWN / not traced.**

- All code at `>= 0x1478ed000` was not read: protected `globals.xml` max-exposure reader `0x14aead800` and the wiring/order
  of `EyeAdaptionMaxExposure -> [manager+0xc4c]` via thunk `0x1425b91d0`/`0x14042e8e0`; protected caller `0x14ac6b680`
  of resource resolver `0x142650210`; protected resource-wrapper bind methods; any protected writers to
  `manager+0xca0/0xca4/0xca8/0xcac/0xcb0` or `V+0x28` bit 0.
- Sender of render-stream command **66 (`0x42`)** that writes `V+0x28`; whether `EyeAdaptionEnabled` (COptionsManager
  `obj+0x280`) reaches `manager+0xc30` or `V+0x28` bit 0 through script/protected code; default of the option is 0 and no
  plain reader was found.
- Writer and enum definition of `Q+0xd6` (values 3 -> Albion bit 11, 4 -> Egypt bit 12 proven in the flag writer;
  writer of the session byte itself not found).
- Where `cMergedHistogramOut` (manager+0xc70) is zeroed each frame: the merge shader uses `InterlockedAdd` on the same
  buffer bound as In and Out, and no clear instruction is visible in `0x142653740` or `0x14251fae0` (maybe a resource
  wrapper / frame pipeline detail; viewer must zero it explicitly). The vtable `+0xA8/+0x1D8` calls between the three
  dispatches and the meaning of byte `[arg1+0x70]` guarding the `cGlobalFlags` bit writes in `0x142564bd0` are not decoded.
- `+0xcb0` (ctor 1) and `+0xca0/+0xca4/+0xca8/+0xcac` have no other plain writers found; `+0xcb0` reader not traced.
  `+0xc34` 0.8 is now proven as the image-scale reader in `0x14251fae0`.
- The shipped shader's `min(bin, 64)` top edge (bin 64 on a 64-entry histogram) is left as written; its real GPU consequence
  (driver clamp / wraparound) was not measured.
