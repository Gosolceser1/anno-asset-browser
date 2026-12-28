# Anno 117 — COLOR_TRANSFORM (E41, answered)

Build read: installed `Anno117.exe`, 390,386,168 bytes, file date 2026-12-10, same file as the game.
Date: 2026-12-26. Addresses are installed-exe addresses.

## Config type

- **PROVEN (names):** `COLOR_TRANSFORM` is a ConfigType (index 20 in the config type name table,
  `ANNO117-13-PROP-DESCRIPTOR.md` lists 164 occurrences in `Transformer/Config`, and the 117 `.cfg`
  census counts 190); its name string is `0x145569c40`; the config-type table slot is `0x146bdb068`.
- **PROVEN:** the text `.cfg` reader is `0x14231f250` (used in the class table at `0x14556c9b8`).
  It starts with `0x1424d96d0` ("Conditions"), reads the config node (rdi) through tags, and the
  strings it compares in the body are:
  `"State"` (`0x1454cd734`, 0x14231f2aa), `"ApplyAlways"` (`0x14556a068`, 0x14231f2e1), `"StartInvisible"`,
  `"Color.r"`, `"Color.g"`, `"Color.b"`, `"Color.a"` (`0x14556a050..60`), `"Time"` (`0x145074268`),
  `"Condition"` (`0x145065348`), `"Multiply"` (`0x14556c968`). The same names are quoted in
  `ANNO117-NAMES-WORDS.md` with this function as their only user.
- **PROVEN (structure of the parsed data):** the reader works on a config DOM (name/value pairs) and
  builds per-state entries of **0x1C bytes**; the config-side accessors at `0x14231fd90` and
  `0x14231fff0` index the state array at `+0x28`..`+0x30` (count = (`end`-`begin`) / 0x1C, the
  `0x4924924924924925` magic at `0x14231fe0e`) and return pointers to fields at `+0x10`, `+0x14`,
  `+0x18` of a state. This is the same 28-byte state layout as the 1800 COLOR_TRANSFORM
  (`Color` float4 at 0, `Time` at +0x10, `Condition` at +0x14, `Multiply` at +0x18;
  `ANNO1800-ANIMATION-MAP.md` "Colour of a mesh").
- **Condition bit:** ColorTransform is bit 0 (`0x00000001`) of the transform condition map
  (`0x1424d9730`, see `ANNO117-OBJECT-CONDITION-BITS.md`), so the first condition bit matches the
  transform type.
- **Runtime apply (PROVEN, main chat, 2026-12-26, installed exe):** `0x14231ecf0`, slot 0 of the table at `0x14556c648`.
  (The old address `0x14231dbc0` lies inside the generic binary tag applier `0x14231dba0` now.) It changes the state that is
  handed to it: the colour ARGB at state `+0x2C`, bit 31 of state `+0x38` = "a colour was applied" (the mark), the condition
  bits at state `+0x3C`.
  - A step without `ApplyAlways` is left out when the mark is set (`0x14231ed0d`).
  - The first colour replaces r, g, b and a, each times the alpha that was there (`0x14231ef70`). With the mark, or with
    `Multiply` in its state (`0x14231eef3`), it is multiplied channel by channel. Then the mark is set (`0x14231efe8`).
  - So of several steps the first counts, and later ones only with `ApplyAlways`, multiplied in. The same rule as in Anno 1800
    (`0x141c952b0`), read here on its own.
- **Who takes the mark away (PROVEN):** the update of a PARTICLE's node, `0x1424c65b0` (called at `0x1424c534d`), at
  `0x1424c66fa`; it is the only place between `0x142200000` and `0x142800000` that clears bit 31 of a `+0x38` in place. If no
  step of the effect ran and bit 30 is clear, red, green and blue become white and the alpha stays (`0x1424c676e`). So an
  effect in a coloured FILE takes only the alpha of the file; what else lies in it goes on with its colour and its mark.
- **Shipped (19,444 `.cfg`):** entries with a COLOR_TRANSFORM: FILE 2,295 (125 of them hold particles), MODEL 521, PARTICLE 286,
  DECAL 14, LIGHT 1, CLOTH 1. `Multiply` is 1 in 3 states of 4,099; `ApplyAlways` 1 in 3,069 steps, 0 in 37. Five entries have
  two steps: three FILEs of `egypt_basin_01_connector.cfg` (the second with `ApplyAlways`), a FILE of
  `roman_river_blocker_01_vulcanos.cfg` (the second without: it never counts) and a MODEL of `overlay_14_straight.cfg` (empty).
- **Built:** `colors_of` and `shaded` in `rust/files/src/gate.rs`, for both games (2026-12-26). LEFT OUT: the alpha that was
  there before does not dim red, green and blue of a first colour; seen only while something fades.
- **Config data pool:** `ColorTransformConfigDataPool` (`0x14559a368`) is registered/used in
  `0x142553270` together with the other transform pools (`AnimationTransformConfigDataPool`
  `0x14559a200`, `BoneLinkTransformConfigDataPool` `0x14559a388`), the place where the 117 engine
  stores the parsed per-type transform data.
