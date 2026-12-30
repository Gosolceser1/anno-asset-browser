# Whole-game data scan (2026-12-09)

Every CFG / PRP / IFO / FC in both games, scanned instead of sampled.
Scripts: scratchpad `scan/refscan.py` (references through `GameArchive.pick_ref`),
`scan/missdeep.py` (why a reference is missing), `scan/matscan.py` (material census).

## Contents

- [1. File references](#1-file-references)
- [2. Materials (61,251 in 117, 27,591 in 1800)](#2-materials-61251-in-117-27591-in-1800)
- [3. Multi-dye, checked against the source](#3-multi-dye-checked-against-the-source)
- [4. Every file decoded through the app (2026-12-10)](#4-every-file-decoded-through-the-app-2026-12-10)
- [5. Scene markers, CFG text cap and sequence names (2026-12-10)](#5-scene-markers-cfg-text-cap-and-sequence-names-2026-12-10)
- [6. Scene-file kinds and stacked transforms (2026-12-10)](#6-scene-file-kinds-and-stacked-transforms-2026-12-10)
- [7. Every RDM through rdm4, Billboards, 1800 sequence names (2026-12-10)](#7-every-rdm-through-rdm4-billboards-1800-sequence-names-2026-12-10)
- [8. Resolver, props, feedback files and Blender viewport quality (2026-12-09)](#8-resolver-props-feedback-files-and-blender-viewport-quality-2026-12-09)
- [Sequence features, full read (2026-12-10)](#sequence-features-full-read-2026-12-10)
- [DAMAGE_TRANSFORM and conditional ANIMATION_TRANSFORM (1800, 2026-12-10)](#damage_transform-and-conditional-animation_transform-1800-2026-12-10)
- [Anno 1800 cloth (CLOTH entries) simulated in the viewer (2026-12-10)](#anno-1800-cloth-cloth-entries-simulated-in-the-viewer-2026-12-10)
- [Model glow and DisableEffects (2026-12-12)](#model-glow-and-disableeffects-2026-12-12)
- [Animation clips (2026-12-12)](#animation-clips-2026-12-12)
- [Object sounds (2026-12-12)](#object-sounds-2026-12-12)
- [Animation track binding (1800, engine-proven 2026-12-15)](#animation-track-binding-1800-engine-proven-2026-12-15)
- [Clipless feedback sequences (2026-12-15)](#clipless-feedback-sequences-2026-12-15)
- [117 feedback actors without assets (2026-12-15)](#117-feedback-actors-without-assets-2026-12-15)
- [Malformed shipped .fc (2026-12-15)](#malformed-shipped-fc-2026-12-15)
- [Walk movement fields (2026-12-15)](#walk-movement-fields-2026-12-15)
- [1800 Wwise mixing buses (2026-12-15)](#1800-wwise-mixing-buses-2026-12-15)
- [117 coliseum_crowd.cfg (2026-12-15)](#117-coliseum_crowdcfg-2026-12-15)
- [Decals their own steps hide (2026-12-22)](#decals-their-own-steps-hide-2026-12-22)
- [Anno 117: tags of the `.cfg` files the app does not use (2026-12-24)](#anno-117-tags-of-the-cfg-files-the-app-does-not-use-2026-12-24)
- [What our search for a named file answers, and what the games do (2026-12-26)](#what-our-search-for-a-named-file-answers-and-what-the-games-do-2026-12-26)

## 1. File references

| | 117 | 1800 |
|---|---|---|
| references scanned | 407,363 | 136,939 |
| exact path | 90,822 | 82,947 |
| engine mapping (.psd/.tga -> _0.dds, .fbx -> .rdm) | ~312,000 | ~53,700 |
| found only by "same name elsewhere" guessing | 3,190 (453 files) | 109 (59 files) |
| missing | 1,380 (≈450 files) | 152 (102 files) |

**Missing is mostly the game's own data, not the app.** 117, 433 unique misses:
156 not in the game at all, 153 absent though the folder ships other files,
104 developer/test paths (`test_data/`, `data/dev/`), only 19 ship elsewhere.

**117 is a reorganised copy of 1800's tree** and many CFGs still name the old
1800 places; guessing finds them, but by name only:

- `data/graphics/props/terrain_props/vegetation/grass/` -> `data/base/graphics/library/props/decoration/plants/` (2,153 refs)
- `data/graphics/units/wildlife/`, `data/dlcNN/graphics/units/wildlife/`, `.../roman/units/wildlife/` -> `data/base/graphics/library/wildlife/_old/` (256)
- `data/graphics/effects/cloth/` -> `data/base/graphics/engine/cloth/`; `library/effects/default_model_*` -> `engine/`
- `D:/projects/Anno8/Game/...` absolute studio paths (stripped by `_resolve_blender_ref`)

**Resolver follow-up (measured, rescan with the app's own join):** a fixed old->new
folder map adds nothing the name guess does not already find (293 same, 0 missing
rescued, 14 would differ with no evidence), so it was not added. The one structural
rule that holds is the 117 sibling culture folder (`roman_celtic/...` -> `roman/...`,
same sub-path, exactly one culture ships it): 8 refs rescued, no pick changed.

**Paths with spaces:** 41 refs in 117 (e.g. `egypt_material _49_statue_06_diff.tga`,
`red mud_diff.psd`) never resolve; 7 of 20 ship with the space removed
(`egypt_material_49_statue_06_diff_0.dds`). **Fixed:** `GameArchive._pick_space_free_name`.

## 2. Materials (61,251 in 117, 27,591 in 1800)

Features set on materials that the app's viewer never reads (count of materials):

| feature | 117 | 1800 | where | effect in viewer |
|---|---|---|---|---|
| SPLAT_MAP (cModelSplat*) | 102 | 0 | hippodrome, horizon islands, dunes, terrain blockers, embankment streets | **fixed in the viewer** (Blender path still the tint map) |
| ALPHA_TEXTURE (cAlphaTex) | 535 | 0 | shader 6 decals: mosaic plazas | **fixed in the viewer** (also: 117 ShaderID 6 = model_decal.fx, now blended) |
| WINDOW_INTERIOR | 409 | 0 | Egypt residences | drawn since 2026-12-24 (fake rooms) |
| VTX_ANIMATION_TEXTURES | 507 | 0 | shader 20 | broken pieces fly since 2026-12-24 |
| MATERIAL_BLEND | 708 | 0 | shader 8 | 2nd diffuse layer not blended |
| PUDDLES, PARALLAX, SHEEN, SELF_SHADOWING, SCAO | many | many | | lighting detail only |

The game ships its shader source (117: `data/shaders/fx|include|materials`, 296 files),
so these can follow the engine exactly:

- Splat (`include/model_common.fxh` GetSplatMapShading): four textures tiled by
  `cSplatTiling` (world XZ with V flipped when `cSplatWorldTiling`), weights
  `pow(saturate(splat), 8 * max(albedo.a, 0.1))`, normalised; with
  `cSplatMixAlbedo` the diffuse is a grey tint: `saturate(splat * 2 * diffuse.r)`.
- Alpha texture (`include/functions_pbr.fxh`): `alpha *= smoothstep(cAlphaTex.g)`.

## 3. Multi-dye, checked against the source

`model_common.fxh` (DYE_MASK + MULTI_DYE): `albedo_linear *= lerp(1, palette texel, mask)`,
palette fetched raw (uncompressed 8-bit), one channel = mask R / row 0, two channels =
larger of R and G picks row 0 or 1. The earlier measured "grey x 2 x palette in sRGB"
was replaced by this in the viewer, the add-on and the Blender GLB path.

### Job 109 — Anno 117 multi-dye column per character and per merged-crowd place (2026-12-27): PROVEN (exe + shipped shader source); GPU EntityCount upload left UNKNOWN

Build: `Anno117.exe` 390,386,168 bytes, 2026-12-10 16:23:37 (installed).

Rule in one line: `column = ((TEA4_117(model_object_address) & 7) + entityID) mod palette_width`; `entityID` is 0 for a model without places, and for a crowd model it is the 0-based place index `fullInstanceID mod EntityCount` (the index into the model's `EntityTransforms`/`EntityColors` list). The row is `texelPosY` from the dye mask, not random; palette texel is raw 8-bit, and the albedo multiplies with `lerp(objectColor, paletteTexel, dyeMask)` (details below).

**1. The per-person number is the address of the MODEL object in memory (not actor/agent id, not a pool-slot index).**
- `0x1424b5710` (102 B) builds one 48-byte `ModelInstanceData` for object `arg1` when its GPU instance slot `[arg1+0x90] != -1` (`0x1424b5722 39 B9 90 00 00 00`), calls `0x1424b5780(arg1, &s_38, ...)` at `0x1424b572f` (`E8 4C 00 00 00`), then uploads it at `0x1424b5766` (`E8 65 BE 16 00` -> `0x1426215d0`, manager `[0x1472e7308]+0x6b8`, index `[rbx+0x90]`). Callers: `0x1424b4700` (two sites `0x1424b48fd`, `0x1424b5583`), `0x1424bd290` (slot `+0xc0`, `0x1424bd619`), `0x1424d2d00` (`0x1424d2eae`).
- `0x1424b5780` (603 B) writes the 48 bytes of `ModelInstanceData` from the object's transform (`+0x60/+0x68/+0x70/+0x78..+0x80` read at `0x1424b57ec..0x1424b5815`) and calls `0x1424b3df0(arg1, &s_18)` at `0x1424b581c`; `0x1424b5839` (`C5 FB 11 43 10`, `vmovsd [rbx+0x10],xmm0`) and `0x1424b583e` (`89 43 18`) copy the 12-byte `Data` result to `ModelInstanceData+0x10..+0x18`. The hashed pointer is `arg1` itself: it is the MODEL scene-node object (class table `0x145591018`, slot `+0x40` = `0x1424b45f0`, constructor/reset `0x1424b35a0`/`0x1424b35e0`; fields `+0x60..+0x80` transform, `+0x90` GPU instance slot). No field read supplies the random; no actor/agent id or pool-slot index is read.

**2. TEA hash and where the 3 bits are written (PROVEN, both `0x1424b3df0` and the duplicate in `0x1424b5780`).**
- Input: 64-bit `arg1` pointer. `0x1424b3e0e 48 8B F9` (`mov rdi,rcx`), `0x1424b3f37 4C 8B C7` (`mov r8,rdi`), `0x1424b3f3a 49 C1 E8 20` (`shr r8,20h`), `0x1424b3f83 03 D7` (`add edx,edi`). So `v0 = low32(ptr)`, `v1 = high32(ptr)`.
- Four TEA round pairs (uint32 wrap) with `delta = 0x9E3779B9`, `k0..k3 = 0xA341316C, 0xC8013EA4, 0xAD90777D, 0x7E95761E`; constants encoded in instructions `0x1424b3f5b 2D 5C C1 FE 37` (-0x37FEC15C = +k1), `0x1424b3f63 81 EA 94 CE BE 5C` (-0x5CBECE94 = +k0), `0x1424b3f8d 2D 83 88 6F 52` (-0x526F8883 = +k2), `0x1424b3f96 41 81 C1 1E 76 95 7E` (+0x7E95761E = k3), `0x1424b3fa0 8D 82 B9 79 37 9E` (lea `+0x9E3779B9` = delta). Same k/delta as shipped `functions.fxh:1046-1062` `TeaRand` (keys line 1049, delta line 1048), unrolled 4 times.
  `for 4: v0 += ((v1<<4)+k0) ^ (v1+delta) ^ ((v1>>5)+k1); v1 += ((v0<<4)+k2) ^ (v0+delta) ^ ((v0>>5)+k3);` Result = `v1 & 7`.
- `0x1424b3df0` packs `(v1 & 7) << 4`: `0x1424b40cd 41 03 C9` (`add ecx,r9d`), `0x1424b40d0 83 E1 70` (`and ecx,70h`), `0x1424b40d6 0B D1` (`or edx,ecx`), `0x1424b40ed 41 89 50 04` (`mov [r8+4],edx` = output `Data.y`). `0x1424b5780` repeats the four rounds from `0x1424b589e` and ORs the same bits into the real record: `0x1424b59c3 41 C1 E1 04` (`shl r9d,4`), `0x1424b59ca 83 E1 70` (`and ecx,70h`), `0x1424b59cd 09 4B 14` (`or [rbx+0x14],ecx` = `ModelInstanceData.Data.y`).
- Patterns (searched installed exe): `4C 8B C7 49 C1 E8 20` = 2 found, at `0x1424b3f37` and `0x1424b589e` (the only two); `0F B6 47 6F C1 E0 0A 41 03 C9 83 E1 70` = 1, at `0x1424b40c6`; `83 E1 70 09 4B 14` = 1, at `0x1424b59ca`.
- Arithmetic check of the exact instruction transcription against the 4-round formula (v1, then `(v1&7)<<4`) for three sample pointers: `0x000001A2B3C4D5E6` -> v1 `0xA45B14D8`, bits `0x00`; `0x0000021F0A0B0C0D` -> v1 `0x4DB315FE`, bits `0x60`; `0x000000A123456789` -> v1 `0x86B9F1BD`, bits `0x50`.
- `ModelInstanceData` (`constants_model.fxh:36-45`): `+0x00 float3 Translation`, `+0x0C uint SplineData`, `+0x10 uint3 Data` (`Data.x` +0x10, `Data.y` +0x14, `Data.z` +0x18), `+0x1C LastIndex`, `+0x20 Rotation`, `+0x28 Scale`. Shader read: `GetRandomValue(instanceData) = (instanceData.Data.y >> 4) & 0x7` (`functions_model.fxh:129-131`), range 0..7. The same 3 bits also choose the night-glow channel `fmod(GetRandomValue, 3)` (`model_common.fxh:886`).
- Address note: `0x1424b4630` (old docstring address) lies in `0x1424b45f0` in the installed build, not in BuildInstanceData; the installed builder is `0x1424b5780` (`0x1424b3df0` for `Data`), and the mask address `0x1424b59ca` used by `model_random.py`/`model_number.rs` is the duplicate inside it.

**3. The number added for merged crowds: `entityID`, the 0-based place index in the model's entity list (shader source, PROVEN; exe data path for places PROVEN).**
- Shader `UnpackModelEntityID` (`model_base.fxh:319-343`): `uint entityID = 0;`; only with `ENABLE_MODEL_ENTITIES` and not `GCF_IGNORE_ENTITIES`: `entityCount = cModelConfigDatas[cModelConfigDataIndex].EntityCount`; `instanceID = (uint)((float)fullInstanceID * rcp((float)entityCount) + 0.00001)`; `entityID = fullInstanceID - (uint)((float)instanceID * (float)entityCount)` = `fullInstanceID % entityCount`. Draw call is `DrawInstanced(instanceCount * entityCount)` (`model_base.fxh:317`); `model_culler.fx:224 cDrawArgs.InterlockedAdd(instCountOffset, obj.EntityCount, lastInstanceCount)` adds `EntityCount` per object, and `:228` divides back for the object index.
- Exe place data: `0x1424bef30` reads `.bfg` keys `EntityTransforms` (string `0x145589fa8`, lea at `0x1424bf0bb`, stored at `0x1424bf0c8`) and `EntityColors` (string `0x145589f98`, lea at `0x1424bf490`, stored at `0x1424bf49d`) and builds a 64-byte entry per place in config `+0x120..+0x128`: copy loop `0x1424bf6e0..0x1424bf739` (transform 0x30 B in, `lea r9,[r9+0x30]` at `0x1424bf720`; entry 0x40 B out `lea r8,[r8+0x40]` at `0x1424bf724`; color 4 B at `0x1424bf6fb`; count `(q[+0x128]-q[+0x120])>>6` at `0x1424bf72f..0x1424bf736`; default color `0xff808080` at `0x1424bf690`). Entry layout matches `ModelEntityData` (`constants_model.fxh:98-104`): `float4x3 Transform` +0x00 (48 B), `uint ColorPacked` +0x30, 12 B pad.
- The shader variant is switched on when that list is non-empty: `0x1424be4a0` compares `[arg1+0x128]` vs `[arg1+0x120]` at `0x1424be533` (`48 8B 87 28 01 00 00 48 39 87 20 01 00 00 74 0F`, pattern 1 found), and calls `0x1424977d0(arg2, "ENABLE_MODEL_ENTITIES"@0x145589e88)` at `0x1424be54d`.
- `ModelConfigData` (`constants_model.fxh:86-95`): after `float4 DamageImpacts[8]` (0x80), `float3 VoxelStartOS` (0x80), `float VoxelSizeOS` (0x8C), `int3 VoxelDim` (0x90), `uint VoxelTexID` (0x9C): `uint EntityOffset` +0xA0, `uint EntityCount` +0xA4. `EntityCount` being exactly the place count of `+0x120` is INFERRED (names + draw count); the GPU upload writer was not reached (see Left over).

**4. Palette column and row (`model_common.fxh:967-1003`; `functions_model.fxh:129-131`).**
- `colorVariationTexIndex = MATERIAL_TEX_INDEX(ModelCommon, cMultiDyeColorVariationTex)`; size from `GET_BINDLESS_TEXTURE2D_SIZE` (:985).
- Row: `MULTI_DYE_CHANNEL_COUNT == 1`: `dyeMask = dyeMaskSample.r`, `texelPosY = 0` (:975-977). `== 2`: `dyeMask = max(r,g)`, `texelPosY = (r > g) ? 0 : 1` (:978-981; equal takes row 1).
- Column: `const uint rnd = GetRandomValue(instanceData) + entityID;` (:989); `texelPosX = (uint)round(fmod(rnd, colorVarTexSize.x));` (:991) = `(random + entityID) mod paletteWidth` for ordinary widths. Fetch `TEXELFETCH2D(colorVarTex, int2(texelPosX, texelPosY), 0).rgb` (:995), raw normalized 8-bit, no sRGB-to-linear conversion.
- Consequence: a single model (`entityID = 0`) can only reach columns 0..7 (the random is 3 bits); a merged crowd of one model object with N places uses the same base random for all N places and place i gets column `(base + i) mod width`, so it cycles through all columns (this is the `entity = 0` gap in the viewer rule). If a viewer merge combines several MODEL objects (figures), each keeps its own base random and its own local `entityID` 0..EntityCount-1; a single running index across the whole merge is not the engine rule.

**5. Shader multiply context (refines the special case at the top of section 3).**
- Vertex: `objColor = GetObjectColor(instanceData)` (:113) = `UnpackColor12Bit((Data.x >> 4) & 0xfff)` (`functions_model.fxh:21-41`: four bits per channel / 15, then `FastGammaToLinear`); `output.Color.rgb = objColor` (:118), times brightness boost (bit 28) and, if `ENABLE_MODEL_ENTITIES`, `input.Color.rgb *= entityColor.rgb` (:959; `ApplyModelEntityColor` multiplies packed entity colour by 2, range 0..2; `EXPORT_DYE_COLOR` instead sets `instanceDyeColor = GetObjectDyeColor(instanceData) * entityColor.rgb`, :957).
- Pixel: `InitBaseInterface` sets `psBase.ObjectColor = input.Color` (:390, :398, called from `model_pbr.fxh:131`/`functions_pbr.fxh:163`). MULTI_DYE replaces RGB: `psBase.ObjectColor.rgb = lerp(psBase.ObjectColor.rgb, dyeColor.rgb, dyeMask)` (:997).
- Then `if (GetLerpColor(instanceData)) psBase.Albedo = lerp(psBase.Albedo, psBase.ObjectColor.rgb, GetColorLerpFactor(instanceData)); else psBase.Albedo *= psBase.ObjectColor.rgb;` (:1015-1021). Exact rule: `albedo *= lerp(objectColorRGB * entityColorRGB, palette[col,row], dyeMask)` (or lerp form for GetLerpColor). With object colour white and entity colour neutral this is section 3's `albedo_linear *= lerp(1, palette texel, mask)`.
- `DyeColor` (0x14567f2f8) and `DyeColorDetail` (0x145756280) are not on the multi-dye palette path: they are object/mesh property names read at `0x14375ccd0`/`0x14375d410` (DyeColor also `0x14296dff0`/`0x14cadd470`); the standard dye path reads `GetObjectDyeColor(instanceData)` = `UnpackColor12Bit((Data.x >> 16) & 0xfff)` (`functions_model.fxh:49-54`) and `model_common.fxh:1002-1003`, which MULTI_DYE_ENABLED bypasses at :997. The palette column does not depend on DyeColor/DyeColorDetail.

**Left over (UNKNOWN):**
- GPU upload of `cModelConfigDatas` (`EntityOffset`/`EntityCount`) and `cModelEntities`: `0x1424bef30` ends with `0x1424bf741 E8 DA 2F 00 00` (`call 0x1424c2720`), a 137-byte wrapper whose only call goes on to `0x14ab66e50`, in the protected region (`>= 0x1478ed000`); not inspected. Exact writer bytes for EntityCount/EntityOffset are therefore not proven here (EntityCount = count of `+0x120` entries is INFERRED).
- Which MODEL object a feedback-actor person places (the spawner path) was not traced; what is proven is that the hashed pointer is the MODEL scene-node object's address itself, and for crowd/entity models all places of one object share its base and add their own `entityID`.
- Shipped palette widths were not measured here; the width is read at run time from the texture (`GET_BINDLESS_TEXTURE2D_SIZE`).

**Checked in the installed exe by the people chat, 2026-12-27: the rule HOLDS.** `0x1424b5780`: `41 C1 E1 04 | 41 03 C9 | 83 E1 70 | 09 4B 14` at `0x1424b59c3..0x1424b59cd` keeps three bits of the scrambled address. The formulas of `short` for `0x1424b589e..0x1424b59cd` were calculated beside four rounds of `TeaRand` for 100,000 made-up addresses: 100,000 the same. Read again only up to there; the shader lines and the `EntityCount` upload were not.
What follows for our files: nothing to build. `figure.rs` (`number % all`, 8 read from the mask by `model_number.rs`) and `Worn::of` (`(number + place) % columns`) are this rule already, with the place counted in the list of one model. A single person therefore wears one of the first eight columns, as in the game.

### Job 24 — Anno 1800 owner colour (dye mask) on model and cloth instances (2026-12-27): PROVEN (installed exe + shipped shader source); model-instance GPU upload and the session-override record class left UNKNOWN

Build: installed `Anno1800.exe` (`C:\Program Files (x86)\Steam\steamapps\common\Anno 1800\Bin\Win64\Anno1800.exe`), shipped `assets.xml` from `data33.rda` (289,292,488 B; asset 2002447 at line 734616), shaders from `data1.rda`. This is the standard 1800 dye path, not 117's `MULTI_DYE_ENABLED` palette path above.

Rule in one line: `colour = ParticipantColors[DefaultColor]` of asset 2002447 `ParticipantRepresentationFeature`; the profile field `DefaultColor` is the name `Color1..Color16`, mapped by the 16-qword table `0x14506e7d0` to an index 0..15; `CParticipantManager` (RTTI `RWD`) resolves participant id -> profile -> index -> int32 ARGB (or `-1`); the Mesh component sends that colour with opcode 0x54 `OBJECT_SET_DYE_COLOR` into the render state field at object+0xA0 (state+0x28); the model and cloth builders keep the top nibble of each channel in bits 16..27 of the 32-bit instance constant word (`modelConstant.x` / `clothConstant.x`) and the object colour (ARGB nibbles) in bits 0..15; the shaders unpack `/15` and square (`FastGammaToLinear`), then blend by the mask texture: `objectColor.rgb = lerp(objectColor.rgb, dyeColor.rgb, dyeMask.r)`.

**1. The 16-colour palette and the profile's index (shipped data + exe).**
- `assets.xml` has exactly one `<ParticipantColors>` (line 734632), inside asset **2002447** `ParticipantRepresentationFeature` (line 734616): `<CompanyLevel>` (6 numbers) then `<ParticipantColors>` `Color1..Color16`, each with `<ParticipantColor>` int32 ARGB. The 16 shipped values, with the nibble the shader keeps and its `(n/15)^2` linear value:

| Index | Name | int32 | ARGB | kept nibbles R,G,B | `(n/15)^2` linear |
|---:|---|---:|---|---|---|
| 0 | Color1 | -13807416 | `#FF2D50C8` | 2,5,12 | 0.0178, 0.1111, 0.6400 |
| 1 | Color2 | -3339641 | `#FFCD0A87` | 12,0,8 | 0.6400, 0.0000, 0.2844 |
| 2 | Color3 | -1980361 | `#FFE1C837` | 14,12,3 | 0.8711, 0.6400, 0.0400 |
| 3 | Color4 | -16751616 | `#FF006400` | 0,6,0 | 0.0000, 0.1600, 0.0000 |
| 4 | Color5 | -14430731 | `#FF23CDF5` | 2,12,15 | 0.0178, 0.6400, 1.0000 |
| 5 | Color6 | -13487566 | `#FF323232` | 3,3,3 | 0.0400, 0.0400, 0.0400 |
| 6 | Color7 | -10537086 | `#FF5F3782` | 5,3,8 | 0.1111, 0.0400, 0.2844 |
| 7 | Color8 | -16742521 | `#FF008787` | 0,8,8 | 0.0000, 0.2844, 0.2844 |
| 8 | Color9 | -2023906 | `#FFE11E1E` | 14,1,1 | 0.8711, 0.0044, 0.0044 |
| 9 | Color10 | -7581920 | `#FF8C4F20` | 8,4,2 | 0.2844, 0.0711, 0.0178 |
| 10 | Color11 | -5592406 | `#FFAAAAAA` | 10,10,10 | 0.4444, 0.4444, 0.4444 |
| 11 | Color12 | -12021659 | `#FF489065` | 4,9,6 | 0.0711, 0.3600, 0.1600 |
| 12 | Color13 | -9235658 | `#FF731336` | 7,1,3 | 0.2178, 0.0044, 0.0400 |
| 13 | Color14 | -689152 | `#FFF57C00` | 15,7,0 | 1.0000, 0.2178, 0.0000 |
| 14 | Color15 | -1 | `#FFFFFFFF` | 15,15,15 | 1.0000, 1.0000, 1.0000 |
| 15 | Color16 | -65536 | `#FFFF0000` | 15,0,0 | 1.0000, 0.0000, 0.0000 |

- Name table `0x14506e7d0` (16 qwords, read in the installed exe) is index 0..15 = `Color1, Color2, Color3, Color4, Color5, Color6, Color7, Color8, Color9, Color10, Color11, Color12, Color13, Color14, Color15, Color16` (pointers to strings at 0x14506e758..: index 0 -> 0x14506e778 "Color1", 1 -> 0x14506e760 "Color2", 2 -> 0x14506e758 "Color3", 3 -> 0x14506e770 "Color4", 4 -> 0x14506e768 "Color5", 5 -> 0x14506e7a8 "Color6", 6 -> 0x14506e7a0 "Color7", 7 -> 0x14506e7b8 "Color8", 8 -> 0x14506e7b0 "Color9", 9 -> 0x14506e788 "Color10", 10 -> 0x14506e780 "Color11", 11 -> 0x14506e798 "Color12", 12 -> 0x14506e790 "Color13", 13 -> 0x14506e7c8 "Color14", 14 -> 0x14506e7c0 "Color15", 15 -> 0x14506e850 "Color16").
- Profile field `DefaultColor`: profile reader `0x14233ca90` reads the string `"DefaultColor"` (0x1452f6500; lea at `0x14233d37f`, call 0x140077b40 at `0x14233d389`), defaults to the existing u16 `[r14+0x60]` (`0x14233d38e 41 0f b7 46 60`). `"[NONE]"` gives `-1` (`0x14233d3d2..3d8`). Otherwise the loop `0x14233d3f0..0x14233d484` compares (case-insensitive) against table `0x14506e7d0` (`0x14233d3f3 4c 8b b4 c1 d0 e7 06 05`, index in `r13d`, stop at 16) and stores the index as u16 at profile+0x60: `0x14233d499 66 45 89 6e 60` (`mov [r14+0x60], r13w`). Missing `DefaultColor` therefore keeps the initial index; `properties.xml` (line 12738) defaults `MetaProfile.Profile.DefaultColor = Color1`, i.e. index 0. `Profile_1stParty Human` and asset 41 `Human0` carry no `DefaultColor`, so human profiles use Color1.
- Shipped `DefaultColor` in 1800 `assets.xml`: 133 profiles: Color8 39, Color11 39, Color6 14, Color4 10, Color9 10, Color3 6, Color2 4, Color10 3, Color5 3, Color7 3, Color12 2; **Color1 0, Color13..16 0**. `properties.xml` (line 5740) declares `ParticipantRepresentationFeature/ParticipantColors` empty as its default.

**2. `CParticipantManager` (RTTI `RWD`) owns the resolver, not the array.**
- Constructor `0x1409b6100` writes primary vtable `0x1450f2bb8` at `0x1409b616d` (`lea rcx,[0x1450f2bb8]` at `0x1409b6166 48 8d 0d 4b ca 73 04`, `mov [rsi],rcx` `48 89 0e`; short names `arg1`). Vtable[-1] = `0x1455c53f8` (COL at `0x1450f2bb0`); its TypeDescriptor RVA `0x06049908` -> `0x146049908`, name bytes at `0x146049918` = `2e 3f 41 56 52 57 44 00` `".?AVRWD"`. Global singleton slot `q[0x1462d5bf0]` = manager+8 at `0x1409b6130` (`48 89 05 b9 fa 91 05`); callers use `q[0x1462d5bf0]-8` as the manager base.
- Colour getter `0x1409ba6a0(manager, participantId)` (no log-string symbol found; descriptive name): loads GUID **2002447** via `registry.vt3` (`0x1409ba790 ba 0f 8e 1e 00` `mov edx,0x1e8e0f`; second branch `0x1409ba80a ba 0f 8e 1e 00`), takes the loaded feature value at `0x142014c90`, and returns `i[feature + i16(index)*4 + 0x28]` (`0x1409ba7b9 8b 44 88 28`, index sign-extended at `0x1409ba7b7 48 0f bf cb`; other branch `0x1409ba82c 8b 44 81 28` with `0x1409ba827 48 0f bf 43 60` reading u16 profile+0x60). No hit returns `-1` (`0x1409ba838 b8 ff ff ff ff`). The field at feature+0x28 is proven to be `ParticipantColors[0]` = Color1 by the feature initializer `0x15851f3a0`: six CompanyLevel dwords go to +0x10..+0x27 (`0x15851f3d6..0x15851f408`), then `r4 = 0x14008c250(doc,"ParticipantColors")`; loop `v2 = 0..15`: `t1 = arg1 + v2*4 + 0x28`, copies the old/default dword (`0x15851f4c6 41 8b 07`, `0x15851f4c9 41 89 46 28`), selects `0x14506e7d0[v2]`, reads `ParticipantColor` int32 into `t1` via `0x140090840` (`call` at `0x15851f4f9`).
- Index source in the getter: (a) with a live session context `q[0x1462d5c58]` (non-null and != 8) and `participantId <= 168`: manager map `manager+0x30` (lookup `0x1409dfac0`), session lookup `0x1409055c0(session+0x30,...)`, skip records with byte `[entry+0x18]+0xaa != 0`; `t2 = q[entry+0x18]+8`; if `b[t2+0x228]!=0` uses u16 `w[t2+0x22a]` as index, else loads the profile asset at `q[q[t2+8]+0x98]` via `0x142027d90` and reads `w[profile+0x60]`. (b) otherwise (or `participantId > 168`): registry lookup `0x142042ab0(q[0x1462da320], id)`, asset via `registry.vt3`, loaded profile via `0x142027d90`, index `w[profile+0x60]`. Both read the same feature array. Sibling `0x1409ba850` returns the owner's logo asset; the Mesh component sends it as `"player_logo"` via `0x14106ce50`.
- Owner id used by the Mesh component: `0x140c1d550(asset, 5, arg3)` called at `0x14106cd35` (`e8 16 08 bb ff`): property id 354 via vtable slot 3 (`u16` at component+0x10), fallback property id 310 for some objects, else `w[obj+0xc]`.

**3. Model (Mesh) path: participant colour -> render state+0x28 -> `modelConstant.x` bits 16..27.**
- `0x14106cce0` (Mesh component update): skip if render index `i[arg1+0x10] == -1` (`0x14106cd15`); `r1 = 0x140c1d550(q[arg1+8],5,arg3)` (`0x14106cd35 e8 16 08 bb ff`); `r2 = 0x1409ba6a0(manager, u16(r1))` (`0x14106cd40 e8 5b d9 94 ff`); stores `r2` into the Mesh property block+0x34 via `0x141069c10(arg1)` (`0x14106cd5c e8 af ce ff ff`, `0x14106cd61 89 68 34`); begins message opcode 84 (**0x54 `OBJECT_SET_DYE_COLOR`**) at `0x14106cdb7` (`ba 54 00 00 00`, `call [rax+30h]` at `0x14106cdbf ff 50 30`), payload two dwords `{r2, i[arg1+0x10]}` (appended by vtable +0x38 at `0x14106cdd2`). If the renderer lookup fails, the same colour is written directly: `i[renderObject+0xA0] = r2` at `0x14106ce2e` (`89 a8 a0 00 00 00`).
- Message 0x54 handler in `ProcessCommands` (`0x141c46150`, jump case 84 -> `0x141c491e3`): reads first dword into `r8d` (`0x141c49246 44 8b 00`), second into `edx` (`0x141c49250 8b 10`), calls `0x141c5ff80(rdi, edx=renderIndex, r8d=colour)` at `0x141c49255` (`e8 26 6d 01 00`). `0x141c5ff80` bounds-checks the render-object table `q[ri+0x178]` (count `(q[ri+0x180]-q[ri+0x178])>>3`, flag byte `ri+0x190` & 0x3F; same fallback as `0x14106ce29..2e`) and writes `mov [obj+0xA0], r8d` at `0x141c5ffbc` (`44 89 80 a0 00 00 00`). That object+0xA0 is state+0x28 of the 0x40-byte transform/render state (object+0x78; state+0x24 colour at +0x9C), cf. `0x141ca7550` in `ANNO1800-ANIMATION-MAP.md`.
- `CModelConfig::BuildInstanceData` `0x141caa610` (ZDG vtable slot 11) reads its state argument `rdx` (`rbp`): object colour `mov esi,[rbp+0x24]` at `0x141caa831` (`8b 75 24`); dye colour `mov ecx,[rbp+0x28]` at `0x141caad6e` (`8b 4d 28`). It packs object ARGB top nibbles into low 16 bits at `0x141caad82..0x141caada8` (`and eax,0x0F00000`, `shr 4`, `and 0x0F000000`, ..., `shr r14d,4` finally) and dye RGB top nibbles into 12 bits at `0x141caada9..0x141caade5` (`and eax,0x0F000` [G], `shr 4`/`and 0x0F0000` [R], `and ecx,0xF0` [B], final `shr esi,4` = R bits 8..11, G bits 4..7, B bits 0..3). Final instance word: dye 12-bit value re-read from `[arg2+0x28]` at `0x141cab19e` (`i[arg2+0x28]>>4 ...`) is shifted into bits 16..27 and ORed with the packed object colour; store `0x141cab20b 89 87 9c 00 00 00` (`mov [rdi+0x9C], eax`). That +0x9C is `modelConstant.x` = `cModelInstanceData[instanceID].x` (cbModel, `constants_model.fxh:34-38`, comment `x: Object color (ARGB)`; `GetModelConstant` `model_base.fxh:76-83`).
- Shader: `model_common.fxh:134-135` VS writes `Color = GetObjectColor(modelConstant)`, `DyeColor = GetObjectDyeColor(modelConstant)`. `model_base.fxh:98-112` `GetObjectColor`: `colorInt = x & 0xffff`; A bits 12..15, R 8..11, G 4..7, B 0..3; `scale = 1.0/15.0`; `FastGammaToLinear` squares RGB (`functions.fxh:111-113`). `model_base.fxh:117-131` `GetObjectDyeColor`: `colorInt = (x >> 16) & 0x0fff`; R 8..11, G 4..7, B 0..3; `/15`; squared; `a = 1`. `model_common.fxh:548-553`: `#ifdef DYE_MASK_ENABLED` `dyeMask = SAMPLETEXTURE2D_UPSCALED(cDyeMask, cAnisoWrapSampler, input.TexCoord.xy).r;` `psBase.ObjectColor.rgb = lerp(psBase.ObjectColor.rgb, input.DyeColor.rgb, dyeMask);` `psBase.Glow.rgb *= lerp(float3(1,1,1), input.DyeColor.rgb, dyeMask);`. `:555-559` `#ifdef TEXTURE_ATLAS_ENABLED` sets `psBase.ObjectColor.rgb = input.DyeColor.rgb` (whole mesh dyed; player-logo hack). `:562` `psBase.Albedo *= psBase.ObjectColor.rgb`.
- Shipped data counts (existing census): `cDyeMask` in 84 materials; `DYE_MASK_ENABLED` on the material path (see `ANNO1800-07-ISLAND-DOCUMENTS.md` lines 2772-2773 and `ANNO1800-ISLAND-DATA-MAP.md` line 593).

**4. Cloth path: same two state colours -> `clothConstant.x` -> `cClothConstant[16]`.**
- Cloth node update `0x141c90dc0` (ZDQ::vfunc11, slot 0 of vtable `0x1451efaf8`): `t23 = i[arg2+0x28]` (`mov edx,[rdi+0x28]` at `0x141c9133f 8b 57 28`), `r12d = i[arg2+0x24]` (`mov r12d,[rdi+0x24]` at `0x141c911cf 44 8b 67 24`), masked RGB at `0x141c91342`; fade alpha replaces the object-colour alpha at `0x141c91363..67`; both are packed into `r8d` in the same layout: object ARGB nibbles in bits 0..15, dye RGB nibbles in bits 16..27 (`0x141c9136d..0x141c913d1`); `mov [rbx+0xB8], r8d` at `0x141c913e3` (`44 89 83 b8 00 00 00`) = `clothConstant.x`. The same function writes `+0xBC` at `0x141c913ff` (clothConstant.y; damage bits 8..15 per job 35) and `+0xC0` at `0x141c91405` (terrain height), `+0xC4=0` at `0x141c91359`.
- `cbCloth` (`constants_cloth.fxh:12-21`, MAX_CLOTH_BATCH_SIZE 16): `float4x4 cClothWorldMtx[16]; uint4 cClothConstant[16];` (0x400 + 0x100 = 0x500 bytes). Fill in the exe: pass callbacks Cloth `0x141c82490`, Transparent Cloth `0x141c82550`, Cloth Reflection `0x141c82610` (registered at `0x141c389b0`; thunks `0x141c39600/0x141c39730/0x141c39530`) call `0x141cefe50` -> `0x141c82740` -> `0x141ceff50` (opaque technique 1) or `0x141cf0390` (shadow/reflection/other). Each iterates cloth nodes and loads `movups xmm0,[r8+0xB8h]` at `0x141cf0180` (`41 0f 10 80 b8 00 00 00`; second function `0x141cf05f0`), copies world matrix to staging `arg1 + v17*64 + 0x28`, and writes `cClothConstant[v17]` with `movups [rbx+rdx*8+428h], xmm0` at `0x141cf0269` (`0f 11 84 d3 28 04 00 00`); staging base is callback+0x28, so `+0x428` = +0x400 (cClothConstant) from cbCloth start. `0x141c827a0` copies 1280 (0x500) bytes from `arg1+0x28` in 10x128 byte chunks (`0x141c82824 41 b8 00 05 00 00` `mov r8d,0x500`, call vt9 at `0x141c82830 ff 50 48`) into the constant buffer via vtable vt9/vt7 and draws via arg7.vt22. The 4th dword of each cClothConstant entry is taken from `q[cloth+0xa8]+0xd4` (sim state), not from cloth+0xC4.
- Shader `cloth.fx`: `GetObjectColor` lines 246-260 (`clothConstant.x & 0xffff`, same nibbles, `/15`, `FastGammaToLinear`); `GetObjectDyeColor` lines 265-278 (`(clothConstant.x >> 16) & 0xffff`, R bits 8..11, G 4..7, B 0..3, `/15`, squared); `GetAtlasIndex` line 283-286 `clothConstant.y & 0xff`; pixel shader lines 588-613: `objectColor`/`dyeColor`; with `LOGO_ATLAS_ENABLED`, `logo.a` (or `1.0 - logo.a` for `INVERSE_LOGO_COLORING`) is the mask: `objectColor.rgb = lerp(objectColor.rgb, dyeColor.rgb, logoMask)`; then with `DYE_MASK_ENABLED`: `dyeMask = SAMPLETEXTURE2D_UPSCALED(cClothDyeMask, cAnisoWrapSampler, input.TexCoord.xy).r; objectColor.rgb = lerp(objectColor.rgb, dyeColor.rgb, dyeMask);` lines 615-618: `albedo = saturate(diffuse.rgb * cDiffuseColor * objectColor.rgb)`. `cClothDyeMask` appears in 96 materials (census).

**5. Related per-mesh fields and defaults.**
- Mesh property block `0x141069c10` (72 bytes, defaults +0x30=0, +0x34=-1): +0x30 is `DyeColor` (serializer `0x141067810`, 4-byte int via 0x14004f950/0x1400987a0 at `0x141067e9b..f02`, written back at `0x141067f54`); +0x34 is `DyeColorDetail` (0x1400997c0 default -1, written back at `0x141067f76`). `0x14106cce0` writes the participant colour into +0x34 (NOT +0x30). In the 281-island census `Mesh/DyeColorDetail` occurs 30,612 times (6,347 in the one-island sample); `Mesh/DyeColor` occurs 64 times in the one-island sample (values `-1`, `-1052689`, `-4144960`). How `Mesh/DyeColor` (block+0x30) reaches the render state was not found.
- The dye field is state+0x28, separate from the object colour state+0x24 (`COLOR_TRANSFORM`, `ANNO1800-ANIMATION-MAP.md` "Colour of a mesh"); held-file links copy state+0x28 from holder to child (`0x141ca7550`). Renderer message 0x54 is the only writer of state+0x28 found (through `0x141c5ff80` and the direct fallback in `0x14106cce0`).

**Viewer impact.** The game's shader truncates each channel to its top nibble (no rounding): `(n/15)^2`. Both viewers still pick only `Color1` from the first `<ParticipantColors>` block (Python `app/owner_colour.py`; Rust `rust/files/src/owner_color.rs`, used by `app/src/model.rs` and `figure.rs`) and apply it to every `Dye::Owner`/model and cloth surface. They ignore the other 15 palette colours, per-profile `DefaultColor` (and the session colour index), and per-object owner id. Python rounds to 4 bits (`round(v*15/255)`), giving the old hand-written `(0.04, 0.111111, 0.64)` (`hand-written-values.md:37`); the exe does not round: Color1 gives `(0.0178, 0.1111, 0.6400)` in linear, so Python's red is 2.25x too high; Rust already cuts (`owner_color.rs`) and gives the correct Color1 but still only that one colour. To match the game the viewer needs the selected participant's `DefaultColor` (profile index) or a colour picker over the 16 colours, and the session override if a non-default colour applies.

**Left over (UNKNOWN).**
- The function that uploads the model instance record `arg1+0x9C` (packed `modelConstant.x`) into `cbModel`/`cModelInstanceData` on the GPU was not traced.
- Class and writer of the session participant record `t2` fields `+0x228` (byte flag) and `+0x22a` (u16 colour index) used by `0x1409ba6a0`; only the reads are proven.
- Consumer of island `Mesh/DyeColor` (Mesh block+0x30); default 0, island values -1 / -1052689 / -4144960.
- How the cloth node's state+0x28 is propagated from its holding object's render state into `0x141c90dc0`'s `rdx` argument (only the read of state+0x28 inside `0x141c90dc0` and the CB upload are proven).
- Exact initial value of profile+0x60 for assets without `DefaultColor`: `properties.xml` says Color1 (index 0) and Human0 has none; the reader keeps the previous u16.

## 4. Every file decoded through the app (2026-12-10)

Read and parse checks over both full installs, using the app's own code (scratch tools: decode/readall.py, parseall.py, ddscensus.py, ddscompare.py, appdecode.py).

- Container read: every live member through core.entry_bytes. 117: 430,926 members, 167.4 GB, 0 failures, 0 size mismatches. 1800: 441,372 members, 74.9 GB, 0 failures, 0 size mismatches. This settles gap 10 of the 117 format docs (03-FORMATS.md) for this reader.
- DDS headers: 117 has 126,225 .dds in 25 header variants, 1800 has 160,374 in 19; none unreadable. Each variant was decoded with Pillow and with texconv and compared per channel. Fixed: 1,166 117 terrain material maps (materialmaps/*/matid.dds, matalpha.dds, DXGI 36 R16G16_UINT) previewed flat yellow because 8-bit converters saturate integers. New app/dds_packed.py unpacks them exactly as the game's functions_terrain_internal.fxh does (packed = g << 16 | r, six 5-bit fields; the docs' 14-PORT-SCHEMA.md says the same) and shows the first three fields as RGB, nearest-sampled so IDs are never blended. Checked against the raw texels: 0 mismatches at 2,001 random points per map; 0.1 s per preview. Also fixed: A8 alpha-only DDS (4 files) previewed black; alpha is now shown as grey. Left as is: one BC7 array and one BC6H volume engine texture, where Pillow and texconv differ in how they pick a slice or convert HDR (engine-internal files).
- IFO: 237 117 and 2,334 1800 .ifo files use the short closer. The viewer already expands it (all parse). The Blender add-on did not: parseStrippedXML raised on every one of them, so open_model fell back to GLB and the editable CFG + IFO hierarchy was lost. Reproduced in Blender 5.3 on fish_and_pray_01.cfg; fixed with io_annocfg.utils.expand_short_closers (same rule as cfg_text.expand_anno_xml_closers; identical output on all 237 + 2,334 IFOs and 502 short-closer .xml files). After the fix the import finishes with the IFO objects.
- Game texts: 1800's texts_english.xml keys entries by <GUID> (117 uses <LineId>), and game_texts_from_xml read LineId only, so 1800 loaded 0 texts and no 1800 row had its in-game name. Now: 58,682 texts; 2,368 of 5,495 1800 CFGs get their in-game name and 1,482 a build-menu group (117 unchanged: 43,965 texts, 1,022 names).
- RDM: every .rdm classified with rdm_kind (117: 50,209 mesh, 2,286 animation; 1800: 21,450 mesh, 2,338 animation, 2 unknown) and every animation parsed with parse_animation (all 4,624 OK). The 2 unknown 1800 files are shipped stubs with neither a mesh nor an animation (stadium_fence_lod4.rdm 271 B, weaving_machine_simple_idle_01.rdm 340 B). rdm4 panicked on them; the preview now stops with a plain message.
- CFG: all 19,444 117 and 7,927 1800 CFGs through cfg_model_rows and material_records: 0 exceptions.

## 5. Scene markers, CFG text cap and sequence names (2026-12-10)

- CFG text cap: GameArchive.read_entry cut every entry at 4,000,000 bytes. The largest shipped CFG, 117 data/dlc03/graphics/quest/poi/naukratis/poi_naukratis_03_heroncomplex.cfg, is 4,084,953 B and keeps its <Lights> at the end: the scene-marker walk found 7 lights / 21 particles instead of 34 / 106. Cap raised to 64,000,000 bytes as a safety limit only, and truncation is now logged as a warning. Size census of everything read as CFG text: 117 max 4.08 MB (that file), 1800 max 1.5 MB.
- Scene markers: collect_scene_markers over every CFG (117: 12,757, 1800: 7,927) with the app's caps: 0 exceptions, 0 non-finite positions; 56 (117) and 6 (1800) CFGs reached the 48-light / 64-particle caps, which were a viewer choice and are gone since 2026-12-22 (docs/shared/fixes/particles-and-effects.md, missing fire and lamps). Slowest walk 0.4 s (117 roman_ruins_group_level3_03).
- Sequence names: the formula info = raw - 52 (from anno-editor src/model/mod.rs) covers only part of 117. 111 of 365 distinct 117 SequenceIDs read "Sequence N"; all non-legacy ones have raw info 291..312, and raw - 204 names each of them as the animation it plays (each sequence's AnimationID mapped to the CFG's <Animations> file list): 299 Broom = work_clean_broom_01, 294 Cook = work_cook_onehanded_01, 295 Bucket = work_fill_bucket_01, 293 Pray = free_sit_pray_ground_01, 309 Captured = story_caught_walk_01, 312 Saw = work_saw_01, 303/304 Open/Close = gate_stone_doors_opening/closing, 308 Music = story_play_drum_01, 305 Sick = story_sick_laying_01, 307 Stunned = legionary_stunned_01. sequence_names now tries +52, then +204 (the two ranges cannot overlap). 117 named ids: 254 to 317 of 365; the 48 left are all plain legacy ids (1000, 2000, ...). 1800 ships no sequence tables and uses only legacy ids (100 distinct); no source in the game data or the docs names them, so they stay "Sequence N".

## 6. Scene-file kinds and stacked transforms (2026-12-10)

IFO census over every .ifo of both games, through the app's real reader (short closer expanded):
- Not drawn before: 117 HitBox 525, QuayArea 90, WaterBlocker 45, PriorityFeedbackBlocker 16, PathBlocker 12; 1800 PriorityFeedbackBlocker 1,298, QuayArea 339, InvisibleQuayArea 267, WaterBlocker 111, PathBlocker 89, ExtraBlocker 41, AirBlocker 5. All are now drawn (HitBox as a box, the rest as outlines); 0 overlay errors over all IFOs. Spline (9 in 1800) stays undrawn. Single-point outlines are skipped.
- Blender add-on: HitBox imports as a cube, PathBlocker / ExtraBlocker / AirBlocker as planes. Round trip (117 harbor_house_02, 1800 visitor_pier_upgrade): every kind kept, largest difference 1e-6. AirBlocker uses the same class but was not in either round-trip file.

Stacked ORIENTATION_TRANSFORMs: 358 transformers in 117 hold 2 to 6 of them, 59 in 1800. Rule taken from the game's own bake: 34 data/ CFGs with a stack have a baked shared/ twin whose RDM merges the children. Every child vertex was put through three rules and matched against the baked vertices (1 mm):
- flower04_04x04_v1, grass_02_a, 4 stacked translations: outer-first 100%, inner-first 100%, first-only 0%.
- residence_tier01_estate01, axe_02 / wood_log_small_01 x2 / market_decoration_04 x2 / vase_08 (a turn, then an offset): outer-first 100%, inner-first 0%, first-only 0 to 10%.
So the stack is M1 * M2 * ... (outer first), the same as anno-editor's Transform::then.
- App: orient_matrix already composed this way, so 3D placement was right. orient_components used only the first config: the component report, the details panel's Local position and the variant-comparison signature were wrong for these entries. Fixed; it now composes (position from the matrix, rotations multiplied, scales multiplied).
- Blender add-on: import read only the first config, so stacked parts sat up to about 2 m off, and export wrote the later configs back. New io_annocfg/orientation_stack.py folds the stack into the first config when one position/rotation/scale is exact; it keeps the stack and logs a warning when the stack needs a shear (117: 8 of 176 parsed stacks; 1800: none). Since 2026-12-22 it folds only the leading steps without Conditions that no bone link separates. Fold checked on every parsed stack: largest matrix change 5e-9. Blender round trip of residence_tier01_estate01: 8 stacks folded to 1 config each, every FILE matrix equal to the game's within 1.1e-6.

## 7. Every RDM through rdm4, Billboards, 1800 sequence names (2026-12-10)

tools/audits/audit_rdm_categories.py converts every shipped .rdm with rdm4's mesh mode (logs/rdm-audit-117.tsv, logs/rdm-audit-1800.tsv). It also sends animation files down the mesh path, so its failure count is not the app's. Each failure was re-run through the app's own path (animations: rdm_animation.parse_animation; meshes: rdm_multimesh.run_rdm4 with the multi-mesh split):
- 117: 52,495 RDMs, 2,301 audit failures. 2,286 are animations: all parse. 15 meshes: 7 convert with the split; 8 failed before this pass.
- 1800: 23,790 RDMs, 2,379 audit failures. 2,338 animations: all parse. 39 meshes: all convert with the split. The 2 left are the empty stubs from section 4 (plain message).

The 8 failing 117 meshes:
- Egypt ship_01 (ship_01.rdm and lod1 to lod4): one skeleton record whose joint pointer is 0; rdm4 stops ("null pointer | joint in RdmBlobToJoint"). The mesh has no joint weights. FIXED: rdm_multimesh.drop_empty_skeletons drops the table on a temporary copy. It converts to 6,195 vertices, 4.5 x 2.9 x 2.5 m; the Blender add-on imports the hull (6,195 vertices) and the ship's die animation (240 frames, Python merge).
- ui/placeholder anchor.rdm and walking_person.rdm (used by anchor.cfg and walk_dummy.cfg): another exporter's layout. The root record is at the end of the file instead of 0x1c, blocks are written before the blocks that point to them, there is no export info, mesh records are 80 bytes (rdm4: 68 or 92) and material records 52 (rdm4: 48). FIXED: rdm_multimesh.relayout_for_rdm4 rewrites a temporary copy (root at 0x1c, export info after it, every block depth-first so each pointer points forward, mesh records padded with the zero tail that 92-byte records carry, the material record's extra last word dropped). Checked: anchor 258 vertices / 492 faces, walking_person 540 / 232; bounds equal the bounds stored in each mesh record; every face agrees with its vertex normals.
- celtic reed_02_a/rdm/reed_02.rdm: damaged in the shipped data (its materials pointer leads to a count of 470,883,857; its vertex-format block claims 308 x 6,144 B in a 124 KB file). No CFG uses it (both reed_02 CFGs point to the cdlc02 waterplants folder). Left as is; the app shows the conversion error.
Regression check: prepare_for_rdm4 changes exactly these 7 files out of 76,285 RDMs in both games; every other file is passed to rdm4 byte for byte. The user's own file is never rewritten (the add-on converts a staged copy).

Billboards (1800): the 5 CFGs with a Billboards section (hacienda storage_module_01, three laboratory CFGs, celebration_ornament_annoversary) each hold one BILLBOARD with 0 points, 0 colours and an empty material. Nothing to draw.

1800 sequence names: 1800 ships no sequence tables and the docs folder names none (ANNO1800-18 section 2.2 only links CFG SequenceIDs to IFO <Id>s). What a sequence is shows in the clip it plays: of 27,767 unnamed 1800 sequences, 20,945 play an animation, and the ids are consistent across CFGs (1000 idle: m_resident_normal_idle_01; 2000 walk; 1071 fishing; 3000 work; 5100 to 5102 get, carry and empty water). The picker now reads "Sequence 1000 · stand_normal_01", using the clip that sequence plays in that CFG (nothing is guessed from other CFGs). 117 ids without a table name get the same.

## 8. Resolver, props, feedback files and Blender viewport quality (2026-12-09)

### Model resolver
- `.bfg` is a per-CFG FileDB companion (117: 19,469 `.bfg` vs 19,444 `.cfg`), never a mesh. The name-token rule used to pick it for 23 (117) and 9 (1800) model references. Model references now only take `.rdm`/`.fbx`. FIXED.
- Meshes ship in the model's `rdm/` folder, but some references leave it out (117 `donkey/donkey_01.rdm` → `donkey/rdm/donkey_01_lod0.rdm`). The LOD rule now also looks in `rdm/`. FIXED.
- A named LOD that does not ship falls to the nearest shipped level (1800 `fortress_square_01_02_lod0.rdm`: lod1..lod4 ship). FIXED.
- After the fix: 117 MISSING 106, LOD companion 7; 1800 MISSING 38, LOD companion 35. Nothing picks `.bfg` any more. The rest have no file in the game.

### Props (.prp, 1800)
- All 3,405 props go through `read_prop_assets`; all parse as XML, with no regex fallback.
- 3,374 have a mesh. 29 mesh references have no file in the game, apart from 2 dlc07 quay props whose name matches several files and is left unresolved.

### Feedback (.fc)
- AnnoFCConverter 1.4.0 `-r` fails on 7/1,292 (117) and 24/2,017 (1800) files. It prints "An unknown Error has occured", exits 0 and writes truncated cf7, so the Blender import fails to parse.
- A .fc is XML text whose `CDATA[...]` fields hold a little-endian u32 byte count plus int32 values. A Python reader that writes them as `CDATA[n v1 v2 ...]` matches the converter output exactly on every file it reads. It also reads the files the converter fails on.
- In 21 1800 files the converter leaves `SequenceIds` in spline walkers as raw bytes.
- `-w` writes lone-CR line endings. Ignoring those, the round trip is equal for all 117 files and 1,996/2,017 in 1800; the other 21 are the raw-byte fields.
- OPEN: use the Python reader in the add-on instead of the converter.

### Blender "low quality" report (residence_tier05_01_estate01)
- Measured against the game files: the scene uses lod0 (7,124 verts; lod1..3 = 5,721/3,409/1,624). Every texture is the full-size `_0` DDS (1280² building, 1024² ground); no step downscales.
- The softness is the game's own texel density plus Blender's viewport anisotropic filtering at 2×. On the user's request, `open_model.py` now sets it to 16× on every open; it is a Blender preference. FIXED.
- FIXED: the add-on now reads and writes .fc itself (`io_annocfg/fc_codec.py`); AnnoFCConverter and its preference are gone. Proven on every shipped .fc: `write_fc(read_fc(x)) == x` byte for byte (117 1,292/1,292; 1800 2,017/2,017). All of them parse as XML; the import first drops XML-illegal control bytes, as the CFG import does (1800 `dam_construction_state_01.fc` has a stray 0x01). Real Blender 5.3: 1800 `cemetery_church.fc` (the converter failed on it) imports and exports. The export has the same elements and values; only the order differs, which comes from the add-on's existing cf7 writer. Spline `SequenceIds` are written back as binary.

### Preview pane: text files shown as hex or garbage
- `.rdp` (117: 417, 1800: 307) is XML text with `CDATA[<u32 size><bytes>]` blobs, so the preview fell through to the hex dump. All 5,139 blobs end exactly at their `]`. Their types differ per tag (u16 `P_Starts`/`P_Ends`, RGBA `T_Colors`, half-float `T_Positions`) and are documented nowhere, so they are shown as size + hex bytes, not guessed numbers.
- `.fc` was shown with its int32 blobs as garbage; now it is shown as cf7 text through the vendored `fc_codec`.
- Files outside the text extension list are sniffed by content: no NUL and almost no control bytes in the first 64 KB, after blobs are rendered. Measured over every file: 871 (117) and 1,166 (1800) more files now show as text (.a7me, .a7te, .fx, .fxh, .fxm, .pfx, .dectest, .html, .js, .css, ...). No binary type was mistaken for text.
- Fixed while measuring: (a) blobs are rendered on the whole file before the 1.5 MB cut, because a cut inside a blob left the rest of `fireworks_anno2_03.rdp` as binary; (b) UTF-8 with a few broken bytes stays UTF-8 (`texts_korean.xml`, `texts_chinese.xml`); cp1252 is used only when most non-ASCII bytes are not UTF-8 (shader `©`).
- Left as is: the single bad byte in each of those text XMLs, the 0x01 in `dam_construction_state_01.fc`, and Python's own encoding test files are in the game data itself.

### Still animation clips (sequence picker "no motion")
- 1800 `electricity_02`: the default Sequence 1000 plays `el_idle01.rdm` (0.333 s); all 6 bones keep one pose, so the preview plays with nothing moving. Sequence 3000 plays `el_work01.rdm`: the five generators shake (random position jitter of about 1 cm, no rotation, verified on the raw 32-byte keys).
- Motion of every shipped clip under `/anim*`, measured as the largest turn or travel of any bone from its first key: 117: 28 exactly still, 16 under 0.001 deg / 0.01 mm, 4 under 0.1 deg / 1 mm, 1,702 move. 1800: 103 exactly still, 60 under 0.001 deg / 0.01 mm, 5 under 0.1 deg / 1 mm, 1,606 move.
- `rdm_animation.clip_moves` calls a clip still when no bone turns more than 0.01 deg or travels more than 0.01 mm. Nothing under that is visible. Near-still idles above it (1800 `preorder_train_idle01` 0.07 deg, 117 `gate_stone_doors_closed_loop` 0.03 deg) still count as moving.
- The picker labels a sequence "(no motion)" only when every clip it plays loads and is still. A clip that does not resolve or parse is never called still.

### Diffuse textures the game does not ship
- 1800 `aqua_farm_module_colony01_01` (and `_empty`): material `aqua_farm_diff_dark` (166 triangles: the walkway) names `test_data/graphics/dummy/carsten/_green_game_jam/aquafarm_final/maps/diff_1024.psd`, which is not in the game. The app fills the slot with the engine's 4x4 `default_model_diffuse_0.dds`, so the walkway draws white; the model health check logs LOW_RES_TEXTURE 4x4. The status bar still says "0 missing".
- Across all CFGs, diffuse-enabled materials whose texture does not resolve: 1800 16 uses in 14 CFGs (7 `test_data/`); 117 46 uses in 35 CFGs (8 `test_data/`). OPEN: how to show them and how to count them in the dependency report.

### Skeleton root renamed by the clip (horses lying on their side)
- 1800 Ranger Station (`institution_colony03_01`): the carriage horse lay on its side while it played `cargo_carriage_horse_idle_01.rdm`. The mesh skeleton's root is `Dummy_LOD0` (rest Rx(-90)); the clip names its root `Dummy003` (Ry(-90)) and keys `Bip Horse` in model space. Matched by name, the root kept its rest and turned the whole body 90 degrees. The anno-editor reference (`formats/examples/anim_pose.rs`) lays it flat too.
- 89 shipped mesh/clip pairs have a root joint the clip does not name (1800: 70, 117: 19; horses, oxen, deer, gorilla, carriage drivers, many residents). Measured by joint heights against the bind pose (heading-independent), posing that root at identity keeps the model upright: median error 0.12 (1800) / 0.07 (117) of skeleton size, against 0.47 / 0.32 with the rest pose. Exception: 1800 `indian_cow` is upright at rest (0.00) and tips at identity (0.58).
- Heading check: at identity the carriage horse faces +X and the driver sits facing +X, matching `institution_01_vehicle_horse_carriage.cfg`, which places the two horses side by side (z = +/-0.17) ahead of the carriage.
- FIXED: `rdm_skin.SkinRig.root_fit` picks rest or identity per clip, whichever leaves joint heights closest to the bind pose. A clip that names the root is untouched (363 of 404 sampled pairs).
- SUPERSEDED 2026-12-20: `root_fit` is gone; a joint the clip does not name takes its parent's frame (identity). Full sweep of the MODEL/Animations pairs whose files resolve (4,244 skinned in 1800, 581 in 117; 8,970 of 117's 14,265 pairs did not resolve in the sweep script and are not covered). Pairs with an unnamed root whose joint heights leave the bind pose by more than 20 % of the skeleton: 1800 33 of 899 at identity against 658 at rest; 117 3 of 78 against 47. Identity is worse than the old per-clip choice by more than 0.05 on 9 (1800) and 5 (117) pairs: `railway_oil_01/02`, `harvester_driver`, `spermwhale`, beach swimmer, 117 `horse_hit_02`. On 37 pairs (1800) identity puts a weighted non-root bone on its parent.
- DECODED 2026-12-20 (Anno1800.exe, PROVEN; replaces the INFERRED identity rule for 1800). `0x141cac500` poses a model by one of two paths, chosen by bit 0 of instance `+0x5d`:
  - Names: `0x1423a90e0` maps clip tracks to joints per skeleton with a byte compare (`0x14004e920`, case counts); the first of several equal joint names wins. No match at all: `0x1423a8ac0` returns no track and the model stays at bind.
  - Baked (default): the clip start `0x141dbc620` -> `0x142398460` -> `0x142398730` builds a table (`0x1423a9480`, `0x1423a9730`). A joint is multiplied by its parent only when both have a track (`0x1423a9b71`, `0x1423a9b83`), so a child of an unnamed joint is posed as a root. An unnamed joint's table is empty and samples as identity (`0x1423994a8`): its vertices stay at bind.
  - Live: `0x142399c10` zeroes every joint, `0x142398f80` adds the named ones, `0x142399ea0` turns a zero quaternion into w = 1 (`0x14239a0af`..`0x14239a0b7`): an unnamed joint has local identity and passes its parent's frame on.
  - Choice: setter `0x141caa3a0` (vtable `0x1451ee630` slot 9) sets baked unless bit 26 (`shr eax, 0x1a` at `0x141caa3c2`) of a config word `+0x38` is set. That word is taken to be MAIN `RenderPropertyFlags` (reader `0x141cc5e30`, stored at `+0x38`, mask at `0x141cc5e80` lets bit 26 through). INFERRED: the object chain from the instance to the MAIN config was not followed; the offset, the mask and the files that set the bit (ships, cranes, wheeled carts) agree.
  - Shipped 1800 CFGs: 343 of 7,927 set bit 26, 313 of them with animations.
- DECODED 2026-12-21 (Anno 117, shipped source `data/shaders/fx/animation.fx` and `include/functions_skinning.fxh`; replaces the INFERRED live rule for 117):
  - PROVEN: a bone without a track (`FirstKeyFrame == 0xffffffff`) samples as identity; `csBlendBones` multiplies each bone by its parent (parents are stored first), then by the inverse bind pose. This is what `SkinRig.sample` does on the live path. Rotations are nlerped, blended clips are summed by weight after a hemisphere flip.
  - OPEN, 117 blending: a clip in a blend that lacks a bone still adds identity with its weight. `SkinRig._mix` leaves that clip out for the bone. How the CPU sets the weights is not decoded.
  - SOLVED 2026-12-22, 117 key times: the loader makes new keys 100 ms apart (bug-hunt plan, "Clip keys"), and `FrameIndex` is the time divided by that step. The viewer does the same in `app/clip_resample_117.py`.
  - 117 `GetBoneMatrixInternal` uses up to 16 bones per vertex, normalised by the weight sum. The reader kept four until 2026-12-21 (next entry). Sampled files with more than four: 117 0 of 1,343 read; 1800 16 of 4,993 read, 8 of them losing weight, worst vertex 33 % (`kraken_lod0`), 24 % and 21 % (colony tier 1 and 2 portraits).
  - Bone drawing: a string search of both executables found no skeleton or bone display (117 only has the text "Print Joint Angles"). NOT FOUND, which is not proof of absence. The viewer's orange lines are a diagnostic of ours.
- Bones per vertex, Anno 1800, 2026-12-21:
  - PROVEN: the shipped `data/shaders/include/model_base.fxh` skins with up to 16 bones (`NUM_BONES_PER_VERTEX`). All 1800 CFGs, `NumBonesPerVertex`: 16 in 74 files (95 materials, mostly portraits), 15 in the 2 kraken CFGs, otherwise 0 or 1. The kraken's 16th slot holds weight 0 in every vertex of its four files, so 15 and 16 give the same result.
  - DONE: `rdm_mesh._influence_sets` keeps every used bone, `rdm_glb` writes them as `JOINTS_n` / `WEIGHTS_n`. Against rdm4 on 12 models (kraken, four portraits and LODs): every vertex agrees within 6e-8.
  - DONE 2026-12-22: the viewer draws every bone. A corner record of `vertex_skin` holds four or more, the heaviest first; `gl_influences.py` puts numbers 5 to 16 in a second vertex buffer (locations 10 to 15), made only for models that have them. Scene and shadow shaders use the same list. Positions read back from the graphics card against all bones of the `.rdm`: kraken, tier 2 portrait, bear and horse within 3e-5 % of the model's size (one moment of one clip each). Pictures before and after: bear and horse identical, kraken and portrait changed.
  - Size of the error with four bones, five moments of up to six clips, vertices with more than four bones: kraken up to 2.08 % of the model's size (`kraken_walk_02`), median 0.10 %; paloma up to 0.36 %, median 0.005 %. With the clips their own CFGs name: `resident_colony_tier02_work` up to 2.41 %, median 0.116 %; `resident_colony_tier01_work` up to 0.53 %, median 0.015 %.
- MEASURED (1800, all 4,244 skinned MODEL/clip pairs, first frame, weighted joints): 4,028 baked, 216 live; 48 pairs change pose against the old identity rule, all baked; 11 end closer to the bind pose, 0 farther. 6 pairs name no joint (african_cattle, indian_cow, a tourist's umbrella clip), 5 matched by case only (gelada `dummy003`).
- OPEN: the baked table holds the clip in steps of about 0.1 s (`0x1423a9480` argument) and blends matrices between them (`0x142399490`); the viewer still samples the keys exactly. Anno 117's pose code is not decoded (no byte-equal copy in its exe); 117 keeps the live rule, INFERRED.

### PRP decal props drawn opaque
- 1800 Wreckage visual: the floatsam water decals (`water_decal_boards_floating*.prp`, `water_decal_01.rdm`) drew as solid brown squares. Their textures are 99 % transparent (`w_d_boards_floating_04_diff_0.dds`: alpha < 16 on 99 % of texels).
- PRP props have no ShaderID, so they fell to the opaque default. Shipped `data/shaders/fx/prop_decal.fx` sets `PREMULT_ALPHA_BLEND_STATES`.
- FIXED: PRP `<Type>Decal</Type>` materials blend (`prop_assets.ALPHA_BLENDED_PROP_TYPES`).
- Not a bug: `wreckage_visual.cfg` raises `wreckage_03.cfg` by +7.45, and every wreckage_03 model sits at about -7.9, so the debris floats at water level as shipped.

### Tropical Forest shows a bare patch
- 1800 `park_1x1_tropicalforest` (GUID 103125) has 10 variation CFGs. Variation 0 (`park_props_system_1x1_01.cfg`) has only ground decals. The other 9 are shared with Small Palm Tree, Palm Tree and Philodendron, so the asset list files them there and Tropical Forest opens variation 0 only. OPEN: list every variation of an asset.

### Raised terrain decals
- 1800 Airship landing platform (and `_v1`-`_v3`): the CFG's `Terrain` decal sits at Position.y 3.122422 with Extents.y 0.25; the app drew it as a white sheet floating 3 units above the snow ground (`landing_area_ground_lod0.rdm` at y=0).
- Shipped decal heights: 1800 Terrain decals 870 at y=0, 21 under 0.5, 10 at 0.5 or more (airship platform x4 +3.12, powerplant +2.80, construction_site x2 +1.0, quay_system_01_05_04 -0.5); 117: 1589 at 0, 31 under 0.5, 2 above (craft_cloth +0.80).
- FIXED (inference from the type name and the 96 % at y=0, not from shader source): `package_glb.decal_matrix` lays `Terrain` decals at the package ground (local y=0) and logs `terrain decal laid on the ground` with the dropped height. Other decal types keep their height.
- FIXED: an asset row now also lists the variation CFGs it shares with other assets, as `variation N · also <other asset>` rows (`shared_variation_cfgs`, alias rows resolved by `alias_target`; opening or extracting one uses the real CFG). Tropical Forest gains variations 1-9. Shared variation CFGs exist for 2,597 1800 and 1,542 117 asset CFGs (up to 34 per asset); rows are added only where the asset's group lacks them.

### Alpha modes cross-checked against texture alpha and shader source
- Census: every ShaderID in shipped CFGs is mapped (1800: 13 IDs, 117: 20). 117 ships no PRP files; 1800 PRPs are all binary.
- Audit: per ShaderID, the share of texels with alpha < 0.3 in up to 30 sampled diffuse textures. Shaders drawn opaque with many mostly-transparent textures were checked against their .fx.
- FIXED: 1800 ShaderID 6 is `model_decal.fx` (FORCE_ALPHA_BLEND, PREMULT_ALPHA_BLEND_STATES), not a `model_pbr.fx` "destruct" guess. 609 of its 619 materials set TEXTURE_ATLAS_ENABLED and cOpacity, which only model_decal.fx reads; the other 10 are harbor/carpet decals. 27 of 30 sampled textures (dirt decals, ice cracks, harbor decals) were drawn as solid squares.
- FIXED: cloth (ShaderID 0) alpha-tests. 1800 cloth.fx calls AlphaTest(diffuse.a, cAlphaRef) unconditionally; 1,233 of 1,263 cloth materials set cAlphaRef (898 at 0.1). 117 cloth.fx tests at MATERIAL_ALPHA_REF = 0.3 (compiler define, anno117 06-SHADERS.md) in Pre-Z/transparent/reflection passes. 10 of 14 sampled 1800 cloth textures (clothlines, flags: 60 % cut-out) were solid.
- FIXED: PRP SimplePBR props alpha-test at ALPHA_REF 0.3 unless FORCE_ALPHA_BLEND (prop_simple_pbr.fx defines USE_ALPHA_REF; model_materials.fxh ALPHA_REF 0.3).
- Matches the source already: decal 1/19/26 BLEND, glass BLEND, liquid BLEND, 1800 shader 8 MASK 0.3, 117 plants/grass/trees MASK, eyelashes BLEND.
- FIXED: Blender add-on (io_annocfg) imports ShaderID 6 (model_decal.fx; its class keeps the old name DestructShader / node group AnnoDestructShader for .blend compatibility) and ShaderID 1 decals with surface_render_method BLENDED, like FORCE_ALPHA_BLEND. Measured in headless Blender 5.3: diffuse alpha was already wired to the BSDF but drawn DITHERED (speckled edges). Export is unchanged.

### User reports cross-checked against game data (Aqua farm, Pearls Coast, Simplelife, Heavy 06)
- FIXED: terrain decals painted over CUT_OUT_TERRAIN holes. In the engine a terrain decal only paints terrain, and a CUT_OUT_TERRAIN volume removes the terrain. The viewer dropped the cutout mesh, so the Aqua farm ground decal (alpha 255 over the pool) hid the pool. 1800: 202 CFGs pair a terrain cutout with a terrain decal; 117: 158. The viewer now rasterises the cutout volumes' XZ footprint into a mask and discards terrain-decal fragments inside it (aqua farm: 49 cutout triangles).
- FIXED: VISIBILITY_TRANSFORM / COLOR_TRANSFORM gates were skipped when no sequence moves a model, though the idle sequence still raises conditions. Pearls Coast Building: 1000 raises 32, 3000 raises 64, and its burned rubble decals need 0x2000000 (ruin state); they drew red embers and pale sheets over the intact building. The condition fallback uses the idle sequence only. A first-looped fallback hid whole 117 ship modules (state sequence 16804353), so it was rejected. Audit: 1800 newly hides 115 parts (ship destruction hulls, ruin decals, working-only field water); 117 hides 86 (bath water and riot bells shown only while working; sail ropes alpha 0 under idle condition 128).
- NOT A BUG: white bridge in the eoy21 FishPond. Material `aqua_farm_diff_dark` names `test_data/.../aquafarm_final/maps/diff_1024.psd`, which is not shipped; the RDM names the same dev path. The engine default diffuse (`default_model_diffuse_0.dds`) is 4x4 white.
- NOT A BUG: holes in the Simplelife 1 tractor. Its diffuse alpha is a smooth greyscale mask; 25% of the mesh's UV samples are < 0.3. model_common.fxh:374 `AlphaTest(Diffuse.a, ALPHA_REF)` with ALPHA_REF 0.3 hard-coded (model_materials.fxh), and GammaToLinear keeps alpha, so the game cuts the same texels. Skin bindings verified: tractor -> SKN joints, driver -> Bip01.
- AS DESIGNED: Heavy 06 plays its idle sequence 1000 (0.33 s clips; only part5 moves). The motion is in work sequence 3000 (29.7 s), which the sequence picker offers.
- CHANGED (user choice): the viewer opens a CFG on its looped work sequence instead of the idle (Heavy 06's idle runs 0.33 s clips and barely moves). Work = 1800 id 3000, 117 action 15 `Work` (top byte, sequence_action.lua). Defaults changed: 1800 509 CFGs (all 1000 -> 3000: production buildings); 117 414 (buildings, flags, and character/crowd units whose Work sequence loops). One-shot work sequences keep idle. Visibility gates follow the playing sequence, so working-only parts (field water, bath water) now show.
- GAP (not drawn): CFG particle effects (smoke, sparks). The viewer only marks emitters with overlay arrows (Display > Overlays); there is no .rdp particle renderer.

### Anno 1800 particle effects (.rdp) rendered in the viewer

User report: Heavy 06 'missing effects'; the viewer drew emitter arrows only.

- Format: an `.rdp` is a finished simulation stored tick by tick (per particle: first/last frame, material; per tick: position quantized to the Center/Extents box, three angle bytes, three scale bytes of MaxScale, BGRA colour), not emitter rules. Header and materials are short-closed XML, arrays `CDATA[` + u32 length. Ported from anno-editor `formats/src/rdp.rs` (byte-exact round trip there).
- Measured over all 1800 `.rdp`: 307 parse, 0 refused; 8 frames each sampled with every value finite. 138 looped, 169 one-shot; 143 lit, 164 unlit. Materials: 374 face the camera (ViewAligned 1), 96 keep their own turn (0), none upright (2); 199 additive, 271 covering; 147 flipbooks played once over the particle's life (MovieFPS 0), none looping (MovieFPS > 0), 323 atlas crops; 221 with ColorBoost; 22 refractive/wave/churn (no colour); 30 volume lines; no albedo/emissive ramps (117 only). Every drawn material has a texture that ships. Slowest frame: fireworks_basic_lux (15,541 particles) 25 ms in Python.
- Shader (data/shaders/fx/particle.fx, functions_particle.fxh, defines.fxh): ColorBoost multiplier 1 + (0.07 b)^2.2; own-turn quads fade by saturate(8 dot(n, view)^2); vertices under alpha 0.02 dropped; flipbook age scaled by (1 - 1/frames); additive brightness (0.7 + 1.0) x colour with SRC_ALPHA/ONE, covering SRC_ALPHA/INV_SRC_ALPHA, depth test on, depth write off, no culling.
- Flipbook frame count is the shipped sheet's width // height: light smoke 3328x256 = 13 frames, but the 2048-wide preview copy (2048x158) gave 12. The pass uses the source size.
- CFGs: 1,402 1800 CFGs place 5,869 particle entries. 27,767 sequences: 306 set DisableEffects, 616 start particles with 2,515 Type-1 track elements. 207 entries hang on a joint (BONELINK_TRANSFORM with BoneID); they follow the host joint's pose. Across every sequence of the 83 CFGs holding them: 267 running entries resolve, 830 are hidden by the sequence, 12 do not (old airships' destruction-hull explosion under 1000/2000; the hull is hidden and has no drawn twin). Effects on airship hulls that are hidden are not drawn (corrected 2026-12-24). Heavy 07 names BoneID 4/6 on a mesh with no skeleton. 21 named `.rdp` files do not ship (e.g. riot_torch, placement_effect_moon); 6 entries name no file.
- Heavy 06 (heavy_06.cfg): 30 entries. Sequence 3000 (work, raises 64): 20 run on their own clock (chimney smoke 01/02, steam, molten pots, sparks, welding), 10 entries hang on the molten pots (model 1 joints `part02_lil_c_*`, BoneID 0-8 and 14) and follow them: 30 emitters in all. Sequence 1000 (idle, DisableEffects 1, raises 32): all hidden by VISIBILITY_TRANSFORM 64. agriculture_03: 3 smoke_light_02_loop emitters under 3000. Real GL context: 21 batches, about 1,400 quads, no GL errors.
- Flipbook mixing: Heavy 06 at 6 s, 26 flipbook materials; 7,944 of 10,380 sprite vertices sit between two frames (mean mix 0.38). Mixing lowers the 30 fps frame-to-frame pixel change from 0.0445 to 0.0303 (worst 99.9th percentile 8 -> 3 levels).
- HDR effects (particle.fx psMain, functions.fxh GammaToLinear = pow 2.2, defines AMBIENT_FACTOR 0.7 / DIFFUSE_FACTOR 1.0, SPHERE_NORMAL_CURVATURE 0.8): Heavy 06 rendered through the full viewer in a real GL context; the HDR route matches the direct route to within 1 level on every channel with sprites off (game and forest light); effects change 1,866 of 480,000 pixels at 6 s (game light).
- Instanced sprites: Heavy 06 (30 emitters, 9 distinct effects, 30 distinct samples a frame since every placement has its own phase): GPU-built frame vs CPU-built frame max difference 1 level, 0 pixels over 2 (game and forest light); per-frame Python sprite work 37 -> 11.6 ms.
- GPU particle sampling: Heavy 06 frame with effects 1.64 ms (0.78 ms without); GPU-sampled frame vs CPU reference max 1 level, 0 pixels over 2 (game and forest light).
- Duplicate package textures (sha1 of embedded image bytes): Heavy 06 72 images / 12 distinct (386 MB / 63 MB encoded), dam_construction_state_combined_03 309 / 101 (755 / 209 MB), monument_01_05 98 / 47 (221 / 98 MB).
- rdm4-bin -t layout (real tool, heavy_06 part1 and dam parts with 1-4 textures, also fewer / more / repeated -t than materials): geometry bytes and JSON unchanged; first min(textures, materials) textures become image i (PNG, bytes depend on the DDS alone, padded buffer view appended in order), texture {sampler i, source i}, sampler {wrapS 10497, wrapT 10497}, material i baseColorTexture {index i, texCoord 0}. Geometry-only run + cached PNGs reproduces the parsed document and binary exactly in all 7 cases.
- Converted part sizes (Heavy 06 13 parts + dam_construction_state_combined_03 55 parts): 1124 MB of part GLBs, 99% image bytes, 254 MB once each image is stored once (part_cache); all 68 restore byte-identical. The rdm4 -t PNGs are written by DirectXTex (texconv) through TEMP: parallel rdm4 runs sharing one TEMP produce truncated / wrong PNGs, so each run needs its own (as _rdm_env does). Pillow's BC7 decode matches rdm4's pixels on all 28 distinct textures.
- Effect audit (tools/audits/audit_effects, 2026-12-10; both games **[Job 189, 2026-12-29: the old "126 skipped" count is stale; see `particles-and-effects.md:35` mark and "Job 189".]** with day and night counted since 2026-12-22, newer numbers in docs/shared/fixes/particles-and-effects.md, missing fire and lamps): all 307 .rdp parse; 1402 CFGs with own <Particles>, 5869 entries, strict XML count = app count in every CFG; no package reaches PARTICLE_CAP; packages: 6036 entries, 3642 emitters load, the rest are the sequence switching them off (COLOR_TRANSFORM alpha 459, VISIBILITY gates 560, another sequence's track 1193, DisableEffects 22) or real gaps: 126 refractive/wave-only effects (heat shimmer, ship wakes: draw no colour, not rendered), 8 bomb decals whose bombs_01_diff.psd is not shipped (only bombs_01_inner/outer_*.dds), 20 entries naming .rdp files the game does not ship (19 nowhere, riot_stones/riot_torch only under effects/particles/misc), 6 entries with no FileName. SelfOcclusion (117 effects, 3237 placements, 1011 CFGs) is drawn since 2026-12-10 by the shader formula (T_Occlusion data in 35 of them is never read by the game). Effect fields not drawn: volume lines LineType 1/2 with LineLength/LineTiling (21 effects, 192 placements; drawn as quads), particle normal maps NormalMapPath/MovieNormPath (7 effects, 148 placements); DoSort/Invincible/MaxScale read and unused. AlbedoRampPath/EmissiveRampPath never appear in 1800 data.
- Sequence audit rerun (same day): unchanged. The 152 'reader mismatch: model clips' rows are all empty <Animation> FileNames at the end of a model's list (no AnimationID shifts). 877 'AnimationID out of range' sit in 9 CFGs; 845 in concatenated scene CFGs (quest_areas, dam_camp_01/02) that list many objects' models in one <Models> and repeat their sequence sets (sequence 1000 x21 in dam_construction_site_2) without renumbering ModelID: game data, both readers agree.

### Animation clip Scale read as model size (Anno 1800 heavy_04 cannons)
- Cause: a MODEL/CLOTH block without its own <Transformer> fell back to the first <Scale> in the block. That is an ANIMATION clip's Scale, a playback speed: the engine plays clip time (local - StartTime) / Scale (ANNO1800-ANIMATION-SELECTION.md; anno-editor anim_sequences reads it the same way). heavy_04.cfg: cannons clip Scale 8 -> cannons drawn 8x, their clip translations (up to 2.5 m) pushed about 20 m off the footprint; press clip Scale 2 -> press 2x.
- Data: outside <Animations>, transformer-less model blocks carry no Position/Rotation/Scale/NonUniformScale tag in either game, so the engine places them at identity.
- Anno 1800: 7,927 CFGs, 20,827 model blocks, 5,689 without a Transformer; 377 CFGs (552 blocks) changed placement (e.g. cdlc10 resident fishing rods 0.5, dlc02 orchestra bows 0.7, cdlc12 crocodile 0.3).
- Anno 117: 19,444 CFGs, 28,680 model blocks, 13,637 without a Transformer; 45 CFGs (48 blocks) changed (e.g. wildlife/_old cat 0.1, bears 1.2, flag_anim_horizontal_var01 0.22).
- Fix: package_glb._without_animation_clips strips <Animations> before the flat read (logged as `animation clip Scale ignored as placement`, tag package).

### Every 1800 sequence and clip, app reader vs a strict engine-field reader (tools/audits/audit_sequences.py)
- Reader: the engine's SEQUENCE reader (ANNO1800-ANIMATION-SELECTION.md 2.1-2.3): a type-0 TrackElement picks the clip by ModelID (the MODEL in <Models>) and AnimationID (that model's own <Animations> list); ANIMATION holds only FileName, LoopCount and Scale (a clip-time divisor). The app's cfg_text.cfg_sequences / cfg_model_animation_entries follow it; the audit reads every CFG a second time as strict XML with the engine's defaults (Looped 1, Speed 1.0) and compares.
- 7,927 CFGs, 4,230 with sequences, 27,767 sequences. Elements: 32,306 animation, 5,342 attachment, 4,266 condition, 2,515 particle. Commonest ids: 1000 x2505, 0 x1931, 2000 x1600, 3000 x1182.
- Agreement: ids, Looped, length, raised conditions and every type-0 clip pick match in all 27,767 sequences. 152 model clip lists differ only by a trailing ANIMATION with an empty FileName, which the app drops; no element points at one, so no AnimationID shifts.
- Resolution: 31,426 of 32,306 type-0 elements reach a shipped clip that parses; 31,416 of those drive joints of their mesh. 877 elements in 9 quest/special CFGs (dam_camp x5, dam_construction_site_2, jail, nomad kontor, temple church) point at a MODEL with no <Animations> (engine and app both play nothing); 3 name dev clips that do not ship (test_data\...); heavy_02 small kettles (2) have no skeleton; animal_handler cattle clips name bip02 joints on a bip01 rig and boxes_planks_idle02 a single LOD2 track (8).
- Unused clips: 213 anim-folder clips (158 names) are named by no CFG and by no other text file (.fc .ifo .xml .prp ...), e.g. heavy_10_module_work01 (Oil Refinery's oil well), queen_airship airships_idle01/walk01. Nothing in 1800 reads them.
- Run time: 69 s for the CFG walk, 1.4 s for the orphan search over 16,378 text files (one bytes scan for name.rdm tokens per file instead of a 1,000-name regex alternation).

### Animation frame cost (rdm_skin pose)
- Measured on real data, a 19-resident package (largegroup.cfg; tourism_01_normal_f rig, 33 joints, f_resident_normal idle clips; 826-bone palette): the per-frame pose took 23.8 ms on the Tk main thread every animation tick, 83% in rdm_skin.mat_mul (sum() over a generator).
- Now 2.4 ms: mat_mul written out (6.4 -> 3.5 ms), still package parts reuse one cached bind pose (6.4 -> 5.6 ms before the next step), RdmAnimation.sample_track's dot/slerp/lerp written out (3.5 -> 2.4 ms). Poses agree with the old code within 4.4e-16 (Python 3.12+ sum() rounds with compensation); 6 of 13,216 uploaded float32 values moved by one float32 step.
- Not changed (files owned by another session): mesh_viewer schedules the next tick 33 ms after the work ends, and gl_viewer.set_bones repacks (0.5 ms) and reallocates the bone texture every frame.


## Sequence features, full read (2026-12-10)

Every SEQUENCE track element and every *_TRANSFORM of every shipped CFG (1800: 7,927 CFGs, 27,767 sequences; 117: 19,444 CFGs, 30,327 sequences).

| element | 1800 | 117 | what it is | viewer |
|---|---|---|---|---|
| type 0 (ModelID, AnimationID) | 32,306 | 31,938 | model clip | played |
| type 1 (ParticleID) | 2,515 | 950 | particle window | played |
| type 2 (Condition) | 4,266 | 14,335 | raises a bit while live | static union until 2026-12-10; particles now per frame |
| type 3 (GUID, ModelID, SkeletonID, BoneID, Looped) | 5,342 | 2,977 | sound event on a joint: 1800 4,862 resolve to Template Audio (rest not in assets.xml), 117 GUIDs appear only in assets.xml audio fields | not drawn (sound) |

Sequences whose raised bits change during the loop: 377 (1800), 807 (117). CFGs with such toggled bits: 250 (1800), 131 (117). What listens to the toggled bits:

| gate | 1800 | 117 |
|---|---|---|
| COLOR_TRANSFORM on PARTICLE | 245 | 25 |
| VISIBILITY_TRANSFORM on PARTICLE | 111 | 0 |
| VISIBILITY_TRANSFORM on LIGHT | 163 | 0 |
| COLOR_TRANSFORM on MODEL | 129 | 30 |
| VISIBILITY_TRANSFORM on MODEL | 72 | 122 |
| VISIBILITY_TRANSFORM on FILE | 69 | 260 |
| COLOR_TRANSFORM on FILE | 6 | 238 |
| COLOR / VISIBILITY on PROPCONTAINER | 51 / 40 | 0 |
| COLOR_TRANSFORM on LIGHT | 22 | 0 |
| VISIBILITY on CLOTH, RENDERFLAG on FILE, COLOR on DECAL | - | 51, 13, 2 |
| ANIMATION_TRANSFORM on MODEL | 8 | 0 |

Rule (anno-editor src/model/playback.rs, ColorStates/ColorRun): bits raised at t = OR of type-2 elements live at t; a COLOR_TRANSFORM blends linearly to the picked state over its Time. heavy_04 sequence 3000: sparks follow 256/128 (on 0.51-3.52 s, 5.02-8.90 s, ...), steam 512/1024 and 2048/4096. Particles are done (cfg_text.raised_at, ColorRun; particle_playback.live_tint); models, lights, props and files still use the static union.

Update 2026-12-10: models, props, child files and lights now follow the timeline too (cfg_text.condition_gate / GateRun; package annoGate; gl_viewer._lights_on). Colour gates on meshes and lights show above alpha 0.5 (meshes are not drawn half-transparent). The 4 factory_04 colour-changing gates are shown/hidden only; their colour is not applied.

## DAMAGE_TRANSFORM and conditional ANIMATION_TRANSFORM (1800, 2026-12-10)

| Entry | DAMAGE_TRANSFORM | Scale at damage 0 |
|---|---|---|
| PARTICLE | 563 | 0 on 534, 0.2 on 28 (pyro_ship_03), 1 on 1 |
| FILE (effect CFGs) | 25 | 0 |
| LIGHT | 21 | 0 |

ANIMATION_TRANSFORM with Conditions other than 0, checked against each CFG's default playing sequence: 68 run, 335 stop, and 95 are in CFGs without a sequence (kept running). 931 have Conditions 0. Engine gate sub_141cca420: Conditions 0 passes; otherwise it needs a bit shared with the object state.

## Anno 1800 cloth (CLOTH entries) simulated in the viewer (2026-12-10)

User report: every sail looks flat. Missing feature: CLOTH entries were drawn in bind pose.

- Engine: the motion is a CPU solver (CClothManager; ANNO1800-04-RDM-MESH-SKELETON.md section 8: Verlet, distance tether, constraint iterations, pins lerped to rest, 66 ms cap, global wind with sin/cos gusts). The game's own `data/shaders/fx/cloth.fx` reads the simulated `ClothSimVertex` (float3 position + packed normal/tangent/bitangent) from `cClothSimVertices` and transforms it by `cClothWorldMtx`; it computes no wind. `cClothRippleTex` (RIPPLES_ENABLED) only perturbs the pixel normal. So a vertex-shader wind formula would not be faithful; the viewer runs the solver.
- C4b on cloth meshes = per-vertex flags for the solver, first colour stream as stored: b0 >= 128 (or the colour white) pins the vertex, b2 126..129 / 255 marks the two sides of a rope ribbon (merged into a line), b1 >> 4 a group, b3 the damage level that tears the pin (anno-editor formats/src/cloth.rs, traced in the 117 exe). Checked in the 1800 exe (Anno1800.exe.bndb): colour decode sub_141c7ea10 is the same rule byte for byte (b0 bit 7 pins, white = b0..b2 255 drops group and merge; b0 bit 6 also marks up to two vertices that give a direction, unused here), step sub_141c850e0, Verlet sub_141c830a0, Jacobi pass sub_141cf0d80, apply sub_141c83590, wind sub_141d86930 (the global and local formulas match), reset sub_141c84da0. Two fixes from it: the step runs int(1.3^lod*3-1)-2 plain passes plus one measuring pass, so LOD 0 relaxes once per frame (not 3+1), and sub_141c830a0 rescales the rotated gravity and wind to their own length, so the placement scale does not touch forces.
- Scan (tools/dev/audit_cloth_1800.py, report reports/notes/cloth-1800.txt): 1,251 CLOTH entries in 415 1800 cfgs (the anno-editor port counts the same 1,251). Every mesh ships C4b, every mesh has at least one pin, none is pinned everywhere, 7 have rope lines, none is multi-mesh. Median 25 particles, max 768. Stepped 2 s at 30 fps under the 1800 Moderate ambient wind (WindStrength 1.111, WindDirection (1, 0)): 0 diverge, pins stay at rest, 1,209 move more than 1 mm. Step cost 0.07 ms median, 2.2 ms max (pure Python).
- AllowLocalWind is set on 1,209 of 1,251 entries (ships and buildings alike), so it does not mark ship sails; the per-instance flag (state bit 0x10000) is set while an object moves along a path (CPropertyWalking start `0x140dde2e0`, finish `0x140dddfe0`). The viewer shows standing objects, so it uses the ambient wind for all. (Until 2026-12-28; now a unit that shows its walking sequence blows by itself: cloth-and-plants.md, "Sails of what moves, Anno 1800".)
- FIXED: app/cloth_1800.py (solver), app/viewer_cloth.py (parts, clock, VBO ranges), gl_viewer.update_cloth (glBufferSubData). 1800 only then; 117 cloth moves since 2026-12-24 (cloth-and-plants.md). Clipper sails (clipper__sails_m01_01/03): 25 particles, 10 pins, 56 edges; up to 25-37 cm of motion over 3 s.
- FIXED: the viewer's C4b note on sails said "engine use unknown": the record had no cloth key. CLOTH entries now say "cloth pin flags" and draw two-sided even when the material names only a diffuse.
- Ripple normal texture: drawn since 2026-12-24, cloth-and-plants.md. Colliders (CollisionIndex): both games since 2026-12-25. Damage tearing (117): in Rust since 2026-12-26, see cloth-and-plants.md. Not reproduced: local wind (in 1800 only units that move have it; in 117 the files ask for it, see cloth-and-plants.md), one simulation shared by UniqueSimulation 0 instances. Finer levels near the camera: see docs/shared/fixes/cloth-and-plants.md, "Cloth levels".

## Model glow and DisableEffects (2026-12-12)

| Game | CFG GLOW_ENABLED material entries, day glow only | with a night map | CFGs whose default play sets DisableEffects and has glow |
|---|---|---|---|
| 1800 | 13,130 (all with cEmissiveColor) | 1,853 | 124 (260 day-glow materials) |
| 117 | 1,188 (all with cEmissiveColor) | 749 | 55 (53 day-glow materials) |

DisableEffects' only proven consumer is the model glow: instance bit 16 (1800 model_base.fxh:197-201, 117 functions_model.fxh:158-163), with glowFactor *= effectsEnabled before the night glow (1800 model_common.fxh:468-472, 117 :870-874).

## Animation clips (2026-12-12)

The animation container is read by `app/rdm_animation.py` (a port of anno-editor's `formats/src/rdm.rs`, which round-trips every shipped animation). To check it for *all* assets, a scratch Rust tool built against that crate dumped every animation file of both games, and the Python reader was compared with it: per-file digests over record durations/rates, track names and counts, key times and translations are **bit-identical** for 2,255 Anno 117 and 2,329 Anno 1800 files (2,257 / 2,329 inventory; the two 117 exceptions are mesh RDMs stored in an anim folder, `combat_run_banner_twohand_01.rdm` and `ship_01.rdm`, which both parsers reject as "no animation"). Sampled poses at 30% and 70% of every clip (155,486 117 / 119,106 1800 samples) agree within 1.2e-5 (rotation) and 2.4e-5 (translation).

| Count | Anno 1800 | Anno 117 |
|---|---|---|
| Animation RDM files | 2,329 (1,441 under `animation/anim/animations`, 888 elsewhere: `anims/`, `*_anim.rdm` beside models) | 2,257 (1,621 + 636; 2 are mesh stubs in an anim folder) |
| Files with several animation records | 23 | 11 |
| Distinct clips referenced by CFGs | 2,107 | 1,616 literal + 132 relocated clips (93 of them also referenced literally, 39 otherwise unreachable) = 1,655 distinct |
| References to a path the build moved or that never shipped | 3 (all `test_data` paths) | 510: 328 resolve to a same-name clip elsewhere, 182 stay missing |
| Sample rate (files) | 15 Hz 1,005, 30 Hz 408, others 28 | 15 Hz 1,614, others 7 (5/10/25/45/100) |

- Several records occur where several meshes have their own skeleton (a bear body plus 30 per-bone helper records, a wolf plus a `Bip01` helper, a scenario marker's pin and star, a hot-beam building's four beams). The game binds record 0 to a model's first skeleton and a later part's record by mesh name (anno-editor `rdm.rs` `part_record`); `rdm_animation` used to flatten them with the later records' duplicate names winning (the bear's body drove 30 helper tracks, the wolf took the helper's `Bip01`, the marker took the pin for the star). It now keeps `AnimationRecord`/`record_for` and builds `RdmAnimation.tracks` as the union of the records with record 0 winning a repeated name — the name-keyed viewer's equivalent of the engine's per-part rule, which keeps the later records' distinct tracks (the hot-beam building's four beams, a bike's wheels) and drops the helper duplicates (bear 31 tracks instead of 60, wolf 34 instead of 35, marker 4 instead of 8).
- A CFG can keep naming the artist's folder after the build moved the clip (`animations/lean/combat/pretorian_cavalry...` -> `animations/normal/cavalry/...`, `roman/units/wildlife/swan/...` -> `library/wildlife/birds/swan/...`, source `.fbx` -> shipped `.rdm`). The browser's `_load_cfg_clip` resolves such a reference by file name through `GameArchive.pick_relocated` (closest unambiguous folder only), which is what made 328 otherwise dead references animate; 182 remain genuinely unshipped.
- A mesh can have several skeleton parts: each mesh record names a skeleton record, and a part's joint indices restart at 0 (anno-editor `rdm.rs` mesh loop + `Skeleton::read_part`; 117 horse body/tail/mane, 1800 chairs, scenario markers, the pumpkin lift [4, 10]). `rdm_animation.skeleton_joints` used to read the first part only; it now concatenates every part (parents rebased), which is what the animation browser's rig matching and the audits compare a clip's tracks against.
- `python -m tools.audits.audit_sequences <117|1800>` resolves clips the same way and reports every reference, skeleton binding and reader disagreement. 1800: 27,767 sequences, 32,306 type-0 elements, 31,426 resolve to a parsed clip, 31,416 drive their mesh's joints, 8 name another rig, 2 model meshes and 3 clips are not shipped, 877 AnimationID references land in empty trailing ANIMATION entries (the 152 "reader mismatch: model clips" rows are the same entries). 117: 19,059 of 19,444 CFGs parse as XML after its exporter suffixes are normalized (385 hold truncated byte fields; the app's regex reader still reads them), 27,844 sequences, 29,074 type-0 elements, 28,996 resolve (99.7%); 21,906 of those sit on a MODEL that names a child .cfg (the strict audit cannot follow it, the app walks the child CFG), so of the 7,168 checkable elements 6,941 (96.8%) drive their mesh's joints. The remaining rows are data, not reader, problems: 25 references to unshipped files, 126 model meshes missing (`fp_retextured_units`), 20 clips naming another rig (the `_old` elephant/cattle variants), 17 AnimationID and 36 ModelID out of range.



## Object sounds (2026-12-12)

Sound is started two ways: by a CFG sequence's TrackElement Type 3 (an Audio asset GUID at a time, see the TrackElement table above) and by the asset's SoundEmitter in assets.xml. .fc / .ifo / .prp files name no sound. Chain: SoundEmitter/ActiveSounds/Item/Sound -> Audio asset -> WwiseStandard/WwiseID (event id) -> soundbanksinfo.json bank -> HIRC graph -> media (in the bank or a loose <id>.wem).

Anno 117 keeps its Audio assets apart from assets.xml, in `data/base/config/export/audio_generated.xml` (17,202 named assets, 16,448 with a WwiseID), and names the active-loop kind **OBJ_Active**, not 1800's **ActiveSounds**: Anno117.exe has no `ActiveSounds` string, and its SoundEmitter reader `sub_142841a70` reads `OBJ_Active` beside ConstructionSounds, OBJ_Select, OBJ_DestroyOrKill, ... A CFG reaches its sounds through the asset that builds it, as in 1800; the engine reads 117's CFGs from `shared/` while assets.xml names `data/`, so both spellings resolve to the same asset.

| Count | Anno 1800 | Anno 117 |
|---|---|---|
| Audio assets with a WwiseID | 23,696 | 16,448 in audio_generated.xml (694 referenced by a SoundEmitter, 693 resolve) |
| SoundEmitter assets with sounds | 4,280 | 926: OBJ_Active 573, ConstructionSounds 486, MultiplayerBuildingSounds 470, OBJ_Select 198, OBJ_SelfDestroy 393, OBJ_DestroyOrKill 375, IncidentSounds 75, UnitSounds 34, ... (no ActiveSounds) |
| CFGs linked to an asset / reaching the active rule | 5,284 / 901 | 6,751 / 1,084 |
| Distinct active events (all found in a loaded bank) | 446 | 335 (5 play no voice) |
| Banks (HIRC version) | 50 at v0x87, 2 at v0x84 (init.bnk, 1394120207), 1 at v0x86 (2687330899) | 19 at v0xAC; 6 loaded (2 root + the 4 en_us banks, 146,173 HIRC objects, 11,738 media) |
| Loose .wem | 70,997 | 69,044 |
| HIRC objects | 59,327 sounds, 23,719 actions, 22,839 events, 11,336 RanSeq, 4,876 layers, 421 switches, 1,635 actor mixers | parsed by wwise_bank's v172 layout (objects/media above); links across the 6 banks by `link_v172` |

Nodes reached from the 446 ActiveSounds events (1800): 10,287 voices (10,283 in-bank, 4 streamed; 247 loop forever, 10,040 play once), 1,753 random/sequence containers (most common: trigger rate, continuous, random, infinite loop: 1,142), 1,445 layer/switch containers. Media: 7,033 distinct (7,004 Vorbis, 1 PCM, 28 Silence plugin). Not played: 31 Seek actions, 3 of type 0x1204, 1 of 0x1303, about 10 switches whose default plays nothing.

Nodes reached from the 335 OBJ_Active events (117): 41,890 voices, median 42 per event, max 458, all in random/sequence and layer containers; a building loop is a rich layered ambience (warehouse `evt_bld_rom_log_warehouse_lp_start`, event 3078204891: 375 voices in 8 layers and 62 containers, of which a 20 s pass starts 34). Media: 5,420 distinct for those events. Not played: 119 actions of type 0x1E03, a few switches whose default plays nothing; 7 of 400 sampled media are not shipped at all and stay silent.

Decoder check (1800): 598 Vorbis codebooks in Anno1800.exe (pointer table at file offset 0x5E600F0). 27 media ship as both Vorbis and PCM; decoded against their PCM twin: lag 0, gain 0.966-1.017, SNR 8.6-23.5 dB. All 7,001 in-bank Vorbis media of the ActiveSounds events: 1,622,374 packets (23,895 s of audio), none with unread bits, an early end or a short length.

Decoder check (117): 598 Vorbis codebooks in Anno117.exe (same packed books, pointer table at file offset 0x6BADE70). 400 media of the OBJ_Active events (1,775.9 s of audio): 393 decode with no unread tail and no early end, 7 are not in the archives at all. The 117 .wem header is the same Wwise Vorbis one as 1800. Decoding runs ~15x realtime in pure Python, so a building loop decodes its media on first use instead of up front.
- GAP: 117 coliseum_crowd.cfg models (residents fp_retextured_units/*.rdm, 6 files) are not in any archive; the crowd cannot be drawn.
- LIGHTING 117: LightColor is the same placeholder in every region; the engine's sun is SunIrradiance x SunStrength x T / pi: roman (4.27, 3.77, 3.08), celtic (4.03, 3.57, 2.92), egypt (15.3, 13.1, 8.4). Sky ambient (x0.7 NoRTAmbientFactor) up/down roman (0.16, 0.33, 0.64)/(0.39, 0.34, 0.28). MaxSunElevation is a sine: 40.1 deg.
- LIGHTING 1800: moderate_01 SunAO 0.13, SpecOcclusionIntensity 0.75, diffuse cube panorama_noon_diffuse.dds faces +X (0.317,0.393,0.429) -X (0.254,0.324,0.376) +Y (0.326,0.448,0.570) -Y (0.194,0.200,0.150) +Z (0.377,0.465,0.499) -Z (0.225,0.287,0.333).

## Animation track binding (1800, engine-proven 2026-12-15)
- Anno1800.exe sub_1423a90e0 binds a clip's tracks to skeleton joints by exact joint name (std::map of names, byte compare sub_14004e920). No index fallback.
- Data consequence: dlc06 african_cattle_01 (Bip01 joints) with cattle_idle_01_rework (Bip02 tracks) drives 0 of 27 joints, so the cow is static in game as well.

## Clipless feedback sequences (2026-12-15)
- Feedback actors on rigid models (e.g. 1800 heavy_colony01_module_fountain_01.cfg) play condition-only SEQUENCEs with no skeletal clip; sequence 1000 there is 1.0 s (condition 0), 3000 4.89 s (bit 32), 3001 6.723 s (bits 128/256). Their length is the end of the last track element, as for any sequence.
- Sweep: 1800 has 2015 CFGs with an .fc beside them, 117 has 1283.

## 117 feedback actors without assets (2026-12-15)
- .fc files reference actor GUIDs 31687, 29573, 52920 and 117775, which no shipped 117 XML defines (assets.xml has none of them). Buildings: warehouse_tier02/03, warehouse_03_marsh, military_ropes, coliseum, irrigation_channel_single_01.

## Malformed shipped .fc (2026-12-15)
- 1800 data/dlc12/graphics/buildings/monument/dam/dam_construction_state_01.fc: one stray 0x01 byte after a </y> outside any CDATA block. The data/eoy21 copy of the same name is clean.

## Walk movement fields (2026-12-15)
- 1800 properties.xml Walking defaults: Acceleration 3, Deceleration 6, TurnRadius 3, TurnDeceleration 0.6, TurnAroundRadius 2, TurnSpeed 90, TurnSpeedInPlace 45, TurnMovement 100, ForwardSpeed 1.
- 117 properties.xml Movement: BaseSpeed 1, Acceleration 3, Deceleration 6, TurnCornerRadius 3, TurnDecelerationFactor 0.6, RotationSpeed 90, SpotTurnRotationSpeed 45, TurnAroundCircleRadius 2, RotateWhileMovingFactor 100, CornerJumpingDistance90DegreeAngle 1.

## 1800 Wwise mixing buses (2026-12-15)

- The Init bank is data/sound/generatedsoundbanks/windows/1355168291.bnk (v0x87, 216 Bus objects); the manifest names it "Init". The loose init.bnk (v0x84, 190 buses), 1394120207.bnk (v0x84) and 2687330899.bnk (v0x86) are stale builds not in soundbanksinfo.json.
- Every one of the 111,812 Sound objects in the 55 v0x87 banks reaches an Init bus through its OverrideBusId. Bus chain dB (Volume + BusVolume to the master): 0 for 59,232, +33 for 21,063, +21 for 10,141, -2 for 3,612, +43 for 3,392, +38 for 2,880; buses run from -45 to +22 dB each.
- Building mixes with the buses, 0 dB viewer gain, 30 s: -41..-17 dBFS RMS, -18..+5.5 dBFS peak (18 .cfg; the airship hangar, palace, ruins and dance floor reach full scale).

## 117 coliseum_crowd.cfg (2026-12-15)

- Orphan CFG: nothing in the archives references it, and its 6 resident meshes (folder fp_retextured_units, which ships no files at all) are absent; 192 of its 220 referenced files ship.

## Decals their own steps hide (2026-12-22)

- 117: 19 of 4,311 shipped decals (15 by VISIBILITY_TRANSFORM 32, for example crocodile_01; 4 by COLOR_TRANSFORM alpha 0).
- 1800: 241 of 3,573 (232 need 0x10000000, on the park_colony01 tiles, and were drawn over the intact 0x8000000 decal; 9 need 0x4000000, on fields).
- Decals with a gate their own sequences toggle: 117: 2 (impact_ground_big_01, impact_sand_big_01); 1800: none.
- FILE entries that bring decals in: 117: 723, 1800: 696. None of them is gated, moved or hung on a bone.

## What our search for a named file answers, and what the games do (2026-12-26)

`Game::pick` (`rust/files/src/game.rs`) took a name that a file says and tried one step after the other until something shipped answered. Most steps were guesses. Here is what
each one answers and which of them a game does itself. **Counted:** every name in the `.cfg`, `.prp` and `.rdp` files that a game loads (1800: 11,639 files; 117: 13,210, of a `.cfg` with
a copy under `shared/` only the copy) against all shipped names (443,854 and 432,820; names that the archives mark as deleted, flag 8, do not count). A number triple is references / different names / files that say them.

| Step | Anno 1800 | Anno 117 | What the game does | In our search |
|---|---|---|---|---|
| the name itself | models 57,784, props 55,683, `.cfg` 12,878, `.rdp` 5,843, pictures 5 | models 131,827, `.cfg` 37,560, `.rdp` 12,603, pictures 3,434 | that | stays |
| a picture: `_0.dds` for its ending | 126,703 / 9,430 / 6,738 | 396,365 / 20,602 / 11,617 | 1800: `%ls_%u.dds`, `0x141ec11f0`, number 0 at `0x141ebd3c5`. 117: made in `0x142607f30` (protected), asked for at `0x1426040d3` | stays |
| `.fbx`: the `.rdm` | none is named | 123,336 / 2,174 / 3,664 | 117: `ANNO117-MODEL-RESOLVER.md` 1 | stays, 117 |
| `data/`: the copy under `shared/` | 0 | 5 / 2 / 4, all `.cfg` | 117: `0x1425572ad` to `0x14255738a`, only for `.cfg` | stays, `.cfg` of 117 |
| another level of a mesh | 35 / 5 / 9 | 4 / 4 / 4 | both: `mesh_levels.rs` (job 31) | as the games do it |
| the folder `rdm` added | 0 | 3 / 3 / 3 | no: `ANNO117-MODEL-RESOLVER.md` 2 | goes |
| a space in the name | 0 | 7 / 7 / 2 | UNKNOWN, see below | 117 only, INFERRED |
| a skin: the same file without the skin | 0 | 181 / 21 / 16 | no, see below | goes |
| the folder of another people | 0 | 86 / 52 / 7 | no: job 30, `data-loading-speed.md` | goes |
| `data/graphics` for `data/base/graphics` | 0 | 0, and 11 / 2 / 1 in `assets.xml` | not looked up, see below | goes |
| `shared/base/graphics`, `shared/` to `data/`, `_1.dds`, `_2.dds`, `.dds`, `_0.rdm`, `.max` | 0 | 0 | 1800: a name that ends in `_0.dds`, `_1.dds` or `_2.dds` gives nothing (`0x141ebd2b4`, `0x141ebd30b`, `0x141ebd35e`) | goes |

Not answered by any step: 1800 171 / 69 / 90 pictures, 50 / 44 / 32 models, 102 / 19 / 25 props, 19 / 9 / 12 `.cfg`, 21 / 19 / 15 `.rdp`; 117 1,467 / 311 / 524 pictures, 713 / 312 / 208 models,
56 / 11 / 56 props, 7,555 / 107 / 1,427 `.cfg`, 5 / 1 / 5 `.rdp`. The settings files (12,795 and 8,356 names) and the names in the two exes need none of the steps either, but for the eleven above.

- **A name in Anno 1800 (PROVEN, `0x141ebca50`, plain code, read whole).** It is made small, `\` becomes `/` (`0x141ebcb46`), a `/` at its start is cut (`0x145050418`) unless there are two (`0x14505042c`). A name with
  `//ubisoft.org` or `Anno7` in it gives no picture (`0x141ebced2`, `0x141ebcf0c`). Then comes `<name without its ending>_<level>.dds`, and if no level is shipped the name as it is (`0x141ec17ac`). No rule for skins, spaces or folders.
- **A name in Anno 117:** `docs/anno117/engine/resources/ANNO117-TEXTURE-RESOLVER.md`, 2.4.
- **Skins of Anno 117 (from the shipped files).** All 181 are `cDyeMask`, the mask that says where a ship gets the colour of its owner. Skins 01 and 02 ship a byte for byte equal copy of the mask
  of the plain ship (`flagship_01_back_module_dye_0.dds`): needless, if the game looked there itself. In 163 of the 181 the switch beside the name is off (`DYE_MASK_ENABLED` 0), so nothing
  is read. In 18 it is on: the white flagship (`skin_05_white`, `front_m_01.cfg`, `back_m_01.cfg`, `middle_m_01.cfg`, four masks). It gets no colour of its owner there.
- **Spaces in Anno 117 (UNKNOWN).** Of 128,502 shipped pictures none has a space in its name; `.cfg` files say 16 such names, and none of them is shipped as said. Two `__` side by side stay as they are (24
  shipped). `egypt_material _49_statue_06_diff.tga` and five more of `grecco_roman_ornament_1x1_statue_06.cfg` (asset 182477, a statue of the Hall of Fame) are shipped as `egypt_material_49_...`, and
  no other file names those; `egypt_material _50_...` of the same file is not shipped at all. `red mud_diff.psd` of `hippodrome_ground_construction.cfg` is `red_mud_diff_0.dds`, which
  `hippodrome_stage_0.cfg` names too. Either the game changes the name (in `0x142607f30`, protected), or these parts have no picture in the game. In Anno 1800
  the one picture with a space (`cargo_carriage_04b_horse_diff (1)_0.dds`) is marked as deleted: of its 161,540 pictures none has one either.
- **`data/graphics` in the settings of Anno 117:** ten assets of kind InfoLayerIcon name `infolayer_a7_marker_quest_minor_01.cfg` and one `expedition_return_a7.cfg` by the old folder. Two other assets name
  the same two files by the right one (501009, 40101). Our program looks up no picture or model that way: nothing changes on screen.

## Anno 117: tags of the `.cfg` files the app does not use (2026-12-24)

Every tag in the 34,483 readable files of 117 was compared with what the app reads (12,764 tags, no file failed; tables in `logs/crosscheck`). These are the ones left out in `.cfg` files, with the reason. Addresses: analysed Anno117.exe.

Change nothing one can see on one asset, checked in the data or the code:

- `LineSize` (1 in all 603 CLOTH entries), `TexCoords.z` (1 in all 4,311 decals, `0x142329e70`), `TrackID` (`0x1424d6b50`), `Vegetation`, `PresetName`, `Experimental`.
- `SimplygonFlags`, `MeshCenter`, `MeshExtent`, `MeshRadius` (`0x1424d3b40`): for the game's own tools and culling. `Mass`, `Density`, `Drag`: physics.
- `DelayFadeOut` (PARTICLE): an effect fades three times as far from the camera (`0x1424c5690`). `DamageTearingEnabled` (14 of 603 cloths): torn sails of damaged ships.
- `EffectRestartOffset` (sequence, 4 of 30,327 set; reader `0x14aa582a0`).

Read by the engine, use not decoded (UNKNOWN):

- MODEL (reader `0x1424bd470`, flags at +0x192): `IgnoreRuinState` (235 models, bit 1) and `IsBoneLinkAnchor` (325, bit 3; every one of these models is named by a BONELINK step of its file, and `0x1424d3370` sets the bit by itself; INFERRED: keep the bones of a model something hangs on). `EntitiesFileName` (+0x100).
- Materials: `DepthScale`, the `Detail*` tags, `ComplexLighting` (3 materials), `NumBonesPerVertex`, `GenerateGrassOnDecal`. (`OnStreets` is found since 2026-12-26: which picture on the ground lies on which, `ANNO117-OPTIMIZATION-MAP.md` 3.4.)
- PARTICLE: `AlwaysVisible` (+0x100). `VolumeBlended` and `VolumeBlendOpaquePass` (12 and 2 of 7,962) choose a pass of their own, which the app does not have (particles-and-effects.md).
- DAYNIGHT `ApplyRandomOffset` (found 2026-12-27: `ANNO117-05-CONFIG.md`, 107.5); COLOR `ApplyAlways` (1 in 3,069 of 3,106, `0x14231dbc0`).
- Decals baked into the terrain (146, reader `0x1423f6d70`): `cGlossTex` (10), `cDisplacementCeil`, `cDisplacementFloor`.
