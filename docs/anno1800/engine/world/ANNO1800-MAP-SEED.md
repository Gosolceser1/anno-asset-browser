# Anno 1800: the map seed and the random map generator

Asked by the user on 2026-12-29, for documentation only: **no file of our program uses anything on this page**. Anno 1800 only;
Anno 117 works differently in important places (`docs/anno117/engine/world/ANNO117-MAP-SEED.md`).

All addresses were read on 2026-12-29 in the installed `Anno1800.exe`. PROVEN means: the instructions were read. The names of
functions come from the game's own log texts (`rdgs::CMapGenerator::...`, source file `...\MapTemplate\Generator\MapGenerator.cpp`):
search the exe for those texts to find the places again after a game update.

## In plain words

- The seed is **one number**. It holds no picture of the map. It starts a random number generator, and the game then builds
  the map with that generator, step by step, always in the same order.
- Same seed, same settings, same game version and same DLCs and mods: the same draws, so the same map.
- Change one setting (map type, size, island size, difficulty, resources, pirates and traders) and the game picks from other lists
  or draws in another order. The same seed then gives a different map.
- The same goes for a patch, a DLC or a mod that adds an island or a map template: the lists get longer, the picks move.
- When the game rolls a seed itself it takes the time since Windows started and makes a number **from 100 to 10,000** of it.
  So the dice button knows only 9,901 seeds.
- The game has no "seed search". A tool that finds a seed for a wanted map has to run the steps below for one seed after the other
  and look at the result.

## Where the seed comes from (PROVEN)

| What happens | Where | Found again by |
|---|---|---|
| The dice button and a new game setup roll a seed (formula 1) | `0x140352650`; reset of the setup `0x140342e80` | `imul rcx,rcx,26ADh` at `0x140352736`, then `add ecx,64h` at `0x140352741` |
| The seed stands in the game setup, field `+0x94`, and is saved as `GameSeed` | writer/reader `0x14224e840`, `0x1422503a0` | text `GameSeed` |
| A change of the difficulty preset keeps the seed | `0x140343360` | |
| Each session (region) that is created gets the **same** seed, unchanged: setup `+0x94` goes to `RandomSeed` `+0x1c` of the generator's input | `CGameSessionLoader::LoadGameSessionInternal` `0x140725470`, the copy at `0x140725c29`..`0x140725c33` | text `Start load session {}` |
| A session with a fixed map (campaign, chosen map) loads that; all others go to the generator | `CSessionLoaderJob::LoadTemplate` `0x14072f620` | its log name |

**Formula 1, the roll:** `seed = high32(x * 9901) + 100`. `x` is the first 32-bit number of a small generator (RANROT, `0x141fa9410`)
that is started with `GetTickCount` (milliseconds since Windows started). `high32` is the upper half of the 64-bit product, so the
result is a whole number from 100 to 10,000.

A seed can also be typed in. The highest number the input field accepts was not looked up.

## What else goes in: `MapGeneratorInput` (reader `0x14118a890`, PROVEN)

`MapSize` +0x08, `MapType` +0x0a, region +0x0c, sub-region +0x0e, `IslandDifficulty` +0x10, `FertilityAmount` +0x12,
`ResourceAmount` +0x14, `IslandSize` +0x16, game type +0x18, `RandomSeed` +0x1c, `MaxStarterIslandCount` +0x20,
`PossibleThirdParties` +0x28, `IsFirstSessionInRegion` +0x44, `EnforcedMaps` +0x48.

## The random numbers (PROVEN)

- **Generator:** the well-known Mersenne Twister MT19937, at `+0x20` of the map generator, started in `CreateRandomMap` `0x14117ba20`:
  `s[0] = seed`, `s[i] = (s[i-1] xor (s[i-1] >> 30)) * 0x6c078965 + i` for i = 1..623. Twist: `0x140cda800`, constant `0x9908b0df`.
- **One draw**, `GetRandom(min, max)` `0x1411804a0`, both ends included: `n = max - min + 1`; for n = 1 the answer is `min` and nothing
  is drawn; else take a 32-bit number `x`, and take a new one while `x` lies in the last, incomplete round of `n`
  (so that every answer is equally likely); the answer is `min + x mod n`.
