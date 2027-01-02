# Polishing the Show menu of the exploded view (Anno 117 and Anno 1800)

User, 2026-12-25: "make a plan what needs polishing", "people don't get affected or the main ground", "keep analyzing
what is not getting affected", "think like an animation director". Seen on films (five moments of each effect) of
1800 `heavy_06` and 117 `theatre_01`. All looks and times are the viewer's own choice, not values of the games.
Speed is measured apart (`docs/shared/fixes/performance.md`). Tick a line off only after it was seen in a new film.

Sections are in the order they were written; a later one can correct an earlier one and says so there.

## Contents

- [Open issues](#open-issues)
- [Directing assembly and damage](#directing-assembly-and-damage)
- [Editing a motion in two poses](#editing-a-motion-in-two-poses)
- [Disaster effects in the installed games](#disaster-effects-in-the-installed-games)
- [Impact physics in the viewer](#impact-physics-in-the-viewer)
- [Starting and replaying shows](#starting-and-replaying-shows)
- [The director's rules, for every effect](#the-directors-rules-for-every-effect)
- [A. What does not take part (all effects, worst first)](#a-what-does-not-take-part-all-effects-worst-first)
- [B. Holograms](#b-holograms)
- [C. Take apart](#c-take-apart)
- [D. Assemble](#d-assemble)
- [E. Camera](#e-camera)
  - [Rules for filming a destruction (researched 2026-12-25)](#rules-for-filming-a-destruction-researched-2026-12-25)
  - [Into the building (user's wish, 2026-12-25: "these buildings have things inside to show too")](#into-the-building-users-wish-2026-12-25-these-buildings-have-things-inside-to-show-too)
- [F. Time: where it slows down, where it speeds up (user's wish, 2026-12-25)](#f-time-where-it-slows-down-where-it-speeds-up-users-wish-2026-12-25)
  - [What the films did (looked up 2026-12-25)](#what-the-films-did-looked-up-2026-12-25)
- [G. What a destruction and an assembly need (user's wish, 2026-12-25)](#g-what-a-destruction-and-an-assembly-need-users-wish-2026-12-25)
- [Order](#order)
- [H. Seen on the pictures of all effects (2026-12-25, 75 stills, nine buildings)](#h-seen-on-the-pictures-of-all-effects-2026-12-25-75-stills-nine-buildings)
- [I. Installed 2026-12-25, 17:33, and what the films of it still show](#i-installed-2026-12-25-1733-and-what-the-films-of-it-still-show)
  - [The effects in Rust (rust/effects, anno_effects.dll, 2026-12-25, version 12)](#the-effects-in-rust-rusteffects-anno_effectsdll-2026-12-25-version-12)
  - [The program without Python (rust/app, anno_asset_browser.exe)](#the-program-without-python-rustapp-anno_asset_browserexe)
  - [The open model: facts, texture pictures, parts tree, dust of floors (2026-12-26, all in rust/app)](#the-open-model-facts-texture-pictures-parts-tree-dust-of-floors-2026-12-26-all-in-rustapp)
  - [Broken pieces, cracks, swinging lamps, film to the front, and small rows (2026-12-26, all in rust/app)](#broken-pieces-cracks-swinging-lamps-film-to-the-front-and-small-rows-2026-12-26-all-in-rustapp)
  - [Command line of the extraction, and an unknown game folder (2026-12-26)](#command-line-of-the-extraction-and-an-unknown-game-folder-2026-12-26)
- [Out of an explosion, Blast after blast (in the project since 2026-12-26, 21:24)](#out-of-an-explosion-blast-after-blast-in-the-project-since-2026-12-26-2124)
- [The black hole is seen (2026-12-27)](#the-black-hole-is-seen-2026-12-27)
- [The whirlwind is seen (2026-12-27)](#the-whirlwind-is-seen-2026-12-27)
- [Windows that burst, Anno 1800 (G5, 2026-12-27)](#windows-that-burst-anno-1800-g5-2026-12-27)
- [Bits of the building itself (G2 for Anno 1800, 2026-12-27)](#bits-of-the-building-itself-g2-for-anno-1800-2026-12-27)
- [What falls late falls to the end (2026-12-27)](#what-falls-late-falls-to-the-end-2026-12-27)
- [What the games ship that no show uses (2026-12-27; the user chooses, nothing is built before)](#what-the-games-ship-that-no-show-uses-2026-12-27-the-user-chooses-nothing-is-built-before)
  - [Anno 1800](#anno-1800)
  - [Anno 117](#anno-117)
- [Polish pass, 2026-12-27](#polish-pass-2026-12-27)
  - [Mended](#mended)
  - [Faults that are left](#faults-that-are-left)
  - [Not looked at yet](#not-looked-at-yet)
- [Nothing is a spectator: what answers in each show, by numbers (S4, 2026-12-27)](#nothing-is-a-spectator-what-answers-in-each-show-by-numbers-s4-2026-12-27)
- [Heavy things feel heavy: the speed of the heaviest piece in Assemble (S5, 2026-12-27)](#heavy-things-feel-heavy-the-speed-of-the-heaviest-piece-in-assemble-s5-2026-12-27)
- [The film camera where the numbers say it loses the building (S3, 2026-12-27)](#the-film-camera-where-the-numbers-say-it-loses-the-building-s3-2026-12-27)
- [The quay is ground (S8, 2026-12-28; decided by the main chat)](#the-quay-is-ground-s8-2026-12-28-decided-by-the-main-chat)
- [What is left of a building smokes (S7, 2026-12-28)](#what-is-left-of-a-building-smokes-s7-2026-12-28)
- [Nothing is a spectator, the new parts (S8, 2026-12-28)](#nothing-is-a-spectator-the-new-parts-s8-2026-12-28)
- [Every show gives a sign soon after the click (S18, 2026-12-29)](#every-show-gives-a-sign-soon-after-the-click-s18-2026-12-29)
- [The woodcutter at work (S19, 2026-12-29: what the files carry, and the walks of both games)](#the-woodcutter-at-work-s19-2026-12-29-what-the-files-carry-and-the-walks-of-both-games)
- [A production chain as a scene and a show (S17, 2026-12-29: findings and plan; steps 1 to 4 built)](#a-production-chain-as-a-scene-and-a-show-s17-2026-12-29-findings-and-plan-steps-1-to-4-built)
- [The building in hand of the build mode (S20, 2026-12-29)](#the-building-in-hand-of-the-build-mode-s20-2026-12-29)
- [Who works on the fields of a farm (S21, 2026-12-29)](#who-works-on-the-fields-of-a-farm-s21-2026-12-29)

## Open issues

Only what is open in the Rust program on 2026-12-28; the older remarks "OPEN" further down are of the day of their section.

**Seen, not mended**

- After "Blown up" small bits, mostly tiles and window panes, still hang over the heap; counted on eight objects (section "Nothing is a spectator, the new parts").
- The empty pictures and fast turns of 2026-12-28 are mended but for about 9 of 120 objects, by numbers; nobody has watched them as a film. See "Faults that are left".
- All of Assemble on a house: at 0.12 and 0.25 s much of the picture changes at once (late pictures or shadow; a question for `drawing`).

**Never looked at**

- `object_movers_06`; the slowest picture of each show; the sounds of the shows by ear; the show that comes when an object opens.
- Ways of people and dust in the wind while Anno 117 objects open.

**Wanted, not begun**

- What the games ship and no show uses: the list in "What the games ship that no show uses"; the user chooses.

## The director's rules, for every effect

1. **Five beats:** warning, action, hit, aftermath, rest. Something small moves before something big does: dust
   trickles, lamps flicker, people look up. After the hit 1 to 1.5 s in which only dust and small things move.
2. **One big moment.** Everything before leads to it, nothing after is as big.
3. **Weight:** heavy things start late, turn little, stop hard and press the ground; light ones start first, go
   furthest, bounce and settle last.
4. **Nothing is a spectator.** Ground, people, plants, cloth, fire, smoke and lamps all answer to the same force, the
   nearest first, the furthest last.
5. **Overlap:** no two pieces start or stop in the same picture; never a still picture of more than 0.3 s.
6. **An end:** what was taken apart comes back as a movement, not as a see-through ghost.
7. No confetti, no fireworks. The big pieces stay in the picture.

## A. What does not take part (all effects, worst first)

State of 2026-12-25, Python program; the file names in the last columns are its own. What answers in the Rust program, by numbers:
"Nothing is a spectator: what answers in each show".

| # | Thing | Now | Should | Where | Who |
|---|---|---|---|---|---|
| A1 | Lowest floor | done: seen on film (theatre_01, heavy_06) | cut off over the ground, flies like the others | `exploded_layers.ground_of`, stories of `Split` | freezing session |
| A2 | Main ground | done: seen on film | see the table in C | `at()` of assembly, disassembly | effects session |
| A3 | People on the ground | thrown, seen on film; nobody comes to lie beyond the ground's edge (`held`); one in the air beside theatre_01 is still open | light bodies: `push(place, seconds)`, nearest first | `riders.py` with the flight's push | both |
| A4 | Fires, smoke | done: stay on their pieces, seen on film | thin out with the piece, end at the floor | `Explosion.carry_effect` | freezing session |
| A5 | Lamps | built: dims and turns with its piece, its beam in the air too (same lamp records), not filmed | turn and dim with the piece | `Explosion.carried` | freezing session |
| A6 | Plants, flags, cloth | built (`effect_wind.py`), not filmed | the wind of the effect, strong, its way | `_advance_plant_wind`, cloth | freezing session |
| A7 | Sounds | built (`ViewerSound.hush`: all sounds by the share of the building that is there), not heard | quieter as their piece goes | `viewer_sound` | freezing session |
| A8 | Ground in holograms | black until the real picture | drawn in the hologram's look | hologram_looks | holograms session |
| A9 | Cut lines | done: none while an effect plays | none while an effect plays | `exploded_tool.lines` | info card session |
| A10 | Small things of the ground | 117 `residence_tier03_01_heron`: a door and beams stay: things 18 to 21 count to the ground piece | go with the house | hosts of small things | holograms session |
| A11 | Chips (1800) | built (`rubble_1800.py`), not filmed | solid rubble of the game by brick, wood, stone | `debris.py`, `landing_hits.py` | freezing session |
| A12 | Shadows of fading pieces | whole until half faded, then gone at once | built: thin out with the piece (`_SHADOW_FRAGMENT_SHADER`), not filmed | gl_viewer | freezing session |
| A13 | Lava rivers (117) | stay when the ground heaves or tilts | built (`Explosion.ground_pose`), not filmed | gl_lava_117 | freezing session |
| A14 | Water basins | go with their piece: drawn by the same shader as walls (read in the code) | nothing to do | gl_viewer | - |

A1, the reason (measured): the floor of the lowest storey is as flat and wide as ground, so `ground_in` took it for ground
with all walls on it: `theatre_01` 0.7 to 1.5 m, 58,343 triangles; `celtic_townhall` 0.3 m, 101,785. `scene_of` is right.

Not looked at yet: water of basins, lava, light in the air (`light_volumes`), shadows of fading pieces.

## B. Holograms

All eight: the ground is missing (A8); 30 % and 52 % of the time are the same picture; people and smoke come last.
Beats: a point of light, the lines run, one pulse from the middle through all of it, it turns real, people start.

| Effect | Wrong | Should |
|---|---|---|
| Hologram build-up | rests in the middle | the pulse runs up; floors flicker as they lock |
| Blueprint | the same | measuring lines draw first, then the walls |
| Glass cubes | the same | cubes turn over one after the other |
| Energy shield | the same | hit once from outside, waves run over it, bursts |
| Falling code | the same | code never stops falling; faster before it turns real |
| Faulty signal | the same | breaks off once completely, then comes for good |
| Forged | even red noise, no form | hot at edges, dark where it cools, cools upwards |
| Golden dust | the same | dust streams in from outside, not on the spot |

**The games' own blueprints (2026-12-26, `rust/app`, user: "we forgot the real holograms"):** Show > "Blueprints of the game": the
building as its own game draws it planned, being built and being upgraded. Each game has only its own looks; colours, lines and
how long the effects last are read from the exe, the settings and the Mesh of the asset (`files/src/plans.rs`), the looks from ghost.fx
(`render/src/planned.rs`). Ours: which comes after which, how long a plan stands, the camera. Not there, by name: `GhostHolographic`
with its lines, the outlines. Since 2026-12-28 there: the red hologram of Anno 1800 (`GhostSolid`, held where it may not stand) and the
dust of each game at the start of a site. How Anno 117 shows what one holds is UNKNOWN and not shown. INFERRED: props are drawn with the body.

**An airship drops bombs (2026-12-26, user's wish):** `effects/src/raid.rs`, `raid_ride.rs`, `app/src/airship.rs`: it flies over the building,
its shadow goes over the house, each bomb ends at the roof that it breaks, the last one brings down the rest. How it flies is ours. Its nose
is at the low end of x in the picture (`airship.rs::flown`; until 2026-12-26 it flew sideways). It is the armed one of middle size
(`airship_agile_medium_attack`, 9.0 long; the largest one, 14.2, hid a house and took 96 MB more on the graphics card). The camera stands on
the ground before the building, the ship comes over its head into the picture; then it goes after the first bomb to the roof, under the hull,
and from the hit on back until all is seen: that in real seconds, because time nearly stands still at a hit. By numbers something is in every
picture: the building, the ship or the bomb (`show_numbers.rs`, "nothing is in the picture").

**Who is far away (2026-12-26):** in the open viewer each of the people, animals and carts goes at a distance of its own, as in the games
(`feedback-actors-timing.md`, "Thinning by distance"): people between 100 and 110 m at the highest level of ViewDistance. In a show, a film
and with `--still people` all of them stay, because the camera of a show goes far away on purpose.

**On the water (2026-12-26):** what the games put on the water (`Catalogue::is_on_water`) raises no dust in a show. A piece that goes under throws
up water, a mast all along; where one breaks away or lands on the wreck, splinters: the files that each game has for a shot into the water and
into wood (`app/src/splashes.rs`). When, where and how large is ours (`effects/src/wet.rs`).

**All shows by numbers (2026-12-26, `app/src/show_numbers.rs`; run with `ANNO_GAMES`, `-- --ignored`):** a house and a large building of
each game (`residence_tier02_01`, `heavy_04`; `residence_tier02_01`, `tavern_01`), every show, 60 pictures a second, without the card.

| Found | Before | Now |
|---|---|---|
| Airship: the hull over the picture | all of it, 1.6 s long | 26 % at the most |
| Airship: the camera turns in one second | 294 degrees | 34 |
| Airship: neither building nor ship nor bomb in the picture | 4 s long (seen in the film, no number told it) | never |
| Airship: nothing moves in the slow motion at the hit | 1.5 s | 0.3 s |
| Way to the gun and to the airship: the same | 112 | 55 and 34 with the ride itself, all others 30 to 33 |
| A show ends with a leap | none | none |
| A chunk leaps when it lands ("Lifted and slammed", "Felled like a tree") | up to 0.43 of the size | none left since 2026-12-26 (118 runs measured again): a chunk keeps the turn that its piece had when it landed |
| Gun and airship: nothing moves before the first shot | up to 7.5 s | at most 0.25 s: the crews load, the barrel or the arm goes, the ship comes nearer; the first shot falls 0.14 to 0.18 s after the camera is there |
| The calm round before them | left out | is back (user: "show 360 first"): with it the first shot falls 27.3 to 27.8 s after the start; the camera rides back to the gun with the house in the picture and turns at most 68 degrees a second |
| Empty pictures: nothing of the building, no ship, no shot in the picture | up to 1.6 s, 2.3 s with the way back | at most 0.8 s, 1.0 s with the way back (196 runs on four buildings, 2026-12-27) |
| Pieces beside the picture | not counted | counted since 2026-12-27; an explosion throws single pieces far out of the picture, whatever the distance of the camera (tried up to six times as far), and they come back |
| A gun from waiting to firing | crew and arm leapt into another pose | a fade as in each game (1800 0x141dbc810, 0x142399c10; 117 0x142528230, 0x14247836d): at most 0.03 (1800) and 0.08 (117) of its size from one picture to the next |
| Hippodrome and Colosseum (all 32 shows of each): seen from inside | many shows never | every show sees the floor for at least 4.1 s, by the flight through the pieces or by 2.5 s of rest in the end (`film_camera.rs::RESTS_IN`) |
| "Flown through" in the Hippodrome: the camera stands still in the middle | 1.03 s | goes on (`Doing::glides`) |

## C. Take apart

All twelve: ghost at the end (rule 6), ground and people still (A2, A3), fences and crates land beside the plate on nothing.

| Effect | Wrong | Beats it should have | Ground | People |
|---|---|---|---|---|
| Blown up | 117: big walls stand up again, slid aside; 1800: hall hardly moves; all lies by 30 % | flicker, light inside, burst from low to high, rain of stones, dust | hard jolt, tilts for a moment | thrown outwards, nearest hardest |
| In slow motion | good in 1800; same standing walls in 117 | time brakes just after the burst, runs on at the hit | jolt runs outwards slowly | hang in the air |
| Earthquake | nothing before 30 %, no dust | tremor, dust trickles, cracks open, floors fall one by one | rocks and heaves all the time | stumble, fall |
| Lifted and slammed | hardly any dust | groan, lifts, hangs, falls, ring of dust | lifts too, slams back | float up, drop |
| Collapsing | dust good, 117 on one side only | legs give in, floor on floor, cloud rolls out | sags under the heap | run from it, covered in dust |
| Felled | turns as one rigid block | leans, creaks, breaks in the middle, whips down | jolt along the line of the fall | on that side thrown |
| Storm | no wind to see | flags first, tiles, roof, walls | shakes | swept away, light first |
| Whirlwind | no column | column of dust forms, takes small, then large | tears loose last | sucked up, round it |
| Losing its weight | good | small things rise first; everything at once on the hit | heaves up, slams | float, drop |
| Black hole | no hole; pieces gone at 65 % of the way | light bends to it, threads of dust, pieces stretch in | goes in last | before the walls |
| Swallowed | fires burn below the ground; dust hangs in the air where the roof was | cracks, tilts, goes down in jerks, dust shoots up | sags in the middle | slide to the middle, sink |
| Lifted off | good | each piece loosens with a small jerk | calm | look up; go with their piece |

## D. Assemble

All thirteen: confetti (A11), dust like a hat round the tower, big pieces cut off by the edge of the picture.
Beats: the ground lands with weight, pieces come light to heavy, the last one is the heaviest hit, dust settles, people walk.

| Effect | Wrong | Should |
|---|---|---|
| From the middle outwards | walls outside the picture | each ring pushes a wave of dust before it |
| From the outside in | the same | the middle drops in last, everything jumps |
| Floor by floor | poles float in alone | each floor harder than the one before |
| Raining down | one large block tumbles | small first, tumbling less near the ground |
| Growing | dust hangs in the air over it, fires below | earth breaks open, crumbs roll off the walls |
| Wave | good | the wave runs through the ground too |
| Whirlwind | one wall fills the picture | starts high and wide, gets narrow |
| Orbit | good | each docking pushes the others a little |
| Magnet | still for the first 30 % | pieces tremble, turn to it, snap faster and faster |
| Rebuilt from its ruin | still for the first 30 % | stones twitch, roll together, rise |
| Pop-up card | one huge block swings | folds floor by floor, each opens the next |
| Clockwork | no turning to see; nothing until 52 % in 117 | turns in ticks with a stop at each |
| Explosion backwards | same picture at 8, 30 and 52 % | creeps, then faster and faster into one bang inwards |

## E. Camera

Seen on `theatre_01`. The foundation, which the games hide in the ground, fills half of the picture in all seven: the
camera should frame what stands over the ground. "Slowly closer", "Away from close by", "Straight from the front" and "Past it,
sideways" cut off the edge of the building or its ground. "Once around it": the far side is dark; the light should go along
a little. Not checked: jumps at start and end.

### Rules for filming a destruction (researched 2026-12-25)

1. Show the whole building first, then settle, then break it. The turn before it is calm: a pan
   needs about 7 seconds for a picture's width at 24 pictures a second
   ([RED](https://red.com/red-101/camera-panning-speed)); more pictures a second allow more.
2. Start at three quarters, not flat before a side: two sides give depth
   ([Videomaker](https://www.videomaker.com/how-to/shooting/your-complete-guide-to-camera-angles/)).
   Of the four sides take the broad one that the sun shines on (our own choice).
3. Low makes it big ([Inverse](https://www.inverse.com/entertainment/sci-fi-minature-explosions-star-wars-independence-day));
   from above one sees where things fall. So low before the blast, higher afterwards.
4. The main camera stands still when it breaks; a moving one belongs to the aftermath
   ([befores & afters](https://beforesandafters.com/2020/03/20/splosions-and-the-x-files-movie/)).
5. Leave room for what flies: the picture is wider than the building. No source gives a number.
6. No source found says how to light dust.

### Into the building (user's wish, 2026-12-25: "these buildings have things inside to show too")

- `app/open_middle.py` finds the room inside from the shape alone, for both games: seen from above the model is a map of
  heights, and where water poured on it would stand deep there is a room. It gives the middle, the long way, the free
  floor, the rim, the lane with the least in the way, and the height of what stands at any place.
- Tried without a window: Anno 117 `coliseum_large_02` (floor 10.2 by 7.6, rim 8.7), `hippodrome` (38.8 by 9.8) and `theatre_01` (floor 3.6 by 2.2,
  rim 3.3) have a room; `celtic_townhall`, `temple_neptune` and Anno 1800 `cultural_02_main`, `palace_tower`, `heavy_06`,
  `airship_hangar_moderate_04`, `electricity_02` have none. No Anno 1800 building with a room was tried yet.
- The flight itself (over the rim, low along the floor, up and out to the front) belongs to the film camera. Done in Python
  (`app/inside_flight.py`, used by `app/film_camera.py`) and moved to Rust: `rust/effects/src/inside.rs` (`Room`, `Inside`), made by
  `goes_inside` in `rust/effects/src/film_camera.rs`; the room comes from `rust/effects/src/open_middle.rs` through
  `rust/app/src/ways_in.rs`. Read in the code by the main chat on 2026-12-27; NOT seen in a picture of the Rust program by it yet.

## F. Time: where it slows down, where it speeds up (user's wish, 2026-12-25)

**Built and filmed on 2026-12-25** (`app/effect_pace.py` says when, `app/slow_motion.py` is the clock).
Before, 1 of 25 effects had slow motion and none ran faster. The tables hold what is built.
All of this is a look of the viewer. Pace 1 = as always.

Rules:

1. One change of time in an effect, for its one big moment. Some get none, on purpose.
2. Slow *before* the hit (the top of the throw, the tipping point, the last stone), never during
   it: the hit is at pace 1 and followed by a stop, then dust and shake. The stop goes by the
   weight of what hits: 0.03 s for light, up to 0.2 s for the one largest blow.
3. Heavy things never fall faster than pace 1: that makes them small and light.
4. Faster only for what repeats (the middle of a long build), for pulls and whirls, and the way back.
5. Into slow motion quickly (0.15 to 0.25 s), out of it more quickly still. Never a jump.
6. The moment is found by the event (peak, hit, last piece), never by a typed second: buildings
   differ. It is that of the heaviest piece.
7. One clock for all: pieces, ground, people, dust, smoke, flags, wind, sound, camera shake. Only
   the camera goes on in real time: it moves while the world stands.

| Take apart | Change of time |
|---|---|
| Blown up | none; a stop of 0.09 s at the burst. Stays the fast one of the two |
| Blown up in slow motion | burst at 1, brakes at the top of the throw to 0.09 for 2 s, falls at 1 |
| Bullet time: once around it, flown through | nearly stands (0.015) for 16 s at the top of the throw; the camera moves only then |
| Bullet time: under fire | 0.0135 for 9 s while the slugs come in, 0.12 for 0.9 s at the top of the throw |
| Earthquake | never while it shakes (looks like jelly); 0.35 for 0.6 s as the ground floor gives in, stop when the house hits |
| Lifted and slammed | 0.2 for 0.8 s at the top of the second lift, where it hangs in pieces, down at 1, the longest stop of all |
| Collapsing | none: that nothing stops it is the fright |
| Felled like a tree | 0.35 for 0.7 s as it passes its balance, stop when it strikes |
| Storm | 0.3 for 0.6 s as the largest roof piece tears off |
| Whirlwind | 0.8 rising to 1.6 as it winds up; no slow motion |
| Losing its weight | 0.15 for 0.6 s just before the weight returns, crash at 1 |
| Black hole | 1 rising to 1.8; the last piece hangs at the edge at 0.25 for 0.6 s, then gone |
| Swallowed | 0.5 for 0.6 s as the last of it goes under |
| Lifted off | first three at 1, the middle at 1.8, the last at 0.6 |
| The way back, all | one curve, slow at both ends and fast between, 1.8 to 3.2 s, shuts with a blow |

| Assemble | Change of time |
|---|---|
| Middle outwards, outside in | first three at 1, the middle at 1.6 (more looked hurried), the last piece 0.35, falls at 1 |
| Floor by floor | the roof only: hangs at 0.25 for 0.6 s, falls at 1, stop |
| Raining down | time nearly stands (0.1) for 1.2 s in the middle, camera goes round, then all falls |
| Growing | 1.4 like a time-lapse, the top at 0.6 |
| Wave | none: the even beat is its beauty |
| Whirlwind | 1.5 falling to 0.7 as it settles |
| Orbit | none but the last docking: 0.5, stop |
| Magnet | the last piece 0.5, snaps at 1, stop |
| Rebuilt from its ruin | first stones 0.6, then 1.6, the last stone 0.35 |
| Pop-up card | none: quick and light |
| Clockwork | none: a machine keeps time; it stops dead |
| Explosion backwards | hangs at 0.1 for 1 s when furthest out, rushes home at 1.5, the last quarter and the bang at 1 |

Holograms: none. Their scan line is a machine as well.

### What the films did (looked up 2026-12-25)

What the people who made them say; ramp times are given nowhere, so ours stay our own.

| Film | What is known | For us |
|---|---|---|
| Inception, café | blasts start at 24 pictures a second and are ramped down to 1,000 as if in treacle; debris hangs | Blown up in slow motion: real time first, then brake |
| X-Men, Quicksilver | 3,200 a second, still not still enough: what hangs was made in the computer, nearly frozen; an early camera as fast as he is lost the viewers | Raining down: nearly still, and a calm camera |
| Matrix | time stands, the camera goes on round it | the camera is on real time |
| Doctor Strange | plain reverse was not enough: the return was timed by hand, pieces leave in different ways, sound leads them | Explosion backwards and the way back get their own rhythm |
| 2012 | towers rock first (by hand), then break; large parts first, then small, dust last | Earthquake, Felled: rock, then give in |
| San Andreas | ground floors give in first, as in the real city; dust is "its own character" | Earthquake: is so already |
| 300 | shot at up to 100 a second, to linger on the blow | slow before the hit |
| Game of Thrones titles | things of wood and metal rise as the camera comes by | Clockwork: the camera leads |
| Models of houses | filmed faster by the square root of the scale, or they fall like toys | see the text after this table |
| Games, hit stop | 2 to 3 pictures for light hits, up to 0.2 s for the last blow; the sound at its start | the stop at the hit |

Nothing was found on how "Man of Steel" timed its beam that lifts and slams.

**Pieces fell as fast in a large building as in a small one** (measured with a made-up house of 16
pieces and the same one three times as large): Collapsing 0.69 s for 5 m and for 16 m, where gravity
needs 1.05 and 1.82 s; Blown up 0.69 s for 8 and 25 m (1.3 and 2.25 s); Losing its weight 0.81 s for 11
and 34 m (1.5 and 2.6 s). That is what makes a coliseum look like a toy. Taken that one unit is one
metre. Built: the whole show takes longer by the
square root of the size (`effect_pace.longer`), so falls, sways, throws, people, ground and dust stay
in step: 1 up to a diagonal of 6 units (a house), at most 1.5. Walkers and flags keep their speed.

- Built, not filmed: in slow motion the walkers, chimney smoke, flags, cloth and sounds of events
  went on at full speed; `Shows._brake` now slows their clock by `flight.runs`. A sound that goes on
  all the time (wind, crowd) keeps its speed. (freezing session)

## G. What a destruction and an assembly need (user's wish, 2026-12-25)

From two answers of Google AI (51 and 21 points, leads only), four films of real collapses looked at second by second,
the app's code and the names of the files in both games. "Ships" = a file with that name is in the game; not opened yet.

There already: large pieces that break again, bits of stone and wood, dust, lamps that flicker, trembling and trickling
before an earthquake, people, plants, cloth, smoke and water that feel the blow, loose things that swing and fall over,
bump of the picture, shadows, slow motion.

Missing, most important first:

| | What | Anno 1800 ships | Anno 117 ships |
|---|---|---|---|
| G1 | rubble that stays: bits vanish after 0.35 to 0.8 s (`debris.RESTS`) | `3rd_party_10_rubble_01-03`, `temple_kit_rubble_01-02` | `egyptian_rubble_pile_*` (Egypt only), `splinter_rubble_*` |
| G2 | roof tiles that slide off one by one | NOT FOUND by name | `roman_single_shingle_000-002` |
| G3 | splinters where timber breaks | planks in use, splinters NOT FOUND by name | `roof_splinter_wood_01-04` |
| G4 | cracks in the ground and a hollow under the hardest hit, until the way home | `crack_decal_01-06`, `crater_01/02`, `impact_crater_01` | `crack_decal_*` |
| G5 | window panes that burst | broken glass NOT FOUND by name | the same |
| G6 | cracks that run over the walls before they break | NOT FOUND by name | the same |
| G7 | some last stones that roll down seconds later | bits in use | bits in use |
| G8 | pale dust that stays lying on the ground and on roofs | none needed | none needed |
| G9 | assembly: bits tremble on the ground, then fly back with their piece, the last ones late | bits in use | bits in use |
| G10 | assembly: lamps go on one after another at the end, then the chimney smokes | the building's own | the building's own |

Files opened on 2026-12-25: the tiles (`roman_single_shingle`) have their material only in the Roman ruins, the
splinters only in the Celtic destroyed roofs, so both are picked out of those by the name of their texture
(`rubble_117.py`). Both games ship `crack_decal_01` to `06`; craters only Anno 1800 (those of Anno 117 were not looked for
beyond the name). Written, in a copy of the app, until the films are looked at: G1, G2 and G3 (Anno 117), G4, G7, G8,
G9, the lamps of G10. Open: G2 and G3 for Anno 1800, G5, G6. The chimney smoke of G10 is in the Rust program.

Left out on purpose: glowing sparks (they looked like fireworks), steel rods, burst water pipes and cars (not in these
houses), dirt on the lens.

## Order

Replaced: the order of the first days (2026-12-25). What is next stands in `work-lists.md`, section "shows".

1. A1, A2, A3 (they change nearly every film). 2. A11, A4, A5, A9. 3. C from the top. 4. D. 5. B with A8. 6. A6, A7, A10.
After each: new film of both buildings, people on, before and after side by side; then the time per picture.
Ready with the effects session, not seen yet: pieces lie on what is under them, poles go into the ground, heaviest ones
are pressed in, black hole fades late.

## H. Seen on the pictures of all effects (2026-12-25, 75 stills, nine buildings)

One still at 2.8 s of each effect, one building per effect; what a still cannot show is not in here.

| Seen | On | What to do | Whose |
|---|---|---|---|
| Start angle at a narrow, dark side | Alder Council | broad sunlit side, three quarters (section E) | camera |
| "Blown up" untouched for up to 2 s | museum, Alder Council | shorter wait, or signs before it: dust at joints, trembling | effects |
| Dust hides the whole building | temple, hangar, Alder Council | done: thinner between the camera and what breaks | dust |
| Dust hangs in the air like a lid, clear below | museum, Alder Council | done: most of it on the ground, down the walls | dust |
| Pieces hang in the air at the end (head and arm of a statue, a roof gable) | statue_theatre_01 (117), cultural_02_main (1800) | done in Rust 2026-12-26 (`collisions.rs`): the film of the collisions stopped following what stays when the last piece was let go, though it still sank; what fell lay on the place where it had been. Seen with the earthquake only | falling |
| Old dust left over in a hologram | Alder Council, power station | done: cleared when a hologram starts | dust |
| Blue frame of the piece under the mouse in the film | Alder Council | done: no frames while an effect plays | dust session |
| Pieces fly out of the picture | power station, palace tower | wider picture before the burst | camera |
| Black comb-like splinters | temple, Alder Council | done: grids of beams of Anno 117, now single beams | dust |
| Roof halves lie under the edge of the ground plate | museum | land on the plate or beside it, not lower | effects |
| Tower without ground: dust and rubble have nothing to lie on | palace tower | decide what stands for the ground there | open |

## I. Installed 2026-12-25, 17:33, and what the films of it still show

Seen on film in 117 `celtic_townhall` and 1800 `cultural_02_main`, "Shelled from far away"; no other building with
this version.

| Fault | State |
|---|---|
| Brightness jumped when the building was whole again (30.7 -> 36.4 of 255): the dust lying on the ground went in one picture | done: 34.1 -> 34.8 (`floor_dust.py`) |
| 44 clouds of dust over the finished building | done: a little at its foot (`floor_dust.HOME`) |
| Catapults and Big Bertha dark, without ground | done: the game's light, the game's ground, shadows (`gl_figure_surface.py`, `gun_ground.py`) |
| Four seconds of empty flight to the guns | done: 2.4 s (`film_shots.py`) |
| Programs of the guns were built in one picture, 115 ms | done: at most 38 ms, beside the drawing (`gl_shots.py`) |
| Big Bertha's camera flies through the smoke of the shot: grey picture for about a second | open |
| `cultural_02_main` still lies in pieces 1.5 s before it is whole | open |
| 0.3 s stop at the first step of the collisions (`rigid_bodies._work_out`) | open |
| Up to 85 ms for the pictures of the guns when they are first drawn (`gl_figures._waits`) | open |

### The effects in Rust (`rust/effects`, `anno_effects.dll`, 2026-12-25, version 12)

Each part was compared once with the Python it replaces, without a window. None was watched on screen yet: that is for
the tests after the move. Python stays as the twin that works without the library.

| Part | Rust | Python calls it in | Time before -> now | Differs by |
|---|---|---|---|---|
| Ways of the pieces, all 29 effects | `flight.rs`, `rise.rs`, `leaving/`, `coming/` | `rust_flight.py` | 0.40 -> 0.15 ms a picture | 2.6e-13 |
| Slow motion, way back, end | `clock.rs` | `rust_flight.py` | in the same call | 2.4e-13 |
| Who stands on the ground is thrown, swept, lifted; the wind of blows; the pace | `sweep.rs`, `air.rs`, `clock.rs` | `rust_flight.py` (`pushes`, `blows`) | 0.08 -> 0.05 ms (40 people), for the rows of `rust/crowd` to call | 8.2e-14 |
| Chunks of walls and roofs that break | `chunks.rs` | `rust_shards.py` | 2.0 -> 0.11 ms a picture (20 pieces) | 3.6e-15 |
| Debris | `debris.rs` | `rust_debris.py` | 1.1 -> 0.04 ms a picture (150 bits) | 4.7e-7 (32-bit numbers for the card) |
| Way of the camera between the pieces | `space.rs`, `through.rs` | `rust_through.py` | 280-1080 -> 2-6 ms, once, while the effect plays | 1.4e-14 |
| Film camera and its shots | `film_camera.rs`, `aim.rs`, `flown.rs`, `shots.rs` | nothing: only `rust/app` uses it | 0.020 -> 0.00014 ms a picture | 7.4e-13 (90 shots, 222,000 pictures) |
| Camera behind the shell | `shell_ride.rs` | `rust_camera.py` | 0.026 -> 0.004 ms a picture | 6.4e-14 |
| Camera into open buildings | `inside.rs` | `rust_camera.py` | 5.3 -> 1.8 ms, once | 2.8e-13 |
| New clouds at a hit, trails behind pieces, how a game's dust goes | `raised.rs` | nothing: only for `rust/app` | not measured | 3.6e-15 (6,000 clouds) |
| The plan of a whole show, from the boxes of the pieces: who goes when, how long, what it hits, the ground, the pace, shots and shells, breaks, landings (16 take-aparts, 13 assemblies) | `apart.rs`, `together.rs`, `groups.rs`, `weights.rs`, `pace.rs`, `taking_part.rs`, `targets.rs`, `volley.rs`, `barrage.rs`, `manner.rs` | nothing: only for `rust/app` | 5.2 -> 0.5 ms for the plan of a take-apart, 2.1 -> 0.35 ms for that of an assembly | 1.8e-13 |
| Dust clouds | `billows.rs` | `rust_billows.py` | 0.14 -> 0.02 ms a picture (56 clouds) | 3.6e-15 |

The plans were compared on made-up houses, not on real buildings: 640 take-aparts (2.6 million numbers) and 800
assemblies (3.2 million). All 800 assemblies are the same. Of the take-aparts 5 differ where two answers are equally
right, and only rounding decides: a piece that lies exactly half a turn round goes home the other way (4), and a shell
goes to the other one of two points that are equally near (1). In perfectly symmetrical houses it can also be the other
one of two equal walls that goes first. This comparison found a fault in `home.rs`, which the installed library of 25
December still has: what stands a hair under the height 0 went home before what stands on it.

Replaced 2026-12-26: all of these are in Rust now (`dust.rs`, `volley.rs`, `collisions.rs`, `together.rs`). Until then still Python: `floor_dust` (when dust comes, and how much), shells and targets, collisions, the blows of assemblies.

### The program without Python (`rust/app`, `anno_asset_browser.exe`)

One thread has the window and hands on what the user does (`window.rs`), a second one has the graphics card and draws
(`picture.rs`): none waits for the other. When nothing moves it sleeps. `camera.rs` is the orbit camera of
`mesh_viewer.py`; the key C plays the shots of the film camera one by one, the key E the shows, and `--show <name>`
one of them at the start. `pieces.rs` cuts the model (`anno_crowd::cutting`), `show.rs` has the plan (`apart.rs`,
`together.rs`), and `moves.rs` writes where the pieces are into the table that the shaders read. All 29 shows were played
without a window, 13 pictures of each, on 2026-12-25: `residence_tier05_01.cfg` (Anno 1800, 47 pieces: 0.5 ms to plan a
show, 0.05 ms a picture to move it) and `theatre_01.cfg` (Anno 117, 22 pieces: 0.3 and 0.03 ms); all ended with every
piece at home and without an OpenGL error. Two of those pictures were looked at, none was compared with Python. OPEN:
no marks on the ground, no rings behind a shot; how a blast of each game throws and how floors give in one by one is not read from the files yet. `--model <folder of the
game> <name of a .cfg or .rdm>` shows it from the archives (`model.rs`, `shown.rs`, with `rust/files` and
`rust/render`); without it there is a made-up house (`stand_in.rs`). Of a .cfg all parts that `anno_files::parts` lists
are drawn while it plays the sequence 0: models, cloth, props, decals and included files, with colour, normal and metal
textures. Left out and counted in the log: decals and cloth on joints, what belongs to a time of the day, and what waits for a
state that is not raised. OPEN: the bits of a placed object of Anno 1800 and those of its fates are typed in Python and
have no source yet, so Rust raises none; which way round a decal's texture lies is not checked. Missing: people, crowds,
the owner's colour, glow, water, shadows, sky and the game's own light. Looked at on 2026-12-25, without a window, not
compared with the Python app: `residence_tier05_01.cfg` of the game and of cdlc16 (Anno 1800, 33 and 69 parts) and the
roman `theatre_01.cfg` (Anno 117, 26 parts); no part was left out. When dust comes is `rust/effects/src/dust.rs`, with
`marks.rs` and `small.rs`: compared with `floor_dust.py`
in 30 made-up shows (323,002 clouds, with every random number at its middle): the same but for rounding. Not compared: how
dust sinks after what falls (`Puff::lowered`) and how it clears the view (`clear_view`). Not moved: the view that opens
floor by floor. `--check [picture.tga]` draws without a window and says how it
went.

**Breaking and collisions in it.** `show.rs` has the plan of what breaks (`anno_effects::breaks`, `ruins.rs`),
`collider.rs` has the card work out how things fall onto each other (`rigid_bodies.rs`, compute shader, OpenGL 4.3; without
that they fall through each other and the log says so), four pictures of the film in each picture that is drawn; the building
stands a moment longer when the film is not ready. `moves.rs` draws the chunks. Checked on 2026-12-25 without a window: all
29 shows of `residence_tier05_01.cfg` (Anno 1800, 47 pieces) and `theatre_01.cfg` (Anno 117, 22 pieces), no OpenGL error, two
pictures of each game looked at. The whole film of a show takes 0.5 s (1800) and 0.08 s (117) of the card when it is made at
once. `--check` measures how deep the boxes are in each other (`overlaps.rs`, 14 points of each box, every sixth picture; what stood in
each other from the start is taken off): at the end 0.25 to 0.5 % of the building's size in the mean of those that touch in 1800, up to
0.12 % in 117; the deepest pair 4.5 % and 1.2 %; at any time 8.9 % (1800, earthquake) and 1.8 %; nothing in the ground. OPEN: that deepest
pair of 1800; two thin boxes that cross without a corner in each other are not seen by the check nor by the card; not
played in a window yet, so whether a picture comes late is not known. Which runs sway and which are paving is told to
the cutting (`model.rs`); a decal whose Type is Terrain, Terrain-Baked or missing is paving (`Origin::is_ground` in `parts.rs`; Python left
out the 159 baked ones, which lie on the ground too).
That a landing of "Shelled from far away" came 0.05 s earlier than in Python on some houses is no fault: four points of the wall
are equally near to its middle there, and the last digit takes one (seen on `residence_tier02_08_skin_01.cfg`).

**What moves for itself in it.** `living.rs` appends the skinned parts, and those that hang on their joints, to the model;
`figure.rs` poses them (`rust/files/src/skeleton.rs`, `clip.rs`), and the show moves them with their piece. `cast.rs` asks what
the .fc orders and then what the asset starts with. The people that a .fc puts around a building walk their ways there.
Shows move people by three rules, all of Python: who is lifted or tilted stands still and goes on from there afterwards
(`held_people.py`, in `living.rs`); who stands on the ground is thrown over, swept away or staggers from where they are at that
moment, and does not come to lie beyond its edge (`pushed_people.py`, in `rust/effects/src/pushed.rs`); more than 24 people, or
people too small to be a piece, are a crowd, and each goes with what is under their feet (`spectators.py`, `Living::crowd`).
Compared with Python where every corner is at five times, without a window, two sequences each, played by both: six people of
Anno 1800 (12 cases): 8 the same (0.0), the four others carry another prop, which the game leaves to chance (`dice.rs`,
0x141cbc9f0). Anno 117: with x mirrored as in both games now (`model::is_mirrored`) 6 of 8 the same (0.0).
Run on 2026-12-25 without a window, all 29 shows each, no OpenGL error: `food_01.cfg` (Anno 1800, 4 people) and `theatre_01.cfg`
(Anno 117, 73 people). In "Blown up" 51 of these 73 are thrown over on the ground and 21 fly with their stand. Both were
followed in numbers and seen in single pictures, not in a window. Not compared with Python: where people of a building lie at
the end of a show; the rule of the edge gives the same in four cases.
Crates and barrels that a blast knocks over and lamps that swing: in the code since 2026-12-26 (`swings.rs`), not looked at in
movement. OPEN: the basket of
`field_worker_standing_basket_up_lean_f_01.cfg` is 3 cm off (a stretched state behind a joint: `anno_files::parts::Hung` does not
give the single steps); something of `resident_tier02_child_m_01.cfg` differs from some second on; animals were not compared.
Not there yet: people by night and their effects, fading in and out, paving over an arena when looking for the floor under
somebody, blending from one clip to the next, `_object_size`.

**Dust in it.** `rust/files/src/rdp.rs` reads the effects of both games: all 307 (Anno 1800) and 417 (Anno 117) shipped
ones, and 119 of them give the same 4.27 million numbers as `particle_rdp.py`. `rust/render/src/particles.rs` draws them
with the shaders of `gl_particles.py`, made for each game by `GAME_117`; the card works out where each particle is.
`cloud.rs`, `dusty.rs` and `colors.rs` in `rust/app` are what `dust_cloud.py`, `floor_dust.py` and `dust_colour.py` do: the
colour comes from the textures of what breaks. `rust/render/src/dust_shade.rs` gives all dust one light and one shade.
Checked on 2026-12-25 without a window: all 29 shows of the two buildings, up to 146 clouds a picture, no OpenGL
error; six pictures were looked at. The rules of the colour give the same numbers as Python; the mean colour of a whole
picture differs by up to a seventh, because Rust reads the smaller size that is shipped and Python makes its own. OPEN: in the
studio's light the dust of Anno 117 looks grey, to be looked at again with the game's light; the shade on the building
and the ground, soft edges at the walls (both need the scene's depth), wind, the waves of a blast, streams, what bends the
scene, and lamps on the smoke of Anno 117.

The crates are used directly. The calls from Python are apart from the rest (`rust/effects/src/python.rs`), to be deleted
when Python goes.

**The window.** It is the Python one again, 1:1 (user, 2026-12-25): start page, tabs, list, panels, bars and menus, with
the sizes, colours and texts of `app/`. `rust/app/src/desk/` draws all of it itself into one window; only the fields to
write in, the page of texts and the picture (`window.rs`) are windows of their own. `mod.rs` lays it out and answers mouse and keys, `look.rs`
has the themes and letters, `part.rs` draws a button, a choice or a tile, `bars.rs` and `pages.rs` put them together,
`list.rs` and `leads.rs` are the asset list, `menus.rs` and `popup.rs` the menus, `icons.rs` the games' icons,
`emblem.rs` the program's own. What the Python program can and this one cannot yet stands at its place in grey
(`Does::Later`): the light settings, the parts tree of the exploded view and the inspectors of the View menu. `about.rs` is the Info panel, `card.rs` the card in the picture, `find.rs` Ctrl+K, `hint.rs` the hints, `filters.rs` the fields
under Filters (folder, types, archive), `images.rs` the Images page and the Thumbnails of the list (its first 24 pictures),
`texts.rs` the page Source XML and Dependencies (`readable.rs` makes the text, `colored.rs` its colours, `rich.rs` is the field):
line numbers, search, and names of files that open with a click. Text files and pictures of the list open there too. Not taken
over: the int32 tables of `.fc` files, and the inventory of a package's components under Dependencies. `extract.rs` and
`extract_page.rs` are the Extract page, `export.rs` the GLB file. All of these were seen once, with the Heavy Weapons Factory of
Anno 1800, except the GLB file. Written but not tried in the window: Copy picture, Choose game folder, Find installed games,
the film camera switch, text files and single pictures from the list, the right-button menu of a text. `installs.rs` finds the games (Steam, Ubisoft Connect, Epic); a game, and each model, is read in its own thread,
and of several models chosen in a row only the last is read. Each model gets the card for itself (`picture.rs`). Kept
between starts (`kept.rs`): game, theme, larger text, v-sync, the last objects; the first time theme, larger text and
last objects come from the Python program (`before.rs`). `journal.rs` writes what happens where the Python program does
(`logs/debug.log`, `logs/problems.log`, one file for each object in `logs/traces`), also why the program broke off; the
menu Logs opens them. "Show one model" (`plays::only`) leaves one .rdm of the .cfg at its place in the object; Python shows
it alone at the middle. The Details bar has triangles, textured materials, placed and missing parts; the notes of the Python
bar are not there.
Speed (0.1x to 2x) and One frame back or on (Left, Right; 1/30 s) are in the View menu: 15 on and 15 back gave the same picture
as before (Heavy Weapons Factory); the speeds were not tried. `health.rs` is "Test the app" and "Write a report" (`logs/diagnostics-*.txt`); Blender and its converters are
named there as not tested. `sounds.rs` is the menu "Sound", `listen.rs` the page of one sound file (`docs/shared/fixes/sound.md`).
Detail level (`plays::takes_level`): all models of the object at the level nearest to the one chosen; seen once with LOD 4
of the Heavy Weapons Factory. It is the viewer's choice and not the rule by which the games take simpler models.

Parts (a part is a material, as in Python): `choice.rs` says which one is chosen and which are hidden, `titles.rs` names them,
`framing.rs` puts the camera on one, `renderer/marks.rs` finds the one under the mouse and draws the line round it. A click
chooses, H hides, / shows it alone, . goes to it, Alt+H shows all, N opens the list (`desk/outline.rs`). Seen: choosing in
both games, hiding, alone and zoom without a window (theatre_01, Anno 117); the list with the Heavy Weapons Factory (choose,
search, sort, open, eye, H). Names compared with Python for 10 files and 5 titles side by side, the framing for one box: the
same. OPEN: zoom to a part on joints uses where it stood at first; the list has no gameplay markers and no objects of a scene;
under More it lacks CFG, Source, the numbers of the materials and Cloth, and has the other textures instead.

View > Inspect: Bones (`rust/render/src/lines.rs`), Front and back of surfaces, Walls seen from inside; without a window
`--sees bones`, `sides`, `fronts`. Walls are seen from inside unless switched off, as in Python; until 2026-12-25, 22:20,
the Rust program always hid them. Seen: theatre_01 (Anno 117) and heavy_06 (Anno 1800), one picture each. The line of a bone
is not smoothed.
Times over the picture (`rust/app/src/speed.rs`), Trace slow frames (`trace.rs`, report `slow_frames.txt` beside the logs: the
time of the program and of the card for each step of a picture), Find what slows it down (`limit.rs`: leaves out one thing at a
time; report `bottleneck.txt` and a window, `desk/paper.rs`). Not there, as they were about Python: which functions and threads
work, its memory cleaning. Seen in a window on heavy_06 (160 pictures a second; the card: 5.8 ms, 3.6 less without smooth edges).
Debug report (`desk/missing.rs`): what of the open object is missing, from the reader that draws it; the notes of Python on animation
and motion are OPEN. Seen: heavy_06, nothing missing. Load order and Audit descriptor chains are in the menu as well now.

**Scenes and "Compare with another…" (2026-12-25):** `rust/files/src/scene.rs` (places, rows, tiles, the saved file; the
twin of app/scene_layout.py), `desk/scenes.rs` (menu Scene of the list, Ctrl+Z), `desk/arrange.rs` (panel Arrange…),
`pulling.rs` (Shift and the left button). Each object is read on its own (`parts::whole` with `Around::place`) and all are put
together (`parts::together`), so two of one kind are told apart. Hidden and chosen parts, and whether the camera was moved, now go
on when an object is built anew (`choice::Held`). Seen on heavy_06 twice: add, arrange, turn, pull, undo, the list of parts. Not
tried: Load and Save, the box of Compare, Anno 117, more than 8 objects. Since 2026-12-26 Info lists the objects of a scene,
each a click away, and Extract takes what all of them need (`--object` may stand more than once); two objects tried as a trial
run (9 + 23 = 32 files), Info not seen in the window. OPEN: the sequences of a scene; the
light is that of the first object (viewer's own rule).

**Lamps (2026-12-25):** `rust/files/src/lamps.rs` reads the LIGHT entries, the walk puts them into `Parts::lamps`. PROVEN: the reader
is 0x141ca2c40 (Anno 1800) and 0x1423311c0 (Anno 117); what a file leaves out stays as 0x141ca29a0 and 0x142330eb0 made it, read
from the exe. Against Python in the same state: 59 lamps of 6 buildings, places and ranges equal; colours, graphs and gates not
compared. `rust/app/src/signs.rs` (key O) shows lamps, effects, sun and camera. OPEN: the signs stay at rest while the object is
taken apart; no lamp lights a surface yet.
Dummies, blockers and lights (`rust/files/src/markers.rs`, `ifo_lines.rs`; `--sees markers`), and the same boxes as "Gameplay
markers" in the parts list: a chosen one is white. Seen: theatre_01 and heavy_06, one picture each. The lamps of the .cfg have a small star there.

**How fast it is.** `--check <file> --times`, 2026-12-25, Anno 117, 3840 x 2160, no window, standing still, quick build,
other work running: Coliseum 8.5 ms a picture (slowest of 100: 10.6), 1.0 GB, ready in 2.6 s; Hippodrome 41.4 ms (59), 2.0 GB,
3.6 s, and 8.3 ms more to move its pieces in a show. Since then its 26,152 joints are posed on 8 threads: 4 instead of 9 ms
(350 pictures, no number differs from one thread); the animations and states to choose from are read in 0.1 instead of 0.3 s. OPEN: the Hippodrome is far too slow. 18 pieces of its water are not drawn.

**The player bar and the exploded view in it** (2026-12-25). Compared without a window with the Python program; NOT yet used by
hand in a window, so the Python ones stay.
- Animations and states (`rust/app/src/plays.rs`): the lists for 395 files of Anno 1800 are the same (1,031 lines); of 400 of
  Anno 117 all but `whale_blue.cfg`, where Python takes the idle number of Anno 1800. The names and the numbers for work and idle
  come from the game files. Length of the loop (`clock.rs`): the same for 11 animals and people of Anno 1800. Buildings with
  people have another length each time, in both programs, as chance picks them: not comparable.
- Time line: pull, play, speed, single pictures, the time over the pointer, arrow keys (one picture on or back).
- Holograms (`rust/crowd/src/hologram.rs`): all 8 looked at in one picture each with their glowing edges, six on theatre_01 (Anno 117),
  two on food_03 (Anno 1800). The shader needs `u_burn.w`, the exposure times how much the eye has brightened the last picture
  (`Shown::settings`); without it they burnt out to white. OPEN: a comparison with pictures of Python.
- Exploded view, where the pieces go (`rust/crowd/src/opening`): 69 objects of both games, all 11 directions, 759 plans, 259,785
  numbers: no difference. How they get there (`rust/crowd/src/motion/opened.rs`): 28 objects, 16,800 pictures with opening,
  closing, pulling and changing the direction on the way, 1,667,639 numbers: no difference. A plan takes 0.03 ms instead of up to
  30.
- In the window: slider, share (puts together), direction, Turn (T), E, hints. The camera (`opened_frame.rs`) keeps the open
  model in the picture; its rule has a test, it was not compared with Python's numbers.
- Taking floors off (Ctrl+Page Down and Up) and the slow move of the camera while floors lift off (`opening_shot.rs`). A show that
  starts while the model is open waits until it is closed; an open model or the slider breaks a show off, and the pieces go on from
  where they are. Seen without a window (`--check file.tga --open 1 "Layers"`): theatre_01 (Anno 117) in 14 pictures;
  residence_tier05_01 (cdlc16), food_03 and the frigate of cdlc04 (Anno 1800) in 7.
- The bump of the picture (`rust/effects/src/thud.rs`, `rust/crowd/src/opening/landings.rs`), for all shows and for floors that land
  or burst; its spring against Python: 1,200 steps, largest difference 5e-16. The shakes of Anno 117 come from its files (`rust/files/src/shakes_117.rs`); tried in both games with the earthquake, without a window. INFERRED: that OscillationSpeed counts swings in a millisecond.
- Exploded view, one part alone (`rust/crowd/src/motion/alone.rs`, `rust/app/src/opening.rs`): a double click opens a part, a
  floor or a piece of it alone, one beside it or Esc goes a step back. The movement: 51 objects of both games, 30,600 pictures,
  1,870,750 numbers, 0 differ from Python. What a double click on a piece opens: 2,184 clicks, 52 objects, 0 differ. Tried
  without a window on theatre_01 (Anno 117) and food_03 (Anno 1800). Not tried by hand in a window.
- Exploded view, moving pieces by hand with Shift and the left button (`rust/crowd/src/motion/hand.rs`, `rust/app/src/hand.rs`):
  which pieces are held, pulling, gliding on and going back: 52 objects of both games, 31,200 pictures, 780 grabs, 4,285,238
  numbers, largest difference 1.3e-15. How pixels become a way in the world has its own test and is not compared with Python.
  Tried without a window on the same two. Not tried by hand in a window.
- Exploded view, one small thing alone and Page Up/Down to the next floor or part (`rust/crowd/src/motion/alone.rs`): 51 objects
  of both games, 30,600 pictures, 1,585 double clicks (80 open a small thing), 557 pages, 4,317,833 numbers, largest difference
  1.3e-15 from Python. Seen without a window on theatre_01 (Anno 117) and food_03 (Anno 1800). Not tried by hand in a window.
- The sun's shadow of broken pieces (`other_chunk` in `rust/render/shaders/depth.frag`): it stops at the first chunk that is nearer.
  Collapse, second 5, 4 x 300 shadows each: food_03 (Anno 1800) 5.5 -> 3.9 ms, theatre_01 (Anno 117) 1.9 -> 1.8 ms; pictures as
  before. Dropped: cracks without their waves in the shadow (no gain, other edges). The noise at the edge of holes that Anno 117's
  developers name (functions_damage.fxh:567) runs here only while a hole burns; not timed.
- Lamps and effects go with their pieces (`rust/app/src/carried.rs`, the signs of key O): seen without a window on food_03 and theatre_01,
  closed, open and in a collapse; not compared number by number with Python. `Carried` is ready for the light itself (`lamplight.rs`).
  OPEN: the light and the smoke itself, `joint_carriers.py`, flicker and going on again (`anno_effects::small`).
  Lamps on joints and people: `figure/hook.rs`, `Living::lamps`, `Living::where_is`; a walking person without a joint is unchecked.
- Names and lines beside the open model (`rust/app/src/naming/`, `rust/crowd/src/labels.rs`, `surface.rs`, `motion/named.rs`): the names of
  floors, parts, people and small things, the lines to them and from where a part was, a click on a name, the room that the camera leaves
  for them, the name in "n of m", the menu line. Compared with Python in 38 views of 19 objects (both games): 673 lines (each a name, or the
  sums of a model's surfaces) the same, 82 not, in 7 objects. Of those, 5 load other props or people at each start and one of Python's own
  loads was the same as ours, or each of our lines was in one of them; one other worker is cut in the pose he starts with, where the
  comparison cut him standing; one (mining_04_left) has the same names and other sums, not looked into. The word rules: 936,074 names, 18
  differ, all of broken letters. Finding the surfaces takes 6 ms (food_03) and 14 ms (theatre_01) more at loading, beside the colours.
  Seen without a window on food_03 and theatre_01. NOT checked: where the names stand against Python, the clicks and the camera's glide in a
  window. Walls hide the lines between the parts, the frame of what was clicked and the cut edges (`Scene::surrounds`, `lines.frag`).
- The exploded view, read in the code on 2026-12-26: there are now the camera that follows a small thing that walks (`follows.rs`), the
  key / (`Of::Alone`), taking out what flies (`Opening::lifts`), the parts tree (`desk/tree.rs`), hiding pieces (`Opening::is_hidden`),
  and what lamps and flames go with (`carried.rs`). Not looked for: cut lines at the edges of floors, dust when floors land.

**The pages Extract, Output and Tools in it** (2026-12-25, `rust/app/src/desk/extract*.rs`, `checks.rs`, `export.rs`,
`job.rs`, `report.rs`; the work is in `rust/files/src/extract`, `rust/files/src/inspect` and `rust/export`). Tried in a window
with its own settings, compared with the Python program:
- Files that an object needs: 60 random .cfg and 5 folders of each game, four picture sizes (260 lists per game): Python has no
  file that Rust lacks; Rust has 419 more in Anno 117 (the copies in `shared/` and pictures that they name) and 1 in Anno 1800.
- Folder sizes, Load order, Check the game files, Find a file, Show layers of (Anno 1800): the same numbers. Profile sizes: the
  same but for "new": Python's table leaves out files that only a patch has (61,280); its extraction takes them, and so does
  Rust's table (365,136). Audit descriptor chains: Python says that data8.rda has 64 bytes too many; these are the 16 bytes
  before each of its four packed blocks, and with them it closes.
- Write and verify checksums: the same list, byte for byte (4 files). An extracted folder and Two extracted folders compare every
  byte; Python compares sizes only. Seen: an own selection, one object (57 files), GLB export (63 of 63 parts), the settings of
  the Python page taken over at the first start.
- NOT compared or not tried in the window: all of this with Anno 117 but the lists of files; Two extracted folders (only its unit
  test); Extract selected; stopping a job; Save… and Next on the page Output; the light theme.
- Only its pictures (`desk/pictures.rs`, `rust/export/src/images.rs`, `jpeg.rs`), PNG, JPG and BMP, against texconv on 175
  textures of both games: colours and alpha differ by at most 1, but for one picture marked as sRGB, which texconv makes darker
  and Rust leaves as it is stored. On purpose not as in Python, where texconv keeps the alpha in a PNG in all three choices and
  makes no file of its own for it: here the choice does what it says. Pictures with more than 8 bits, cubes and the light tables
  stay a .dds and are named.
  Tried in the window: one .cfg of each game (8 and 36 pictures), all three alpha choices between it and the comparison. A lone
  .rdm takes the pictures of the first .cfg beside it that has it in any detail, else those called like its materials: 195 of 224
  models of the heavy industry of Anno 1800 and 181 of 199 household models of Anno 117 have some; for the others nothing in
  their folder says which. Not tried in the window: a lone .rdm, one picture file, a folder, stopping it.
- Textures of a whole extraction: PNG, TGA, JPG or BMP, on several threads and without texconv; alpha "none" keeps it in PNG and
  TGA, as texconv does. An extraction as a line for a terminal (`desk/command.rs`): `anno_asset_browser --extract <folder of the
  game> <into> [words]`, the words stand at the top of `line`. Python's command line has more: sizes and dates of files, reports,
  a log, `--per-archive`, `--manifest`. `desk/caches.rs`: folders for reports and cache, Clear caches; Wrap lines on Output.
- **What moves of an object** (`desk/motions.rs`): second half of "Debug report" (Tools, More): sequences, what each person plays when,
  and what their files lack. Tried without a window on heavy_06 and theatre_01; 117: four priests (68611) play 83916289, which their .cfg
  has not. Not said there, on purpose: where the number of a step comes from; Rust has no stand-ins.
- **Questions from a terminal** (`desk/asked.rs`): `--ask order|check|budget|index|profiles|sizes|find|layers|object|folder|folders|named|
  write-sums|verify-sums <game> [about]`; the page Tools asks the same functions. Tried: object, find, order. Not taken over from Python:
  filters by size and date, `--per-archive`, `--sample`, `--limit`, `--json`.
- **Full screen** (`desk/rests.rs`): the player bar lies over the picture and goes after 2.5 s of rest. Has a test, not tried in the window.
- **A saved Blender project in the window** (`rust/export/src/opened.rs`, `rust/app/src/project/`, `desk/projects.rs`): its .glb is shown in
  the light of its object; "Edited ⇄ Original" and "Changes" stand in the player bar; "Open in Blender" goes on with the .blend. The
  comparison takes the original as it is exported, with a fixed lot (`Dice::fixed`), so people and props are the same. From a terminal:
  `--ask glb <cfg> <to>`, `--ask changes <glb>`. Tried without a window on exports of this program (heavy_06, theatre_01: no face differs), and on heavy_06
  after Blender 5.3 took one part out (the 6,281 triangles are found); and in the window: shown, changes, swapped with the same view. Not with the add-on. Not shown there: animations, glow, soft edges of ground decals; pictures at most 2048
  wide.
- **Right click in the list**: "Open the whole object" of a mesh (`desk/owner.rs`; without the search through all .cfg of the game),
  "Expand section", "Collapse section". Not tried in the window.
- **Slicing plane and round hole** (C, View menu): `slicing.rs` holds the shapes and what the shaders get, `slice_tool.rs` the tool with
  its mouse, keys and texts; numbers and texts are those of `app/slice*.py`. Looked at in 22 pictures without a window (1800 palace
  tower, 117 Coliseum; whole and opened); without a cut both and the Hippodrome are the same byte for byte as before.
  Not tried in the window. "Burning hole" (`burn/`: edge, points, fire, bits, loose; `render/bits.rs`): the walls are
  read back from the card once and searched in a thread; flames, smoke and sparks are those of the fire incident of each game. Looked at
  in 4 pictures without a window (1800 heavy_06, 117 theatre_01), not compared with Python; what falls off and what is left hanging
  has unit tests and was not looked at closely. The hot air is there (`burn/fire.rs`, `Haze`). The archers of 117 are there (`burn/crew.rs`). Flames do not go
  along with a piece when the model is taken apart, on purpose: the hole stays where it is in the room and the pieces move through it, so
  the burning edge does too; the flames wait and are laid out anew when the pieces stand (`Fire::step`). NOT THERE: walls
  that hide the outline of the plane, smoke and fire of the model being cut with it.
- **Blender** (`blender.rs`, `desk/blender.rs`; page Tools, File, More): finds Blender, rdm4, texconv and FileDBReader, sets up or
  updates the add-on in the user's Blender (only on a click), launches it, opens the object on show in it, opens a saved project,
  draws a picture and checks the round trip. Each opening has a staged folder with settings and an add-on of its own, which goes
  when Blender ends. What runs inside Blender stays Python (`app/open_model.py`, `blender_check.py`, `render_model.py`,
  `open_project.py` and what they import; `blender_sets_up.py` lies in `rust/app/src`): they need a place of their own when `app/` goes.
  Run without a window in Blender 5.3: heavy_06 opened by the add-on, saved, opened again and exported without a problem (199 objects,
  45,014 surfaces), and drawn. Not tried: the opened Blender itself from the window, setting up the add-on, launching, a saved project.
  The stone on the rocks of Anno 1800 (2026-12-26, CLOSE): `rust/files/src/nodes/` turns the shader of the game's own file into
  steps (`ANNO_RDA_ROCK_SHADERS`), all 434 equal to those of `terrain_stone_nodes.py`; the GLB has the numbers and raw textures
  (`annoRda.terrainStone`). Drawn without a window with and without it: rock_moderate_05. Not compared with the game or with the
  picture of the Python program; ice and snow only opened without a problem (production_colony03_06_slot01);
  the program shows no picture of a saved project's .glb. "Check for missing Blender files" (`inspect/named.rs`) tells files that are
  missing from names that the game does not ship either; the Python one counted both as missing.
- **Patched files (F8, Tools page) and Compare with index (2026-12-25).** `files/src/inspect/changes.rs` says what each archive replaces,
  `inspect/index.rs` goes through the game's own list of files (`file.db` of Anno 1800, `file_h.db` of Anno 117) without keeping it, `export/src/patched/`
  writes the three pages, `app/src/desk/patched.rs` is the job. The archives stand in the order of `ArchiveFiles` in that list, now also in "Load order"
  (Anno 117: `file_browse_patterns.rda` last); the app itself still opens them by their names, and what wins was the same for all paths of both games.
  Compared with Python: main page and page of texts of both games letter for letter; 1 and 24 pictures, same numbers, the old picture of each pixel for pixel;
  the messages of Anno 117; Compare with index 441,372 (1800) and 430,836 (117) paths, no difference, as in Python; Load order of Anno 117 (without Python's columns "present" and version).
  On purpose different: circles and numbers lie over the pictures as drawings, not in them. BMP, JPG, TIFF and WEBP are read since
  2026-12-26 (Anno 1800 has one of each, Anno 117 none). No game ships TGA or BC5: left out. Since then `rust/export/src/any.rs` reads every flat
  picture for both Images pages: floats, halves, two parts, signed, the packed maps of island materials (three of six numbers, as
  Python), of a cube the first side and of a volume the first layer. Compared pixel for pixel with Python: 202 pictures of all kinds,
  none differs; 75 more only had another size, 20 Python cannot read. Of all shipped .dds not read: 6 of 160,374 in Anno 1800
  (`waves_small_xz`, `waves_small_y`: BC6H; `blanks_1/_2`, `expedition_marker_1/_2`: no whole blocks, which the games refuse too)
  and 2 of 126,230 in Anno 117 (`waves_small_y`, `panorama_night_0`: BC6H); not tried in the window: Anno 1800, stopping, and that the page opens in the browser.
- GLB export (2026-12-25): parts with a TimeSlice that are there by day (`Hour::plain(false)`) are in the file now; those of the night are left out and named.
  Run without a window, every third building .cfg: Anno 1800 8 files have such parts (5 by day), Anno 117 12 (none by day). The .glb files were not opened in Blender.
- .a7m (2026-12-25): our Rust reads it without a new crate. It is an RDA archive in memory (`archive::inside`), its `gamedata.data` and `rd3d.data` are FileDB files (`filedb::read`): 61 of 301 islands of Anno 1800 and 73 of 146 of Anno 117 read, none failed.
  NOT FOUND here: the types of the attributes. Python takes them from FileDBReader's `Island_Gamedata.xml` and `Island_RD3D.xml`, which are not in the project; without them an XML can only have the bytes as hex.
- Window, gaps found by comparing all texts of the Python window with the Rust sources (2026-12-25): `shortcuts.rs` (keyboard shortcuts with search, seen once),
  `used.rs` (Dependencies as a table; the text is behind "Full report"), "Nothing found … Did you mean:", the whole right-button menu of the list, "Show in folder" after
  saving, hints of the Tools page and of the filter fields, "Press F to bring the object back", Tab key between fields, progress in the task bar (`taskbar.rs`).
  Not tried in the window: the last six, Tab and the task bar.
- "Unpack .a7m islands into _a7m" on the Extract page (`extract/islands.rs`, `--islands` in the command line): the files inside the maps, without the XML. Compared with Python in one folder of each game (6 and 3 maps): the same files, byte for byte. Not tried in the window.
- Not there: the list of files while a job still runs.

**The guns in it.** `artillery.rs` reads them, `figure.rs` moves them, `guns.rs` draws them, with their shells, fire and
smoke, `rust/render/src/earth.rs` lays the earth under them. Anno 1800: seen in one picture without a window (crew,
crane, shell, recoil smoke, earth); not compared with Python. Anno 117: the onager with its crew and burning stone, seen in
three pictures; its cloth is not drawn (OPEN; cloth of models is drawn since 2026-12-26). Both games are mirrored in x (`model::is_mirrored`): before, Anno 117 was the wrong
way round and its soldiers held the shield on the right. OPEN: a decal of
the harbour (`harbor_06.cfg`), shadows on the earth, the rings behind a shot (`rust/render/src/rings.rs` is written, but never ran:
it needs a copy of the picture), crossfades between sequences.

**The archers of Anno 117 who light the burning hole** (2026-12-26, `rust/app/src/burn/`: `flight.rs`, `troop.rs`, `volley.rs`,
`crew.rs`; Python: `volley.py`, `archers_117.py`, `troop_117.py`, `arrow_flight_117.py`). Shift+click while the hole is placed calls
five; it is lit when the first arrow hits. Without a window: `--slice "Burning hole" archers 3.6s`. Seen once, on `theatre_01.cfg`:
five archers on their earth, the wall beginning to char, no OpenGL error. Not tried: Shift+click in the window, the arrows in
flight and their fire from near, Anno 1800 (nobody comes). Not compared with Python: the chance numbers differ, so each
stands and hits a little elsewhere. Their shadows and those of the guns: `rust/render/src/figure_shadow.rs`. Seen once each: the
archers and the onager on `theatre_01.cfg`, the monster gun of Anno 1800 on `residence_tier05_01.cfg`; no OpenGL error.

**Which object a mesh belongs to** (`rust/app/src/desk/owner.rs`): when no .cfg nearby names it, all .cfg of the game are asked. They
are read behind the opening of the game (117: 4.1 s) and kept in the cache folder (`owners-1800.list`, `owners-117.list`; 5 and 10 MB,
read in 7 and 14 ms), for as long as the archives are the same. Until then the menu shows only what is near. Not tried in the window.

**Who lives in which house** (`rust/files/src/facts/homes.rs`): the rows are the same as those of `app/people_names.py`, in the same
order: 484 in Anno 1800, 87 in Anno 117.

### The open model: facts, texture pictures, parts tree, dust of floors (2026-12-26, all in `rust/app`)

- **Facts on the part card** (`naming/clicked.rs`, `desk/piece.rs`): every line of the Python card but "Attached to" and "Wind" (its own
  wind of a cloth). Compared line by line on theatre_01 (117: 868 lines same, 64 not) and food_03 (1800: 831 same, 82 not). Of the others
  124 are the shown name of a shader (Python has its own table of names, Rust says the file's), the rest are people, who stand and
  move by chance, and props of containers. Those have name, place, "Container" and "Container at" since then: not compared again.
- **Texture pictures on it** (`desk/strip.rs`, `desk/images.rs`): a click makes one large. Order and captions as in Python; looked at
  in cards drawn into files. OPEN: zoom, moving about and the single channels of the large one.
- **Parts tree** (`naming/rows.rs`, `desk/tree.rs`; button "Parts", View > Exploded view shows): rows compared with Python by name and
  triangles: food_03 267 of 274 same, theatre_01 1,713 of 1,735. The others are people and what they carry. A click chooses, a double
  click or Enter opens alone, the eye or Space hides; H hides what was clicked, Alt+H shows all again. The panel
  was looked at once, drawn into a file. The line goes round the chosen part only (seen 2026-12-26 on
  tavern_01, whole and taken apart, by a click). OPEN: the row under the pointer is
  not marked in the picture. The keys of the picture (F, T, E, /) do nothing special while the list has the keys.
- **Dust and weight** (`crowd/src/opening/landings.rs`, `effects/src/dust.rs`, `app/src/settles.rs`): floors that break loose, shut or
  arrive give dust and a bump by their weight; the switch turns off dust, stones, gun smoke and bumps. food_03 shutting: dust from
  0.9 s, at most 38 clouds, gone after 4 s, up to 0.08 ms a picture. The dust drifts with the wind of the game that is open
  (`picture.rs`, `takes_wind`), all that is in the air the same way, as in Python. Not looked at: Anno 117, opening, dust in the wind.
- Tests: app 165, crowd 55, effects 39, all pass. Nothing of this was tried by hand in the window.
- **The crowds of Anno 117** (`app/src/places.rs`, `living.rs`, `figure.rs`): each figure of a `.bfg` is posed once and drawn at all
  its places, also in the shadow, by `Block::copies`. All copies of one figure move alike, as in the game (engine notes: one pose
  for all places, `model_base.fxh` ApplyEntityTransformations). Each has the number of what is under their feet, so they fall, open and
  are thrown with their stand; when one of a figure is in the air, all of that figure hold still. Other things with places (posts,
  menhirs, pavement stones) go the same way.
  - Heads, counted against `docs/anno117/engine/data-loading-speed.md`: Coliseum 329, 881, 2,322 and 4,161, Hippodrome 5,376
    in the stands: the same. With the people on the grounds the naumachia has 5,053 and the Hippodrome 6,077.
  - The window left out all that an asset mounts on its object (`cast.rs`, `Opening::mounts`): the audience of the Hippodrome, guns
    of ships, parts of 117 ships. Only the export had it.
  - `Model::holes`: where CUT_OUT_TERRAIN cuts the ground away. Nobody in a hole stands on the paving over it. The paving
    is left out there too (`render/src/cutouts.rs`; read in the code on 2026-12-26).
  - The Blender export has no such gap: it already writes a node for each place, without the movement, and says so.
  - Clothing colours are read since (`app/src/dyes.rs`). OPEN: one mesh level. Who is not there at the first moment is cut
    where they will stand (`Figure::stands_later`).

### Broken pieces, cracks, swinging lamps, film to the front, and small rows (2026-12-26, all in `rust/app`)

Moved straight from the Python files named; read against them, not run beside them. Nothing was tried by hand in the window.

- **Broken pieces** (`app/debris.py`, `rubble_1800.py`, `rubble_117.py`, `single_things.py` -> `effects/src/chips.rs`, `app/src/rubble.rs`,
  `app/src/debris.rs`): cut out of the games' own files, thrown where floors land and walls hit. Looked at: residence_tier01_01 of both
  games, collapsing. They cast shadows (`debris.rs`; read in the code on 2026-12-26).
- **Cracks, dents, settled dust** (`ground_marks.py`, `gl_ground_marks.py` -> `render/src/scars.rs`). The sun's shadow
  falls on them, and they fade when a show is stopped (`left_lying` in picture.rs; read in the code on 2026-12-26, not looked at).
- **Hanging things swing** (`loose_things.py`, `swaying.py` -> `crowd/src/loose.rs`, `app/src/swings.rs`). Not looked at in movement.
- **Film to the sunlit front and through the inside** (`front_side.py`, `open_middle.py` -> `effects/src`, `app/src/ways_in.rs`). Not looked at.
- **More than 4 bones at a corner** (`gl_influences.py` -> `figure.rs`, `shown.rs`): up to 16; guns too since 2026-12-26 (`Joined` in
  `guns.rs`, a test only: no shipped gun was looked for that has them). Not looked at.
- **One clip goes over into the next** (`clip_crossfade.py` -> `app/src/fades.rs`): span and first weight are read from each exe
  (1800 0x140ed768c, 0x141dbc9d1; 117 0x143c31146); what cannot be read does not fade and is told.
- **When a building with people opens** (`crowd_start.py` -> `Figure::opens_at`).
- **What the mouse is over** in the open model (`exploded_hover.py` -> `app/src/hover.rs`): thin frame, also from the row of the parts tree,
  a frame round what was clicked, a hand over names, and the name of a small thing (`Names::small`; read in the code, not looked at).
- **Edges where the view cut a wall** (`cut_edges.py` -> `app/src/cuts.rs`). Walls hide them.
- **Flying pieces of Anno 117** (`vertex_animation_117.py` -> `app/src/flying.rs`): each piece is a bone. Without a
  sequence they begin again together with their dust (`Smoke::repeats`). The first look takes in where they fly (`Figure::flown`,
  `framed` in picture.rs), above the ground and without the 2 % that go furthest (the viewer's own number). Seen on
  collapsing_building_big_01 and impact_stone_mid_01.
- **Both dusts of a collapse, in one colour** (`app/src/dusty.rs`, both games): ours rises where pieces land; the game's own burst comes
  once with the first hit, at the place that the .cfg gives it and `MeshRadius` times as large. Both take the tint of the textures
  of what breaks. How dark and how thin the burst is (1800 0.35 and 0.45, 117 0.5 and 0.8) is the show's own choice, made on
  pictures of residence_tier02_01 (1800), the Tavern and the Theatre (117), so that the building shows through it.
- FIXED (2026-12-26, both games): roof panels stayed on their edge like a card. A piece that is flat by itself, or a flat chunk that nothing holds
  any more, now tips over (`effects/src/slabs.rs`, `tips` in rigid_bodies.glsl; flat: thinner than 0.55 of its width, the
  show's own number). Seen on the same three buildings.
- BETTER, not done (2026-12-26, both games; `effects/src/collisions.rs`, rigid_bodies.glsl): what stays up after a collapse. A rod or rope
  at least 8 times as long as thick does not stand on its end; little things on their own (half side below 0.03 of the model) are not
  carried by what falls; a panel that still stands after 1.2 s cracks, and after 1.6 s it slips past what jams it. All these
  numbers are the show's own. The end differs from run to run, because the people there are left to chance: judge it by the list
  `lies.txt` of several runs ("a slab stands", 1 is upright), never by one picture. MEASURED, chunks of slabs steeper than 0.8: Tavern
  5 of 31, then 0 and 3 (two runs); Theatre 6 of 24, then 4 and 4. The measure also counts blocky chunks of a flat wall that lie on the
  ground (residence_tier02_01, 1800): look at their halves in the list before calling one upright. Since then loose parts beside a
  piece tip over too when their box is flat (`flat` in slabs.rs; the tiled roof of the Tavern's stall stood on its edge).
- FIXED (2026-12-26, both games; seen in 4K on the Tavern, the Theatre, residence_tier02_01 of 1800, merchant_ship_01 of 117):
  the specks over the Tavern were apples. What was too small for a number of its own stayed with the wall behind it. Now
  everything goes with what it stands on: bowl, glasses and fruit with their table (`settle` in crowd/src/cutting/things.rs).
  Pieces slid up to 0.97 of the size away when something fell into a hollow wall; what pushes them aside is limited (`ASIDE` in
  rigid_bodies.glsl), the farthest is now 0.43. Guests on benches stayed seated: their bench is one with a wall, so the wave went
  past them. Whoever has their feet on the ground goes with it (`Living::on_ground`). Who stands on a low stage (at most 0.6
  of their height) is thrown too: who comes to lie mostly on it stays on it, whom only an end of the body
  reaches it slides on until they are clear of it (`rest`, `rises` in effects/src/pushed.rs, the body from the feet to the head). A stage
  is all its boards that touch each other, not the one under the feet (`boards` in living.rs).
  `hanging.txt` also names what has only a small gap to its neighbour: two walls of the Theatre (piece 3) are in it and lie wedged
  in the rubble. FIXED (2026-12-26): thin parts of the Tavern's roof (things of piece 10) hung free: they went
  with a chunk that has no wall in it. Such things now fall on their own (`collisions::bare`, `outlying.rs`).
- FIXED (2026-12-26, both games): the pillars and pots of the Tavern's garden hung in the air as a thin tower after a collapse, a chimney
  pot beside the roof of residence_tier02_01 (1800), and two people over the Tavern. Small things went with a chunk that they did not
  touch. What is more than 2 % of the model's size away from what is really in its chunk now falls on its own, people too, by place in at
  most 128 groups (`effects/src/outlying.rs`, `Collisions::beside`, `show.rs`). Seen: Tavern (117) collapse and earthquake,
  residence_tier02_01 (1800) collapse. The 2 % and the 128 are the show's own numbers.
- FIXED (2026-12-26): a white slab stayed in the air in front of the Theatre (117) in the earthquake: a small thing that lies wholly under
  the paving now goes with the foundation (`is_deep` in app/src/moves.rs). Seen on theatre_01, earthquake only.
- FIXED: in "Collapsing into a heap" the top of the thatched hut residence_tier01_01 (117) lay on air. Each chunk now counts
  as large as what is in it (`filled` in effects/src/collisions.rs), not as its whole square. Only the Rust program does so; seen
  in pictures of that hut and of residence_tier01_01 (1800), two seconds of each.
- Objects of effects alone open now (117 lava_splash_01, fire_small_02, seen in pictures; none of 1800 was tried): framed by
  their particles, and what plays once is repeated. Flying pieces of 117 now begin again together with their dust. The splash is
  small in the picture: each particle counts as a square of its longest side, also where its picture is empty.
- The film camera looks at a tower, people or lamps when a shot is chosen alone; what was clicked or open alone is found again
  in another LOD or state. Both have unit tests or build with them, but nobody has tried them in a window.
- Lines along the cuts of an open house: seen in pictures of one house of each game.
- Cost of the crowds of Anno 117, one run each at 1024 x 1024 with other programs building: Coliseum naumachia 3.6 -> 8.6 ms a picture,
  Hippodrome 3.9 -> 9.3 ms and 2.52 -> 2.76 GB.

### Command line of the extraction, and an unknown game folder (2026-12-26)

- `--extract` has now also `--min-size`, `--max-size`, `--newer-than`, `--older-than`, `--sample`, `--limit`,
  `--per-archive` (into the folder that is given, one folder for each archive) and `--json`
  (`rust/files/src/extract/apart.rs`, `rust/app/src/desk/{command,when}.rs`). `--verify` is left out, and says so, when
  only a part was asked for.
- Trial runs beside Python, same files: size (1800, 1,557), dates (117, 138), sample of 10 % (1800, 799), by archive
  (117, 1,509); the JSON is the same but for the seconds. `--limit 50` (117) takes 50 files of the same archive, but 22
  are others: Rust goes by where the bytes lie in the archive, Python by its list. Not tried: writing files with them.
- "Which game is this?" is asked for a folder with `maindata` that is not recognised (`rust/files/src/which.rs`). Not the
  same as Python: Anno 2070 is not offered, as the Rust program does not read it, and the answer counts until the program
  ends. Not seen in the window yet.
- `Part` of a prop says its `container` and its `.prp`; the number of a FILE is now its own (it was always 0).

## Out of an explosion, Blast after blast (in the project since 2026-12-26, 21:24)

Two shows that put an object together, both games (`effects/src/coming/blasted.rs`, `app/src/explosions.rs`): the heap of its
pieces is thrown up out of the game's own explosions, sorts itself in the air and slams together, the last large part last.
Which explosion: of 1800 what the object shows when it is destroyed (`files/src/destroyed_1800.rs`), else one of the shipped
ones. Pace, camera and heights are our own looks. Seen on 30 pictures in 4K: a house, a harbour building, a tavern of 117.

Left out: the explosions give no light
to the building, make no sound, no splashes in water, no trails; the random places of the game for objects without "expl"
are not built.

**Times (2026-12-27, 3840x2160, milliseconds for a picture; residence_tier02_01 of 1800, tavern_01 of 117).** 160 pictures a second need 6.25.

| Show | Game | middle | slowest of 100 | single long pictures |
| --- | --- | --- | --- | --- |
| Out of an explosion | 1800 | 2.0 | 5.8 | 31 at 2.22 s; the first run of a new program also 85 at 0.26 s and 62 at 0.33 s |
| Out of an explosion | 117 | 10.2 | 14.5 | first run: 66 for the first picture |
| Blast after blast | 1800 | 2.1 | 5.7 | 100 for the first picture; 31 to 34 at 2.29 to 2.33 s |
| Blast after blast | 117 | 12.1 | 19.6 | 27 at 4.33 s, 22 at 4.77 s, 40 at 5.94 s |

The first run of a new program waits about 1 s before the show begins (the card translates the shaders), a later one 3 ms (measured in 1800). Esc and a switch in the middle: not measured.

## The black hole is seen (2026-12-27)

Until then "Into a black hole" drew the pieces on their way and nothing where they went. `rust/render/src/hole.rs` with `shaders/hole.vert` and `hole.frag` draws it: black, a thin edge of
light as bright as the scene, and what is behind it bent, out of a copy of the picture (the light bends more the nearer it passes; at five times its width nothing is left of that).
It opens half a second before the first piece goes, grows from 0.044 to 0.12 of the model's size with what it swallows, shuts behind the last piece, and opens once more to let all out
(`Apart::hole` in `rust/effects/src/apart.rs`). A look of the viewer: neither game has one.

## The whirlwind is seen (2026-12-27)

"Carried off by a whirlwind" and the assembly "Whirlwind" moved the pieces round and showed nothing that carries them. `rust/effects/src/twister.rs` gives 96 clouds that go up round and round
in 2.4 seconds, narrow on the ground and wide above, and come again below; `rust/app/src/dusty.rs` (`whirls`) draws them as the dust of the open game. It comes 0.7 s before the first piece
goes and is gone after 0.4 of the way back. Not on the water. Anno 117 ships a whirlwind of its own (`data/dlc03/graphics/library/effects/sand/dust_devil_big_01.cfg`, assets 184622 and
184623, Egypt): 6 units high, as faint as 0.15, made for small ones in the sand, so not used for houses. In Anno 1800 no file is called tornado, twister, whirl, funnel, vortex or dust devil.

What it costs (S9, 2026-12-28; goal of the user: under 3 ms a picture, program and card together; NOT REACHED): 5.5 ms on `theatre_01` at 3840x2160,
2.9 of the program and 2.6 of the card, measured twice. The program's half is not the particles but the calls: about 360 a picture for 13,455 particles.
Tried, measured and taken out again: not drawing clouds that nobody sees (no gain); fewer and larger clouds (lumpy); joining clouds of one effect that
stand behind each other into one call (2.9 and 2.6 as before: in 11,574 of 11,574 cases looked at, what comes next is another part of the effect with another
material, so nothing joined; the pictures were the same). In the storm (0.6 and 1.2) and the black hole (0.5 and 0.3) it gained nothing either.
What could still help, not tried: parts with different materials in one call, their settings in a table and their pictures in one array
(`rust/render/src/particles.rs`, `drawing`'s). The card's 2.6 stay then, so for the goal the clouds must also cover less of the picture.

## Windows that burst, Anno 1800 (G5, 2026-12-27)

No file of broken glass is shipped. Where glass is says the game's own picture of what is lit at night (`cNightGlowMap`): it is black but for the panes and the glass of lanterns.
`rust/app/src/panes.rs` looks at a net of places on every triangle that has one; when the piece breaks loose (`lets_go` of its way) up to 96 shards for the whole building fly out
(`rust/effects/src/shards.rs`), lie there and go home with the rubble. Shape, colour, number and speed are the viewer's. Anno 117 has no such picture: its houses have shutters.

## Bits of the building itself (G2 for Anno 1800, 2026-12-27)

What the games ship as debris is grey stone, planks and beams, the same for every house. `rust/app/src/own_bits.rs` cuts patches out of the three materials with the largest walls of the open model (up to nine,
64 pixels each, as large as they are on the wall) and puts them on flat broken bits; what looks up (0.3 to 0.95) becomes a tile, and tiles slide off one by one like the shingles of Anno 117. The
patches are cut beside the drawing, in the thread that reads the debris. The viewer's own. Small things now lie on the rubble one sees: `rust/effects/src/sinks.rs` lowers each by what its box hangs over
the points on the walls under it (at most 0.05 of the size).

## What falls late falls to the end (2026-12-27)

The card worked out the fall of the pieces from second 0 to 16 of a show. The first rock of the volcano hits after 15 seconds: tiles stopped in the air and the last blow broke nothing. The film of the
fall now begins on the last whole second at least one second before the first piece goes (`Collisions::begins`, `rust/effects/src/collisions.rs`); its 16 seconds count from there. `show_numbers.rs`
faults a show whose last piece has less than 3 seconds left. Dust and cracks lie on the ground of the scene (`marks.rs`), not at the bottom of the foundation, which reaches below it.

## What the games ship that no show uses (2026-12-27; the user chooses, nothing is built before)

Historical leads. The [January inventory](#disaster-effects-in-the-installed-games)
checks current files and identifies several resources shared with existing shows.
Treat older counts and estimates of readiness as unconfirmed.

User, 17:18: "or keep searching in the gamefiles what other shows can be added". Counted over every file as the game sees it: Anno 1800
7,927 `.cfg` and assets.xml, Anno 117 19,444 `.cfg` and assets.xml. Only files were read here, no exe; "decoded" names the doc where a rule
stands already. The page of the archives chat (720 effect files, we use about 35) is in it. The first of each table shows the most.
PROVEN: that the files are there and who names them. INFERRED: what one would see. *Work*: small (all parts are there),
middle, large.

### Anno 1800

| Nr | Show, and what one would see | What is shipped | What the game does with it | What is missing | Work |
|---|---|---|---|---|---|
| 1 | **Sinks as in the game** (ships), **Falls from the sky** (airships): the hull breaks, burns, tips over and goes down, with the game's own explosions and water | a hull of its own that breaks (`clipper_destruct.rdm`), its animation (`death_01.rdm`), sequence 1005 `death01`, 15 s, about 15 effects each; 119 `.cfg` name such a hull: all warships, traders, airships and their skins | plays it when the ship has no life left | film camera, sounds, a button; the sequence itself plays already when chosen by hand | small |
| 2 | **On fire, the fire brigade comes**: flames at the building's own places, smoke, then the helpers with their pump, and it is out | fire 8 files, 9 stories `ci_fire_story_*` (`.cfg` + `.fc`), 20 kinds of helpers; 685 buildings have the points `FireDummy`; people with the animation "put out fire" (408 files) | asset 2001025 FireIncident; decoded: `docs/anno1800/engine/fire-incident.md` | our reader of the points; the way of the helpers | middle |
| 3 | **Riot**: furniture flies out of the windows, stones, torches, banners, a crowd | 9 `chair_out_the_window_*`, `throwing_furniture_01`, 19 banners, 6 stories; people: protest 535, protest walk 438 files | asset 2001040 RiotIncident, at the same points | as Nr 2 | middle |
| 4 | **Built in stages, as in the game**: foundations, steel frame, glazing, done | World's Fair 5 stages, Court of Justice 4, Skyline Tower 4, Iron Tower 3, Research Institute 3, two dams 4 each, the tunnel 3; each asset names the next (`UpgradeTarget`) | the game puts the next in its place when it is paid for | only for these | small |
| 5 | **Festival**: banners unroll at the walls, a parade goes past (drums, trumpets, beer wagon, stilts, elephant, the Queen's coach), confetti, people cheer and dance | 11 banners, about 28 parts of parades, confetti; people: cheer 592 + 267, dance 459 files | assets 141893, 142641, 142997, 141899: which wagon follows which stands there | the way of the parade would be ours | middle |
| 6 | **Help from the sky**: an airship drops crates, water or leaflets on parachutes | 4 `dropgood_parachute_*`, projectiles 1048 to 1051, 5 marks on the ground | the airships of DLC 11 drop them | nothing: airship, flight and landing are there | small |
| 7 | **Fireworks at night** over the building or ship | 12 + 5 + 2 files: three sizes, three colours, from a guild house and from ships | items 191969 to 191971, `Townhall`; decoded for two of them | the night; a show of its own (the user wants none inside a destruction) | small |
| 8 | **Explosion of the factory**, as an accident: a blast, then fire at its own places | `ci_explosion_01`, spreads fire after 2.8 s | asset 141655 ExplosionIncident | as Nr 2 | small after 2 |
| 9 | **Under fire, other weapons**: flame thrower, rockets, torpedo at a ship, mortar, dynamite, fire bombs | 28 `ExplodingProjectile`, 17 muzzle flashes (we use 2) | ships, towers, airships | which gun fires what is in the assets; the guns' models | middle |
| 10 | **Left in ruins**: what the game leaves there: burnt or fallen houses with smoke, and it is built up again | 23 `destruction_*` / `burned_*`, 66 ruins (EOY 21), 11 `burned_ruins`, ruin smoke in 19 assets | campaign, scenarios, military buildings (`HasRuinState` 237) | which ruin belongs to which house is nowhere said: ours to choose **[WRONG/clarified 2026-12-30 (Job 239): for a placed house the engine outcome is determined — same asset/cfg under the Ruin condition bit (`RenderConditionIDs` 26 → `0x02000000`), gated by `Attackable/HasRuinState` (default 0); only the campaign ruin files `burned_*`/`destruction_*` are ours to choose (standalone map/quest assets, never picked per house); see assets-and-packages.md Job 239]** | middle |
| 11 | **Falls ill**: green or purple mist, the doctors | `ci_plague_green_01`, `_purple_01`, 8 stories | assets 140585, 142753 | as Nr 2; quiet | small after 2 |
| 12 | Better in the shows we have: people **run in panic** (522 + 102 files) from what falls, **cheer** (592) when it stands again, **look up** (555); a **crane** and a building site at "Assemble" (`repair_crane_feedback01`, `construction_cube`, `_pole`) | the animations are in the figures we draw already | the game plays them at incidents | who plays what: the number is in each file | small |

### Anno 117

| Nr | Show, and what one would see | What is shipped | What the game does with it | What is missing | Work |
|---|---|---|---|---|---|
| 1 | **Sinks as in the game**: the hull breaks in two, tips, goes down, wreckage and swimmers are left | `flagship_01_sink`, `ship_02_sink` (21.3 s), `flagship_01_wrecked_module`, `shipwrecked_people_floating_*`, `flotsam_03`; 21 `.cfg` | the sequence "Combat 106" of the ship, by its own states | as for Anno 1800 | small |
| 2 | **Under a sand storm** and **out of the sand**: a storm wanders over it, dust devils, sand runs off its ledges, it stands there again | `sand_storm_01/02`, `dust_devil_big/small_01`, `sand_falling_01` to `05`, `sand_gust_01`, `dust_ray_01/02` | assets 182943 / 182651, 184622: storms on the islands of DLC 3 | the weight and the way of the show are ours | small |
| 3 | **Fire, unrest, plague** at the building's own windows and roofs, with the city guard | fire at roof and window (`fire_roof_*`, `fire_window_*`, `_damage_`), 5 burning roofs (461 files use one), 7 `miasma_*` with flies, 3 `riot_*`, cloth at windows, rubble; 867 `.ifo` have the points | assets 23870, 24200, 24207, 24161, 30988, 30989; decoded: `docs/anno117/engine/fire-incident.md` | our reader of the points | middle |
| 4 | **Triumph**: ornaments and flags at the windows, petals, soldiers, chariots, priests, camels march past | 15 ornaments, 10 flags, about 90 parades of three peoples, `confetti_petals_01`; the order of a parade is in 27539, 150391, 2001096 | 29 assets `StandaloneIncidentEffectConfiguration` (`Parade Decoration *`) | the way of the parade would be ours | middle |
| 5 | **Built in stages, as in the game**: Colosseum (3 stages and the finished one), Hippodrome (4 and the finished one); the Colosseum also **collapsed** (`coliseum_ruins_02`) | `coliseum_stage_0` to `_2`, `hippodrome_stage_0` to `_3` | assets 36908, 36911, 36912, 153790 to 153793 | only for these two | small |
| 6 | **The arena plays**: gladiators, and the sea battle with water, ships and archers in the Colosseum | `coliseum/events/naumachia`, `gladiator_battle`, `fight_idle`; 7 finished `.cfg` | asset 3621 | only for the Colosseum; does it stand under Sequences already? | small |
| 7 | **The great wave**: the sea comes, runs over it and goes back | `ocean_wave_huge_01`, `splash_coastal_big_01`, 4 `boardwalk_flood` (DLC 3) | the wave: named by no asset; the flood: a season of DLC 3 | how the water runs round a building would be ours | large |
| 8 | **More of the volcano**: lava fountains, huge explosions, boiling water at the shore | 14 lava effects (we use 2), 3 `ocean_water_boiling_*` | the volcano of DLC 1 | nothing | small |
| 9 | **Mirage**: it shimmers into being in the heat | `fata_morgana_01`, `star_highlight` | DLC 3 | nothing | small |
| 10 | **Left in ruins**: the game's own rubble in its place, with smoke, then it is built again | `roman_residence_ruin_estate_*`, `celtic_residence_ruin_estate_*`, Egyptian ones (lists `RuinCfgs`), 7 `ReplaceWithCustomMesh`, `smoke_ruin_01` to `03` | decided by the asset: `RuinStateConfig` (42), `RuinCfgs` (3 lists, one per people) | nothing: the asset says which ruin and at which health | small |
| 11 | **Larger collapse** for large buildings | `collapsing_building_big_01` | named by no settings file and no exe; the small one is in GlobalBalancing (`ShowCollapseEffect`) | nothing | small |
| 12 | Quiet endings: fireflies at night, bees and butterflies by day, a rainbow after the wave; it is put out with water (`extinguish_fire_01`) | 8 swarms, 2 rainbows | gardens; the last is named by no file | nothing | small |

**What we would take first** (all of it is the game's own, and the most is seen): 1 of both games (ships sink, airships fall), 10 of Anno 117
(its own ruin at the end of "Collapsing into a heap"), 2 and 3 of Anno 1800 (fire brigade, riot), 2 of Anno 117 (sand storm). Row 12 of Anno
1800 needs no new entry in the menu: it makes the shows we have better.

## Polish pass, 2026-12-27

The user's order (17:13): "which agent responsible on polishing SHOWS? we need a bad polishing for everything inside there". Goal and way:
the first job under "People, breaking, collisions, holograms" in `work-lists.md`. Reached when the chats were set up anew (19:30): **all 50
entries of each game by numbers** on 8 chosen objects and 60 others of each game, and **strips of pictures of Assemble and Take apart on
one house** (Anno 1800, `residence_tier02_01`). What is called mended here is in `chats/people/handin/last`, not in the program yet; where it
says "not seen" nobody has looked at a picture of it. A row goes when it was seen right.

**The eight objects.** 1800: `residence_tier02_01`, `cultural_02_main`, `clipper`, `battle_cruiser`. 117: `residence_tier01_01` (roman),
`theatre_01`, `flagship_01`, `onager`. **Tools** (`chats/people/tools`, each says in its first line how it is started): `numbers.sh` (every show
by numbers, no window, 40 s for the eight), `strip.sh` (a group of shows as sheets of small pictures), `looks.sh` (some shows at some second in 4K
from chosen sides, and `lies.txt`: where each body lies).

### Mended

| Show | What was wrong | Where | Proof |
|---|---|---|---|
| Blown up, bullet time: flown through | the camera jerked once by 1 to 3 degrees when it set off; its looks are evened out by a mean, which also moved the first one | `aim.rs`, `looks_by` | a test; 95 such faults on 120 objects, none any more |
| the same | for 1.3 to 2.1 s nothing was in the picture: it turned back over the side where no piece hangs | `aim.rs`, `looks_along`, `nothing_seen`: it takes the side with more to see | a test; by numbers none of the eight objects any more (19:08), the 120 others: `NOTE.md` of the hand-in |
| Shaken, Lifted and slammed, Collapsing, Felled, bullet time | right after the click the camera went down to the street in 0.7 s, up to 74 degrees a second: the time of a way counted only the turn round the object | `film_camera.rs`, `takes` | a test over all shots: at most 40 |
| every show of Assemble played first on an object | the camera went once round, missed the show and never came home (the main chat mended the same) | `film_camera.rs`, `show.rs` | a test: it comes home from every effect |
| Into a black hole | a flat black disc up to five times its width lay over the background | `hole.frag`, `hole.rs`: colour and alpha are carried, a glowing disc, light bent round it | compiled; not seen |
| Whirlwind, Carried off by a whirlwind | a few round puffs that did not turn with the pieces | `twister.rs`: 120 clouds in a funnel and 40 of a ring of dust at its foot | tests; not seen |
| both, and the hole | the dust stood still beside them | `drawn.rs` (new): it goes round and up, or is swallowed | tests; not seen |
| all that falls | heavy things set off at full speed at once | `falling.rs` (`GETS_GOING`), `collisions.rs` | tests |
| all | a show that cannot begin did nothing and said nothing | `picture.rs`, `plays` | read in the code |
| all, Anno 1800 | flags and sails on a turned thing blew to the wrong side | `rust/cloth`, `cloth/swings.rs`; numbers in `cloth-and-plants.md` | a test counts cloths against the wind; not seen |

### Faults that are left

| Show | On what, when | What is seen | Known so far |
|---|---|---|---|
| Losing its weight, then crashing down | 1800 house, 6.8 to 8.7 s | a strip of wall with a window and a window frame hang 1.3 house heights up after the crash (pieces 1, 3, 4, 6, things 18, 35, 37) | the limit of 256 bodies is **not** the reason (the house has fewer); only some of these have no falling body (`SHOW … without one: piece …` in the numbers); next: `looks.sh` at 8.7 s with the view `hunt`, and `lies.txt` |
| Torn away by a storm; Felled; Blown up (all four kinds); Under fire; Shaken | the same house, when all lies still | 7, 7, 3, 3 and 2 pieces count as hanging; Collapsing 0 | not looked at from close by: some may lie on others |
| Shelled from far away | very small things (people, a window, a newspaper): 11 of 120 objects | the camera turns with 80 to 207 degrees a second 0.9 s after the shot | Mended 2026-12-31: 1 of 120 objects left, `dlc11_scenario03_newspapers_02`, 80 degrees a second at 12.2 s (after the hit, another moment than before). The gun stands 12 diagonals of the thing away or 30 sizes of the gun, whichever is more (`barrage.rs`, `far`) |
| Floor by floor, Raining down | 19 of 120, up to 1.7 s | an empty picture at the beginning | Mended 2026-12-31: 1 of 120 left, `garden01_04x04_v3`, 0.7 s. The show starts when the first piece comes into the picture (`coming/mod.rs`, `comes_out`) |
| Clockwork, Growing | 16 of 120, all flat (fields, plants), up to 1.9 s | the same | Mostly mended 2026-12-31: Growing none, Clockwork 3 of 120 with 0.9 to 1.4 s (`harvester_01_colony_02`, `ruins_room_half_01`, `big_colony01_01_turret`). The show starts 0.35 s before a twentieth of all is out; a piece counts as out when a tenth of the points on its walls is over the ground, not the top of its box (`together.rs`, `bulk`) |
| Lifted off, Swallowed | 14 of 120 | the place is empty for 1.0 to 1.8 s before the building comes back | Mostly mended 2026-12-31: Lifted off none, Swallowed 4 of 120 with 1.2 to 1.6 s. Looked at on `work_trailer.cfg` 0.3 s before it was back: the fence and the smoke come sooner, the difference is small. What had vanished comes back from 0.3 sizes up or from just under the ground (`home.rs`, `FROM`, `UNDER`), sets off at once (`AHEAD`), and the place is empty for 0.15 s and not 0.3 (`apart.rs`, `EMPTY`) |
| Bombed from an airship | 4 flat things | the hull fills the whole picture for a moment (20 to 26 s) | WRONG, 2026-12-31: nobody can see that. The ship stays in the air while the building comes back, but has faded after a quarter of that way (`airship.rs`, `GOES`); the camera reaches the place after 83 % of it. The check counted a ship that is not drawn; mended there |
| several | `residence_tier04_07_03_roof`, `agriculture_02_field_01` | the camera turns with 27 to 38 degrees a second and jerks once at 2.2 s | not looked at |
| all | five objects without a place for the camera: four grounds of Anno 117 without a corner over the ground, and `quay_system_02_element_03_var_02` of Anno 1800, which has corners | the check stops | Mended 2026-12-31: a show in which nothing moves is 0 s long, 0 of 0 gave no number for the place of the camera in the check (`film_camera.rs`, `goes_on`; `aim.rs`, `NEAREST`). Nobody saw it in the program: the program from before the mend shows the plaza in 5 shows and the quay in 4 as they should, pictures of 2026-12-31. All five play through every show. The check still calls the four grounds empty, as it has no points on them; the quay has 8 faults of its own (empty pictures, nothing moves) |
| Blown up, bullet time: flown through | the camera looked for its way where the pieces fly, but not where they fell onto others or lie in chunks; small and low models were passed at once and the picture stayed empty for up to 9 s | `show.rs`, `hangs`; `film_camera.rs`, `BLANK` | Mended in part 2026-12-31: the places come from the same rule as the picture (5.4 ms at most, once), and a way whose looks are empty in a row for more than 6 % of it is not flown, the camera goes around instead (9 of 97 flights when last counted). Three more that the check calls empty are not, seen in pictures 2026-12-31: see "The looks of fields and sties" at the end. The check of all shows had 136 faults on 120 objects and has 41; part of that is the check itself, which now looks at the ground of a slab that is only ground, and at people and pieces without points on walls |
| ten shows on four objects | the camera kicks: 10 to 15 where less than 10 is allowed (`residence_tier04_07_03_roof`, `agriculture_02_field_01`, `agriculture_colony01_04_field_02` 2.1 to 2.9 s after the click, `dlc11_scenario03_newspapers_02` at the hit of the shell). How fast it turns is within the limit of 80 degrees a second but for one of the two runs of the newspaper, which has 80 | the check | OPEN, 2026-12-31: only by numbers, nobody has watched it |
| all | `object_movers_06` | nothing in the picture in any show | not looked at |
| Lifted off piece by piece | 1800 house, about 4.7 s | the dust that trickles from each piece looks like round brown balls in a row | `raised.rs`, `Trails::shed` |
| Orbit, docking one by one | 1800 house | a brownish puff at the left wall while things dock | not looked at |
| Blast after blast | 1800 house | bursts go off beside the house when that is whole already | not looked at |
| all of Assemble | 1800 house, 0.12 and 0.25 s | about 145 of the 384 parts of the picture change in one picture | late pictures or shadow: a question for the renderer |
| all | 1800 house | the film camera looks at the side in the shadow | compare with a plain picture first |

### Not looked at yet

State of 2026-12-27. Since then looked at: the shows on `theatre_01`, `residence_tier05_01`, `heavy_06` (S2, S3), towers, harbours and a cruiser (S8).

Pictures of the other seven objects; Holograms, Blueprints and the Camera group; the show that comes when an object opens; the slowest picture
of each show; sounds by ear; the last picture beside the first.

## Nothing is a spectator: what answers in each show, by numbers (S4, 2026-12-27)

Six objects: 1800 `residence_tier02_01`, `heavy_06`, `cultural_02_main`; 117 `residence_tier01_01` (roman), `theatre_01`, `kontor_01`. Each number is
the largest of its whole show, from the weakest to the strongest of the six. *People*: of 36 places around the object, on how many somebody is moved
(the object with the fewest). *Air*: how hard flags and dust are blown at. *Plants* and *banners*: the strongest swing that the show gives them. *Wind*:
the show has a wind of its own, which moves plants, flags and sails besides. Measured by `rust/app/src/who_reacts.rs` (an ignored test; ANNO_GAMES, FILES).

| Show | People | Air | Plants | Banners | Wind |
|---|---|---|---|---|---|
| From the middle outwards | 36 of 36 | 3.9 to 6.3 | 6.5 to 11.2 | 0.35 to 0.59 | - |
| From the outside in | 36 of 36 | 3.8 to 6.0 | 6.3 to 11.2 | 0.34 to 0.59 | - |
| Floor by floor from the sky | 36 of 36 | 4.7 to 6.3 | 10.8 to 13.8 | 0.59 to 0.74 | - |
| Raining down, tumbling | 36 of 36 | 3.4 to 6.8 | 6.3 to 11.2 | 0.33 to 0.60 | - |
| Growing out of the ground | 36 of 36 | 4.5 to 7.5 | 8.8 to 16.0 | 0.49 to 0.87 | - |
| Wave from one end to the other | 36 of 36 | 4.3 to 7.5 | 6.3 to 11.2 | 0.33 to 0.59 | - |
| Whirlwind | 36 of 36 | 3.8 to 7.5 | 6.7 to 11.2 | 0.37 to 0.61 | - |
| Orbit, docking one by one | 36 of 36 | 4.0 to 6.6 | 6.7 to 11.2 | 0.36 to 0.62 | - |
| Magnet, floating pieces snap in | 36 of 36 | 3.6 to 6.3 | 6.5 to 11.2 | 0.35 to 0.62 | - |
| Rebuilt from its ruin | 36 of 36 | 4.1 to 6.9 | 6.7 to 11.2 | 0.37 to 0.61 | - |
| Folding up like a pop-up card | 36 of 36 | 3.7 to 6.3 | 6.7 to 11.2 | 0.37 to 0.60 | - |
| Clockwork, screwed out of the ground | 36 of 36 | 5.5 to 9.9 | 15.4 to 16.0 | 0.84 to 0.88 | - |
| Explosion running backwards | 36 of 36 | 5.1 to 11.3 | 6.7 to 16.9 | 0.37 to 0.93 | - |
| Out of an explosion | 36 of 36 | 7.2 to 10.2 | 16.0 to 16.0 | 0.87 to 0.88 | - |
| Blast after blast | 36 of 36 | 7.0 to 11.9 | 9.6 to 14.7 | 0.53 to 0.80 | - |
| Blown up | 36 of 36 | 4.8 to 11.3 | 9.0 to 20.4 | 0.49 to 1.10 | - |
| Blown up in slow motion | 36 of 36 | 4.6 to 11.7 | 9.0 to 20.4 | 0.49 to 1.10 | - |
| Shaken down by an earthquake | 36 of 36 | 4.7 to 8.7 | 6.7 to 20.1 | 0.37 to 1.07 | - |
| Lifted and slammed by gravity | 36 of 36 | 5.6 to 10.9 | 11.9 to 22.4 | 0.64 to 1.24 | - |
| Collapsing into a heap | 36 of 36 | 5.3 to 12.9 | 7.0 to 17.5 | 0.38 to 0.96 | - |
| Felled like a tree | 33 of 36 | 5.4 to 16.7 | 7.6 to 22.4 | 0.42 to 1.24 | - |
| Torn away by a storm | 36 of 36 | 4.8 to 14.1 | 7.6 to 18.5 | 0.41 to 0.99 | wind |
| Carried off by a whirlwind | 36 of 36 | 0.0 to 0.0 | 0.0 to 0.0 | 0.00 to 0.00 | wind |
| Losing its weight, then crashing down | 36 of 36 | 6.1 to 13.0 | 8.3 to 19.0 | 0.46 to 1.02 | - |
| Into a black hole | 36 of 36 | 1.7 to 4.2 | 4.0 to 7.2 | 0.22 to 0.37 | wind |
| Swallowed by the ground | 36 of 36 | 3.2 to 4.6 | 6.5 to 9.6 | 0.35 to 0.53 | - |
| Lifted off piece by piece | 36 of 36 | 0.0 to 0.0 | 2.8 to 5.6 | 0.12 to 0.31 | - |
| Blown up, bullet time: once around it | 36 of 36 | 4.6 to 12.6 | 9.0 to 20.4 | 0.49 to 1.10 | - |
| Blown up, bullet time: flown through | 36 of 36 | 4.6 to 12.6 | 9.0 to 20.4 | 0.49 to 1.10 | - |
| Blown up, bullet time: under fire | 36 of 36 | 8.1 to 13.9 | 13.5 to 22.4 | 0.75 to 1.23 | - |
| Shelled from far away | 36 of 36 | 9.4 to 12.5 | 16.0 to 16.0 | 0.87 to 0.89 | - |
| Bombed from an airship | 36 of 36 | 9.7 to 11.0 | 16.0 to 16.0 | 0.87 to 0.88 | - |
| Under an erupting volcano | 36 of 36 | 9.4 to 11.8 | 16.0 to 18.4 | 0.88 to 1.02 | - |

- **Lifted off piece by piece** moved no plant and no banner (0.0 on all six). Mended: they swing where each piece comes loose, by its weight (`taking_part.rs`, `trembles`).
- **Whirlwind** (Assemble) has no wind of its own although it draws a column of cloud: written by `drawing` (`swaying.rs`), in `main` since f057ddb.
- **Carried off by a whirlwind** has no blows, but its wind moves all of them.
- **Not measured here:** smoke, loose crates, and people who stand high up (towers, gates, quays): those only by pictures.

## Heavy things feel heavy: the speed of the heaviest piece in Assemble (S5, 2026-12-27)

Sizes of the object in a second, the largest of the same six objects. Only the two rows with two numbers in the first column were changed.

| Show | In its first 0.1 s | At its fastest | 0.1 s before it hits | After it |
|---|---|---|---|---|
| Blast after blast | 1.09 | 1.09 | 0.89 | 0.00 |
| Clockwork, screwed out of the ground | 0.23 | 1.78 | 1.00 | 0.00 |
| Explosion running backwards | 0.05 | 0.72 | 0.72 | 0.00 |
| Floor by floor from the sky | 0.05 | 1.09 | 1.11 | 0.00 |
| Folding up like a pop-up card | 0.00 | 1.99 | 1.99 | 0.00 |
| From the middle outwards | 0.19 | 0.99 | 0.37 | 0.00 |
| From the outside in | 0.16 | 1.00 | 0.37 | 0.00 |
| Growing out of the ground | 0.06 | 0.27 | 0.27 | 0.00 |
| Magnet, floating pieces snap in | 0.05 | 2.10 | 2.13 | 0.00 |
| Orbit, docking one by one | 1.31 | 4.17 | 0.37 | 0.00 |
| Out of an explosion | 1.13 | 1.13 | 0.98 | 0.00 |
| Raining down, tumbling | 0.08 | 1.09 | 1.11 | 0.00 |
| Rebuilt from its ruin | 0.17 | 0.89 | 0.37 | 0.00 |
| Wave from one end to the other | 0.59 before, 0.28 now | 0.73 | 0.73 | 0.00 |
| Whirlwind | 2.85 before, 1.18 now | 3.05 | 0.37 | 0.00 |

- **Whirlwind:** heavy pieces came in at full speed; now they gather it (`coming/carried.rs`). **Wave:** it rises from rest (`coming/plain.rs`).
- Every heavy piece stands dead still after its hit; the bump and the dust go by its weight. The two blasts set off at full speed, and should.
- **Orbit** is on its round already when it appears (1.31): left so, it hangs there and is not set off.
- What is carried (0.37) is set down as by a crane, slower than it flew.

## The film camera where the numbers say it loses the building (S3, 2026-12-27)

`--ways` names stretches with the middle of the object outside the picture. Looked at, 11 to 15 pictures each (a film's own time is about 15 s later: it goes round the object first):

| Object, show | Pictures without the middle | What is seen there |
|---|---|---|
| 117 `theatre_01`, From the middle outwards | 580 | the flight in among the audience before the show: meant |
| 1800 `residence_tier05_01`, Shelled | 313 | the shell beside the high house, then the roof that it hits: meant |
| 117 `theatre_01`, flown through | 458 | the stands, the columns, people in the air; one picture mostly dust |
| 1800 `heavy_06`, flown through | 451 | dust, fires and a torn tank; about 2 s with little else |
| 1800 `residence_tier05_01`, flown through | 250 | 15 pictures: the house in pieces, the rubble, the way home; always something to see |

No change to the camera. `--ways` once more on the first, second and fourth object, 32 shows each: no leap, never through a wall of the whole model, all come home;
line by line the same numbers as before S4 and S5.

**Found on these and other pictures, mended (2026-12-28):**

- 1800 `residence_tier05_01`, blown up: its dust stood in two flat slabs. The rolling wave began at the height of the first hard hit (1.85 of 4.00), about 30 clouds at once; now it wells up from the
  ground and the haze spreads from there to the hit (`dust.rs`, `rolls`). A little of the gap can still be seen.
- 117 `roman_tower_01`, Blown up: the roof was said to hang over the tower. WRONG, 2026-12-27: seen from close by it leans on the tipped upper storey.
- An archer stood upright on the wreck of that tower. Whose floor is let go now falls over on it, towards its middle, and stands again on the way home (`ruins.rs`, `topple`).
  Not seen on an object: the same for people who are a small thing on a piece; who has walked onto another piece than at first goes by the first; copies of one figure are not all known to it.

## The quay is ground (S8, 2026-12-28; decided by the main chat)

Anno 1800 lays a quay under its harbour buildings (`quay_1800.rs`), up to 78 props on a building. They were parts like all others and flew along. Now all its
tiles are one piece that is always ground (`split_on` in `cutting/split.rs`, `on_quay` in `pieces.rs`), and the building is measured and cut as if the quay were not there.
A tile is told from the fence of a field, which comes the same way, by its shape: it is flat or goes deeper than it is high (-3.50 to 0.35; the fence 0.00 to 0.25).
The ground of a show is the height 0 there, not the top of the tiles' railings: else low crates stayed standing.

| Show | `harbor_01_var02` (78 tiles) | `kontor_02` | `production_colony03_01` |
|---|---|---|---|
| Blown up, Lifted off | lies | lies | lies (only Blown up) |
| Whirlwind (Assemble) | | there from the start | |
| Hologram build-up | | is built up with the rest | |
| Into a black hole | | is swallowed at the end, as paving always was | |

The railings that are part of a tile stay with it. Rubble that falls over the edge of the quay lies at the height 0 beside its wall (seen from close by on `kontor_02`, 7 s): the grid is the
ground of every show, also for buildings whose foundation goes deeper, like `theatre_01` of Anno 117. To let it fall to the foot of the quay would take the bodies, the bits and the dust.

## What is left of a building smokes (S7, 2026-12-28)

After a show that lets a building fall, the game's own ruin smoke rises over the heap: from 1.5 s before the last landing on (it takes a while to grow), and it is gone
after 0.35 of the way home (`app/src/smolders.rs`; both numbers are ours). Which files, how many and where says the asset (`as_ruin::smokes`, both games). An object whose asset names no
such smoke has none; nor has one on the water, one that a black hole swallows, and one that is shown "As a ruin", which smokes already.
The game puts it anywhere on the ground plan, on `kontor_02` at first on the empty corner of the quay: in a show the dice are thrown again until it stands where
high pieces were. Smoke of a ruin is no fire of ours: "Burning down" keeps its own.

## Nothing is a spectator, the new parts (S8, 2026-12-28)

- **People in the whirlwind that builds** just stood there (three on the platform of `harbor_05`): in a show that builds nothing moved who stands on the ground but blows.
  Now they brace themselves against the wind as long as it blows (`Gale` in `effects/src/staggers.rs`; all numbers are ours).
- **What broke into chunks hung in the air for seconds**, like the gable of `theatre_01` (117) after "Blown up": it sank by 0.012 of the building's size a second. Cause, in our own
  shader (`rigid_bodies.glsl`): "nobody gets faster than what pushes it" cut the whole speed, the fall too. Chunks that hold together and turn a little pull at each other sideways, and in each step the
  limit took that from the fall. A test with four chunks 2 sizes up shows it: 1.98 high after 1.5 s, one alone 0.93. The limits now hold only for what lies on something or is pushed.
  Two earlier explanations of mine were wrong: the boxes of the audience, and chunks that hit each other.
- **The list `people` of `pieces.rs` holds only somebody who is a whole piece**, not a small thing on one, like the audience of `theatre_01` (117). `crowd` has those. One mesh of an
  audience is up to 0.37 of the building wide: its box fell like a floor that nobody sees (`one_person` in `outlying.rs`).
- **People and animals were cut to pieces**: the elephant and its handler of `animal_handler_colony_02_03_back` (1800), the driver and the horses of `quadriga_front_01` (117). Whoever is alone or
  one of a few is a piece of his own, and large pieces were cut into storeys and chunks. A part on joints whose object file, mesh or one of whose animations lies in `/inhabitants/` or `/wildlife/`,
  in Anno 117 also in `/library/animations/` or `/library/animation/`, is a body now and stays whole (`is_alive` in `app/src/figure.rs`; the folders are those of the shipped files, listed for each game).
- **A flag stayed in the air when its pole flew off** (`stadium_03_world_championship`, 1800, "Torn away by a storm" at 2.5 s): it went with the building whose box was around it. What touches a slim
  upright thing that reaches lower than it does goes with that now (`pole_of` in `crowd/src/cutting/things.rs`; the numbers are ours).
- **The elephant's handler still flew apart in "Blown up"** (found in pictures by `checks` and here, 2026-12-28): the handler was one piece, but a piece that is tall beside small things got the
  storeys of a house, and the shows take storeys apart. Parts that are people, animals or cloth get none now (`split_on` in `crowd/src/cutting/split.rs`, told by `app/src/pieces.rs`).
- **Then the handler sank into the ground** (found by `checks`, 2026-12-28: no shins at 1.6 s, nobody at 2.0 s). Nothing under the ground is drawn of what has moved. Two causes:
  - Who falls over turns about the middle of their feet, so half of them lay in the ground: by numbers 48 % of the handler, 50 % of the elephant and of `slinger_lean_m_01` (117). They come up by
    half their thickness now: `up = |axis across| * 0.5 * (wide * |axis z| + deep * |axis x|) * |sin(angle)|` (`lies_on` in `effects/src/pushed.rs`, also for who tips over on a piece, `ruins.rs`;
    our own rule). Test with the games: `who_is_thrown_over_lies_on_the_ground`; it knows nobody who stands on a piece, whose fall the card works out.
  - A unit seen from afar is drawn larger about its middle, as in the games (`Figure::whole_size`), but the show turned its pieces about where they stand without that, and looked for the cracks of
    chunks there: the bales on the elephant came down almost whole. The table for the card is enlarged as the unit is (`Moves::grows` in `app/src/moves.rs`). Buildings have the size 1.
    NOT CHECKED: lamps, smoke and the cloth's own movement on a unit drawn larger, during a show.
- **Cloth broke like a wall** (job S10): the canopies of `market_canopies_01` and the banner of `flag_police` (both 1800) tore into plates with stone in their edges. A piece that is cloth stays
  whole now and comes down as it is (`spared` in `effects/src/breaks.rs`). Looked at in "Torn away by a storm": these two, `prologue_tourism_ship`, `stadium_03_world_championship`,
  `3rd_party_03_kontor` (1800) and `mini_institution_03_skin_02` (117). Two tests that need the games watch it: `nobody_is_cut_up` and `cloth_is_known`.
- **Lamps of what is planned** (found by `checks`, 2026-12-29): orange light shone inside the red hologram of `heavy_01`. In both games a plan's lamps are off, and in Anno 1800 those of what one
  holds shine in its red ("Its lamps" in `ANNO1800-MATERIALS-SHADERS-MAP.md`, "Lamps of a plan" in `ANNO117-06-SHADERS.md`); `Plans::tint` in `app/src/planned.rs`.
- **Why Assemble shows cost more shadow** (measured by `checks` on `heavy_06`: 2.31 and 2.48 ms on the card, "Lifted off" 1.27; counted here, 2026-12-29): the model is drawn once more for each chunk of
  the piece that lies in most of them (`Moves::rounds`), and each time with ALL corners of every block that holds such a piece. "Lifted off": 4 rounds, 5 blocks beside the first round. "Raining down":
  up to 22 rounds, 51 blocks; "Whirlwind" the same. The shadow does this in each part of its map, because nobody sorts what a show moves (`knows` in `render/src/renderer.rs`).
  Open, not built: hand each round only the triangles of the pieces that it draws. No look changes by that; the owner is `drawing`.
- **The first plan after a new version stutters**: 0.9 s (Anno 1800) and 3.3 s (Anno 117) for one picture, once; the graphics driver makes a shader ready and keeps it. The next start had at
  most 16 ms in Anno 1800, 101 ms in Anno 117. GONE, measured 2026-12-29 (`drawing`, tours `ahead_plan_1800` and `ahead_plan_117`, an empty store of the driver, no screen): since the shaders are built behind the
  start page (`ahead.rs`, 2a0ccdc) no picture after the first click on "Planned, then built" takes more than 59 ms in either game, one run each. Drawing a plan behind the start page too was tried: 1 and 2 programs more,
  nothing one sees, left out. Not measured: a click before the building ahead came to its end.
- **Sails went flat in slow motion** (job S16, 2026-12-29; found by the main chat in the still of the clipper). Not the show and not the distance of the camera: in slow motion, which is ours, the cloth was
  stepped by the sliver of time of each picture. A particle is pushed by `way * seconds` in a step, but its edges are straightened as many times in a short step as in a long one
  (each pass by `ease ^ (ease_rate * seconds)`), so many tiny steps pull a sail flat. The clipper's 15 sails, how far they belly at 60 pictures a second: 0.38 m; at a tenth of the speed about half of it,
  at a fiftieth about a third. The slider for the speed did the same. The game gives its cloth whole pictures: whole milliseconds, at most 66 (Anno 1800, `0x141d864af`, `min(frame ms, 66)`, read
  2026-12-29; found again by its bytes, `b8????????488bcf443bf8` at `0x141d864a0` in `rules_1800.rs`, where our program reads the 66). Now a slow show steps it by whole pictures too and glides from one step to
  the next (`Glides` in `app/src/cloth/swings.rs`): 0.38 to 0.40 m at 0.3, 0.1 and 0.02 of the speed, and no leap. Tests for each game: `sails_of_anno_1800_stay_full_in_slow_motion` and
  `sails_of_anno_117_stay_full_in_slow_motion`. `ship_02` of Anno 117: 1.16 to 1.30 m, 1.32 at full speed.
  At 34 s of "Shelled from far away", in the blast, the sails are slacker than at 30 s: probably the air that the blast pushes at them (`air.rs`), NOT proven. At 160 pictures a second the steps are short too, in the games as here: left as it is.

## Directing assembly and damage

Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-02.
These are creative choices for the viewer's shows. The game configuration
and the model's own animation stay unchanged.

| Shot | What the viewer should see | What to check |
|---|---|---|
| Whirlwind assembly | Incoming pieces cross at different depths. The camera rises with the structure, then settles low enough to show its full height. | Play from a fresh asset and replay from the opposite side. Look for an empty opening, a clipped roof or a long orbit. Check a theatre interior at the top of the arc. |
| Explosion | The building stays readable at the instant it breaks. The camera pulls back to give the flying pieces room. | Compare camera movement with the first actual release. Check the user can take control halfway through. |
| Structural collapse | Keep the centre of the collapse in view, descend with the weight and allow the dust to settle. | Follow the released pieces to ground contact. Check the rubble remains visible before the scene resets. |

**Why those choices.** [Tony Zhou's analysis of Michael Bay](https://www.youtube.com/watch?v=2THVvshvq0Q)
and [Fast Company's discussion](https://www.fastcompany.com/3032705/why-do-we-love-michael-bays-cinematic-bayhem)
explain how motion at several depths gives a shot scale. [John Seale on George Miller's framing](https://theasc.com/video/john-seale-asc-acs-framing-mad-max-fury-road/)
explains how keeping the subject near centre helps the eye follow fast action.
[ILM's effects breakdown](https://www.fxguide.com/fxfeatured/age-of-extinction-ilm-turns-up-its-transformers-toolset/)
separates primary motion, travelling pieces and secondary effects at contact.
For users sensitive to motion, keep [camera control](https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/117)
available during the shot.

**Whirlwind timing.** In `879c7155`, the camera follows a quadratic curve.
For the shot's eased progress `p` from 0 to 1 and starting, control and ending
rigs `A`, `B` and `C`, each component is
`(1 − p)² A + 2(1 − p)p B + p² C`. The safety check samples the same path.
An open room gets a higher middle view. Shows measured a 1.6 s approach in six
first-play and replay checks on Heavy 04, the bakery and the theatre. The theatre's
interior stayed visible for 3.6 s. Both closed models briefly left the projected
view for 0.12 s, with up to 51% of the bakery outside the frame during entry.
These figures describe the projection test. They do not establish pixel coverage.

**Impact timing.** In `ee014494`, the debris loader retains contacts received
before it is ready. Each event keeps its original time and pane position. Expired
chips stay expired. A new show clears pending contacts. Drawing checked both games
with forced delays, interruption and failed loading. Normal recorded shots preload
these resources, so a film alone cannot measure the frequency of this issue.

**Destruction camera.** Shows aligned the first pullback to the actual first
release in `8304fb36`. The shot keeps the original side used to plan the action.
`96ce74bc` measures yaw modulo a full turn in the test. Checks reviewed 18
first plays and replays of the three shots on Heavy 04, the bakery and theatre.
The first release in the two damage shows ranged from 0.81 to 1.05 seconds.
The tests found no camera jump. A camera move alone cannot add missing geometry.

**Volcanic eruption in Anno 117.** In `d273ea1f`, Shows used the eruption's
camera path on first play as well as replay. The old opening circled the
building and even toured the inside of the theatre while the eruption waited.
The installed theatre test at front 0.8 reached the end of the wait in 7.8 s
instead of 36.7 s. Its first rock launched at 10.8 s, previously 39.8 s.
Checks found the projected crater centre inside the frame for all 107 samples
per run from 8 through 34.5 s. The late shot still lost up to 26% of the
projected building samples. The camera tests include manual interruption.

Main compared two 3840 × 2400 recordings of the theatre with 235 rendered
frames per run, saving 19 views each at two-second intervals. At 16 seconds
the earlier shot faced the seating. The new shot showed the crater, falling
rocks and theatre. The model preview still has a dark gap between the isolated
mountain and building, and some impacts appear suspended. Shows measured
3,523 of 49,935 opaque or cutout corners at or below the foot before scaling.
This does not establish a continuous terrain surface. The renderer also logs
a skipped decal on `impact_ground_big_01.cfg`. No island or terrain comparison
was made. Do not move the mountain down on the evidence of this shot.

## Editing a motion in two poses

Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-02. Design proposal
only. A first editor could let someone change an assembly without learning
a full animation package.

1. Pick a rigid part or camera. Set a start time and save its position and rotation.
2. Move the playhead, move the part and save the second pose. Play the range.
3. Choose constant speed, ease in or ease out. Drag either key to retime it.
4. Save an edit file alongside the project with the game, asset, part identity,
   time and transform of each key. Keep the original animation available for
   comparison. Disabling a track should immediately restore it.

This follows the [keyframe workflow in Blender](https://docs.blender.org/manual/en/latest/animation/keyframes/editing.html).
Begin with a door, roof, camera or an existing clip's playback speed. A face or
rider needs the original skeleton, joint hierarchy, bind transforms and vertex
weights. [Khronos explains how those inputs deform a mesh](https://github.khronos.org/glTF-Tutorials/gltfTutorial/gltfTutorial_020_Skins.html).
The editor would also need to check a saved part still exists when detail levels
or mods change. If the match is ambiguous, leave the track disabled and ask for
a new target. Writing game-ready animation files would need separate validation.

## Disaster effects in the installed games

Main (Codex desktop, GPT-6.3 Astra, Extra High), confirmed 2027-01-02.
These counts describe files, their contents and standalone viewer previews.
They do not establish the games' runtime triggers or solver implementations.

### What the viewer can show

| Candidate | Installed evidence | Current limit or suggested use |
|---|---|---|
| Anno 1800 industrial damage | `impact_brick.cfg` emits a grey puff. `impact_metal.cfg` throws sparks. Both were visible at one second. | The viewer uses a brick emitter in `dusty.rs`. A metal response needs reliable identification of the surface that was hit. |
| Anno 1800 ship fire and city incidents | `ship_vehicle_fire`, `shot_flamethrower_01` and `ci_plague_green_01` showed fire, a directional jet and mist. | Confirm attachment points and stop conditions on the host before combining them. |
| Anno 1800 riot | `chair_out_the_window_01.cfg` has a model, an animation and three particle entries. Sequence 0 moves the model from 0 to 1999 ms. | The original close view missed it. Wider views showed the chair separating. The host still needs a window and direction. |
| Anno 117 sandstorm | `sand_storm_01` and `dust_devil_big_01` both showed visible dust. The former names one RDP twice. | A show needs a travelling front, a view of the building through the dust and a clear ending. |
| Anno 117 volcanic eruption | `lava_fountain_01a` and `lava_explosion_huge_colliding_01` showed particles. The latter and `volcano_main_performance_01.cfg` both reference `lava_explosion_huge_colliding_05.rdp`. | `volcano.rs` already reads the scene and asks for its played emitters. Check timing and avoid adding the same emitter twice. Crater lights remain outside this route. |
| Anno 117 stone impact and fire | `impact_stone_mid_01` showed fragments and smoke. `fire_burst_01` and `miasma_burst_01` both showed particles and have sound tracks. | Pair the burst with a confirmed hit. Previewing particles does not test the light or sound. |
| Anno 117 water | `ocean_water_boiling_big_01` showed steam but logged two omitted water materials. `ocean_wave_huge_01` logged one omitted material. | All five wave PNGs at 1, 5 and 17 seconds were byte-identical and blank. The standalone renderer needs the water pass. A longer timeline did not solve it. |

The menu already includes **Structural collapse**, **Explosion**, **Earthquake**,
**Storm damage** and **Artillery strike**. `show.rs::names_of` filters **Airship
bombing** to Anno 1800 and **Volcanic eruption** to Anno 117 when a game is known.
The commands for testing use the internal names in `desk/menus.rs`.

### Counting effects

Use `anno_research <game> files <maindata> .cfg .rdp .rdm --limit 300000`.
Keep live CFG paths with an `effects` or `particles` directory, including DLC
and deprecated paths. Request those exact paths with `files --out` in batches.
All 602 selected files were read. Count each file once per kind of ConfigType.
The last two columns count files with a Type 3 entry first in a TrackElement
and a literal full CFG path in `rust/app/src` or `rust/effects/src`.

| Game | All CFGs | In scope | Particle | Model | Light | Decal | File | Sequence | Type 3 | Literal path |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1800 | 7,927 | 383 | 206 | 144 | 50 | 52 | 50 | 248 | 27 | 17 |
| 117 | 19,444 | 219 | 200 | 37 | 33 | 4 | 12 | 61 | 2 | 18 |

A match can be a test or an unrelated use. An unmatched path can be loaded
through an asset, sequence or child file. The 35 literal matches give no count
of active show effects. The local inventory in `reports/show-effects-2027-01-02`
identifies direct references and all 16 sampled paths. At 3840 × 2400, 14 gave
visible output without a logged omission, one showed steam only and one was blank.
The other 586 were inspected as data only.

The companion `asset-links.tsv` locates literal references in the installed
`assets.xml` for 260 of the Anno 1800 files and 116 of the Anno 117 files.
Join on game and path. The first line number and example tag are search aids.
Nested dependencies and matches built at runtime need separate checks.

For Anno 117, markers 182651, 182950 and 184622 refer to the sandstorm,
sand gust and dust devil variants, respectively. Visual effect 149397 names
three lava explosions in phase 144837 with start time 30000. Its sound 147880
resolves to `evt_env_spt_lava_spout` (Wwise 2277152325). The boiling water
effect 149370 in that phase starts at 213000 and references sound 152745
(Wwise 141132955). In Anno 1800, visual object 102404 names the flamethrower
shot. These are configuration links. The viewer still needs to choose a
host, schedule each cue and stop looping audio when playback ends.

### Sequence, light and sound

The seven suggested visual layers are an art checklist. Files choose different
combinations and timings. The following facts come from live archive data.

* Anno 1800 has 15 CFGs under `data/graphics/effects/military/explosions/`.
  All have particles. Three contain a light and none has a MODEL or DECAL node.
  `explosion_01_land.cfg` has three particle entries and sequence 0 with
  `Looped=1` and starts of 54, 0 and 0 ms. `harbor_generic_xpl_01.cfg` has
  two references to dense particles, a planks emitter and a light. Its four
  starts are 0, 83, 273 and 83 ms, with `Looped=0`. A sequence flag alone
  does not tell us how long the host keeps the effect alive.
* Anno 117 has 14 `impact_*.cfg` files in the sampled library effects folders.
  Eight have models, three have decals and one has a light. The small explosive
  impact has two particles and a point light at local Y 0.117283. Sequence
  100690433 starts all three at zero and ends them at 2400, 2166 and 2400 ms.
  Neither a default flash colour nor a universal 120 ms scorch delay follows.
* The Anno 117 Torch projectile (31820) points to this impact for five surface
  entries and supplies sound 44509 separately under `OBJ_ProjectileImpact`.
  The Anno 117 `fire_burst_01.cfg` has a Type 3 element on track 4 with GUID
  41895. Its entry in `audio_generated.xml` names `evt_sfx_inc_fire_burst`,
  Wwise ID 393419743. The CFG supplies the cue and the audio asset names the event.
* In Anno 1800, `heavy_04.cfg` track 10 carries sound 214687 at 659 ms.
  A separate `IncidentSounds/ExplosionOneShots` entry in `assets.xml`
  references 203849, `wwe_sfx_aui_destroy_small`, Wwise ID 1910451933.
  The two examples serve different events. The viewer collects sequence
  GUIDs in `files/src/sequence.rs` and resolves them in `sound/src/library.rs`.
  Files traced these joins and Main checked the cited data. Playback and
  simultaneous voice limits were outside the archive check.

**Playback and export.** In `app/src/show.rs`, Explosion schedules an
explosion cue and Structural collapse schedules a ruin cue. Simulated contacts
can add knocks and landings. Volcanic eruption schedules launch and impact
cues for individual rocks. Files traced the live sound path and Main checked
the cue selection, tour volume and exporter. Tours force the volume to zero
in `desk/sounds.rs`. The separate `anno_film` encoder joins images into a
silent MP4. For audible playback, test with sounds enabled in the interactive
viewer. No speaker output or event coverage was measured here.

## Impact physics in the viewer

Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-02.
The optional shows combine authored motion with a rigid-body simulation.
These are choices made by the viewer. No game executable behavior is inferred.

| Behavior | Present in the viewer | Limit to keep visible |
|---|---|---|
| Launch | `leaving/blast.rs` directs pieces away from the centre or along a hit. `scene.rs` scales the throw by `1 / (1 + MASS × weight)`. `thrown.rs` reads separate source animations for each game. | Weight is a proxy. The function does not solve blast pressure. |
| Flight | `rigid_bodies.glsl` integrates vertical acceleration and orientation, then resolves contacts. Positions use model lengths. | The viewer value of 0.95 lengths per second squared cannot be replaced by metres per second squared without defining scale. |
| Air and spin | Free bodies turn and spin decays. `particles.vert` applies wind displacement that depends on particle age. | No general shape-dependent drag for planks or fluid simulation for hot gas was established. |
| Contact | The GPU checks neighbours and floor support. In `6dfb7f76`, a new rebound uses closing velocity at the contact, offset from the centre and inverse inertia. | Applies to free, unbonded ground impacts without competing contacts. The solver uses fitted boxes. |
| Settling | The controlled block fell 0.904 model lengths. Its first rebound rose from zero to 0.03572 lengths, or 3.95% of its drop. The next rebound was under a tenth of the first. | One body in each of three building tracks still moved over 0.001 lengths on its last step. Check these separately from a single block. |

**Where the chips start.** Shows recorded the solver's impact point, normal
and other body in `629fb6eb`. Drawing used this point for secondary debris in
`c32782ec`. In the two damage shows, Heavy 04 had contact data for 80 of 205
and 12 of 98 events. The theatre had 18 of 40 and 7 of 20. Of 363 events,
117 had a contact, including 62 ground contacts. The extra recording cost
was 471,040 to 1,069,056 bytes per test. For events without usable data,
Drawing found all 14,400 fallback matrices unchanged. Main read the four
contact counts from the installed-asset test log. The largest residual movement
in the final step was 0.003599 model lengths.

**Without a recording.** The CPU path in `2a4aa18e` gives falling pieces their
own rotation and landing arcs on a single support plane. It can replay a given
time without advancing through earlier frames. It does not solve collisions
between pieces. Checks ran 15 focused tests and 18 installed numeric cases.
Main compared two views per building before and after the changes, then ran
131 frames each of Explosion on the theatre and Structural collapse on Heavy 04.
In the latter shot, dust masks most of the debris around four seconds. The
captured frames establish playback and visibility, not which solver ran.
These were isolated models, with no islands loaded.

**Fracture geometry.** Drawing measured ten CPU runs covering Explosion and
Structural collapse on three Anno 1800 buildings and two Anno 117 buildings.
Of 2,646 edge-connected components, six were closed with nonzero volume.
Four crossed the proposed cut and none also had a single opaque material.
Main did not rerun this scratch survey. It tests only those five assets.
The shader masks the exterior of large fragments. An open wall can look hollow.
Small chips already have faces on all sides. Automatic caps on arbitrary open
geometry remain unresolved. [SideFX material fracture](https://www.sidefx.com/docs/houdini/nodes/sop/rbdmaterialfracture.html)
and [debris dust](https://www.sidefx.com/docs/houdini/shelf/spyro_debrisdust)
provide useful design references for separating material fracture from secondary dust.

## Starting and replaying shows

Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-02.

**S18 superseded in the Rust viewer.** The former waiting cue moved the building,
camera, dust and lamps before the first impact. The signal started after 0.10 s,
peaked at 0.50 s and faded by 2.60 s or earlier if the action started. A second
problem carried the previous hit into the next shot when a show was interrupted.

Shows removed the cue in `ea34bb67`. After a successful show change,
`rust/app/src/picture/plays.rs` removes the previous pan offset, clears the
rotation offset and resets both impact handlers. The user’s own pan stays in place.
The shot can still travel. The earthquake and collision events still drive motion.

Shows ran `the_approach_is_steady_even_after_an_interrupted_earthquake` on
Anno 1800 `heavy_04` and Anno 117 `food_bakery`. Checks reviewed the patch and
the two logs. Both controls had the same results in the first 60 simulation steps.

| Action | Frames with a camera impulse before | After |
|---|---:|---:|
| Start Explosion with the film camera | 23 | 0 |
| Restart an interrupted Earthquake with the film camera | 53 | 0 |
| Switch from Earthquake to Explosion with the film camera | 53 | 0 |
| Earthquake in progress, film camera off, Dust and weight on | 59 | 59 |
| Earthquake in progress, film camera off, Dust and weight off | 0 | 0 |

The test measures camera impulses and piece translations in `Scene::step`. It
does not measure the speed of the opening camera move or compare rendered pixels.

## Every show gives a sign soon after the click (S18, 2026-12-29)

Historical behavior. See [Starting and replaying shows](#starting-and-replaying-shows)
for the current approach.

With the film camera on, a show that takes the object apart waits until the camera stands right, and the FIRST show on an object waits for the whole calm round ("Show 360 first").
So for seconds nothing happened at the building, and a new user thought the click was lost. Now, while a show waits, the building gives a sign: it trembles once (the top the
furthest), the picture and the sound tremble with it, its lamps flicker (take-apart shows only), and dust comes out of the walls all around. Then it is calm again. The round, the second at which a
show begins and the second of its first break are as before. **All of it, with every number, is ours; no game does this** (`effects/src/first_sign.rs`; the dust: `Falls::Trembles` in `dust.rs`).

Seconds after the click, from `--check --ways` (60 pictures a second) on theatre_01 (Anno 117), heavy_06 and residence_tier05_01 (Anno 1800):

| Show | First sign | It begins | The first piece moves |
|---|---|---|---|
| The first show on an object, with the round | 0.83 | 32.5 / 14.0 / 14.0 | at once then |
| All others that put it together (14) | none, needs none | 0.03 | 0.07 |
| Blown up | 0.33 | 1.68 / 1.43 / 1.43 | 2.20 / 1.93 / 1.78 |
| Blown up in slow motion | 0.33 | 1.70 / 1.47 / 1.57 | 2.22 / 1.97 / 1.92 |
| Shaken down by an earthquake | 0.33 | 1.70 / 1.43 / 1.43 | 2.82 / 2.42 / 2.08 |
| Lifted and slammed by gravity | 0.33 | 1.68 / 1.43 / 1.43 | 2.10 / 1.85 / 1.72 |
| Collapsing into a heap | 0.33 | 1.68 / 1.43 / 1.43 | 2.42 / 2.17 / 1.95 |
| Felled like a tree | 0.33 | 1.68 / 1.43 / 1.43 | 2.40 / 2.15 / 1.92 |
| Torn away by a storm | 0.33 | 1.68 / 1.43 / 1.43 | 3.03 / 2.62 / 1.93 |
| Carried off by a whirlwind | 0.33 | 1.68 / 1.43 / 1.43 | 2.70 / 2.45 / 2.08 |
| Losing its weight, then crashing down | 0.33 | 1.70 / 1.43 / 1.43 | 2.48 / 2.22 / 1.95 |
| Into a black hole | 0.33 | 1.70 / 1.43 / 1.43 | 2.50 / 2.23 / 1.95 |
| Swallowed by the ground | 0.33 | 1.68 / 1.00 / 0.83 | 2.50 / 1.72 / 1.67 |
| Lifted off piece by piece | 0.33 | 1.68 / 1.43 / 1.43 | 2.42 / 2.18 / 1.95 |
| Bullet time: once around it, flown through | 0.33 | 1.68 / 1.43 / 1.43 | 2.20 / 1.93 / 1.78 |
| Bullet time: under fire | 0.33 | 1.57 / 1.43 / 1.43 | 2.32 / 2.17 / 1.93 |
| Shelled from far away | 0.33 | 1.83 / 1.83 / 3.08 | 18.17 / 17.98 / 14.10 |
| Bombed from an airship | 0.33 | - / 1.77 / 1.95 | - / 17.08 / 12.33 |
| Under an erupting volcano | 0.33 | 1.23 / - / - | 16.15 / - / - |

- The row "first show" was measured with "From the middle outwards"; a take-apart show that comes first waits for the same round. Camera rides move the camera only and have no sign.
- With the film camera off a show begins at once, and there is no sign (read in the code, `Show::waits_for`; not measured).
- 118 rows compared with the program before: second of the begin, second of the first piece and length are the same in all.
- "First sign" is a number: the building trembles so hard. What the eye gets, in 4K stills of the first show on each of the three: at 1.0 s the dust only just begins, at 1.5 s it is plain.
- Not done: people do not look up at the sign. On the water there is no dust, only the tremble. Shells and airship: what one sees between sign and first hit is the flight, as before.

## The woodcutter at work (S19, 2026-12-29: what the files carry, and the walks of both games)

The user: "lumberjack hut and other assest doesnt have real gameplay feedbacks. when trees growing and feedbacks cut trees etc.." Two kinds of people belong to such a hut. Those of its own
file (`.fc`) work in its yard. Those who go out to the trees are no part of the building: the game sends them (`FeedbackSessionDescription/WoodcutterConfig/WoodcutterBuildings`: building, class; class: `UnitAssets`).

| | Anno 1800 | Anno 117 |
|---|---|---|
| The hut | 1010266 `production/agriculture_05` | 2878 `roman/.../forest/wood/forest_wood` (celtic 5976, egyptian 152270) |
| In its yard (its `.fc`) | people who walk (2000), run (2100), chop (3000, 3006), work (3002, 3003, 3004), sit and talk | saw (251738113, 251738114), chop (251735041), walk (100694785) |
| Do we play them | yes | yes |
| Who goes out | class 142769, one look: `special/lumberjack/lumberjack.cfg` (South America 142770: `colony_01_lumberjack.cfg`) | class 93866, four looks: `worker_lean_m_01` and `_02` (60 each), `resident_tier01_muscular_m_01` and `_lean_f_01` (100 each); celtic 93897, egyptian 185832 |
| How many | `MaxWorkerAmount` 3, and 9 more while trees are too few (`AdditionalWorkerForForestation`) | NOT read |
| Walks | 2000 | 100694785 |
| Fells | 3000 (`muscular_work_03` with the axe of its own, `work_03_axe`); 3006 with the second axe only in the file of dlc06 | event `CitylifeWoodcutterCut`: action Work, tag Axe, 251735041 (`work_hack_stone`, shows the axe by condition 16384, chips of wood from 1.1 s on) |
| Plants | nobody is seen for it: he goes home as soon as the tree falls, and the new one stands there 5 s later (job 149) | event `CitylifeWoodcutterPlant`: `LegacyWork` 2, else he stands |
| Carries wood back | nothing: his file has no load and no sequence for one (carrying is only in the file of dlc06: planks) | nothing: he goes home with the same walk, event 24 (job 150; the way back 0x143d40ba0 was not read again) |
| Do we play them | yes, since 2026-12-29 (work area on) | yes, since 2026-12-29 (work area on) |
| How long he is out | way = walk's speed 0.6 of his `.cfg` * `UnitScaleFactor` 0.5 = 0.3 tiles a second (0x140c06510); he sets off so that he is there 5000 ms before the tree falls (0x14188786e), works until it falls (0x1418873f6) and goes home at once | a rule of its own (job 150, `confirmed 2026-12-29`): walk's speed 0.3 * scale 1 = 0.3 tiles a second; he sets off so that he is there 15000 ms before the tree falls (0x143d40979), works until it falls (0x143d403fd) and goes home at once |

- So what is missing is one thing in both games: the people who go out. The way there is built already for the carts of a chain (`Actor::going`, `Timeline::of_steps`, `parts::walkers`), and the trees
  of the work area stand (`app/src/areas.rs`).
- The numbers of the sequences are read from the shipped `.cfg`, `.fc` and `assets.xml` of today. Which of them the game takes in which state is answered for Anno 1800 (job 149, confirmed 2026-12-29 in today's exe at 0x14f7bdca6: kind 1, a tree that is cut, plays
  place 55 = 3000; 0 plays 56 = 3001; 2 plays 57 = 3002). In Anno 117 they are events, by their place in datasets.xml: 24 `CitylifeWalkWorker` on the way (0x143d40902) and 49 `CitylifeWoodcutterCut`
  at a tree that is cut (0x143d40b70). `confirmed 2026-12-29` in today's exe; each of the models that go out has one sequence of either: 100694785 and 251735041.
- How our program uses it: `files/src/woodcutters.rs` reads the events and the 15000 at run time, found again by their instruction bytes (the patterns stand there); `app/src/woodcutters.rs` makes the walk:
  `sets off = falls - waits - way / speed`, `arrives = falls - waits`, `leaves = falls`, all in ms.
- **Who gathers (S28, 2026-12-30):** where a building cuts no tree he goes to it all the same, works there and goes home, and the tree stays (`woodcutters::Does::Gathers`): in Anno 1800
  by the switches `CutTree` 0 and `ShowCollectFeedback` 1 of the building, in Anno 117 by the events 39 on the way and 48 at the tree.
- LEFT OUT in Anno 117: who taps resin (31752, 31761; events 184 and 183): `GlobalBalancing` gives these two events no sequence, so the game's files do not say what he plays. **[Job 254, confirmed 2026-12-31 for the data fact; add: the game spawns a worker actor and handler timers (class 93866/93897, 6 unit cfgs, T=38,333 ms, 15,000 ms at tree, walk 184/work 183 default 1000 absent in cfgs); what the actor visibly draws when sequence 1000 is absent is UNKNOWN (vt13); see `docs/shared/fixes/animation-and-feedback.md` Job 254.]** **[Job 263, 2026-12-31: no clip is selected or started for sequence 1000 (readable apply 0x143d64e00/0x1424ce3e0/0x1424cf340); actor vt13 wrapper 0x1510cb630 and work 183 0x151093d70 protected/UNKNOWN; visible pose not observed; see animation-and-feedback.md Job 263.]**
- **Switched on 2026-12-29** (`areas::opened`: the work area in the window, `--area`): 19 buildings of Anno 1800 and 9 of Anno 117 have people who go out
  (`files/src/woodcutters.rs`). `woodcutters::felled` takes from drawing's `Round`s which tree falls when; `woodcutters::of` makes the walk of each man;
  `Opening::goes` brings them into the picture of a single object, as `scene_with` does for a scene. Trees and people run by the same clock.
- For a tree that is too young when a worker would arrive nobody is seen: Anno 1800 sends nobody there (0x140d61500).
- Anno 117 counts a worker free as soon as the tree falls. With us he is seen going home first, and somebody else goes meanwhile.
- **OURS:** they go straight, only round their own hut and through the trees; 0.3 s to appear and to be gone; they come out where the carts begin (`transporter_spawn` in the `.ifo`).
- **Not there, by name:** in Anno 117 nobody is seen who was already on the way home when the building is opened; who taps resin. **[Job 254, confirmed 2026-12-31 for viewer (`woodcutters.rs` L217 Err; app logs NOT DRAWN); game itself spawns a worker actor (actor spawn `0x143d419b0`, walk/waits/works by 0x143d4… timers), visible clip UNKNOWN (vt13); see Job 254.]** **[Job 263, 2026-12-31: viewer still NOT DRAWN; files name no clip, readable apply starts no run node for 1000; actor visible pose not observed/UNKNOWN; see Job 263.]**

- **In a scene, too (S26, 2026-12-30):** in a production chain and in the build mode each hut has its trees and its people, with View > "Work area and
  trees" on, as a hut alone (`areas::in_scene`), on the
  tiles of its work area on which no other building and no field stands. OURS: a tile that two huts reach has a tree of the nearer one.
  They go straight, also through a neighbour. No tree stands on
  a tile where a cart drives (OURS: its middle is 0.75 from there, along x or z, or more; the tree itself stands a little off that middle).
- **Seen (2026-12-29):** `reports/screenshots/shows/woodcutters.png`, a hut of each game 0.3 s before the fall, 1 s and 5 s after it: the man strikes at the trunk, it goes over, he walks away; Anno 117 leaves the stump. To aim at one: the log names the first six falls with their second and place; an object opens some seconds into that clock (`Figure::opens_at`), so `--second` is the second of the fall less the one that the line `view_1` says at `--second 0`; the place in `--views` is `yaw,pitch,3m,-x,0.4,zt`.

## Who else goes out of a building with a work area (S28, 2026-12-30)

**The hunters of Anno 1800.** With the work area on, animals go about round a hunting cabin, a hunter comes out, looks for one, goes up to it, shoots, goes to it, it is gone, and he carries it home.
The numbers are read at run time by `files/src/hunters.rs`; the walks are made of them by `app/src/hunt.rs`. What the exe does (job 209, read again 2026-12-30), and what each place is for in ours:

| Place | What the game does there | With us |
|---|---|---|
| 0x140bf53f0 | keeps `HunterPerBuilding` pairs of an animal and a hunter for each building of the list `HunterConfig/HunterFeedbackData` | so many pairs |
| 0x140ef9f40 | half side of the square in which both go about = whole part of `InfluenceRadius`, at most the number there | the same |
| 0x140bf4924 | a new animal is at least so far from the building | the same |
| 0x14f7b8bd0 | the animal stands for `least + (most - least) * chance` seconds, then goes to a point by chance | the same |
| 0x141875170, 0x141874ade | the hunter goes from point to point and rests at each, by the same formula with numbers of its own | the same |
| 0x141875409 | after so long without success he goes to where the animal is | the same |
| 0x141874990 | near enough (square of the distance under a number): it stays where it is, he goes to it with another walk | the same |
| 0x141874b64, 0x141874c77 | nearer still he turns to it and shoots, if nothing stands between them; else he goes on to 1 tile | he always shoots |
| 0x141874e55 | the animal falls so long before the end of the shot | the same |
| 0x140c052a2, 0x14186d46b | it vanishes when he is there; he goes home with a walk of its own | the same |

- The patterns that find each place again after an update of the game stand beside its number in `files/src/hunters.rs`; one that is not found is NOT FOUND, and nobody hunts.
- **OURS:** they go straight and only round their own building; he comes from the gate and goes back to it; the next pair comes as soon as he is gone; after 30 minutes it begins again; they are at it
  already when the building is opened.
- **LEFT OUT:** whether something stands between him and the animal; which of three places for a new animal the game takes (by a number of the ground whose meaning is not known); the time of the change
  from one sequence to the next, which the game adds to the shot.
- **Anno 117** has no list of hunters.

**What the games' files do not say** (each has a work area and nobody is seen): the resin tappers of Anno 117, 31752 and 31761; **[Job 254, refined 2026-12-31 (files/viewer fact confirmed; not whole-line WRONG): the game spawns a worker actor and handler timers for 31752/31761 (WoodcutterConfig→class 93866/93897→6 unit cfgs; queue scan `0x143d5fc00` creates INTERNAL_Woodcutter handler, actor spawn `0x143d419b0`, walks/waits/works by 0x143d4… timers); what he visibly draws when sequence 1000 is absent (events 184/183 default) is UNKNOWN (vt13), viewer draws nobody; see Job 254.]** **[Job 263, 2026-12-31: refined — no sequence 1000 in 6 worker cfgs; readable apply 0x143d64e00 starts no run node/clip for 1000; work 183 and actor vt13 wrapper protected/UNKNOWN; bucket clips 251733761/762/201402113 not reached by 183/184; see Job 263.]** in Anno 1800 the buildings whose switches are both 0, and 100806, 100807, 24860,
2396 and 24657, for which the game names nobody. The tree planters 132933 and 133010 have no trees as long as no ground is chosen.

## A production chain as a scene and a show (S17, 2026-12-29: findings and plan; steps 1 to 4 built)

**What one will see.** One chooses a chain. Its buildings stand on the ground, each whole with its fields, as many of each as feed the next. The first ones work, a cart is loaded, drives to the next
building and is unloaded, and the camera rides with it, from good to good, to the last building.

**What the games say** (settings files of both games, and the exes, read 2026-12-29):

| Question | Anno 1800 | Anno 117 | Read by our program |
|---|---|---|---|
| Who stands in it, how many | `Chains::whole`: `Stage.many`, `Handed.needs`, all at 100 % | the same | yes (`files/src/whole_chain.rs`) |
| Which cart a building has | `LogisticNode/TransporterAsset`, default 1010104 "FactoryTransporter"; a warehouse has 1010105 | the same two numbers | yes (`files/src/carts.rs`) |
| How many carts | `LogisticNode/TransporterCountMax`, default 1 (0 for the oil refinery: it goes by rail) | default 1 | yes; the scene sends one for each maker |
| Its load, speed, waiting | `Transporter7`, defaults: `TransporterCapacity` 10, `TransporterSpeed` 0.7, `LoadingTime` 20, `UnloadingTime` 20 | capacity 10, speed 0.7; no loading time in its reader `0x14bae30a0` | yes |
| How it looks | `Transporter7/FeedbackType`, then the region's `FeedbackSessionDescription/LogisticConfig/TransporterClasses` (2001096: moderate), then the class's `UnitAssets` (with `RelativeProbability`), then `CfgPath` | the same way (2001096: Roman) | yes |
| So a factory's cart is | 140890: `economy_market_horse_carriage_01.cfg` | 2001289: `economy_market_cart_02.cfg` or `roman_oxen_cart_front_01.cfg`, 50 to 50 | yes |
| And a warehouse's | 2001289: `economy_market_cart_02.cfg` | 140890: `economy_market_cart_02.cfg` (no number of its own: 100, the default) and the ox cart (30) | read, not used: the chain has no warehouse |

- The names of the two classes in Anno 1800 are the wrong way round ("Logistic Transporters Warehouse" is the factory's): the numbers count, not the names. Colonies have descriptions of their own.
- **A cart from one building straight to the next is the games' own way.** `TryStartDelivery` (1800 `0x140d4c5d0`, called from the tick of a factory at `0x140d49b45`; found again by its own name as a
  text) goes first through the consumers that are assigned to the building (list at `Factory7+0xD0`, 48 bytes each: who, and at `+0x1C` how much they still get), and starts a cart to one that has a
  connection; what is sent goes off `+0x1C`. Only then it tries the warehouse (`0x140d4d730`). Anno 117 has the same two texts ("TryStartDelivery to consumer" used in `0x143764f80`, `TryStartDelivery`
  in `0x143719e00`); its order was NOT read. We use none of these addresses: they say that the scene is no invention.
- The older line that goods only go into a building's own store and are then booked (job 108 c) is right, but it left out this first branch.
- The carts' .cfg files have the sequences 1000 (stands), 2000 (goes), and 6000 and 6001; goods lie on them behind conditions (`goods`, the values 32, 64, 128, 160, 192). Which one means
  loaded: jobs 126 and 130, below at step 3.

**What is ours and says so in the program.** Where the buildings stand to each other (no file has such a place), the road between them, that a chain stands alone on flat ground, the time in which the show
shows what takes minutes in the game, and the camera. Numbers like 1.5 of a building: one last building and the next whole number of the others; the card says the exact share.

**Steps, each with something to see:**

1. **It stands.** (Done, 2026-12-29: `--model <game> x.cfg --chain <number>`; since step 2b the first good stands at the left and the last building at the right, a street of one tile between all, the game's grid under the whole scene. All 244 chains, 115 of Anno 1800 and 129 of Anno 117, find room and none stands in another. Fields: the game's own
   arrangement where it ships one, else in Anno 1800 as many as `ModuleLimit` allows, laid behind the farm by us. Not drawn and said so: railway, canal, obsidian, oil and gas pumps, and in Anno 117
   fences and fields with a drawn border. Open, `files`: everything that is mounted on or under a building or a field without a joint (the quay of the coast, fences) lies in the middle of any scene: `parts.rs`, `Walk::start` takes `mount.place` without
   `around.place`.) `rust/app/src/chain_scene.rs` (new, `shows`): takes `Chains::whole` and lays out the buildings by stages, those who deliver behind those who take, by the size of their boxes with room for a
   road. Each building with its fields. Seen with `--chain <number>` in a picture. Test for both games: nothing stands in something else, the count is that of `Stage.many`.
   Later (main, 2026-12-29): the grid ends a few tiles round the scene with the fade of the game (`picture.rs` `under_all`: `PAST` is too far); the first view comes from the side on which
   the tallest building stands behind the others.
   **Free land (S35, 2026-12-30; user: "anything related to radius it cannot overlap").** 28 assets of Anno 1800 work at full pace only when a share of the circle around them is free
   (`FreeAreaProductivity`: `InfluenceRadius`, `NeededAreaPercent`; the reader 0x1422474a0 and the end of the count read again on 2026-12-30: `0x140d5de48` share = sum of the free tiles * 100 / all
   tiles, `0x140d5df04` at or above the needed share the pace is 1, else `0x140d5df31` pace = least + (1 - least) * share / needed). `app/src/chain_land.rs` counts it with the rule that the trees use
   (`files/src/work_area.rs`), and `chain_scene.rs` `laid` sets the buildings: no two circles have a tile in common, and the others stand as near as the needed share allows (in steps of one
   tile; at the most the whole circle is kept free). Ours is that a cart's way goes round such land where it can (a tile of it counts as 3 more), and that a tile with a cart's way counts as
   taken: the game asks the kind of ground painted on the tile (`0x140d5d31a`, a byte for each tile, 64 bytes for each kind, bit 2 of +0x34); which street has that bit is NOT read.
   Measured over all 115 chains, 70 buildings with such land: before, 58 had less than they need (the worst 22 % of it), 24 had tiles in common with another one (2,832, each counted for both);
   now none and none. All 108 rides go through all steps as before. The card and the log say the share. Anno 117: NOT COUNTED, how it counts what stands beside each other is job 230 (d).
   **No building stands in its neighbour (S35, second part, 2026-12-30; the user's picture of the oyster chain of Anno 117).** The build grounds (`BuildBlocker` of the .ifo) never overlapped, but the
   models reach past them: by the box of the meshes in the same .ifo (`MeshBoundingBox`) 60 pairs of Anno 117 stood in each other (up to 4.5 tiles: quays and stilts of coast buildings) and 393 of
   Anno 1800 (fields by 0.1 to 0.8, a few buildings by 1.6). OURS: `chain_scene.rs` `Ground::holding` keeps as many whole tiles more free as that box needs, half a tile may stand over the street, and
   carts go round it too. Now 0 and 0 pairs over all chains (`no_building_is_drawn_in_another`). Fields of one farm still stand edge to edge: they count as one.
   Who asks for coast or water (`TerrainType`, `TerrainType2`), 15 in Anno 1800: Calamari Fishery 7919, Fish Oil Factory 101262, Lobster Fishery 118729, Oil Store 100784, 101330 and 119034, Pearl Farm
   1010339, Salt Works 114440, Saltpetre Works 1010310, Sand Mine 1010560, Seal Hunting Docks 112674, Small Oil Harbour 100783, 101329 and 119031, Whaling Station 112666; 9 in Anno 117: Gold Washer
   152204, Oyster Bed 8586, Salt Ponds 2957, Saltwort Picker 2796, Sand Refinery 2958 and 10929, Scomber's Shack 2956, Shell Gatherer 8431, Snailery 8580. No shore and no sea is drawn (user: not now).
2. **It is alive.** (Done with it: workers walk and smoke rises; looked at in one chain of Anno 1800, in Anno 117 only counted that the picture changes within a second.) All work, as each already does in its own model.
3. **The good goes.** (Done, 2026-12-29: `chain_carts.rs`, `chain_ways.rs`.) One cart for each hand-over: loaded where it is made, along the road, unloaded, back empty. Its file, load and speed by the way in the table.
   What it stands on (jobs 126 to 133, read again in both exes by `checks`, 226df01, 2026-12-29; the addresses are there):
   - Which sequence. Anno 1800: empty stands 1000, goes 2000; loaded (the sum of all amounts is above 0) stands 6000, goes 6001; a model without 6000 or 6001 plays 1000 or 2000. Anno 117: the events
     `CitylifeLogisticIdleEmpty`, `WalkEmpty`, `IdleFull`, `WalkFull`, whose numbers are in the table of job 130. What lies on the cart comes from the conditions of the sequence.
   - way in a second [tiles] = `TransporterSpeed` (0.25 if missing) * factor. Anno 1800: factor = `SpeedFactor` of the road, on mixed roads steps / sum(1 / SpeedFactor). Anno 117: the factor is UNKNOWN; not
     that of the road by analogy. **[Job 269, 2026-12-31: refined: 1800 avgSF harmonic mean (`holder+0xb8`) multiplies visual speed `outSpeed×avgSF`; D computed once at connection creation (`trunc((2+C)/v*1000)+1000`) and not recomputed on detour; 117 speed = TransporterSpeed 0.7 × F 1.0 (handler+0xa8, inferred), handler+0xb8 is arrival time; see animation-and-feedback.md Job 269.]**
   - It starts at `transporter_spawn` of the .ifo of its own building, turned with it, x and z only. Where it stops at the other building is UNKNOWN in both games (the last point of its path).
   - Consumers get goods before the warehouse (Anno 1800; in Anno 117 answered so, not read again).
   - Not read again: the 14 cart files of Anno 117, the carts of the colonies, the electric ones.
   What is built, all chains of both games run by the tests: every delivery finds a way that crosses nothing built (538 in Anno 1800, 400 in Anno 117). 505 of 517 makers of Anno 1800 send a cart; the other 12 send none in the game either. Anno 117: all 384 (which of the two carts comes is thrown anew in each run, as their weights say; the ox cart pulls a wagon). 22 and 11 stops have no room and lie within 2 tiles of another.
   - Ours: the way along the streets (the shortest with few corners, on the right-hand lane; since S32 as far from the middle as the game drives, 0.25 of a tile, read from its exe), one cart for each maker, that no two begin at the same moment, and that a cart of Anno 117 stands 4 s to
     be loaded and 4 s to be unloaded (its files have no such time). Where it is unloaded is ours too, until jobs 144 and 145 are answered: beside the building that takes the good, at the side of the
     street, as near to its gate as there is room; each cart has a place of its own there, as at first two stood in one another at the biscuit factory.
   - Time on the way, as in the games: `seconds = (whole((C + 2) / TransporterSpeed * 1000) + 1000) / 1000`; `C` = tiles of road / the factor of that road; the way back takes as long. Read again on
     2026-12-29: Anno 1800 0x140d4e9af..0x140d4e9ed (a factory makes its connection to who takes the good), Anno 117 0x14d2adfe0 with the 2 tiles handed over at 0x14371c054
     (`files/src/way_times.rs` reads the 2, the 1000 and the 1000 there, by their instructions). The factor is that of a road that says none (1 in both games, properties.xml), for no road lies here.
     So 20 tiles take 32.4 s, 0.62 tiles in a second and not 0.7. `C`, Anno 1800, read 2026-12-30: the search for the way adds the cost of each tile that it enters (0x140c85778, the +0x28 of the
     kind of street) and nothing for the first one; that cost is whole(12 / `SpeedFactor`) (0x140c683ef: * 12, 0x140c683f7: cut to a whole number), 12 for a street of factor 1. So C = the steps from
     tile to tile, as `chain_carts.rs` `round` counts. Anno 117 makes 64ths of a tile; whether its first tile counts is INFERRED from Anno 1800's rule, not read.
   - **Feet and wheels (S33, last part, 2026-12-31).** Anno 1800, `app/src/figure/paced.rs`: 0x141885310 gives the walking clip the speed over the ground only while less than 2000 ms of the way
     are gone or left (0x14188531f loads the 2000, `files/src/cart_traffic.rs` `way_ends` reads it there); factor = speed / (`SEQUENCE.Speed` * `UnitScaleFactor`) when it is 1 or more (0x1408f98d4),
     else 1; in the middle of the way the clip plays as its .cfg says (0x141885396). So in the game itself hooves slide a little in the middle of a long way: kept so. Measured: 505 carts of all
     chains, at the ends 1.04 to 2.47 times as fast. Who goes as fast as the .cfg says (woodcutters, field hands) stays at 1. Anno 117: the clip never follows the speed (0x1424ceffc), as ours.
     NOT built: a cart that another one slows or hurries by more than a fifth follows its speed in the middle too; the share of a slower sequence below the factor 1 (0x1408f9914). **[Job 269, 2026-12-31: confirmed 117 clip never follows ground speed (Job 231C); see animation-and-feedback.md Job 269.]**
   - **Fields without tails and notches (S35, third part, 2026-12-31).** The shapes are the game's: Anno 117 ships up to 102 arrangements of a farm, in the three cities of its benchmark, each drawn
     around what stood there. Which one was ours and wrong: `Farm::of` takes the first with the most modules, and in the chains of Anno 117 every farm has one drawn field, so always the first of the file. Now
     `app/src/chain_scene/arranged.rs`: as large as the limit of the asset says, then the shortest outline together with the farm (OURS). Outline against a square (1.00): wheat 2.45 to 1.23, oats 1.84 to 1.12,
     flax 2.44 to 1.61, reed 1.74 to 1.23, hemp 1.30 to 1.01. Five are no smoother, because the smoother ones ship only in another size: olives 1.32 to 1.42, grapes 1.43 to 1.70, celtic wheat
     1.47 to 1.59 and flax 1.82 to 2.15; herbs ship once (2.00). A farm opened alone still takes the first (`fields.rs`, `desk/farms.rs`). Tests: `how_ragged_the_fields_are`, `the_field_without_notches_and_gaps_is_taken`.
   - **Posts below the ground (2026-12-31).** The games' own models, for slopes: the porridge kitchen's `MeshBoundingBox` goes from 0.89 below its ground to 0.88 above it (food_porridge.ifo). So do 181 of 202
     buildings of the chains of Anno 1800 (91 by more than half a tile) and 195 of 204 of Anno 117 (136); test `what_reaches_below_the_ground`. Nothing is changed. A ground at height 0 that one cannot see
     through hides them from above; the grid does not.
   - **Only on streets (S36, first part, 2026-12-30; user: "that cart guy needs to carry on the road not on the empty space like a game").** Anno 1800 enters no tile whose kind of street has not bit 0
     at +0x34 (`IsLogicRoad`; 0x140c8570a `test byte [rax+34h],1`, read 2026-12-30; found again by the four sides at 0x1452a4708 that the same loop reads). `chain_ways.rs` now lays the tiles of
     each way as street, and a tile without one costs a cart 1 more (OURS), so that carts share theirs: `Laid::roads`, 8,319 tiles in the 115 chains of Anno 1800, 5,066 in the 128 of Anno 117.
     Measured each half second of every cart's round: Anno 1800 0 of 1,874,238 places beside a street or its building's tiles; Anno 117 no cart either, but the wagon behind an ox or a
     donkey swings out where the animal turns on the spot, by 0.55 of a tile at the most (14 draws of all carts, as each run draws them anew: 115 to 325 places of about 80,000; the test allows 0.6).
     OPEN: the streets are NOT DRAWN (the pieces are job F64), nor laid by the tool's rule (W37, not on main); no warehouse; trains and rails (refinery 101331, transporter 120025); Anno 117's own
     rule of what is a street for a cart (job 228B) is not read again.
   - Size: Anno 1800 draws all who go about between the buildings at `UnitScaleFactor` (0.5) of their models: the instruction at 0x140c0546d takes it when the drawn object is made, 0x140ee29eb
     makes the way to what a cart pulls shorter with it (both read 2026-12-29; `files/src/street_units.rs`). The people of a building have the same 0.5 in its `.fc`. Anno 117 has no such word: size 1.
   - Seen in 4K: horses and oxen go in front, wheels on the ground, carts loaded on the way out and empty on the way back, in both games.
   - NOT done: carts do not see each other, so one that drives can go through one that stands or crosses; no sound of the carts was looked at.
4. **The show "From the first to the last".** (Done, 2026-12-29: Show menu, Camera, *With the carts, from the first to the last*.) `effects/src/chain_ride.rs` (where the camera is),
   `app/src/chain_tour.rs` (which carts), `film_camera.rs` (`tours`, `lives`). All of it is ours. The camera looks at the building of the first good, goes behind its cart 3.3 tiles back and 1.6 high, rises at
   the building that takes the good, looks at it for 5 s, and goes on with the cart that leaves there, to the last building; then home to the user's view. It takes the way with the most steps, and of those the shortest.
   - The carts on that way set off for each other: each 5 s after the one before has come. All others begin spread over their round. So when the ride begins, the clock of what lives in the picture goes to second 10,
     and all carts and people leap once. Without this one waited 47 s at a building in the middle case, and 195 at the worst.
   - It goes by the clock of the carts, so it stands still with them, and is slower or faster with View > Speed.
   - Measured over all chains (108 of Anno 1800 and 128 of Anno 117 that have carts): each ride has as many steps as its chain; 23 to 193 s, 57 and 48 s in the middle; the camera's cart is where the drawn one is (0.05 tiles).
   - Found on the way: carts drove with an empty bed, for the whole way in Anno 1800 and for its first 15 s in Anno 117. What waits for a state (`Gate`) of somebody who plays several sequences has a clock that
     knows which one is on, and wants the time since the first; `figure.rs` gave it the time since the one that plays now. Mended in `Member::of_gates`, for everybody in both games who has such parts.
   - Known: a cart that comes to a building where another one stands can go through it, as carts do not see each other (the games' neither).

**Needed from others:**

- `files`: the reader for the table above. Done and used (cb82132, `files/src/carts.rs`, 2026-12-29): `chains.carts.of(building, region, To::Consumer, has_power)` and `chains.regions(chain)`; what a
  vehicle pulls is in `trailers.rs`. With power many buildings of Anno 1800 send a car or a scooter, which loads in 2 s. None for the oil refineries (by rail).
- `drawing`: `fields::opened` gives a model; the scene needs the list of what stands there (`Farm::of(...).stands` is enough), so that several farms go into one scene, turned and moved. And a word on
  the price: a chain can be 20 buildings with 100 fields; is the same field drawn many times cheap in `Shelf::scene`?
- `window`: a way in: a line "Show the whole chain" on the chain graph of the icon bar, and the name of what the camera looks at.

**Not decoded, to be asked of DeepSeek when step 3 begins** (each game in its own exe; waiting file: `chain_scene.rs`):

1. Which condition or sequence of a cart means loaded, and if the good chooses what lies on it. *Seen:* full carts there, empty ones back.
2. The unit of `TransporterSpeed` and what a road's kind does to it. *Seen:* the cart's speed, its wheels and legs not sliding. (Answered, jobs 143 and 144 with the marks of `checks`: step 3, time on the way.)
3. Who assigns consumers to a building (`AddConsumerAssignment`, 1800 `0x140d52f00`): by what distance, and how it shares out. *Seen:* which of two mills a farm delivers to.
4. Where a cart starts and stops at a building. *Seen:* it comes to the gate and not to the wall. (Answered, jobs 144 and 145: on the tile beside the wall that costs least to reach. Ours stand on such a tile, each on its own.)

**Order:** step 1 needs only `Farm`'s list and can begin at once, without waiting for DeepSeek; 2 comes with it; 3 waits for `files`; 4 for 3.

### How the carts keep apart on their streets (S32, 2026-12-30)

`files/src/cart_traffic.rs` reads every number at run time from the exe of the game (the instruction bytes stand beside each); `app/src/chain_traffic.rs`
lets all carts of a chain drive together by it. Job 219 with the marks of `checks`, each place read again the same day.

- **Beside the middle, both games:** a quarter of the grid's step to the right of the way driven, 0.25 tiles on a street (Anno 1800 `0x141beadd6`,
  Anno 117 `0x1404d750b`). Before, 0.35 were ours. Two that meet are half a tile apart.
- **Behind one another, Anno 1800** (`0x140c081a0`, ten times a second for each cart; `P` a place, `F` the way it looks, `R0 = 0.2`, `R1 = 0.45` tiles,
  `0x140ee1959`; `0x140c08c00`): nothing from `2 R1` on, and nothing of one that comes straight towards it (more than 0.985 ahead and turned by more than 0.8 of a
  half circle). One is ahead when `|Q - (P + R0 F)| < R1`, it lies before `P` and less than `R0` beside its line: share `u = max(0, (|Q - (P + R0 F)| - R0) / (R1 - R0))`.
  One that comes from behind, by the same rule seen from it: share `1.5 (1 - u) + u`. Ahead goes before behind; where both hold it counts only if
  `F.z d.x - F.x d.z > 0`, `d` the way to the other. Of several the one farthest from 1. Two nearer than 0.001 (squared: `0x140c08fc1`) say nothing. The cart's own share goes there by 0.1 a step, by 0.2 towards 0 and 1.5.
- **One step of 100 ms** (`0x14188e9a0`), counted in ms of its own way: `t = left + 100`, `need = rest / t`, `s = max(1 - clamp(t / 5000), clamp(2 (gone / whole - 0.5)))`. With
  `t < 5000`, `need > 1.8` or `need < 0.6`: `p = max(q, s)`, `q = clamp((need - 1.8) / 0.2)` for `need > 1`, else `1 - clamp((need - 0.5) / 0.1)`. Else `p = 0` when the share
  is more than 0.3 away from 1, else `p = 0.5` and the share is taken `1.2 (1 - s) + s` times. `step = min(trunc(100 ((1 - p) share + p need)), rest)`.
  So a cart that waited hurries and comes in time: our rounds and the film camera's way keep their length.
- **Anno 117:** no cart knows of another in the code that can be read (below `0x1478ed000`); nothing slows down there. That was not searched again.
- **OURS:** the carts drive together for 30 minutes and to the end of a round, then each begins again; one that is loaded or unloaded is in nobody's way; one that has to
  wait plays what it plays standing; no crossing is kept free (the games have no such rule in what was read).
- **NOT there, by name:** that some streets are faster (our streets are of one kind); people and trains among the carts; that the wheels of a cart turn slower with it.

## The building in hand of the build mode (S20, 2026-12-29)

What one is about to place is drawn as a second model in the same picture and goes with the mouse, tile by tile and turned.

- **For the window** (all in `Scene`): `takes_in_hand(Some(model))` when one picks a building or its next look, `moves_hand(&stand, hold)`
  whenever the tile, the turn or the answer of the test is another, `takes_in_hand(None)` when it is placed or let go. `stand` is the
  `files::scene::Stand` that the scene gets when it is placed (its `cfg` is not looked at), so both stand at the same place.
  `hold` is `planned::Hold`: `Free`, `State(0..=5)` (Anno 1800: what `0x140b33f20` answers) or `Plan` (Anno 1800: one places plans).
  Until the test is decoded (jobs 166, 167) the window hands `Free` over and its card says that the rule is not decoded.
- **Anno 1800, as the exe has it** (`0x140b33f90`, read again 2026-12-29; formulas in `files/src/in_hand.rs`): over a place where it may
  stand the building has no colour and is drawn **as it always is**, not as a blueprint; the red hologram comes where it may not stand; two
  states beat every 750 ms (a grey, not yellow, and a red); a light green one is for a place with a target. The blueprint look comes
  only when one places plans (second argument of that function, bit 1 of `+0x29` of the mesh).
- **Anno 117: CLOSE,** by its own rule since S23: see "Anno 117's own look" below.
- **How:** `app/src/picture/in_hand.rs`. All pieces get one `Pose` (way and turn about the middle), as in a show, so light, shadow on
  itself, lamps and cloth are right at each place. The lines of a plan go by `u_plan_at` (`plan_lines.vert`).
- **What is bound to the card once and for all pictures is changed over** (`picture/bound.rs`): the three lists of the lamps, the block that
  says where the parts of the sun shadow lie, and the lamp shadow map of Anno 117. Without that the placed house had the shadow parts of
  the one in hand (seen in the first pictures of 2026-12-29). Any further model in the same picture needs the same.
- **Compared** (4K, no window, the placed house in the picture with one in hand against the same without): Anno 1800 by day with the looks
  free, 0, 1, 5 and plan, and by night: no pixel differs; Anno 117 at 0, 90 and 180 degrees by day: largest difference 1 of 255, by night 4
  (its glow reaches that far).
  Not compared: two models that both have many lamps near each other; more than one object of each game.
- **What it costs** (3840x2160, in a row, two runs measured alone, the same house again in hand): Anno 1800 2.8 to 3.4 ms without,
  4.6 to 5.1 ms with it; Anno 117 6.0 to 6.7 ms without, 8.5 to 8.6 ms with it. When it is picked it comes to the card in 127 to 259 ms,
  once, and the picture stands still for that long.
- **By night the white blueprint of Anno 117 blazed**: that was our fault, not the game's look, and is gone since S23 (below).
- **Not there, by name:** its shadow on what stands beside it and theirs on it; the light of its lamps on others and of theirs on it; its
  smoke; the simpler meshes from far away (it is always drawn whole); while the light glides to another hour it keeps the old one until the end.
- **To see it without a window:** `--hand <game> <cfg> <x> <z> <degrees> [free | 0..5 | plan]` beside `--model ... --check`.

### Anno 117's own look (S23, 2026-12-29)

Read in today's `Anno117.exe` and its shipped shaders (`shaders.rda`); job 173 with the mark of `checks`. Built the same day; until then every building in hand got the blueprint, and that was too bright at night.

- **Where it is in our program:** `files/src/in_hand.rs` (`read_117`: the numbers of the beat, from the exe), `files/src/plans.rs` (the colour of the region, from
  the settings), `render/src/planned.rs` (`Look::Tinted`) and `u_object_color` in `scene.frag`; `Eye::direct` in `render/src/eye.rs` for how bright the blueprint and the build grid are.
- **The beat** (`0x143508d70`, called while one holds a building; ours: `InHand::color`): `u = (sin(((ms % 750) / 750 - 0.5) * 2 pi) + 1) * 0.5`, from 0 to 1. State 0: the colour of the
  region as it is. 1: red, green and blue are `0.75 - 0.5 u`. 2: its red, green and blue `0.75 - 0.5 u`. 3: its red, green and blue `0.4 + 0.2 u`. All keep the cover of the region's colour.
- **Compared** (4K, no window): the states free, 0 to 3 and plan by day and at night, looked at. With nothing in hand and without the build grid the picture before and after is the same byte for byte
  in Anno 117 by day and at night and in Anno 1800 by day; in Anno 1800 at night one value of 33 million differs by 1 of 255
  (so does the old program from itself, once in four runs). The build grid of Anno 117 by day is as before, at night almost not to be seen in an empty scene.
  Picture: `reports/screenshots/shows/in_hand_117.png` (by day free, 0 to 3, plan; a house of Anno 1800 in state 0; the same six at night).
- **Not compared:** with the running game. UNKNOWN: whether the game also colours the lamps of what one holds; ours shine as always.

- **Placed as a plan:** the blueprint, as we have it. **It may stand there:** the building as it always is (INFERRED: the writer of bit 1 of `mesh+0x2d` was not found).
- **It may not stand there, or a warning (states 0 to 3):** no hologram as in Anno 1800, but the building itself, lit as always, with its surface multiplied by a colour:
  `albedo = albedo * (floor(channel / 16) / 15)^linear`, each of red, green and blue from 0 to 255; the colour is `InvalidObjectBaseColor` of the region, with the beat of 750 ms.
- **How that colour gets there** (what the code does, and where):
  - `0x14375b1c0` makes the record of a mesh: with a colour of its own (`+0x48` is not 0x00FF00FF) it writes it and sets bit 31 (`0x14375b3e6`); only with bit 4 of `mesh+0x2c` also bit 18 (`0x14375b438`), mix instead of multiply.
    The code that shows the building in hand (`0x143508d70`, `0x143505b00`, `0x150074f60`) sets no bit 4: multiply. INFERRED that nobody else does.
  - `0x1424bbd80` chooses the kind of drawing: bit 7 the hologram, bit 19 the blueprint, none of them the usual one. Bit 31 alone chooses nothing.
  - `0x1424b4110` packs the colour into 4 bits a channel and hands it to `0x1424b3870`, which keeps it in `node+0x54`, bits 8 to 19 (`0x1424b3d55`).
  - `0x1424b3df0` (`CModelConfig::BuildInstanceData`) puts it into the instance data; bit 18 of the record becomes bit 23 of the third word (`0x1424b40f4`).
  - `model_common.fxh`, "Respect object color": `GetLerpColor ? lerp(albedo, colour, share) : albedo *= colour`. State 0 also sets `mesh+0x2e` bit 2: only "do not adapt to the terrain" (`GetNoTerrainAdapt`).
- **Not known:** what its cover (200 of 255) does on a wall that is not see-through; it is in the instance data as 12 of 15 (`UnpackModelAlpha`), and `functions_pbr.fxh` uses it for see-through materials and for the smoothing of edges.
- **How bright what has no light is** (blueprint, build grid): `GetUnshadedExposureFactor() = 1 / cExposureBuffer[6]` (`functions_eye_adaptation.fxh`), and `[6] = max(cMinExposure, unclamped)` (`eye_adaptation.fx`, line 256), where
  `unclamped = cExposureTarget / 2^(mean logarithm of the light)`: without the cap `cMaxExposure`, and not smoothed over time. Ours (`Shown::unshaded`) divided by the capped and smoothed value `[0]` until S23,
  so in a dark picture its lines were brighter than the game's by `unclamped / most`.
- **How thick the lines of a blueprint are** (found by `checks`, confirmed 2026-12-29 in the shipped shaders; ours: `Thick` in `files/src/plans.rs`, `plan_lines.vert`): to each side
  `3.5 * (6 + d^0.7) * tan(half the angle of the camera) / tall`, d the metres from the camera to where the line begins. `tall` in Anno 117 is `REFERENCE_VIEWPORT_HEIGHT` (1080,
  `include/defines.fxh:31`) times `cUpscaleFactor` (`ghost.fx:591`; ours draws without upscaling: 1), so the lines keep their share of any picture. In Anno 1800 it is the height of the picture
  (`cViewport.w`, its `ghost.fx:776`), so they keep their pixels. Both numbers are read from the shaders of the game. Until 2026-12-29 ours took the height of the picture in both games: 2.2 times too thin at 2400.
  Compared in 4K, before and after: Anno 117 has the same lines, thicker; Anno 1800, plan and red building, the same byte for byte.

### Taking a building up without holding the picture (S25, 2026-12-30)

**How it works, OURS** (the games bring what is new in small bits of their own). The building in hand is a whole model with all of
its materials, and making it held the picture for 140 to 340 ms. It is made by the same code as before (`InHand::new`, `Shown::new`),
but on a stack of its own in the thread that draws (`app/src/turns.rs`, a fiber of Windows): after 2 ms (`TURN`) it stops where it is,
the picture goes on, and the next picture goes on with it.

- It stops at each step that `opening_times::took` names, and inside the renderer at `render/src/pause.rs`: after a shader, after a
  level of a picture, after a side of a sky, and while the driver builds programs. For all who do not work so, these do nothing.
- What only calculates is done by a thread beside it (`turns::beside`): the pieces, the simpler meshes of people, `Moves::new`.
- At each stop `bound::Middle` keeps what is bound to the card (program, vertex array, the active unit with its pictures, buffers,
  framebuffer, viewport) and gives the scene its own back.
- Its first movement, its first shadows and its first drawing come with three pictures, not with one (`InHand::begun`).
- One clicks before it is there (`sets_down`): the rest is done at once. Another building is taken meanwhile: the first is ended and
  dropped, then the next one begins. The scene goes: the work is given up in its thread (`Scene::gives_up_hand`).
- What fails is told in the journal ("NOT DRAWN in the hand"), as `takes_in_hand` is through before it is known.

**Measured** with `--check --hand .. --steps 1` (1920 x 1080, quick build, no window), in ms: the longest time that one picture waited.

| building | before: in one picture | now: the longest turn | in so many pictures | its first pictures: the longest |
|---|---|---|---|---|
| Anno 1800, residence_tier05_01 | 202 to 220 | 14.7 to 15.0 | 27 to 29 | 22.7 to 26.7 (36.3 to 39.6 before `begun`) |
| Anno 1800, heavy_06 | 265 to 297 | 15.8 to 17.5 | 38 | 25.0 to 32.2 (38.2 to 44.0) |
| Anno 117, residence_tier02_01 | 141 to 228 | 13.8 to 14.0 | 32 to 33 | 24.1 to 26.2 (30.3 to 35.0) |
| Anno 117, forest_wood | 303 to 342 | 12.7 to 15.9 | 58 to 66 | 22.4 to 23.9 (33.8 to 36.6) |

Two runs each (three for "before"). In runs of the same day single turns also took 24 and 30 ms.

What is left is one call of the driver for one shader, which cannot be cut. NOT measured: a window with the mouse moving.

### Taking a building away (S27, 2026-12-30)

**How it goes is each game's own since S31** (the section "The games' own look of a building taken away" below). The first look, a fall of our own with
cracks and rubble (`effects/src/razed.rs`), went with it. What stands here is how the program calls it.

- **Who calls it:** the build mode, `Scene::takes_away(&[Stand])`, one stand for each building; its modules, lamps and people go with it.
  The scene without it may be shown when `is_setting_down()` is false. Not for one module, Undo or Clear.
- **The others stay as they are:** also their small things that lie on a piece of the one that goes.
- **The last building of a scene** shows nothing of this: with one building alone the parts have no owner in `Scene::takes_away`.
- **Sound:** Anno 1800 plays the `DestroySounds` of a building that is taken away alone. 0x14027ef72 hands the bits 37FF0h to 0x140c16b80,
  and bit 5 of them lets 0x140c14892 play event 7 (`mov edx,7; call 0x140db8630`). With more than one at [r15+0E8h] the bits are 37FD0h,
  without bit 5 (0x14027ef5a to 0x14027ef6c), so of several none is heard here; `checks` read the
  same two values as one and several (job 207). Confirmed 2026-12-30 in today's exe; what finds it again: `BA D0 7F 03 00 49 83 BF E8 00 00 00 01`. Anno 117 has its sound
  since S31, below.
- **The ground:** its plot, with the soft shade that our ground has under it, goes as the collapse begins.
- **NOT there:** its water, pools and holes in the ground stay until the new scene comes; the one sound that Anno 1800
  plays for several at once (0x14027f0f6, not read again).

### The games' own look of a building taken away (S31, 2026-12-30)

Takes the place of S27's motion. `files/src/collapse.rs` reads every number at run time from the exe of the game or its settings (the instruction
bytes stand beside each); `app/src/collapsing.rs` says which part takes which formula and when; `app/src/picture/taken_away.rs` plays it. `t` is
the share of a part's time that is over, `(x, z)` where its model stands in the world, in tiles.

- **When** (Anno 1800 `0x14106bba0`, Anno 117 `0x143760880`, which start it for each building): after `int(30 * d)` ms, `d` the distance in tiles
  to the place that the build mode keeps (`0x141064a90`, `0x143759c40`). OURS: that place is the first building that was taken away.
- **Its own tilt** (Anno 1800 `0x141caa990`, Anno 117 `0x143760880` and `0x1424bb985`): `(p, q) = (2 frac(|x|/2) - 1, 2 frac(|z|/2) - 1)`, made
  1 long; `a, b = k * pi/2 * w * 0.5 * (p, q)`, with `w = 0.1`, `k = clamp(3.5 t, 0, 1)` in Anno 1800 and `w = 0.05`,
  `k = clamp((t - 0.1) / 0.9, 0, 1)` in Anno 117; the turn, before the model's own, is the quaternion
  `(-sin a cos b, sin a sin b, -cos a sin b, cos a cos b)` (a and b are half angles).
- **Sinking and fading:** Anno 117 sinks by `0.1 clamp(t / 0.05, 0, 1)^2 + 3 t^3` tiles and is seen by `1 - clamp((t - 0.7) / 0.3, 0, 1)`. In
  Anno 1800 neither happens: `CollapseAnimate` of its ghost.fx has the lines that let the walls sink commented out, so they crumble where they stand.
- **The walls that give way** are the shipped `GhostCollapse` of each game's `ghost.fx`, with `1.5 t` as its time: `render/src/collapse.rs` (drawing, D22). In Anno 1800 it draws all of them, in Anno 117 what bursts off
  while the building itself sinks and fades. It asks for half of the sides of the building (`cGhostParam1`): INFERRED that this is the box of what is drawn.
- **A skyscraper of Anno 1800** goes from the top (`0x140d59a20`): the roof, then the storeys from the end of their list, the building last;
  each 100 ms later and 75 ms shorter than the one before, as the assets say.
- **What stands beside the walls, Anno 1800:** a prop (`0x141cbd034`, `0x141cbc606`) has `h = min(2 t^2, 1)`: it falls over by `h * pi/2`, sinks
  `2 h^2` tiles and is seen by `1 - h^10`; one of the type Grass or Pebble does not fall over. What lies on the ground is seen by `1 - sqrt(u)`,
  `u` from 0 to 1 in what is left after `1 / 1.5` of the time (`0x141c9d75c`); cloth, lights and particles the same after half of it.
- **Only fades:** a building with `ForbidCollapseEffect`, by `1 - t` in half the time; its ground, cloth, lights and particles by `1 - u * u`, `u` from 0
  to 1 in the second half of that, in both games (Anno 1800 `0x141cc4836`, `0x141c9d778`; Anno 117 `0x14ab99237`, protected part). A model with `IgnoreRuinState` does none of this.
- **What stands beside the walls, Anno 117** (job 220, read again 2026-12-30): a prop or another small thing is a file of its own in the
  building's; `0x1424d22be` hands the collapse on to each such file, and only a model takes it (`0x1424b43e6`, the one caller of the formula), so
  it goes as the walls do, about its own place, and does not fall over. After the time all of it is left out (`0x1424d3110`).
- **How the ground, cloth, lights and particles of Anno 117 fade** (read 2026-12-31): `0x14ab99120` (protected part) is called for each of them in every
  frame (`0x14232a14c`, `0x14231c88b`, `0x14232f9a2`, `0x1424c5572`, each with `n = 2`) and takes the strength of its colour, the top byte at `+0x2c` of
  what is drawn, times `1 - sqrt(u)`, `u = clamp((now - begin - T/n) / (T - T/n), 0, 1)`; `T` is the length, 3000 ms. So they stay for half of the time, then
  go, quickly first. It is the function of Anno 1800 (`0x141cc4740`) with the same formula; only the ground there has `n = 1.5`. Our program reads `n` and
  the power at these places (`files/src/collapse.rs`, `Rest`); found again by the bytes that stand there.
- **What a ruin of Anno 117 plays** (read 2026-12-31): `0x1437b1f2d` takes the four bytes at `0x146c657b4` (info 0 as a word, action 0, variant 1) to
  `0x1547fdb80` (protected part), which makes the number of a sequence of them: for action 0 by the switch `0x144979c60`, here 0, as `anno_research 117
  run` says too; else `(action * 65536 + info) * 256 + variant`, both numbers from the tables `0x1456734b0` and `0x145671fb0`. `0x1437b222a` starts it
  with each smoke. None of the 17 files named by `CustomRuinStateCfg` and `RuinCfg` has a sequence 0, so nothing is seen of it and nothing is built.
- **Sound, Anno 117:** a building taken away alone plays its own `OBJ_SelfDestroy`: `0x14337ff3d` tells event 50 at the click, before the look
  begins, and `0x14366258e` takes that list for it (job 217). INFERRED: that the protected code between them hands on the building itself. What
  several at once sound like is not known.
- **What is under the ground** is hidden by it in the games; our grid hides nothing. So the floor cuts what has sunk under it, also the ground of
  the building itself (`moves.rs`), and what lies under it from the beginning fades in the first 0.3 of the time (OURS).
- **Lamps, smoke and cloth** go by the rule of their game and not with their piece (`Ruins::carries`, `app/src/carried.rs`): the piece is hidden at once in Anno 1800, they are not.
- **NOT there, by name:** the sound of several at once in Anno 1800; that props get darker; water, pools and holes in the ground stay until the new
  scene comes. A wall on which something of a neighbour hangs goes without the shader.
- **Looked at, 2026-12-31** (4K, both games, a neighbour beside it, which stays as it is): the wine press of Anno 117 at 0.02, 1.0, 1.8 and 2.6 s, heavy_06 of Anno 1800 at 0.02 to 3.2 s.
- **OURS:** the people fade in 0.5 s; the middle of the scene stands for the corner of the island from which the tilt counts its tiles; a piece
  of several entries goes with the one that has the most triangles in it.

### The rubble comes to the card in pieces (S30, 2026-12-30)

The rubble that all breaking uses came to the card once for each opened scene, in one picture that one saw as a stutter. It is now a work in
turns of 2 ms (`turns.rs`, as the building in the hand of S25; `picture/bound.rs`, `Makes`), with places to stop between two programs, around
its mesh, and its first drawings each in a picture of their own (`debris.rs`). Its pictures are shared by all scenes and not copied for each.

- **Measured** in 4K (`--check --times 5`, a residence of each game; the longest picture while it comes, without the scene's own first one):
  Anno 1800 41 to 49 ms before, 12 to 16 after; Anno 117 45 to 53 before, 13 to 15 after. Two runs each beside no other job; one of each game
  was thrown out (hundreds of ms in all pictures, also before the rubble began).
- **One work at a time:** when a building is taken in the hand while the rubble still comes, the rubble gives back what it has and begins
  again afterwards (`steps_aside`).
  Measured alone, two runs each, with a building coming to the hand at the same time: the longest picture of the rubble 40.6 and 44.5 ms before,
  15.3 and 14.8 after (Anno 1800), 54.0 and 51.9 before, 18.2 and 17.7 after (Anno 117). The pace in the middle is the same (5.0 and 9.0 ms).

## Who works on the fields of a farm (S21, 2026-12-29)

What one sees when a farm is shown with its modules (the window's switch, `desk/farms.rs`, and `--fields`): people walk and work on the fields of a farm, in both games.

- **Which rule:** `files/src/field_hands.rs` has it with the addresses (read again 2026-12-29); who starts it in the game stands in
  `ANNO1800-FEEDBACK-MAP.md` (job 146) and `ANNO117-OBJECT-CONDITION-BITS.md` (job 147). The numbers come from each game's exe and files.
- **Anno 1800** (`Ground::rounds`): 8 hands (12 in South America) go from a random place of a random field to the next, work 30 to 60 s, and
  never leave. **Anno 117** (`Ground::lives`): 4 to 18 workers; one fades in for 700 ms, goes up to 0.5 to 3 tiles, works 10 to 40 s, and leaves
  after the n-th piece of work when `floor(101 u) < 5 n`; then the next one comes. That is 5.3 pieces for one worker on average.
- **Counted** over two minutes on every arrangement the games ship: 3 crop farms of Anno 1800 (62 to 71 % of their time at work) and 13 of
  Anno 117 (85 to 89 %); each has as many as the rule says, none jumps while it is seen.
- **Pastures** need nothing: the animals and herdsmen are in the `.fc` of each pasture and were drawn already (seen: the cattle farm of
  South America, the aurochs of Anno 117). The potato field of Anno 1800 has people of its own there too, besides the farm hands.
- **OURS, and said so in the code:** the farm is at full work; straight ways round the farm building; all repeats after five minutes or a
  little more; in Anno 117 the next worker has the looks of the one before.
- **Not there, by name:** the factor of the quality setting; that nobody works in some weather (Anno 117, `0x143d4a5f4`). The tractors,
  harvesters and fertilizer carts of Anno 1800 have their own section below (S29).
- **In a production chain and in the build mode, too (S26, 2026-12-30):** `field_workers::in_scene` finds each farm of a scene with the fields that
  touch it, and the rules above give it its hands. Checked with the arrangements that the games ship, each twice in a scene and turned: every
  field found, 0.0000 tiles off (3 crop farms of Anno 1800, 13 of Anno 117), 2 to 7 ms. Seen: the chains 500002 and 3260,
  `reports/screenshots/shows/fields_in_chain.png`. A ruin has nobody.
- **Pictures:** `reports/screenshots/shows/fields_1800.png`, `fields_117.png` (seconds 0, 30, 60, 120), `fields_past.png` (0 and 60).

### What drives on the fields (Anno 1800, S29, 2026-12-30)

With a tractor barn beside its fields a farm has its tractors or harvesters, with a silo the fertilizer cart. In the program:
`files/src/farm_vehicles.rs` (who, how many, when one stops), `app/src/farm_rows.rs` (the rows), `app/src/farm_drivers.rs` (the ground and the way).

- **How many** (`0x140beec00`, called as the farm's feedback is counted; it decides how many vehicles there may be at once): nobody below 20
  fields. Else `n = round((1 - s) * base + s * more)`, a half away from zero, where `s = (fields - limit) / (most - limit)` kept from 0 to 1,
  `base` and `more` are `Amount_BaseModulesCount` and `Amount_AdditionalModulesCount`, `limit` is `ModuleLimits/Main`, and
  `most = limit + limit * percent / 100` without a remainder (`0x140ee653e`; `percent`: `ModuleLimitPercent` of the two buffs whose numbers the
  instructions `0x140ee65ef` and `0x140ee6616` hold, for a farm whose own `MotorizableType` is Tractor). In the game `n` is also multiplied by
  the farm's work, 1 at least above a fifth of it; here the farm is at full work. The `n` are dealt out one by one to the kinds that are there,
  in the order tractor, harvester, fertilizer.
- **Where they may drive** (`0x140ef89b0`, which paints a map of quarter tiles for the feedback): free is what lies in the `FeedbackBlocker`
  outlines of a field's .ifo (against their name; one without any frees a strip 0.25 tiles wide along its four sides, `0x140caafb0`, and all of
  it with `DisableFeedbackArea`). The tiles of farm, barn and silo are closed. Only what one reaches from the free quarter nearest to
  `0.7 * middle of the farm + 0.3 * middle of all` stays (the two shares: `0x140ef954f`, `0x140ef9547`).
- **The rows** (`0x140bebe00`, which makes the list of points for each farm): along x when the fields spread at least as far along x as along z,
  without a first or last row that has one field alone (`0x14108a8c0`). A tile counts when one of the 8 quarters in the middle of its sides is
  free. From the end `e` of the last row, begun at `s`, the next one, from `a` to `b`, is the one with the least
  `1000 (v + w) + int(2 (|s.x-a.x| + |s.z-a.z|)) + int(|s.x-b.x| + |s.z-b.z|)`, `v = |a.x-e.x|`, `w = 10 (rows between them + 100)` when it is more
  than one row off or they do not overlap, else 0 (`0x140bec9a2`, `0x140beca34`); either end may come first. Short rows go: the limit rises from 2 while enough rows and 30 tiles stay
  (`0x140becd60`). Where a row begins and ends in its tile: the comments of `farm_rows.rs`.
  Kept as shipped: where a free quarter is looked for, the game's list (`0x140bedd8b`) has `[2, 1]` twice and never `[2, 2]`.
- **Each its own rows** (`0x14186a710`, which gives a driver its next point): of the `p` points vehicle `i` of `n` has those from
  `2 i int(p / 2 / n)` up to the next one's, the last all that is left, and it drives them up and down.
- **Stops** (`0x14186ae80`, each 100 ms): with 500 ms or less of its way to go it stops in 1 of 6 cases, for 4000 ms.
- **Speed** (`0x140c06510`): `OverwriteSpeed` of the vehicle's asset, in tiles a second.
- **OURS, and said so in the code:** the way from one row to the next is the shortest with right angles (the game's search `0x141bef410` was not
  read to its end); at which rows it stops is drawn once, then all repeats; where in its round a vehicle is at first.
- **Not there, by name:** that the crop stands lower where a harvester has cut it (`ShrinksFieldsOnTouch`; the log names it); that a new
  vehicle comes out of the barn at most each 10 s (here all are there already); more fields by the silo's buffs (the shipped ones give none).
- **What finds it again** after an update: the instruction bytes beside each number in `farm_vehicles.rs` and, for the numbers and tables of
  the rows and the free ground, in `farm_vehicles/lays.rs`. None of them is typed; without them nobody drives and the log says NOT FOUND.

### Setting a building down (S24, 2026-12-30)

From the click in the build mode until the scene with the new building is made. Ours: `app/src/picture/set_down.rs`, `picture/in_hand.rs`, `site_dust.rs`; `Hold::Down` in `planned.rs`.

- **The games' own** (jobs 181 and 182, read again by `checks`): the building stands where it was clicked and has the look of being built for `ConstructionEffectDuration` (0.6 s as a rule): golden light,
  it sinks under its own weight, deepest at a quarter of the time (ConstructionDeform, `ghost.fx`), and comes up, with a flash from 0.3 s on, the light up to 13 times as strong at 0.42 s (`psDiffuseHighlight`, `ghost.fx`: 1 + 12 * height^0.7; Anno 117 confirmed 2026-12-30). The dust of building at its foot and the sound of building begin with it.
  A plan gets the look of a plan that comes, with the same dust and sound. Where the code is: the head of `set_down.rs`.
- **OURS:** the picture gives way when the building has sunk deepest: its diagonal / 20 tiles, 0.1 to 1, times the bump of a whole building in a show. Of a pulled row, set down in the same moment, the hardest bumps and one is heard.
- **NOT there:** the 45 ms for each tile that the games wait (the writer of the place it counts from is unknown).
- **Compared** (4K, no window): 0.05, 0.15, 0.3, 0.42, 0.7 and 2 s after the click in both games, a plan, two in one place with other turns, a row of three; looked at. Picture: `reports/screenshots/shows/set_down.png`.
- **Not compared:** with the running game; the sound and the bump by ear and eye. By hand: `--hand <game> <cfg> <x> <z> <deg> <state> --set-down <x> <z> <deg> <seconds>`.

## Leads from the web, 2026-12-31

Read for carts, weather and building, on the user's yes. All are LEADS from the year they were written: nothing is built from them before it stands in the shipped files or the exe. Nothing was downloaded.

| Subject | What a page says | For us |
| --- | --- | --- |
| Anno 1800, night | [Day & Night, 2019](https://devtrackers.gg/anno-1800/p/f5f56fe2-devblog-day-night): more than 1000 new lights; they go on at set times; electric light is bluish, candles and fires are warm; the night is shorter than the day; fewer people are out, no children in the schoolyard, more musicians at the pub | who is there at night: to be looked for in the files |
| Anno 1800, weather | a page of the search: the team said in 2018 that there is no dynamic weather | our storms are OURS and say so |
| Anno 117, weather | [news of 2026](https://www.anno-union.com/tag/anno-117-en/page/3): rain in Albion, and a rain of ash with the volcano island; both can be switched off in the options (from a summary of the page, its end was not read) | rain in Albion: which file has it is not looked up yet |
| Anno 1800, buildings | [Visual Feedback, 2018](https://www.anno-union.com/?p=9749): a factory at work and one that rests; smoke and fire are less or gone then | known: the states of the files |
| Anno 1800, oil | [Electricity, 2018](https://www.anno-union.com/power-overwhelming/): trains take the oil from the harbour to the power plant over rails; a street can cross them | as in the files |
| Anno 117, streets | [Roads, 2025](https://devtrackers.gg/anno-1800/p/23ff27b3-devblog-all-roads-lead-to-anno): a street is at least two tiles long, its curves come by themselves, it goes along the land and makes bridges | for the streets of 117 |

NOT FOUND: what a cart does when its street is taken away (job 269 has to answer that from the exe), seasons, storms, scaffolds, and the looks of building, upgrading, demolishing and blueprints. The page of the wiki on the oil harbour could not be read.

## The looks of fields and sties in a chain (2026-12-31)

- A farm without a layout shipped by its game has its modules laid by `chain_scene.rs`. Which look and which turn each has goes by the rule of its game
  (`files/src/field_looks.rs`: Anno 1800 `0x140b33930`, Anno 117 `0x1435088c0`, read 2026-12-29): by the tile of the map. A module is turned only where
  its ground is square.
- OURS: a scene lies nowhere on a map. Of 64 places that one is taken where the most looks are seen; at the first place the five sties of the Pig Farm
  had 2 of their 5 looks, at the chosen one 5.
- Counted over the farms that lay at least 3 modules with several looks: Anno 1800 47 of 48 show more than one, Anno 117 12 of 12. The one is the Alpaca
  Farm (101272): the layout that the game ships has the same pasture four times.
- Seen in 4K pictures, 2026-12-31 (`reports/screenshots/shows/`): the sausage chain with five different sties and their pigs (`pig-farm-five-sties.png`), and
  "Blown up, bullet time: flown through" at the pig pasture of Anno 117 (`bullet-time-pig-pasture.png`): the pasture is in view at all 20 moments drawn
  between 11 and 34 s after the click. The two posts below that pasture belong to its model and are there at rest too.
- WRONG until today: pictures by `--check --show` were taken as those of a flight. That check starts a show at once; in the window the show waits until the
  camera has gone around (about 16 s), so the check shows the going around only. The pictures above come from a private build whose show waits too.
- The three flights that were called empty, drawn the same way, ten moments each between 15 and 30 s (`bullet-time-three-others.png` has the later five): none
  is empty. The check of all shows counts only points on walls that fly: not the ground, not people, and not a board close before the camera. What is weak there:
  the guest of the bath is at the edge of the picture from about 27 to 30 s, a board fills the picture at the medici cart at 26.5 s, and at the floor of
  the museum one sees little but the floor. The check was not changed, so its number stays 41.
- The check of all shows stands at 41 faults on 120 objects (counted before this change); the number may only fall.

## The camera comes down to what is flat without a kick (2026-12-31)

- `effects/src/aim.rs`, `pitch` (OURS, the film camera): on the way from above to below the height at which the user looks, the steep way down changed at once
  into the short one that is left over a flat model: 18 degrees a second became 2 within two pictures. Now it goes over within a quarter of the way on both sides.
- Counted with the check of all shows, 60 objects of each game, after main was taken in: 50 faults without it, 41 with it; kicks 10 and 2. The two left are
  "Shelled from far away" at `dlc11_scenario03_newspapers_02`: the swing just before the shell hits, 79 and 80 degrees a second where the check allows 80.
- `agriculture_colony01_04_field_02` "never shows the inside" in eight shows, or in none: that goes by its look. The model comes in one of two looks, another
  one from start to start of the program (ten starts: five of each; within one start always the same). In one its floor is seen for 5.6 s in "Folding up", in the
  other for 0.1 s. INFERRED: there the plants stand before the middle of the floor, and `Aim::over_rim` stays where it is when no place shows it. No fault of the camera;
  the number of faults goes up and down by eight with it. So compare 41 or 50 with each other only when the look is the same. Where the look is picked: not
  followed. WRONG, 2026-12-31 (this place said so for an hour, and commit 3b09d99a): that it came with main, and only when both games are played in one run.
  shows (Opus 5.6, Low), 2026-12-31

## The shows on whole chains and farms, counted (2027-01-01)

Every show was played by numbers on five chains (500091, 500434, 500506 of Anno 1800; 3222, 3264 of Anno 117) and two farms with their
fields (`agriculture_04`, `field_wheat`), with `all_shows_are_played` in `rust/app/src/show_numbers.rs`: FILES takes `chain:<number>` and
`farm:<file>` now. None stops the program, none leaps. shows (Opus 5.6, Low), 2027-01-01

- **The soil of a field flew away in square plates** ("Torn away by a storm", potato farm, Anno 1800). Ground was only what is 0.3 of the
  whole model wide, and one tile of a field never is. In a scene every piece that is nothing but paving (`Run::paving`) and reaches no
  higher than half a tile is ground now (`paved` in `rust/app/src/pieces.rs`): 73 of 143 pieces there. One building alone is as before.
  Before 14 faults, now 11. Picture: `reports/screenshots/shows/storm-on-a-farm-1800.png`.
- **Open: the dust that settles is smeared** on what is long and narrow: its grain is stretched with the box (`scars.frag`, asked of `drawing`).
- **Open: "flown through" on the wheat farm of Anno 117** has nothing in the picture for 2.97 s until 16.05 s; the sheet shows it nearly empty at 1.2 s.
  **Correction by shows (Codex desktop, Astra, Extra High), 2027-01-01.** The 2.97 s
  measures projected sample points. See the v0.0.20 replay below.
- **Left as it is:** "Swallowed by the ground" ends on 0.2 to 0.3 s of empty ground, which is the point of it. The storm's "empty for 5.92 s" counts
  only what stands: the soil and the ruin are in the picture.
- Not looked into yet: on the wheat farm "Growing", "Lifted off", "Rebuilt" (empty for 0.5 to 1 s), "Shaken" and the storm (nothing moves for
  1.0 to 1.4 s at the start); "Felled" on chain 500434 (1.53 s).

### When the center of a farm is out in its fields

**PROVEN in the viewer by shows (Codex desktop, Astra, Extra High), 2027-01-01.**
RC2 compared with the corrected quick build. This is our film camera. No game rule changed.

1. `stage_of` in `rust/app/src/show.rs` frames the standing pieces. The camera starts
   centered on the entire farm. In `rust/effects/src/film_camera.rs`, `Films::adds_of`
   can put the standing pieces in view by panning. That assumes the signed distance
   to the old center stays positive. When that center is out in the fields, the
   camera can pass it. The requested distance then hits the film minimum. The viewer
   also has a minimum distance proportional to the model radius. Once the latter
   is larger, `own_away` multiplies the clamped distance by the previous zoom, so
   the next zoom grows again. `Films::begin` now uses its existing moving-center
   mode for the entire shot when the pivot is outside the subject's X/Z bounds.
   That also puts the camera at the entrance to a flythrough before it starts moving.
2. **Fresh playback.** On Anno 117 `field_wheat.cfg` with `--fields`, record
   "Shaken down by an earthquake" with `--check --dots 3840x2400 --record <folder>`
   and `--short --sheet 0.5 --from 13 --limit 17`. Each run sampled 105 frames and
   saved nine separate native PNGs. Peak zoom fell from 6.198 × 10^54 to 5.938.
   At 15, 15.5, 16 and 17 seconds the center went from empty to showing the house.
   On Anno 1800 `agriculture_04.cfg`, peak zoom stayed at 1.586 and all nine
   corresponding PNGs had identical hashes.
3. **All routes.** With `--fields --check --dots 3840x2400 --ways` and no show
   filter, the wheat farm previously lost its home view during the earthquake.
   That and 21 later routes reported NaN zoom. All 39 routes now return home
   without a leap in 36,185 frames. All 39 potato routes gave the same result
   lines before and after in 44,364 frames. Each farm skipped two unavailable
   camera shots. These counts measure the camera, not visibility through debris.
4. **Flythrough.** With `--as-window` on a fresh "Blown up, bullet time: flown
   through", native 3840 × 2400 images at 15 and 16 seconds showed an empty center
   before and walls with windows afterwards. The 17 second sample changed from
   very close thatch to a wall and window. At ticks 161 and 162 of 60 per second
   there was no obvious leap in either first playback. Each PNG matched all
   9,216,000 pixels of the viewer's TGA. In contrast, `--ways --show` first
   starts the show in `check::at_second` and starts it again in `film_ways::told`.
   This restart had a 0.303 model-size step at 2.70 seconds on wheat. The largest
   step is now 0.023. Potato stayed at 0.010. Both isolated restarts still report
   a full-turn yaw difference of 6.2832 when they return.

**Before the pivot change.** The earlier 2.97 second empty interval was not reproduced by
`show::numbers::all_shows_are_played` on either farm or chain 500434. This test uses
a different starting angle. A separate experiment sampling the start, middle and end
of slow motion reduced wheat brightness jumps from 11 to zero across 481 frames
at 18.5 to 26.5 seconds but left very close views of the roof. It is excluded.
The pivot change does not prove continuous visibility throughout a flythrough or
resolve the remaining farm and chain pauses. No island runs.

### What the wheat flythrough test counts

**Confirmed by shows (Codex desktop, Astra, Extra High), 2027-01-01.** On the corrected
v0.0.20 camera the ignored test `show::numbers::all_shows_are_played` **failed**
with the original 2.97 s until 16.05 s, one fault on one farm. Set `GAME=117`,
`FILES=farm:data/base/graphics/roman/buildings/production/field/wheat/field_wheat.cfg`,
`ONLY=flown through` and `TELLS=flown through` with Anno 1800 first in `ANNO_GAMES`.

- In `show_numbers.rs`, `played` advances 60 times a second. After the show begins,
  `in_picture` counts moving sample points with share above 0.1 projected in front
  of the camera and inside both edges. The threshold is over 2% or over 2.5
  points, so three of the 649 standing points suffice. For 178 successive ticks at most
  two qualified and no tracked extra cleared the counter. No pixels were read.
  The end time is `Show::gone`, seconds since the action began. With the test's
  0.8 radian front and 9.33 s lead-in this spans playback ticks 1346–1523.
  The camera size is 3840 × 2160 but `on_it` uses a width to height ratio of 1.6.
- The released viewer on the same farm with `--fields --check --short --as-window`,
  `--dots 3840x2400` and "Blown up, bullet time: flown through" has a different
  approach. Its first positive action time in the full route run was tick 86.
  The same action times therefore correspond to ticks 871–1048. Center crops at
  871, 900, 960, 1020 and 1048 show walls and windows. At the numeric test's
  playback ticks 1346, 1434 and 1523 the viewer instead shows extreme close-ups,
  including a blurred surface at 1434. These are different camera paths.
- `film_ways.rs` counts the eye inside any resting part box, even after the part
  moves. The 104 hits are a total, with only the first time recorded. At that
  first tick, 717 (11.95 s), the frame shows wheat, thatch and a wall. Nearby
  samples at 768 and 820 show thatch and plaster. The eight new native PNGs
  matched all 9,216,000 pixels each and reported GL error zero. Examples in
  `reports/screenshots/shows/` are `v0020_rc3_wheat_tick717.png` and
  `v0020_rc3_wheat_tick1048.png`. The exact numeric camera was not rendered.
  Occlusion on the other box hits and continuous visibility remain open.

**Center-ray check by shows (Codex desktop, Astra, Extra High), 2027-01-01.**
Two more runs on `ca93b3e4` used the same ignored test and filters above. The
temporary test probe left the original point test and failure thresholds intact.
The scene can vary between runs. Do not apply a count or an image from one run
to another.

To repeat the geometry check in `show_numbers::played`, capture `pieces::at_rest`
before `Pieces::new` and keep the triangle indices. Just after `in_picture` in the
active show, for each tick with `!has && !shows(building)`, use that tick's
`eye` position and forward vector. For each triangle use `split.piece_of` and
`split.numbers` (a small thing if the latter is at least the block count).
Move each corner with `Stand::on(...).now(&moved)`. Include triangles with all
three shares above 0.1. Intersect the forward ray with either side, using the
barycentric test in `film_ways::crosses` with a unit direction and depth at least
`max(0.01, 0.02 × camera.eye().away)` as in `Camera::matrices_of`. Record the
nearest depth if any. The second run also checked action tick 873 (14.55 s).

- Run A failed for 66 ticks at 11.31667–12.40 s. Of 649 points, one qualified
  on three ticks and two on 63. The center ray missed on all 66 ticks, testing
  121,588 triangles before the share filter each time. At the first miss the
  eye was (0.35846, 1.68225, 1.89700), looking along (−0.46051, 0.40708,
  −0.78880), with camera distance 1.85057 and near plane 0.03701.
- Run B failed for 178 ticks at 13.10–16.05 s. This reproduces the older interval
  in a separate run. Of 649 points, one qualified on 75 ticks and two on 103.
  The center ray missed on all 178 ticks with 116,589 triangles before filtering.
  At 14.55 s (23.88333 s playback) one point qualified. The eye was at
  (0.63721, 4.03760, 0.39290), looking along (0.11336, −0.32673, 0.93829),
  with distance 1.85057 and near plane 0.03701.
- Main's uninstrumented run on `34b27196` failed for 1.15 s until 12.42 s.
  I checked its log. It lists 138 parts, compared with 137 in A and 134 in B.
  All three runs had 649 points, 86 pieces and 35 ground pieces.

No hit means no qualifying triangle intersected that center ray. Other directions,
material transparency, shader deformation and the final pixels remain unchecked.
The variation between runs is unexplained. The test still fails.

### Which farm the viewer constructs

**Confirmed in the viewer by shows (Codex desktop, Astra, Extra High), 2027-01-01.**
On `c31b0723`, three fresh test processes chose the same shipped placements for
each farm. The geometry varied with ordinary random choices enabled. This does
not isolate the source of a particular flythrough failure.

`fields::Farm::of` uses `chain_scene::arrangement`. For the requested building
cfg, `Layouts::of` takes the first nonempty source among stamps, cities and
islands. Owners can share a cfg. `arranged::chosen` ranks the alternatives by
module entries, closeness to the main limit and outline. For a placed module
`Layout::file` resolves the variation against the owner's list and checks the
file. For a drawn field `Farm::made` looks up the module by the layout's owner
and field GUID, chooses the diagonal files for a directed diagonal field when
available, then asks `Folder::laid` to cover its grid. Fences are separate.
`Layout::beside` takes the owner's yaw a out of the horizontal offsets (x,z),
giving (x cos a + z sin a, z cos a − x sin a), and subtracts a from the turn.
The viewer flattens the height. `stand` and `Stand::place` reverse X twice.

* **117 wheat 2693** used one of 28 candidates, from `benchmark2.a8s` at
  (2201, 3.4140625, 1611.5), yaw π. The 560 covered quarters were 140 full
  tiles. Twelve 1×1, twelve 2×2 and five 4×4 pieces covered all 140 exactly
  once. With the house, turns 0°, 90°, 180°, 270° occurred 11, 4, 9, 6 times.
  The other 19 stands had no building outline and were excluded from this
  overlap check.
* **1800 potato 1010265** used its only candidate, the `potato_farm` default
  stamp at (−10, 0, 0), yaw 0. All 72 placed files resolved. All 72 centers
  matched their source offsets with zero error and no duplicates. Including
  the house, 36 stands faced 0° and 37 faced 180°.

To repeat the temporary test, compare the non-fence covered tile centers or
placed offsets with the unit cells of each rectangular `BUILDS` marker. Transform
the cells by the stand's turn and position back to the source grid, rounding
to the nearest half tile. Both farms had zero extra cells, omissions, doubled
cells and intersections with the house. This checks these footprints only.

For each process hash the ordered stand cfg and X, Z and turn bits before
`fields::opened` with default picks. The hashes agreed across all three runs.
Two runs used both `dice::same_in_every_run` and `cast::draws_the_same` as in
`--check`. Their `pieces::at_rest` coordinates hashed identically per farm.
Triangle counts were 119,788 for wheat and 98,430 for potato. Without those
calls, as in the numeric show test, the counts were 119,866 and 106,375.
This comparison does not separate casting from model variation or test pixels.

**Anno 117 wheat worker comparison by shows (Codex desktop, Astra, Extra High),
2027-01-01.** Two further fresh processes called `cast::draws_the_same` before
`fields::opened` with default picks. Only the first fixed the dice before
loading. Each had 49 stands, 136 model entries and 136 runs. Pair each run
with its `model.drawn` index into `model.entries`, then sum the lengths of
the triangle ranges by object number, cfg and prop. These sums accounted for
119,788 and 119,708 triangles respectively. Only two cfg totals differed,
both on object 49, the walkers appended after the stands by `model.rs`.

| Worker cfg | Fixed dice | Ordinary dice |
| --- | ---: | ---: |
| `field_worker_standing_basket_up_lean_f_01.cfg` | 19,320 | 11,270 |
| `field_worker_standing_basket_up_lean_m_01.cfg` | 14,346 | 22,316 |
| `basket_02.cfg` | 2,436 | 2,436 |

In `field_workers.rs`, `in_scene` creates `Dice::of` for the farm cfg and
stand index. Its helper `of` calls `picked(&own.looks, chance.0.roll())`
for each worker's file. Repeating `in_scene` on the same stands yielded 12
female and 9 male cfgs in the first process, 7 and 14 in the second. The
five substitutions account for all 80 triangles in this pair, at 1,610
versus 1,594 per worker. They cannot by themselves explain the earlier
78-triangle difference with both controls off. Equal triangle counts do
not establish identical vertex positions or camera motion.

### The same building in build mode and a production chain

**Viewer discrepancy confirmed by shows (Codex desktop, Astra, Extra High),
2027-01-01.** On the first building cfg of each owner with a main module,
compare `chain_scene::furnished` with the existing ignored placement test
`desk::plot::tests::each_game_lays_and_refuses_by_its_own_rules`. These are
the inputs to scene creation. No rendered output or game placement policy
is inferred from the counts.

* The Modules preview in `desk/farms.rs` opens the building alone if the
  game supplies no matching layout. Direct `--fields` reports NOT FOUND.
  A layout counts as a match even when another owner shares the same cfg.
* In build mode, `Site::read` and `Kind::read` treat a module with a folder
  as a drawable field. The test drags from beside the house, checking that
  the house stays clear, the field connects, and another tile is refused at
  the limit. `plot::laid_for` feeds a user-drawn grid to `Farm::of_drawn`.
  It takes separately placed objects from their variation and local position.
* In a chain, a shipped arrangement takes priority. Without one, `furnished`
  tries the first non-added module of each kind. It needs an individual
  file with a building outline and a count. The count is the positive
  full-productivity requirement if smaller than the limit or if no limit
  exists, otherwise the limit. The positions come from the viewer's block
  packing. The filter `module.folder.is_none()` excludes drawn fields before
  that placement. Previously the generic NOT DRAWN message did not say
  which input failed.

**Diagnostic change by shows (Codex desktop, Astra, Extra High), 2027-01-01.**
When the viewer finds no shipped arrangement for an Anno 117 folder module,
the chain names the module and reports that it found no field boundary in
the layouts it checked. The building and all placements remain unchanged.

The chain receives a building GUID and cfg. It does not read the user's
`layouts.txt`. Both paths use `Farm::of_drawn` and `Kind::put` translates
X and Z without changing turns, so local coordinates are compatible. But
`plot::whose` keys a saved grid by game and lowercase cfg, and `plot::laid_for`
selects the owner by cfg. Several owners can share a cfg. The key cannot
identify a particular chain stage or guarantee the same owner.

**Anno 117.** The probe called `furnished` with each owner's GUID and its
first cfg before `Site::read`. All 45 owners with a main module and a file
passed the build-mode test. Of the 24 without a matching layout, 19 returned
the house alone. Their manual trials each dragged a 20×20 rectangle from
the tile beside the house. All reached their asset limit. Counting one
successful drag per owner gives 2,010 tiles. The five others used individual
modules. The chain placed 3, 5, 3, 5 and 5 for 152012, 152107, 152256, 152257
and 152259 respectively.

| Anno 117 owner | Field | Manual tiles / limit | Chain modules | Crop GUID (pieces + fence) | Dry GUID (pieces + fence) |
| --- | --- | ---: | ---: | --- | --- |
| 23723 | Roman Celtic grapes | 100 / 100 | 0 | 23743 (52 + 14) | — |
| 2799 | Celtic barley | 120 / 120 | 0 | 2803 (15 + 0) | — |
| 151993 | Egyptian barley | 120 / 120 | 0 | 151995 (15 + 0) | 154068 (15 + 0) |
| 152142 | Egyptian flax | 120 / 120 | 0 | 152148 (15 + 0) | 154069 (15 + 0) |
| 151994 | Egyptian sesame | 100 / 100 | 0 | 151996 (25 + 0) | 154070 (25 + 0) |
| 151997 | Egyptian riverbank reed | 100 / 100 | 0 | 152002 (25 + 0) | — |
| 155404 | Egyptian riverbank barley | 80 / 80 | 0 | 155577 (5 + 0) | — |
| 155405 | Egyptian riverbank flax | 80 / 80 | 0 | 155578 (5 + 0) | — |
| 155406 | Egyptian riverbank sesame | 70 / 70 | 0 | 155579 (19 + 0) | — |
| 152141 | Greco Roman grapes | 100 / 100 | 0 | 152147 (52 + 0) | 154039 (25 + 0) |
| 152143 | Greco Roman wheat | 140 / 140 | 0 | 152146 (35 + 14) | 154056 (35 + 14) |
| 152144 | Greco Roman hemp | 80 / 80 | 0 | 152149 (5 + 0) | 154057 (5 + 0) |
| 152151 | Greco Roman oats | 80 / 80 | 0 | 152154 (5 + 0) | 153555 (5 + 0) |
| 152152 | Greco Roman lavender | 180 / 180 | 0 | 152157 (30 + 0) | 154040 (30 + 0) |
| 152153 | Greco Roman olives | 160 / 160 | 0 | 152158 (10 + 0) | 154058 (10 + 0) |
| 152145 | Greco Roman pomegranate | 160 / 160 | 0 | 152150 (10 + 0) | 154041 (10 + 0) |
| 155409 | Greco Roman riverbank oats | 60 / 60 | 0 | 155413 (30 + 0) | — |
| 155408 | Greco Roman riverbank hemp | 60 / 60 | 0 | 155575 (30 + 12) | — |
| 155407 | Greco Roman riverbank wheat | 100 / 100 | 0 | 155576 (25 + 14) | — |

The manual count is the occupied quarter count divided by four. The chain
count is the number of extra stands. A single stand can cover several tiles.

**Manual grid to scene inputs, confirmed by shows (Codex desktop, Astra,
Extra High), 2027-01-01.** The last two columns count stands after the house
for each selectable field in a second Anno 117 test. The dash means no
second dry option was exercised. Repeat the drag above for each allowed
drawn kind of the 19 owners. Before removing it, keep `plot.all()` in memory
with `keeps`, call `laid_for`, then clear that in-memory entry. Compare the
entire ordered stand list with `Farm::of_drawn` using the same grid, owner
and origin from `Ground::is_on_line` (0 on a line, otherwise 0.5 on that axis).
All 29 lists matched, including positions, turns and cfg names. No layouts
were written to disk.

* Across the 19 crop and 10 dry trials the drags covered 3,250 tiles.
  The viewer placed 583 field pieces from 88 distinct cfgs and 68 fence
  pieces from seven cfgs. Every extra stand matched exactly one of the
  module's file lists taken together or the fence list for its GUID.
  The 24 trials with zero fences had no listed fence files. Every cfg
  including each house passed `Game::has`. All `Farm::lacks` and tested
  `Module::lost` lists were empty.
* In viewer stand coordinates the 52 grape pieces for 23723 spanned centers
  X −22 to −3, Z −1.5 to 2.5, with 25 at 0° and 27 at 180°. Both wheat
  options for 152143 spanned X −21.5 to −2.5, Z 0.5 to 5. Each had 11, 6,
  9 and 9 pieces at 0°, 90°, 180° and 270°. Each of these three trials
  added 14 fence stands. All placements were finite. No two extra stands
  in one trial had identical X and Z bits. The largest deviation from
  a quarter turn was under 0.000006°.
* The ten second choices used files under `dry_field`. Eight pairs matched
  in centers and turns. Lavender 152152 matched centers but differed in
  turns. Grapes 152141 used 25 dry pieces versus 52 grape pieces on 100
  tiles. A different file choice does not prove an irrigation transition.

The comparison stops at scene inputs. Mesh loading, footprint overlaps,
heights, riverbank access, pixels and whether every owner occurs in a chain
remain unchecked. No automatic layout has been established from these trials.

**Anno 1800 controls.** Without a matching layout, the chain produced 144
grain fields for 1010262, four pastures for 1010263 and 96 hop fields for
1010264. The manual test tried each kind separately in a 41×41 scan at
quarter-tile offsets, starting at turn zero. Its main module counts agreed
in these three cases. This compares counts only. Tile positions, turns,
appearances and productivity can differ.

## S323 · Anno 117 figure visibility during a sequence

**PROVEN, confirmed 2027-01-01 by shows (Codex desktop, Astra, Extra High).**
The installed game's sequence update chooses a clock per run. The following
instruction bytes locate the selection again. The viewer does not yet use it.

1. The caller at `0x1424cec8e` (`E8 7D 7F FA FF`) passes run R to
   `0x142476c10`. The update exits if either pointer R+0x18 or R+0x10 is null.
   It takes the owner L from R+0x10 (`48 8B 59 10`) and tests L's 32-bit flags
   at `0x142476c4b` (`F7 43 44 00 10 00 00`).
2. With bit 0x1000 set, `0x142476c60` (`44 8B A0 20 03 00 00`) loads the
   32-bit counter at environment +0x320 (REAL). With the bit clear,
   `0x142476c70` (`48 8B 88 C8 3D 00 00 44 8B 61 2C`) loads the active view
   via +0x3dc8 and takes its +0x2c counter (GAME). These names follow Job 323.
   The reads alone do not establish how ordinary pause affects the counters.
3. Before advancing, `0x142476c81` (`0F 82 0E 03 00 00`) skips a counter below
   the start at R+0x28 using an unsigned comparison. `0x142476c8d`
   (`0F 8C 02 03 00 00`) skips a counter below R+0x48 using a signed comparison.
   For an initialized run the update through `0x142476cfd` (`C5 FA 11 5F 3C`)
   stores local ms = old local ms (R+0x3c) + (f32(counter as u32) −
   f32(previous as i32)) × rate (R+0x34), rounding each operation to f32.
   The first update with previous = −1 takes a separate initialization path.
4. A runtime source of the bit exists. The spawn call at `0x1424d246d`
   (`E8 FE 98 08 00`) returns a pointer. On success, after another call,
   `0x1424d2486` (`81 4F 44 00 10 00 00`) sets flags at +0x44 to
   old flags OR 0x1000. Mapping a particular figure or mounted file to L
   still requires evidence of which owner the run receives.

**MISSING in the viewer.** In `rust/app/src/figure.rs`, `played` passes
`Member::of_gates` one elapsed time and its current play offset. A scripted
gate selects the whole elapsed time for all gates of that member. Otherwise
it selects the local offset. `rust/files/src/gate.rs` passes this single
value in seconds to each `sequence::Clock::at`. The script, length, loop,
speed and raised bits in `rust/files/src/sequence.rs` carry no runtime owner
or clock selection. Script presence cannot tell which layer uses REAL.

**UNKNOWN.** Which spawned owner reaches each figure gate, when the flag
changes, how each counter is reset on seek and what ordinary pause does to
it. The window needs to supply separate GAME and REAL counters with their
start and reset events. The consumer needs the run's owner and clock choice
before applying the rate. Keep cinematic `self.lived` separate. This finding
does not classify model clips, Anno 1800 or any particular visible figure.
