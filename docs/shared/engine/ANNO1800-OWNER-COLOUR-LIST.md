# Anno 1800 owner-colour list: index names and dye unpacking (E30, partly)

Read 2026-12-26 in the installed 1800 exe and its shipped shaders.

## The 16-entry name table

`0x140E8F820` reads the `ParticipantColors` field. Near its end
(`0x140E900B7`) it takes the signed 16-bit value at `[r15]`, rejects it if
greater than 15, and indexes the 16-qword name table at **`0x14506E7D0`**.
The table (read with `anno_research 1800 bytes`) is not in `Color1, Color2,
...` order:

| Index | Name |
|---:|---|
| 0 | Color1 |
| 1 | Color2 |
| 2 | Color3 |
| 3 | Color4 |
| 4 | Color5 |
| 5 | Color6 |
| 6 | Color7 |
| 7 | Color8 |
| 8 | Color9 |
| 9 | Color10 |
| 10 | Color11 |
| 11 | Color12 |
| 12 | Color13 |
| 13 | Color14 |
| 14 | Color15 |
| 15 | Color16 |

The names themselves are the strings at `0x14506E758..0x14506E850`; the
pointer-table order was verified one entry at a time.

## How a dye colour is unpacked

From the shipped 1800 `data/shaders/include/model_base.fxh` (14,268 bytes):

- `GetObjectDyeColor` (line 117) takes the low 12 bits of high half of
  `modelConstant.x`: `colorInt = (modelConstant.x >> 16) & 0x0fff`.
- It uses **four-bit fields**: red `(colorInt >> 8) & 0xf`, green
  `(colorInt >> 4) & 0xf`, blue `colorInt & 0xf`, each divided by **15.0**
  (lines 121-127), alpha fixed at 1.0. Then `FastGammaToLinear` squares the
  channels.
- `GetObjectColor` (line 99) uses the full 16-bit field at
  `modelConstant.x & 0xffff` for an `ARGB` order (alpha bits 12..15, red
  8..11, green 4..7, blue 0..3), the same /15 scale and fast gamma.

The Rust reader's current order is therefore the right channel conversion
for the 12-bit shader field (`unpacked` in `rust/files/src/owner_color.rs`),
but E30 is **not complete**: the source-to-instance packing (ParticipantColors
integer → which participant → `modelConstant.x` bits) and the 117 list and
conversion have not yet been proven here.

## Anno 117 list and reader (2026-12-26, partial)

`anno_research 117 code 0x14275B4B0` shows the `ParticipantColors` reader is
the large general asset reader; at `0x14275B586..0x14275B5D6` it looks for
the **`ParticipantColors`** field, iterates its `Item`/`VectorElement`
children, and reads a **`Color`** integer (`0x145528DF8`, used at
`0x14275B974`) or a referenced asset GUID. The installed 117
`data/base/config/export/assets.xml` has **27 `<Item><Color>GUID</Color></Item>`
entries** in this order: 91304, 91305, 91306, 91307, 91308, 91309, 91310,
91311, 91312, 91313, 91314, 91315, 99365, 99366, 120095, 129650, 129808,
129986, 130000, 130001, 130002, 140420, 158234, 153102, 158239, 158240,
182271. The color assets carry `ParticipantInGameColor` variants (None,
Tritanopia); the Rust reader currently picks the first list entry and its
`<None>` value. The remaining conversion and participant index/packing are
still open.

### 117 shader conversion (same 12-bit form)

From the installed 117 `data/shaders/include/functions_model.fxh` (16,076
bytes): `UnpackColor12Bit` (lines 21-32) takes red from bits 8..11, green from
4..7 and blue from 0..3, multiplies each nibble by `1/15`, and returns
`FastGammaToLinear` (squared). `GetObjectDyeColor` (lines 49-54) takes those
12 bits from `(instanceData.Data.x >> 16) & 0x0fff`, exactly as the 1800
shader does. `GetObjectColor` (lines 37-42) instead uses bits 4..15 of
`Data.x`. Thus the numeric colour-to-linear part is proven for both games;
which participant index is packed into bits 16..27 (and how the 27-entry
117 list maps to participants) is still not proven.

### 1800 caller branch (read 2026-12-26)

`0x140E88890` chooses the colour source by the value of `ebx`:
`ebx == 0` calls `0x140235AD0` (a plain `value`), **`ebx == 1` calls
`0x140E8F820`** (the ParticipantColors path above), and `ebx == 2` has a
separate branch. At `0x140E88903` the function initializes `ebx = 1`. The
arithmetic that decides a later change of this mode was not followed, so the
participant→index mapping is still open.