- **Shuffling a list**, `0x140aebed0`: for i = 1, 2, ... to the end: swap item `i` with item `draw from 0..i`.

## The steps, in the order the game runs them (PROVEN unless marked)

`CreateRandomMap` `0x14117ba20` -> `GetRandomTemplate` `0x141179dc0` -> `CreateRandomMapInternal` `0x14117a9b0`:

1. **The map template.** All `MapTemplate`s that fit (map size, island size, map type, region, multiplayer or not; filter `0x14f72ecc0`)
   go into a list; `GetRandom(0, count - 1)` picks one. The template says how big the world is and where the island places are.
2. **The islands**, `DistributeIslands` `0x14117c6f0`: islands fixed by the template; islands named by it (`0x14117d9c0`); random islands
   (`0x14117e400`); places of kind 4 and then of kind 3 for pirates, traders and other third parties (`0x14117ebd0`); then what is
   still empty. For random islands the places are shuffled and then sorted by their kind, the highest number first (`0x141193380`).
   - *Which island*, `GetMatchingIsland` `0x14117f590`: from the islands of the place's size, those that fit its island type, region,
     sub-region and game type. First choice: right difficulty and not used yet. If there is none: another difficulty. If there is
     none either: an island that is already on the map. The pick is `GetRandom(0, count - 1)`.
   - *How it is turned*, `AddIsland` `0x1411806f0`: `GetRandom(0, 3)` quarter turns, unless the template says it.
3. **Moving the islands a little**, `0x141185710`: each island that may move tries 80 offsets on square rings (steps of 24 tiles, from -96
   to +96), in shuffled order and in all four turns. It takes a place that touches no other island and stays 16 tiles
   (`[+0x14d0] * 8`, with 2 there) inside the world. Left out when a session that exists already is enlarged.
4. **Small decoration islands**, `0x141184700`, if the template allows them.
5. **Fertilities**, `DistributeFertilitiesV2` `0x141181550`: the `FertilitySet`s that fit the region and the setting are shuffled, then
   sorted by their `Priority` (high first). The islands are shuffled, starter islands first. Each island takes the first set whose
   conditions it meets, and that set is gone for the others.
6. **Mines**, `DistributeMineSlotsV2` `0x141182390`: the same with `MineSlotSet`s; then `ApplyMineSlotSetToIsland` `0x141182f00` draws how
   many mines of each kind there are, `GetRandom(min, max)`.

The conditions of a set (`ResourceSetCondition`, reader `0x1423716c0`): `Priority`, `AllowedRegion`, `AllowedIslandType`,
`AllowedIslandDifficulty`, `AllowedResourceAmounts`, `AllowedGameTypes`, `AllowedIslandSize`, `AllowedIslandLabel`.

## What the game ships (counted in `assets.xml`, 2026-12-29)

187 `RandomIsland`s, 67 map templates, 121 `FertilitySet`s, 36 `MineSlotSet`s. Island sizes (asset 2002538 `MapGenerator`): Small up to 192,
Medium up to 272, Large up to 384 tiles.

## What was checked, and what is not known

- Checked: the start of the small generator was calculated with a program of our own for one start number (1234) and gave the numbers
  the game's own function gives. A million clock values through formula 1 gave 9,901 different seeds, 100 to 10,000,
  evenly spread. (Our Mersenne Twister was checked against the published numbers of the standard, not against the game.)
- **Not checked:** the whole page was read from the code. Nobody has recalculated a complete map from a seed and compared it with one
  in the game.
- Not looked up: the highest seed one can type; every draw inside step 4; which settings the menu's words stand for;
  what else in the game uses the seed (`0x140360c60` starts another generator with it, purpose UNKNOWN).
- INFERRED: that place kinds 4 and 3 are `PirateIsland` and `ThirdParty` (same order as the list of island types).

More on the island files and the pools: `docs/anno1800/engine/resources/ANNO1800-FILE-TYPE-ENGINE-MAP.md`, section 3.
