# Anno 117: the map seed and the random map generator

Asked by the user on 2026-12-29, for documentation only: **no file of our program uses anything on this page**. Anno 117 only;
the page for the other game is `docs/anno1800/engine/world/ANNO1800-MAP-SEED.md`.

All addresses were read on 2026-12-29 in `tools/Anno117.exe` (the installed build). PROVEN means: the instructions were read. The names of
functions come from the game's own log texts (`rdgs::CMapGenerator::...`, source file `...\MapTemplate\Generator\MapGenerator.cpp`):
search the exe for those texts to find the places again after a game update.

## In plain words

- The seed is **one number** that starts a random number generator. The map is then built step by step with it; no picture of the map
  is stored in the seed.
- Same seed, same settings, same game version, DLCs and mods: the same draws, so the same map. Change one of them and the same seed
  gives another map.
- When the game rolls a seed itself it makes a number **from 100 to 10,000** out of the time since Windows started: 9,901 seeds.
- The plan is the one of Anno 1800, but the generator is another one and mines come before fertilities. A seed of
  Anno 1800 says nothing about Anno 117, and a tool written for one game does not work for the other.

## Where the seed comes from (PROVEN)

| What happens | Where | Found again by |
|---|---|---|
| The game rolls a seed (formula 1) | `0x1501a3790` | `imul rdx,rcx,26ADh` at `0x1501a3899`, then `add edx,64h` at `0x1501a38a4` |
| The seed is set in the game setup (`[setup+0x10]+0x18`); refused once the setup is locked (`[setup+0x30]`) | `CGameSetup::SetGameSeed` `0x1437a2970` | text `Set GameSeed {}` |
| A typed seed goes there unchanged | `0x144293a40` | |
| It is saved as `GameSeed` | `0x142939930` | text `GameSeed` |
| A session with a fixed map loads that; all others go to the generator | `0x14e0faad0` | it calls `CreateRandomMap` |

**Formula 1, the roll:** `seed = high32(x * 9901) + 100`. `x` is the first 32-bit number of the generator below, started with
`GetTickCount` (milliseconds since Windows started); `high32` is the upper half of the 64-bit product.

## What else goes in: `MapGeneratorInput` (PROVEN)

Map size +0x08, map type +0x0c (an asset number; 43181 stands for any), region +0x10, sub-region +0x12, island size +0x1a, game type +0x1c,
`RandomSeed` +0x20, `MaxStarterIslandCount` +0x24 (`0x1438df8f0`). Island difficulty and the amounts lie between +0x14 and +0x18 (which is
which: INFERRED, not used here).

## The random numbers (PROVEN)

- **Generator:** RANROT (type B, by Agner Fog), at `+0x20` of the map generator, **not** the Mersenne Twister of Anno 1800. 17 numbers of
  32 bits; start (`0x1482f2e10`): `s = seed`, then 17 times `s = s * 2891336453 + 1`, each result is one number of the ring; two pointers at 0 and
  10; the first 9 numbers are thrown away. One step (`0x1482fa620`): both pointers go down by one (below 0: to 16), then
  `ring[a] = rotl(ring[b], 13) + rotl(ring[a], 9)`, and that is the number.
- **One draw**, `GetRandom(min, max)` `0x1506fb280`, both ends included: `min + high32(x * (max - min + 1))`; for `min = max` nothing is drawn.
- **Shuffling a list**, `0x143198a30`: for i = 1, 2, ... to the end: swap item `i` with a drawn item from 0..i.

## The steps, in the order the game runs them (PROVEN unless marked)

`CreateRandomMap` `0x1438d00a0` -> `GetRandomTemplate` `0x1438ce1a0` -> `CreateRandomMapInternal` `0x1438ceba0`:

1. **The map template**: one of all that fit (filter `0x150707910`), picked by a draw.
2. **The islands**, `DistributeIslands` `0x1438d0af0`: islands named by the template (`0x1438d2570`); random ones (`0x1438d2f10`); third parties
   (`0x1438d38a0`), kind 4, then kind 3; then what is still empty. The places are shuffled, then sorted by kind, highest number first (`0x150713700`).
   *Which island*: `GetMatchingIsland` `0x1438d40e0`; when nothing fits it asks once more as if nothing were placed yet, so an island
   can come twice. *How it is turned*: `AddIsland` `0x1438d5150`, a draw of 0..3 quarter turns unless the template says it.
3. **Moving the islands**, `0x1438d9db0`: 80 offsets in shuffled order as in Anno 1800, but steered by the template: how many rounds
   (`+0x78`; 0 = none), and points that pull the islands (third parties, starter islands, placed islands, else the middle of the
   world; the pull can be switched off, `+0x74`). What each of these switches does exactly was not worked out.
4. **Small decoration islands**, `0x1438d8c70`, if the template allows them.
5. **Mines first**, `DistributeMineSlots` `0x1438d7cb0`.
6. **Then fertilities**, `DistributeFertilities` `0x1438d6000`: the `FertilitySet`s that fit are shuffled and sorted by their
   `Priority`, high first (`0x1438e6610`, `0x150713b60`; the tag's reader: `0x1427df0b0`), the islands are
   shuffled and sorted too (`0x1438ea140`), and each takes the first set it fits. Read only in part.

The conditions of a set are in `assets.xml` as `ResourceSetCondition` (reader `0x1427df0b0`: `Priority`,
region, island type, difficulty, amounts, island size).

## What the game ships (counted in `assets.xml`, 2026-12-29)

74 `RandomIsland`s, 38 map templates, 37 `FertilitySet`s. Island sizes (asset 2002538 `MapGenerator`): Small up to 256, Medium up to 320,
Large and XL up to 432, Continental up to 2048 tiles.

## What was checked, and what is not known

- Checked: the start of the generator, calculated with a program of our own for one start number (1234), gave the numbers the game's own
  function gives; a million clock values through formula 1 gave 9,901 different seeds, 100 to 10,000, evenly spread.
- **Not checked:** the whole page was read from the code. Nobody has recalculated a complete map from a seed and compared it with one
  in the game.
- Not looked up: whether every session gets the seed unchanged (proven only in Anno 1800); the highest seed one can type; the
  draws inside steps 3 to 6 one by one.
- The seed also goes into the values of the chariot racers when `EnableGameSeedInRacerAttributeCalculations` is on; that is not part of the map.

More on the island files: `docs/anno117/engine/world/ANNO117-04-ISLANDS.md`.
