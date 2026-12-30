# Anno 1800 TextureManager (RTTI ZIH)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [How the system works (plain words)](#how-the-system-works-plain-words)
- [1. Identity and purpose](#1-identity-and-purpose)
- [2. Responsibilities](#2-responsibilities)
- [3. Operations](#3-operations)
- [4. Internal state and ownership](#4-internal-state-and-ownership)
- [5. Resources](#5-resources)
- [6. Dependencies](#6-dependencies)
- [7. Events](#7-events)
- [8. Lifecycle](#8-lifecycle)
- [9. Runtime behaviour](#9-runtime-behaviour)
- [10. Failure handling](#10-failure-handling)
- [11. Supporting classes and symbols](#11-supporting-classes-and-symbols)
- [12. Evidence and unresolved questions](#12-evidence-and-unresolved-questions)
- [13. Completeness matrix](#13-completeness-matrix)
- [14. Migrated findings from Old docs](#14-migrated-findings-from-old-docs)
- [Player-logo lookup in the atlas (E29, 2026-12-26)](#player-logo-lookup-in-the-atlas-e29-2026-12-26)
<!-- contents: end -->

Functional reconstruction of the render-engine texture manager of Anno1800.exe. Sources: the class recovery
(`research/anno1800/engine/managers/dossiers/CTextureManager__ZIH.*`), Binary Ninja through the job bridge (decompile / disasm / xrefs), and
byte reads of `tools/Anno1800.exe` (vtable slots, rip-relative targets, string references). Archive checks with
`work/engine/scan/rda-index.tsv`. No viewer run. Labels: PROVEN / INFERRED / UNKNOWN / NOT FOUND.

## How the system works (plain words)

The texture manager is one of the about 40 render-engine managers that `rd3d::CRenderEngine` keeps in an array and
drives every frame. ZIH is the **API-independent base** of the manager. It is never instantiated on its own: the
DirectX 11 device builds a ZIK object and the DirectX 12 device builds a ZEQ object. Both constructors call the ZIH
constructor first and then install their own vtables. ZIH holds the shared logic. ZIK and ZEQ add the API-specific
object factories.

What the shared logic does:

1. **File textures by name.** A path is normalised in `0x141ebca50`: lower case (skipped when the third character is
   `:`), `\` to `/`, leading `/` removed unless the name starts with `//` (details in 9.1). There is **no folder, skin
   or space guessing**: after that the requested name is used as given. A name that ends in `_0.dds`, `_1.dds` or
   `_2.dds` gives no texture at all (`0x141ebd2b4`, `0x141ebd30b`, `0x141ebd35e` -> `0x141ebd539`, which returns
   nothing); a same-stem name with another extension from `psd/png/tga/dds` already loaded also returns nothing. The
   file is `<name without its ending>_<level>.dds` (`%ls_%u.dds`, `0x141ec11f0`), level walked down from the Texture
   quality (`manager+0x48`, 0 best) to the first shipped `_<level>.dds` (`0x141ec1750`; streamed path `0x141ec1830`),
   and if none is shipped the requested name is asked for as it is (`0x141ec17ac`): so `perlin_noise.dds`, which has no
   `_0.._4` family, is found. Shipped level files are probed once per request (`0x141e37b10` -> `0x140080500`) into
   bytes `tex+0x38..0x3c`; UI paths (`data/ui/`) clear levels 1..4 (only `_0.dds`). Loaded textures live in the tree
   `manager+0x1e0` keyed by requested name (and `+0x1f0` keyed by the resolved file name for the resource loader);
   waiting ones in the queue `+0x160`. **A missing name is not replaced by any guess**: the resource loader's failed
   open (`0x141f78c80`) marks the request done with no data, so the texture gets no view and stays cached empty; the
   binder falls back to the engine's zero/null default view. The only substitutions are the developer options in
   `Debugging` (`EnableFailureHighlighting` / `EnableTestDataHighlighting`, false by default), which copy
   `FailureTextureFileName` to `renderEngine+0x70` and `TestDataTextureFileName` to `renderEngine+0xb0` (9.1).
2. **Texture quality.** The manager copies the engine settings' texture-quality level (`[0x1462bc5e8]+0x180`) to
   +0x48. When the settings flag `+0x1b0 & 0x40` is set, it walks every loaded texture, rebuilds its `_<level>.dds`
   name and requests it again from the resource loader. The streamed-desc fillers (`0x141d35f00`, `0x141d68be0`) read
   `3 - [manager+0x48]` as a mip delta; ordinary DDS files upload their whole shipped block/mip chain verbatim and
   the quality setting only selects which `_<level>.dds` is opened.
3. **Streaming memory budget.** An embedded block at +0x50 tracks the bytes held by streamed textures (+0x130). It
   sets a hard budget of `max(0.3 x device memory value, ((3 - quality) << 29) + 0x10000000)` (+0x148) and a soft
   budget of 2/3 of that (+0x140). Each frame it drops mip levels of textures that have not been used for some time,
   working through four priority sets, until usage is back under budget.
4. **Named render targets / GPU textures.** `sub_141ebdc40` creates a named texture from a description and keeps it
   in a vector (+0x200). The manager also owns: a list of screen-relative targets (+0x218), resized every frame to the
   back buffer (or the frame's override target) times a per-target scale; a list of other API objects (+0x230) with a
   29-slot table (+0x2a0) guarded by the critical section `ITextureManager::m_pPredefinedCS`; a `RectCopyStagingTex`;
   and a texture atlas (`TextureManager TextureAtlas`, an array texture) that queued textures are copied into slice by
   slice. The atlas is bound to the shader variable `cTextureAtlasTex`.
5. **Bink movies.** Two maps (+0x280, +0x290) hold movie objects (`rd3d::CBinkMovie`). The manager pumps their frame
   queues and suspends movies that have not been drawn for more than 10 frames. When movie memory exceeds 0x4a00000
   bytes, it suspends every movie that has not been drawn for more than 1 frame.
6. **Lifecycle hooks.** These are the shared manager-interface slots (ZJS): create device resources, release all,
   release / restore (device reset pair), per-frame update, settings change and shutdown. The ZIK/ZEQ overrides call
   the ZIH bodies.

---

## 1. Identity and purpose

ZIH is the common base class of the Anno 1800 render texture manager: it owns all textures the renderer loads by
name, the streaming memory budget, named render targets, the texture atlas and Bink movie textures. Its constructor
binds the name `"CTextureManager"` to +0x10 (string 0x14520d928, call 0x141ebafcb). It publishes itself in the global
`[0x1462bc750]` (store at 0x141ebb408). **PROVEN.**

**Identity decision (ZIH vs ZIK / ZEQ).** The input lists one RTTI class, ZIH. Code shows it is **abstract**: ZIH
vtable 0x1452068e0 slots 18-22 and 24 hold `0x1443d7da0`, which calls a handler and then `abort` (disasm 0x1443d7da0).
That is a pure-virtual stub. The concrete managers are:

| API | Created in | Object size | Vtables installed after `0x141ebaf30` |
|---|---|---|---|
| DX11 | `sub_141d1d0b0` case 3 (0x141d1d137) | 0x4d0 | ZIK for ZIH 0x1451f4ca8, for REZ 0x1451f4d88, for NFW 0x1451f4c78 (+0x498) |
| DX12 | `sub_141d378e0` case 3 (0x141d37a44) | 0x540 | ZEQ for ZIH 0x1451f3300, for REZ 0x1451f33e0, for NFW 0x1451f3460 (+0x498) |

PROVEN by the instruction sequences at 0x141d1d14c..0x141d1d17c and 0x141d37a59..0x141d37a89. So "CTextureManager" names
the ZIH base, and the running object is always ZIK or ZEQ. The BN symbol `ITextureManager::m_pPredefinedCS` on
0x141ebaf30 is wrong. That function is the ZIH constructor; the string is only the name it gives the critical section at
+0x388 (0x141ebb453).

## 2. Responsibilities

- Load, cache and look up file textures by normalised path, with quality-level file variants (PROVEN: `sub_141ebca50`, `sub_141ec11f0`).
- Reload all textures when the texture-quality setting changes (PROVEN: slot 17 `0x141ebc2b0`).
- Keep the streamed-texture memory budget and evict mips when over budget (PROVEN: `sub_141dec590`, `sub_141dec6f0`; meaning of the device value INFERRED).
- Serve the resource loader (REZ callbacks): build the texture from loaded data, drop it, delete it (PROVEN: REZ slots 2, 7, 11).
- Create, track, resize and destroy named GPU textures / render targets (PROVEN: `sub_141ebdc40`, slot 9, slot 23, `sub_141ebe510`).
- Maintain the texture atlas array texture and bind it to `cTextureAtlasTex` (PROVEN: `sub_141ebf8c0`, slot 10, slot 12).
- Own and throttle Bink movie textures (PROVEN: slot 14, slot 7, `sub_141ebe830`, `sub_141ebf050`).
- Own the global `CImageInfos` object that reads `data/config/engine/imageinfos/imageinfos.dat` (PROVEN: ctor 0x141ebb3e4..0x141ebb3fa, `sub_141fccff0`).
- Release / recreate API objects on the device reset pair (slots 6 / 7; the reset trigger is INFERRED).

## 3. Operations

Own members from the input (22 bodies + 6 base stubs + 1 pure stub). Slot numbers are for the ZIH-interface vtable
0x1452068e0 (`[this]`) unless "REZ" (vtable 0x145206860 at +0x8, `this` = object+8). The vtable contents were read from
the exe file. Slots 2, 7 and 14 hold jump thunks 0x141d2ef70 / 0x141ebbce0 / 0x141ebc2a0 to the bodies listed.

| Operation / address | What it does | Trigger | Inputs | Outputs | Label |
|---|---|---|---|---|---|
| ctor `0x141ebaf30` | Builds all containers (below). Binds the name. Creates the "ThreadSafeQueue" lock object (+0xf8) and the load-queue component (+0x160, `sub_141e37560`, lock "ThreadSafeMap"). +0x50 = `([0x1462d7748]+0xd0 >> 1) & 1`. `sub_141dec590` budget. ZMP map holder (+0x1d8). BABJ pool (+0x248), BABE pool (+0x400). Deletes any old `[0x1462d8218]` and creates `CImageInfos` there. `[0x1462bc750]` = this. Critical section `ITextureManager::m_pPredefinedCS` (+0x388). Zeroes the 29-slot table +0x2a0 | ZIK/ZEQ creation | - | object | PROVEN |
| slot 0 `0x141ebb4b0` / REZ slot 0 `0x141f36be8` | Scalar deleting destructor (REZ thunk adjusts -8) | delete | flag bit 0 = free | - | PROVEN |
| dtor `0x141ebb4f0` | Deletes the +0x388 critical section. Clears globals `[0x1462bc750]`, `[0x1462d8218]` (pointer cleared, no delete in this body), `[0x1462d8228]`. Destroys the containers in reverse order. Resets vtable to ZJS | destruction | - | - | PROVEN |
| slot 2 `0x141d2ef70` -> `0x14f967050` | `+0x48 = [g_GraphicsSettings 0x1462bc5e8]+0x180` (texture quality). Returns 1. Thunk bytes `E9 DB 80 C3 0D`; body at `0x14f967050`: `48 8B 05 91 55 95 F6` (`mov rax,[1462BC5E8h]`), `8B 90 80 01 00 00` (`mov edx,[rax+180h]`), `89 51 48` (`mov [rcx+48h],edx`), `B0 01`, `C3` | UNKNOWN caller (manager-interface slot) | - | true | PROVEN (body, re-checked 2026-12-27); trigger UNKNOWN |
| slot 3 `0x141ebb6b0` | Copies 32 bytes (8 RGBA colours, ff alpha) to +0x3a0. Creates the named texture `RectCopyStagingTex` with `sub_141ebdc40` and stores it at +0x3d8. Returns 1 | Called first by ZIK slot 3 (`0x14f967230` -> call 0x14f967239) and ZEQ slot 3 (`0x141d5a960` -> call 0x141d5a969) | - | true | PROVEN; "create device resources" INFERRED; colour-table consumer UNKNOWN |
| slot 4 `0x141ebb7c0` | Release all. Spins (`sub_1443b9318`, import thunk) while load-queue count `+0x198` != 0. Hands every movie in maps +0x280 / +0x290 back to the BABJ pool (+0x248 vfunc +0x40) after its vfunc +8, keeping the pending (+0x250) and active (+0x268) vectors consistent (index at movie +0xc0). Deletes every texture in map +0x1e0. Clears both ZMP maps (`sub_141d88740` on +0x1d8). Deletes all +0x200 objects. For +0x230 objects calls vfunc +0x20 then deletes them. For +0x218 objects calls vfunc +0x78 then deletes them. Empties the vectors | ZIK slot 4 `0x141d2efe0` (after freeing handle +0x4b0) and ZEQ slot 4 `0x141d5aa20` tail-jump into it | - | - | PROVEN; caller of slot 4 UNKNOWN |
| slot 6 `0x141ebbc30` | For +0x200 objects calls vfunc +0xa0, for +0x218 objects vfunc +0x80, for +0x230 objects vfunc +0x38 | UNKNOWN | - | - | PROVEN; "release before device reset" INFERRED (mirror of slot 7) |
| slot 7 `0x14f9b6d60` | Mirror of slot 6 with vfuncs +0xa8 / +0x88 / +0x40. Then for each movie in +0x280 / +0x290 with queued frames (+0x70 > 0) calls `sub_141c74800` (pops one queued frame) | UNKNOWN | - | - | PROVEN; "restore after reset" INFERRED |
| slot 9 `0x141ebbe70` | Per-frame update. (a) `sub_141dec6f0(+0x50)`: budget enforcement. (b) For each +0x218 target with flags `+0x70 & 0x60`, takes a base size. Flag 0x20: the size of `[[0x1462d7748]+0x388]` (`+8` or `+0x48` object, +0x50/+0x54), or the device `[0x1462bc5e0]` vfunc +0x58 when that pointer is null. Flag 0x40: `sub_141db3740`. Computes `max(1, int(base x scale + 0.5))` with scales at +0x74 / +0x78 (0.5 = `[0x14550d700]`). On change calls vfunc +0x78 (release) and +0x70 (create from desc at +0x30). Increments `[0x1462d8208]` when the target grows | `CRenderEngine::BeginFrame` manager loop: for each `[[0x1462d7748]+0xf0+i*8]` (40 entries) whose slot 1 returns true, call +0x48 (0x141c41022..0x141c41048). ZIH slot 1 = `0x14006b010` returns 1. ZIK / ZEQ slot 9 call this body first | renderer state | resized targets | PROVEN |
| slot 10 `0x141ebbff0` | Pumps the load queue (`sub_141e37750(+0x160)`: unless `[0x1462d7748]+0x388` is set, moves up to 3 entries from the map into a vector). Then for each entry of map +0x3f0 (key int at node+0x20, texture at node+0x28) whose texture vfunc +0x10 reports ready, calls `sub_141ebf8c0(this, key, tex)` and erases the entry | ZEQ slot 10 `0x141d5ab60` calls it. Caller of slot 10 UNKNOWN | - | - | PROVEN |
| slot 12 `0x141ebc170` | On first use looks up the shader variable named `cTextureAtlasTex` in `[0x1462bc7e0]` (+0x10..+0x18 list, name at +8, lock +0x358) and caches it in +0x3e8. Then sets the atlas texture +0x3e0 on it (var vfunc +0x10, args 0,0,0xff,0) | UNKNOWN caller | - | binding | PROVEN |
| slot 14 `0x141ec1a00` | Movie throttle. For every movie in +0x280 / +0x290 not already suspended (+0x6c sign bit clear): if renderer frame `[0x1462d7748]+0x3e8` minus max(+0xb4, +0xb8) > 10, calls `rd3d::CBinkMovie::Suspend`. Sums `sub_141c73e50` (movie frame-texture bytes). If the sum > 0x4a00000 (immediate at 0x141ec1c75), suspends the movies idle > 1 frame | UNKNOWN caller | - | - | PROVEN |
| slot 17 `0x141ebc2b0` | Texture-quality change. Only if `[0x1462bc5e8]+0x1b0 & 0x40`: recomputes the budget (`sub_141dec590(+0x50)`) and +0x48 = quality. For every texture in map +0x1e0: gets its current resource name (REZ vfunc +0x48), builds the new name (`sub_141ec1750`, or `sub_141ec1830` when streaming +0x50, texture flags +0xbc bit0 set / bit1 clear and quality < 2), stores it at tex+0x60, re-keys map +0x1f0 (`sub_141e0f390` insert / `sub_141e07ba0` erase), and requests the file again (`sub_141f78490(0, name, REZ, 0, tex, 0x72, 0)`). Calls REZ vfunc +0x40 with the name. Finally `sub_14f9b6490([0x1462bc758])` (terrain scene) | settings change. Caller of slot 17 UNKNOWN | quality setting | reload requests | PROVEN |
| slot 23 `0x141ebe730` | Destroys one object of the +0x230 list. Under `m_pPredefinedCS` (+0x388) clears its entry in the 29-slot table +0x2a0. Swap-removes it from +0x230, calls vfunc +0x20, deletes it | 45 call sites load `[0x1462bc750]` and call +0xb8 (byte census), e.g. render message dispatcher `sub_141c46150` at 0x141c46c9f | object | - | PROVEN |
| slot 25 `0x141d2faf0` | `sub_141f0db60(+0x400)`: takes a 0x98-byte entry from the BABE pool. When the free vector is empty it refills it in a batch from the pool allocator vfunc +8 | REZ slot 11 calls `[this]+0xc8` | - | entry | PROVEN; "pool allocate" INFERRED |
| slot 26 `0x141ec1670` | Returns an entry to the BABE pool. If the entry is at its index (+0x90) in active vector +0x420, pushes it to +0x408, swap-removes it and calls pool vfunc +0x40 | REZ slot 7 calls `[this]+0xd0` | entry | - | PROVEN |
| REZ slot 2 `0x141ebd5d0` | Resource drop. Texture = request+0x58. When streaming is on (`[0x1462bc750]+0x50`), the texture has +0xbc bit0 and priority +0x94 < 4: removes it from the priority set at manager +0xb0+0x10·p or +0x70+0x10·p (`sub_141e06160`) and subtracts `sub_141dba310(tex)` (byte size) from +0x130. Then clears the request's output 0 to `[this-8]+0xc8()` | resource loader (REZ interface). Caller UNKNOWN | request | - | PROVEN |
| REZ slot 7 `0x141ebd6b0` | Resource delete. Deletes the texture at request+0x58. Returns the first data entry of request +0x60 vector through slot 26 | resource loader | request | - | PROVEN |
| REZ slot 11 `0x141ebd710` | Resource loaded (called directly from `0x141fbefc0` = REZ slot 10 at 0x141fbf038 after `LoadResource` flags 0x0D, priority 3, for `arg2+0x68` kind 1 or 4; `0x141fbefc0` uses the name at `arg2+0x48`). If request+0x41 is set: finds request name (+0x10) in map +0x1f0 (`q[owner+0x1e8]` at 0x141ebd73c with `owner` = manager+8). Texture = node+0x40. `sub_141dba920(tex,0)`. Request +0x50 = 0, +0x58 = tex. Gets a 0x98-byte pool entry via manager slot 25 (`[manager+0xc8]` = `0x141d2faf0`) and copies 16 bytes from `[request+0x38]` into it. Calls texture vtable slot 14 (+0x70 = DDS parser `0x141db9090`) at 0x141ebd80c (`[vt+0x70]`). On true attaches the entry (`0x141fbf110`) and calls REZ slot 6 (`0x141d5ad50`, upload queue) at 0x141ebd829 | resource loader / REZ slot 10 helper | request | texture filled | PROVEN |
| REZ slot 6 `0x141d5ad50` | Main-thread read completion. If request+0x41 set, request+0x58 (texture) non-null and buffer list `request+0x60..+0x68` non-empty (`t1 = (end-begin)>>3 != 0` at 0x141d5ad90), pushes a 0x20-byte entry `{tex +0x58, buffer +8, number +0x50, first buffer}` into vector `mgr+0x4b8` (or grows via `0x141d73fb0`). Empty buffer list (failed open) returns without queueing anything | resource loader | request | pending upload entry | PROVEN |
| method `0x141ebdc40` | Create a named (non-file) texture. API factory slot 20 (`+0xa0`; abstract in ZIH, ZIK `0x141d2f820` makes a 0x148-byte object, ZEQ/12 `0x141d5afa0` makes a 0x198-byte CTexture12). Sets the name (+0x60, copy at 0x141ebdc92). Clears desc+0x1c bit0. Calls texture vtable slot 15 (+0x78 = `0x141db9d60` Create/init) at 0x141ebdca7. Refcount +8 += 1. Flag +0xd0 = 1. Pushes to vector +0x200. If desc+4 == 2 also issues a TLS render-context call (vfunc +0x180, 0x15, -1). On failure deletes via vt0 and returns null | 63 direct call sites after loading `[0x1462bc750]` (byte census), plus slot 3 and `sub_141ebf8c0` | desc, name, flag | texture or null | PROVEN |
| method `0x141ebf8c0` | Atlas update for slice `key`. Requires the source texture ready (vfunc +0x10). Creates the atlas `TextureManager TextureAtlas` (+0x3e0) on first use with `key+5` slices. Rejects a source whose format word (+0x8c) or mip count (+0x98 & 0x3ff) differs. If `key` ≥ the atlas slice count, makes a bigger atlas, copies all old slices (context vfunc +0x158), frees the old atlas (`sub_14f9b7500`). Copies every mip of the source into slice `key` (vfunc +0x158) and issues vfunc +0x180 (0x15) | slot 10 | key, texture | 1 / 0 | PROVEN |
| inherited `0x14006b010` (slots 1, 5; REZ 3, 6) | returns true | slot 5 = `EssentialsLoaded()` in BeginFrame (string 0x1451e4990, loop at 0x141c40d31) | - | true | PROVEN |
| inherited `0x14004ee00`, `0x140068c00`, `0x1400783c0`, `0x141fbef30`, `0x141fbefc0` | base no-op / return 0 / return false; REZ slots 1 and 10 are shared REZ bodies | base | - | - | PROVEN (bodies); roles UNKNOWN |
| `0x1443d7da0` (slots 18-22, 24) | pure-virtual stub (handler + abort) | - | - | - | PROVEN |

**Additional ZIH methods found in this pass (not in the input list).** They take the manager as `this` and use its
offsets:

| Address | What it does | Label |
|---|---|---|
| `sub_141ebca50` (53 direct sites, 2944 B) / `sub_141ebc9f0` (9; default desc) | Load texture by path: normalise (lower, `\`->`/`, trim leading `/` unless `//`); test-data/failure debug substitutions only when the render engine's wstrings are non-empty (debug options off by default); hard reject `//ubisoft.org`/`Anno7`; lookup in +0x1e0 (refcount++ on hit); same-stem other-extension check against `psd/png/tga/dds` (returns null if already loaded); reject `_0.dds`/`_1.dds`/`_2.dds`; lookup waiting queue +0x160; otherwise create via slot 20 (`[vt+0xa0]` at 0x141ebd4c0), copy desc to tex+0x80..+0x9f, store requested name at tex+0x40, enqueue `sub_141e37950(+0x160)`; full flow in 9.1 | PROVEN |
| `sub_141ec11f0` (208 B) | Builds `"%ls_%u.dds"` (0x14520d238) from the name cut at the last `.` + level; if the name has no `.`, the output stays empty (returns at 0x141ec12b1) | PROVEN |
| `sub_141ec1750` / `sub_141ec1830` | Choose the quality level. `1750`: start at `mgr+0x48`, walk down to the first level whose availability byte `tex+0x38+level` (level < 5) is set, build the name with `141ec11f0`; if `[renderEngine+0xd0] & 1` is 0, `mgr+0x48` is negative, or no level 0..q exists, copy the requested name as is (raw fallback at 0x141ec17ac). `1830` (streamed, quality 0/1): walk from `[CEngineSettings+0x180]` down for the full name (arg3); also walk from level 2 down for the first coarse file (arg4) and set its out flag 1 when a coarser-than-chosen level exists, else arg4 = arg3 and flag 0; raw fallback into both. Details and bytes in 9.1 | PROVEN |
| `0x141dba820` / `0x141dba8d0` / `0x141e37550` | Load-queue interface on `tex+0x30` (vtable `0x1451f2100`): start callback `820` (clears levels 1..4 for names starting `data/ui/`/`data\ui\`, then `0x141ec0ee0`); level-name getter `8d0` (`%ls_%u.dds` of `tex+0x40` + level); existence-byte setter `750` (`b[obj+level+8]`, level < 5) | PROVEN |
| `0x141e37b10` | Existence probe for levels 0..4: builds each level name via slot +0x18, cuts at a pipe (wchar 124), asks VFS `0x140080500`, calls slot +0x20 setter. Run sync for priority 3 (`0x141e37950` -> `0x141e37b10` at 0x141e37a17), else as worker job (`0x141f23df0` -> `0x141e37b10` at 0x141f23e01); waiting lookup `0x141e37a40`; pump `0x141e37750` takes <=3 checked entries per call | PROVEN |
| `sub_141dec590(+0x50)` | Budget: device `[0x1462bc5e0]` vfunc +0xe8 fills a struct; value x 0.3 (`[0x14550d950]`); hard = max(that, ((3 − quality) << 29) + 0x10000000) at +0x148; soft = hard x 2/3 at +0x140 | PROVEN (meaning of the device value INFERRED: video memory size) |
| `sub_141dec6f0(+0x50)` | Budget enforcement (skipped when +0x50 off or `[0x1462d7748]+0x388` set): drains a completion queue; while usage +0x130 > soft budget walks the 4 priority sets (+0x70..) and drops mips (`sub_141ebd840`) of textures whose last use +0xc0 is old; when above the hard budget forces more | PROVEN (structure); thresholds per texture partly UNKNOWN |
| `sub_141ebd840` | Marks a texture (+0xcc \|= 8) and queues it for mip drop | PROVEN (queueing); GPU effect UNKNOWN |
| `sub_141ebe620` (17) | Create an API object via slot 22 (`+0xb0`, ZIK makes a 0x58-byte ZIA), init vfunc +0x18, push to +0x230, optionally store in slot table +0x2a0[index < 0x1c] under +0x388 | PROVEN; object kind UNKNOWN |
| `sub_141ebe510` (4) | Destroy a screen-relative target: remove from +0x218, also from +0x3c0 when flags +0x70 & 6, release | PROVEN |
| `sub_141ebe830` | Open a movie by path into maps +0x280 / +0x290 (calls `sub_141c73810`, which writes the same +0x6c flags `CBinkMovie::Suspend` uses) | PROVEN (map use); "movie open" INFERRED |
| `sub_141ebf050` | Release a movie: refcount +8 −1, at 0 erase from +0x280 | PROVEN; called from render message dispatcher 0x141c478cf |

## 4. Internal state and ownership

Offsets from the ZIH object start. The input layout lists REZ-slot offsets relative to +0x8; corrected here.

| Offset | Meaning | Evidence | Label |
|---|---|---|---|
| +0x0 / +0x8 | ZIH vtable (ZJS interface) / REZ vtable (resource-loader interface) | ctor 0x141ebafd3 / 0x141ebafdd | PROVEN |
| +0x10..+0x30 | std::string name `"CTextureManager"` (cap 0xf) | 0x141ebafcb | PROVEN |
| +0x30 | list head (0x48-byte sentinel node), base-class member | ctor | PROVEN type; use UNKNOWN |
| +0x40 | qword 0 | ctor | UNKNOWN |
| +0x48 | texture-quality level (copy of `[0x1462bc5e8]+0x180`) | slot 2, slot 17; read by 0x141d35f76 and 0x141d68c4e as `3 − q` | PROVEN |
| +0x50 | streaming enabled byte (`([0x1462d7748]+0xd0) >> 1 & 1`). Start of the budget block passed to `sub_141dec*` | ctor `0x141ebb104..116` (`mov rax,[1462D7748h]; mov edx,[rax+0D0h]; shr edx,1; and dl,1; mov [rsi],dl` with rsi = mgr+0x50) | PROVEN |
| +0x70 / +0xb0 | two arrays of 4 containers (stride 0x10), per texture priority (+0x94 < 4) | ctor eh-vector 0x141ebb023 / 0x141ebb042; REZ slot 2 | PROVEN |
| +0xf0 / +0xf8 | +0xf0 object from `sub_14fa39ea0`; +0xf8 lock named "ThreadSafeQueue" | ctor | PROVEN (names); queue role INFERRED |
| +0x100 | tree head with self-pointer (0x10 node) | ctor | UNKNOWN use |
| +0x130 | streamed bytes in use (−= in REZ slot 2) | 0x141ebd5d0 | PROVEN |
| +0x140 / +0x148 | soft / hard budget | `sub_141dec590` (+0xf0/+0xf8 of block) | PROVEN |
| +0x158 | 0x96 (150) | ctor | UNKNOWN meaning |
| +0x160..+0x1d0 | load-queue component: lock "ThreadSafeMap", map, two sub-containers, vector; +0x198 = pending count | `sub_141e37560/37750/37950` | PROVEN |
| +0x1d8 | ZMP object holding map +0x1e0 (texture by normalised requested name = key copied from `tex+0x40` +0x0, value at node+0x40 = texture) and map +0x1f0 (texture by resolved file name = key from `tex+0x60`, for REZ slot 11) | ctor, `sub_141d88740`, slot 17, REZ slot 11, `0x141ec100e`/`0x141ec1062` | PROVEN |
| tex+0x38..+0x3c | per-level existence bytes 0..4 (1 = `<stem>_<level>.dds` exists in VFS); cleared for levels 1..4 when the requested name starts with `data/ui/` or `data\ui\` | setter `0x141e37550` from probe `0x141e37b10`; read at `0x141ec1796`/`0x141ec18a7`/`0x141ec192e`; cleared at `0x141dba8b0` (`mov dword [entry+9],0`) | PROVEN |
| tex+0x40 | requested name (std::wstring), normalised by `0x141ebca50` | written `0x141ebd51a`; getter vt9 `0x141b11140` (`lea rax,[rcx+40h]`); key of map +0x1e0 | PROVEN |
| tex+0x60 | resolved file name (std::wstring) chosen by `0x141ec1750`/`0x141ec1830` | written `0x141ec0fd7`; key of map +0x1f0; set in `0x141ebdc40` for named textures | PROVEN |
| tex+0x80..+0x9f | 32-byte CTextureDesc copy; `+0x9c` bit0 = streamable flag (desc+0x1c & 1, forced 0 for `data/ui/`), bits1..3 from desc, `+0xd0` = named | copied `0x141ebd4d1..4ef`; desc bit cleared/set `0x141ebd4e8`: `and byte [rax+9Ch],0FEh; or byte [rax+9Ch],dil` | PROVEN |
| +0x200 | vector of named textures created by `sub_141ebdc40` | 0x141ebdc40 | PROVEN |
| +0x218 | vector of screen-relative targets (flags +0x70, scale +0x74/+0x78) | slot 9, `sub_141ebe510` | PROVEN; appender NOT FOUND in this pass |
| +0x230 | vector of slot-22 API objects | `sub_141ebe620`, slot 23 | PROVEN |
| +0x248 / +0x250 / +0x268 | BABJ pool (owned, ctor 0x141ebb21c) with pending and active movie vectors | slot 4 | PROVEN |
| +0x280 / +0x290 | movie maps (value node+0x40 / node+0x20) | slots 4, 7, 14 | PROVEN |
| +0x2a0..+0x388 | 29 (0x1d) object slots | slot 23 loop, ctor memset 0xe8 | PROVEN |
| +0x388 | pointer to critical section "ITextureManager::m_pPredefinedCS" | ctor 0x141ebb453, dtor | PROVEN |
| +0x3a0 | 8 RGBA colours (32 bytes) | slot 3 | PROVEN write; reader UNKNOWN |
| +0x3c0 | vector of targets visited each BeginFrame (vfunc +0x90) when no override target | 0x141c40f3f..0x141c40f6b | PROVEN |
| +0x3d8 | `RectCopyStagingTex` | slot 3 | PROVEN |
| +0x3e0 / +0x3e8 | atlas texture / cached `cTextureAtlasTex` variable | `sub_141ebf8c0`, slot 12 | PROVEN |
| +0x3f0 | map slice-index -> pending source texture | slot 10 | PROVEN; inserter NOT FOUND in this pass |
| +0x400 / +0x408 / +0x420 | BABE pool (owned, ctor 0x141ebb34e) / free vector / active vector (index at entry +0x90) | slots 25, 26 | PROVEN |
| +0x438..+0x490 | vectors (+0x438, +0x450, +0x468, +0x480) destroyed in the dtor. +0x480 is appended by `sub_141c431f0` and consumed by ZIK slot 24 `0x141d2fa10` | dtor, 0x141c43208 | PROVEN; meaning INFERRED (deferred release list) |

Lifetime rules: all containers are created by the ctor and destroyed by the dtor (PROVEN). Textures and movies are
reference counted at object +0x8 (`sub_141ebdc40` += 1, `sub_141ebf050` −= 1) (PROVEN). Globals owned: `[0x1462bc750]`
(this), `[0x1462d8218]` (CImageInfos, BAIM, 0x80 bytes) (PROVEN).

## 5. Resources

- `data/config/engine/imageinfos/imageinfos.dat`: read by `CImageInfos` (`sub_141fccff0`, created by the ctor). Present
  in the shipped archives (entries up to data33.rda, 305,856 bytes). PROVEN. Parser content UNKNOWN (not traced).
- Texture files `<name>_<level>.dds`: built by `sub_141ec11f0`. Shipped archives hold `_0`..`_4.dds` variants (22,442 /
  21,488 / 21,487 / 18,561 / 17,560 names in the index). PROVEN for the name rule; per-level selection range (< 5) PROVEN.
- Bink movies (`.bk2`, 109 index entries under `data/ui/video/...`): stored in the movie maps. Link to the file type is
  INFERRED (class name `rd3d::CBinkMovie`).
- GPU resources: named textures and render targets (`RectCopyStagingTex`, `TextureManager TextureAtlas`; derived code
  also names `TextureManager OnePixelTexture R8G8B8A8, color: 0x%08x` 0x141ebe15d, `... R8` 0x141ebe35a, `... R16`
  0x141eb7b4e, `TextureManager11 MapBuffer` 0x141d2f6b5). PROVEN string uses; those functions were not decoded.

## 6. Dependencies

| Direction | Partner | Evidence | Label |
|---|---|---|---|
| reads | engine settings `[0x1462bc5e8]` +0x180 (texture quality), +0x1b0 bit 0x40 | 0x14f967050, 0x141ebc2d8 | PROVEN |
| reads | render engine `[0x1462d7748]` +0xd0, +0x388 (frame override target, set by BeginFrame `*0x388 = arg2`), +0x3e8 (frame counter) | slot 9/14, ctor, BeginFrame | PROVEN |
| calls | device `rd3d::CDevice3D` `[0x1462bc5e0]` vfunc +0x58 (output size), +0xe8 (adapter info) | 0x141ebbf17, 0x141dec5ec | PROVEN calls; meanings INFERRED |
| calls | shared-variable manager `[0x1462bc7e0]` (shader variable list) | slot 12 | PROVEN |
| calls | resource loader `sub_141f78490` with REZ interface, mode 0x72 | slot 17 | PROVEN |
| calls | job system `sub_1400ca070` with a ZQB job object | `sub_141e37950` | PROVEN |
| calls | `rd3d::CBinkMovie::Suspend`, `sub_141c74800`, `sub_141c73e50`, `sub_141c73810` | slots 14, 7; `sub_141ebe830` | PROVEN |
| calls | terrain scene `[0x1462bc758]` via `sub_14f9b6490` after a quality reload | 0x141ebc882 | PROVEN |
| called by | `CRenderEngine::BeginFrame` (slot 5 EssentialsLoaded, slot 1 + slot 9, list +0x3c0) | 0x141c40d31, 0x141c41022, 0x141c40f3f | PROVEN |
| called by | render message dispatcher `sub_141c46150` (slot 23 at 0x141c46c9f, `sub_141ebf050` at 0x141c478cf) | disasm | PROVEN |
| called by | 335 instructions load `[0x1462bc750]`; byte census of the next call: `sub_141ebdc40` 63, `sub_141ebca50` 53, slot 23 45, `sub_141ebe620` 17, slot 22 12, `sub_141ebc9f0` 9, slot 20 4 | file scan | PROVEN counts (heuristic, ±) |
| results to | device texture loaders read +0x48 (`sub_141d35f00` DX12, `sub_141d68be0`) | 0x141d35f76, 0x141d68c4e | PROVEN |

## 7. Events

No event dispatcher or event name was found. Received: render-engine manager calls (BeginFrame loop), render
messages in `sub_141c46150` (switch cases call slot 23 and `sub_141ebf050`), resource-loader callbacks (REZ slots 2 / 7
/ 11). Generated: resource-load requests (`sub_141f78490`), load jobs (`sub_1400ca070`). PROVEN for the listed sites.
Event-system use: NOT FOUND.

## 8. Lifecycle

1. **Creation**: device factory slot 7 of ZIX (DX11 vtable 0x1451f5638, slot at 0x1451f5670 = `sub_141d1d0b0`) or ZFH
   (DX12 0x1451f3fb8, slot 0x1451f3ff0 = `sub_141d378e0`), component id 3 -> `new` 0x4d0 / 0x540, ZIH ctor, derived
   vtables. PROVEN. Who calls slot 7 with id 3: UNKNOWN. Placement in `CRenderEngine+0xf0` array: INFERRED (switch ids
   0..0x26 match the 40-entry array walked by BeginFrame).
2. **Initialization**: ctor (globals, budget, CImageInfos). Slot 3 (device resources). Slot 2 (quality). PROVEN bodies;
   call order UNKNOWN.
3. **Registration**: global `[0x1462bc750]`. PROVEN.
4. **Active / updates**: first frames: slot 5 `EssentialsLoaded()` = true. Each frame: slot 9 (resize + budget). Slot 10
   (queue + atlas), slot 12 (atlas binding) and slot 14 (movie throttle) are per-frame by their content, but their callers
   are UNKNOWN. Settings change: slot 17. Device reset: slots 6 / 7 (INFERRED).
5. **Shutdown**: slot 4 releases everything after the load queue is empty. PROVEN body.
6. **Destruction**: slot 0 / dtor 0x141ebb4f0. PROVEN.

## 9. Runtime behaviour

- Texture memory adapts to the quality setting and the device value. Mips are dropped when usage passes 2/3 of the
  budget, and eviction is forced above the full budget. PROVEN code; real numbers on a machine: UNKNOWN (no run).
- Loading is asynchronous, with at most 3 queue items moved per `sub_141e37750` call (`i < 3`). PROVEN.
- Screen-relative targets follow the back buffer or the frame override target every frame, rounded with +0.5 and at
  least 1. PROVEN.
- Movies are suspended after 10 frames without use, or after 1 frame when movie memory > 0x4a00000 bytes. PROVEN.
- Quality changes reload every file texture as `_<level>.dds`, falling back to lower levels whose availability byte is
  set. PROVEN.
- Viewer impact: the viewer must pick `_<level>.dds` with this rule, reading the quality from settings, and must not
  hard-code `_0`.

### 9.1 File-texture name, quality level, cache, loader and missing-name behaviour (job 26; PROVEN in installed Anno1800.exe, 2026-12-27)
> **[Job 221A, added 2026-12-30: confirmed 2026-12-30]** §9.1 failure path and quality selection confirmed: `0x141ec1830`, `0x141ec0ee0`, `0x141ec1750`, `0x141f78dc2`, `0x141f78f95`, `0x141d5ad90`, `0x141d688b0`/`0x141d68934`, `0x141d42fb6`/`0x141d4307a`; default null view details format 28 (`R8G8B8A8_UNORM`), mapping `0x1688`, Texture2D at `[0x1462bc5f0]+0x148`; failure/test textures are shipped but developer options off by default (`0x140a6d6a6`/`0x140a6d704`). See `docs/shared/fixes/animation-and-feedback.md`, "Job 221A".

All addresses below were re-read in the installed `Anno1800.exe` (`tools/Anno1800.exe`, plain `.text`; no
protected code is needed for these rules). Label: **PROVEN** = instruction/bytes or shipped file checked; **INFERRED**
/ **UNKNOWN** marked where it applies.

**Class, vtables, factory (re-checked).** ZIH ctor `0x141ebaf30` stores `[0x1462bc750] = this` at `0x141ebb408`
(`4C 89 35 41 13 40 04`). Slot 2 thunk `0x141d2ef70` (`E9 DB 80 C3 0D`) jumps to `0x14f967050`; its 17 bytes are
`48 8B 05 91 55 95 F6 8B 90 80 01 00 00 B0 01 89 51 48 C3` = `rax=[0x1462bc5e8]; edx=[rax+0x180];
[rcx+0x48]=edx; return 1` (same thunk in both backends). DX11 factory `0x141d1d0b0` case 3 `0x141d1d137`
(`B9 D0 04 00 00` = `mov ecx,4D0h`) -> ctor -> vtable words `0x1451f4ca8` (ZIH), `0x1451f4d88` (REZ, +8),
`0x1451f4c78` (NFW, +0x498); slot 20 (+0xa0) = `0x141d2f820` (0x148-byte object). DX12 factory `0x141d378e0` case 3
`0x141d37a44` (`B9 40 05 00 00` = `mov ecx,540h`) -> ctor -> `0x1451f3300` (ZIH), `0x1451f33e0` (REZ, +8),
`0x1451f3460` (NFW, +0x498); slot 20 = `0x141d5afa0` (0x198-byte CTexture12, ctor `0x141db8ea0`; sub-object at
tex+0x30 with vtable `0x1451f2100`: slot 2 (+0x10) start `0x141dba820`, slot 3 (+0x18) level name `0x141dba8d0`,
slot 4 (+0x20) existence setter `0x141e37550`). Base ZIH vtable slot 20 at `0x145206980` is the pure stub
`0x1443d7da0` (`A0 7D 3D 44 01 00 00 00`).

**Default descriptor `0x141ebc9f0` (85 B, 9 callers; used for `.cfg`/material/effect pictures).** Builds a 0x20-byte
descriptor on the stack and calls `0x141ebca50(mgr, name, desc, 0)`: bytes show
`qword [desc+0]=7`, `qword [desc+8]=0`, `dword [desc+0x10]=0x00010000`, `dword [desc+0x14]=(old & 0xffffff00) |
0x00ffff00`, low 10 bits of `dword [desc+0x18]=0` (`and dword [rsp+38h],0FFFFFC00h` at 0x141ebc9f4), byte
`[desc+0x1c]=(old & 0xF1) | 1` at 0x141ebca2e..37 (bit0 = streamable, bits1..3 clear). `0x141ebd920` sends names
ending `.bk2` to the movie loader `0x141ebe830` and all other pictures through this default-descriptor path
(`0x141ebc9f0` at 0x141ebda93).

**Requested-name normalisation in `0x141ebca50` (2944 B; args: rcx = mgr, rdx = const std::wstring* name, r8 =
CTextureDesc*, r9b = priority).**

1. Copy name to local wstring (SSO buffer 7). Lower-case each wchar via `0x140053610`, **except** when the length is
   > 1 and the third wchar is `:` (0x141ebcaf8..141ebcb33; `w[v2+2] == 58h` skips the loop) — so a studio drive path
   such as `D:/Projects/Anno7/...` keeps its case and is caught by the `Anno7` tests below.
2. Replace `\` (92) with `/` (47): `0x1400524b0(&s, 92, 47)` at `0x141ebcb54`.
3. Trim leading `/` unless the name starts with `//` (compare first two wchars with L"//" at `0x14505042c`,
   `0x141ebcb66..cb99`; the trim set is L"/" at `0x145050418`, built through `0x140051850`, maps chars and cuts the
   prefix with `0x1443d82b0` at `0x141ebccff`). `\\server...` becomes `//server...` and is preserved.
4. **Test-data highlight substitution** (`0x141ebcd27..141ebce93`), only when the wstring at `renderEngine+0xb0`
   is non-empty: `qword [renderEngine+0xc0]` (its length) is tested at `0x141ebcd2e` (`48 83 BB C0 00 00 00 00`,
   `je` at 0x141ebcd36). It searches the normalised name (wstring find `0x140051a30`) for L"test_data/" (`0x1451eba58`),
   L"test_data\\" (`0x14520d8a0`), L"//ubisoft.org" (`0x14520d990`), L"Anno7" (`0x14520d9b0`). On any hit it
   compares the name with the wstring at `renderEngine+0xb0` (`0x140054040` at `0x141ebce08`); if different, it
   recursively calls `0x141ebca50(mgr, renderEngine+0xb0, desc, priority)` at `0x141ebce93`. (Equal -> continue.)
5. **Hard dev-path reject** (`0x141ebcea0..141ebcf14`): a name still containing L"//ubisoft.org" or L"Anno7"
   returns null (`0x141ebced0` / `0x141ebcf0a` jump to 0x141ebd559 with result 0).
6. **Loaded-texture cache** (`mgr+0x1e0`): `std::map` keyed by wstring (node+0x20), value at node+0x40 = texture.
   Search at `0x141ebcf14..141ebd067` compares the normalised name (`0x140054040`). On a hit:
   `inc dword [tex+8]` at `0x141ebd070`, return tex as is (no re-resolution, no existence probe).
7. **Same-stem other-extension check** (`0x141ebd07c..141ebd228`): computes `prefix = name[0 .. len-3)` and
   `suffix3 = last min(3,len) wchars` (`0x1400520f0`/`0x1400521f0` at 0x141ebd08e/0x141ebd0a3). Table
   `0x145209188..0x1452091a8` holds 4 pointers to L"psd" (0x1451e3a50), L"png" (0x1450c5ad0), L"tga" (0x1451e3a48),
   L"dds" (0x1451e3a58). For each entry **not equal** to `suffix3` (byte-wise compare; equal skips to next), it
   builds `prefix + entry` and searches map `+0x1e0` for it (`0x141ebd198..141ebd20a`); if found it returns **null**
   (`0x141ebd2a9: 33 DB` -> 0x141ebd539). Result: one texture object per stem across these four source extensions;
   the later request that names the same stem with another extension gets no texture.
8. **`_0.dds`/`_1.dds`/`_2.dds` reject** (`0x141ebd228..141ebd364`): `suffix6 = last min(6,len) wchars`
   (`0x1400521f0` with 6 at 0x141ebd23a) compared with L"_0.dds" (0x14520d9c0), L"_1.dds" (0x14520d9d0),
   L"_2.dds" (0x14520d960); equal (compare of 6 chars and string length 6) jumps to `0x141ebd539` (`xor ebx,ebx`)
   -> returns 0. `_3.dds`/`_4.dds` are not tested here.
9. **Waiting-queue cache** (`mgr+0x160`): `0x141e37a40(mgr+0x160, name)` at `0x141ebd370`; if it returns non-null
   and != 0x30: texture = result - 0x30, `inc dword [tex+8]` at `0x141ebd383`, return tex.
10. **Failure-highlight substitution** (`0x141ebd38b..141ebd436`), only when the wstring at `renderEngine+0x70`
    is non-empty: `cmp qword [renderEngine+0x80],0` at `0x141ebd392`; if non-empty and the name differs from
    `renderEngine+0x70` (`0x140054040` at 0x141ebd3ae), it probes the name with `0x140079700(name,0)` (which splits
    at `|` and calls VFS `0x140080500`) at `0x141ebd3bc`; if absent, builds `%ls_0.dds` with level 0 via
    `0x141ec11f0` (`xor r8d,r8d` at 0x141ebd3c5) and probes that at `0x141ebd3e4`; if that is also absent it
    recursively loads `renderEngine+0x70` at `0x141ebd429`. Present file -> normal path.
11. **Create** (`0x141ebd436..141ebd537`): `dil = desc+0x1c & 1` (streamable bit); if the normalised name has length
    >= 8 and its first 16 bytes equal L"data/ui/" (`0x145200f10`) or L"data\\ui\\" (`0x145200ef8`) then `dil = 0`
    (`xor dil,dil` at 0x141ebd4b6); call manager vtable slot 20 (`FF 90 A0 00 00 00` at `0x141ebd4c0`); on null
    return 0; `inc [tex+8]`; copy 0x20-byte desc into `tex+0x80..0x9f` (0x141ebd4d1..4e1); set `tex+0x9c` bit0 =
    `dil` (`and byte [rax+9Ch],0FEh; or [rax+9Ch],dil` at 0x141ebd4e8..4ef); copy the normalised requested name into
    `tex+0x40` (`0x14004eec0` at 0x141ebd51a); enqueue `0x141e37950(mgr+0x160, tex+0x30, priority)` at
    `0x141ebd532`; return tex. Factory failure/slot 20 returning 0 returns 0.

**Existence probe, level selection, `_<level>.dds` construction.**

- Enqueue `0x141e37950(mgr+0x160, entry=tex+0x30, priority)`: if priority == 3 (`cmp u8(arg3),3` at 0x141e37972)
  it runs the probe synchronously `0x141e37b10(mgr+0x160, entry)` at 0x141e37a17 then `entry.vt2(entry,1)` at
  0x141e37a24; otherwise it stores entry in the waiting map (`0x141f12720`/`0x141f12990`) and submits a worker job
  `0x1400ca070` at 0x141e37a07; the job `0x141f23df0` calls `0x141e37b10` at 0x141f23e01. The pump `0x141e37750`
  moves at most 3 checked entries (`cmp ebp,3` at 0x141e377b6) and calls `entry.vt2(entry,0)` at 0x141e37880.
- Probe `0x141e37b10`: loops levels `v1 = 0..4` (`if v3+1 < 5` at 0x141e37c09); calls `entry.vt3(entry,&name,level)`
  = slot +0x18 `0x141dba8d0`, which calls texture vt9 (`0x141b11140`: `lea rax,[rcx+40h]; ret`) and
  `0x141ec11f0(out, requested_name, level)` at 0x141dba900; splits name at wchar `|` (124, 0x141e37b7f); asks VFS
  `0x140080500` (`0x141e37bcc` / 0x141e37be6); calls slot +0x20 `0x141e37550(entry, level, exists)` at 0x141e37bf7.
  `0x141e37550`: `cmp edx,5 / jae ret / mov [rax+rcx+8], r8b` at 0x141e37553..57 -> writes tex+0x38+level.
- `0x141ec11f0` (`%ls_%u.dds` at 0x14520d238): scans the input name backwards from the end for the last `.`
  (`cmp word [rcx],2Eh` at 0x141ec124d); if none it returns with the output empty (`mov rcx,-1` at 0x141ec126a;
  `je 0x141ec12b1` at 0x141ec1274; out was zeroed at 0x141ec120e..121a). Otherwise it takes the prefix before the
  dot (`0x1400520f0` at 0x141ec1281) and formats `%ls_%u.dds` with the level (`r8d` from arg3) via `0x140052fe0`
  at 0x141ec12a1.
- Start callback `0x141dba820(entry, arg2)` (slot +0x10): checks whether `tex+0x40` starts with L"data/ui/" or
  L"data\\ui\\" (length at entry+0x20 >= 8, 16 bytes compared at 0x141dba850..8a4); if yes writes
  `dword [entry+9] = 0` at 0x141dba8b0 = clears tex+0x39..0x3c (levels 1..4): UI pictures only ever choose level 0.
  Then calls `0x141ec0ee0(entry, texture, flag)` at 0x141dba8ca.
- `0x141ec0ee0(entry, tex, arg3)` (texture job start): gets requested name `r1 = tex.vt9()`. Chooses resolver:
  `0x141ec1830(tex, &full, &coarse, &downgraded)` when `mgr+0x50 != 0` (`cmp byte [r14+50h],0` at 0x141ec0f5f),
  `tex+0x9c & 1` set (`test al,1` at 0x141ec0f6c), `tex+0x9c & 2` clear (`test al,2` at 0x141ec0f72), and
  `[CEngineSettings+0x180] < 2` (`cmp dword [rax+180h],2; jge` at 0x141ec0f7b..82 -> call at 0x141ec0f99);
  otherwise `0x141ec1750(mgr, tex, &chosen)` at 0x141ec0fb0.
- `0x141ec1750(mgr, tex, out)`: `mov rax,[1462D7748h]; test byte [rax+0D0h],1; je raw` at
  `0x141ec1774..1782` (`48 8B 05 CD 5F 41 04 F6 80 D0 00 00 00 01 74 28`); `r8d = [mgr+0x48]` at 0x141ec1784;
  negative -> raw (`test r8d,r8d; js` at 0x141ec178b..8e). Loop (`0x141ec1790..17aa`):
  `cmp r8d,5; jae zero; movzx ecx,[rbx+rax+38h]` (`41 83 F8 05 73 07 0F B6 4C 03 38` at 0x141ec1790); if byte != 0
  -> `0x141ec17de call 0x141ec11f0(out, name, level r8d)` and return 1 (`mov al,1` at 0x141ec181c). Else
  `dec r8d; sub rax,1; jns loop`. Exhausted -> raw: copy requested name (vt9) to out at 0x141ec17ac..17c2, return 0.
- `0x141ec1830(tex, out_full=arg3, out_coarse=arg4, out_downgraded=arg5)` (unused arg1): gets name vt9;
  `mov rax,[1462D7748h]; test byte [rax+0D0h],1; je raw` at 0x141ec1870..187e; `ebx = [CEngineSettings+0x180]`
  at 0x141ec188b (`8B 98 80 01 00 00`); `edi = 2` at 0x141ec1891 (`BF 02 00 00 00`). Walk from `ebx` down to 0
  for first nonzero `[tex+level+0x38]` (0x141ec18a0..18b9); found -> `0x141ec18c8 call 0x141ec11f0(tmp, name, ebx)`,
  copy to out_full, set returned r15b=1 (`0x141ec190b`). Not found -> `edi = -1` -> raw fallback at 0x141ec1943.
  Then second walk from `edi` (2) down: if `edi == ebx` (`cmp rax,rdx; je 0x141ec19d1` at 0x141ec1923) -> copy
  out_full to out_coarse, set `*out_downgraded = 0` (0x141ec19d1..19f1) and return 1 (no downgrade). Else if
  `[tex+edi+0x38] != 0` -> build `%ls_%u.dds(tmp, name, edi)` at 0x141ec19ae, copy to out_coarse, set
  `*out_downgraded = 1` at 0x141ec19ca (`41 C6 45 00 01`), return 1. Else dec edi and continue; exhausted ->
  raw name into both outputs (`0x141ec1943..197a`), `*out_downgraded` remains 0, return 0.
- Back in `0x141ec0ee0`: copy out_full into `tex+0x60` at 0x141ec0fd7; insert texture into map `+0x1e0` under the
  requested name (key copy of vt9) at `0x141ec100e`; if that insert was new (`byte [rbp-59h] != 0` at 0x141ec102b)
  insert into map `+0x1f0` under `tex+0x60` at `0x141ec1062`. If out_downgraded != 0: set `tex+0xcc |= 1` when
  `tex+0x9c & 1` (0x141ec108d) and request out_coarse; else request out_full. Request:
  `0x141f78490([0x1462da2d8], name, mgr+8, 0, tex, u8(arg3)|0x72, (arg3 ? -1 : 0) & 3)` at 0x141ec1109
  (`or esi,72h` at 0x141ec10e9); then REZ slot 8 stub `[owner.vt+0x40]` = `0x14004ee00` at 0x141ec1119.
- **Selection result:** Texture setting tier 0/1/2 maps to `[CEngineSettings+0x180] = 2/1/0` (`0x141c359bc`;
  manager+0x48 = same via slot 2/17). At quality 0 chosen file is `_0.dds` (or raw fallback);
  at 1 it is `_1.dds`, else `_0.dds`, else raw; at 2 it is `_2.dds`, else `_1.dds`, else `_0.dds`, else raw.
  Levels `_3`/`_4` are never chosen by this walk (loop max 5, starts at quality <= 2). With streaming on (default
  both bits on, see below), quality 0/1 and a streamable texture (`tex+0x9c` bit0=1 bit1=0), `0x141ec1830` loads
  the coarsest shipped of `_2`/`_1` first (or the chosen level when none coarser exists), marks `tex+0xcc |= 1`,
  and later `TMMU_RequestUpgrade 0x141dece80` / slot 17 reload the chosen level (upgrade rules in §3/§3.4 and
  ANNO1800-OPTIMIZATION-MAP.md "How a texture and a mesh begin"). Slot 17 `0x141ebc2b0` runs only when
  `[CEngineSettings+0x1b0] & 0x40` (0x141ebc2e6), recomputes budget `0x141dec590(mgr+0x50)` at 0x141ebc2f3, sets
  `mgr+0x48 = [CEngineSettings+0x180]` at 0x141ebc305, iterates map `+0x1e0` values, gets old `tex+0x60`, calls
  `0x141ec1830` (tests at 0x141ebc393..3cb) or `0x141ec1750` (0x141ebc3dd), writes `tex+0x60` at 0x141ebc405,
  re-keys maps (`0x141e0f390` at 0x141ebc668 / `0x141e07ba0` at 0x141ebc68f), requests again `0x141f78490` at
  0x141ebc747, calls REZ slot 8 `[vt+0x40]` at 0x141ebc757, and finally `0x141eb9e90`/terrain at 0x141ebc882.
  Global switches proven: `0x1400dce70` starts render create block `+0xc8 = 3` (`C7 81 C8 00 00 00 03 00 00 00`
  at 0x1400dcf12); `DisableTMMU` (`[engine.ini settings]+0x35`) clears bit1 (`and dword [r14+0xc8],0xfffffffd` =
  `41 83 A6 C8 00 00 00 FD` at 0x1400e2eb2..e2eb8); `CopySettings 0x141c402e0` copies the block to
  `renderEngine+8` so it is `[renderEngine+0xd0]`; ctor `mgr+0x50` bits as above. As shipped both bits are 1.

**Cache and upload path.**

- Two `std::map` trees: `mgr+0x1e0` keyed by normalised requested name (written at `0x141ec0ee0` from `tex+0x40`,
  searched by `0x141ebca50` step 6 and step 7's alternative extensions); `mgr+0x1f0` keyed by resolved file name
  `tex+0x60` (written at `0x141ec0ee0` only when the first insert was new; searched by REZ slot 11 `0x141ebd710`
  with request+0x10). Waiting entries are in `mgr+0x160` (keyed by requested name). Refcount is `int` at `tex+8`
  (`inc` in 0x141ebd070/0x141ebd383/0x141ebd4ce; no map erase on failed load).
- Resource loader callbacks (owner = `mgr+8`, REZ vtable `0x1451f33e0`): slot 2 (+0x10) `0x141ebd5d0` drop;
  slot 3 (+0x18) `0x141d5ac90` worker buffer check (`i[request+0x30]-1 <= 0x12bfffff` = <300 MiB, takes a buffer
  from `mgr+0x4a0` vt3 and attaches via `0x141fbf110`); slot 5 (+0x28) `0x141d5acf0` worker memcpy into that
  buffer (`0x1443d82b0` at 0x141d5ad48); slot 6 (+0x30) `0x141d5ad50` main-thread completion pushing pending
  uploads into `mgr+0x4b8`; slot 7 (+0x38) `0x141ebd6b0` delete; slot 11 (+0x58) `0x141ebd710` DDS parse onto a
  BABE pool entry via texture slot 14 (`0x141db9090`) and queue into slot 6; its call site is REZ slot 10
  `0x141fbefc0` -> `arg1.vt11(arg1, request, ...)` at 0x141fbf038 (`FF 50 58`) after a synchronous
  `LoadResource(..., flags 0x0D, priority 3)` at 0x141fbf022. For the normal asynchronous file request
  (`0x141f78490` flags `|0x72`, owner manager+8) the completion reaches `0x141d5ad50` -> `mgr+0x4b8` ->
  `0x141d5b340` -> job at 0x141d5b564; the job's body past submission is not single-stepped in this pass
  (DDS parser / GPU creation proven in ANNO1800-05-TEXTURES-DDS-PNG.md §4).
- Upload admission `0x141d5b340` (called from DX12 slot 9 `0x141d5ab00` at 0x141d5ab45): reads memory info
  `[[[0x1462d7748]+0x330]+8]+0x50` (`i[t2]` budget, `i[t2+8]` used) and admits entries from `mgr+0x4b8` while
  `buffer_size + used <= budget - 0x1400000` (0x141d5b3fc / 0x141d5b4ac; 20 MiB headroom); also walks
  `mgr+0x438` with the same limit; moves admitted entries to `+0x4d0`/`+0x458`, clears
  `byte [[[0x1462d7748]+0x330]+8]+0xa8 = 0` at 0x141d5b54b, and submits job
  `0x1400ca070([0x1462bc210], i[mgr+0x4b0], mgr+0x498, 0, 0)` at 0x141d5b564.
- DDS → GPU: parser `0x141db9090` reads the DDS header/DX10 and builds the descriptor; `CTexture12::Create/
  CreateFromDesc 0x141d68220` runs `0x141d67d10` CreateResource (`0x141d3f8c0` -> `0x141d3fa4c`
  CreateCommittedResource) -> `0x141d3fbf0` -> `0x141d3dde0` (GetCopyableFootprints + memcpy + CopyTextureRegion
  at 0x141d3e1b1) -> `0x141d69150` CreateViews; blocks are copied **verbatim** (no CPU BC codec, no mip
  generation on this path; see ANNO1800-05-TEXTURES-DDS-PNG.md §4.1 and §5). Subresource count =
  `(mips & 0x3ff) * slices` (`w[arg1+0x100]` at 0x141d68315). `CreateFromDesc` copies desc to tex+0x80/+0xa0
  (`0x141db9cf0`) and creates views. Ordinary file textures keep their shipped mip chain; the quality setting
  only selects which `_<level>.dds` file is opened. The `3 - [mgr+0x48]` mip delta exists only in the streamed-desc
  fillers `0x141d35f00` (reads at 0x141d35f76/0x141d35f96) and `0x141d68be0` (reads at 0x141d68c6e/0x141d68d21,
  clamp to `mips - min(3-q, mips-1)`), bypassed by `tex+0xbc & 2`.

**What happens when a texture file is not found (the open question of job 26).** PROVEN, in order:

1. **No level file shipped:** probe wrote 0 to all `tex+0x38..0x3c`. `0x141ec1750` (or `0x141ec1830`) reaches the
   raw fallback: it copies the requested normalised name **as it is** (`0x141ec17ac..17c2` / `0x141ec1943..197a`).
   This is the engine's only fallback: no other folder, no other extension, no skin/people/space rule. For
   `data/graphics/effects/noise/perlin_noise.dds` (no `_0.._4` family, raw file shipped in data8.rda, 43,816 B) this
   succeeds; for a developed `.psd`/`.png` name with no `_0.._4.dds` the raw `.psd`/`.png` name is asked for and
   fails if the archives hold no such file.
2. **File absent/empty at open:** `LoadResource 0x141f78490` -> read fails (`0x1400750c0` returns 0 at
   `0x141f78dc2`). Failure path `0x141f78c80`: flag 0x40 (set by request flags `|0x72`) skips the log at
   0x141f78dde; calls owner slot 13 (+0x68) at 0x141f78f92 (= `0x14004ee00` no-op); sets `request+0x41 = 1` at
   0x141f78f95; calls owner slot 6 (+0x30 = `0x141d5ad50`) at 0x141f78fab. In `0x141d5ad50` the buffer list
   `request+0x60..+0x68` is empty -> `t1 = (end-begin)>>3 == 0` at 0x141d5ad90 -> returns at 0x141d5ae17 without
   enqueueing any upload. Slot 11 (DDS parse) is never reached. The texture object stays in map `+0x1e0` with
   `tex+0x60` set and no views (`tex+0x160..+0x168` empty); a later request for the same name finds it in
   `+0x1e0`, bumps the refcount and returns the same empty texture. `GetSRV 0x141d688a0` -> `0x141d688b0` returns
   0 for the empty view list (at 0x141d68934). The material binder `0x141d42eb0` then uses the engine's default
   null texture view; `0x141d54590` creates those views from no resource, which Direct3D reads as zeros (so the
   model is still drawn with zero texture data; alpha-test then discards).
   *Its alpha (2026-12-27).* The format of these views is 28, `R8G8B8A8_UNORM` (0x141d54605), with the usual mapping 0x1688 (0x141d5460e): it
   has an alpha. Microsoft says of a view without a resource "reading 0s" (`CreateShaderResourceView`), and of reads beside a view 0 for each
   part that the format has (D3D 11.3 specification, 5.8.6.3). No page names the alpha of an empty view: that it is 0 stays INFERRED. It
   counts: a metal map has the shade in its alpha (`functions_pbr.fxh`, `InitPbr`). Seen: `projectile_chain_shot_01.cfg` lacks slope and
   metal, so its two balls get hard edges and black patches where the sun is not; two tunnels change by 0.5 % of the picture, none black.
3. **Debug options in shipped defaults are off, so neither substitution branch runs:** engine.ini settings object
   `[0x1462bc270]` ctor `0x140a6d1a0` writes `EnableFailureHighlighting` +0x1f0 = 0 (`C6 87 F0 01 00 00 00` at
   0x140a6d6a6) and `EnableTestDataHighlighting` +0x238 = 0 (`C6 87 38 02 00 00 00` at 0x140a6d704); reader
   `0x140a6f7a0` reads those keys (defaults `false`; default file names `FailureTextureFileName` +0x218 =
   `data/graphics/effects/failure/failure_texture.png` at 0x140a6d6f5, `TestDataTextureFileName` +0x240 =
   `data/graphics/effects/failure/test_data_texture.png` at 0x140a6d728). Render-create block `0x1400dce70`
   initialises all six wstrings at +8/+0x28/+0x48/+0x68/+0x88/+0xa8 empty (length 0, cap 7, first wchar 0;
   0x1400dce84..0x1400dcf0d). `0x1400e2b00` copies `FailureTextureFileName` into block+0x68 only if
   `[settings+0x1f0] != 0` (`cmp byte [rdx+1F0h],0; je 0x1400e2f7b` at 0x1400e2ec0; copy at 0x1400e2f24..2f6b)
   and `TestDataTextureFileName` into block+0xa8 only if `[settings+0x238] != 0` (`cmp byte [rdx+238h],0;
   je 0x1400e3049` at 0x1400e2f7b; copy at 0x1400e2fe2..3030). `CRenderEngine::Create 0x141c3f7b0` then calls
   `CopySettings 0x141c402e0` at 0x141c3f7fa, which copies block+0x68 -> `renderEngine+0x70` (length at +0x80)
   and block+0xa8 -> `renderEngine+0xb0` (length at +0xc0) at 0x141c4036f / 0x141c403bb. With defaults both
   wstrings are empty, so `0x141ebcd36` (test-data block) and `0x141ebd392` (failure block) both skip; the only
   remaining dev-path behaviour is the unconditional reject of `//ubisoft.org` and `Anno7` (step 5 above).
   With the options on: a missing name is replaced by `FailureTextureFileName` (only when neither the raw name
   nor its `_0.dds` exists) and a test-data/ubisoft/Anno7 name containing `test_data/` or `test_data\` (or
   `//ubisoft.org`/`Anno7`) is replaced by `TestDataTextureFileName` (unless it already equals it).

**Shipped examples and counts (spot-checked 2026-12-27).** `data/graphics/effects/noise/perlin_noise.dds` exists
in data8.rda (43,816 B); `perlin_noise_` lists 0 files -> raw fallback is required and works.
`data/graphics/effects/noise/blue_noise_32.png` (string in the exe) resolves through `%ls_%u.dds` level 0 to
`blue_noise_32_0.dds` (data8.rda, 1,152 B). The failure picture family `data/graphics/effects/failure/
failure_texture_0..4.dds` ships all five levels (87,556 / 22,020 / 5,636 / 1,540 / 516 B in data8/data18), showing
the five-level availability the probe writes for `tex+0x38..0x3c`. Archive census (older index, §5): 22,442 /
21,488 / 21,487 / 18,561 / 17,560 names with `_0.._4.dds`; 160,374 DDS, 36.5 GiB, 69,744 single-mip. 11 of the
8,960 material records in 7,927 Anno 1800 CFGs name an unshipped colour texture (all ShaderID 8: river mine 1,
aqua farm 2, harbor_system_07 5, production_colony03_17_attachment 1, temple_kit_dirtplane 1, audio_spot 1); for
these the engine follows step 1-2 above (raw fallback, failed open, empty texture, null view -> zeros). The
viewer's existing `null_texture_1800` zeroes colour and alpha for them, which matches the engine's zero read.

**Viewer impact.** `rust/files/src/game.rs` `Game::pick` -> `look_for` (space cleanup; `data/graphics/` ->
`data/base/graphics/`; `data/base/graphics/` -> `shared/base/graphics/`; nearest mesh level; `without_skin`;
`of_another_people`) and `shipped` (`data/` <-> `shared/` twin; picture endings `_0.dds`, `.dds`, `_1.dds`,
`_2.dds` for 9 PICTURES extensions) are **viewer guesses, not engine rules**. The engine does none of them: no
space rule, no folder swap, no shared/data twin for pictures, no skin or people folder, no `.dds`/`_1.dds`/
`_2.dds` substitution; it rejects names ending `_0.dds`/`_1.dds`/`_2.dds` and only builds `<stem>_<level>.dds`
(last-dot stem) at the quality-walk levels or uses the raw name. Per `game-data-scan.md` these guesses answer 0
names among the 11,639 loaded 1800 files; only the source-extension -> `_0.dds` step is the engine's (126,703
refs / 9,430 names / 6,738 files). Removing the guesses changes no shipped 1800 asset but stops showing a texture
the game would not load. Keep: normalisation (lower, `\`->`/`, trim leading `/`), quality-level walk (levels
0..2; `_0.._4` availability probe), raw-name fallback, one empty result per missing name, UI always level 0,
zero texture for missing names. `coarser.rs` currently handles only names ending `_0.dds`; the engine handles any
extension via last-dot cut and gives `data/ui/` level 0 regardless of quality.

**Residual UNKNOWNs for this item.** (a) The body of the upload job submitted at 0x141d5b564 on `mgr+0x498`
(destination of the normal asynchronous `0x141d5ad50` -> `0x141d5b340` path) was not single-stepped; the DDS
parser/GPU steps are proven in ANNO1800-05-TEXTURES-DDS-PNG.md §4. (b) Exact raising of the `tex+0xbc` bit1
"keep full"/exemption flag (used at 0x141d5f61 and tested at 0x141ec0f72) is still NOT FOUND. (c) No count was
made of shipped 1800 names that differ only by source extension (the same-stem other-extension rejection of
`0x141ebca50` step 7); expected rare. (d) Callers of the manager-interface slots 2/17/10/12/14 stay UNKNOWN as
listed in §12. (e) For a downgraded load `0x141ec0ee0` thresholds the initial request on the coarse name
(out_coarse) while map +0x1f0 is keyed by tex+0x60 (the full chosen name); how that initial coarse bytes are
taken over (whether through slot 11 or the job) was not traced past this point.

## 10. Failure handling

- `sub_141ebdc40`: init failure deletes the object and returns null (PROVEN). `sub_141ebe620` the same (PROVEN).
- `0x141ebca50`: names ending `_0.dds`/`_1.dds`/`_2.dds`, containing `//ubisoft.org`/`Anno7`, a same-stem name
  already loaded under another of `psd/png/tga/dds`, or a null factory result return null (PROVEN, 9.1 steps
  5/7/8/11).
- Missing file (job 26, PROVEN, 9.1): if no `_0.._4.dds` exists the raw requested name is tried
  (`0x141ec17ac`/`0x141ec1943`); that open fails at `0x141f78c80` and `request+0x41` is set with an empty buffer
  list, so `0x141d5ad50` queues no upload, the texture stays in map `+0x1e0` with no views, and the binder uses the
  engine's null/default view read as zeros. No folder/extension/skin guess. Only when
  `Debugging.EnableFailureHighlighting` or `Debugging.EnableTestDataHighlighting` is on (both false by default)
  does the engine substitute the configured highlight picture. Earlier `rendering-and-materials.md` called the
  no-view outcome INFERRED; it is PROVEN now.
- Atlas: a source with a mismatched format or mip count is skipped (returns 0) and its queue entry is still erased
  (PROVEN).
- Slot 12: a missing `cTextureAtlasTex` variable leaves +0x3e8 null and nothing is bound (PROVEN).
- REZ slot 11: if the name is missing from +0x1f0, or the pool returns null, nothing happens (PROVEN).
- Budget enforcement is skipped while an override target is set (PROVEN).
- Debug / log strings: none in the own members (input: 0). PROVEN by the input scan. File-load failure log at
  `0x141f78c80` is skipped by request flag 0x40 (texture request flags `|0x72`).

## 11. Supporting classes and symbols

- Names: `CTextureManager` (0x14520d928, PROVEN), `ITextureManager::m_pPredefinedCS` (critical-section name, PROVEN),
  `TextureManager` (ASCII 0x1451e9b40 / 0x14520d929: no code reference found).
- Derived: ZIK (DX11), ZEQ (DX12), with interface NFW at +0x498 (PROVEN).
- Owned: ZMP (texture maps), BABJ (movie pool), BABE (0x98-entry pool), load-queue component (`sub_141e37560`),
  CImageInfos (BAIM, global). PROVEN.
- API objects from the abstract factory slots in ZIK: slot 18 ZFR (0x50), slot 20 ZIL (0x148, the texture class used
  by `sub_141ebdc40` / `sub_141ebca50`), slot 21 ZGY (0x120), slot 22 ZIA (0x58). PROVEN constructors; class meanings
  apart from ZIL = texture: UNKNOWN.
- Shader variable `cTextureAtlasTex`; movie class `rd3d::CBinkMovie` (Suspend / Wakeup). PROVEN.

## 12. Evidence and unresolved questions

1. Callers of slots 2, 3, 4, 6, 7, 10, 12, 14, 17 (indirect through the render-engine manager array). UNKNOWN.
2. Who calls device slot 7 with id 3, and the manager's index in `CRenderEngine+0xf0`. UNKNOWN / INFERRED.
3. Meaning of the device vfunc +0xe8 value used for the budget (video memory?). INFERRED.
4. Writers of +0x218 (screen-relative targets) and +0x3f0 (atlas queue). NOT FOUND in this pass.
5. Reader of the 8-colour table at +0x3a0. UNKNOWN.
6. What the ZIA / ZGY / ZFR objects are. UNKNOWN.
7. `imageinfos.dat` format and consumers. UNKNOWN (only the open is PROVEN).
8. Meaning of +0x158 = 150 and +0x40. UNKNOWN.
9. GPU effect of `sub_141ebd840` (mip drop vs full release). UNKNOWN.
10. Derived-class own logic (ZIK +0x4a0..; ZEQ +0x4b8..; ZIK slot 24 deferred list). Out of scope for ZIH. UNKNOWN.
11. Job 26 (9.1): the body of the upload job submitted at `0x141d5b564` on `mgr+0x498` was not single-stepped
    (body/table of slot 11 and DDS/GPU steps are proven; how the coarse downgraded initial bytes are taken over
    is also open). UNKNOWN.
12. Job 26 (9.1): the writer of `tex+0xbc` bit 1 ("keep full"/exemption flag, read at 0x141d5f61 and tested at
    0x141ec0f72) is still NOT FOUND.
13. Job 26 (9.1): no count of shipped 1800 names differing only by source extension (`psd/png/tga/dds`) was made,
    so how often the same-stem other-extension rejection of step 7 triggers is unknown (expected rare).

## 13. Completeness matrix

| Area | Status | Notes |
|---|---|---|
| Identity | PROVEN | ZIH = abstract base; concrete ZIK (DX11) / ZEQ (DX12) |
| Responsibilities | PROVEN 8 / INFERRED 1 | device-reset pair inferred |
| Operations | 22/22 own bodies explained (PROVEN bodies); 10 extra methods added; triggers PROVEN for 9, UNKNOWN for 9 | slots 2, 3, 4, 6, 7, 10, 12, 14, 17 callers UNKNOWN |
| Internal state | partial: 33 offset groups explained, 4 UNKNOWN | input REZ-slot offsets corrected by +8 |
| Dependencies | PROVEN 11 rows | heuristic call census flagged |
| Events | NOT FOUND (no event system); messages / callbacks PROVEN | - |
| Lifecycle | partial: creation, registration, destruction PROVEN; ordering of init / update UNKNOWN | - |
| Runtime behaviour | code PROVEN; verified against game data for file names (`_N.dds`, imageinfos.dat); runtime values UNKNOWN (no run) | - |
| File-texture name, level, cache, missing file (job 26, 9.1) | PROVEN in installed exe | normalise + rejects + maps + waiting queue + factory; probe -> `tex+0x38..0x3c`; resolvers 1750/1830 and `%ls_%u.dds`; missing -> raw fallback -> failed open -> empty texture + null view; debug highlight only with engine.ini flags on. Gaps: slot 11/job call site, bit1 writer, cross-extension name count |
| Failure behaviour | PROVEN for 9 paths | no log strings; file-failure log skipped by flag 0x40 |

---

## 14. Migrated findings from Old docs

Facts carried over from the retired Old docs (via `work/engine/docs-migration/extract/batch-NN.md`). Labels and src citations kept as written; LEAD items are unconfirmed until re-proved in the exe. Facts already stated in sections 1-13 are kept here for their extra source citations.

**Conflicting leads (from Old docs)** - the doc statements above stand; the old statements are kept here:
- Base ctor address: doc says 0x141ebaf30; batch-41 (PERFORMANCE.md:2510) names `TextureManagerBaseCtor 0x141ebaf00`.
- Global store: doc says `[0x1462bc750]` is written at 0x141ebb408; batch-35 (RD3D-RTT-DEFINITIONS.md) says set at 0x141ebb482.
- Base vtable: doc says ZIH vtable 0x1452068e0; batch-35 says base vtable 0x145207908 is replaced by the derived one.
- Name of 0x141ebaf30: doc says the BN symbol `ITextureManager::m_pPredefinedCS` on it is wrong (it is only the CS name); batch-40 (ENGINE-TREE.md) maps that log string to 0x141ebaf30 as a function name lead.
- Budget field offsets: doc gives +0x148 (hard) / +0x140 (soft) on the manager; batch-41 gives [+0xf8]=hi / [+0xf0]=lo (relative to the TMMU block at +0x50, consistent if block-relative).
- Pure-virtual slots: doc says ZIH slots 18-22 and 24 hold 0x1443d7da0; batch-36 lists only slot 20 as purecall.

### From batch-07
#### imageinfos.dat
- data/config/engine/imageinfos/imageinfos.dat 305,856 B = 9,558 × 32 B, no header; owner rdsdk::CImageInfos (ctor FUN_141fccff0, GetInfo 0x141fcdc60, ImageInfos.cpp); record = 8-byte FNV-1a 64 key + 24-byte payload — [CONFIRMED] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1045-1048
- Default record GetInfo synthesises: 0x40012, flags (…&0xc0404001)|0x404001, format byte 0x1c, &=0xf0000000, size (…&0xf0000004)|4 ×2; data +0x08 1,441 distinct (OPEN), +0x0C 0x00404001, +0x10 DXGI 28 or 88, +0x18/+0x1C byte size — [CONFIRMED / OPEN] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1048-1051
- Map: buckets +0x10, capacity +0x18, count +0x20; second table +0x50/+0x68; key = UTF-8 (WideCharToMultiByte 65001 at 0x5e51272) of name built by FUN_14274e1d0 (only caller of FUN_14421f370) via FUN_141177b00 from obj+0x40, split on L"/_gamedata/" — [CONFIRMED]; key composition 0 hits on all tried spellings [OPEN, bounded negative] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1051-1055
#### Texture name resolution
- Authored .psd/.png → `<stem>_0.dds` (split-mip ladder _0/_1/_2); `%ls_%u.dds` format 0x14520d238 with index 0 — [LEAD (viewer rule + exe string)] — src: Old docs/anno1800/ANNO1800-03-CFG-OBJECT-CONFIG.md:176; Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1130
- tree_moderate_var05_01_diff_0.dds: DX10, BC7_UNORM (98), 1024², 11 mips, + 20 trailing bytes after chain (meaning OPEN); _1.dds = chain from mip 1 — [CONFIRMED (bytes) / OPEN] — src: Old docs/anno1800/ANNO1800-04-RDM-MESH-SKELETON.md:820-824, :904
- blue_noise_32.png string 0x14520a9c0 (loaded 0x141e66874) → blue_noise_32_0.dds — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1331
- Game-log .psd failures (data/maps/grass_02_norm.psd, water_plane_01_norm.psd) are wrong-folder refs; stems ship elsewhere — [LEAD] — src: Old docs/anno1800/ANNO1800-01-CONTAINERS-FILEDB.md:1343-1345


### From batch-08
#### Shipped DDS population
- 160,374 `.dds`, 39,222,297,477 B (36.53 GiB), 0 unreadable, 0 not found; file.db v3 442,067 live files, 38 archives, md5 4e72cc883480ea26b719089537dd6981 — [PROVEN data, DdsReader + DdsChainAudit] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:21,66-70
- Format source split: DX10->DXGI 87,602 (54.62%); legacy FourCC string 72,722 (45.35%); masks 33; D3DFORMAT number 17 — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:117-124
- 17 distinct names; BC7_UNORM + DXT1 = 159,814 files (99.65%), 38,814,348,704 B; block-compressed 160,320 files / 39,104,840,280 B; cubes 19, 3D 4, arrays 3 — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:126-127
- Per-format table: BC7_UNORM 87,594 / 28,673,931,176 B, 4..12288 x 4..4608, mips 1..13; DXT1 72,220; BC4U 423; DXT5 cube 3; D3DFMT116 cube 6; BC6H_SF16 2 volumes depth 48; uncompressed R8G8B8A8 22; D3DFMT113 cube 10; DXT5 76 (75 2D, 1 volume); L8 6; B8G8R8A8 3; R16G16_FLOAT 1; A8 2; BC7_UNORM_SRGB 2 arrays; D3DFMT113 2D 1; R8G8_UNORM 2; DX10 R8G8B8A8 1 array — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:129-151
- Chain closure: sum(chain)+160,374x128+87,602x20 = total bytes; 0 truncated/slack/mip0-only/overrun; proves slice model (cube 6 faces, arraySize, depth) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:153-164
- Mip histogram: 1 mip 69,744 files (69,658 = tint pages DXT1 512x512 under tintmaps); 90,630 (56.5%) ship >mip0; levels 1+ = 7,506,158,581 B = 19.1% — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:166-170
- Format+mip-count rows and baseline diff (q/t = D3DFORMAT 113/116 read as ASCII; 10 rows unchanged; totals equal) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:172-214
- texconv oracle agrees on all 19 per-format samples (e.g. default_model_diffuse_0 BC7 4x4; skybox_earth2048_01 BC3 cube 12 mips; waves_small_xz BC6H_SF16 3D 512x512x48; prefiltered_environment_brdf R16G16_FLOAT 9 mips; perlin_noise R16G16B16A16_FLOAT; noise_3d R8 3D 64^3) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:216-244
- Header values of inferred-name samples (panorama_arctic_noon dwFlags 0x00081007, pf 0x4, fourCC 0x74, caps2 0xFE00; coast_waves pf 0x2 A mask 0xFF; rainsplash B8G8R8A8 masks; perlin_noise caps 0x00401008) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:246-259
- 26 cubes/arrays/volumes: 19 cubes all legacy (caps2 0x200 + 0xFE00), no DX10 cube; 3 arrays DX10 2D arraySize 2 (damage_interior_diff_0/1 BC7_SRGB, _2 R8G8B8A8); 4 volumes caps2 0x00200000 + DDSD_DEPTH (rainsplash2_bump d16, noise_3d d64, waves_small_xz/_y BC6H d48) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:261-287
- q/t = sky panorama pairs (colour + prefiltered specular); no island material/tint/prop .cfg references them — [PROVEN data per DDS-INVENTORY] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:289-294
- 8 uncompressed 8-bpp files (rainstreak, blue_noise_32_0, noise_3d, coast_waves, water/noise, waves_001_0, waves_002_0, waves_003_0) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:296-298
- 4 BC7 files with top level not multiple of 4 (mining_05 blanks_1/2, expedition_marker_1/2); engine accepts via per-mip ValidateDesc — [INFERRED, not run] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:300-306
- All 301 island folders ship tint pages and mesh pages — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:308-312
- DDS header field layout (dds.h) and four naming vocabularies (DX10 dxgi; dwFourCC<=0xFFFF = D3DFORMAT number; FourCC string; masks); accepted FourCC strings list — [LEAD (old doc, unconfirmed); rule 2 matches engine] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:72-115
#### Engine DDS reader 0x141db9090
- 0x141db9090 DDS header parser ("LoadFromMemory/DDS"), 2375 B, CTexture12 vtable 0x1451fa970 slot 14 (+0x70, entry 0x1451fa9e0); zero direct callers; tail-calls slot +0x80 0x141db9af0 (entry 0x1451fa9f0) — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:324,532
- 0x141db9af0 ValidateDesc: rejects format 0, w/h 0, type 6, block format w/h not multiple of block size — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:325,563
- 0x141db9cf0 copies desc into texture +0x80/+0xa0, flag byte +0xcc bits 2,1 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:326
- 0x141db9d60 CTexture12::Create (slot 15) -> CreateResource then CreateViews — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:327
- 0x141d67d10 CTexture12::CreateResource (slot 16, ref 0x1451f20a8): dxgi=(&DAT_1451f5920)[desc+0x14] @0x141d67e6a, calls 0x141d3f8c0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:328
- 0x141d68220 CreateFromDesc (slot 17): subresources=(u16 desc+0x17 &0x3ff)*slices — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:329
- 0x141d3f8c0 rd3d::CCommandContext12::CreateTexture (CommandContext12.cpp line 0xd87), builds D3D12_RESOURCE_DESC, device vt +0xd8 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:330
- 0x141d69150 CTexture12::CreateViews (Texture12.cpp 0x397); 0x141dba550 mip-chain size reducer; 0x141fa3650 rdsdk picture loader for non-'DDS ' streams — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:331-333
- Tables: 0x1451f5920 EFormat->DXGI u32[45] + 3 zero dwords (xrefs 0x141d4d42d, 0x141d4d858, 0x141d67e6a); 0x145f04a70 46 names ([43] BC7, [44] BC7_SRGB, [45] NULL); 0x1451ebe70 float[45] B/texel; 0x1451f4040 type->dimension u32[6] {2,2,3,3,4,3}; 0x1451f2910/0x1451f2b20 per-DXGI block dim / bits ([98]=4/8); 0x1451ec120 identity 0..6 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:335-342
- Parser: 'DDS ' check @0x141db90f7 (JNZ 0x141db96ad), len>=0x80 @0x141db9179; reads 0x0C height, 0x10 width (u16), 0x18 depth, 0x1C mips, 0x50 pf.flags, 0x54 fourCC, 0x58 bitcount, 0x70 caps2; DX10: 0x80 dxgi, 0x84 resDim, 0x88 misc, 0x8C arraySize (instruction addresses in source) — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:344-363
- Never read: dwSize, dwFlags, pitch, pf.dwSize, masks, dwCaps/3/4, miscFlags2 (stored @0x141db920b, unread) — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:365-368
- Non-DDS -> 0x141fa3650; desc written 0x141db9646..0x141db965b; out +0x18 = (u16)w | h<<16 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:370-373
- FourCC branch (TEST CL,4 @0x141db9368): DXT1->0x21 @0x141db953e; DXT3->0x23 @0x141db93bb; DXT5->0x25 @0x141db95c0; BC4U->0x27 @0x141db95f4; BC5U->0x28 @0x141db95ea; 0x71->0x1b @0x141db95b3; 0x74->0x1d @0x141db95a6; DX10 switch @0x141db9398; else (DXT2/DXT4 etc.) refused @0x141db9642 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:380-395
- Non-FourCC: pf.flags 0x41+32bpp->0x06; 0x40+32->0x05; 0x40+24->0x0d; any 8bpp->0x0b R8_UNORM; masks ignored (0x141db9601..0x141db9638) — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:397-408
- DX10 switch bounds 2..99, byte table 0x141db9a80, dword offsets 0x141db99d8; 41 accepted values (map listed); refused TYPELESS/SINT/SNORM/R1/R9G9B9E5/91/93/>=100; 62 R8_UINT no case — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:410-423
- EFormat registrar FUN_141eeb3a0 (..0x141eebc0f) from RF_* names; failure 0x2d (LAB_141eebb8a); FUN_141d4d2a0 proves shared index of name/DXGI tables — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:427-433
- Full EFormat table id/RF_name/DXGI/B-per-texel/DX10 case address; creation sites: 0x11 terrain height (0x141dce140), 0x21 base+tint, 0x27 slush, 0x28 grit (0x141dce6b0), 0x2b terrain diffuse — [PROVEN numbers; DXGI names from dxgiformat.h] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:435-485
- 0x05 and 0x0d both -> DXGI 88; 0x0d 3 B/texel; BC block 0x21..0x2c (format-0x21<0xc) — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:486-489
- 0x1451f5920 is exact inverse of the DX10 switch for 41 values — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:491-494
- DXGI 16->0x17 (@0x141db94d6), 65->0x0a (@0x141db9454) — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:496-503
- All 17 shipped variants accepted (dump list) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:505-525
- Tint-side re-read agrees; chain tint loader -> this vtable not established — [INFERRED] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:527-535
- sRGB decided by file DXGI only (29,72,75,78,99); legacy FourCC always linear; 87,594 BC7_UNORM vs 2 BC7_UNORM_SRGB — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:537-548
- Mip/depth/array/type rules with addresses (mips max(1,n)&0x3ff; depth max(1,n); array 0->1, cube 0->6; DX10 dim 2/3/4; legacy caps2; cube requires array 6 + square; payload +0x80/+0x94 no per-mip table) — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:550-564
- 0x141dba550 called @0x141db967d under flag/(+0xcc&5)==1 guard, uses 0x1451f2910/0x1451f2b20 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:566-570
- Public desc 0x20 B and internal desc layout (+0x0c type, +0x14 format, +0x18.. u16 w/h/d/array, +0x20 flags, +0x24 mips, +0x30 resource, +0x8c creation flags) — [PROVEN partly; copy sequence in 0x141db9d60 not re-derived] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:572-584
- No swizzle/premultiply; 3 B8G8R8A8-mask files created as R8G8B8A8 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:586-591
- DDS magic check: non-'DDS ' stream branches `JNZ 0x141db96ad` at `0x141db90fd` (then calls `0x141fa3650` and returns its value; stream not rejected) — PROVEN — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:346,370
- FourCC compare sites `0x141db9371/0x141db9384/0x141db938e/0x141db93a1` for ddspf.dwFourCC (+0x54) — PROVEN — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:356
- DX10 branch `CMP R8D,0x30315844`/`JNZ` at `0x141db91f6` (dxgiFormat at +0x80) — PROVEN — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:360
- Legacy RGB 0x40 masks: 32 bpp -> B8G8R8X8 (88) via `0x141db9612..0x141db961c`; 24 bpp (`CMP EAX,0x18` at `0x141db9623..0x141db9628`) also -> 88 — PROVEN — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:402-403
- DX10 resource dimension mapping (2->1D, 3->2D, 4->3D, miscFlag&4 -> cube) at `0x141db9268` — PROVEN — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:557
- Format name strings `0x1451e9330`/`0x1451e9348` "BC6H_*" and `0x14520fa28..0x14520fa58` "RF_BC6H_*/RF_BC7*" — PROVEN — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:828
#### Runtime texture classes
- CStreamedTexture ctor 0x141dcecf0 vtable 0x1451fa388 size 0xe0; CTextureManager ctor 0x141ebaf30 vtables 0x1452068e0+0x145206860 size 0x498 (sets DAT_1462bc750); CTextureManager12 (0x141d378e0 case 3) vtables 0x1451f3300/0x1451f33e0/0x1451f3460 size 0x540; CTexture12 (0x141d5afa0 -> 0x141db8ea0) vtables 0x1451f2028/0x1451f2100/0x1451f2130 size 0x198; CStagingTexturePool vtable 0x1451f34e0 size 0x5e0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:597-605
- Singletons DAT_1462bc750, DAT_1462bc608 (mirror DAT_1462bc820), DAT_1462d7748 CRenderEngine (frame +0x3e8, device +0x330), DAT_1462bc758; DX11 variant 0x141d1d0b0; DX12 created — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:607-610
- CStreamedTexture fields (+0x08 name, +0x58 LOD scale, +0x5c LOD shift, +0x6c async, +0x88 7, +0x90/+0x94 blocks, +0xa0 base data, +0xb8/+0xc0 pages, +0xd0 CTexture12*, +0xd8 throttle) — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:612-616
- CStreamedTexture methods 0x141dce140..0x141dd1de0 (OnStreamedData magic "_CTT" 0x5454435f; ParseStream FNV-1a 9-byte key; LoadFromFileDB key "Levels"; BuildFileName L"%ls%d/%d%s%d%s"; RebuildPages name INFERRED) — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:620-643
- CTextureManager12 slots 9 PerFrameUpdate 0x141d5ab00, 10 RetireUploads 0x141d5ab60, 20 CreateTextureObject 0x141d5afa0, 24 PurgeUnused 0x141d5b120, 26 ReleaseTexture 0x141d5b2d0; readback 0x141d5acf0 guard 300 MiB — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:645-653
- CTexture12 vtable slots (GetRTV +0x148, GetSRV +0x160, Lock 0x141d68450, Unlock 0x141d686e0, FillStreamedDesc 0x141d68be0) — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:655-659
- CreateTexture 0x141ebdc40 (~60 callers listed), LoadTexture 0x141ebca50, DestroyTexture 0x141ec12c0, ReturnToPool 0x141ec1670, AllocateGPUDescriptors 0x141d5ce10, commit 0x141d5ae30 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:661-676
- UpdateBaseTextureData: IslandBaseTexture 0x21, extent (w*4)|(h<<18), 1 mip, Lock/memcpy/Unlock — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:680-685
- SelectLevel / RequestPage formulas (lodBits, 11-bit tiles, .ctt desc.type 7, throttle) — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:687-695
- UploadMipLevels sync 0x141dd4a00 / async 0x141dd5580 prio 0x11; BuildMip 0x141dd3ae0; CopyToTexture 0x141dd4610; Commit 0x141dd43f0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:697-699
- UpdateHeightTexture R16, extent (w*2)|(h<<17), f=(h-DAT_14550e2a8)*DAT_14550d480 clamp [0,DAT_14550d868], u16(f*DAT_14550dfd0+DAT_14550d700) — [PROVEN code; constants must be read from exe] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:701-704
- CreateGroundTextures tint 0x21, grit 0x28 BC5, slush 0x27 BC4 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:706-719
- Missing call sites of `CTextureManager::CreateTexture 0x141ebdc40`: `0x141e36930`, `0x141d0b970`, `0x141ece1b0`, `0x141df0480`(x2), `0x141db88d0`, `0x141c5cff0`, `0x141c744d0`(x2), `0x141eba9f0`, `0x141eba1f0`, `0x141eba390`, `0x141eba530`, `0x141cb1dd0`, `0x141d2f460`, `0x141d6c000`(x2), `0x141e44a90`, `0x141e739e0`, `0x141ef8640`(x4), `0x141ebe2f0` — PROVEN — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:670-676 — CONFLICTING: batch-36 recheck labels the same list LEAD (old doc, unconfirmed) (RD3D-TEXTURES.md:138-146)
#### Streaming policy
- CStagingTexturePool::Init 0x141d69df0 tier budgets (addresses 0x141d69eca..0x141d69f15); tracker vtable 0x1451f21b0 caps 0x141d6a178..0x141d6a1a7 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:727-738
- UploadPendingTextures 0x141d5b340: limit=budget-0x1400000 @0x141d5b3c1 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:740-742
- ComputeTotalSizeBytes 0x141dba420; resident counter +0x150; PollAsyncLoads 0x141d5b7b0; CTextureManager+0x48 streamed mip setting — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:744-748
- Name map +0x1e0, refcount +0x8, LRU +0x438/+0x450/+0x468, pending +0x480, retire ring +0x520..+0x538 at frame>=submit+2 — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:750-756
- No size-driven LRU eviction — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:758-760
- Streamed-texture flow diagram — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:762-772
#### GPU upload
- 0x141db9090 -> [vtbl+0x80] @0x141db968b -> 0x141d67d10 -> 0x141d3f8c0 (CreateCommittedResource @0x141d3fa4c, heap props 0x1451f4160) -> 0x141d3fbf0 -> 0x141d3dde0 (GetCopyableFootprints @0x141d3def2, memcpy 0x1443d82b0 @0x141d3e011, CopyTextureRegion @0x141d3e1b1); blocks verbatim — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:776-801
- Lock/Unlock path Map 0x141d639a0 / Unmap 0x141d63b80, staging 512-B aligned — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:803-812
- cMipGen* effect params FUN_141db24b0 / terrain FUN_141de6020; mipgen = effect pass of owner — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:814-823
- `D3D12_RESOURCE_DESC.Format` (+0x20) written at `0x141d3f905` in `CCommandContext12::CreateTexture` before `CreateCommittedResource 0x141d3fa4c` — PROVEN — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:786,875
#### Codec audit
- No CPU BC codec found; 0x141fa3710 PNG/PSB decoder refuses DDS; 0x141fcd480 DDS/PNG header reader; 0x141fccaf0 WriteBC1ImageToDDS; 0x141fc9ea0 DX10 writer; 0x141dd00d0 debug dump — [PROVEN (absence not formal)] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:825-846
- terrain_compress.fx GPU: FUN_141dd3290 load, FUN_141dd53d0 dispatch (x+7)>>3, 0x141dd3ae0 decompress tech 4/5, FUN_141dd3640 compress 0/1/2, FUN_141dd4610 normal BC5 7/10 EFormat 0x1c — [PROVEN dispatch; mapping INFERRED] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:848-871
- Contradiction: older RD3D-TERRAIN-BAKE: 6/8/9/7 mipgen, 4/5 compress; newer: 4/5 decompress, 0/1/2 compress, 7/10 BC5 — [both recorded; newer INFERRED] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:869-871,1146
- Terrain diffuse DXGI 98 at every mip — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:877-878
#### Corrections
- RD3D-TEXTURES shifted DXGI names corrected (71 BC1_UNORM, 80 BC4_UNORM, 83 BC5_UNORM, 96 BC6H_SF16; tint/base linear) — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:1143
- DDS-INVENTORY "DXT5 +mips 62 files / 112,730,944 B" and q/t rows superseded by DDS-READER split (DXT5 +mips 59 / 12,066,784 B plus cube rows; D3DFORMAT 113/116 decoded; uncompressed named from masks); every changed row matched by identical (count, bytes) — [PROVEN data] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:1132
- Raw-RGBA fallback corrected; 0x1451f4040 has 6 entries; 0x141d67d10 is CreateResource not CCommandContext12::CreateTexture — [PROVEN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:1144-1147
#### Open
- sRGB permutation; A8 .a vs .r; B8G8R8A8 order; ValidateDesc block-size derivation; miscFlags2; 0x141fa3650; partial cube faces — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:1151-1164
- CPU codec absence proof; terrain_compress BC5 layout; WriteBC1 input (FUN_141dd1de0); size agreement; desc bits; EFormat 45 use; SRGB override at bind — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:1166-1177
- CStreamedTexture slot names; MakeResident/Evict strings; 8 MiB cap; normal/water creation site; caller frequency; desc copy; names for 0x141dd00d0/0x141dceec0 — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-05-TEXTURES-DDS-PNG.md:1179-1191


### From batch-11

#### Texture creation and DDS reading
- DDS parser FUN_141db9090 (vtable 0x1451fa970 slot +0x70 at 0x1451fa9e0; tail slot +0x80 0x1451fa9f0 -> 0x141db9af0; 0 direct callers): "DXT1" -> 0x21, "DXT3" -> 0x23, "DXT5" -> 0x25, "BC4U" -> 0x27, "BC5U" -> 0x28, "DX10" -> dxgiFormat sub-switch; uncompressed 0x41/32 -> 6, 0x40/32 -> 5, 0x40/24 -> 0xd, 8-bit -> 0xb; kind table 0x1451ec120; +0x24 mip bits; +0x28 = *(param_1+0x9c) — [LEAD (old doc, unconfirmed)] — src: T10:1327-1332
- Second reader set rdsdk::CImageInfos::GetInfo 0x141fcdc60 / 0x141fcd480 (RDSdk\PictureLoader\ImageFunctions.cpp) — [UNKNOWN] (old doc: UNVERIFIED) — src: T10:1332-1333
- Creation path 0x141dcfb40 -> 0x141dd1d50 (L"%ls%d/%d%s%d%s", .dds/.ctt) -> 0x141ebca50 (VFS_Exists, 0x141ec11f0, 0x141e37a40) -> rd3d::CCommandContext12::CreateTexture 0x141d3f8c0; hop 0x141ebca50 -> 0x141db9090 — [LEAD] / [INFERRED] — src: T10:1334-1337
- Wrappers FUN_141ebca50(mgr,&name,&desc,flags) vs FUN_141ebdc40(mgr,&desc,&name,flags) (obj=mgr->vt[0xa0](), name at obj+0x60, obj->vt[0x78](obj,desc,flags)); PageTexture::CreateOrReuse 0x141dd5580; manager object DAT_1462bc750 (factory/vtable UNKNOWN) — [LEAD] — src: T10:761-763, T10:804, T10:1683
- CTextureDesc 0x20 B: +0x00 dimension, +0x04, +0x08 format, +0x0C (h<<16)|w, +0x10 0x0001_0000/0x0001_0001, +0x12 array size u16, +0x14 |=0x00FFFF00, +0x18 bits 0..9 mips, +0x1C bit 0 (-> tex+0x9c); cost table UNK_1451ebe70[format] — [LEAD (old doc, unconfirmed)] — src: T10:771-773, T10:804-806
- RegisterTextureGroup 0x141ebe620 (param_1[idx+0x54], idx<0x1c); RTT table 0x145f04be0 (29); engine format id -> DXGI table 0x1451f5920 used by rd3d::CFrameBuffer12::Create 0x141d60be0 — [LEAD (old doc, unconfirmed)] — src: T10:597-601, T10:627-628
- CTexture 0x10f0 B (ctor FUN_141daf9a0), CTexture::Create 0x141dafaf0 — [LEAD (old doc, unconfirmed)] — src: T10:1620-1621
- Input-layout builder CEffectFilePass12::BuildInputLayout 0x141d4d050: format from table 0x1451f4f30 (20 dwords [41,16,6,2,34,10,28,38,14,36,12,43,18,8,4,42,17,7,3,0]); index 6 = 28 R8G8B8A8_UNORM the only 8-bit entry (no SNORM/UINT/SINT 8-bit); semantic names UNK_1451fd4a0 — [PROVEN] — src: V11:730-732, V11:1069-1074


### From batch-13

#### 7.E1 Evidence — RTT_* definitions (source `anno1800/reference/testings/RD3D-RTT-DEFINITIONS.md`)
- Project: `ghproj_rttdefs` / `Anno1800.exe` (read-only). All addresses are image-base-relative — [LEAD (old doc, unconfirmed; tooling path)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1596

#### 7.E1 Evidence — RTT_* definitions (source `anno1800/reference/testings/RD3D-RTT-DEFINITIONS.md`) / 1. The container: `DAT_1462bc750` is a pointer, not a struct
- instruction at `0x141d4c174` is: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1597
- (`0x145e55000..0x1464d3fff`, `R=1 W=1 X=0`) and is **0 in the file** — the whole — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1598
- `0x1462bc000..0x1462bcfff` window is zero on disk. It is assigned at runtime. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1599
- `DAT_1462bc750` · `ITextureManager*` — the single live texture/render-target manager · `0x141ebb482` (`FUN_141ebaf30` ctor tail: `DAT_1462bc750 = param_1`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1600
- `DAT_1462bc5e0` · backbuffer description object (colour EFormat `+0x10`, depth EFormat `+0x14`, sizes at `+0x24/+0x2c`) · ctor of `FUN_141d1fcd0` family; cleared in `FUN_141d1fcd0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1601
- `DAT_1462bc600` · 0x330-byte device/swapchain config (`SampleDesc` at `+0x318/+0x31c`) · `FUN_141d37730` (`DAT_1462bc600 = puVar3`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1602

#### 7.E1 Evidence — RTT_* definitions (source `anno1800/reference/testings/RD3D-RTT-DEFINITIONS.md`) / The class
- `+0x388` = `ITextureManager::m_pPredefinedCS`, the critical section that guards the array. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1603
- Base destructor: `FUN_141ebb4f0` (`0x141ebb4f0`) — sets `DAT_1462bc750 = 0`; it does **not** free — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1604
- `m_predefined` (the entries are owned by the manager's texture list at `+0x230/+0x238`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1605

#### 7.E1 Evidence — RTT_* definitions (source `anno1800/reference/testings/RD3D-RTT-DEFINITIONS.md`) / 2. The writer: `ITextureManager::CreatePredefined` @ `0x141ebe620`
- (`0x1451f4ca8+0xb8 = 0x1451f4d60`, `0x1451f3300+0xb8 = 0x1451f33b8`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1606
- The counterpart remover is `FUN_141ebe730` (`ITextureManager::RemovePredefined`): it scans — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1607
- (`0x141d4c174..0x141d4c205`). If the slot is 0 the setup **fails** (`return 0`), i.e. a pass that — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1608

#### 7.E1 Evidence — RTT_* definitions (source `anno1800/reference/testings/RD3D-RTT-DEFINITIONS.md`) / 3. The per-slice descriptor layout
- `+0x00` · `std::string` (0x20) · debug name, e.g. `"RT_DEFAULT"` · `FUN_14004f460(&slice, "RT_DEFAULT", 10)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1609
- `+0x20` · `u32` · width (0 = take from backbuffer) · `uStack_2f8 = 0x20000000200` → 512×512 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1610
- `+0x40` · `u32` · flags (`0x50`, `0x51`, `0xd1`, `0x300`, `8`, …) · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1611
- `+0x4c`..`+0x5c` · 4 × `u32` · defaults from `.rdata 0x14550f350`; for the backbuffer-sized targets overwritten from `DAT_1462bc5e0+0x24/+0x2c` · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1612
- `kind = 2; if (msaaEnabled) kind = 6;` where `msaaEnabled` is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1613

#### 7.E1 Evidence — RTT_* definitions (source `anno1800/reference/testings/RD3D-RTT-DEFINITIONS.md`) / Format tables (length settled)
- [44]=0x63(BC7_SRGB), [45]=0` and `0x1451f59d8..0x1451f59df` is zero padding. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1614
- `0x145f04a70` — EFormat → name, `char*[46]` (`0x145f04a70 + 46*8 = 0x145f04be0`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1615
- are **not** the `RTT_*` strings — they are the resource names (`RT_DEFAULT`, `RT_NORMALS`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1616

#### 7.E1 Evidence — RTT_* definitions (source `anno1800/reference/testings/RD3D-RTT-DEFINITIONS.md`) / 4. Registration sites (index ← creating function ← resource name)
- 1 · `RTT_DEFAULT` · `0x141e86360` · I (`plVar13[0x55]`) · `RT_DEFAULT_DEPTH` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1617
- 3 · `RTT_NORMALS` · `0x141e86360` · I (`plVar13[0x57]`) · `RT_NORMALS` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1618
- 4 · `RTT_SHADOW` · `0x141ea05d0` · I (`plVar2[0x58]`) · `RT_SHADOW_DEPTH` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1619
- 6 · `RTT_SSR` · `0x141e4b9e0` · I (`plVar8[0x5a]`) · `SSR_MainColor` + `SSR_MainGloss` + `SSR_MainDepth` (3 MRT slices) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1620
- 8 · `RTT_DEFAULT_DEPTH_COPY` · `0x141e86360` · I (`plVar13[0x5c]`) · `RT_DEFAULT_DEPTH_COPY` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1621
- 9 · `RTT_POST_INTERMEDIATE` · `0x141e86360` · P (`uVar10=9`) · `RT_INTERMEDIATE_0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1622
- 11 · `RTT_SKY_CUBEMAP` · `0x141eae440` · P · `RT_SKY_CUBEMAP` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1623
- 12 · `RTT_PHYSICAL_WAVES_COLOR_0` · `0x141ec4440` · P · `RT_PHYSICAL_WAVES_0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1624
- 15 · `RTT_WATER_PARTICLES` · `0x141ec3b70` · P · `RT_WATER_PARTICLES_MAP_0_*` / `_1_*` (6 slices) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1625
- 18 · `RTT_TERRAIN_GRIT_BAKE` · `0x141de8af0` · P · `TerrainBakingDiff1` + `TerrainBakingHeight1` + `TerrainBakingGloss1` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1626

#### 7.E1 Evidence — RTT_* definitions (source `anno1800/reference/testings/RD3D-RTT-DEFINITIONS.md`) / 5. The table (formats actually set in code)
- 11 · `RTT_SKY_CUBEMAP` · `27 R16G16B16A16F → 10` · `3 D32FS8 → 20` · 64 × 64 · 5 (cube), `+0x2c=6` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1627

#### 7.E1 Evidence — RTT_* definitions (source `anno1800/reference/testings/RD3D-RTT-DEFINITIONS.md`) / 6. NOT FOUND
- a static 29-entry descriptor/format table · `PtrTo` on the `RTT_*` string addresses finds **exactly one** pointer each, the `char*[29]` at `0x145f04be0`; no parallel record table exists. The only tables in the area are the two EFormat tables (46 entries) and the RTT name table (29 entries). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1628
- formats for `RTT_SHADOW` (4) · `RT_SHADOW_DEPTH` is registered at `0x141ea05d0` (`plVar2[0x58]`), but the descriptor stores in that function are **copied in from `DAT_1462bc5e0`** (backbuffer state) and the decompiler's stack-slot coalescing makes the `+0x38/+0x3c` values ambiguous. Not asserted. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1629
- formats for `RTT_REFLECTION` (5) / `RTT_WATER_REFLECTION` (14) / `RTT_WATER_PARTICLES` (15) · `FUN_141ec3b70` builds 9 slices (`RT_REFLECTION_MAP_COLOR/DEPTH/TEMP`, `RT_WATER_PARTICLES_MAP_{0,1}_{0,1,2}`) whose format dwords are assembled through `CONCAT44` of values loaded from other stack structs; only the depth slice's `3` (`D32FS8`) is unambiguous. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1630
- formats for `RTT_PHYSICAL_WAVES_COLOR_0/1` (12/13) · `FUN_141ec4440` copies a template struct (`FUN_14004ecc0(&slice, &uStack_248)`) and only overrides the name; the format dwords live in the template, which is built before the visible window. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1631
- `RTT_OVERDRAW` (7), `RTT_FOAM_PARTICLES` (16), `RTT_UNDERWATER_BUILDER` (25), `RTT_EQUIRECTANGULAR_COLOR` (26), `RTT_GI_SAMPLE` (27) · **never registered.** Exhaustive check: (a) `RefTo 0x141ebe620` lists all 17 direct call sites — none uses these indices; (b) all functions that reference `DAT_1462bc750` were decompiled and grepped for every inlined `mgr[0x54+i]` store (`0x2a8 … 0x2e0`) — none writes slots 7/16/25/26/27; (c) `AsciiFind "RT_OVERDRAW" "RT_FOAM" "RT_EQUIRECTANGULAR" "RT_GI_SAMPLE"` finds **no such string anywhere in the image**, and `"RT_UNDERWATER"` exists (`0x1451e9998`) but has no RIP-relative reference. A pass declaring one of these as `Predefined` gets `SetupRenderTargetFormats` → `return 0`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1632

#### 7.E1 Evidence — RTT_* definitions (source `anno1800/reference/testings/RD3D-RTT-DEFINITIONS.md`) / 7. Reproduction
- `0x1462bc750` · `ITextureManager*` global pointer (0 in file) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1633
- `0x141ebe730` · `ITextureManager::RemovePredefined` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1634


### From batch-14
#### Texture tier -> _N.dds
- settings+0x180 = 2 - tier (High _0, Medium _1, Low _2); selects existing file, no resample — [PROVEN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1000-1010
- FUN_141ec1830 (0x141ec1810): walk from settings+0x180 down while per-level exists byte (asset+0x38+level, level<5) is 0; FUN_141ec11f0 formats %ls_%u.dds (0x14520d238) — [PROVEN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1012-1024
- FUN_141ec1750 same loop from texture manager (DAT_1462bc750) +0x48; FUN_141ebc2b0 sets manager+0x48 = settings+0x180 (0x141ebc2df after bit 0x40) — [PROVEN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1024-1026
- Gates: manager+0x50 != 0, flag 1 not flag 2 (+0xbc; +0x9c in FUN_141ec0ee0), settings+0x180 <= 1, *(DAT_1462d7748+0xd0)&1 — bit meanings — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1027-1029
- _3/_4 never chosen by this setting — [PROVEN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1029-1030
- TextureMemoryBudget (3 - level) << 29 floor follows tier — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1030-1031
- Examples m_beach_01_diff 1024/512/256, d_grass_08_diff 2048/1024/512 — [PROVEN] (data) — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1033-1037
- Older "Texture +0x5c NOT FOUND" superseded (0x141c359bc) — [PROVEN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:2238


### From batch-18
#### Texture creation wrappers and CTextureDesc
- FUN_141ebca50(mgr,&name,&desc,flags) used by CreateBakedTextures and PageTexture 0x141dd5580; FUN_141ebdc40(mgr,&desc,&name,flags) used by CTerrainIsland::Init and IslandBaseTexture — opposite argument order — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-TERRAIN-BAKE.md:418
- CTextureDesc 0x20 bytes: 0x00 dimension type (2); 0x04 reserved; 0x08 format (0x21, 0x15, 0x27, 0x28); 0x0C (height<<16)|width; 0x10 u16 mipCount,u16 arraySize; 0x14 flags |= 0x00FFFF00; 0x18 bits 0..9 mip count (0=full); 0x1C bit0 -> tex+0x9c bit0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-TERRAIN-BAKE.md:427
- Degenerate descriptor (format 0, size 0) = fallback; real size/format from named resource — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-TERRAIN-BAKE.md:440
#### Texture streaming
- CStreamedTexture vtable 0x1451fa388, size 0xe0, ctor 0x141dcecf0 (SelectLevel, RequestPage, OnPageReady, UploadMipLevels, BuildMipChain, ParseStream, LoadFromFileDB) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:210
- Staging budgets per tier (0x141d69df0): 0 400 MiB (0x19000000), 1 300 MiB, 2 160 MiB, 3 40 MiB, default 100 MiB; admission 0x141d5b340 used+size <= budget-0x1400000 (20 MiB reserve); no size LRU, no 8 MiB cap; no CPU BC decode — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:214
- Format table cross-check 0x1451f5920 (enum->DXGI), 0x1451ebe70 (bytes/texel), DDS loader switch 0x141db9090 (45 entries): 0x11 R16_UNORM (56) m_pHeightTexture; 0x21 BC1_UNORM_SRGB (71) IslandBaseTexture/m_pTintTexture; 0x27 BC4_SNORM (80) slush; 0x28 BC5_SNORM (83) grit — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:233
- Conflict resolution claim: in CreateTexture descriptor enum 0x21 means 8 B/texel (UpdateBaseTextureData 0x141dd0dc0 writes u64 per texel at this+0xa0, rows width*8 via FUN_1443d82b0), whereas DXGI table 0x21 = BC1; descriptor-enum->DXGI mapping in CreateResource 0x141d67d10 NOT FOUND; CTextureManager::CreateTexture 0x141ebdc40 forwards to tex vtbl+0x78, CTexture12::Create 0x141db9d60 via +0x80/+0x88; L"IslandBaseTexture" is UTF-16 — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:243
- Predefined targets: DAT_1462bc750 runtime global set by CTextureManager base ctor FUN_141ebaf30; CTextureManager created FUN_141d378e0/0x141d1d0b0 case 3 (new 0x540/0x4d0, vtable 0x1451f3300 D3D11 / 0x1451f4ca8 D3D12), memset(this+0x2a0,0,29*8); ITextureManager::CreatePredefined 0x141ebe620 (vslot 0xb8) stores this[0x54+rttIndex] if rttIndex < 0x1c, inlined at 5 more sites (22 registrations) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:722
- Target descriptor: +0x20/+0x24 w/h, +0x28..+0x30 1/1/1 (1/6/3 sky cube), +0x34 kind 2 plain/5 cube/6 MSAA, +0x38 colour EFormat, +0x3c depth EFormat, +0x40 flags, +0x44/+0x48 1.0f; no mip field — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:740
- Verified rows: 1 RTT_DEFAULT colour 8->29 (HDR 27->10) depth 3->20; 3 RTT_NORMALS 32 R11G11B10F->26; 6 RTT_SSR 3 MRT depth 3; 9 RT_INTERMEDIATE_0 6->28 +MSAA; 10 SSR_Blur0 8->29; 11 SKY_CUBEMAP 27->10 64x64 kind 5; 17/18 bake 6/11/12 512^2; 19 compress 28 R16G16B16A16_UINT 128^2; 20 prop visibility 6->28; 23 scattering 27->10; 24 scattering depth 3 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:753
- Never registered: RTT_OVERDRAW 7, FOAM_PARTICLES 16, UNDERWATER_BUILDER 25, EQUIRECTANGULAR_COLOR 26, GI_SAMPLE 27 (strings absent; "RT_UNDERWATER" exists unreferenced); slot 28 rejected by index < 0x1c; format table 0x1451f5920 is u32[46] ([45]=0) — [NOT PRESENT] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RENDER-FEATURE-INVENTORY.md:771


### From batch-20
#### TMMU
- Budget 0x141dec590, accept rule 0x141dece80; TextureManager_ResolveDowngradedPath 0x141ec1830 (coarsest level <= 2); 150-frame idle downgrade; list sort key 0x141ceeaa0 and size fn 0x141dba420 not decompiled — LEAD (old doc, unconfirmed) / [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/DELIVERY-PROPS-2026-11-10.md:107,188


### From batch-21
#### TMMU
- `TMMU_ComputeBudget 0x141dec590` from `DXGI_ADAPTER_DESC.DedicatedVideoMemory`; `TMMU_Update 0x141dec6f0` per frame; downgrade idle threshold `0x96`=150 frames at `0x141ebb0d6 mov qword ptr [rsi+0x108],0x96`; 4–5 upgrades in flight; textures start downgraded, upgrade deferred — [LEAD (old doc, unconfirmed)] — src: DA/ENGINE-PERFORMANCE-2026-11-13.md:522-532
- `TextureManager_ResolvePath 0x141ec1750`; `TextureManager_ResolveDowngradedPath 0x141ec1830` (lower-level variant, marks downgraded); `0x141ec1fa0` logs `UndiscoveredManager.cpp` (`0x14520d380`); `0x141ec29b0`, `0x141ec3510` (water texture setup), `0x141ec3b70` (reflection target ×settings+0xf0, 3 mips) not read in detail; `0x141ed6e90` logs `ModelRenderContext.cpp` (`0x14520e350`); `0x141ed7cf0`, `0x141edc370` (7,448 B) unread — [LEAD] — src: DA/ENGINE-PERFORMANCE-DECOMPILED.md:269-286
- Gap G2: TMMU block `141de6000..141df4000` and `141eb5000..141ec0000` not dumped — [UNKNOWN] — src: DA/ENGINE-PERFORMANCE-DECOMPILED.md:505


### From batch-22

#### DDS population and engine DDS loader (READER-DDS)
- Shipped .dds: 160,374 files, 39,222,297,477 B in file.db v3 (442,067 live files, 38 archives); every file holds exactly the declared mip chain (0 truncated/slack/overrun) — [LEAD (old doc, unconfirmed); population-measured] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:41-56
- Formats: DX10 BC7_UNORM 87,594; DXT1 72,220; BC4U 423; DXT5 79 (75 2D, 3 cube, 1 volume); uncompressed 32bpp 25; D3DFMT 113 A16B16G16R16F 11 (10 cube); 8bpp 8 (1 volume); D3DFMT 116 A32B32G32R32F 6 cubes; DX10 BC6H_SF16 2 volumes; BC7_UNORM_SRGB 2 arrays; R8G8_UNORM 2; R16G16_FLOAT 1; R8G8B8A8_UNORM 1 array — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:58-75
- Mip histogram: 69,744 single-mip (69,658 are terrain tint pages DXT1 512x512 under tintmaps); 90,630 ship >1 mip (up to 13); levels 1+ = 7.51 GB (19.1 %) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:77-84
- Cubes/arrays/volumes by path: sky `anno_panorama_diffuse.dds` (16^2 cube fmt113), `sky/daytimes/panorama_{arctic_noon,dawn,noon,night}_diffuse/_specular.dds` (specular 256^2 9 mips), damage arrays `effects/damage/damage_interior_diff_{0,1,2}.dds`, volumes `environment/rainsplash2_bump.dds` (DXT5 256x256x16), `noise/noise_3d.dds` (64^3? 64x64x64 7 mips), `water/waves_small_xz.dds`, `water/waves_small_y.dds` (BC6H_SF16 512x512x48 1 mip), DXT5 cubes `sky/skybox_earth2048_0{1,1_night,4}.dds` 2048^2 12 mips — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:86-102
- All 19 cubes are legacy (dwCaps2 0x200 + face bits 0xFE00), none DX10 cube; arrays are DX10 2D arraySize 2; header offsets used 8/12/16/28/80/84/108/112 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:104-112
- 4 BC files with top level not multiple of 4: `mining_05/maps/blanks_1.dds` 230x600, `blanks_2.dds` 115x300, `ui/3d_objects/expedition_marker/expedition_marker_1.dds` 830x250, `_2.dds` 415x125 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:114-124
- Engine DDS format switch `0x141db9090`: accepts BC1 (0x21/0x22; DXGI 71/72), BC2 74/75, BC3 77/78, BC4 80 only, BC5 83 only, BC6H 95/96, BC7 98/99, RGBA8/BGRA8/BGRX8 (28/87/88 + legacy 32/24bpp), R8_UNORM 61, R8G8 49, R16G16F 34, R16G16B16A16F 10/113, R32G32B32A32F 2/116, plus R32_FLOAT, R32_UINT, D16/D24/D32, R11G11B10F, R10G10B10A2, B5G6R5, R24_X8; refuses typeless (default `0x141db9642` -> 0) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:156-172
- Engine builds R8G8B8A8_UNORM for every 32-bpp file ignoring channel masks (`0x141db9601..0x141db960b`); 3 B8G8R8A8-mask files (rainsplash.dds, particles_foam.dds, particles_spray.dds) and 2 alpha-only 8bpp (coast_waves.dds, noise.dds) thus show swapped/alpha-as-red in game — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:390-405
- Shipped `terrain_baking.fx:679-684` psGenerateMip point-samples LOD 0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:252-257
- BRDF LUT `effects/brdf/prefiltered_environment_brdf.dds` R16G16_FLOAT 9 mips; SMAA `effects/smaa/areas.dds` R8G8; `effects/noise/blue_noise_32_0.dds` R8; `water/coast_waves.dds` 8bpp — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:146-153
- Shipped DXT5: 18.16 % of colour blocks have c0<=c1 but none use index 2/3 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:319-328
- Reachability of the 2 BC7_UNORM_SRGB arrays from an island render — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:487-491
- Anno 117 DDS not measured — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:501-502
- Reproduce commands (tools/DdsChainAudit, tools/DdsDecodeCompare) skipped as procedure — [n/a] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/READER-DDS-2026-11-10.md:506-533


### From batch-23
#### TMMU switch, report and stats
- `engine.ini` `DisableTMMU` read by settings serializer `0x140a6f7a0`: `FUN_1400c4110(param_2, "DisableTMMU" @0x1450ff6d0, param_1+0x35)` -> bool at settings+0x35 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:10
- User's engine.ini has `"DisableTMMU": false` (TMMU on) — [PROVEN (data, one install)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:11
- TMMU report `FUN_141eb52b0` ("TMMU INFOS" at `0x141eb53e0`), labels `0x14520c8b0`/`c8e0`/`c938`/`c980` (Used Memory, Used Memory current list, Deferred Upgrade Requests, files loading); fields stats+0x36518 (u64 bytes), +0x36538 (u32 bytes), +0x36520 (count), `[0x1462da2d8]+0xa0` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:12
- Texture table writer `FUN_141ebfbf0` has column "Downgraded" (`0x141ec02d4`) beside "MipMap Levels", "Depth", "BitDepth"; downgrade rule not read from it — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:13
- Stats cleared per frame in `FUN_141dc48e0`: [+0x36518]=0 (`0x141dc494d`), [+0x36520]=0, [+0x36538]=0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:14
- Producer of the +0x36520 counter NOT FOUND: only reset, report copy (`0x141eb0eae/eb4`) and report read (`0x141eb5510`) use disp 0x36520; producer writes through another base — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:17
#### TMMU algorithm
- Owner `CTextureManager`: ctor `TextureManagerBaseCtor 0x141ebaf00`, vtable `0x1452068e0`, singleton `[0x1462bc750]`; TMMU state = sub-object at manager+0x50, enabled by bit 1 of `[0x1462d7748]+0xd0` — [PROVEN (decompiled)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:23
- Budget `TMMU_ComputeBudget 0x141dec590`: mem = DXGI_ADAPTER_DESC.DedicatedVideoMemory (device+0xc0 holds desc; slot 0xe8 of CDevice3D12 `0x141d45d70` copies +0x1d0 (=desc+0x110) to out+0x18); hi = max((u32)(mem*0.3) [`0x141dec61a` mulsd [0x14550d950]=0.3 f64], (3 - textureLevel[settings+0x180])*512 MiB + 256 MiB [`0x141dec63c` sub, `0x141dec642` shl 0x1d, +0x10000000]); lo = hi*2/3 (`0x141dec65b` mul 0xaaaaaaaaaaaaaaab); [+0xf8]=hi, [+0xf0]=lo — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:26
- Note the (u32) truncation of 0.3*DedicatedVideoMemory (viewer applied it; 22,608 MiB card -> 2,686 MiB hi, lo 1,791 MiB) — [SUSPECT (capture)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:79
- Level 0 floor 1,792 MiB (arithmetic) — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:35
- `TextureManager_ResolvePath 0x141ec1750`: start at settings+0x180, step to finer levels until texture ships that `_N.dds` (one byte per level at texture+0x38..+0x3c) — [PROVEN (decompiled)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:37
- `TextureManager_ResolveDowngradedPath 0x141ec1830` (TMMU path when streamable: flags +0xbc bit0 set, bit1 clear, level <= 1): resolve full level as upgrade target, load lower level first from level 2 down, mark downgraded — [PROVEN (decompiled)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:38
- `TextureManager_OnTextureQualityChanged 0x141ebc2b0` re-resolves every texture on quality change — [PROVEN (decompiled)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:41
- `TMMU_Update 0x141dec6f0` per frame: (1) drain thread-safe request queue -> TMMU_RequestUpgrade; (2) if used(+0xe0) > lo(+0xf0): over four priority lists downgrade (`0x141ebd840`) textures unused > +0x108 frames (last use +0xc0, frame number `[0x1462d7748]+1000` stored in +0x10c), keep LRU candidate; if used > hi(+0xf8) sort candidates and downgrade until used <= hi; (3) upgrades list 3 down to 0 while <= 4 in flight and used + pending(+0x100) < hi; if blocked downgrade LRU candidate — [PROVEN (decompiled)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:43
- `TMMU_RequestUpgrade 0x141dece80`: accepted only with < 5 in flight and used + pending + full-level size (`0x141dba420(tex, 2 - level)`) <= hi; then pending += size, texture +0xcc |= 4 (upgrading), file load queued on resource handler `[0x1462da2d8]` (`0x141f78490`); else deferred ("Deferred Upgrade Requests") — [PROVEN (decompiled)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:51
- Idle threshold TMMU+0x108 = 0x96 (150 frames) written by ctor `0x141ebb0d6 mov qword [rsi+0x108],0x96`; same run zeroes +0xe0, +0xf0/+0xf8, +0x100 at `0x141ebb0e1..0x141ebb0fd`; no other writer (`0x141dedcab` is a stack slot) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:60
- Texture ctor `0x141db8f8a..0x141db8f95`: `and al,0xf1; or al,1` on [rbx+0xbc] -> bit0 on for every texture, bits1-3 clear; writer of bit 1 ("keep full" exemption) NOT FOUND — [PROVEN / NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:61
- List index = texture+0x94 low byte, 0 from ctor (`0x141db8ee4`, `0x141db8f29`); tracked while +0xb4 < 4 (0 from ctor `0x141db8f70`); register step `0x141dbaa80..0x141dbab20`: guard bit0 (and bit1 when one mip and not downgraded), `cmp byte [rbx+0xb4],4`, used += current size (`0x141dba310`), peak +0xe8 = max, list = TMMU+((+0x94)+2)*16 full / ((+0x94)+6)*16 downgraded, insert `0x141ceeaa0` — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:62
- Four "full" lists TMMU+0x20..+0x50 (downgrade candidates), four "downgraded" lists +0x60..+0x90 (upgrade candidates, walked 3->0); all textures priority 0 -> LRU downgrade, list-order upgrade — [INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:64
- Open: what sets flag bit 1, set sort key `0x141ceeaa0`, downgrade body `0x141ebd840`, size function `0x141dba420` (viewer label `RO-TMMU-ORDER`) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:70
#### DXGI video memory info
- Device `[0x1462bc600]` keeps two DXGI_QUERY_VIDEO_MEMORY_INFO: local at +0x268 Budget, +0x270 CurrentUsage, +0x278 AvailableForReservation, +0x280 CurrentReservation; non-local +0x288..+0x2a0; printed by `CDevice3D12_BuildInfoString` (`0x141d454df mov r8,[rsi+0x268]`) and memory report `FUN_141eb4790`; query out-pointer `lea r9,[rbx+0x268]` at `0x141d4544b`/`0x141d46598` (callee unnamed); which system reads the budget: open — [PROVEN layout / UNKNOWN consumer] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:88
#### Texture quality and related settings
- Files open as `<stem>_<level>.dds`, start level = 2 - tier (`0x141c359bc`) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:102
- engine.ini same record: `EnableAnimationPruning` +0x36, `PreloadConfigs` +0x30, `EnablePropLoading` +0x33, `EnableShaderCache` +0x31 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:105
- Engine keeps shipped BC blocks + mips on GPU; one texture per terrain material (not array) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:110
- Shipped terrain material maps mix formats/sizes within one island (colony03_3rdparty09_01 diffuse BC7 1024 vs 512; moderate_3rdparty06_01 BC7 2048 vs 1024) — [PROVEN (data, 2 islands)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:118
- Shipped cfg `data/eoy21/.../mining_01_coal_heap_big.cfg <cModelDiffTex>` names a non-shipped `test_data/graphics/dummy/...` texture (ggj_l_01) — [PROVEN (data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:143
- Skipped: viewer memory/peak-commit numbers, all-island gate tallies, omission-baseline chatter — progress — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-ENGINE-MEMORY-PERFORMANCE.md:108-152


### From batch-24

#### Texture quality -> _N.dds
- 0x141c359bc: settings+0x5c Texture tier -> +0x180 = 2/1/0; change bit 0x40 at +0x1b0 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-GRAPHICS-SETTINGS.md:195-207
- Every picture from a file takes the level, whatever it is for: slot function 0x141dba820 -> `LoadTexture` 0x141ec0ee0, which calls 0x141ec1750 (0x141ec0fb0) and looks at no kind. So the pictures of effects open their
  `_1` and `_2` files too — [PROVEN 2026-12-26] — viewer: `rust/files/src/coarser.rs`, for models and effects.
- FUN_141ec1830 (0x141ec1810): start at settings+0x180, walk down while per-level exists byte (asset+0x38+level, level<5) false; name builder 0x141ec11f0 `%ls_%u.dds` (0x14520d238); FUN_141ec1750 same loop from manager+0x48 — [PROVEN (old doc, decompiled)] — src: Old docs/E/ENGINE-GRAPHICS-SETTINGS.md:209-224
- Texture manager DAT_1462bc750: 0x141ebc2b0 writes manager+0x48 = settings+0x180; 0x141ec1830 taken when manager+0x50!=0, texture flag1 not flag2 (+0xbc / +0x9c in 0x141ec0ee0), settings+0x180<=1; both require *(DAT_1462d7748+0xd0)&1; meanings UNKNOWN — [PROVEN / UNKNOWN] — src: Old docs/E/ENGINE-GRAPHICS-SETTINGS.md:224-230
- Fallback only walks down to _0; _3/_4 never chosen by this setting — [PROVEN (old doc)] — src: Old docs/E/ENGINE-GRAPHICS-SETTINGS.md:240-241


### From batch-31
#### Texture name rule and DDS facts
- TextureMip0 rule: cut name at last `.`, append `_0.dds` — FUN_141ec11f0 ("%ls_%u.dds" 0x14520d238), index 0 from FUN_141ebca50 (141ebd3c5 XOR R8D,R8D) — [LEAD (old doc "proven")] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:247,493-497
- Engine noise texture `data/graphics/effects/noise/blue_noise_32.png` string 0x14520a9c0, loaded at 0x141e66874; resolves to `blue_noise_32_0.dds` via the _0.dds rule — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:493-497
- `water_ocean.fx` has no exe string — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:533
- Of 65 typed `data/...` literals in old viewer src: 31 exact engine strings, 7 prefixes, 27 not in the exe — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-MAINDATA-MAP-2026-11-24.md:490-492
- DDS headers (texconv): legacy dwFourCC may carry a D3DFORMAT number (0x71=113 A16B16G16R16F, 0x74=116 A32B32G32R32F); DX10 headers carry DXGI numbers (34 = R16G16_FLOAT); `anno_panorama.dds` is a cube; shipped mix BC7 87,564 files / 28.65 GB, DXT1 72,220 / 10.14 GB — [MEASURED (data via texconv)] — src: Old docs/anno1800/archive/superseded-2026-11-27/process/SEQUENCE-FIRST.md:109-112
- Generic texture loader not keyed by extension; `.dds` appears only in full paths (e.g. waves_small_xz.dds in OceanSimulator 0x141d16800) — [NOT FOUND (extension-keyed loader)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ANNO1800-ENGINE-FILE-LOADERS-2026-11-24.md:57

#### Shipped DDS population (DDS-READER, header census of every .dds)
- 160,374 `.dds`, 39,222,297,477 B (36.53 GiB), 0 unreadable, 0 not found; index file.db v3, 442,067 live, 38 archives, md5 4e72cc883480ea26b719089537dd6981 — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/DDS-READER.md:5-11
- CONTRADICTION: file.db MD5 differs between DDS-READER (4e72cc88...) and STREAMING (5c95022c...) — different install snapshots — [MEASURED both] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/DDS-READER.md:5; island/STREAMING.md:43
- Header layout read: DDS_HEADER (124 B after magic) + DDS_HEADER_DXT10 when dwFourCC=='DX10'; offsets 0 magic 'DDS ', 4 dwSize 124, 8 dwFlags (DDSD_DEPTH 0x00800000), 12 height, 16 width, 20 pitch/linear size, 24 depth, 28 mip count (0 = one), 76 ddspf.dwSize 32, 80 ddspf.dwFlags, 84 dwFourCC, 88 RGBBitCount, 92-104 masks, 108 dwCaps, 112 dwCaps2 (CUBEMAP 0x200), 128 dxgiFormat, 132 resourceDimension, 136 miscFlag (TEXTURECUBE 0x4), 140 arraySize — [PROVEN (dds.h layout; data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/DDS-READER.md:13-41
- Format vocabularies: 1 DX10 -> DXGI_FORMAT; 2 dwFourCC <= 0xFFFF -> D3DFORMAT number (D3D9 exporters); 3 > 0xFFFF -> FourCC string; 4 FourCC 0 -> channel masks (DXGI order) — [method; viewer reader, not engine] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/DDS-READER.md:43-68
- Sources: DX10 87,602 (54.62%), FourCC string 72,722, channel masks 33, D3DFORMAT number 17; 17 distinct formats; BC7_UNORM + DXT1 = 159,814 files (99.65%); block-compressed 160,320 (99.97%); 19 cubes, 4 3D textures, 3 arrays — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/DDS-READER.md:89-103
- Format table: DX10 BC7_UNORM 87,594 (4..12288 x 4..4608, 1..13 mips); DXT1 72,220; BC4U 423; DXT5 cube 3; D3DFMT 116 A32B32G32R32F cube 6; DX10 BC6H_SF16 2; uncompressed R8G8B8A8 22; D3DFMT 113 A16B16G16R16F cube 10; DXT5 76; L8 6; B8G8R8A8 3; DX10 R16G16_FLOAT 1; A8 2; DX10 BC7_UNORM_SRGB 2; D3DFMT 113 1; DX10 R8G8_UNORM 2; DX10 R8G8B8A8_UNORM 1 — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/DDS-READER.md:111-129
- DXT1 single-mip 512x512 = 69,658 files (the tint pages); BC7 +mips 87,564 — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/DDS-READER.md:154-156
- 3D textures: `data/graphics/effects/environment/rainsplash2_bump.dds` 256x256x16 DXT5; `data/graphics/effects/noise/noise_3d.dds` 64x64x64 L8 7 mips; `data/graphics/effects/water/waves_small_xz.dds` and `waves_small_y.dds` 512x512x48 BC6H_SF16; arrays `data/graphics/effects/damage/damage_interior_diff_{0,1,2}.dds` (2 slices) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/DDS-READER.md:131-139
- Named examples verified by texconv: `anno_panorama_diffuse.dds` (16x16 cube R16G16B16A16_FLOAT), `panorama_arctic_noon.dds` (sky/daytimes, 256 cube R32G32B32A32_FLOAT), `skybox_earth2048_01.dds` (BC3 cube 2048, 12 mips), `prefiltered_environment_brdf.dds` (R16G16_FLOAT 256, 9 mips), `coast_waves.dds` (A8_UNORM 256), `areas.dds` (R8G8_UNORM 32x128), `perlin_noise.dds` (64x64 R16G16B16A16_FLOAT 7 mips), `blue_noise_32_0.dds` (L8 32x32), `rainsplash.dds` (B8G8R8A8 64x64) — [MEASURED] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/DDS-READER.md:229-249,258-473
- NOTE: `coast_waves.dds` ships (A8_UNORM) although SEQUENCE-FIRST says no shipped shader names it — [MEASURED / LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/DDS-READER.md:243; process/SEQUENCE-FIRST.md:106-107
- Engine's own DDS loader / format mapping not traced in this doc (viewer census only) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/DDS-READER.md:9-11


### From batch-32
#### Material texture slots (cfg/prp)
- FUN_141cd5d10 parses a material, branches on param_2[1]: mode 0 pairs via FUN_141cd6000: DIFFUSE_ENABLED (0x1451eac70)+cModelDiffTex (0x1451ea598) -> slot +0x00; NORMAL_ENABLED (0x1451ec8f0)+cModelNormalTex (0x1451ec8e0) -> +0x20; METALLIC_TEX_ENABLED (0x1451ec918)+cModelMetallicTex (0x1451ec900) -> +0x40; mode 1: DIFFUSE_ENABLED + cPropDiffuseTex (0x1451ec948) -> +0x00 — [PROVEN (decompilation, old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:58
- Pair load sites: DIFFUSE_ENABLED/cPropDiffuseTex 0x141cd5d4a/0x141cd5d5b call 0x141cd5d7b; DIFFUSE_ENABLED/cModelDiffTex 0x141cd5eb7/0x141cd5ec8 call 0x141cd5ee8; NORMAL 0x141cd5f17/0x141cd5f28 call 0x141cd5f48; METALLIC 0x141cd5f78/0x141cd5f89 call 0x141cd5fa9 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:111
- FUN_141cd6000 looks flag up via FUN_141ecca20, returns empty name when absent or bool at +0x20 is 0; only caller FUN_141cd9050 (material lookup by owner index, log "Unexpected material index {} in '{}'") — consumer/render rule UNPROVEN — [PROVEN gate / UNKNOWN consumer] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:114
- Contradiction: 3,948 shipped .prp materials name cPropDiffuseTex with no DIFFUSE_ENABLED (flag present in only 10 .prp); treating gate as render rule would strip diffuse from drawn props; loader records DisabledByFlag (9,915 refs all islands) and still follows texture — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/ENGINE-REFERENCE-FIELDS-2026-11-24.md:116
#### imageinfos.dat (rdsdk::CImageInfos)
- data/config/engine/imageinfos/imageinfos.dat 305,856 B = 9,558 records x 32 B, no header; decoder tools/imageinfos.py — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/FORMAT-INVENTORY.md:134
- Record: +0x00 u64 key (9,558 unique) ; +0x08 u32 unknown (1,441 distinct); +0x0C u32 0x00404001 constant; +0x10 u32 DXGI format only 28 (R8G8B8A8_UNORM) or 88 (B8G8R8A8_UNORM); +0x14 u32 0; +0x18 u32 byte size (w*h*4 products; 9,533/9,558 divisible by 4); +0x1C same as +0x18 — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/FORMAT-INVENTORY.md:137
- Owner rdsdk::CImageInfos: ctor FUN_141fccff0, GetInfo at 0x141fcdc60; source D:\Projects\Anno7\Source\Components\RDSdk\Utility\ImageInfos.cpp — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/FORMAT-INVENTORY.md:160
- Key hash is FNV-1a 64 (basis 0xcbf29ce484222325, prime 0x100000001b3) in 0x141fcdc60; map open addressing: buckets +0x10, capacity +0x18, count +0x20; second table +0x50/+0x68 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/FORMAT-INVENTORY.md:164
- Record = 8-byte FNV-1a-64 key + 24-byte payload; GetInfo default record on miss: +0x08=0x40012; +0x0C flags (x&0xc0404001)|0x404001; +0x10 low byte 0x1c (28); +0x14 &=0xf0000000; +0x18,+0x1C (x&0xf0000004)|4 (size with flag mask 0xf0000004) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/FORMAT-INVENTORY.md:177
- Key derivation: FUN_14004ecc0 = std::string copy, FUN_14007af20 = UTF-8 length pass; wrapper FUN_14421f370 only caller FUN_14274e1d0 builds UTF-16 name and WideCharToMultiByte(65001) at 0x5e51272 (sic) before hashing; wide string filled by FUN_141177b00(obj+8,...) from object field obj+0x40 via FUN_1400883d0/FUN_140088a30/FUN_140088700; literal L"/_gamedata/" used to split (FUN_14004e610 find/erase) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/FORMAT-INVENTORY.md:197,219
- Contradiction: first pass said derived by two helper transforms; second pass says verbatim copy, no transformation — record both — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/FORMAT-INVENTORY.md:173,197
- NOT FOUND: key strings unresolved; FNV-1a/FNV-1 over .dds paths in 8 spellings (160,374), UI subset (37,354), _gamedata subset (70,972) and /_gamedata/ substrings = 0 hits; meaning of +0x08 and the 9,558-of-160,374 subset filter unknown — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/FORMAT-INVENTORY.md:150,208

#### DDS writer and DDS reader (READER-CONTAINER-AND-TINT)
- rdsdk__WriteBC1ImageToDDS 0x141fccaf0: "DDS " (0x141fcce2b), dwSize 0x7c, dwFlags 0x83007, height hBlocks*4, width wBlocks*4, pitch max(1,..)*8 (row pitch, 1024), depth 0, mipcount = param_3 (0x141fccb0b), ddspf size 0x20 flags 4 FourCC "DXT1", dwCaps 0x04001000 (non-standard 0x04000000 bit), writes 0x80 bytes; descriptor 0x28 B (+0x00 wBlocks, +0x04 hBlocks, +0x08 size/8, +0x10 data) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:472
- 741 tint .dds: 1 distinct header, each 131,200 B (BC1 512x512 1 mip, no DX10) — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:530
- DDS parser FUN_141db9090: zero direct callers; slot +0x70 of vtable 0x1451fa970 (0x1451fa9e0), last calls slot +0x80 (0x1451fa9f0 -> 0x141db9af0); data refs 0x1451f2098, 0x1451f4468, 0x1451fa9e0, 0x159b39aec; size < 0x80 -> return 1 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:534
- FourCC enums: DXT1 0x21, DXT3 0x23, DXT5 0x25, BC4U 0x27, BC5U 0x28, DX10 sub-switch; uncompressed: flags 0x41 32bpp -> 6, 0x40 32 -> 5, 0x40 24 -> 0xd, any 8 -> 0xb — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:552
- DX10 dxgiFormat -> enum: 0x47->0x21, 0x48->0x22, 0x4a->0x23, 0x4b->0x24, 0x4d->0x25, 0x4e->0x26, 0x50->0x27, 0x53->0x28, 0x5f->0x29, 0x60->0x2a, 0x62->0x2b, 0x63->0x2c, 0x02->0x1d, 0x03->0x1e, 0x06->0x19, 0x07->0x1a, 0x0a->0x1b, 0x0c->0x1c, 0x10->0x17, 0x11->0x18, 0x14->0x03, 0x18->0x1f, 0x1a->0x20, 0x1c->0x06, 0x1d->0x08, 0x22->0x16, 0x28->0x04, 0x29->0x14, 0x2a->0x15, 0x2d->0x02, 0x2e->0x0f, 0x31->0x0c, 0x36->0x12, 0x37->0x01, 0x38->0x11, 0x39->0x13, 0x3d->0x0b, 0x41->0x0a, 0x55->0x0e, 0x57->0x09, 0x58->0x0d or 0x05 if bitcount 0x20, else 0 rejected (DXGI names INFERRED except anchored) — [PROVEN values] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:573
- Texture kind table 0x1451ec120: DX10 resourceDimension 2 -> 0/1, 3 -> 2/3, 4 -> 4, miscFlag&4 -> 5, arraySize>1 array variant; non-DX10 default 2, dwCaps2&0x200000 -> 4, &0x200 -> 5 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:622
- Parser output: +0x00 pixel ptr (buf+0x80 or +0x94 DX10); +0x08 remaining bytes; +0x0C table[kind]; +0x10 2 (DDS source tag); +0x14 format enum; +0x18 width lo16 / height hi16; +0x1C/+0x20 mip/depth; +0x24 low 10 bits mip count rest from loader+0x98; +0x28 loader+0x9c; then virtual +0x80; no mip validation — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:628
- 0x141ebca50 texture-manager entry (callees include VFS_Exists, 0x141ec11f0, 0x141e37a40); hop 0x141ebca50 -> 0x141db9090 NOT traced (INFERRED); D3D12 resource by rd3d::CCommandContext12::CreateTexture 0x141d3f8c0 via (*(DAT_1462bc600+0x1f8))+0xd8 — [INFERRED link / LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:652,715
- Second DDS readers in RDSdk\PictureLoader\ImageFunctions.cpp: 0x141fcdc60 / 0x141fcd480 (contain "DDS ","DXT1","DXT5","DX10") UNVERIFIED; contradiction: FORMAT-INVENTORY names 0x141fcdc60 as rdsdk::CImageInfos::GetInfo (FNV hash), here labelled DDS reader — record both — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:733; FORMAT-INVENTORY.md:160
- Shipped .dds fourCC population (packages sample 3,942): DX10 2,255 (all dxgi 98), DXT1 1,310, BC4U 367, DXT5 5, uncompressed 5 — [PROVEN (game data sample)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:756

#### DDS loader functions (READER-DDS)
- 0x141db9090 DDS header parser (2375 B, slot +0x70 of vtable 0x1451fa970), ends calling slot +0x80 0x141db9af0 ValidateDesc (rejects format 0, w/h 0, block format dims not multiple of block); 0x141db9cf0 copies descriptor into texture object +0x80/+0xa0 and flag byte +0xcc bits 2,1; 0x141d68220 applies descriptor, creates, uploads, then 0x141d69150; subresources = (mip & 0x3ff) * (array or depth); 0x141d67d10 CreateResource; 0x141d3f8c0 rd3d::CCommandContext12::CreateTexture (CommandContext12.cpp line 0xd87); 0x141d69150 rd3d::CTexture12::CreateViews (Texture12.cpp line 0x397); 0x141fa3650 rdsdk generic picture loader for non-"DDS " streams — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:18
- Tables: 0x1451f5920 engine format -> DXGI (0x2d dwords; read in 0x141d67d10, pure relabel; inverse of switch for all 41 values, 88 shared by 0x05 and 0x0d); 0x1451f4040 texture type -> D3D12_RESOURCE_DIMENSION [2,2,3,3,4,3] for types 0..5 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:31,164
- DX10 switch: 0x141db93c8 loads dxgiFormat, ADD -2 / CMP 0x61 bounds 2..99, byte table 0x141db9a80 (0x141db93de), dword offsets 0x141db99d8 (0x141db93e6), jump 0x141db93f0; default 0x141db9642 stores 0 (dropped) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:38
- Header fields read: magic 0x141db90f7 (JNZ 0x141db96ad -> picture loader); len >= 0x80 0x141db9179; dwHeight 0x141db92c9; dwWidth 0x141db92d1; dwDepth 0x141db92e3 max(1,.); dwMipMapCount 0x141db92f7..0x141db9306 max(1,.) & 0x3ff (0x141db9314); ddspf.dwFlags 0x141db9365 TEST 4; dwFourCC 0x141db9398 etc.; dwRGBBitCount 0x141db95fe; dwCaps2 0x141db927c/0x141db928a; DX10 dxgiFormat 0x80 (0x141db93c8), resourceDimension 0x84 (0x141db9221..0x141db923e), miscFlag 0x88 (0x141db926b), arraySize 0x8C (0x141db922e) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:46
- Never read: dwSize, dwFlags (no DDSD_DEPTH/MIPMAPCOUNT tests), dwPitchOrLinearSize, ddspf.dwSize, channel masks, dwCaps/3/4, DX10 miscFlags2 (stored 0x141db920b, unread -> no alpha-mode/premultiply) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:72
- FourCC cases: DXT1 0x21 (0x141db953e), DXT3 0x23 (0x141db93bb), DXT5 0x25 (0x141db95c0), BC4U 0x27 (0x141db95f4), BC5U 0x28 (0x141db95ea), numeric 0x71 (D3DFMT_A16B16G16R16F) -> 0x1b (0x141db95b3), numeric 0x74 (A32B32G32R32F) -> 0x1d (0x141db95a6), DX10 -> switch; DXT2/DXT4 refused — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:97
- Non-FourCC: flags==0x41 & 32bpp -> 0x06 (DXGI 28) 0x141db9601..0x141db960b; 0x40 & 32 -> 0x05 (88); 0x40 & 24 -> 0x0d (88); any & 8 -> 0x0b (61); masks ignored — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:118
- DX10 accepted (DXGI -> engine, case): 2->0x1d 0x141db95a6; 3->0x1e 0x141db9517; 6->0x19 0x141db94f0; 7->0x1a 0x141db94fd; 10->0x1b 0x141db95b3; 12->0x1c 0x141db950a; 16->0x17 0x141db94d6; 17->0x18 0x141db94e3; 20->0x03 0x141db940c; 24->0x1f 0x141db9524; 26->0x20 0x141db9531; 28->0x06 0x141db960b; 29->0x08 0x141db943a; 34->0x16 0x141db94c9; 40->0x04 0x141db941a; 41->0x14 0x141db94af; 42->0x15 0x141db94bc; 45->0x02 0x141db93ff; 46->0x0f 0x141db947b; 49->0x0c 0x141db9461; 54->0x12 0x141db9495; 55->0x01 0x141db93f2; 56->0x11 0x141db9488; 57->0x13 0x141db94a2; 61->0x0b 0x141db9638; 65->0x0a 0x141db9454; 71->0x21 0x141db953e; 72->0x22 0x141db954b; 74->0x23 0x141db93bb; 75->0x24 0x141db9558; 77->0x25 0x141db95c0; 78->0x26 0x141db9565; 80->0x27 0x141db95f4; 83->0x28 0x141db95ea; 85->0x0e 0x141db946e; 87->0x09 0x141db9447; 88->0x05/0x0d 0x141db9424; 95->0x29 0x141db9572; 96->0x2a 0x141db957f; 98->0x2b 0x141db958c; 99->0x2c 0x141db9599 (names from dxgiformat.h INFERRED); 62 R8_UINT at engine 0x10 in table — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:131
- Contradiction: READER-CONTAINER-AND-TINT DX10 table maps 0x14->0x03, 0x18->0x1f... (agrees) but labels several (e.g. 0x22 unlabeled, 0x41 unlabeled, 0x31 "2x8-bit uint", 0x37 "16-bit unorm" for D16) differently; READER-DDS (jump-table derived) wins per its own note — [record both] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-CONTAINER-AND-TINT.md:573; READER-DDS.md:131
- sRGB decided only by DXGI format in header (29/72/75/78/99 -> 0x08/0x22/0x24/0x26/0x2c); legacy fourCC always linear; corpus BC7: 87,594 linear, 2 SRGB — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:195
- Mip/array/depth/cube rules: array 0 -> 1 or 6 for cube (0x141db9324..0x141db9338); DX10 type from resourceDimension 2/3/4 + arraySize>1, miscFlag&4 cube (0x141db9221..0x141db926b); legacy 2D unless caps2 0x200000 volume / 0x200 cube (0x141db9279..0x141db9295); CreateResource 0x141d67d10: cube needs arraySize 6 and square; types 1/3 need >= 2 slices, 0/2/4 exactly 1; payload header+0x80 (+0x14 DX10) (0x141db91d7, 0x141db91e2, 0x141db920e, 0x141db9216) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:221
- Mip-chain size computation 0x141dba550 called at 0x141db967d when (flag bit) && (obj+0xcc & 5)==1: dxgi = 0x1451f5920[fmt], per-format tables 0x1451f2910 (width/block term) and 0x1451f2b20 (height/block term) — [PROVEN (old doc, decompile)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:240
- Contradiction: 0x1451ec120 is an identity table 0..6 (READER-DDS) vs "texture kind table" lookup with meaning (READER-CONTAINER-AND-TINT) — [record both; DDS doc says identity] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:264; READER-CONTAINER-AND-TINT.md:622
- No swizzle and no premultiply in loader; descriptor written back at 0x141db9646..0x141db965b — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:271
- Corpus (file.db v3, 442,067 files, 38 archives): 160,374 .dds 39,222,297,477 B 0 unreadable; BC7_UNORM 87,594; DXT1 72,220; BC4U 423; DXT5 76; R8G8B8A8 uncompressed 22; D3DFMT 113 cube 10; L8 6; D3DFMT 116 cube 6; B8G8R8A8 3; DXT5 cube 3; BC7_SRGB 2; R8G8 2; A8 2; BC6H_SF16 2; R16G16_FLOAT 1; DX10 R8G8B8A8 1; D3DFMT 113 1; all 17 variants accepted — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:289
- Volumes: rainsplash2_bump.dds 256x256x16 DXT5, noise_3d.dds 64^3 L8 7 mips, waves_small_xz.dds / waves_small_y.dds 512x512x48 BC6H_SF16; arrays damage_interior_diff_0/1/2.dds (x2); 19 shipped cubes all legacy (caps2) — [PROVEN (game data)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:367
- Engine samples 3 B8G8R8A8-mask files (e.g. data/graphics/effects/environment/rainsplash.dds) as R8G8B8A8 (red/blue exchanged) and 2 A8-mask files (e.g. coast_waves.dds) as R8 — viewer left divergent — [PROVEN rule / UNKNOWN shader use] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:400
- Viewer pixel metric 645,026/921,600 vs recorded 902,025 (framing difference) — [SUSPECT (capture)] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:462
- Open: sRGB double conversion with GammaToLinear; A8 .a vs .r; ValidateDesc block-size derivation (starts 32 halving via flags +0x38..+0x3c and DAT_1462bc750+0x48); miscFlags2; non-DDS path 0x141fa3650; partial cubes — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/readers/READER-DDS.md:480


### From batch-33
#### EFormat enum (runtime registrar) (AGENT-CODEC.md)
- FUN_141eeb3a0 (0x141eeb3a0..0x141eebc0f) registers RF_* names -> ids via FUN_14004f950 + FUN_141f09c00 slot lookup; returns 0x2d (45) on failure (LAB_141eebb8a) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:18
- Ids: 1 RF_D16, 2 RF_D24S8, 3 RF_D32FS8, 4 RF_D32F, 5 RF_R8G8B8X8, 6 RF_R8G8B8A8, 7 RF_R8G8B8A8_SNORM, 8 RF_R8G8B8A8_SRGB, 9 RF_B8G8R8A8, 10 RF_A8, 11 RF_R8, 12 RF_R8G8, 13 RF_R8G8B8, 14 RF_R5G6B5, 15 RF_R24X8, 16 RF_R8_UINT, 17 RF_R16, 18 RF_R16F, 19 RF_R16_UINT, 20 RF_R32F, 21 RF_R32_UINT, 22 RF_R16G16F, 23 RF_R32G32F, 24 RF_R32G32_UINT, 25 RF_R32G32B32F, 26 RF_R32G32B32_UINT, 27 RF_R16G16B16A16F, 28 RF_R16G16B16A16_UINT, 29 RF_R32G32B32A32F, 30 RF_R32G32B32A32_UINT, 31 RF_R10G10B10A2, 32 RF_R11G11B10F, 33 RF_BC1, 34 RF_BC1_SRGB, 35 RF_BC2, 36 RF_BC2_SRGB, 37 RF_BC3, 38 RF_BC3_SRGB, 39 RF_BC4, 40 RF_BC5, 41 RF_BC6H_UNSIGNED, 42 RF_BC6H_SIGNED, 43 RF_BC7, 44 RF_BC7_SRGB, 45 invalid — [PROVEN (decompile)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:28
- Name table 0x145f04a70: 46 char* entries ([0] UNKNOWN ... [43] BC7 0x1451e9344, [44] BC7_SRGB 0x1451e9018, [45] NULL) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:53
- EFormat->DXGI table 0x1451f5920 u32[45]: 0->0, 1->55, 2->45, 3->20, 4->40, 5->88, 6->28, 7->31, 8->29, 9->87, 10->65, 11->61, 12->49, 13->88, 14->85, 15->46, 16->62, 17->56, 18->54, 19->57, 20->41, 21->42, 22->34, 23->16, 24->17, 25->6, 26->7, 27->10, 28->12, 29->2, 30->3, 31->24, 32->26, 33->71, 34->72, 35->74, 36->75, 37->77, 38->78, 39->80, 40->83, 41->95, 42->96, 43->98, 44->99; followed by three zero dwords (0x1451f59d4..df); next table at 0x1451f59e0 (0x2f,0x16) — [PROVEN (hex read of exe; read at runtime, not typed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:66
- FUN_141d4d2a0 validates device format support using same index for 0x1451f5920 and 0x145f04a70; READ xrefs 0x141d4d42d, 0x141d4d858; DAT_1462bc1a8 bypass — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:100
- FUN_141db9090 switch DXGI->EFormat agrees: 98->43, 99->44, 95->41, 96->42, 83/'BC5U' 0x55354342->40, 80/'BC4U' 0x55344342->39, 71/'DXT1' 0x31545844->33, 72->34, 74/'DXT3' 0x33545844->35, 75->36, 77/'DXT5' 0x35545844->37, 78->38 (0x141db94xx..95xx) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:113
#### DDS upload path (verbatim) (AGENT-CODEC.md)
- FUN_141db9090 parses 128-byte DDS header + optional 20-byte DXT10; descriptor +0x00 payload ptr (buffer+0x80 or +0x94), +0x08 size (fileSize-0x80/-0x94), +0x0c texture type, +0x14 EFormat, +0x18 width|height<<16; 0x141db968b CALL [vtbl+0x80] — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:137
- CTexture12 vtbl 0x1451f2028 slot +0x80 (0x1451f20a8) = FUN_141d67d10 CCommandContext12::CreateTexture (only ref): dxgi = DAT_1451f5920[format] at 0x141d67e6a; dim = DAT_1451f4040[type] = {2,2,3,3,4}; CALL FUN_141d3f8c0; 0x141d6812d CALL FUN_141d3fbf0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:144
- FUN_141d3f8c0 builds D3D12_RESOURCE_DESC (+0 Dimension, +8 Alignment, +0x10 Width, +0x18 Height, +0x1c DepthOrArraySize, +0x1e MipLevels, +0x20 Format, +0x24 SampleDesc, +0x28 Layout, +0x2c Flags; 0x141d3f8f5..0x141d3f9f7); 0x141d3fa4c CALL [device+0xd8] CreateCommittedResource, heap props 0x1451f4160 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:150
- FUN_141d3fbf0 sizing: blockDim = DAT_1451f2910[dxgi] (0x141d3fc86; 1 or 4), bpp = DAT_1451f2b20[dxgi] (0x141d3fc8f); rowBytes = ceil(w/blockDim)*((blockDim*bpp*blockDim)>>3); sliceBytes = ceil(h/blockDim)*rowBytes; [98]=4/8 for BC7; tables also used by FUN_141dba550 (0x141dba5aa, 0x141dba5b3) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:156
- Contradiction: doc cites bpp read at "0x141d3f8f" (truncated) in chain and 0x141d3fc8f in text — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:158,175
- FUN_141d3dde0 staging: 0x141d3def2 CALL [device+0x130] GetCopyableFootprints; 0x141d3df4a FUN_141d60500 upload-ring allocator; 0x141d3e011 memcpy FUN_1443d82b0 per row (pitch = pRowSizeInBytes); 0x141d3e1b1 CALL [cmdlist+0x80] CopyTextureRegion; buffer path 0x141d3e0fe [resource+0x78] WriteToSubresource — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:162
- No CPU decode in path; BC7 decoded by GPU natively — [PROVEN (path) / absence of any CPU codec not formally proven] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:181,312
- Desc fields +0x1c/+0x20/+0x24/+0x28 bit meanings (from DDS mip/depth and CTexture12 this+0x98/+0x9c at 0x141db96xx) — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:326
- Whether EFormat 45 ever stored as real format; material system sRGB override at bind time — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:329
- Runtime check that DDS payload == sum of subresource sizes — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:324
- Resource desc +0x20 set at 0x141d3f905 before CreateCommittedResource 0x141d3fa4c — PROVEN — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:296
#### codec search (AGENT-CODEC.md)
- Strings over 67,506 defined: no BC codec lib; RDSdk\PictureLoader\ImageFunctions.cpp 0x1452a5780, EXRLoader.cpp 0x1452a65a0; JobGetDataDecompressed::decompressData 0x144f66170; DetectUncompressible 0x1454a8220; CompressFile 0x145058538 — [PROVEN (scan)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:206
- 0x141fcd480 DDS/PNG header reader picks DXGI 0x41/0x58/0x1c by channel count; 0x141fa3710 CPU image decoder PNG 0x474e5089, PSB 0x38425053, 0x1312f76, refuses DDS (*puVar3 == 0x20534444 return 0) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:226
- 0x141fccaf0 rdsdk::WriteBC1ImageToDDS (assert 0x1452a5758) writes "DDS "+124 and DXT1 header, then each pre-compressed mip param_2[-2]<<3 bytes; 0x141fc9ea0 DDS writer with DX10 header (0x30315844); 0x141dd00d0 terrain page debug dump "%ls%d/%d%s%d%s" + ".dds" calls 0x141fccaf0; input source FUN_141dd1de0 — [PROVEN; input source UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:228,321
- DDS writer 0x141fccaf0 fixed header "DDS "+124 (0x7c20534444) and DXT1 fourcc qword 0x3154584400000004 — PROVEN — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/AGENT-CODEC.md:233


### From batch-35

#### Predefined RTT_* render targets
- No static 29-entry descriptor table; slots filled at runtime by ITextureManager::CreatePredefined 0x141ebe620 (virtual slot 0xb8 of both derived vtables: 0x1451f4d60, 0x1451f33b8) called from 10 init functions with literal index and stack descriptors — [PROVEN (old doc)] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:11-15, 74-102
- DAT_1462bc750 = ITextureManager* global (0 in file, writable .rdata 0x145e55000..0x1464d3fff), set at 0x141ebb482 in base ctor FUN_141ebaf30 ("CTextureManager" name at +0x10, "ITextureManager::m_pPredefinedCS" CS at +0x388, memset m_predefined +0x2a0 len 0xe8 = 29×8); base vtable 0x145207908 replaced by 0x1451f3300 (D3D11) / 0x1451f4ca8 (D3D12); base dtor 0x141ebb4f0 clears global; textures owned by vector +0x230/+0x238 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:19-57
- Creation: factory A 0x141d378e0 case 3 (0x540 bytes, D3D11 vt) / factory B 0x141d1d0b0 case 3 (0x4d0, D3D12 vt). Contradiction: RENDER-MAP manager table says id 3 0x4d0 vt 0x1451f4ca8 for both variants — [PROVEN (old doc)] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:59-70; RD3D-RENDER-MAP.md:652
- CreatePredefined: tex = vtbl[0xb0](); tex->Init(slices,extra) (vtbl[0x18]); push to +0x230 vector; if rttIndex < 0x1c lock +0x388, m_predefined[0x2a0+idx*8]=tex, notify *(DAT_1462bc728+200); slot 28 RTT_UNKNOWN can never be filled; RemovePredefined 0x141ebe730 scans 0..0x1c — [PROVEN (old doc)] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:78-99
- Reader CEffectFilePass12::SetupRenderTargetFormats 0x141d4c010 Type==1 branch 0x141d4c174..0x141d4c205 (MOV R15,[0x1462bc750]; MOV R14,[R15+0x388]); empty slot → return 0 (PSO build fails silently) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:24-27, 100-102
- CreatePredefined inlined at several sites as mgr[0x54+i]=tex under the same lock — [PROVEN (old doc)] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:104-106
- Per-slice descriptor: +0x00 std::string debug name; +0x20 width, +0x24 height (0 = backbuffer); +0x28 =1; +0x2c 1 (6 sky cube); +0x30 1 (3 sky cube); +0x34 kind 2 plain/5 cube/6 MSAA; +0x38 colour EFormat; +0x3c depth EFormat; +0x40 flags (0x50,0x51,0xd1,0x300,8); +0x44/+0x48 1.0f; +0x4c..+0x5c 4 dwords default from .rdata 0x14550f350 (backbuffer targets overwritten from DAT_1462bc5e0+0x24/+0x2c); +0x60 0; slices[8] NULL-terminated; MSAA kind = 6 when backbuffer MSAA query (*DAT_1462bc5e0 vtable+200) true — [PROVEN (old doc) layout; meanings of +0x28/+0x2c/+0x30/+0x40/+0x4c UNKNOWN] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:110-135, 245-247
- RTT_* name table char*[29] at 0x145f04be0 (ends 0x145f04cc8); debug names at sites are RT_* resource names, not RTT_* (compile-time enum) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:145-151
- Registration sites: 0 RTT_BACKBUFFER special (reads DAT_1462bc5e0+0x10/+0x14); 1 RTT_DEFAULT 0x141e86360 inline (RT_DEFAULT_DEPTH); 2 RTT_DEFAULT_WITHOUT_DEPTH 0x141e86360 (RT_DEFAULT); 3 RTT_NORMALS 0x141e86360 (RT_NORMALS); 4 RTT_SHADOW 0x141ea05d0 (RT_SHADOW_DEPTH); 5 RTT_REFLECTION 0x141ec3b70 (RT_REFLECTION_MAP_COLOR); 6 RTT_SSR 0x141e4b9e0 (SSR_MainColor/Gloss/Depth); 7 RTT_OVERDRAW none; 8 RTT_DEFAULT_DEPTH_COPY 0x141e86360; 9 RTT_POST_INTERMEDIATE 0x141e86360 (RT_INTERMEDIATE_0); 10 RTT_SSR_BLUR 0x141e4b9e0 (SSR_Blur0); 11 RTT_SKY_CUBEMAP 0x141eae440; 12/13 RTT_PHYSICAL_WAVES_COLOR_0/1 0x141ec4440 (RT_PHYSICAL_WAVES_0/1); 14 RTT_WATER_REFLECTION 0x141ec3b70; 15 RTT_WATER_PARTICLES 0x141ec3b70 (RT_WATER_PARTICLES_MAP_{0,1}_{0,1,2}); 16 RTT_FOAM_PARTICLES none; 17 RTT_TERRAIN_BAKE 0x141de8af0 (TerrainBakingDiff0/Height0/Gloss0/Normal0); 18 RTT_TERRAIN_GRIT_BAKE (Diff1/Height1/Gloss1); 19 RTT_TERRAIN_BAKE_COMPRESS (TerrainBakingCompress); 20 RTT_PROP_VISIBILITY_MAP_BLURRED 0x141e93760; 21/22 RTT_PROP_DENSITY_MAP(_BLURRED) 0x141e8ee40; 23 RTT_SCATTERING_VOLUMES 0x141d8a4d0 (RT_SCATTERING_VOLUME); 24 RTT_SCATTERING_VOLUMES_DEPTH (RT_DOWNSAMPLED_DEPTH); 25 RTT_UNDERWATER_BUILDER, 26 RTT_EQUIRECTANGULAR_COLOR, 27 RTT_GI_SAMPLE none; 28 RTT_UNKNOWN rejected (0x141d8a4d0 tries 0x1c) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:155-189
- Formats set in code (immediates — read at run time): RTT_DEFAULT colour 8 SRGB→29, HDR 27 R16G16B16A16F→10, depth 3 D32FS8→20, backbuffer size, kind 2/6; WITHOUT_DEPTH same colour no depth; NORMALS 32 R11G11B10F→26; SSR slice0 8→29, slice1 6→28, depth 3; DEPTH_COPY depth 3; POST_INTERMEDIATE 6→28 kind 6; SSR_BLUR 8→29; SKY_CUBEMAP 27→10 + depth 3, 64×64, kind 5; TERRAIN_BAKE s0 6→28, s1 11 R8→61, s2 12 R8G8→49, s3 6→28, 512×512; GRIT_BAKE s0-s2 same; BAKE_COMPRESS 28 R16G16B16A16_UINT→12, 128×128; PROP_VISIBILITY_BLURRED 6→28 caller size; SCATTERING_VOLUMES 27→10; SCATTERING_VOLUMES_DEPTH depth 3 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:193-226
- Formats NOT FOUND for RTT_SHADOW (copied from DAT_1462bc5e0, ambiguous), REFLECTION/WATER_REFLECTION/WATER_PARTICLES (CONCAT44 from other stack structs; only depth 3 sure), PHYSICAL_WAVES (template copy FUN_14004ecc0), PROP_DENSITY(_BLURRED) (template copy); no mip field in descriptor — [NOT FOUND] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:236-245
- RTT_OVERDRAW/FOAM_PARTICLES/UNDERWATER_BUILDER/EQUIRECTANGULAR_COLOR/GI_SAMPLE never registered: 17 direct CreatePredefined call sites none use them; no inlined store 0x2a8..0x2e0 to those slots; strings "RT_OVERDRAW","RT_FOAM","RT_EQUIRECTANGULAR","RT_GI_SAMPLE" absent; "RT_UNDERWATER" at 0x1451e9998 has no xref — [NOT PRESENT (old doc evidence)] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:244
- Contradiction: summary says "10 distinct engine init functions", NOT FOUND row says 17 direct call sites — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:13, 244
- DAT_1462bc5e0 = backbuffer description object (colour EFormat +0x10, depth +0x14, sizes +0x24/+0x2c) vs SESSION: DAT_1462bc5e0 = CDevice3D base singleton; DAT_1462bc600 = 0x330 device/swapchain config (SampleDesc +0x318/+0x31c) assigned in FUN_141d37730 vs SESSION: CDevice3D12 singleton — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RTT-DEFINITIONS.md:33-37; RD3D-SESSION.md:34-35
- RENDER-MAP RTT_* list (29 names) and statement that per-pass target name→index assignment is NOT FOUND — [NOT FOUND] — src: Old docs/.../RD3D-RENDER-MAP.md:707-724
- SetupRenderTargetFormats 0x141d4c010: 141d4c174 MOV R15,[0x1462bc750]; 141d4c185 MOV R14,[R15+0x388] — DAT_1462bc750 is a runtime-assigned 8-byte pointer (zero on disk) — PROVEN (as in source) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RTT-DEFINITIONS.md:26


### From batch-36
#### Classes (src T/RD3D-TEXTURES.md)
- rd3d::CStreamedTexture ctor 0x141dcecf0, vtable 0x1451fa388 (15 slots; base 0x1452a4d98 overwritten), size 0xe0 (dtor 0x141dcee20 frees 0xe0) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:19
- rd3d::CTextureManager base ctor 0x141ebaf30, vtables 0x1452068e0 (27 slots; slot 20 purecall 0x1443d7da0) + 0x145206860 (interface 16 slots), size 0x498, logs "CTextureManager", sets DAT_1462bc750 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:20,134-135
- rd3d::CTextureManager12 = CreateManager 0x141d378e0 case 3, size 0x540, vtables 0x1451f3300 (28 slots) + 0x1451f33e0 (ITextureManager at +0x8) + 0x1451f3460 (sub-object +0x498); DX11 variant CTextureManager11 0x141d1d0b0 (base ctor call at 0x141d1d14c); shipped install uses D3D12CreateDevice(adapter,0xC000) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:21,29-31
- rd3d::CTexture12 created by manager slot 20 0x141d5afa0 -> 0x141db8ea0, vtables 0x1451f2028 (26 slots) + 0x1451f2100 (+0x30) + 0x1451f2130 (+0xd8), size 0x198 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:22
- rd3d::CStagingTexturePool = CreateManager case 0, vtable 0x1451f34e0, size 0x5e0, singleton DAT_1462bc608 (mirrored DAT_1462bc820 command-context owner), dtor 0x141d55930 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:23-26
- DAT_1462d7748 = CRenderEngine* (frame counter +0x3e8, device +0x330); DAT_1462bc758 render-interface/thread (+0xd8 upload thread; +0xd0 used for sync load) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:25-27
- CONTRADICTION frame counter: CRenderEngine+0x3e8 here vs +0x3d0 in RD3D-SHADERMANAGER (both via DAT_1462d7748) — [LEAD (old doc, unconfirmed) / contradiction] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:26
- CStreamedTexture fields: +0x08 name string (cap +0x20); +0x28 list head (0x48 sentinel); +0x58 LOD scale 1.0; +0x5c LOD shift 0; +0x64 u16 1; +0x6c async enable; +0x88 int 7; +0x90 width blocks; +0x94 height blocks; +0xa0 CPU base data 8 B/block; +0xb8/+0xc0 page table 0x50 entries; +0xd0 GPU texture; +0xd8 next-request frame throttle — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:33-50
#### CStreamedTexture methods
- 0x141dcee60 dtor body; 0x141dce140 SessionTerrain::UpdateHeightTexture; 0x141dce6b0 SessionTerrain::CreateGroundTextures; 0x141dceec0 RebuildPages (0x90 page structs, pushes old textures into CTextureManager+0x480; name unresolved); 0x141dcf6f0 ReleaseAll; 0x141dcf890 GetBaseLevel; 0x141dcf910 OnStreamedData vtable[5] ("_CTT" check, calls 0x141dd11e0); 0x141dcfa00 OnPageReady vtable[6]; 0x141dcfa70 FindPage (level*0x50+0xb8; (w*y+x)*0x90); 0x141dcfae0 GetPageFlags; 0x141dcfb40 RequestPage; 0x141dcfe00 SelectLevel; 0x141dd00d0 BakeLevels (calls BuildMipChain 0x141dd1de0 and rdsdk::WriteBC1ImageToDDS 0x141fccaf0; name unresolved); 0x141dd06d0 page dtor; 0x141dd0700 LoadFromFileDB (key "Levels"); 0x141dd0dc0 UpdateBaseTextureData (StreamedTexture.cpp:0x310); 0x141dd11e0 ParseStream (FNV-1a 9-byte key); 0x141dd1b30 UploadMipLevels; 0x141dd1d50 BuildFileName; 0x141dd1de0 BuildMipChain (block dims w>>2, h>>18 of +0xac) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:54-80
- CONTRADICTION naming of the same addresses: RD3D-TERRAIN calls 0x141dcf910 CTerrainIsland::ChunkLoadCTT, 0x141dd1b30 CHeightPage::Materialize, 0x141dd00d0 ChunkSaveCTT, 0x141dd11e0 CHeightPage::DeserializeCTT, 0x141dcf6f0 ChunkLevels::~ChunkLevels, 0x141dd0700 SerializeTintOrGrit, 0x141dcfa70/0x141dcfae0 index helpers; RD3D-TEXTURES calls them CStreamedTexture::OnStreamedData/UploadMipLevels/BakeLevels/ParseStream/ReleaseAll/LoadFromFileDB/FindPage/GetPageFlags — [LEAD (old doc, unconfirmed) / contradiction] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:58-80
- UpdateBaseTextureData: bounds error log "Base texture data size ({}, {}) w/ offset ({}, {}) larger than expected!"; copies u64 blocks; creates desc type 2, format 0x21, extent (width*4)|(height<<18), mipsArray 0x10001, flags (flags&~0x3fe)|1, name L"IslandBaseTexture"; Lock/memcpy width*8 per row/Unlock — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:150-178
- CONTRADICTION IslandBaseTexture format 0x21: RD3D-TEXTURES = BC1 (BC1_UNORM_SRGB, 4w x 4h pixels, 1 mip); RD3D-TERRAIN = "two 32-bit channels" holding packed 5-bit material IDs — [LEAD (old doc, unconfirmed) / contradiction] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:180-181
- SelectLevel 0x141dcfe00: lodBits = (req+0x2c >> 22)&0xf; maxLevel = max(+0x4c,+0x48); pageSize +0x50; tile X = (flags&0x7ff)*k/scale, Y = (flags>>11&0x7ff)*k/scale with scale = +0x5c<<level, k = +0x50<<lodBits; outLodScale = levelBase/(scale*blocksPerRow)*blocksPerRow; fallback GetBaseLevel — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:183-205
- RequestPage 0x141dcfb40: if flags bit0 and page+0x38 null: sync: BuildFileName ".ctt", desc type 7, mips 0x10000, flags|=3 if not last level, CTextureManager::LoadTexture 0x141ebca50; async when +0xd8 <= DAT_1462d7748+0x3e8 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:207-224
- UploadMipLevels 0x141dd1b30: sync 0x141dd4a00 (DAT_1462bc758+0xd0) or async 0x141dd5580 priority 0x11; BuildMip 0x141dd3ae0; lodScale = (+0x5c << level&0x1f) * +0x58; BindSrc 0x141dd3e00, CopyToTexture 0x141dd4610 (uses +0x68 baseData), Commit 0x141dd43f0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:226-241
- UpdateHeightTexture 0x141dce140: desc type 2, format 0x11 R16_UNORM, extent (width*2)|(height<<17), mipsArray 0x10001, flags 5, L"SessionTerrain m_pHeightTexture", flags&=~2; texel = u16(clamp01((h - DAT_14550e2a8)*DAT_14550d480)*DAT_14550dfd0(~65535)+0.5); then notify(heightTex, 0x15, -1, 0) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:243-262
- CONTRADICTION session height texture: RD3D-TERRAIN says float texture via BuildHeightTexture/vector<float>; RD3D-TEXTURES says upload to R16_UNORM with bias/scale quantisation — [LEAD (old doc, unconfirmed) / contradiction] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:243-262
- CreateGroundTextures 0x141dce6b0: tint format 0x21 extent width*4|height<<18; grit 0x28 extent width*2|height<<17; slush 0x27 same; names L"SessionTerrain m_pTintTexture"/m_pGritMapTexture/m_pSlushMapTexture; clears bits 0,1 of flag byte +0xc — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:264-277
#### CTextureManager12 / CTexture12 vtables
- CTextureManager12 0x1451f3300: 0 0x141d5a8a0 dtor; 9 0x141d5ab00 PerFrameUpdate; 10 0x141d5ab60 RetireUploads (ring +0x520..+0x538, frame >= submit+2); 18 0x141d5ac20 alloc 0x50; 19 0x141d5ac70 DeleteResource; 20 0x141d5afa0 CreateTextureObject; 21 0x141d5b0a0 alloc 0x178; 22 0x141d5b0d0 alloc 0x58; 24 0x141d5b120 PurgeUnused; 26 0x141d5b2d0 ReleaseTexture (tex+0x30 into +0x518, then 0x141ec1670); ITextureManager 0x1451f33e0: [5] 0x141d5acf0 readback copy (guard < 0x12c00000), [6] 0x141d5ad50, [3] 0x141d5ac90 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:82-99
- CTexture12 0x1451f2028: 0 0x141d67c60 dtor; 3 0x141dba730; 5 0x141d68870 GetRTV (+0x148); 6 0x141d688a0 GetSRV (+0x160); 14 0x141db9090 LoadFromMemory/DDS; 15 0x141db9d60 Create; 16 0x141d67d10 CreateResource; 17 0x141d68220 CreateFromDesc (0x141d41620, 0x141d69640, 0x141d69150); 18 0x141d683b0 ReleaseStaging; 22 0x141d68450 Lock; 23 0x141d686e0 Unlock; 25 0x141d68be0 FillStreamedDesc (3 - CTextureManager+0x48); CreateViews 0x141d69150 (named, Texture12.cpp:0x397); ValidateDesc 0x141db9af0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:101-118
- Entry points: CTextureManager::CreateTexture 0x141ebdc40 (~60 call sites listed, incl. 0x141dce140, 0x141dce6b0, 0x141dd0dc0, 0x141dd5f60, 0x141dafaf0, 0x141dd4a00, 0x141dd56b0, 0x141dd5580 ...); LoadTexture 0x141ebca50 (2943 b); DestroyTexture 0x141ec12c0; ReturnToPool 0x141ec1670 (free list +0x400/+0x408, index tex+0x90); CCommandContext12::CreateTexture 0x141d3f8c0 (CommandContext12.cpp:0xd87, device vtable +0xd8); CTransientGPUDescriptorPool12::AllocateGPUDescriptors 0x141d5ce10; descriptor commit 0x141d5ae30 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:120-147
- DDS loader 0x141db9090: magic "DDS " 0x20534444, "DX10" 0x30315844; width dds+0x10, height +0xc, mips +0x1c; FourCC DXT1->0x21, DXT3->0x23, DXT5->0x25, BC4U->0x27, BC5U->0x28; raw fallback 32 bpp->6, 24->0xd, 8->0xb; raw pixels via rdsdk 0x141fa3650; no CPU BC decode — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:281-296
- Format tables: 0x1451f5920 u32[45] enum->DXGI; 0x1451ebe70 float[45] bytes/texel (ComputeTotalSizeBytes 0x141dba420); table: 0x00 0/0.0, 0x01 55/2, 0x02 45/4, 0x03 20/8, 0x04 40/4, 0x05 88/4, 0x06 28/4, 0x07 31/4, 0x08 29/4, 0x09 87/4, 0x0a 65/1, 0x0b 61/1, 0x0c 49/2, 0x0d 88/3, 0x0e 85/2, 0x0f 46/4, 0x10 62/1, 0x11 56/2, 0x12 54/2, 0x13 57/2, 0x14 41/4, 0x15 42/4, 0x16 34/4, 0x17 16/8, 0x18 17/8, 0x19 6/12, 0x1a 7/12, 0x1b 10/8, 0x1c 12/8, 0x1d 2/16, 0x1e 3/16, 0x1f 24/4, 0x20 26/4, 0x21 71/0.5, 0x22 72/0.5, 0x23 74/1, 0x24 75/1, 0x25 77/1, 0x26 78/1, 0x27 80/0.5, 0x28 83/1, 0x29 95/1, 0x2a 96/1, 0x2b 98/1, 0x2c 99/1; BC range 0x21..0x2c (ValidateDesc format-0x21 < 0xc) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:300-355
- CONTRADICTION format names: RD3D-TEXTURES labels DXGI values with wrong/shifted names (e.g. 0x21 "BC1_UNORM_SRGB" for DXGI 71 which is BC1_UNORM; 0x22 "BC2_TYPELESS" for 72; 0x27 "BC4_SNORM" for 80 (BC4_UNORM); 0x28 "BC5_SNORM" for 83 (BC5_UNORM); 0x05/0x0d "R10G10B10_XR_BIAS_A2" for 88 (B8G8R8X8_UNORM); 0x09 "B8G8R8X8" for 87 (B8G8R8A8)) whereas RD3D-SHADERS names follow the engine names (BC1, BC1_SRGB, BC4, BC5, R8G8B8X8, B8G8R8A8); table size u32[45] (TEXTURES) vs 46 names (TARGETS) vs 48 (SHADERS); the DXGI numbers agree across all three — [LEAD (old doc, unconfirmed) / contradiction] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:306-355
- RF_* registration FUN_141eeb3a0: BC1 0x21 .. BC6H_SF16 0x2a, BC7 0x2b, BC7_SRGB 0x2c, invalid 0x2d; table 0x1451f5920 [43]=0x62, [44]=0x63 followed by three zero dwords — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:366-371
- Terrain material diffuse m_*_diff_0..4.dds (m_beach_01 1024..64, m_gras_02, d_grass_03) shipped as DXGI 98 BC7_UNORM every mip; upload path 0x141d67e6a desc format, 0x141d3fa4c CreateCommittedResource, 0x141d3def2 copyable footprints, 0x141d3e011 memcpy rows, 0x141d3e1b1 CopyTextureRegion; no CPU/compute BC7 decoder; CPU image decoder 0x141fa3710 returns 0 for "DDS "; engine GPU compression only terrain_compress.fx (FUN_141dd4610 BC5 normals, 0x141dd3ae0/FUN_141dd3640 height codec) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:358-387
- DXGI->enum switch: 2->0x1d, 3->0x1e, 6->0x19, 7->0x1a, 10->0x1b, 0xc->0x1c, 0x10->0x17, 0x11->0x18, 0x14->3, 0x18->0x1f, 0x1a->0x20, 0x1c->6, 0x1d->8, 0x22->0x16, 0x28->4, 0x29->0x14, 0x2a->0x15, 0x2d->2, 0x2e->0xf, 0x31->0xc, 0x36->0x12, 0x37->1, 0x38->0x11, 0x39->0x13, 0x3d->0xb, 0x41->0xa, 0x47->0x21, 0x48->0x22, 0x4a->0x23, 0x4b->0x24, 0x4d->0x25, 0x4e->0x26, 0x50->0x27, 0x53->0x28, 0x55->0xe, 0x57->9, 0x58->0xd (0x05 if bitcount 0x20), 0x5f->0x29, 0x60->0x2a, 0x62->0x2b, 99->0x2c (41 DXGI values) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:389-396
- D3D12_RESOURCE_DIMENSION table 0x1451f4040 u32[6] {2,2,3,3,4,3} by type; types 0/2/4 1D/2D/3D arraySize 1; 1/3 arrays >=2; 5 cube (array 6, height=width); 6 invalid — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:398-410
- Public desc 0x20: +0x00 type, +0x04 usage, +0x08 format, +0x0c pixelW|(pixelH<<16), +0x10 mips|(array<<16), +0x14 flags, +0x18 flags2 (bit0 valid, bit1 sRGB-ish); internal desc: +0x0c type, +0x10 usage, +0x14 format, +0x18 u16 w, +0x1a h, +0x1c depth, +0x1e array, +0x20 flags (0xcfff00 no mip chain), +0x24 mips &0x3ff, +0x28 flags2, +0x30 out resource, +0x88, +0x8c creation flags; exact copy sequence in 0x141db9d60 NOT FOUND — [LEAD (old doc, unconfirmed) / NOT FOUND detail] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:412-421,566-567
- CONTRADICTION extent packing: TEXTURES §4.4 says extent = w | h<<16 pixels, but creation code writes width*4 | height<<18 and width*2 | height<<17 (consistent only if those encode h*4<<16 / h*2<<16) — note — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:412-421,164
- Further callers of texture-create 0x141ebdc40: 0x141e36930, 0x141d0b970, 0x141ece1b0, 0x141df0480 (x2), 0x141db88d0, 0x141c5cff0, 0x141c744d0 (x2), 0x141eba9f0, 0x141eba1f0, 0x141eba390, 0x141eba530, 0x141cb1dd0, 0x141d2f460, 0x141d6c000 (x2), 0x141e44a90, 0x141e739e0, 0x141ef8640 (x4), 0x141ebe2f0 — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:138-146 — CONFLICTING: batch-08 recheck labels the same call-site list PROVEN (ANNO1800-05-TEXTURES-DDS-PNG.md:670-676)
#### Streaming policy
- CStagingTexturePool::Init 0x141d69df0(quality): main staging (kind 1, align 0xac3, heap 2) tier0 0x19000000 400 MiB (0x141d69f15), tier1 0x12c00000 300 MiB (0x141d69f0c), tier2 0xa000000 160 MiB (0x141d69efa), tier3 0x2800000 40 MiB (0x141d69f03), tier5 160 MiB, default 0x6400000 100 MiB (0x141d69eca); readback (kind 2, align 0x400, heap 3) tier0 3*screenW*screenH*4 else 0x200000 (0x141d69e2d); small heaps 0x290-byte objects 4 MiB+2 MiB / 2 MiB; descriptor rings 0x10000, 0x10, 0x100; budget tracker 0x70 B vtable 0x1451f21b0 caps tier0 300000/30000, t1 300000, t2 330000, t3 360000/80000, t4 440000, t5 470000 KB (0x141d6a178..0x141d6a1a7) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:430-446
- UploadPendingTextures 0x141d5b340: limit = memInfo[0] - 0x1400000 (20 MiB, 0x141d5b3c1); ctx = *(device+0x330)+8, +0x50 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:448-457
- ComputeTotalSizeBytes 0x141dba420: total = (int)(pow(4,mips)*pixels*bpp+0.5) then += total/pow(4,i) for i 1..mips-1, * depth (DAT_14550dbec 4.0, DAT_14550d700 0.5); resident counter CTextureManager+0x150 decremented in PollAsyncLoads 0x141d5b7b0 by ComputeTotalSizeBytes(tex, 2 - mgr+0x48); mgr+0x48 streamed mip-count setting — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:459-468
- Cache: name map std::map at mgr+0x1e0 (head +0x1f0) key CTexture+0x60; refcount CTexture+0x8; registration vector +0x200/+0x208; LRU lists +0x438/+0x450/+0x468 (16-byte); pending release +0x480..+0x488; PurgeUnused unlinks from +0x4b8/+0x4d0/+0x4e8 (0x20) and +0x500 (0x28); deferred ring +0x520..+0x538 (2-frame); 0x141d5b580 moves +0x4e8/+0x468 into +0x500 stamped CStagingTexturePool+0x578, large alloc +0x4a0 -> pool free list +0xd0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:470-488
- Eviction: no size-driven LRU; release by refcount, page drop, 2-frame ring; PurgeUnused per frame only when CRenderEngine+0x388 == 0 and mgr+0x4b4 == 0; no MakeResident/Evict/Residency/StreamingQueue strings; no 8 MiB cap — [NOT FOUND per old doc] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:490-498,558-562
- Streamed flow: SelectLevel -> RequestPage -> BuildFileName ("%ls%d/%d%s%d%s", .dds|.ctt) -> LoadTexture -> OnStreamedData ("_CTT") -> ParseStream (FileDB FNV-1a-64 9-byte key) -> OnPageReady -> UploadMipLevels; PollAsyncLoads 0x141d5b7b0 -> CreateFromDesc 0x141d68220 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:500-512
- Lock 0x141d68450: mode at +0x180; staging +0x178 allocated FUN_141d60500(...,size,0x200) from ctx+0x50/+0x70/+0x58 (512-byte alignment); CopyTextureRegion 0x141d3e410; queue vtbl+0xa8 flush; Map 0x141d639a0 (*(staging+0x18)); Unlock 0x141d686e0: CopyTextureRegion 0x141d401a0 (mode1) / 0x141d3fde0 (mode2), Unmap 0x141d63b80, return staging 0x141d60780/0x141d67410, clear +0x178/+0x190; subresource = (mips&0x3ff)*arraySlice + mipSlice — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:516-532
- Mip generation: cMipGen* are effect params resolved by FUN_141db24b0 (cMipGenTextureSrc, cMipGenTextureDst, cMipGenTexArraySrc, cMipGenTexArrayDst, cbMipGenerator) and FUN_141de6020; no dispatch in texture TU; CreateViews one RTV/SRV per mip — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:534-551
- CStreamedTexture vtable slots other than [0],[5],[6] are _guard_check_icall 0x14004ee00 or stubs 0x14006b010/0x141fbefc0; normal-map/water texture creation sites NOT FOUND in texture TUs; per-format frequency over ~60 callers NOT FOUND — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-TEXTURES.md:555-568

### From batch-40
#### Texture manager functions
- ITextureManager m_pPredefinedCS log string -> 0x141ebaf30; CRenderManager m_TextureMapLock -> 0x142754c80; rd3d::CStreamedTexture::UpdateBaseTextureData 0x141dd0dc0; rd3d::CTexture12::CreateViews 0x141d69150; rdsdk::CImageInfos::GetInfo 0x141fcdc60; rdsdk::CEXRLoader::Load 0x141fda0e0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:1920-1921,1880-1881,3388,3394,3426-3427


### From batch-41
#### TMMU
- `CTextureManager` ctor `TextureManagerBaseCtor 0x141ebaf00`, vtable `0x1452068e0`, singleton `[0x1462bc750]`; TMMU = manager+0x50, enabled by bit 1 of `[0x1462d7748]+0xd0`; engine.ini DisableTMMU bool settings+0x35 clears it (0x1400e2eb2, 0x1400e2eb8; PROVEN 2026-12-27) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2510, :2523-2524
- `TMMU_ComputeBudget 0x141dec590`: mem = DXGI DedicatedVideoMemory (device+0xc0 desc; CDevice3D12 slot 0xe8 `0x141d45d70` copies +0x1d0 to out+0x18); hi = max((u32)(mem*0.3) (`0x141dec61a` 0.3 at `0x14550d950`), (3−settings+0x180)*512 MiB + 256 MiB (`0x141dec63c`, `0x141dec642 shl 0x1d`)); lo = hi*2/3 (`0x141dec65b`); [+0xf8]=hi, [+0xf0]=lo — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2526-2536
- C11: u32 truncation → 22,608 MiB card gives hi 2,686 MiB / lo 1,791 MiB (not 7.2/4.8 GB) — [SUSPECT (capture) value; truncation PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2535-2536, :2582, :3080
- `TextureManager_ResolvePath 0x141ec1750`: start at settings+0x180, step finer until `_N.dds` ships (one byte per level texture+0x38..+0x3c); `ResolveDowngradedPath 0x141ec1830` (flags +0xbc bit0 set, bit1 clear, level ≤1): load lower level first from 2 down, mark downgraded; `OnTextureQualityChanged 0x141ebc2b0` — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2538-2543
- `TMMU_Update 0x141dec6f0`: drain request queue → `TMMU_RequestUpgrade`; if used(+0xe0)>lo: downgrade (`0x141ebd840`) textures idle > +0x108 frames (last use +0xc0, frame `[0x1462d7748]+1000` in +0x10c), if > hi sort & downgrade to ≤hi; upgrades list 3→0 while ≤4 in flight and used+pending(+0x100)<hi — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2545-2551
- `TMMU_RequestUpgrade 0x141dece80`: accept if <5 in flight and used+pending+size(`0x141dba420(tex,2−level)`)≤hi; pending+=size; tex+0xcc|=4; queue load on `[0x1462da2d8]` (`0x141f78490`); else deferred — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2553-2556
- Idle threshold +0x108 = 0x96 (150 frames) `0x141ebb0d6`; ctor zeroes +0xe0/+0xf0/+0xf8/+0x100 at `0x141ebb0e1..fd` — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2562
- Texture ctor `0x141db8f8a..0x141db8f95`: +0xbc bit0 set, bits1-3 cleared; +0x94 low byte 0 (`0x141db8ee4`,`0x141db8f29`); +0xb4 0 (`0x141db8f70`); register step `0x141dbaa80..0x141dbab20`: list = TMMU+((+0x94)+2)*16 full / +6 downgraded, insert `0x141ceeaa0`, used += `0x141dba310`, peak +0xe8; full lists TMMU+0x20..+0x50, downgraded +0x60..+0x90 — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2563-2568
- Open O10: setter of +0xbc bit1 NOT FOUND; sort key `0x141ceeaa0`, downgrade body `0x141ebd840`, size fn `0x141dba420` not decompiled — [UNKNOWN] — src: Old docs/anno1800/engine/PERFORMANCE.md:2572-2573, :3100
- TMMU report `FUN_141eb52b0` ("TMMU INFOS" `0x141eb53e0`), labels `0x14520c8b0/c8e0/c938/c980`; stats+0x36518 (u64), +0x36538 (u32), +0x36520 (count, Deferred Upgrade Requests), `[0x1462da2d8]+0xa0`; cleared per frame in `FUN_141dc48e0` (`0x141dc494d`); producer of +0x36520 UNKNOWN (O11) — [PROVEN (old doc) / producer UNKNOWN] — src: Old docs/anno1800/engine/PERFORMANCE.md:2512-2519
- Texture table writer `FUN_141ebfbf0` column "Downgraded" (`0x141ec02d4`) beside MipMap Levels/Depth/BitDepth — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2513
- DXGI_QUERY_VIDEO_MEMORY_INFO on device `[0x1462bc600]`: local +0x268 Budget/+0x270 Usage/+0x278/+0x280, non-local +0x288..+0x2a0 (`CDevice3D12_BuildInfoString` `0x141d454df`; report `FUN_141eb4790`; out-ptr `lea r9,[rbx+0x268]` at `0x141d4544b`/`0x141d46598`); consumer UNKNOWN (O11) — [PROVEN (old doc) layout] — src: Old docs/anno1800/engine/PERFORMANCE.md:2591-2596
- texture_streaming.c: `0x141ec1fa0` logs `Common\Manager\UndiscoveredManager.cpp` (`0x14520d380`); `0x141ec29b0`, `0x141ec3510`, `0x141ec3b70`, `0x141ed7cf0`, `0x141edc370` (7,448 B) roles UNKNOWN — [UNKNOWN] — src: Old docs/anno1800/engine/PERFORMANCE.md:1566-1573
- Texture-object layer `0x141ec0000..0x141ee0000` is not the TMMU; TMMU code below (gap G2) — [PROVEN (old doc)] — src: Old docs/anno1800/engine/PERFORMANCE.md:727-729, :1716
- One texture per terrain material (not an array); shipped material maps mix sizes (BC7 1024² vs 512² etc.) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/PERFORMANCE.md:2620-2628

## Player-logo lookup in the atlas (E29, 2026-12-26)

Read from the shipped 1800 `data/shaders/include/functions_logoatlas.fxh` (1,197
bytes), `include/model_base.fxh` (14,268 bytes) and `include/model_common.fxh`
(21,379 bytes), all from `shaders.rda`/`data1.rda` as archived with the
installed game.

- `GetAtlasIndex(modelConstant)` in `model_base.fxh:189-192` returns
  **`(modelConstant.y >> 8) & 0xff`**. That is the logo index; it is not a
  coordinate. `model_common.fxh:258-259` writes it to `output.AtlasIndex`.
- The pixel shader `model_common.fxh:319` samples
  `SAMPLETEXTURE2DARRAY_UPSCALED(cTextureAtlasTex, cAnisoClampSampler,
  input.TexCoord.xy, input.AtlasIndex)`. So `cTextureAtlasTex` is bound as a
  **texture-array**, and the index from `modelConstant.y` is the **array slice**;
  the UV inside that slice is the mesh's ordinary TexCoord. The texture
  manager's `TextureManager TextureAtlas` is that array (`sub_141ebf8c0`
  creates it with `key+5` slices and copies each queued source into slice
  `key`; see section 3 above).
- For a flat 8x8 256-pixel-cell sheet, `functions_logoatlas.fxh` gives the
  companion mapping: `row = atlasIndex / 8`, `col = atlasIndex % 8`,
  `x1 = col * 0.125`, `y1 = row * 0.125`, and
  `x = lerp(x1, x1+0.125, texCoord.x)`,
  `y = lerp(y1, y1+0.125, texCoord.y)`. The model path uses the array
  slice form above, not this sub-rectangle helper.
- With `TEXTURE_ATLAS_ENABLED`, `psBaseDiffuse` multiplies the diffuse sample by
  the atlas sample (`model_common.fxh:319-327`) and line 555 changes the whole
  mesh's object colour to the instance dye colour. The ordinary `GetDyeColor`
  path is replaced there.

Checked by Claude in the shipped files, 2026-12-26: all 8 panels (the airships) have DIFFUSE_ENABLED 0, so their diffuse is the
plain half grey (`model_common.fxh:358-367`) times the logo, and the colour of the owner takes the place of that of the object.
Viewer: `rust/files/src/logo_1800.rs`, `Material::show_logo`; seen on airships.cfg (the emblem in the owner's blue instead of a
plain blue square) and in its GLB. A panel with a picture of its own is told as missing; no file has one.
Cloths with LOGO_ATLAS_ENABLED (104 materials in 38 files, 4 of them with INVERSE_LOGO_COLORING), PROVEN in `cloth.fx` 516-521 and 591-611:
the alpha of the logo, or what is left of it with INVERSE, says how much the colour of the owner takes the place of the object's; then the
dye mask does the same. The places are the second TEXCOORD of the mesh, x turned round on the back, clamped at the edge. The number is
`clothConstant.y & 0xff`. PROVEN: 0x14106ce50 sends the number with the name "player_logo" (message 0x69, 0x14106cfbd to
0x14106d006), and 97 of the 104 stand in parts of that name. The other 7 (`frigate_LOD0`, `Material #185`) get no number from it; the viewer
gives them the same logo, INFERRED: the first number is that of the only logo there is. UNKNOWN: the instruction that packs the
number into cClothConstant (not in 0x141d85000 to 0x141d8b000). Viewer: `Logo` in `rust/files/src/material.rs`, `u_logo` in `scene.frag`. In the GLB only named (`ownerLogo`).