Instruction scan of the caller: after its initial `ebx=1`, the low bits are
cleared at `0x140E88933`, and the final branch at `0x140E88BD2` already has
`ebx` reloaded from `r14d` at `0x140E88BCF`. So the initial `1` does not mean
the ParticipantColors branch always runs; the source mode is selected earlier
in that function and remains to be named.

Follow-up: `r14d` is simply a **loop counter**. It starts at 0, is copied to
`ebx` at `0x140E88BCF`, and is incremented at `0x140E88C9D` while compared with
3 (`0x140E88CA0`). Thus `0x140E88890` tries the sources in order 0 → 1 → 2
(generic `value`, then `ParticipantColors`, then the third branch) until one
returns a colour. This is a fallback order, not a participant identifier.

## Anno 117 model-instance colour packing (2026-12-26, installed exe)

`0x14231C680` (the 117 model-instance builder, 1390 bytes) shows the two
colour words that reach the shader:

- The object colour comes from the render state at `[rsi+0x2C]` (packed
  `0xAARRGGBB`; alpha is replaced by the transform/fade value at
  `0x14231C9DA..0x14231CA07`). It keeps the top nibble of red, green and blue:
  `and` masks `0x00F00000`, `0x0000F000`, `0x000000F0` and three shifts right
  by 4 (`0x14231C9E7..0x14231CA4B`) produce a 12-bit RGB word (in the low
  12 bits; bits 12..14 hold three bits of the alpha path).
- The **dye colour** comes from `[rsi+0x30]` (a second packed `0xAARRGGBB`
  word). Its top red/green/blue nibbles are extracted with
  `shr 4/and 0x000F0000`, `and 0x0000F000`, `and 0x000000F0` and shifted into
  a 12-bit word at `0x14231CA45..0x14231CA7C`; alpha is not used.
- Those words are combined into the model instance data (`0x14231CB13..`),
  which is what `GetObjectColor` (bits 4..15) and `GetObjectDyeColor`
  (bits 16..27) read in `functions_model.fxh`; `UnpackColor12Bit` then divides
  each nibble by 15 and applies `FastGammaToLinear` (squared).
- Source of `[rsi+0x30]` for a participant's colour: the participant-colour
  asset structure reads `ParticipantInGameColor` to `[arg1+0x24]` through
  `0x1427A0240` (`0x14274FE00`; variants None/Deuteranopia/Protanopia/
  Tritanopia/HighContrast selected by `0x1427A1B10`), and `ParticipantColor`
  assets carry this at asset value level. The link from a participant's
  colour asset to the render state `+0x30` (and the participant index into
  the 27-entry `ParticipantColors` list) is still **OPEN**; no hardcoded
  index is justified.

## Anno 1800 answer (job 24, 2026-12-27): see `game-data-scan.md` section 3

The complete 1800 flow is now proven in `docs/shared/engine/game-data-scan.md`,
section 3 "Job 24 — Anno 1800 owner colour (dye mask) on model and cloth
instances (2026-12-27)": the 16-colour palette is asset 2002447
`ParticipantRepresentationFeature` (`ParticipantColors` at feature+0x28..+0x67,
filled by `0x15851f3a0`), the profile index is `DefaultColor` at profile+0x60
(`0x14233ca90` maps `Color1..Color16` through `0x14506e7d0`, default Color1 in
`properties.xml` line 12738), and `CParticipantManager` (RTTI `RWD`, ctor
`0x1409b6100`, getter `0x1409ba6a0`) resolves participant id -> profile ->
index -> int32 ARGB. The Mesh component (`0x14106cce0`) sends the colour with
message 0x54 `OBJECT_SET_DYE_COLOR` into render state+0x28 (object+0xA0);
`0x141caa610` (model, `modelConstant.x` bits 16..27) and `0x141c90dc0` +
`0x141ceff50`/`0x141cf0390` (cloth, `clothConstant.x` bits 16..27, then
`cClothConstant[16]` in `cbCloth`) pack it as top nibbles; shaders divide by
15 and square (`FastGammaToLinear`). The exe truncates to the top nibble and
does not round (e.g. `0x141caada9..0x141caade5`, `0x141c91363..0x141c913e3`);
Color1 gives linear `(0.0178, 0.1111, 0.6400)`. The old partial statements
above are superseded by that subsection.
