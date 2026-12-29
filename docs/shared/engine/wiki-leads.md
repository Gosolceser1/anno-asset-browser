# Leads from the community wikis (Anno 1800 and Anno 117): not proven, words and formulas to look for in the exes

Every line in this file is a lead, not a finding. It comes from community wikis, a developer blog or a fan calculator, read on
2026-12-28. Before a line is cited, built or handed on, it is read again in that game's exe or in its shipped data (AGENTS.md,
sections 2 and 3). No number from here goes into the program. A lead for Anno 1800 says nothing about Anno 117, and the other
way round.

How the sources were read: the Fandom wiki refuses page fetches (HTTP 402) but answers its public MediaWiki API
(`https://anno1800.fandom.com/api.php?action=parse&page=<Page>&prop=wikitext&format=json`); the same works for
`anno117.fandom.com`, which is small. The fan calculators are `github.com/NiHoel/Anno1800Calculator` (its `js/factories.js`,
`js/consumption.js`; its `params.js` is generated from the game's `assets.xml`) and `github.com/anno-mods/anno-117-calculator`.

"How sure": **dev** = said by the developers; **data** = taken from `assets.xml` by a tool; **measured** = worked out by players;
**wiki** = written on the wiki with no source named.

Notation: `t` = tons, `min` = minutes, `s` = seconds, `kn` = knots, `P` = productivity as a fraction (1.0 = 100 %).

## 1. Production (Anno 1800)

| mechanic | formula | terms and units | search words | source URL | how sure |
|---|---|---|---|---|---|
| Production rate of one building | `rate = P / T_base` | `rate` in t/min; `T_base` = base cycle time in min, the time for 1 t at 100 %; `P` = productivity | "production cycle", "processing time", "production rate", `CycleTime` | https://anno1800.fandom.com/wiki/Production | wiki, measured |
| Same, for a building that needs electricity | `rate = P / (2 * T_shown)`, where the building runs at P = 2.0 when powered | `T_shown` = time in the construction menu; it "already includes" the +100 %. So the stored cycle time may be twice the shown one, or the shown one with a forced 200 %: which, is the question for the data | "requires electricity", `NeedsElectricity`, "electrified" | https://anno1800.fandom.com/wiki/Production , https://anno1800.fandom.com/wiki/Electricity | wiki, measured — **confirmed 2026-12-29 job 122: stored CycleTime is unchanged (`T_ms=CycleTime_s*1000`); powered building runs P=2.0 (F0=base 1.0 + ElectricityBoost 1.0), so `P/T` stands with P=2; see assets-and-packages.md Job 122.** |
| One cycle | start: 1 t of every input leaves the input storage; end: 1 t of product enters the output storage. A stopped cycle goes on later from the same point | amount per cycle is always 1 t on the wiki | "input storage", "output storage", `Amount`, `StorageAmount` (a modder's note: StorageAmount = 4 * Amount) | https://anno1800.fandom.com/wiki/Production | wiki |
| Electricity | `P += 1.0` (+100 %) for every building that can use it; some produce nothing without it | added to the sum of modifiers | "electricity", "+100% productivity" | https://anno1800.fandom.com/wiki/Electricity | wiki — **confirmed 2026-12-29 job 122: E = effective Electrifiable.ElectricityBoost (default 1.0 = +100 points) added to F0 sum when powered and Industrializable Boosted(default 1) or Mandatory; Mandatory without power pauses P=0 (Pausable bit 9); boosted-only without power E=0 (100 %); see assets-and-packages.md Job 122.** |
| Working conditions | `P += w`, `w` from -0.50 to +0.50 in steps of 0.01, set per good, per workforce tier, per island; off in the Arctic | `w` = change of productivity | "working conditions" | https://anno1800.fandom.com/wiki/Working_conditions | wiki |
| Items, palace, newspaper | `P += sum of item percentages` (the tooltip lists every modifier) | percent points; some items change inputs, outputs or workforce instead | `ProductivityUpgrade` with `Value` and `Percental`, `FactoryUpgrade`, "Trade Union" | https://anno1800.fandom.com/wiki/Production , https://anno-mods.github.io/modding-guide/hier0nimus-tutorials/02-making-new-specialists | data (tag names), wiki |
| How the bonuses combine | the worked numbers fit `P_total = 1 + sum(bonuses)` (added, not multiplied): silo 100 + 100 = 200 %, tractor 100 + 200 = 300 % | see the two rows below | "productivity modifiers" | https://anno1800.fandom.com/wiki/Silo , https://anno1800.fandom.com/wiki/Tractor_Barn | measured (follows from the stated totals) — **confirmed 2026-12-29 job 122: flat points add to base, percent entries summed and multiplied once on (base+flat) (`0x14220e270`); electricity/area/session/main-module added as points then module*FreeArea multiply the sum (`0x140d523b0`); see assets-and-packages.md Job 122.** |
| Extra goods | `output = rate * (1 + sum(1 / N_i))` | `N_i` = "every N-th cycle" of each extra-goods effect; the extra ton costs no input | `AdditionalOutputCycle`, `AdditionalOutput`, "extra goods" | https://github.com/NiHoel/Anno1800Calculator (js/factories.js) | data — **confirmed 2026-12-29 job 122: `0x140d51070` adds `Amount` when `(low32(ownerId+c)+product)%AdditionalOutputCycle==0`, no input; average output/min `(60000/T_ms)*P*(A_out+ΣAmount/Cycle)`; transport booking `0x140d533d0` excludes extras; see assets-and-packages.md Job 122.** |
| Silo (animal farms), fertiliser silo (crop farms) | `P += 1.0`; one extra ton every 3rd cycle; total `2.0 * 4/3 = 2.667` ("266 %") | eats 1 t of grain/corn/teff (or fertiliser) per 5 min = 0.2 t/min | "Silo", "Fertiliser Silo", `productivityUpgrade`, `additionalOutputCycle` = 3 | https://anno1800.fandom.com/wiki/Silo , https://anno1800.fandom.com/wiki/Fertiliser_Silo | wiki, data |
| Tractor barn (crop farms) | `P += 2.0`; one extra ton every 3rd cycle; workforce * 0.5; fields needed * 1.5; total `3.0 * 4/3 = 4.0` ("400 %") | eats 1 t of fuel per 5 min = 0.2 t/min | "Tractor Barn", "+50% no. of modules", `ModuleLimit` | https://anno1800.fandom.com/wiki/Tractor_Barn | wiki, data |
| Workforce shortage | productivity falls "proportionally" to the missing workforce; the shortage of one workforce type is shared equally by all buildings of the island that use that type. Likely `P *= have / need`, not stated | `have`, `need` = workforce of that tier on the island (or in the commuter network) | "workforce", "workforce deficit", "mobilise workforce" | https://anno1800.fandom.com/wiki/Workforce , https://www.anno-union.com/en/devblog-working-conditions | wiki; dev says "partially reduced based on the percentage of workers missing" |
| Missing fields, modules or free space | productivity falls "proportionally" to what is missing (section 3 and 4) | | "insufficient amount of fields" | https://anno1800.fandom.com/wiki/Production | wiki |
| What stops a cycle | paused; input empty; output full; no workforce; fire, explosion or riot; no fertility, no free space, no electricity, no heating | | "production stopped" | https://anno1800.fandom.com/wiki/Production | wiki |
| Carts of a building | `carts = ceil(P)` (1 at 100 %, 2 from 101 %, 3 from 201 %) | each cart holds 10 t; loading takes 20 s (horse cart) or 2 s (truck, when electrified) whatever the amount | "horse cart", "truck", "loading ramp" | https://anno1800.fandom.com/wiki/Production | measured |
| Power plant and workforce | an oil power plant works normally with a shortage and stops below half of the needed workforce | | "Oil Power Plant" | https://anno1800.fandom.com/wiki/Oil_Power_Plant | wiki |

## 2. Production chains and consumption

| mechanic | formula | terms and units | search words | source URL | how sure |
|---|---|---|---|---|---|
| Chain ratio | `n_A * rate_A = n_B * rate_B`; with L = least common multiple of the rates, `n_X = L / rate_X` (bread: grain 1, mill 2, bakery 1 t/min gives 2 : 1 : 2) | 1 t of product always needs exactly 1 t of each input | "production chain", "perfect ratio" | https://anno1800.fandom.com/wiki/Production | wiki |
| Buildings needed (calculator) | `buildings = demand / (tpmin * boost)` and `output = buildings * boost * tpmin` | `tpmin` = t/min at 100 %; `boost` = P | `tpmin`, `percentBoost` | https://github.com/NiHoel/Anno1800Calculator (js/factories.js) | data |
| Consumption of one residence for one need | `c = C * (1 + R) * (1 + N) * (1 + B)` | `C` = base rate in **t per second** (farmers, fish: 0.0004166667 t/s = 0.025 t/min); `R` = rise of the maximum residents (0.2 for +20 %; lifestyle needs do not count); `N` = newspaper change (-0.1 for -10 %); `B` = sum of item bonuses (-0.2 for -20 %) | "consumption rate", "maximum capacity", "base consumption" | https://anno1800.fandom.com/wiki/Needs | measured, base values from data |
| What consumption follows | the maximum number of residents the house could have, not how many live there now | | "max residents" | https://anno1800.fandom.com/wiki/Needs | measured |
| Consumption (calculator) | `total = consumingLimit * tpmin * (100 + newspaper) / 100` | `consumingLimit` = residents that count; `tpmin` per resident | `consumingLimit`, `residentsPerNeed` | https://github.com/NiHoel/Anno1800Calculator (js/consumption.js) | data |
| Need fulfilment | benefits (residents, income, happiness) scale linearly with fulfilment from 0 % to 100 % | | "supply level", "fulfillment" | https://anno1800.fandom.com/wiki/Needs | wiki |
| Statistics screen | rates shown rounded to 1 t/min; graphs get a point every 10 min | | "statistics" | https://anno1800.fandom.com/wiki/Statistics | wiki |
| Anno 117: ratios | guides give ratios from processing times at 100 % (e.g. 1 sheep farm : 2 pileus felters); no formula stated | | "production ratios" | https://www.videogamer.com/guides/anno-117-pax-romana-production-ratios , https://www.gamesradar.com/games/simulation/anno-117-pax-romana-production-ratios-perfect | measured |
| Anno 117: workforce | workforce = population * a "workforce factor" shown in the game; a need fulfilled raises the Population attribute | 8 attributes per residence (population, income, happiness, health, fire safety ...) | "workforce factor", "attributes" | https://anno117.fandom.com/wiki/Population | wiki |

## 3. Farm modules and fields (Anno 1800)

| mechanic | formula | terms and units | search words | source URL | how sure |
|---|---|---|---|---|---|
| Fields of a crop farm | `P_fields = min(1, built / needed)` | a field is one tile; `needed` differs per farm: grain 144, potato 72 | "x / y fields", "modules", `ModuleLimit`, `ModuleOwner` | https://anno1800.fandom.com/wiki/Production_buildings , https://anno1800.fandom.com/wiki/Grain_Farm , https://anno1800.fandom.com/wiki/Potato_Farm | wiki |
| Where fields may stand | next to the main building or to a field joined to it; no radius for crop fields | | "adjacent" | https://anno1800.fandom.com/wiki/Production_buildings | wiki — **WRONG for Anno 1800 player placement, 2026-12-29 job 123: no Main-module adjacency/touch test in code; plant farms radius 0 so no radius test either; `ModuleLimit` count via `0x14108e400` and free tiles/ground/overlap/codes via `0x140b357c0`/`0x140b31da0` decide; adjacency flags +0x74/+0x7C never set in shipped assets; see ANNO1800-OBJECT-STATE-MAP.md Job 123.** |
| Enclosures of an animal farm | `P_modules = min(1, built / needed)`; enclosures must stand inside the farm's radius | size and count differ per farm | "enclosure", "radius" | https://anno1800.fandom.com/wiki/Production_buildings | wiki |
| Tractor barn and the count | `needed = base * 1.5` | one barn per farm; next to the farm or its modules; own road to a fuel station | "+50% no. of modules" | https://anno1800.fandom.com/wiki/Tractor_Barn | wiki |
| Silo placing | inside the farm's radius, own road; one per farm | | "within farm's radius" | https://anno1800.fandom.com/wiki/Silo | wiki |
| Enbesa, irrigation | crop field on dry soil counts 0; an animal module on irrigated soil counts double (the tile next to the module's centre decides) | a canal tile waters 4 tiles around it; one pump feeds up to 250 canal tiles | "irrigation", "irrigated soil", "water pump", "canal" | https://anno1800.fandom.com/wiki/Irrigation | measured |
| Deposits | each covered deposit adds productivity (mines, oil, clay) | | "deposit", "slot" | https://anno1800.fandom.com/wiki/Production_buildings | wiki |
| Blueprint and fields | a farm's fields can be planned as blueprints and are all built when the farm is upgraded | | "blueprint", "ghost" | https://anno1800.fandom.com/wiki/Blueprint_mode | wiki |

## 4. Lumberjack and other forest buildings (Anno 1800)

| mechanic | formula | terms and units | search words | source URL | how sure |
|---|---|---|---|---|---|
| Free tiles | `P_space = min(1, free / 205)` of 240 tiles in the radius | `free` = tiles in the radius without buildings or roads | "free space in radius", "forest density", `FreeAreaProductivity` (a guess at the name, not seen on the wiki) | https://anno1800.fandom.com/wiki/Lumberjack%27s_Hut | measured |
| Cycle | 15 s per ton = 4 t/min, the same in every region; electricity does nothing | | "Lumberjack's Hut" | https://anno1800.fandom.com/wiki/Lumberjack%27s_Hut | wiki |
| First planting | the hut seeds its own trees; the wait is 15 s to 5 min, by how many trees stand in the radius already; shown as a timer when placing | no formula given between the two ends | "plant the trees", "timer" | https://anno1800.fandom.com/wiki/Lumberjack%27s_Hut , https://anno1800.fandom.com/wiki/Production_buildings | wiki |
| Items | "forest density" items lower the number of tiles needed | | "forest density" | https://anno1800.fandom.com/wiki/Production_buildings | wiki |

Regrowth time of a felled tree: not found.

## 5. Ships

| mechanic | formula | terms and units | search words | source URL | how sure |
|---|---|---|---|---|---|
| Speed with modifiers (1800) | `v_bonus = v_base * (1 + s_1 + ... + s_n)` | `v_base` in kn; `s_i` = each speed modifier (item, influence bonus, buff) as a fraction; added, not multiplied | "movement speed", `ForwardSpeed`/`SpeedFactor` (guesses), "Trade Influence" | https://anno1800.fandom.com/wiki/Advanced_Ship_Mechanics | measured |
| Cargo capacity (1800) | `cap = slots * 50 t` | items in slots do not count as cargo | "cargo slot", "50 t" | same | wiki |
| Cargo slowdown (1800) | `v_slow = v_base * (1 - F) * ((load / cap - Th) / Th) * clamp(1 + m, 0, 1)`, only when `load / cap > Th`; `v_final = v_bonus - v_slow` | `F` = "cargo full factor" per ship (schooner, clipper 0.5; cargo ship 0.8; airships 0.4 to 0.8); `Th` = threshold 0.5 for all; `m` = sum of item changes to slowdown (-0.75 for -75 %). Note: the slowdown is taken from the base speed, not from the boosted one | "Cargo Slowdown", "Cargo Full Factor", "Threshold" | same (example: cargo ship 10.4 kn, 275 of 300 t, +32 % speed, -75 % slowdown gives 13.3 kn) | measured |
| Wind, sailing ships and airships (1800) | each ship has a lowest speed (against the wind) and a highest (wind from behind); in between "according to the angle". No curve given. Likely `v = v_min + (v_max - v_min) * f(angle)` | schooner 4.4 to 15.8 kn; clipper 5.5 to 19.8; airships about 1 : 2; steamers have one speed | "wind", "against the wind", "wind direction" | https://anno1800.fandom.com/wiki/Ships , https://anno1800.fandom.com/wiki/Advanced_Ship_Mechanics | wiki |
| Wind changes (1800) | direction is random and changes "every now and then"; the flagship loses a little less against the wind | no period given | "wind direction" | https://anno1800.fandom.com/wiki/Ships | wiki; dev said wind sometimes changes |
| Between sessions (1800) | a per-ship factor for travel between regions ("Session %": 1 for most; airships 0.8 to 1.7; reefer 2) | | "session", "region transfer" | https://anno1800.fandom.com/wiki/Advanced_Ship_Mechanics | data (table), wiki |
| Loading (1800) | `t_load = max(5 s, tons / (r_building * (1 + b_building) * (1 + b_ship)))` | `r_building` in t/s: kontor level 1 and pier 2, level 2: 3, level 3: 5, advanced pier 4, third-party harbours 10; airships load at half | "loading speed" | https://anno1800.fandom.com/wiki/Advanced_Ship_Mechanics | measured; the airship half is marked "needs verification" on the wiki |
| Fleet | "grouped": all sail at the speed of the slowest | | "grouped", "individually" | https://anno1800.fandom.com/wiki/Ships | wiki |
| Damage | hit points left change the speed; no formula | | "hitpoints" | https://anno1800.fandom.com/wiki/Advanced_Ship_Mechanics | wiki |
| Anno 117: modules | Mast: more speed "with the wind", higher top speed and speed between regions. Rows (oars): higher minimum speed, acceleration, smaller turn radius. Rudders: less dependent on wind | no numbers | "Mast", "Rows", "Rudders", "Extra Sail" | https://www.anno-union.com/devblog-modular-ships/ , https://anno117.fandom.com/wiki/Ships_and_Modules | dev (words), wiki |

When sails are set or furled: not found in either game.

## 6. Day and night, game speed, clocks

| mechanic | formula | terms and units | search words | source URL | how sure |
|---|---|---|---|---|---|
| Day/night cycle (1800) | came with Game Update 4 (2019-09-10); the night is shorter than the day; the player can stop the cycle at a time of day | no lengths given | "day night cycle" | https://www.anno-union.com/let-there-be-light/ , https://devtrackers.gg/anno-1800/p/f5f56fe2-devblog-day-night | dev |
| Game speed (1800) | keys "Decrease Game Speed", "Increase Game Speed", "Toggle Pause"; guides name the steps slow, normal, fast, very fast. No multipliers | | "game speed" | https://anno1800.fandom.com/wiki/Keyboard_shortcuts , https://www.ludo.guide/guide/anno-1800/getting-started/basic-controls-and-navigation/game-speed-pause | wiki |

## 7. Construction

| mechanic | formula | terms and units | search words | source URL | how sure |
|---|---|---|---|---|---|
| Blueprint mode (1800) | a blueprint is a "ghost" building: no cost, no upkeep, no workforce; "upgrade" turns it into the real one when the materials are there. With too few materials a building is placed as a blueprint by itself. Key V | | "blueprint mode", "ghost", "upgrade tool" | https://anno1800.fandom.com/wiki/Blueprint_mode | wiki |
| Range colour (1800) | a selected building shows its road range in green, a blueprint in blue | | "range" | https://anno1800.fandom.com/wiki/Roads | wiki |
| Ship construction time (1800) | `t = t_ship * (1 - 0.5 if electrified)`, longer with a workforce shortage "proportionally to the remaining duration and the amount of workforce missing"; never shorter than the optimum | `t_ship` per ship type, minutes | "construction time", "workforce assignment" | https://anno1800.fandom.com/wiki/Sailing_Shipyard | wiki |
| Monuments (1800) | built in stages that need workforce; a shortage makes a stage longer, a big one stops it | | "monument", "construction stage" | https://anno1800.fandom.com/wiki/Workforce | wiki |

Normal buildings: the wiki gives no build time and no word on the build animation.

## 8. Attractiveness, ranges, incidents

| mechanic | formula | terms and units | search words | source URL | how sure |
|---|---|---|---|---|---|
| Attractiveness (1800) | `A = culture + nature + festivity - vulgarity - pollution - instability` | points per island; levels at -1000, -500, -250, -100 ... | "Culture", "Nature", "Festivity", "Vulgarity", "Pollution", "Instability" | https://anno1800.fandom.com/wiki/Attractiveness | wiki |
| Tourist income (1800) | `income = floor(3.6 * A)` per minute with a public mooring; visitors are set anew every 30 min | coins/min; break-even 112 (Old World, upkeep 400) and 70 (New World, 250) | "Public Mooring", "visit" | https://anno1800.fandom.com/wiki/Attractiveness | measured |
| Pollution and happiness (1800) | `H = 5000 / (200 - Pn) - 20` | `H` = happiness effect; `Pn` = negative attractiveness of all polluting factories of the island | "pollution" | https://anno1800.fandom.com/wiki/Happiness | measured |
| Working conditions and happiness (1800) | `dH = -4 * sum(p_i * w_i) / (5 * W) * (1 + I)` | `p_i` = percent change of productivity of production type i (-50 to 50); `w_i` = workforce it employs; `W` = workforce made on the island (surplus) or employed there (deficit); `I` = item reduction; ends at -40 and +40 | "working conditions", "impact of working conditions" | https://anno1800.fandom.com/wiki/Working_conditions | measured |
| Public building range (1800) | counted along roads from the first road tile that touches the building (not diagonal); paved streets reach further than dirt roads; full supply in the dark green part, then falling to 0 % | fire station: 48 tiles on dirt road, 71 on paved street | "influence range", "Building Range", `RangeDirtRoad`/`RangePavedStreet` (guesses) | https://anno1800.fandom.com/wiki/Public_buildings , https://anno1800.fandom.com/wiki/Fire_Station | data (numbers in the info boxes), wiki |
| Radius buildings (1800) | trade union: circle of radius 15 tiles | | "Radius: 15" | https://anno1800.fandom.com/wiki/Trade_Union | data |
| Incident chance (1800) | no formula. Fire: chance per building type, up with productivity, harsh working conditions and electricity, up near a building that has an incident; explosion: much higher while burning. Riot: by happiness (houses) and working conditions (factories). Illness: houses only; up with hard work, pollution nearby and unmet needs; travels by ship. Working conditions change all chances "proportionally". Emergency buildings lower the chance close by | | "incident", "fire", "explosion", "riot", "illness", `IncidentInfectable` (name used by modders; not seen on the wiki) | https://anno1800.fandom.com/wiki/City_incidents , https://anno1800.fandom.com/wiki/Residences | dev (factors), wiki |
| Extra emergency units (1800) | +1 unit at happiness 10, +2 at 30, +3 at 50 | | "mobilise" | https://anno1800.fandom.com/wiki/City_incidents | wiki |
| Incident unlock (1800) | a global population mark once, and a local one per island (illness, Old World: 1500 artisans in all, 1 on the island); a commuter network shares the local mark | | "unlock condition" | https://anno1800.fandom.com/wiki/City_incidents | measured |
| Anno 117: incidents | happen when the attributes fire safety, health or happiness of a place are too low (mostly below 0); crises: inferno (3 burning houses at once), plague (3 sick people at once), uprising; each one solved shortens the crisis by 1 min | | "fire safety", "health", "happiness", "Inferno", "Plague", "Uprising" | https://anno117.fandom.com/wiki/Incidents | wiki |

## Against the known lead

Known lead: `goods per minute = 60000 / (CycleTime * 1000) * amount * productivity`.

- It agrees with the wiki's `rate = P / T_base` when CycleTime is in seconds and amount is 1.
- Two things the lead leaves out: the extra goods (`* (1 + sum(1 / AdditionalOutputCycle))`), which cost no input; and the
  buildings that need electricity, where the wiki divides by 200 instead of 100 (the shown time already holds the +100 %).
  **Confirmed 2026-12-29 job 122: extras are added per cycle in `0x140d51070` (average output/min `(60000/T_ms)*P*(A_out+ΣAmount/Cycle)`), and electricity is E=+1.0 added to F0 (not a doubled CycleTime); Mandatory unpowered pauses P=0 via Pausable bit 9; see assets-and-packages.md Job 122.**
- The wiki says amount is always 1 t per cycle for inputs and output alike.

## Not found

- Wind: the curve between lowest and highest speed by angle; how often the wind turns; wind strength (both games).
- When sails are set or furled (both games).
- Clocks on buildings and whether they show the PC's time (both games).
- Length of day and night; the multipliers of the game speed steps (both games).
- Build time and build animation of normal buildings; time of an upgrade (both games).
- Regrowth time of a tree (both games).
- Incident chances as numbers or a formula (both games).
- Nature and culture points of attractiveness per tile or per ornament as a rule.
- How workforce, fields and the sum of bonuses combine into one productivity (multiplied or the smallest): not stated anywhere.
- Anno 117: production formula, fields, work area, ship speed and cargo: its wiki has no such pages yet.

## Checked against the game's own data and exes (main, 2026-12-28)

What the leads above say, set beside what we read ourselves. The game's data and exe are right where they differ.

| Lead | What the game says | Where |
|---|---|---|
| Lumberjack "205 of 240 tiles free" | A percentage, not a count: `FreeAreaProductivity` > `NeededAreaPercent` 80 (13 buildings), 30 (1), default 60; with `InfluenceRadius`, `MaxWorkerAmount`, `AdditionalWorkerForForestation`, `WorkerPause` | Anno 1800 assets.xml, asset 1010266 (Timber Yard); `anno_research both about NeededAreaPercent` |
| Extra goods every 3rd cycle | PROVEN in the data: `AdditionalOutput` > `AdditionalOutputCycle 3`, `Amount 1`, 178 places (items and buffs) | Anno 1800 assets.xml |
| Game speeds "0.5, 1, 2, 3" (a web summary, not the wiki) | WRONG: the table holds 0.25, 0.25, 0.5, 1, 2, 5 | Anno 1800 exe, 0x145e64ed0 (job 102, confirmed) |
| Sails follow the speed (a web summary) | Incomplete: the tick takes them in after `Walking` > `ShortenSailsAfter` of standing still | Anno 1800 exe, 0x140ddbc40 |
| "CargoSlowdown", "GrowthTime" | These words stand in no file and no exe of either game: the mechanics have other names, look for them from `Walking` and `FreeAreaProductivity` | `anno_research both about` |
| Clocks on buildings | No source found; the user sees the PC's local time; open as job 115 | - |

The studio's own file of the properties, `data/config/export/main/asset/properties-toolone.xml` (Anno 1800), is not read by our tools yet (job F44 of `files`).

