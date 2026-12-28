# Anno 117 — crew member's `Models` and `RelativeWeight` (E19, answered 2026-12-26)

Read with `anno_research 117 code` on the installed `Anno117.exe`. Related
viewer evidence is the observation in
`docs/shared/fixes/assets-and-packages.md` that Voada's torcher ship shows the
first of a crew member's five weighted models; the rule below explains why a
per-instance weighted pick is needed.

## Art asset: where the weighted list is read

The `BaseElement > Visual` config is parsed by **`0x142995310`** (table slot
`0x145675018`); it also handles the same fields for `LandUnitSkin`:

- `Models` (`0x1454CDCA4`) is a list; each item is written as a **0x10-byte**
  entry into the visual config's `std::vector` at **`+0x10..+0x20`**:
  - `+0x00`: `ModelPath` string handle (read by `0x142994F00`; the tag string is
    `0x145682918`, read with `0x14042C1B0`/`0x14279FE40` in `0x142995020` and
    `0x142995778`).
  - `+0x08`: **`RelativeWeight` float** (`0x145646ED0`), read by `0x14042E8E0`
    with `lea r8,[entry+8]` at `0x1429950F2`/`0x142995103` (same field at
    `0x142994F7D`/`0x142994F8E` for `0x142994F00`).
  - vector clear/init at `0x142995384..0x142995389` (`0x1427A0E70` on
    `config+0x10`), entries appended in the loop around `0x1429956F8..0x1429957B3`.
- Same visual struct fields, confirmed by `both about HasLeader` /
  `TrailerModelPath` readers:
  - `+0x28` `HasLeader` (`0x14299581D` / destination `[arg1+0x28]`),
  - `+0x2C` `LeaderIndex` (`0x142995847`, destination `[arg1+0x2C]`),
  - `+0x30` `TrailerModelPath` (`0x14299584C` / `0x1429958A1`),
  - following bytes/flags: `UseSimplifiedSequences`, `OverrideBannerIcon`,
    `BannerIcon`.
- The same field set also appears in the copy/merge parser
  `0x142A6FA20`/`0x142A702D0` (`ContainerValues > Models` etc.); there the
  `Models` vector starts at struct `+0x00`, entries are also 0x10 bytes
  (`+0x00` path, `+0x08` weight) (append at `0x142A6FE2A..0x142A6FE53`, entry
  copy at `0x142A6FE68..0x142A6FE73`).

## Runtime weighted pick (`0x1437FEB30` → `0x143851610`)

- **Caller `0x1437FEB30`** creates an element visual
  (`rdx` = element index, `rcx` = element/unit object, `r8`/`xmm3` geometry),
  called from `0x1435A39A0` at `0x1435A3D00`, from `0x1435B0E20` at
  `0x1435B11A9`, and from `0x1437FF4B0` at `0x1437FF754`.
- It resolves a per-element visual config `r14` through `0x143793E90` and
  `0x142995B30` (which calls `[0x14746F648]` vtable `+0x18`, then
  `0x142A28ED0`). If no visual config exists, no model is made.
- **Fixed cases first** (no RNG):
  - if `r12b == 1`, it takes the wide string at `visual+0x30`
    (`TrailerModelPath`) (`0x1437FECF7..0x1437FED24`);
  - else if the element is the leader (`byte [rsi+0x49] != 0` and
    `[rsi+0x48] == r13b`) and `visual+0x28` (`HasLeader`) is set, it takes
    `Models[LeaderIndex]` directly (`visual+0x2C`, `0x1437FED39..0x1437FED44`).
  - Otherwise it runs the weighted pick below and uses the selected entry's
    `+0x00` wide path pointer (`0x1437FEDC7`, `0x1437FEDE0..0x1437FEDF4`).
- **Weighted pick `0x143851610(rng, out, &visual.Models, weight_context, fixed)`**:
  - `r8` points at the `std::vector` object (begin at `+0x00`, end at `+0x08`);
    entries are stepped by **`add rbx, 0x10`** (`0x1438516C6`, `0x143851790`), so
    entry size is 0x10.
  - The per-entry weight comes from the function object at `r9+0x38`; its vtable
    at `0x14575E298`, slot `+0x10` = **`0x14386FEB0`**:
    `vmovss xmm0, dword ptr [rdx+8]; ret`. That is exactly the
    `RelativeWeight` float at entry `+0x08`.
  - First loop (`0x1438516B0..0x1438516D4`) sums all weights into `xmm7`
    (`vaddss xmm7,xmm7,xmm0` at `0x1438516C2`).
  - The roll is `0x140458AD0(rng, 0.0f, total)` (`0x14385175C..0x14385175F`,
    `xmm1=0`, `xmm2=total`). The RNG object is `rcx = [[[gs:[0x58]]+0x1F0]
    +0x118]+0x58` (loaded at `0x1437FEBC8..0x1437FEC42` into `[rbp-0x80]`).
  - Second loop (`0x143851774..0x1438517A2`) accumulates `xmm6 += weight`
    (`0x143851786`) and stops at the **first entry where `xmm6 >= roll`**
    (`0x14385178A vcomiss xmm6,xmm7; 0x14385178E jae`); its pointer is written
    to `out` (`mov [r14],rbx` at `0x1438517A2`).
  - If total weight is effectively zero (`abs(total - 0) < 1e-6`:
    `0x1438516EA..0x143851702`, constant `1.0e-6f` at `0x146323764`), it writes
    the vector end (`[rsi+8]`) and no model is chosen.
  - **Optional fixed roll:** the 5th argument (`[rsp+0xD0]`) is an 8-byte
    `{float value, byte valid...}`; if its byte `+4` is non-zero
    (`0x143851645..0x143851662`), the function skips the sum and RNG and uses
    the low float as the roll directly. `0x1437FEB30` passes `[rsp+78h]` from
    `0x143793E90` (`0x1437FEDB2..0x1437FEDC2`); the ordinary shipped crew path
    uses the RNG branch (byte `+4` is zero unless a fixed visual roll was
    supplied).
- **Random number formula (`0x140458AD0`)**: if `min == max` returns `min`
  (`0x140458AF1..0x140458AF5`); otherwise calls `0x140458BA0` to advance the RNG,
  reads one state word `[rbx + [rbx]*4 + 8]` (`0x140458B53..0x140458B5A`),
  computes `fraction = (word * 0xF4241 >> 32) / 1000000.0f`
  (`0x140458B5E..0x140458B6E`, constant `0x1463246EC = 1000000.0f`), and returns
  `min + fraction * (max - min)` (`0x140458B76..0x140458B84`). For this pick
  that is a uniform value in `[0, total)`.

## Answer

- `RelativeWeight` is a **weight**, not a probability: the engine sums all
  weights and draws a uniform random in `[0, sum)`, then picks the first entry
  whose cumulative weight reaches that value. Zero-total lists choose nothing.
- The draw is a normal sequential RNG call (`0x140458AD0` over the RNG object
  chained at `[[[gs:[0x58]]+0x1F0]+0x118]+0x58`), made when the element's visual
  is created, not a per-position hash. The exact seeding of the RNG object is
  outside this answer; the range formula and consumption site are proven.
- For the viewer: Voada's torcher ship showing the first model is the viewer
  default; the game would roll this weighted pick for each element unless the
  leader/trailer fixed cases apply. The 5th argument allows a supplied fixed
  roll, but the default path is the RNG draw above.
