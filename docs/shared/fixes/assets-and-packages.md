# Assets, files and packages (Anno 1800 + Anno 117)

Archive reading, texture and file resolving, package building, which state or variant is shown, disk writes.

Inside a section, entries are in the order they were written; a later one can correct an earlier one.

## Contents

- [Open issues](#open-issues)
- [Archives, extraction and package building](#archives-extraction-and-package-building)
- [Finding textures and owners](#finding-textures-and-owners)
- [Models that did not convert](#models-that-did-not-convert)
- [Which state and variant is shown](#which-state-and-variant-is-shown)
- [Whole-game audits](#whole-game-audits)
- [Disk writes while viewing (AGENT_PRINCIPLES 2.7, 2026-12-14)](#disk-writes-while-viewing-agent_principles-27-2026-12-14)
- [Big scenes, day and night parts, factories (2026-12-20, twenty-third pass)](#big-scenes-day-and-night-parts-factories-2026-12-20-twenty-third-pass)
- [Starting state of 117 buildings (2026-12-22)](#starting-state-of-117-buildings-2026-12-22)
- [All NPC buildings checked (2026-12-22)](#all-npc-buildings-checked-2026-12-22)
- [Hall of Fame skins without their building or ship (2026-12-22)](#hall-of-fame-skins-without-their-building-or-ship-2026-12-22)

## Open issues

- OPEN, from "Big scenes, day and night parts, factories (2026-12-20, twenty-third pass)": Blender exports hold both versions. Nothing here was compared with a game screenshot. Solved since: FILE heights, ABSOLUTE and vertex-colour-weighted terrain materials (`terrain_adapt.py`), and smoke takes the light of the studio world (`StudioLightTests`). Skinned parts: see the open entry in `ground-water-and-placement.md`.
- OPEN, from "Hall of Fame skins without their building or ship (2026-12-22)": 117 ships: Voada's torcher ship (68556) shows the first of its crew's 5 weighted models only; how the game draws one (RelativeWeight) is NOT FOUND.

## Archives, extraction and package building

- BUG FIXED - package GLBs were not reproducible: parts merged in the order conversion threads finished, so the same CFG built different bytes each time (5/10 built 1800 packages, 2/10 for 117). Merged in first-placement order now; content proven identical under both orders (node trees, geometry bytes, materials with resolved textures, skins); two full runs now byte-identical. Tests: tests/test_package_glb.py (fails on the old order).
- BUG FIXED - extract --deps silently dropped every prop of a .prp it could not read or decode (FileDBReader exception, timeout or non-zero exit, or no FileDBReader), and every dependency of an unreadable cfg: the bundle was incomplete with no warning. Each now prints a --deps warning naming the file.
- BUG FIXED - verify skipped files it could not read for hashing and could report clean (exit 0). They are now counted as "unreadable" (text, JSON, --report) and make the run not clean.
- BUG FIXED - an .rda that could not be opened (locked / no permission) was silently left out of extraction and verify; with index order the user got the misleading "maindata has no such archive". load_order now names it with the OS error.
- BUG FIXED - island XML: if the stale .xml could not be removed, a failed FileDBReader run still passed the "XML exists" check and counted as converted. Now an error.
- BUG FIXED - verify --json --hash printed a progress line before the JSON, so the output was not valid JSON. Tests: tests/test_verify_and_overwrite_report.py (14, also cover run_verify mismatch/missing/extra/unreadable and the overwrite HTML report).
- FIXED (game-data-scan.md section 5): CFG text cap 4,000,000 B truncated the 4.08 MB 117 Naukratis POI CFG (27 lights lost), now 64 MB + warning; 117 sequence names use info offset 52 or 204 (254 to 317 of 365 ids named, checked against the animation each sequence plays). Scene-marker walk over every CFG of both games: 0 exceptions.
- FIXED 2026-12-14 (anim debugger sweep, 400 random .fc per game): _read_entry stops at the 64 MB CFG cap and 1800 assets.xml is 289 MB, so the walk-speed and SequenceIDs readers missed everything past it (DLC06 wildebeest, scholars, ...). New browser._asset_xml_text reads game XMLs whole. Walk stand-ins went from 1,361 (1800) / 14,026 (117) flagged steps to 0.
- DONE (2026-12-23, `fc_codec.py` replaced the converter. Measured on every shipped .fc: 2,017 of 1800 and 1,292 of 117 read, 0 failed, all identical when written back, no SequenceIds left as raw bytes), was OPEN, from "Archives, extraction and package building" (scan §8): AnnoFCConverter fails on 31 shipped .fc files and leaves 21 SequenceIds fields as raw bytes; a Python .fc reader matches it on all the files it reads.
  - Closed later: see the FIXED (scan §8) entry on `fc_codec.py` in `blender-and-export.md`.

## Finding textures and owners

- FIXED (117 lone RDM, white roof) - sanctuary_temple_01.rdm said "No owning CFG" and drew its roof white: the mesh sits in roman/buildings/public/sanctuary/rdm/ but the CFGs that dress it are in library/modular_level_kits/{caeso,diana}_island/, outside the two parent folders the owner search scans. AssetBrowser._owner_cfg_by_name now falls back to a same-named .cfg anywhere (name index built once per entries table) and accepts it only if it spells out the full mesh path (.fbx/.rdm/_lod0); data/ beats shared/. Logged as owner/'owner cfg found by name' or 'no owner cfg'. Test: tests/test_owner_cfg_by_name.py. A second fallback, AssetBrowser._cfg_reference_index (mesh stem -> data/ CFGs whose <FileName> names it, built once, ~1 s for 12.7k 117 CFGs), finds differently named owners in other trees (camels well_water_02 -> props well_egypt_01.cfg, sons_of_cacus shield -> cavalry CFG); shared animation clips are skipped on purpose. 117 sample of 600 lone RDMs: 508 -> 518 with an owner; the 13 still without are all library/animations clips, the 69 others are named by no CFG at all (orphan LODs such as kontor_02_ground, celtic_cloak_maker_03).
- FIXED (117 orphan mesh all white) - random lone-RDM sweep (seed 31, 9 meshes): celtic_auroch_ranch_module_01.rdm (no CFG names it; the game uses marsh_aurochs_module_01.cfg) drew white. Its materials are max copy names (Roof3, Wall2, Wood3) and the folder's maps are roof_diff_0/wall_diff_0/wood_diff_0; _local_material_diffuses only tried the exact token. New weaker match AssetBrowser._numbered_material_diffuse drops the trailing number (exact names still win). Verified in the viewer: wood and wall textured. Test: tests/test_numbered_material_names.py. The other 8 of the sweep were correct (an RDM whose owner CFG has several parts opens that whole package by design: lounger_01 -> bathing milk building).
- FIXED (texture names with spaces never resolved) - 41 117 refs (e.g. 'red mud_diff.psd', 'egypt_material _49_statue_06_diff.tga'); the build ships them as red_mud_diff_0.dds / egypt_material_49_..._0.dds. GameArchive._pick_space_free_name: a space becomes '_' or goes beside an existing underscore; reported as 'space in source name'. 7 of the 20 unique files ship that way; the rest are absent from the game.
- FIXED (crash, introduced earlier the same day) - GameArchive._pick_space_free_name rewrote spaces only in the file name but recursed on any path with a space: four 1800 cdlc12 refs ('.../dummy/laura/cdlc12_for data/maps/grass_02_norm.psd' in grass_system, hiking_path, signs, tent_small) hit RecursionError. Now the rule only runs when the file name itself holds a space. Found by the 1800 control rescan; test in tests/test_splat_ground.py.
- FIXED (Roman forum textures under roman_celtic/ never loaded) - GameArchive._pick_sibling_culture (117 only): a ref whose culture folder (roman, celtic, roman_celtic, egypt, roman_egypt) does not ship it takes the same sub-path from the one other culture that does; two cultures shipping it is never guessed. Whole-game rescan: 8 117 refs change, all 'ambiguous basename match' (unloaded) -> the roman/buildings/public/forum textures; 1800: 0 changes.
- DECIDED AGAINST (old 1800 -> 117 folder map) - measured on the whole game: a prefix map (grass -> library/props/decoration/plants, wildlife -> wildlife/_old, ...) gives the same file as the basename guess for 293 of 448 guessed files, rescues none of the 408 missing, and would change 14 picks with no evidence it is right (units/wildlife/elephant exists in both library/wildlife/elephant and wildlife/_old/elephant). The basename guess stays. Also: the scan's own path join had inflated the guessed count - the app's _resolve_blender_ref already strips D:/Projects/Anno8/Game/ and ../ authoring paths (66 refs). test_data/dummy/<artist>/ refs are left to the guess: where it fires it lands on the same model's shipped texture.
- REVIEWED (roman_celtic forum trace, 28 warnings) - 24 are the sibling-culture picks (unverified fallback, as designed). FIXED: health check flagged water as UNTEXTURED; model_water.fx / model_glass.fx have no diffuse by design, so 'liquid' and 'glass' are skipped. IMPROVED: DEGENERATE now names the worst materials (forum: statue_horse 1720, fountain statues 1137 + 233 - half-float (P4h) sculpt triangles that round to zero area in the shipped data; harmless, not a decode bug). IMPROVED: the CFG/RDM material count mismatch log lists cfg_names and glb_names. The forum one is stale game data: shared/base/graphics/roman_celtic/.../forum_01.cfg (shared/ only) lists 5 materials written for another mesh, while every other CFG using public_roman_forum_front.rdm lists its 4 RDM materials in order; pairing stays positional as in the engine. Note: all 8 refs rescued by the sibling-culture rule come from this one stale CFG.
- FIXED (scan §8): an asset whose variation CFGs are shared with other assets listed only its own (Tropical Forest showed the bare variation 0); shared variations are now listed under it too.

## Models that did not convert

- FIXED (game-data-scan.md section 7): rdm4 audit over all 76,285 RDMs, re-run through the app's path: every animation parses; 117 Egypt ship_01 (5 LODs, empty skeleton record) and the two 117 UI placeholders (other exporter layout) now convert; only the damaged, unused celtic reed_02.rdm is left. 1800 Billboards are all empty (nothing to draw). Unnamed sequence ids now show the animation they play (1800: 20,945 of 27,767).
- FIXED (scan §8): model references never take the CFG's `.bfg`; LOD fallback looks in `rdm/` and to the nearest shipped level.
- FIXED (user: "Yes, fix those", the 1800 meshes the audit said rdm4 cannot convert): the 39 "Expected 1 element of type RdmBlobToJoint but got N" meshes (harbor_14_04, roller-coaster carts, pumpkin lift, scenario markers, fertilizer tractor, mining_colony01_03_animated, riot chairs, stilts, paperboy, chimney sweeper, physician bike) were an audit artefact: audit_rdm_categories ran bare rdm4, while the app splits such files per mesh and merges them (rdm_multimesh). Through the app path all 39 convert with one merged skin and every primitive skinned (e.g. harbor_14_04_lod0: 20 primitives, 54,269 vertices, 11 joints). The audit now converts the app's way. The one real failure: the 1800 elephant (elephant_lod0..2), whose trunk joints are named "Rüßel_*" in Latin-1, so rdm4 stopped with Utf8Error and the elephant was never drawn. rdm_multimesh.utf8_joint_names re-encodes such joint names as UTF-8 (new string block, NAME pointer moved). All 3 LODs convert (44 joints); the idle clips' tracks (rdm_animation reads names with a Latin-1 fallback) match 44 of 45 tracks, trunk included. 1800 rdm-convert failures among referenced meshes: 39 + 1 -> 0. Test: tests/test_rdm_multimesh.py (Utf8JointNameTests).
- DONE (closed 2026-12-15, a gap in the game data), was OPEN (audit): 117 coliseum_crowd.cfg fails to build ("no convertible .rdm models").
  - Closed later: see the CLOSED 2026-12-15 entry in this file (game-data gap).
- CLOSED (game-data gap): 117 coliseum_crowd.cfg names six fp_retextured_units resident .rdm files that no 117 archive ships. The viewer now says so (package_debug.unshipped_models_reason) instead of "no convertible .rdm models".
- CLOSED 2026-12-15 (was OPEN "117 coliseum_crowd.cfg fails to build"): game-data gap, not a viewer bug. data/base/graphics/roman/buildings/wonders/coliseum/coliseum_crowd.cfg names 6 resident meshes under .../residents/fp_retextured_units/ (roman tier1 m_01/m_02/f_01, celtic tier1 m_01/f_01/muscular m_01); no file under fp_retextured_units ships in any 117 archive and none of the 6 base names exists elsewhere. 192 of the CFG's 220 FileName entries (mostly animations) do ship. No assets.xml/config XML and no .cfg/.prp/.ifo/.fc/.cf7 references coliseum_crowd, so the game never loads it. The browser's message already says so ("none of this CFG's 6 model file(s) ship in the game archives").

## Which state and variant is shown

- BUG FIXED (user screenshot) - the 1800 airship package showed two airships: its 'destruction model' and 'destruction model start' hulls (COLOR_TRANSFORM, alpha 0 except in the destruction sequence) were placed over the intact ship. The package walk now applies the engine's part visibility under the playing sequence (anno-editor playback.rs / ColorStates::pick): a VISIBILITY_TRANSFORM part shows only while the playing sequence raises one of its bits (ignored when no sequence plays), and a COLOR_TRANSFORM state with alpha 0 hides the part. Hidden parts get component status 'HIDDEN by sequence: <reason>' and a trace row. Picking a sequence in the viewer rebuilds with that sequence's parts (the package cache key already includes the pick). If hiding would leave a package empty (quest crowds, turrets waiting for a quest trigger) every part is shown with a 'SHOWN:' trace note. Scope on 2,500 random CFGs: 1800 119 packages / 173 parts hidden, 117 74 / 155. Tests: tests/test_sequence_visibility.py (9).
- FIXED (user: "why animations that ships are damaged on the default"): big_colony01_01 drew its dark hull smoke (smoke_ship_damage.rdp). Its entries carry DAMAGE_TRANSFORM 120..200 with scale 0 -> 1.7, which nothing read. The rule (anno-editor formats Damage, playback DAMAGE = 0): the scale holds StartScale up to StartDamage, then moves to EndScale at EndDamage; the viewer shows damage 0. cfg_text.damage_scale / damage_hidden_reason turn off 534 PARTICLE, 25 FILE (effect CFGs such as pyro_ship_03's ship_fire.cfg) and 21 LIGHT entries on undamaged objects. 28 pyro_ship_03 particles draw at 0.2 scale, about their own origin.
- FIXED (user: "why flags are staying on destructions"): the Clipper's flags are FILE entries with VISIBILITY_TRANSFORM 64, and its death sequence 1005 raises 69632. MODEL blocks got model_hidden_reason; child FILE/PROP entries never did. They now do (status "HIDDEN by sequence"), unless the timeline gates them per frame.
- FIXED (user: "why its always shows destroyed and or burning", Harbor main 01): parts gated on the placed state 0x8000000 or its ruin twins 0x10000000 / 0x2000000 (burned decals, rubble, burned_metal) were all drawn at once when no sequence raised bits: playing_conditions returned None and VISIBILITY gates were skipped. Island placements store Mesh/Conditions 134217728 on all 29,124 that have it (docs ANNO1800-07-ISLAND-DOCUMENTS.md; IslandEditor ParticleGate ORs it with the sequence bits). cfg_text.placed_state now raises 0x8000000 in every playing sequence, and gives CFGs that play nothing but carry such gates a still placed-state sequence (id -1); condition_sequence also falls back to an idle/work/0 sequence that raises nothing (harbor_main_01 plays 0). 1800 CFGs still drawing gated parts with no playing sequence: 233 -> 76 (left: 0x4000000 irrigation channels x71 and a few others, unchanged). Tests: tests/test_terrain_cutout_decals.py, tests/test_sequence_visibility.py.
- FIXED (user: "TURRETS ARE MISSING AND ITS SMOKING LIKE ITS GOT DAMAGED", 1800 Battle cruiser): (1) turrets are not in a ship's CFG: assets.xml lists them under Attacker/Turrets/Item/TurretCfg and the .ifo holds turret_<n> dummies (engine groups dummies by name minus trailing digits/_, IslandEditor-Old ANNO1800-FILE-TYPE-ENGINE-MAP.md). The asset index now records "turrets" (cache asset-guid-v3), and the package walk mounts the i-th TurretCfg on the i-th turret dummy (app/turret_mounts.py; pairing INFERRED, counts agree on all 39 1800 CFGs with turrets, 0 short). When several assets share a CFG (battle_cruiser.cfg is reused by a campaign pyro ship) the turret list in the CFG's own folder wins. (2) The floating boards around the hull were a PROPCONTAINER whose own COLOR_TRANSFORM (alpha 0 under 64/256, shown by the sinking sequence) was dropped when containers were split into PROPs; the container header now gates its PROPs, like IslandEditor ParticleGate. The funnel smoke is the game's idle smoke (sequence 1000 raises 64 -> smoke_light_small_01_loop); damage smoke stays off (DAMAGE_TRANSFORM). Test: tests/test_ship_turrets_and_containers.py.
- PROVEN (DeepSeek, 2026-12-26; E45 `mounts.rs` turrets, installed Anno 1800 exe; order closed 2026-12-26): the game pairs the asset's turrets with
  the hull's dummies by **index in order**, not by comparing numbers. `rdgs::CPropertyAttacker::CreateTurrets`
  (`0x140cff840`) takes the attacker data `[attacker+8]` (`[+8]` count, `[+0x30]` object-info/variation pointer) [WRONG wording, 2026-12-27 (job 73): `[attacker+8]` is the owner `CGameObject` (`0x140cff9ac mov rdx,[r14+8]`); `[owner+8]` is the ship asset GUID (`0x140cff9b0 mov r12d,[rdx+8]`, not a count), `[owner+0x30]` the hull variation/object-info pointer (`0x140cff9b4 mov r15,[rdx+30h]`, skin-dependent).] and calls
  `0x1418e69f0` (`0x140cffa92`); that function asks the dummy list for the name family `"turret"` (`0x14519f2b8`, 6 chars,
  string view passed to dummy query `0x140cac9e0` at `0x1418e6a72`), gets the turret vector from `0x14200de90` (at
  `+0x30..+0x38`, 0x10-byte entries), caps the count to the smaller of asset turret count and dummy count
  (`0x1418e6ab7 cmp ecx,ebx; cmovl ebx,ecx`), and its loop `0x1418e6b00..0x1418e6e35` walks turret entry `i` (stride
  `0x10`) and dummy output entry `i` (stride `0x2C`; previous note had these swapped) together with no name/number/id
  check inside. Excess turrets are never visited; excess dummies stay unused; either count 0 skips the loop.
  **Order of dummies:** `0x140cac9e0` arg5 = 0 (`0x1418e6a5d`) selects the unsorted path (`0x140caca50 je 0x140caccce`),
  returning the group vector built by `0x140cac0e0`: first `.fc` tree dummies (`0x140cae1c0`: node's dummies `+0x38`
  then children `+0x20` depth-first), then `.ifo` `<Dummy>` entries in document order (`+0x2b0` vector via
  `0x140cabe00`); key is the dummy name with trailing `"0123456789_"` cut (`0x1400559e0`), lookup exact bytes/case
  (`0x140cba710` FNV-1a, `0x140cd6180`, compare `0x1443d8d00`). The viewer currently uses only `.ifo` order and picks
  among assets sharing a CFG by most turrets in the folder; the engine uses the placed asset's own data. — confirmed 2026-12-27 (job 73, raw `code` in today's Anno1800.exe: `0x1418e6a3e lea rax,[0x14519f2b8]` "turret", `0x1418e6a4a` length 6, `0x1418e6a72 call 0x140cac9e0`; cap `0x1418e6ab7 3B CB cmp ecx,ebx / 0x1418e6abb 0F 4C D9 cmovl ebx,ecx`; loop increments `0x1418e6e14 add r14,10h`, `0x1418e6e1f add [rbp+4A8h],2Ch`; group builders `0x140cac0e0`, `0x140cae1c0`, `0x140cabe00`, strip set `0x145112a00` "0123456789_" at `0x140cabe48`/`0x140cae232`; shipped `battle_cruiser.ifo` dummies `turret_0..2` at lines 99/118/137, names and document order coincide).
- FIXED 2026-12-27 (user: "check ships and everything what relate to guns. its missing guns"; the object: 1800
  "AnnoversatySkin Type01 Cruiser"). **Anno 1800:** 56 `.cfg` files belong to an asset with turrets; 39 showed them and 17 more do
  now (3 airship platforms, counted as missing at first, have an empty list of their own, so they have none). The 17: 13 looks of a ship or a harbour house (assets of
  the template `Skin`: only another hull, listed in the ship's `Object/Skins/SkinList`) and 4 defences that have their
  turrets from their base asset (`BaseAssetGUID`): `harbor_04_colony01`, `harbor_06_colony01`, `harbor_05_nodecal_02`,
  `flak_cannon_tower_platform_south_america_no_decal`. A look has the turrets of the first ship of assets.xml that lists
  it: several list the same one, and a file does not say which is meant. INFERRED: that the game does not change the turrets for
  a look; the folders of 2070 and eoy21 have turret files of their own that no asset names. `rust/files/src/turrets_1800.rs`.
  **Anno 117:** the weapons and soldiers on buildings (`Unit/Actor/SingleUnitActor/PreConfiguredElements`, read by the game at
  `0x14282abd0` and `0x14282a790`: the element, its dummy, `AlwaysHide`) were not read at all: 14 `.cfg`, now all show them (at the two gates of walls on the file that has `UseForUnitPlacement`, their own is empty).
  5 of these (towers and gates of walls) have `HidesElementsWhenOutOfCombat`: the game shows theirs only in a fight; we show
  them and say so (user: "Yes, show them"). Those with `AlwaysHide` (villas) are not shown. The ships have their weapons as modules:
  71 ships on their hulls, no weapon without a model or a place; 2 (91320, 91321) have archers and no place for them.
  `rust/files/src/elements_117.rs`.
- FIXED 2026-12-13: roman_tower_02 drew a lone wreck piece on the ground in front of it. 117 wall pieces gate every part on gameplay state bits: intact parts need 32 (torches 32|64 or 32|64|128), the three die_* wreck stages need 64, 128, 256 alone. The empty-package fallback dropped visibility altogether, so the wrecks showed with the intact tower. It now first raises only the lowest bit the hidden parts need (cfg_text.fallback_state) and falls back to "show all" only if that is still empty. Sweep (117: 900 random CFGs + every wall/tower): 6 packages hit the fallback (roman_tower_01/02/wood_01, roman_wall_14/28_straight, roman_wall_wood_t); each drops exactly its 3 die_* parts, nothing else. 1800 (900 random CFGs): 10 fallback packages (quest crowds, pigeons, steam carriage), all unchanged: their parts' visibility gates fail at the lowest needed bit as well, so they still show every part. Tests: tests/test_sequence_visibility.py FallbackStateTests.
- FIXED 2026-12-13 (audit sweep, 117): walls/ornaments that play no sequence drew the intact piece (Conditions 32) and its wreck stages (die_* 64/128/256, ruin stone_heap 256) together: with no sequence raised was None, so no VISIBILITY gate applied. The walk now raises cfg_text.fallback_state of the CFG's gates for a 117 CFG that plays nothing. roman_wall_t: 4 -> 1 part. Sweep of 600 random 117 CFGs: 4 change, each loses only a 256-gated stone_heap (wall_01_y, wall_t, wall_01_28_straight, garden_wall_v5_40_straight). About 107 117 CFGs have this shape (audit count by name).
- DONE (solved 2026-12-14, see `animation-and-feedback.md`, "inherited feedback actor GUIDs"), was OPEN (audit): 1800 GUIDs 102433 / 102434 (production_worker_free_area*) have an empty <Object/> and inherit Variations via BaseAssetGUID 1000155 / 101623; _variations_by_guid does not follow BaseAssetGUID, so 16 actors are skipped ("has no model CFG"). 117 skips (GUIDs 28573, 30397, 117775) are absent from assets.xml: correct.
  - Closed later: see the FIXED 2026-12-14 entry on inherited feedback actor GUIDs in `animation-and-feedback.md`.

## Everything the game puts on an object: the list (F0b, begun 2026-12-27)

User: "everything whats missing needs to be added not just guns . make it complete". The tags of each game's `assets.xml` that
name a `.cfg` to draw or play, or an asset that has one, without quests, texts, menus and maps. What only the TEMPLATE of an asset says
was not counted at first (found 2026-12-27, evening): guns, weapons and ruins count it now. Of the other rows
only the ground under a building has it too (templates `BridgeBuilding` and `HarborOrnament`), so its 165 can be more. "Assets": those that say it
themselves, and with those that have it from their base asset. "Objects": the different first `.cfg` of all of these (looks of a
skin are not among them, a skin has no tags of its own). "Nobody": no Rust source of ours names the tag (searched 2026-12-27), so all its
objects are shown without it. What a `.cfg` itself has on it (its props, effects, lights, sails, flags, animations) is read from the
`.cfg` and is not in this list. NOT CHECKED YET: tags that name no file and no asset but switch something on (a logo, a goods
pile), and the row marked "not counted".

**Anno 1800**

| tag | assets (with base) | objects | show nothing of it | example | state |
|---|---|---|---|---|---|
| `Blocking/GroundDecalAsset`: the quay or street under it | 262 (267) | 165 | 165 | `production_colony03_01` | OPEN: decode job (reader `0x142077100`, `+0x1c`); an asset `Street` with a map of tiles |
| `FeedbackController`: people, animals, carts at work | 764 (770) | 611 | see below | `canalbridge_01` | READ: who comes stands in the `.fc` beside the `.cfg` (`files/src/people/`) |
| `Attackable/IslandWarFlag`: the flag of war | 74 (130) | 97 | 97 | `production_colony03_01` | OPEN: only in war; it is `war_flag_01.cfg` (102303, 102307, 102308), its place is not in the files | [DONE job 81: see "Anno 1800: the flag of war on a building (job 81)" below.]
| `Trailer/TrailerEndPartCfgVariations`, `TrailerMiddlePart…`: the wagon behind | 80 (92), 2 | 78 | 78 | `animal_handler_01_front` | OPEN: decode job, how far behind |
| `Attacker/Turrets/TurretCfg`: guns | 81 (126) | 56 with skins | 17 before, 0 now | `battle_cruiser_2070_01` | DONE; 3 airship platforms, counted here before, have an empty list of their own |
| `ModuleOwner/AdditionalModule` | 41 | 38 | - | `production_colony02_01` | an object of its own, beside it |
| `Attackable/RuinSmokeParticles`, `HasRuinState` | 19 (21), the others by their template | 146 smoke, 636 leave a ruin | 146 | `production_colony03_01` | READ by `files/src/ruins.rs` (`0x140cf46f3` confirmed 2026-12-27); nobody shows it yet. 95 of the 636 look different as a ruin: something in their `.cfg` waits for the bit that the game raises then (`Ruin` of `RenderConditionIDs`, `0x140cf05f0`) |
| `WorkAreaPath/AreaPathConfig`: the rails of a mine | 13 | 13 | 13 | `mining_colony03_slot_01` | OPEN: decode job, along which path (reader `0x14212a8a0`, `+0x10`); 3 of them are water channels |
| `FreeAreaProductivity/AdditionalTreeProp` | 5 | 5 | - | `tree_planter_cherry` | not on it: beside the trees of its area (`gameplay/free-area.md`, a lead) |
| `FloorStackOwner/…/FloorCFG`, `RoofCFG`: storeys of skyscrapers | 8 | 2 | 2 | `residence_tier04_01_01` | OPEN: decode job, how they are stacked |
| `Attacker/MuzzleEffectAssets`, `Attackable/ExplosionEffects` | 73 (203), 71 (125) | 53, 91 | - | `flagship_01` | only while it shoots or breaks: the shows |
| `Street/CfgAdditionAtlas` | 12 | none | - | irrigation channels | streets are not objects of the list |
| `VisualEffectWhenActive` | 6 | none | - | item 191970 | of items, not of an object |

**Anno 117**

| tag | assets (with base) | objects | show nothing of it | example | state |
|---|---|---|---|---|---|
| `FeedbackController`: people, animals, carts at work | 211 (218) | 157 | see below | `food_cheese_no_marsh` | READ: the `.fc` beside the `.cfg` |
| `Health/RuinSmokeParticles`, `RuinStateConfig/CustomRuinStateCfg` | 67, 30 | 47, 19 | 47, 19 | `celtic_townhall` | READ by `files/src/ruins.rs`: 46 smoke (one has a `Max` of 0 or files that are not there), 19 have the file of their own (`0x1437b1ecf` confirmed 2026-12-27); nobody shows it yet |
| `SingleUnitActor/PreConfiguredElements`: weapons, archers | 30 (44) | 15 with somebody not always hidden, `procurator_kontor_01` by its template | 15 before, 0 now | `kontor_01`, `roman_gate` | DONE |
| `Trailer/TrailerEndPartCfgVariations`: the wagon behind | 19 (20) | 16 | 16 | `celtic_donkey_cart_01_front` | OPEN: decode job |
| `ThirdPersonCharacter/SpawnedPhysicObject`: not a part | 16 | 16 | - | `voada_ship_torchers_04_f_lean` | CLOSED: pots, cats, trees, jellyfish, an arrow, an axe, with a size for the physics: thrown into the world (INFERRED from the files) |
| `ShipModuleOwner`, `ShipRenderConfiguration`: hull, sails, weapons, crew | 46 (73) | 71 ships on 4 hulls | 0 | `ship_hull_slots_04` | DONE before; 2 ships (91320, 91321) have archers and no place |
| `CompositeUnitActor`: a troop, its banner, its camp | 12 kinds | none | all 12 | Troop Roman Legionary, 44 soldiers | OPEN: decode job, how they stand; a troop has no `.cfg`, so it is not in the list either |
| `MeshGraphStyle/AdditionalConfigs`: the gate in a wall | 9 (14) | 2 | 2 | `gate_stone_empty` | OPEN: decode job; the gate itself, `roman_gate`, is shown |
| `VisualEffectConfig`, by the MetaTags of dummies | 16 | not counted | not counted | the volcano | read by `files/src/phases.rs` |

**People, animals and carts at work, counted by our program** (`people::counted::who_shows_nobody`, 2026-12-27; the state that the
game shows first; the dice at seed 1, the files in the order of their names; another seed gives a few more or less):

| | Anno 1800 | Anno 117 |
|---|---|---|
| `.cfg` with a `.fc` beside it | 2,015 | 1,283 |
| show somebody | 1,467 | 1,194 |
| show nobody: the `.fc` names nobody (only sequences of the object itself, or places) | 382 | 80 |
| show nobody now, somebody in another state (the player bar has the states) | 58 | 2 |
| show nobody: its entries say "never" for every state we asked | 54 | 7 |
| show nobody: the dice left them out this time (`CreateChance`), some also "never" | 53 | 0 |
| show nobody, no reason told | 1 (`balloonarch_v3`) | 0 |
| `.fc` that cannot be read | 0 | 0 |

Of the objects whose asset says something in `FeedbackController`, 133 of 611 and 36 of 157 have no `.fc` beside their `.cfg`, so nobody
is there; whether the game has another source for these was not looked up. Whether everybody a `.fc` names is shown was not counted.

## Whole-game audits

- CHECKED, not bugs: eoy21 FishPond white bridge (unshipped dev texture), Simplelife tractor holes (engine alpha test 0.3), Heavy 06 idle.
- AUDIT 2026-12-10 (user: "investigate all game ... make sure all assets are loading"), 1800, app resolver (logs/audit-deps-app-1800.txt, audit-effects-1800.txt, audit-sequences-1800.txt): 7927 CFGs, 259,211 refs, 88 unique references with no shipped file (38 rdm, 17 rdp, 10 prp, 22 textures, 1 cfg: game data names test_data/ or removed files), 31 name/folder-guess picks, 0 BFG. rdm4 cannot convert 18 files with several RdmBlobToJoint blocks (pumpkin_lift_lod0, scenario_marker_01 and their clips, harvester/fertilizer clips). Effects: 307/307 rdp parse, 2707 emitters load; 22 refractive/wave/churn materials drawn as nothing; 21 entries name an unshipped rdp. Sequences: 31,416 of 32,306 clip elements drive their mesh; 877 AnimationID out of range (to check against the engine), 3 clips name test_data/. assets.xml: 70 Filename/23 Cfg/2 CfgVariation cfg refs and 6 prp refs point at files the game does not ship (e.g. irrigation_channel_unsupported_01.cfg).

## Disk writes while viewing (AGENT_PRINCIPLES 2.7, 2026-12-14)

User rule: extract only when the user asks or for Blender.

Closed 2026-12-14: opening a building or a model in the viewer writes nothing.
- Parts convert in memory: `rdm_mesh.py` (port of anno-editor `formats/src/rdm.rs`: every Meta record, skeleton parts, sixteen-influence skins) and `rdm_glb.py` (the GLB laid out as rdm4 writes it), then `glb_materials.patch_glb_document`. `_convert_rdm_in_memory` and the standalone `_load_mesh` use it; `_build_cfg_package_glb(cfg, None)` returns the package's bytes and `GlbModel` reads bytes.
- Checked against rdm4's own GLB (app split/merge path, run in a deleted temp folder) on random samples: 1800 416 files, 408/408 static and 48/48 skinned agree (20 multi-Meta files); 117 465 files, 462/462 static and 46/46 skinned agree (70 multi-Meta files). Agreement: positions and UVs exact, normals and tangents within 1.2e-7, skin weights per joint name within 5e-8, joint nodes within 3e-5 (translation) and 1e-7 (rotation). Known, intended differences: rdm4 writes every tangent w as +1 (kept so), orders a multi-Meta file's primitives with its widest-material record first (file order here), and writes sixteen influences as four weight sets (the four heaviest here, normalised).
- DDS: Pillow 13 decodes every common game format (BC1, BC4, BC7, DXT5); `dds_packed.decode_uncompressed` adds the two it rejects (117 `*.exr.dds` half-float RGBA, SMAA's R8G8). The viewer no longer passes texconv anywhere; texconv stays for Extract `--convert-to` and Blender.
- The persistent part cache (`rdm-glb-v2`, `part_cache.py`) is removed: cold in-memory builds are as fast as rdm4 was (1800 agriculture_01 3.3 s vs 3.7 s, cultural_01_main 0.8 vs 0.9; 117 chemical_celtic_green 6.8 vs 7.5, lighthouse_egypt_01 7.9 vs 8.3, horse_market 5.9 vs 6.1). Base colour PNGs are shared in memory across a package's parts (`_DIFFUSE_PNGS`). The GUI's clear-cache action still deletes old `rdm-glb-v2` folders.
- Verified headless (an audit hook on the process plus snapshots of `%TEMP%` and `%LOCALAPPDATA%\anno-rda-extract`) over five 1800 and six 117 buildings, cold and warm: no writes besides `logs/debug.log`.

Still written, not by viewing a part:
- `browser-cache/<fingerprint>.pkl` (archive index) when the archives are scanned, and `cache/archive-files-*.json` at install detection.
- `browser-cache/asset-guid-v4-*.pkl` (1.8 MB, assets.xml GUID index), once per game version, the first time a CFG's GUID links are looked up (also after a package build).
- Binary `.prp` decoding through FileDBReader (temp folder): neither game ships a binary prop (1800: 3,405 XML, 117: none).
- Blender and Export paths (rdm4, texconv, `texture-cache-v1`), as the rule allows.
- Agent sweep scripts wrote ~640 GB of package builds to %TEMP% (pkg-*, aa-*, v-*, rig-*) and never deleted them; all removed 2026-12-14.

## Big scenes, day and night parts, factories (2026-12-20, twenty-third pass)

User reports) and the ambient views.

- CHANGED: parts of a package share their textures (`shared_parts.py`). 1800 `harbor_03` peaked at 11.0 GB, now 3.9 to 4.7; four merged packages are byte-identical to before.
- CHANGED: joint limit 262,144, and identical skeletons in the same pose are computed once. 117 `coliseum_no_event` (29,649 joints) now moves: pose 160 to 57 ms, about 150 ms a frame, about 12.5 GB at its peak.
- ADDED: parts of one time of day show only then, and parts a sequence fades do fade. PROVEN 1800: VISIBILITY_TRANSFORM reader `0x141ccb370`, runtime `0x141ccb080`; DAYNIGHT runtime `0x141c9c400` (FadeTime +0x20, random offset +0x24, TimeSlice +0x25: 0 to 2 night, 3 to 5 day). 117 mode 4 is not decoded and no file uses it. `toggled_bits` corrected: the default sequence changes in 25 (1800) and 17 (117) CFGs.
- FIXED (1800 `heavy_07`: crates in the air). PROVEN, shipped shaders: a material with `ADJUST_TO_TERRAIN_HEIGHT` moves by terrain height minus the object's height (`functions_terrain.fxh` AdjustToTerrainHeight, `model_base.fxh:485`). `terrain_adapt.py` takes the MODEL entry's own height back on the viewer's flat ground. 399 raised MODEL entries in 1800 and 18 in 117 have such a material.
- FIXED (1800 `factory_01`, `heavy_08`: no smoke): an object whose own model does not move got its idle sequence, which keeps the smoke clear. It now gets its work sequence, as moving ones did. The choice is the viewer's. 435 CFGs with effects in 1800 and 499 in 117 have both sequences and play work. Parts hidden by the switch (8 and 22): in the six files read, each is the idle twin of a part that shows.
- FIXED (1800 `heavy_06`, `heavy_08`: black boxes): a map was bound although its material switches it off. PROVEN: `InitPbr` (`functions_pbr.fxh`, both games) samples `cModelMetallicTex` only under `METALLIC_TEX_ENABLED`, else metallic 0 and occlusion 1. Same for `NORMAL_ENABLED` and `SEPARATE_AO_TEXTURE`. 9,349 CFG materials and 397 PRP files in 1800 and 16,712 CFG materials in 117 name a metal map that is off.
- FIXED (figures outside the plot): `build_timeline` stored the start angle negated, so an actor that starts turned walked its path rotated about its start and faced the wrong way. A turn's `TurnAngleF` is added, not subtracted (`0x144031da0`). CHECKED: 15 figures and boxes left the plot of `factory_01`, `heavy_06`, `heavy_07` and `heavy_08` before, 0 after (two minutes, every 2 s). Of 2,424 first walks from a turned start, the file's angle is within 29 degrees of the walk in 1,170, the negated one in 213.
- AMBIENT VIEWS: all nine checked on four 1800 factories and 117 `food_bakery`: no black or clipped areas, effects drawn in each. The stored light tables match Blender's world images. FIXED: the preview's key light was as strong at night as by day; sunrise's light went below zero in 2% of directions; smoke ignored the studio light and shone white at night. How strong those lights are is the viewer's choice.
- TESTS: `test_shared_parts`, `test_shared_poses`, `test_day_night_and_fades`, `test_terrain_adapt`, additions to `test_feedback_actors`. Full suite 1,735 tests OK.

## Starting state of 117 buildings (2026-12-22)

- Cause: 117 packages open `shared/` CFGs, `assets.xml` names their `data/` source. `_cfg_guids` looked only for the
  exact path, so 694 of 711 shared CFGs with feedback had no asset and always started in Work.
- Fixed: `_asset_records` is the one lookup that knows both names (GUIDs, ground limits, metadata, summary).
- Measured over 1,283 CFGs with an `.fc`: two starting states change, Work to Default: `music_hall_01` (174719) and
  `hippodrome` (152714). Real packages: both open in Default with 7 and 701 actors; perfumed oil stays in Work.
- PROVEN in the analysed copy (addresses 0x3880 lower than the installed game's): no running race returns "not
  working" (`0x143721aad`), so does the byte the MusicHall branch tests (`0x143721b19`, cleared by its constructor
  `0x142ff3ee0`). That this byte means "music on" is INFERRED.
- Fixed: the State picker kept the first state ever recorded for a package or scene. The record now starts empty with
  each build and goes with the kept model.
- ASSUMPTION KEPT: a repair crane (38383, 41581, 179571) shows Work, as if it had a ship. The program shows Default
  when two pointers of its RepairCrane property are equal (`0x143721997`); that this means "no ship" is INFERRED.
- FIXED, same `shared/`/`data/` cause (2026-12-22): sequence sounds were queued twice when a harbour crane was opened by
  its `data/` CFG or in a scene (`sequence_sounds._add_cfg`; a feedback actor's own file stays under its own name); a
  search that shows only `shared/` CFGs missed the variation rows of 14 leads; the motion debug report did not mark 29
  feedback actors in 16 CFGs (`package_motion.add_owner`); a `shared/` CFG now finds the `.ifo` beside its `data/` source.
- Checked: three cranes give 4, 1 and 4 cues; a scene of crane_large_01 and kontor_03 gives 10; 34 rows for the 14
  leads; 29 of 29 actor rows.
- FIXED (2026-12-22): the animation debug report of a package opened by its `data/` name used another random seed than
  the viewer; `feedback_sources_117.plan` now seeds from the `shared/` name for both. An asset added to a scene under
  both names counted as two (double sounds, a drag moved the wrong copy); `_scene_name` gives a scene one name per
  asset, also for saved scenes. Checked on bardic_hall_01 and harbor_repair_crane.

## All NPC buildings checked (2026-12-22)

User: "invistigate all NPC buildings make sure they are all properly fully dysplayed".

- SCOPE: every CFG an NPC asset names or its folder holds: 1,074 in 1800, 1,888 in 117. Each was collected with all its
  parts, before and after the fixes: no error, no new missing part.
- FIXED (people and parts that share a mesh): a CFG may list one mesh several times, each entry with its own clips and
  materials. The app looked both up by the mesh file, so every twin got the first entry's. COUNTED: another clip in 129
  CFGs of 1800 and 6 of 117 (the two gunners of harbor_04/05_turret), other materials in 203 and 10 (Ketema's palace, a
  gunner in white). A placed part now carries its entry's number (node extra `annoModel`), the ModelID a sequence names,
  and a twin that looks different is converted for itself (`model_twins.py`).
- DECALS OBEY THEIR STEPS (the rule itself was added by another session the same evening). PROVEN: 1800 `0x141c9d590` runs
  slot 26 of every step and skips the decal when one fails; 117 `0x142323ff0`. It hid the white sheet on Voada's villa
  (voada_celtic_townhall). No shipped decal switches while its default sequence plays.
- PLAIN REASONS for an empty view: the baked copy the 117 engine opens ships empty (4 of 6,687: bath_pool_modular_05,
  ruin_15, tree_oak_02_a_ancient, symbol_celtic_01); none of the parts a CFG places ship (wreck_small_01: 131).
- NOT IN THE GAME'S FILES, so they stay as they are:
  - 1800: 23 CFGs place nothing (groups without a `.fc`, lights or effects only, 3rd_party_08_kontor_platform's model).
  - 117: the folders temple_landoflions_reuse and fortress_landoflions_reuse, parts of stone_henge_questline (about 37
    CFGs, nearly all used by no asset), the sign of Voada's smithy; onager and scorpion markers hold only a platform.
- PICTURES: the 40 (1800) and 66 (117) main buildings and the 340 largest other pieces, after the fixes: no drawing error.
  18 groups of people in 1800 are empty at second 2 because their `.fc` starts with everybody hidden; over the whole loop
  somebody is visible 92-100 % of the time. The two Geirr vineyards (503 and 799 parts) need about 5.4 GB while they open.
- LOOKED AT AND FINE: Voada's dark thatch and stone, the birch logs and the bluish shaded side of warehouse_01_manx, the pale broken edges of the Kandis
  tombs, the purple base of Valeria's harbour (its own texture).
- FIXED 2026-12-23 (a CFG opened on one model): a CFG with one animated model and no FILE, PROP or ANIMATION_TRANSFORM opened
  on that model alone, without its particles, decals, lights and bone links. COUNTED: 481 such CFGs in 1800 (53 with
  particles, 8 with decals, 3 with lights) and 397 in 117 (44, 10, 4): steam pipes, the Nautilus, elephants, footprints. A
  CFG now always opens on the complete package; the single-model rule is gone. CHECKED on 840 of them (481 and 359, death
  CFGs left out): every package draws, and every one with a skeleton moves.
- The same rule opened groups as one person: a CFG whose entries all use one mesh. COUNTED: 11 animated CFGs in 1800 and 16 in 117 (fortress_officials, market_guards, herds, nun groups,
  fish).
- FIXED 2026-12-23 (a twin opened alone): the part picker lists every entry that looks or moves differently, as
  `mesh.rdm#3` (3 = its ModelID), and shows it with its own clip and materials, also for Static, GLB export and Blender.
  336 CFGs in 1800 get 585 more lines, 599 in 117 get 1,611; every line's mesh is in the archives.
- FIXED 2026-12-23: an entry without a mesh is counted too when a model's number is looked up (`cfg_text.cfg_model_meshes`);
  2 CFGs in 1800 and 4 in 117 have one before a real one (nursery_clothes, generic_shack_09).
- TESTS: `test_model_twins`, `test_unshipped_models`, `test_sequence_visibility`.

## Hall of Fame skins without their building or ship (2026-12-22)

User: "fix it..", "many HOF skins are missing", 117 GUID 93604, 90967.

- VILLA, CAUSE: every model of `governors_villa_02*.cfg` waits on a gameplay bit (32 intact, 64, 128, 256 wreck stages) and its one sequence 100691457 raises nothing. The viewer raised the lowest bit only for a package left quite empty; the villa's ground decal kept it from being empty, so grass and people stood alone.
- FIXED: `cfg_text.standing_state` (117 only) judges each CFG on its MODELs alone and is used by the package walk and by the lights and effects. Villa Syrah: 61 parts before, 212 after.
- REACHES 9 of the 12,757 graphics CFGs of 117: the villa, its Syrah, garland and Egyptian ones, three towers, three walls (those stood already). A tower inside another object (`harbor_military_01.cfg`) gets it too.
- INFERRED: 32 is the intact state (its models are the building, the other bits' are `die_02_01..03`); the code raising it was not traced.
- SHIPS, CAUSE: 12 ship skins and 7 ships name `ship_hull_slots_*.cfg`, an invisible hull. The ship itself is in the asset: `ShipModuleOwner` (places, dummies, preplaced modules) and `ShipRenderConfiguration` (the CFG of each piece). The viewer read neither and showed nothing.
- FIXED: `ship_modules_117.py` puts them together; a Ship picker in the viewer chooses between the ships and skins that share a hull. The asset index keeps the ship data (cache v5).
- PROVEN (2026-12-23, `sub_142e37270`, 0x142e37ac1): first place Nose, last Rear, others Deck. `CPropertyShipModuleOwner::AddShipModule` (`0x14366df00`) and `CreateLinkedModuleObjects` (`0x14366e440`, analysed copy) are protected and give no code.
- DONE (2026-12-23, `ship_placement_117.py`), was NOT FOUND: where default modules go. PROVEN in `sub_142e36380` (analysed copy): kinds by PlacementPriority, highest first; a place is free while it holds only OccupyAll modules; preplaced modules first, then the ship's own, all or none; FrontBackAlternating, CenterDistributed (`sub_142e86e80`) and OccupyAll spread them. Priorities and types are read from ShipModuleConfig (assets.xml, 36802) and properties.xml.
- FIXED with it: cargo stood on places the mast or a weapon takes; the game leaves it out there. Archers, scorpions and catapults (UnitElementPlacement) are drawn on their dummies: hull piece first, then the module's own CFG (`sub_142e37270`). Asset index cache v7.
- DONE (2026-12-23), was OPEN: several cargo variations. `sub_142e37270` draws one at random in a session (0x142e37c4d, 0x142e37cfd); its caller without a random source (0x140b58dc5) gets the first, which is what the viewer shows.
- CHECKED: 71 ships assembled, no file missing; 12 rendered; 5473, 90562 and 68535 rendered while sinking, crews and weapons go down with their hull half. INFERRED: a ship starts with DefaultModuleCount modules. 91320 and 91321 have 1 default archers and no place left for it (the mast at the bow comes first); the rule leaves it out.
- CHECKED: all 534 skin and Hall of Fame CFGs collected before and after; 82 HoF objects and 19 ships rendered.
- NOT IN THE ARCHIVES: the CFGs of 81113, 81115, 81116, 81118 (lion statues, bronze and mossy), 90990 and 99590 (Syrah colonnades). Nothing to show.
- DONE (2026-12-23, `ship_modules_117.bone_chain`), was OPEN: the pieces follow the hull's bones (ShipBoneLink: `$_ship_front`, `$_ship_back` of `ship_01.rdm`). In the default clip both stand still at the hull's origin, so there never was a sway to add; in sequence 16804353 the ship breaks in two and sinks (rendered, Syrah skin). The people left floating are the hull CFG's own `shipwrecked_people`. INFERRED: a module follows the bone of the place it stands on.
- DONE (2026-12-23, `ship_modules_117.inherit`), was OPEN: ships whose hull comes from their BaseAssetGUID are in the picker. 71 ships and skins on 4 hulls, 19 before; every piece CFG is in the archives. The Egyptian and Celtic modular ships have an empty ShipRenderConfiguration: they look like the Roman ones. Prebuilt ships (empty HullPlacements) are whole in their own CFG and are left alone. Asset index cache v6.
- DONE (2026-12-23, `ship_modules_117.carrier`, `scene_markers`), was OPEN: the lights and effects of a hull piece go down with it. The package walk hands on the bone it hung the piece on; each light and emitter follows that joint, and stays in place when the hull has no moving joints. Measured in sequence 16804353 on 90967, 37224, 44029 and 68556 at nine moments: 0.0 slip against the drawn hull half while it moves 10 to 12 units, no change at rest. The two effects that stay belong to the hull CFG itself.
- PROVEN (2026-12-24, 117 0x1428681d0), was INFERRED: a list of an asset replaces its base's, also an empty one; `VectorElement/InheritedIndex` N keeps the base's item N. Measured on 117 assets.xml: 1,334 such lists, 319 with items of nothing but the number, none past the end of the base's list. Corrected: the exe does use both tag names, in 3,645 places. An item without a number starts from the default item of `DefaultContainerValues`.
- FIXED (2026-12-24, `asset_entries.py`, `asset_facts.py`, `emitter_index.py`), both games, each by its own exe (rules in `docs/<game>/engine/data-loading-speed.md`, Assets):
  - An asset was known by the first GUID in its entry, and an asset made inside another one cut that entry short. 409 of 42,424 assets of 117 and 8 of 96,102 of 1800 were missing; none now, checked against a full parse of both files.
  - An empty list now takes away what it inherits, and a sound list keeps the inherited sounds its items name by number. 117: 132 lists have more sounds and 414 fewer; 1800: 718 more and 134 fewer. Not listened to; the numbers are from the files.
  - Left as it was: an empty text. The app reads only ids and numbers through `Entry.value`, and there an empty tag keeps the inherited value, as in the game.
- TESTS: `test_sequence_visibility`, `test_scene_marker_walk`, `test_ship_modules_117`, `test_ship_placement_117`.

## Anno 117: the full audience of the Coliseum and the Hippodrome (2026-12-24)

- FIXED (Anno 117 only): a crowd file has a few animated figures, and the viewer showed each of them once. The `.bfg` beside the CFG holds every place of the n-th MODEL (`EntityTransforms`); `audience_117.places` reads them and the viewer draws the figure at all of them. Engine side: `docs/anno117/engine/data-loading-speed.md`.
- FIXED: the Hippodrome's stands were empty. Its crowds are not in its CFG but in its asset (`CfgPools` by building rank, `DummyPlacements`), placed on `.ifo` dummies: `audience_117.stands`, `full_house`. The asset index cache is `asset-guid-v9`.
- How it is drawn (`model_places`): bones, then the place, then the model's world matrix, on the graphics card; one draw call per material for all copies. Each spectator takes the palette column (random number + place) mod width, as `model_common.fxh` does. Equal people of different crowd files are one part (`package_glb._same_figures`).
- CHECKED in the viewer: Coliseum without event 329 spectators, large event 4,161, Hippodrome 5,376 (as counted in the files). Places of the no-event crowd reach -9.38..9.33 by -7.69..7.55; the CFG's own Extent is 9.43 by 7.71. `audit_games_apart`: Anno 1800 0 of 80 objects changed, Anno 117 1 of 80 (a crowd file).
- MEASURED, before -> after, everything moving, one run each: Coliseum large event 93 -> 100 frames/s, 3.65 -> 3.73 GB peak. Hippodrome 13 -> 8.5 frames/s, 10.5 -> 10.7 GB peak, first picture 66 -> 74 s (test script, no staged opening).
- The viewer's choice: the highest rank's pool, a full house. The race flags that also change the stands are not applied.
- NOT DONE: the GLB/Blender export and the software picture still show each figure once. `EntityColors` other than neutral would be counted in the package's trace and not drawn; all shipped ones are neutral.
- TESTS: `test_model_places`.
- BUG FIXED (made by this change, both games): objects without a skeleton fell back to the simple software picture, because the shadow program did not know the new uniform `u_places` (`gl_viewer._SHADOW_UNIFORMS`).

### Simpler meshes for the audience (Anno 117 only, 2026-12-24)

- DONE: each placed figure is drawn with the mesh level the game would take for the camera. Rule `crowd_levels_117` (engine side: `docs/anno117/engine/data-loading-speed.md`, Mesh levels), drawing `gl_place_levels`. All seats of a figure in one stand share a level, as in the game. The numbers come from `enginesettings/default.xml` (best quality) and, where a mesh file has them, from the file itself; NOT FOUND keeps the finest mesh and says so in the log.
- CHECKED: the new reader's level 0 equals the viewer's corners within 6e-8. Hippodrome, 364 placed figures: from afar 52 at level 3 and 312 at level 4; all triangles of the scene's draw list 12.1 -> 4.3 million. Fewer than 1,000 of 980,480 pixels differ clearly from the finest meshes, from above and from 30, 12 and 4 m.
- FOUND: this alone made nothing faster on the test machine. Its graphics card waits for the processor; a first version with more draw calls was even slower (26 -> 35 ms per still picture), so the copies are now sorted by level, one draw call per level and block. It is meant to help slower cards; not measured on one.
- FASTER: equal poses are worked out once (`pose_tables.Palette._pose_of`, both games). The Hippodrome asks 169 skeletons for 82 different poses. Posing 71 -> 43 ms; what the card gets is bit for bit the same, single bones read on the processor differ by at most 5e-15.
- MEASURED, everything moving, other programs running, so rough: Hippodrome 8.5 -> 11 to 13 frames/s, almost all of it from the shared poses; one moving picture 93 -> 66 ms. Coliseum large event 160 frames/s with either mesh choice. What was left in the Hippodrome was processor work, reduced further in the next section. Still objects of both games (two each) are drawn by the graphics card.
- `audit_games_apart`: 0 of 80 objects changed in either game (it does not cover drawing).
- NOT DONE: the game does not draw a figure that is too small, and may take a simpler mesh for shadows (0x1425c2af1, not followed to the end); the viewer does neither. Exports, triangle counts and the software picture use the finest mesh. Other animated models are not covered.
- TESTS: `test_crowd_levels`, `test_gpu_poses`.

### Posing and drawing orders of big scenes (both games, 2026-12-24)

- DONE, posing: only the joints somebody asks for are worked out, each once (`joint_pose`); parts that are hidden at the moment are not posed, nor is what hangs on them; a feedback actor's clock is read once for opacity and place (`moment`); the still frame of a motion link is kept (`rdm_skin._still_frame`).
- DONE, drawing: copies of shared meshes are described to the graphics card once instead of per block (`gl_copies`, needs `glDrawArraysInstancedBaseInstance`; without it the old way is used); a texture's movement is set only for materials that move; lights are posed for the markers only while the markers show.
- MEASURED in the Hippodrome, old and new code from separate folders, other programs running: posing 33 -> 15 to 21 ms, a still picture 31 to 33 -> 17 to 19 ms, a whole moving picture 55 and 69 -> 41 and 32 ms (two runs each, medians). Eight smaller objects and the Coliseum's large event already took under 10 ms; no clear difference there.
- CHECKED, old against new with the same random numbers and a fixed clock: Hippodrome at five moments and three more distances alike but for one colour value of 2.9 million by 1. Five objects of Anno 117 and four of Anno 1800: alike at two moments. Exploded and sliced alike in seven of the nine; the Coliseum and an Anno 1800 marketplace differ there by about as much as two runs of the old code do, so those two views are not proven alike.
- `audit_games_apart`: 0 of 80 objects changed in either game.
- NOT TESTED: a driver without `glDrawArraysInstancedBaseInstance` (only in `test_gl_copies`), other graphics cards.
- TESTS: `test_joint_pose`, `test_gl_copies`, `test_gpu_poses`, `test_crowd_levels`.

## Damaged game archives (Rust, 2026-12-27)

Tried with made-up game folders whose archives are links to the real ones, a bad file put beside or in place of one; both games. The installed games were not touched.

- FIXED (not in the project yet): an extraction over an older one replaced newer files by those of an older archive. Now what is there stays (`Report.spared`), apart from what "never" and "newer" keep (`kept`), and is told; what is missing is written. 1800: 15 left, 1 written; 117: 193 left, 1 written; the changed file was untouched in both. In folders by archive nothing changes.
- CONFIRMED before the mend: a block that names a list of 4611686018427387904 bytes ended the whole program (`inflate` took the room unasked); `--ask lost` ended as clean with two archives damaged; with `config.rda` of 117 damaged the error named `texts_english.xml` and not the archive.
- By reading only: the window told the first of several, and nothing when the other game was chosen while it was read.
