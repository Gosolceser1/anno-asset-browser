# Anno 117: how a fire incident is shown

Decoded 2026-12-24 in the analysed `Anno117.exe` and the shipped data. The installed exe is newer: only the code of
the damage over time was looked for in it (same pattern at 0x143738567). PROVEN unless a line says otherwise.
Nothing here is evidence for Anno 1800; its own is `docs/anno1800/engine/fire-incident.md`.

**Where the fires stand**

- `CPropertyIncidentInfectable::TryStartInfection` 0x143731050 -> 0x143733860 -> placing 0x143c27560 (object, guid, **[Job 251, WRONG 2026-12-31: installed exe: TryStartInfection `0x1437348d0` (1509 B), helper `0x1437370e0` (996 B, calls ramp `0x143738510` and placing `0x143c2abd0` at `0x1437371ce`/`0x143737337`); old `0x143c27560` lies inside feedback movement tick `0x143c26f80`, not placement; full formulas in `docs/shared/fixes/particles-and-effects.md` Job 251]**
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

- 0x143734c90: the damage rises evenly from 0 to 255 in the 3000 ms after the start and falls to 0 in the 2000 ms **[Job 251, WRONG 2026-12-31: installed ramp is `0x143738510` (220 B), rise clamps minimum 1 (`clamp((now-q[+0x78])/3000*255, 1, 255)`), **refute fix:** fall `t=clamp((now-q[+0x80])/2000*255,0,255)` and byte returns `~u8(int(t))` (falls 255→0 over 2000 ms after stop); constants 3000@0x146324610, 2000@0x1463245f4, 255@0x146324540; see particles-and-effects.md Job 251]**
  after the stop (`StopInfection` 0x143731640). DAMAGE_TRANSFORM of the effect files makes the flames larger with it. **[Job 251, WRONG 2026-12-31: installed StopInfection is `0x143734ec0` (2085 B); stop time `q[+0x80]=now` at `0x143735202`, sound stop at `0x14373521e`, `0x1437383f0(arg1,0)` at `0x143735463` (start path calls 1 at `0x143734c47`; refute fix); shipped IncidentInfection 23870 DamagePerTick 8, timers 1000..5000 ms, CanBeCured 1, MaxInfectionsPerBurst 4, RemovalInterval 720000..960000; see particles-and-effects.md Job 251]**

**Used by the viewer**: the burning hole of the slicing tool (`app/burn_fire.py`) takes the effect files, the choice
by direction, walls that burn outwards and the growth by damage. A building's own incident is not shown.
