# Anno 117: how a fire incident is shown

Decoded 2026-12-24 in the analysed `Anno117.exe` and the shipped data. The installed exe is newer: only the code of
the damage over time was looked for in it (same pattern at 0x143738567). PROVEN unless a line says otherwise.
Nothing here is evidence for Anno 1800; its own is `docs/anno1800/engine/fire-incident.md`.

**Where the fires stand**

- `CPropertyIncidentInfectable::TryStartInfection` 0x143731050 -> 0x143733860 -> placing 0x143c27560 (object, guid,
  mode, damage), for each entry of EffectsToSpawn.
- How many: between the entry's least and most; with ScaleWithObjectSize the least grows with the object's area / 9;
  at least one; no more than the matching dummies x the effects quality (0.3, 0.5, 0.75, 0.85, 1.0).
- On dummies 0x143c27b00, else 0x143c28130. Reader of DummyData: 0x142965320. The enum of Direction is at
  0x145653ac8: Vertical 0, Horizontal 1; UNKNOWN: its third value.
- Vertical = the dummy's local x axis looks up by more than 0.707 (0x143c27d36, value 0x14631f1b0): a roof's place,
  turned by a quarter. Horizontal = upright: a window or wall. MinDummyHeight and its maximum are checked too.
  Mind the names: Anno 1800 calls the lists the other way round.
- With ScaleWithDummySize the scale is the dummy's extents.x x 2. PickRandomCFG (0x143c28a60) takes one file of the
  entry, without it all are placed.
- Shipped dummies: 867 ifo files with about 4,400. The turned ones stand higher (0.73 of the top) than the upright
  ones (0.61). Local +x of the upright ones looks out of the house (1142 out, 305 in).
- Asset 23870 lists the fires of `library/effects/fire` (window, roof) and the smoke `air/smoke_burning_roof_01..04`.

**How large they burn**

- 0x143734c90: the damage rises evenly from 0 to 255 in the 3000 ms after the start and falls to 0 in the 2000 ms
  after the stop (`StopInfection` 0x143731640). DAMAGE_TRANSFORM of the effect files makes the flames larger with it.

**Used by the viewer**: the burning hole of the slicing tool (`app/burn_fire.py`) takes the effect files, the choice
by direction, walls that burn outwards and the growth by damage. A building's own incident is not shown.
