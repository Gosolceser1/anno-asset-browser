# ANNO 117 — cloth (Anno117.exe + the 117 archive)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. The effect — PROVEN (shipped `data/shaders/fx/cloth.fx`, 39,220 B)](#1-the-effect--proven-shipped-datashadersfxclothfx-39220-b)
- [2. The cloth inputs — PROVEN from the shader](#2-the-cloth-inputs--proven-from-the-shader)
- [3. What Anno117.exe says — PROVEN strings, references UNKNOWN](#3-what-anno117exe-says--proven-strings-references-unknown)
- [4. Viewer status (2026-12-26)](#4-viewer-status-2026-12-26)
- [6. UNKNOWN (tried)](#6-unknown-tried)
- [7. Next steps](#7-next-steps)
- [Logo of the owner (2026-12-26)](#logo-of-the-owner-2026-12-26)
- [Cloth half gone by distance (job 48, 2026-12-27, installed exe + shipped cloth.fx)](#cloth-half-gone-by-distance-job-48-2026-12-27-installed-exe--shipped-clothfx)
<!-- contents: end -->

> **Older build.** Addresses here are those of the Anno 117 exe with SHA-256 `12C74B5C...`, unless marked *installed*; `tools/Anno117.exe` and its database in this text mean that one too. Since 2026-12-25 `tools/Anno117.exe` in this project is the installed game (`4FCB96B3...`): look the code up again there before you use an address (AGENTS.md, section 7).

> **Evidence-base correction (2026-12-05; supersedes the 2026-11-30 "packed exe" note).** `Anno117.exe` is **not**
> packed in the sense that note claimed: Binary Ninja's view (view_1, `tools/Anno117.exe.bndb`) is the same file at
> the same addresses (BN reads `CEngineSettings` at `0x14555f918`, the address the PE section table gives). The
> `cClothSimVertices` "BN" address `0x1451e9ee0` quoted below is the string's **Anno 1800** address; in 117 the same
> string is at `0x145588880` (PROVEN, both read back 2026-12-05; table
> `research/anno117/engine/tables/ANNO117-STRING-VA-CROSSCHECK.tsv`). The exe is protected at its entry and its
> section names are non-standard (`docs/anno117/engine/ANNO117-ENGINE-MAP.md` §1-§2), but file, BN and instruction
> addresses are one address space; byte-scan VAs computed with the PE section table are valid.


Game: **Anno 117 - Pax Romana**. Anno 117 only. Labels: **PROVEN**, **INFERRED**, **UNKNOWN**.

## 1. The effect — PROVEN (shipped `data/shaders/fx/cloth.fx`, 39,220 B)

117 ships one cloth effect with **seven techniques**:

| technique | pixel entry | target family |
|---|---|---|
| `ClothDeferred` | `psClothDeferred` | GBuffer (deferred) |
| `ClothForward` | `psClothForward` | `RTT_DEFAULT` |
| `ClothForwardPreZ` | `psClothForwardPreZ` | `PSOutForwardPreZ` |
| `ClothTransparent` | `psClothTransparent` | `RTT_DEFAULT` |
| `ClothReflection` | `psClothReflection` | reflection target |
| `ClothShadow` | `psClothShadow` | shadow target |
| `ClothLine` | `psClothLine` | `RTT_DEFAULT` (geometry-shader line path) |

Source head defines: `BRDF_SHADOW`, `DISABLE_SSAO_SAMPLING` (and a commented
`DISABLE_CLUSTERED_SHADING`); vertex data layout `VERTEXDATA_LAYOUT T2h_T2h`.

## 2. The cloth inputs — PROVEN from the shader

```
uint4    clothConstant  = cClothConstant[instanceID];      // per instance
float4x4 currWorldMtx   = cCurrClothWorldMtx[instanceID];  // this frame
float4x4 lastWorldMtx   = cLastClothWorldMtx[instanceID];  // previous frame (motion vectors)
uint     vtxDataOffset  = GetVertexDataOffset(clothConstant) + vertexID;
ClothSimVertex vtx      = cClothSimVertices[vtxDataOffset];
```

`GetVertexDataOffset` is PROVEN as `clothConstant.w & ((1 << 19) - 1)` — a **19-bit vertex-data offset**
(bits 0..18 of the constant's `w` lane). `GetObjectColor` reads the same `uint4`; how the other 13 bits of
`w` (and the `x/y/z` lanes) are packed is partly **UNKNOWN** (see "Tearing by damage" below for the damage
nibble of `x`, which is now PROVEN). The shader's own comment points at
`CClothConfig::ApplyRenderProperties()` and its "big ASCII-pictured comment about the packing", but that
class/method name does not appear in the 117 executable's string table (stripped), so the packing must
come from the code, not the name.

`ClothSimVertex` fields used (PROVEN by the unpack calls): `Position` (float3), `Normal` and `Tangent`
packed uints (unpacked with `UnpackFloat3FromUint`). The structure's **stride/padding** is not stated in
the shader — UNKNOWN; the 1800 `cClothSimVertex` layout is not reused.

Two matrix arrays (current + last) are the 117 difference from 1800's single `cClothWorldMtx`: the cloth
pass writes motion vectors.

Ripples (`#ifdef RIPPLES_ENABLED`): `cClothRippleTex` sampled twice at `input.RippleCoord.xy/zw`, and
`cClothRipple.z` is the commented-out parallax factor.

## 3. What Anno117.exe says — PROVEN strings, references UNKNOWN

| name | VA | code refs |
|---|---|---|
| `cClothSimVertices` (ASCII) | `0x145588880` | none found (direct `lea`/`mov` scan of all sections) |
| `ClothSimVertex` (ASCII, 5 strings) | `0x145588993`, `0x1455889c3`, `0x145588a03`, `0x145588a1b`, … | none found |
| `CClothConfig`, `ApplyRenderProperties`, `cClothConstant` | — | **not present** in the string table (0 occurrences) |

The strings are PROVEN present at those `.udata` addresses (BN read 2026-12-05); the earlier quote of
`0x1451e9ee0` was the Anno 1800 address of `cClothSimVertices`. A missing string xref is not evidence of absence of
the binding: the effect parameter names are resolved through the effect's own RDEF/parameter list at bind time (the
same mechanism proven for the sky pass in `ANNO117-SKY-CUBE.md` §3: `sub_1424e8af0(renderer, name)` walks the
name-keyed resource vectors). The cloth **sim step** (who fills `cClothSimVertices`, the constant `uint4` and the two
matrix arrays) is **UNKNOWN**: no producer was found by name, and the next attempt must find it from the effect's
buffer creation (a structured buffer of `ClothSimVertex`) or from the packing arithmetic (`& 0x7FFFF`, the 19-bit
shift).

## 4. Viewer status (2026-12-26)

- `rust/app` moves the cloth of Anno 117 on the processor: rules `rust/files/src/cloth/rules_117.rs` and `sails_117.rs`, steps
  `rust/cloth/src/moving.rs`, drawing `rust/app/src/cloth/`. Label: CLOSE. It is a twin of the Python solver; how the game's own
  program moves cloth is still UNKNOWN (section 5).
- Compared with Python: 5 cloths (2 flags, 1 sail, 2 sun sails with ropes) after 2 to 3 s in the same wind, largest difference
  under 0.001 mm. Seen in pictures without a window: `flagship_01.cfg`, `sunsail_shape02.cfg`, and `flagpole_01.cfg` also in an
  earthquake and a storm.
- NOT DRAWN: the banner of `onager_stationary.cfg` (its
  BONELINK names the hash 2703841893, FNV-1a of "Root", but the shipped mesh has no skeleton. Python leaves it where its own steps put
  it. Anno 1800 takes the place of the model then (PROVEN there, 0x141c907f0); for 117 UNKNOWN: 0x14a306d50 is protected code and
  0x1424b5880 is another function in the build of 2026-12) and the cloth of the onager as a gun. Rechecked 2026-12-26 in the installed
  exe: `0x14a3058b9..` (which holds `0x14a306d50`) is obfuscated/protected code; `0x1424b5780` (now containing the old `0x1424b5880`)
  is a record/hash helper, not the bone pose. No readable 117 branch for a missing skeleton/bone was found yet; the job stays open and
  blocked on protected code (do not guess the 1800 fallback into 117).
- What stood here before was about the old viewer (`Dx12Viewer`), which is not in this project.

**Built in the Rust program (2026-12-26):** torn and darkened cloth by `Shown::cloth_damage`, 0 to 1 (`files/src/torn_cloth_117.rs` reads the four numbers from
`cloth.fx`; 0 draws as before), and the sheen at the edge of cloth (`files/src/cloth_sheen.rs`: power and share from the shader of each game).

## 5. Tearing by damage (2026-12-26) — PROVEN in the installed `Anno117.exe`

The damage byte is **hit points left**, not a render-condition bit: the health property of the object
(`CPropertyHealth`) writes its render property 0x193 `"Damage"` byte, which becomes `clothConstant.x` bits
28..31 and is turned into darkened albedo and alpha-test holes by `cloth.fx`. The condition mask that goes
to the same render record at `+0x3C` (`ANNO117-OBJECT-CONDITION-BITS.md`) is the separate field `+0x14`
of the same property 0x193.

1. **Health to the `"Damage"` byte.**
   - Health fields: `CPropertyHealth::SetHitpoints` `0x14372d800` clamps the new hit points to the maximum
     at `0x14372d8f6` (`mov ecx, dword [rsi+0x60]`, max) and `0x14372d90e` (`cmovg`), stores them at
     `0x14372d914` (`mov dword [rsi+0x5C], eax`); `[health+0x5C]` is current hit points, `[health+0x60]`
     is maximum hit points (both dwords).
   - `CPropertyHealth::OnHitpointsChanged` `0x143730280` (called from `SetHitpoints` at `0x14372d924`, and
     from `Heal`, `AddDamage`, `SetMaximumHitpoints`, `UpdateMaximumHitpoints` through it) gets the
     object's property 0x193 at `0x1437304da` (`BA 93 01 00 00` `mov edx, 193h`; `r8b=1`; virtual
     `[rax+0x10]`) into `rdi`. If it exists:
     - `0x143730504` `41 8B 06` loads `[rsi+0x60]` (max) into `eax`; if zero, `xmm0 = 0`, else
       `0x143730513` `C5 F2 2A 4E 5C` (`vcvtsi2ss` current `[rsi+0x5C]`), `0x143730518` `C5 FA 2A C0`
       (`vcvtsi2ss` max), `0x14373051c` `C5 F2 5E C0` (`vdivss`) gives `xmm0 = hp / max`.
     - `0x143730520` `C5 C2 5C C0` `vsubss xmm0, 1.0, xmm0` (1.0 at `0x146323cb0`);
     - `0x143730524` `C5 FA 59 05 14 40 BF 02` `vmulss xmm0, xmm0, [0x146324540]` (255.0f);
     - `0x14373052c` `C5 FA 2C D0` `vcvttss2si edx, xmm0` (truncate to integer);
     - `0x143730533` `E8 08 C3 02 00` calls `0x14375c840` with `rcx = property 0x193`, `edx = damage`.
     - Formula: `damage = trunc((1 - hitpoints / maxhitpoints) * 255.0f)` (single precision); if max is 0
       the share is 0 and the result is 255. With hp clamped to `0..max`, damage is `0` at full health
       and `255` at zero hit points.
   - `0x14375c840` `E9 BB 9B 91 0C` jumps to `0x150076400`. It only writes when the byte changes:
     `0x150076418` `38 51 31` `cmp byte [rcx+0x31], dl`; `0x150076421` `88 51 31`
     `mov byte [rcx+0x31], dl`. So property 0x193 `+0x31` is the render property named `"Damage"`
     (`0x14375d0f8` `48 8D 05 61 4B EE 01` `lea rax,[0x145641c60]` `"Damage"`, stored to `rdi+0x31` by
     `0x14375d10a` `4C 8D 47 31` / `0x14375d134`; the second serializer does the same at
     `0x14375df3c..0x14375df78`). Other callers of `0x14375c840` are `0x14351b640` (copies `+0x31` from
     another object's property 0x193 at `0x14351bf7d..84`) and `0x14404c7d0` (sets it from its argument
     record byte `+8` at `0x14404c7ef..f6`); the health path is `0x143730534`.

2. **Property to the cloth object's `+0x110` and to the GPU nibble.**
   - The 72-byte render record is built by `0x15006e7c0` (through `0x14375b050`): it copies property 0x193
     `+0x31` to record `+0x28` at `0x15006e8a9` (`0F B6 46 31` `movzx eax, byte [rsi+0x31]`) /
     `0x15006e8ad` (`88 42 28` `mov [rdx+0x28], al`); the same function copies `+0x14` conditions to
     record `+0x3C` and `+0x18` to `+0x40`.
   - The cloth object callback `0x14231ab10` (table `0x14556d9d0`; the second one is `0x14231cbf0`, table
     `0x14556da50`) copies that 72-byte record (`ymmword [rdx]`, `ymmword [rdx+0x20]`, `qword [rdx+0x40]`)
     and calls `0x14231c680` at `0x14231ab48`. In `0x14231c680`:
     - `0x14231c8bd` `0F B6 4E 28` `movzx ecx, byte [rsi+0x28]` and `0x14231c8ff`
       `88 8B 10 01 00 00` `mov byte [rbx+0x110], cl` put the damage byte into the cloth object `+0x110`.
     - The same function packs the shader nibble into cloth object `+0xE4` (the first dword of the four
       copied to `cbCloth`/`cClothConstant`: `0x14acc85c0` writes the fade alpha into its bits 13..15 at
       `0x14acc8828..84b`, `0x14231ab80` puts the object on list `+0x1D8`, `0x14a53b0d0` at `0x14a53b167`
       copies `+0xE4..+0xF0` to `cbCloth`, 16 cloths a call — see `ANNO117-OPTIMIZATION-MAP.md` 3.5):
       - `0x14231ca6a` `0F B6 46 28` loads `[rsi+0x28]` (damage) into `eax`; `0x14231ca72` `83 C0 07`
         adds 7; `0x14231ca7c` `3B C7` / `0x14231ca7e` `0F 42 F8` `cmovb edi, eax` clamps to 255
         (`edi` starts as `0xFF` at `0x14231ca0a`); `0x14231ca81` `C1 EF 04` shifts right 4. This gives
         `q = min(damage + 7, 255) >> 4` (`0..15`).
       - `q` is moved to bits 28..31 of `[rbx+0xE4]`: `0x14231cb26` `C1 E7 0C` (`shl 12`), `0x14231cb40`
         `C1 E7 0F` (`shl 15`), `0x14231cb50` `03 FF` (`add edi, edi`, i.e. `shl 1`; 12+15+1 = 28), with
         the colour/flag fields ORed into the lower bits at `0x14231cb30/4a/5e`, stored at
         `0x14231cb9d` `89 BB E4 00 00 00` `mov dword [rbx+0xE4], edi`.
   - The frame update `0x142534440` takes that object byte into the cloth runtime's `+0xAB` when the
     config has `+0xF0 != 0` and `+0xF2 != 0` (`DamageTearingEnabled`): `0x1425346d0`
     `0F B6 86 10 01 00 00` `movzx eax, byte [rsi+0x110]`, `0x1425346ea` `88 87 AB 00 00 00`
     `mov byte [rdi+0xAB], al` (in `cloth-and-plants.md`, "Sails and flags, Anno 117").

3. **Shader: damage to darkening and holes (`data/shaders/fx/cloth.fx`).**
   - `GetDamage` (lines 176-180): `damage = ((clothConstant.x >> 28) & 0xf) / 15.0` — exactly the packed
     nibble `q / 15.0` (so `damage = floor(min(damage_byte + 7, 255) / 16) / 15.0`; damage bytes 0..8 give
     nibble 0, 9..24 nibble 1, …, 249..255 nibble 15).
   - `clothConstant.x` bits 13..15 are the fade alpha (`(x >> 13) & 7 / 7.0` in `GetObjectColor`), bits
     1..15/16..27 the colour and dye fields; the damage nibble is bits 28..31.
   - `ClothShading` (lines 478-604) samples `diffuse` (if `DIFFUSE_ENABLED`, else `(1,1,1,1)`), computes
     `albedo = saturate(diffuse.rgb * cDiffuseColor) * objectColor.rgb` (plus rim), then at lines
     558-568:
     - `albedo = AddDamageRGB(albedo, diffuse.a, damage)` (lines 204-212):
       `l = clamp(diffuse.a, 0, damage + 0.3); l /= damage + 0.01; l = saturate(l - 0.75); return color * l;`
       (darkens the albedo; at `damage=0` `l=1` for `diffuse.a>=0.3`).
     - `diffuse.a = AddDamageAlpha(diffuse.a, damage)` (lines 217-224):
       `damage' = saturate(damage - MATERIAL_ALPHA_REF - 0.05); return diffuse.a * (1 - damage');`
       with `MATERIAL_ALPHA_REF = 0.3` in Anno 117 (`ANNO117-06-SHADERS.md`: compiled defines
       `MATERIAL_ALPHA_REF=0.3`): `alpha' = diffuse.a * (1 - saturate(damage - 0.35))`.
     - If `doAlphaTest`, `AlphaTest(diffuse.a, MATERIAL_ALPHA_REF)` (lines 565-568):
       `clip(alpha - alphaRef)` (`include/functions.fxh` 198-201). A pixel is discarded when
       `diffuse.a * (1 - saturate(q/15 - 0.35)) < 0.3`.
     - Thus the alpha fade starts only at `q >= 6` (damage byte >= 89; `damage > 0.35`); at full damage
       (`q = 15`, `damage = 1.0`) the alpha factor is `0.35`, so pixels with diffuse texture alpha below
       `0.3 / 0.35 = 0.857` are holes. If `DIFFUSE_ENABLED` is off (`diffuse.a = 1`), alpha stays at
       least 0.35 and no pixel is clipped; only `AddDamageRGB` darkens (`l` falls to about 0.24).
   - Techniques: `psClothDeferred` calls `ClothShading(..., true)` (line 671), `psClothForwardPreZ`
     `true` (line 722), `psClothTransparent` `true` (line 747), `psClothReflection` `true` (line 766,
     then `DitheredClip`), so all four get the damage alpha test; `psClothForward` passes `doAlphaTest =
     false` (lines 700-702; PreZ already clipped), but still gets the darkened albedo. `psClothShadow`
     does **not** call `ClothShading`/`GetDamage`: shadow uses only `diffuse.a` alpha test at 0.1 (line
     837) and the fade alpha from `GetObjectColor`, so damage does not cut shadow holes in the shader.
     `psClothLine` uses only the line vertex colour, no damage.

- Viewer: `rust/app/src/cloth/mod.rs` still feeds `Show::wear` (0..1) as `damage = wear * 255` (`wear` in
  `rust/app/src/shown.rs`), which matches the game's byte range but not its source; the game takes it from
  the object's hit points (`1 - hp/max`). `rust/app/src/burn/fire.rs` already notes the damage of an object
  is one byte in both games.

## 6. UNKNOWN (tried)

- the cloth simulation producer (CPU step? compute shader? neither `cloth_sim`-like shader nor a
  `ClothSimVertex`-named function was found);
- `ClothSimVertex` stride and the padding between Position/Normal/Tangent;
- the full packing of `cClothConstant[instanceID]`: bits 28..31 of `x` (damage) are PROVEN above, bits
  0..18 of `w` and the logo in `z` are proven, but not every bit of `x/y/z/w` is yet;
- the writers of `cCurrClothWorldMtx`/`cLastClothWorldMtx` (the last-frame copy is presumably a
  per-frame swap; the copy site was not found);
- the `RIPPLES_ENABLED` variant's ripple texture source.

## 7. Next steps

1. Find the structured-buffer creation for `ClothSimVertex` (scan for a buffer descriptor whose stride is
   the vertex size; the shader's unpack implies 4-byte Position? no — Position is float3, so a candidate
   stride is 20 or 24 B, not assumed here).
2. Find the cloth constant writer by the 19-bit packing arithmetic (`and ..., 0x7FFFF` near a `uint4`
   store), then read `CClothConfig`-style fields from it.
3. Find the per-frame matrix swap (the writer of the two arrays) and whether the sim runs on the CPU or a
   compute pass.

## Logo of the owner (2026-12-26)

- PROVEN, `cloth.fx` 90-147 and 370-480: the logo is `(clothConstant.z >> 14) & 0xff`, sampled at the second TEXCOORD; its alpha (with
  INVERSE_LOGO_COLORING what is left of it) and those of the stripes are added and say how much the dye takes the place of the colour.
  83 materials in 72 files, 10 of them inverted; none has FLAG_CUSTOMIZATION_ENABLED.
- PROVEN: 0x143762350 looks for the flag of the participant that owns the object: its own record (+0x14c, if +0x148 is set), else that of its
  asset (0x142a19610, +0x24 to +0x38), else the record at 0x14746fcc8. 0x143762480 skips every number of it that is 0.
- INFERRED: that last record is empty. The file has nothing at 0x14746fcc8, and the only instructions that name it read it (0x1437623f7,
  0x1437623ff). So an object without an owner has no logo, and the viewer draws none.
- UNKNOWN: what entry 0 of the atlas gives (`GetTextureAtlasEntry`); if it is nothing, an inverted cloth has the dye everywhere (10 materials).

## Cloth half gone by distance (job 48, 2026-12-27, installed exe + shipped cloth.fx)

Job 48. Installed `tools\Anno117.exe` (390,386,168 B, SHA-256 `4FCB96B3706A1126615B8BEC855A00610F8E66C89C4C323BEBAD2FB73B9D9F65`); shipped `data/shaders/fx/cloth.fx` (39,220 B, SHA-256 `470D48D6658FC8144C8BC04969F7BEA0EAA6EE96B22BD7A3C1D4A01CBC503387`), `include/functions.fxh` (95,829 B), `include/defines.fxh` (37,869 B), `include/constants_cloth.fxh` (2,299 B) and `materials/cloth.fxm` (5,208 B) read from `maindata\shaders.rda`. The proofs added here use only addresses below `0x1478ed000`; targets at or above it are marked **UNKNOWN** (protected, not read) and are cited only where `ANNO117-OPTIMIZATION-MAP.md` 3.2 (lines 353-366) already recorded them. The plain-side path and the shader are verified here again, byte for byte.

### 8.1 The share: `0x14231c490` — PROVEN (306 bytes, `0x14231c490..0x14231c5c2`)

- **Signature and inputs.** `float share(const float3* clothPos)` (`rcx` = cloth object `+0xd0`, copied from the 72-byte draw record's first 12 bytes at `0x14231c8b6..0x14231c8e2`: `vmovsd [rbx+0xd0], xmm0`, `mov [rbx+0xd8], eax`). The function loads global `[0x1472e7218]` (`mov rdx, [0x1472e7218]` at `0x14231c494`), takes index `[rdx+0x20]` (`r9d`, `0x14231c4b4`) in the array `[rdx+0x40]..[rdx+0x48]` with stride `0x13E0` = 5088 (`imul rcx, r9, 13E0h` at `0x14231c4fd`); out of bounds gives a zeroed stack record (`esp+0x20` at `0x14231c4d9..0x14231c4fb`). The selected view record gives:
  - angle `f[view+0x694]` (`vmovss xmm0, [rcx+694h]` at `0x14231c507`),
  - camera position `f[view+8]`, `f[view+0xc]`, `f[view+0x10]` (`0x14231c532..0x14231c54c`), subtracted from the cloth position;
  - settings `[0x1472e71b0]+0xd0` (`ObjectViewDistance`, `vmulss xmm7, xmm0, [rax+0xd0]` at `0x14231c516`).
- **Formula.** With `v = f[view+0x694] * f[[0x1472e71b0]+0xd0]` and `d = length(clothPos - cameraPos)` (`vsqrtss` at `0x14231c570`, helper `0x1451e58c8` on negative input at `0x14231c579`):
  - `gone = max(350.0f, v * 0.6f)` — `vmulss` with `[0x146323b40]` = `9A 99 19 3F` (0.6f) at `0x14231c51e`, `vmovss [0x146324554]` = `00 00 AF 43` (350.0f), `vmaxss xmm6, xmm0, xmm1` at `0x14231c52e`.
  - `whole = max(250.0f, v * 0.4f)` — `vmulss` with `[0x146323a80]` = `CD CC CC 3E` (0.4f) at `0x14231c57e`, `vmovss [0x146324530]` = `00 00 7A 43` (250.0f), `vmaxss xmm0, xmm0, xmm1` at `0x14231c592`.
  - `share = clamp((d - gone) / (whole - gone), 0, 1)` — `vsubss xmm2, xmm0, xmm6` at `0x14231c586`, `vsubss xmm1, xmm0, xmm6` at `0x14231c596`, `vdivss xmm3, xmm2, xmm1` at `0x14231c59a`, `vmaxss xmm0, xmm2(0), xmm3` at `0x14231c5a2`, `vminss xmm0, xmm0, [0x146323cb0]` (1.0f) at `0x14231c5a6`. `whole < gone`, so share is **1 near the camera** and falls linearly to **0 from `gone` on**.
- **Callers (2 in this build, `callers 0x14231c490`):** plain `0x14231c680` at `0x14231c954` (`E8 37 FB FF FF`), and protected `0x14acc85c0` at `0x14acc87be` (not read here; see 8.2). `rust/files/src/cloth_afar_117.rs` checks the two memory loads at `0x14231c51e` (`c5c2590d????????c5fa1005????????`, offsets 8 and 16) and `0x14231c57e` (`c5c2590d????????c5fa5cd6c5fa1005????????`, offsets 8 and 20); both byte sequences are present in this installed exe.

### 8.2 Where the share goes: `cloth+0xE4` bits 13..15 = `clothConstant.x` — PROVEN (plain side)

- **Callback `0x14231c680` (1,390 bytes; called from `0x14231ab10` at `0x14231ab48` and `0x14231cbf0` at `0x14231ccca`).** It works on a copy of the 72-byte draw record `rsi` (`s_58` built in `0x14231ab10` at `0x14231ab23..0x14231ab3f`) and cloth object `rbx`:
  1. Record alpha byte: `mov r15d, [rsi+0x2c]` (`44 8B 7E 2C` at `0x14231c934`), `mov eax, r15d` / `shr eax, 18h` (`0x14231c938..3b`) = byte `+0x2f` (record colour alpha, 0..255), `vcvtsi2ss xmm7, eax` (`0x14231c942`).
  2. Gate: `bt r8d, 19h; jb 0x14231c973` (`41 0F BA E0 19 72 26` at `0x14231c946..4b`), where `r8d = record[+0x44] & 0x7fffffff` (loaded `44 8B 46 44` at `0x14231c8c9`, bit 31 cleared by `btr r8d, 1Fh` at `0x14231c8d0`; stored to `cloth+0xE0` at `0x14231c8f6`). If **bit 25 (0x02000000) of record flags `+0x44`** is set, the distance share is skipped and `xmm7` stays the alpha byte.
  3. Otherwise `lea rcx, [rbx+0xd0]`; `call 0x14231c490` (`0x14231c94d..54`) → `xmm0`; `vmulss xmm2, xmm0, xmm7` (`0x14231c961`) = `share * alphaByte`; `vcomiss xmm1(1e-6 at 0x146323764), xmm2` (`0x14231c959..65`); if `1e-6 > share*alphaByte`, `ja 0x14231cbd5` (`0x14231c96d`) returns **false** (`xor al, al` at `0x14231cbd5`). In `0x14231ab10` a false return skips `0x1403f38e0(arg3+0x38, &cloth)` (`0x14231ab55..65`), so the cloth is not entered into the scene list at all.
  4. Sail factor: `vmulss xmm8, xmm7, [rbx+0x100]` (`C5 42 59 83 00 01 00 00` at `0x14231c99c`). `cloth+0x100` is the sail let-down/fold factor written by plain `0x14231acd0` (states at `cloth+0xf4`, notes of that function and `ANNO117-CLOTH.md` history): state 0 (down/out) → `+0x100 = 1.0f` (`mov dword [rcx+0x100], 3F800000h` at `0x14231b1db`), state 1 (taken in) → `0` (`0x14231b208`), states 3/2 (ramping, `+0xfc` between 0.005 and 0.05) → `min(max(0, (v - 0.005)/0.045), 1)` (`vmovss [rbx+0x100], xmm1` at `0x14231b373`). So the distance share is also scaled by how far the sail is let down.
  5. Quantize: `vaddss xmm0, xmm8, 0.5` (`0x14231c9da`, 0.5f at `0x146323af0`), `vcvttss2si eax, xmm0` (`0x14231c9fc`), `movzx ecx, al` (`0x14231ca00`), `shl ecx, 18h` (`0x14231ca07`), `or ecx, r15d` (`0x14231ca0f`) = `(round8 << 24) | recordRGB`. The top 3 bits of that rounded byte become the alpha field: `((t21 >> 5) & 0x07000000)` at `0x14231ca17..27`, packed by the nibble shifts `0x14231ca31..45` and the final assembly `0x14231cb26..cb5e` into bits 13..15, stored as `mov dword [rbx+0E4h], edi` (`89 BB E4 00 00 00` at `0x14231cb9d`). So `level = (round8 & 0xFF) >> 5` (0..7; with record alpha 255 and sail 1.0: `share=1 → 7`, `share=0.5 → 4`, `share=0.4 → 3`, `share=0.3 → 2`, `share=0.2 → 1`, `share=0.1 → 0`). The same store also holds colour nibbles in bits 1..12 (from record `+0x2c`), bit 0 and bit 16 flags, damage nibble in bits 28..31 (from record `+0x28`), as §5 states.
  6. The **only** field that receives the share is the 3-bit alpha in `cloth+0xE4` bits 13..15 (`clothConstant.x`); the float share itself is not stored. `0x14231c680` also sets `cloth+0xE0` (pass mask) from record flags, `cloth+0xd0..+0xd8` (position), `cloth+0x110` (damage), `cloth+0xE8`, `cloth+0xEC`, `cloth+0xF0`.
- **Per-frame path (protected, cited from earlier docs):** `ANNO117-OPTIMIZATION-MAP.md` lines 353-357 record `0x14acc85c0` (protected, **not re-read here**) doing the same for the frame list: object alpha `[obj+0x77]` × size fade from `0x142326ea0` / 255 × share `0x14231c490` × sail `cloth+0x100`, threshold `1e-6`, clears bits 13..15 of `cloth+0xE4` at `0x14acc8828` (`81 A7 E4 00 00 00 FF 1F FF FF`) and ORs `(byte & 0xE0) << 8` at `0x14acc8842..4b`; below threshold it does not put the cloth on list `+0x1d8` (`0x14231ab80`). The plain `0x14231c680` path above writes the same bits through the draw-record callback.
- **To the GPU (protected copy, cited from earlier docs):** `ANNO117-OPTIMIZATION-MAP.md` line 362 records `0x14a53b167` copying the four dwords `cloth+0xE4..+0xF0` into `cbCloth` (16 cloths a call; lies at `0x14a53b0d0`, protected, **not re-read here**). Shipped `include/constants_cloth.fxh:17-21` declares `cbuffer cbCloth { float4x4 cCurrClothWorldMtx[16]; float4x4 cLastClothWorldMtx[16]; uint4 cClothConstant[16]; }`; `cloth.fx:287` reads `uint4 clothConstant = cClothConstant[instanceID]`, and `cloth.fx:331` passes it as `[nointerpolation] uint4 ClothConstant : TEXCOORD(4)` (declared `cloth.fx:244`).

### 8.3 Which technique/define of `cloth.fx` reads it, and what it does — PROVEN (shipped shader)

There is **no define and no separate distance/transparent switch** in `cloth.fx` for this value: the fade alpha is read unconditionally by `GetObjectColor` (`cloth.fx:40-50`):
`color.a = ((clothConstant.x >> 13) & 0x7) / 7.0;` (line 43), returned through `FastGammaToLinear(color)` (line 49), which leaves `.a` unchanged (`functions.fxh:158`: `float4(x.rgb * x.rgb, x.a)`). So the shader gets exactly **8 opacity steps** `k/7`, `k = 0..7`. (`GetDamage`, bits 28..31 / 15, is a separate field, §5; `MATERIAL_ALPHA_REF = 0.3` is a compiler define, `ANNO117-06-SHADERS.md:423`.)

| technique (`cloth.fx` lines) | pixel/vertex entry | what it does with `GetObjectColor(...).a` |
|---|---|---|
| `ClothDeferred` (1105-1119) | `psClothDeferred` (658-693) | **Not used.** `ClothShading` (671) uses `objectColor.rgb` only (523, 541) plus damage (559-567); `PackGBufferDitheredAO` (692) dithers the 2-bit AO/translucency packing with interleaved gradient noise (`gbuffer.fxh:170-178`), not the fade alpha. |
| `ClothForward` (1121-1135) | `psClothForward` (697-707) | `GetClothForwardShading` sets `output.a = GetObjectColor(...).a` (642), but `psClothForward` overwrites `output.Color.a = 1.0` (704) before `PackRTTDefault`; **not used**. |
| `ClothForwardPreZ` (1137-1152) | `psClothForwardPreZ` (711-735) | **Not used**; only `ClothShading`'s alpha test from `diffuse.a * (1 - saturate(damage - 0.35))` vs `MATERIAL_ALPHA_REF` (562-567) writes the depth/alpha-to-coverage; no fade alpha. |
| `ClothTransparent` (1154-1166) | `psClothTransparent` (739-753) | `GetClothForwardShading(... SHADER_COMPLEXITY_TRANSPARENT, doAlphaTest=true)` (747) → `output.Color.a = GetObjectColor(...).a` (642) = `k/7`; premultiply `output.Color.rgb *= output.Color.a` (750), `PackRTTDefault` (752); state block `sbClothTransparent` (1064-1080) uses `RTT_DEFAULT_PREMULT_ALPHA_BLEND_STATES` (`defines.fxh:610-620`: color RT `SrcBlend ONE`, `DstBlend INV_SRC_ALPHA`, alpha RT `INV_DST_ALPHA`/`ONE`, second RT `INV_DST_COLOR`/`ONE`). **This is the 8-step "fainter" (premultiplied alpha fade).** The alpha test (745, 567) clips only damage holes from `diffuse.a`, not the fade alpha. |
| `ClothReflection` (1168-1181) | `psClothReflection` (762-770) | `GetClothForwardShading(... SHADER_COMPLEXITY_SIMPLE, doAlphaTest=true)` (766, 764) → `output.Color.a = k/7`; then `DitheredClip(input.Position.xy, output.Color.a, true)` (769). **Pattern of holes in the mirror image**, see below. |
| `ClothShadow` (1183-1196) | `vsClothShadow` (790-826), `psClothShadow` (830-850) | `output.Alpha = GetObjectColor(clothConstant).a` (822). `psClothShadow` first does its own diffuse alpha test at 0.1 (833-837, independent of fade/damage). If `input.Alpha != 1.0` (842), i.e. levels 0..6, it calls `DitheredClip(pixelPos, alpha, true)` (848). At level 7 (`k/7 = 1.0`) the branch is skipped. **Pattern of holes in the shadow.** |
| `ClothLine` (1198-1211) | `vsClothLine` (870-900), `psClothLine` (994-1027) | `vsClothLine` sets `output.Color = GetObjectColor(clothConstant)` (899), so `alpha = input.Color.a = k/7` (1001); `output.Color.rgb *= alpha` (1023) and `output.Color.a = 1.0 - alpha` (1024). `sbClothLine` (1094-1097) sets only `CullMode = NONE`; the blend path of ropes is not further traced here. |

`DitheredClip` (`functions.fxh:1033-1041`):

```
float2x2 m = { screenPos.x, 0.9, screenPos.y, 0.4 };
float v = frac(determinant(m));          // frac(0.4*x - 0.9*y)
v = (invert) ? (alpha - v) : (v - alpha);
clip(v);
```

With `invert = true` (both call sites, `cloth.fx:769` and `:848`), a pixel survives iff `frac(0.4*x - 0.9*y) <= alpha`, where `x,y = SV_Position.xy` (pixel coordinates). This is a fixed **screen-space diagonal stripe/hole pattern** (threshold `alpha = k/7`, kept fraction ≈ `k/7`), not blue noise and not random dots; `cloth.fx` never calls `BlueNoiseSoftwareAlphaToCoverage` or samples `cBlueNoiseTex`. At `alpha = 1` every pixel survives (`frac < 1`); at `alpha = 0` only pixels with `frac == 0` survive (`clip(0)` keeps). The only `#define`s in `cloth.fx` are `BRDF_SHADOW` (17), `DISABLE_SSAO_SAMPLING` (20), `VERTEXDATA_LAYOUT` (1103), plus the compiler's `USING_DEFERRED_SHADING`/`USING_FORWARD_SHADING` technique guards and the material defines from `cloth.fxm`; none of them is about distance.

**So, what one sees:** *fainter* is `ClothTransparent` (and `ClothLine`): premultiplied blend by `k/7` in 8 steps. *Fine holes* is `ClothShadow` and `ClothReflection`: `DitheredClip` on the same `k/7`. `ClothDeferred`, `ClothForward` and `ClothForwardPreZ` themselves do **not** fade or dither by this value.

### 8.4 The protected pass choice (`0x14a4905c0`), a wall — UNKNOWN

- Plain `0x14231a970` initialises the cloth scene-node object: primary vtable `0x14556d990` (`lea rax,[0x14556d990]` / `mov [rcx],rax` at `0x14231a979..80`) and a sub-object at `cloth+0x30` with table `0x14556d960` (`lea rax,[0x14556d960]` / `mov [rcx+30h],rax` at `0x14231a983..8a`).
- Table `0x14556d960` (5 qwords at `0x14556d960..0x14556d988`, bytes `d8 9b 34 42 ... 50 ac 31 42`): `+0x00 0x142349bd8` → `0x14233d710`; `+0x08 0x14231abe0` → **protected** `0x14a48dfd0`; `+0x10 0x14231ac30` (mesh count `(q[q[this-0x20]+0x48] - q[...+0x40])>>3`); `+0x18 0x1411f4310` (`return i[arg1+0xb0]`, i.e. `i[cloth+0xE0]` = pass mask filled from record flags); `+0x20 0x14231ac50` = bytes `E9 6B 59 17 08` = `jmp 0x14a4905c0` (**protected**, not read).
- Plain caller `0x142538fc0` (the per-pass list job, called from `0x142541f50`, table entries `0x14256a330` and `0x1425b04f0`) does: `(cloth+0x30).vt3` (`call [rax+18h]` at `0x142539061` = `0x1411f4310`), `test [pass], eax; je` (`0x142539064..66`); `(cloth+0x30).vt2` (`call [rax+10h]` at `0x14253907e` = `0x14231ac30`) gives the mesh count; for each mesh index `r12d`: `mov r8, [rcx+20h]` (`0x1425390a0..a3`, loads `0x14231ac50`), `mov edx, r12d`, `call r8` (`0x1425390a7..ad` → `0x14a4905c0`), then `test dword [rdi+8], eax; je` (`85 47 08` at `0x1425390b0`) — the returned bit mask is **which passes this mesh draws in** for that pass; if it passes, slot `+0x08` (`0x14a48dfd0`, protected) builds the draw item (`0x1425390bb..cb`).
- The registered passes that draw cloth (`ANNO117-RENDER-CORE.md:244-251`): Cloth (G-Buffer) and Cloth (Forward PreZ) in pass `0x0e`; Cloth (forward) in `0x04`; **Transparent Cloth** in `0x05`; Cloth Shadow in cascades `0x07..0x0a`; Cloth Reflection in `0x0c`.
- **UNKNOWN (protected `0x14a4905c0` / `0x14a48dfd0`, ≥ `0x1478ed000`, not read):** the rule that turns the cloth's fade bits and material/pass state into the per-mesh pass mask. In particular it is open whether a cloth with `k < 7` (or a partial object/sail alpha) also gets the pass `0x05` *Transparent Cloth* bit — which is what would make a far sail itself **fainter** in the main view via `ClothTransparent` — or whether it keeps only the solid G-Buffer pass, in which case only its shadow and mirror (`ClothShadow`, `ClothReflection`) show the `DitheredClip` holes and the cloth surface stays solid. Also unknown here: how the material's local define list / 260 `.fxo` variants are assembled (`ANNO117-06-SHADERS.md` 12.6/12.8).

### 8.5 Viewer status and gaps

- `rust/files/src/cloth_afar_117.rs` reads only the two constant pairs at `0x14231c51e`/`0x14231c57e` and `Reach::of`; its `share()` returns the float share, and its header still says "UNKNOWN: how the half gone cloth looks".
- `rust/app/src/tiny.rs:283-293` uses `ClothAfar` only in `is_gone`: a hanging cloth is culled when `share == 0.0`; for any share above 0 the ordinary part rule decides (in 117 no partial part fade, so whole) and the comment at line 283 says "UNKNOWN how a half gone cloth looks: here it is there until it is gone". Only what stands still is asked; cloth on joints is not (`tiny.rs:18`). The viewer does not apply the record alpha byte or the sail fold factor `cloth+0x100` to the fade, and does not quantize into 3 bits.
- `rust/render/shaders/scene.frag:1394-1404` only handles whole-object fade (`u_object_gone`) with `u_dither` holes, and gives cloth 3 bits (`float bits = is_cloth ? 7.0 : 15.0`, line 1401); line 1396 carries the comment `CLOSE: a cloth is mixed in the game (cloth.fx psClothTransparent), here it gets holes too.` There is no premultiplied-alpha cloth pass, no `ClothTransparent` fade, and no cloth `k/7` distance value in the renderer. Damage is separate (`u_cloth_damage`, lines 1522-1527, §5). `rust/render/shaders/depth.frag:126-128` dithers shadows from `v_opacity * (1 - u_part_gone) * (1 - u_thin.x) * (1 - u_thin.y)`, not from a cloth distance share; `lines.frag` has no alpha for ropes. (`rust/app/src/fading.rs:19-31` does read the `DitheredClip` coefficients 0.9/0.4 from `functions.fxh` as `[0.4, -0.9]` for `u_dither`.)
- **Viewer label: MISSING** for the half-gone look (the hard cut at share 0 exists in `tiny.rs`; the 8-step alpha / premultiplied mix / `DitheredClip` in shadow and mirror / sail factor / object alpha byte / 3-bit packing are not built). What to build, once the protected pass rule is known or a choice is recorded: (a) per-cloth `share` from the cloth transform's distance, camera angle `view+0x694` and `ObjectViewDistance` (`+0xd0`), multiplied by record alpha byte and sail fold factor, culled below `1e-6`, quantized `(round(v) & 0xFF) >> 5`; (b) if drawn through `ClothTransparent`: premultiplied alpha blend by `k/7`; (c) in shadow and reflection: `frac(0.4*x - 0.9*y) <= k/7`; (d) ropes read the same `k/7`. The protected `0x14a4905c0` choice of whether the main view uses (b) is still UNKNOWN and must not be guessed as an engine fact.

### 8.6 Residual UNKNOWNs (job 48)

- `0x14a4905c0` (and `0x14a48dfd0`): protected ≥ `0x1478ed000`, not inspected. Per-mesh pass mask rule and draw-item contents UNKNOWN; in particular whether partial fade bits add the *Transparent Cloth* pass (`0x05`) to the main view are UNKNOWN.
- `0x14acc85c0` (per-frame list packer, same bits 13..15) and `0x14a53b0d0` (copy of `cloth+0xE4..+0xF0` into `cbCloth`): protected ≥ `0x1478ed000`, not re-read here; recorded as PROVEN in `ANNO117-OPTIMIZATION-MAP.md` 3.2 lines 353-366.
- The writer/meaning of record flag bit 25 at record `+0x44` (skips the distance share in `0x14231c680`) was not traced.
- Blending of `ClothLine` (`sbClothLine` only sets `CullMode = NONE`; `psClothLine` writes premultiplied rgb and `1 - alpha`) was not traced further.
- `ClothSimVertex` layout/stride and the other open cloth items stay as in §6.
