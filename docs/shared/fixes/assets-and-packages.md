# Assets, files and packages (Anno 1800 + Anno 117)

Archive reading, texture and file resolving, package building, which state or variant is shown, disk writes.

Inside a section, entries are in the order they were written; a later one can correct an earlier one.

## Contents

- [Open issues](#open-issues)
- [Archives, extraction and package building](#archives-extraction-and-package-building)
- [Finding textures and owners](#finding-textures-and-owners)
- [Models that did not convert](#models-that-did-not-convert)
- [Which state and variant is shown](#which-state-and-variant-is-shown)
- [Everything the game puts on an object: the list (F0b, begun 2026-12-27)](#everything-the-game-puts-on-an-object-the-list-f0b-begun-2026-12-27)
- [What the games themselves leave out, on the showpieces (F28, 2026-12-28)](#what-the-games-themselves-leave-out-on-the-showpieces-f28-2026-12-28)
- [Which modules a building owns: fields, wings, enclosures (F30, 2026-12-28)](#which-modules-a-building-owns-fields-wings-enclosures-f30-2026-12-28)
- [Which ground a building works on, and its trees (F33, 2026-12-28)](#which-ground-a-building-works-on-and-its-trees-f33-2026-12-28)
- [The build menus of both games, and what makes a building whole (F34, 2026-12-28)](#the-build-menus-of-both-games-and-what-makes-a-building-whole-f34-2026-12-28)
- [A production chain with everything that stands in it (F40, 2026-12-28)](#a-production-chain-with-everything-that-stands-in-it-f40-2026-12-28)
- [What the studio itself says a property is (2026-12-29)](#what-the-studio-itself-says-a-property-is-2026-12-29)
- [The maps as XML for Blender (F46, 2026-12-29)](#the-maps-as-xml-for-blender-f46-2026-12-29)
- [The mods that are installed here, and mods in the viewer (F51, 2026-12-29)](#the-mods-that-are-installed-here-and-mods-in-the-viewer-f51-2026-12-29)
- [Whole-game audits](#whole-game-audits)
- [Disk writes while viewing (AGENT_PRINCIPLES 2.7, 2026-12-14)](#disk-writes-while-viewing-agent_principles-27-2026-12-14)
- [Big scenes, day and night parts, factories (2026-12-20, twenty-third pass)](#big-scenes-day-and-night-parts-factories-2026-12-20-twenty-third-pass)
- [Starting state of 117 buildings (2026-12-22)](#starting-state-of-117-buildings-2026-12-22)
- [All NPC buildings checked (2026-12-22)](#all-npc-buildings-checked-2026-12-22)
- [Hall of Fame skins without their building or ship (2026-12-22)](#hall-of-fame-skins-without-their-building-or-ship-2026-12-22)
- [Anno 117: the full audience of the Coliseum and the Hippodrome (2026-12-24)](#anno-117-the-full-audience-of-the-coliseum-and-the-hippodrome-2026-12-24)
- [Damaged game archives (Rust, 2026-12-27)](#damaged-game-archives-rust-2026-12-27)
- [Anno 1800: the flag of war on a building (job 81)](#anno-1800-the-flag-of-war-on-a-building-job-81)
- [Anno 1800: the rails of a mine and the water channels — WorkAreaPath/AreaPathConfig (job 82, 2026-12-27, installed exe raw code + shipped files; PARTLY — step/turn algorithm and standalone rendering still open)](#anno-1800-the-rails-of-a-mine-and-the-water-channels--workareapathareapathconfig-job-82-2026-12-27-installed-exe-raw-code--shipped-files-partly--stepturn-algorithm-and-standalone-rendering-still-open)

## Open issues

- SOLVED 2026-12-31, was OPEN, Anno 117: a quay opens without the walls at its edge (`FencePath`); see "Mods that only change settings, and the grounds of Anno 117 in the list".
- OPEN, Anno 1800: what a mod changes in the tooltips (`export.bin.xml`) is not made, as that file is no text; nothing in the viewer reads it. See "The mods that are installed here, and mods in the viewer".
- OPEN, both games: the modules of a building (fields, wings, enclosures) are named on the card and in the Debug report, not drawn beside it; see "Which modules a building owns: fields, wings, enclosures". Layouts from the games' own files can be read for 8 of 61 buildings of Anno 1800 and 21 of 45 of Anno 117. How the game lays them by itself waits for jobs 96 and 97.
- OPEN, Anno 1800: 11 bridges and floors on a street that is only a flat picture show nothing of it (told as NOT DRAWN); see "Everything the game puts on an object: the list", row `GroundDecalAsset`.
- OPEN, Anno 117: a troop has no leader, no banner and the chariot no wagon (told); same section, row `CompositeUnitActor`. **[Job 198, 2026-12-29: leader answered = element index 0 / grid place 0, model Models[LeaderIndex] when HasLeader (0x1437feb30); 3D BannerCfg consumer NOT FOUND below 0x1478ed000 (UNKNOWN, protected >= boundary); leader carries roman_standard_01.cfg via BONELINK; 2D HUD UnitBannerIcon only other banner; see ANNO117-OBJECT-CONDITION-BITS.md "Job 198".]**
- OPEN, Anno 1800: the rails of a mine and the water channels are not shown (told): they follow a curve that an island brings; same section, row `WorkAreaPath/AreaPathConfig`, and jobs 82 and 87. Where the curves lie was counted on 2026-12-31: section "The rails of a mine", first point.
- NOT COUNTED: whether everybody that a `.fc` names is shown; objects that `VisualEffectConfig` of Anno 117 reaches; same section.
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
  them and say so (user: "Yes, show them"). Those with `AlwaysHide` (villas) are not shown. [confirmed with detail 2026-12-28 (job 95): the game shows the `HidesElementsWhenOutOfCombat` ones while the unit's `CPropertyUnit+0x1e8` is 0, i.e. when the unit has recent damage/combat or its area is in invasion state Feud/War Invasion; `AlwaysHide` forces event 98 `MilitaryHiddenIdle` always; see "Job 95 (Anno 117)" at the end of this file.] The ships have their weapons as modules:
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
only the ground under a building has it too (templates `BridgeBuilding` and `HarborOrnament`); it is counted with them and with all looks since 2026-12-28. "Assets": those that say it
themselves, and with those that have it from their base asset. "Objects": the different first `.cfg` of all of these (looks of a
skin are not among them, a skin has no tags of its own). "Nobody": no Rust source of ours names the tag (searched 2026-12-27), so all its
objects are shown without it. What a `.cfg` itself has on it (its props, effects, lights, sails, flags, animations) is read from the
`.cfg` and is not in this list. NOT CHECKED YET: tags that name no file and no asset but switch something on (a logo, a goods
pile), and the row marked "not counted".

**Anno 1800**

| tag | assets (with base) | objects | show nothing of it | example | state |
|---|---|---|---|---|---|
| `Blocking/GroundDecalAsset`: the quay or street under it | 262 (267) | 359 with all looks | 359 before, 60 now | `production_colony03_01` | DONE 2026-12-28, `files/src/quay_1800.rs`: the tiles of the quay, and the fence round a field, in the pictures and turns of the game (jobs 80, 85). 299 have them. Of the 60, 41 are fields whose street has no fence for a field alone, 5 have only the invisible quay, 11 are bridges and floors on a street that is only a flat picture (NOT DRAWN, and told), 1 is a bridge without an area for it (`africa_bridge_wood_01`), 2 quest objects are without `HasBuildingBaseTiles`. Ours, and told: the variations are those of one place on the map, and the 19 assets with `OverwriteGroundDecalWithRegionQuay`, which have that of their island in the game, have that of the first region they belong to. Since F25 (2026-12-28) also the pictures beside another street (0x140c6aaa0), read from the exe by the `InternalID` of the streets (11, 12, 30, 31). Under a building alone they never come up: all 359 laid with the rule and without, no tile differs. They count where streets lie beside each other on an island |
| `FeedbackController`: people, animals, carts at work | 764 (770) | 611 | see below | `canalbridge_01` | READ: who comes stands in the `.fc` beside the `.cfg` (`files/src/people/`) |
| `Attackable/IslandWarFlag`: the flag of war | 74 (130) | 122 | 122 before, 0 now | `production_colony03_01` | DONE 2026-12-28, `files/src/war_flag_1800.rs`, on all looks of a building and on its skins: 114 stand on the dummy `warflag`, 8 have none and have it at the place of the building, as the game does it. Shown in peace too, and told. See "Anno 1800: the flag of war on a building (job 81)" |
| `Trailer/TrailerEndPartCfgVariations`, `TrailerMiddlePart…`: the wagon behind | 80 (92), 2 | 54 with a `TrailerCount` | 54 before, 10 now | `animal_handler_01_front` | DONE 2026-12-27, `files/src/trailers.rs`: 44 have it behind them. The 10 are trains (`TrainDynamic`, `TrainStatic`): their parts hang on nothing and only follow while they drive. The others of the 78 counted here before list parts but no count; that is 0 then (`0x1421146d3`), so the game hangs none on them. Which of several wagons: the likeliest, the first (ours; the game draws it from the number of the vehicle) |
| `Attacker/Turrets/TurretCfg`: guns | 81 (126) | 56 with skins | 17 before, 0 now | `battle_cruiser_2070_01` | DONE; 3 airship platforms, counted here before, have an empty list of their own |
| `ModuleOwner/AdditionalModule` | 41 | 38 | - | `production_colony02_01` | an object of its own, beside it; NAMED since 2026-12-28 on the card and in the Debug report, not drawn: "Which modules a building owns" |
| `Attackable/RuinSmokeParticles`, `HasRuinState` | 19 (21), the others by their template | 146 smoke, 636 leave a ruin | 146 | `production_colony03_01` | READ by `files/src/ruins.rs` (`0x140cf46f3` confirmed 2026-12-27); SHOWN since 2026-12-28 with "As a ruin" in the player bar (`app/src/as_ruin.rs`). **[Job 239 confirmed 2026-12-30: `Attackable/HasRuinState` read by `0x142069260` at `0x1420694d6`/`0x1420694e0` into Attackable cfg `+0x50` default 0 (63 templates, 237 assets); `Ruin` = RenderConditionIDs 26 → `1<<25 = 0x02000000` raised by `DeactivateToRuinState 0x140cf0090` at `0x140cf05f0..0x140cf0612` on component 338 `+0x14`; 1800 has no ruin-file tag; ruin = same asset/cfg under Ruin bit; see Job 239.]** 95 of the 636 look different as a ruin: something in their `.cfg` waits for the bit that the game raises then (`Ruin` of `RenderConditionIDs`, `0x140cf05f0`) |
| `WorkAreaPath/AreaPathConfig`: the rails of a mine | 13 | 13 | 13 | `mining_colony03_slot_01` | NOT SHOWN, and told on the object since 2026-12-28 (`files/src/mounts.rs`, `rails`): they follow a curve that an island brings, an object alone has none. INFERRED that the game draws none then (job 82) **[Job 197, 2026-12-29: 13 non-empty uses confirmed; full path chain/tiling/turn formulas proven — see "Job 197"; lone work area single-piece fallback still INFERRED.]** |
| `FreeAreaProductivity/AdditionalTreeProp` | 5 | 5 | - | `tree_planter_cherry` | not on it: beside the trees of its area (`gameplay/free-area.md`, a lead) |
| `FloorStackOwner/…/FloorCFG`, `RoofCFG`: storeys of skyscrapers | 8 | 12 ground floors | 12 before, 0 now | `residence_tier04_01_01` | DONE 2026-12-27, `files/src/floors_1800.rs`: 3 storeys on tier 4, 5 on tier 5, and the roof. Ours: the most storeys, as a ground floor belongs to several levels, and all of the big size, the likeliest at each roll; both told |
| `Attacker/MuzzleEffectAssets`, `Attackable/ExplosionEffects` | 73 (203), 71 (125) | 53, 91 | - | `flagship_01` | only while it shoots or breaks: the shows |
| `Street/CfgAdditionAtlas` | 12 | none | - | irrigation channels | streets are not objects of the list |
| `VisualEffectWhenActive` | 6 | none | - | item 191970 | of items, not of an object |

**Anno 117**

| tag | assets (with base) | objects | show nothing of it | example | state |
|---|---|---|---|---|---|
| `FeedbackController`: people, animals, carts at work | 211 (218) | 157 | see below | `food_cheese_no_marsh` | READ: the `.fc` beside the `.cfg` |
| `Health/RuinSmokeParticles`, `RuinStateConfig/CustomRuinStateCfg` | 67, 30 | 47, 19 | 47, 19 | `celtic_townhall` | READ by `files/src/ruins.rs`: 46 smoke (one has a `Max` of 0 or files that are not there), 19 have the file of their own (`0x1437b1ecf` confirmed 2026-12-27); SHOWN since 2026-12-28 with "As a ruin" in the player bar (`app/src/as_ruin.rs`) |
| `SingleUnitActor/PreConfiguredElements`: weapons, archers | 30 (44) | 15 with somebody not always hidden, `procurator_kontor_01` by its template | 15 before, 0 now | `kontor_01`, `roman_gate` | DONE. An element without its dummy stands in a row in the game (job 74); every element of the shipped buildings has its dummy (test `harbours_have_their_catapults`), so that rule is not built |
| `Trailer/TrailerEndPartCfgVariations`: the wagon behind | 19 (20) | 16 | 16 before, 0 now | `celtic_donkey_cart_01_front` | DONE 2026-12-27, `files/src/trailers.rs` |
| `ThirdPersonCharacter/SpawnedPhysicObject`: not a part | 16 | 16 | - | `voada_ship_torchers_04_f_lean` | CLOSED: pots, cats, trees, jellyfish, an arrow, an axe, with a size for the physics: thrown into the world (INFERRED from the files) |
| `ShipModuleOwner`, `ShipRenderConfiguration`: hull, sails, weapons, crew | 46 (73) | 71 ships on 4 hulls | 0 | `ship_hull_slots_04` | DONE before; 2 ships (91320, 91321) have archers and no place |
| `CompositeUnitActor`: a troop, its banner, its camp | 12 kinds | none | all 12 | Troop Roman Legionary, 44 soldiers | DONE in `files/src/troops_117.rs`, 2026-12-28: 20 kinds of troop that stand differently, each a choice on the file of its soldier (`Mounts::choices`), in the rows of the game. The window does not offer them yet (`cast.rs`). NOT shown, and told: the leader (at which place), the banner, the wagon of the chariot (how it hangs) |
| `MeshGraphStyle/AdditionalConfigs`: the gate in a wall | 9 (14) | 2 | 2 before, 0 now | `gate_stone_empty` | DONE 2026-12-27, `elements_117::gates`: the gate with its archers stands in the middle of the piece. The 7 hedges with a gate show no file of their own, so they are not in the list | **[Job 267, 2026-12-31: 9 AdditionalConfigs (7 Hedge, 2 MilitaryGate) confirmed; 7 hedge gates DO get a build-menu look via `FilePath1x1Preview` (`build_menu.rs:144-153`; 32/38 menu assets have one, 39/90 elements name `bush_02_a.cfg`), so "not in the list" is only true for catalogue `<Filename>` look files; gates on laid walls/hedges are AdditionalConfigs edge records placed at Position .5 (wall gates Length 2; 5 hedge gates OptionalDiagonalConfigFile on diagonal edges), not the asset look file at origin; see Job 267 in ground-water-and-placement.md.]**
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
is there; whether the game has another source for these: looked up since, it has none for the people of a `.fc` (jobs 84 and 91, the entries that follow). Whether everybody a `.fc` names is shown was not counted.


### Job 84 (Anno 117 piece): people of objects whose asset says `FeedbackController` but which have no `.fc` beside (2026-12-27, installed exe + shipped files, raw `code`/`short`)

- **The 36 objects.** Shipped 117 `data/base/config/export/assets.xml` has 211 assets with a non-empty `<FeedbackController>` element (of 1156 occurrences; 945 empty); these name 155 unique first `.cfg` files directly (the program's inherited count gives 157). Extracting all 1292 `.fc` files of the maindata archives shows **36 unique first cfg paths have no `<cfg>.fc` (and no `shared/` -> `data/` source counterpart)**: `aldermen_group_01.cfg`, `shipwreck_01_manx.cfg`, `herd_of_ponies_01.cfg`, `meteorite_cultist_soldiers.cfg`, `voada_kontor.cfg`, `plant_pot_13.cfg`, `lounger_02.cfg`, `table_17_dark_with_food_02.cfg`, `table_17_dark_with_food_03.cfg`, `pergola_17.cfg`, `basket_pile_04.cfg`, `flotsam_01.cfg`, `celtic_rock_formation_main.cfg`, `shipwreck_01.cfg`, `cargo_crates_01.cfg`, `grain_pile_01.cfg`, `roman_ruins_group_level1_01.cfg`, `sick_resident_tier01_lean_m_01.cfg`, `resident_tier01_lean_m_01.cfg`, `resident_tier03_muscular_m_01.cfg`, `resident_tier04_plus_f_01.cfg`, `ship_hull_slots_04.cfg`, `placeholder.cfg`, `base_station_neutral_01.cfg`, `harbor_aegyptus_pirate01_kandis.cfg`, `sculpture_shards.cfg`, `sick_people_villa.cfg`, `wreck_gymnasiarch_01.cfg`, `crocodile_01.cfg`, `pyramid_small_stage0..4.cfg`, `pyramid_stage0.cfg`, `pyramid_stage4.cfg` (36). Most are quest objects/props, banquet props, pyramid stages, ships/harbour quest objects.
- **(a) Three listed objects, and where their people come from.**
  1. **`152854 RWL 003 Alderman Starter`** (Template `DEPRECATEDProvinceStoryQuestUnit`, `Filename data/base/graphics/celtic/quest/feedback_groups/aldermen_group_01.cfg`): the persons are **static `FILE` child configs inside the `.cfg` itself** — `aldermen_group_01.cfg` has `<Files>` with multiple `FILE` entries `resident_tier03_lean_m_01.cfg`, `resident_tier03_plus_f_01.cfg`, `resident_tier03_muscular_m_01.cfg`, `resident_tier03_plus_m_01.cfg` (each with its own RDM model/animations). Archive search for `aldermen_group_01` finds only `.cfg/.bfg/.ifo` (no `.fc`). Asset's `FeedbackController` has only `<UseMeshRenderFlags>1</UseMeshRenderFlags>`. [confirmed 2026-12-28 (job 91): 5 distinct child cfgs, 14 `FILE` entries (`resident_tier03_lean_f_01.cfg` ×3 is the fifth); archive lists `.bfg/.cfg/.ifo` only.]
  2. **`99521 Quest Object Horse 3`** (Template `DEPRECATEDProvinceStoryQuestUnit`, `Filename data/base/graphics/celtic/quest/units/herd_of_ponies/herd_of_ponies_01.cfg`): the animals are **ordinary `MODEL` entries inside the `.cfg`** — `pony_01.rdm` repeated with `ANIMATION` files `pony_idle_01.rdm`, `pony_walk_01.rdm`, `pony_gallop_01.rdm`, `pony_trot_01.rdm` (1899 lines in cfg). Archive search for `herd_of_ponies_01` finds only `.cfg/.bfg/.ifo` (no `.fc`). Asset's `FeedbackController` has only `<TreatAsMovingObject>1</TreatAsMovingObject>`. [confirmed 2026-12-28 (job 91): archive lists `.bfg/.cfg/.ifo` only; 10 `MODEL` entries on `pony_01.rdm` with animations `pony_idle_01`/`pony_walk_01`/`pony_gallop_01`/`pony_trot_01.rdm`.]
  3. **`106606 Rock Formation`** (Template `DEPRECATEDProvinceStoryQuestUnit`, `Filename data/base/graphics/library/quest/props/rock_formation/celtic_rock_formation_main.cfg`): **no people at all** — the cfg is a `MAIN` with `FILE` rock models `celtic_rock_01_a.cfg`, `celtic_rock_01_c.cfg`, `celtic_rock_01_d.cfg`; archive search finds only `.cfg/.bfg/.ifo` (no `.fc`); asset's `FeedbackController` has only `<UseMeshRenderFlags>1</UseMeshRenderFlags>` and `<DisableOnAttack>0</DisableOnAttack>`; no Unit/Actor/people data in the asset (no `SingleUnitActor`, `PreConfiguredElements`, `Unit/Actor`). [confirmed 2026-12-28 (job 91): archive lists `.bfg/.cfg/.ifo` only; 3 rock child cfgs.]
- **(b) Reader of that data.** `FeedbackController` settings reader **`0x142908300`** (860 B) reads those flags only: `UseMeshRenderFlags` (`0x1429083e2 lea ... "UseMeshRenderFlags"@0x1456794c0`, `0x1429083fc 0x140400350(arg2,&s_58,arg1+14h,0)`) -> byte `arg1+0x14`; `TreatAsMovingObject` (`0x142908507 lea ... "TreatAsMovingObject"@0x1456793e0`, `0x142908521 0x140400350(arg2,&s_58,arg1+1ch,0)`) -> byte `arg1+0x1c`; also `DefaultFeedbackSequence` +0x10 (`0x142908348` via `0x140402050` -> `0x1427b6cb0` at `0x142908386`), `PauseMeshSequence` +0x12 (`0x1429083b0`), `UpdateMeshSequence` +0x13 (`0x1429083d6`), `StopOldSequenceWhenStartingNewOne` +0x1b, `NightBehavior` +0x16. None names a file, asset or people script; the cfg's `FILE`/`MODEL` entries are loaded by the ordinary config loader.
  - **confirmed 2026-12-27** (checks, read again in the installed exe): `0x142908300` reads 13 settings and none that names a file or somebody. Not named above: `IgnoreIncidents`, `DisableOnAttack`, `DisableOnIslandWar`, `ShouldDisableFeedbackOnThreat`, `HideLocalFeedbackWhenMilitaryElementsAreVisible`, `HasMeshFeedback`.
- **(c) Proof for these objects.** For all 36 cfgs no `.fc` exists in the archived maindata (`117 files` + all 1292 `.fc` extracted), `FeedbackController` is non-empty only through flags/settings, and in Anno 117 the `.fc` beside the `.cfg` (or the `data/` source of a `shared/` cfg) is the only feedback-actor script source; hence the game creates **no feedback actors** for these three. The visible persons/horses of `152854` and `99521` are the ordinary static/anim model parts of their `.cfg` (our cfg renderer draws them), and `106606` has no people to show. (117 `.fc` people system: today `0x14338fdb0` (553 B; old analyzed-exe address `0x14338fe20` lies inside it) keeps one 0xc48-byte description per `.fc` file name (old doc `data-loading-speed.md` names component `0x143720db0`, track manager `0x143c29e00`, `TickFeedback 0x144572540`); without a `.fc` no description/track/body exists — `docs/anno117/engine/data-loading-speed.md` "People of a building, from file to picture".) The count of 36 is our program's rule counting any non-empty `FeedbackController` element as "says something about people"; many are only render/movement settings. (Anno 1800 piece pending.)
  - **INFERRED, 2026-12-27** (checks): that without a `.fc` nobody comes in Anno 117. The reader of `FeedbackDefinition` lies in the closed part of this exe (`0x14f24402c`) and no branch that asks for it is named; `0x14338fdb0` goes through two trees of things that are there already and shows nothing of one description per file. The files agree with it: no asset setting names anybody. [WRONG, 2026-12-28 (job 91): the reader is `0x14f243e80` (816 B, readable `short`/`code`; `0x14f24402c` lies inside it and reads the text `"FeedbackDefinition"` at `0x145730350`). The branch is named below in Job 91, and "without a `.fc` nobody comes in Anno 117" is **PROVEN**, not INFERRED.]


### Job 91 (Anno 117): people at a place without an `.fc` file — the open half of job 84 (2026-12-28, installed exe raw `code`/`short` + shipped files)

- **(a) What the reader does when the `.fc` is missing: it skips — no default, no dummy places.**
  - **File names:** `rdgs::CGUIDVariation::GetFilenames` **`0x143395570`** (940 B; log string at `0x14339563e/645` -> `0x145730730`): UTF-16 suffixes at `0x14572f5f0`, `0x14572f600` and `0x14572f610` (`.fc`/`.ifo`, same rule as Anno 1800 job 84); called at `0x1433941a0` in object-info ctor `0x143393ee0`, at `0x143394640` in `0x1433945f0`, at `0x1433947e2` in `0x143394770`. It builds the sibling path of the chosen `.cfg` (lower case); no other folder.
  - **Loader `rdgs::CGUIDVariation::LoadFcFile` = `0x143395c40`** (1310 B; log string `0x1457306e0`; callers `0x14339468c` in `0x1433945f0`, `0x1433948c2` in `0x143394770`, `0x14339ec30` in `0x14339ea70`): opens the file at `0x143395cc2 call 0x1403dcc60`; **on open failure `0x143395cc9 0F 84 56 02 00 00 je 0x143395f25`** goes to the log/error path and returns (`0x1433960b8`) **without calling the root reader**. Only on success it parses (`0x143395cd3 call 0x14042a000` -> `0x1482b2be0`) and calls `0x143399a10` at `0x143395d5f E8 AC 3C 00 00 call 0x143399a10` -> root reader **`0x14f243e80`**. There is no second path and no default `.fc`.
  - **Object-info ctor `0x143393ee0` -> `0x14f242e00`** (call at `0x143394142`): zeroes `+0x238`, **`+0x250` at `0x14f242f51 48 89 BB 50 02 00 00 mov [rbx+250h],rdi`**, `+0x258`, `+0x260`. Get-or-create `0x143391670` allocates 3144 (=0xC48) bytes at `0x1433917ab`, runs ctor `0x143393ee0`, inserts, calls `0x143393940` -> `0x1433945f0` (`.ifo` loader `0x143395aa0` first, then `.fc` loader `0x143395c40`).
  - **Root reader `0x14f243e80`** (816 B, readable `short`/`code`): `DummyRoot` -> `+0x238` through `0x1433b2550` at `0x14f243ee4`; `SplineData` -> `+0x240` through `0x1433e20a0` at `0x14f243f54/fdb`; allocates the 0x40-byte **FeedbackDefinition** (vtable `0x1457c4d58`, byte `+0x38=0`) at `0x14f243fe8 call 0x144f1cbf0` and stores it at object-info **`+0x250` at `0x14f244025 49 89 87 50 02 00 00 mov [r15+250h],rax`**; reads the tag `FeedbackDefinition` at `0x14f24402c lea rdi,[0x145730350]`; at the end calls `0x1432f03d0` (`0x14f244135`) and checks `[r15+0x250]`. **`0x14f244025` is the only non-zero writer of `+0x250` seen**; if the file was not opened it never runs and `+0x250` stays 0.
  - **Consumer, component tick `0x1437238a0`:** `0x14372396e mov rdx,[rax+0x88]`; `0x143723975 test rdx` / `0x143723978 je 0x143723a10`; `0x14372397e mov rdx,[rdx+250h]`; `0x143723985 test rdx` / **`0x143723988 0F 84 82 00 00 00 je 0x143723a10`** (skips the spawner when `+0x250 == 0`); when non-null it checks `[rdx+0x10]` vs `[rdx+8]` (`0x14372398e..996`) and calls the spawner `0x143c2d470` at `0x143723998`. Spawner **`0x143c2d470(comp, FeedbackDefinition)`**: `0x143c2d470 48 85 D2 test rdx,rdx` / **`0x143c2d473 0F 84 49 05 00 00 je 0x143c2d9c2`** -> returns on null description; its other callers `0x143724786` (in `0x143724630`), `0x143725892` (in `0x143725800`), `0x143726272` (in `0x1437261d0`) also pass object-info `+0x250`.
  - **Answer (a):** a missing `.fc` makes `LoadFcFile` fail at the open (`0x143395cc9`), the root reader `0x14f243e80` is not called, `+0x250` stays 0, the component skips the spawner at `0x143723988` and the spawner itself returns on null at `0x143c2d473`: **skips; no default, no dummy places, no other file**. `DummyRoot` (`+0x238`) is read by the `.fc` root reader from the `.fc` itself, not a fallback actor source; without FeedbackDefinition no track/person is made. The asset's `FeedbackController` reader `0x142908300` names no file (job 84 above).
  - confirmed 2026-12-28 (`checks`): read again in the installed exe: the open failure `0x143395cc9`, the only call of the root reader `0x143395d5f` (one caller), the zero `0x14f242f51`, the store `0x14f244025`, both skips `0x143723988` and `0x143c2d473`. Not read again: the paths of the names, the other three callers of the spawner, the counts in (c).
- **(b) Addresses and instructions that decide it (today's exe, raw `code`):**
  - open failure: `0x143395cc9 0F 84 56 02 00 00 je 0x143395f25` in `LoadFcFile 0x143395c40`; root reader call only on success: `0x143395d5f E8 AC 3C 00 00 call 0x143399a10` -> `0x14f243e80`.
  - `+0x250` zero: ctor `0x14f242f51 48 89 BB 50 02 00 00 mov [rbx+250h],rdi`; only non-zero writer `0x14f244025 49 89 87 50 02 00 00 mov [r15+250h],rax`.
  - skip on null: `0x14372397e 48 8B 92 50 02 00 00 mov rdx,[rdx+250h]` + `0x143723988 0F 84 82 00 00 00 je 0x143723a10`; spawner `0x143c2d473 0F 84 49 05 00 00 je 0x143c2d9c2`.
  - old leads: `LoadFcFile 0x1433943f0` is **WRONG, 2026-12-28** (`0x1433943f0` lies in `0x1433942c0`, 311 B; today's loader is `0x143395c40`), and old `FeedbackDefinition` reader `0x14f24402c` lies inside `0x14f243e80`.
- **(c) Three shipped Anno 117 objects it applies to** (re-checked 2026-12-28 with `anno_research 117 files` and extracted cfgs; for each basename the archives list `.bfg/.cfg/.ifo` only, no `.fc`, and none is among the 1292 active `.fc` files):
  1. **`152854` RWL 003 Alderman Starter** (`DEPRECATEDProvinceStoryQuestUnit`): cfg `data/base/graphics/celtic/quest/feedback_groups/aldermen_group_01.cfg` (`graphics_celtic.rda`, 12,881 B); no `.fc`; asset `FeedbackController` only `UseMeshRenderFlags=1`. People come from static child cfgs inside the `.cfg`: 14 `FILE` entries of **5 distinct** resident cfgs (`resident_tier03_lean_m_01.cfg` ×6, `resident_tier03_lean_f_01.cfg` ×3, `resident_tier03_plus_m_01.cfg` ×3, `resident_tier03_muscular_m_01.cfg`, `resident_tier03_plus_f_01.cfg`; each a full person unit cfg).
  2. **`99521` Quest Object Horse 3** (`DEPRECATEDProvinceStoryQuestUnit`): cfg `data/base/graphics/celtic/quest/units/herd_of_ponies/herd_of_ponies_01.cfg` (`graphics_celtic.rda`, 83,666 B, 1,899 lines); no `.fc`; `FeedbackController` only `TreatAsMovingObject=1`. Animals are 10 `MODEL` entries on `pony_01.rdm` with animations `pony_idle_01`/`pony_walk_01`/`pony_gallop_01`/`pony_trot_01.rdm`.
  3. **`106606` Rock Formation** (`DEPRECATEDProvinceStoryQuestUnit`): cfg `data/base/graphics/library/quest/props/rock_formation/celtic_rock_formation_main.cfg` (`graphics_library.rda`, 3,254 B, 88 lines); no `.fc`; `FeedbackController` only `UseMeshRenderFlags=1`, `DisableOnAttack=0`; no people: 3 `FILE` rock child cfgs `celtic_rock_01_a/c/d.cfg`, one rock model each.
  - **Shipped counts re-checked 2026-12-28:** `assets.xml` (46,557,274 B in `config.rda`, 53,140 assets): 1,156 `<FeedbackController>` nodes, **211 non-empty**, 945 empty; 211 assets name **155 unique first `.cfg` paths**; **1,292 active `.fc` files** (index has 1,293 unique `.fc` names because of one deletion marker `flags=8`, size 0, `.../mausoleum_01/mausoleum_01.fc` in `zz_patchfiles_301.rda`); **36 unique first cfg paths** have no sibling `.fc` (covering 53 asset records), checked by full path — basename search is wrong: `data/dlc03/.../tomb/base_station_neutral_01.cfg` has no sibling `.fc` while three other folders ship a `base_station_neutral_01.fc`.
- **Viewer impact:** for Anno 117, showing nobody on these objects is the game's own behaviour (PROVEN). The people/horses the viewer draws on `152854` and `99521` are the ordinary `.cfg` model parts, not the feedback controller.

### Job 84 (Anno 1800 piece): people of objects whose asset says `FeedbackController` but which have no `.fc` beside (2026-12-27, installed exe raw `code`/`short` + shipped files)

- **The 133 list reproduced.** Same rule gives 611 unique first `.cfg` files of assets whose asset/BaseAssetGUID line has non-empty `FeedbackController`; **133** have no `.fc` beside that first `.cfg`. Nuance: 23 of the 133 belong to assets naming more `.cfg` variations, and some of those variations *do* have their own sibling `.fc` (farm fields, wall/fence systems, steam pipes, flags). The exe resolves `.fc` strictly per placed `.cfg` path (variation), never from the asset's first cfg or by basename.
- **(a) Three listed objects, and where their people come from.**
  1. **`agriculture_01_field` (Grain Field), asset 13914** (`OrnamentalBuilding`): asset `FeedbackController` only `NightBehavior HideRand`; 10 variations `data/graphics/buildings/production/agriculture_01/agriculture_01_field_01..10.cfg` (first `_field_01`). No `.fc` beside `_field_01` (nor 02,03,05,06,07,09,10), **but** sibling variations have one: `agriculture_01_field_04.fc` (4,892 B; 1 config, `ActorCount 1`, `CreateChance 100`, loop 1 Work→0, dummy `Field_Worker_0` group `Field_Worker`, GuidVariationList GUID 102447 `production_generic_worker_f`, label `production_generic_worker_04 (0)`) and `agriculture_01_field_08.fc` (5,121 B; `CreateChance 50`, dummy `woker_static_0`). Farm building `agriculture_01.fc` has 7 configs (residents 1000089, worker 1000157, chicken 1000042 ×5; dummies farmer_01_path..., chicken..., feedback_door). **Data = another file, the `.fc` beside the placed variation's `.cfg`;** for first cfg `_field_01` and the 7 variations without `.fc`, no FeedbackController people in the game.
  2. **`Tourism Ship 02`, asset 100433** (template `FeedbackVehicle`): asset `FeedbackController` only `DefaultFeedbackSequence Work`; cfg `data/graphics/vehicle/tourism_ship_02/tourism_ship_02.cfg`; no `tourism_ship_02.fc`. Sister `Tourism Ship 01` 100432 (`tourism_ship_01.cfg`) has `tourism_ship_01.fc` (1 config, `ActorCount 1`, dummies `sitting_static_0/_1`, loops Default/Work, GuidVariationList 1000163 `tourism_01_normal_m`, 1000161 `tourism_01_normal_f`, label `tourism_sitting_static`); 100434 and `Workforce Ship` 101743 also `DefaultFeedbackSequence Work` and no `.fc`. **Asset only sets wanted state name; no `.fc` means no track and no FeedbackController people;** sister ship's people come from its own `.fc`, not shared by asset/template.
  3. **`entertainment_musicpavillion_empty`, asset 113452** (`CultureModule`): asset `FeedbackController` only `NightBehavior HideNone`; cfg `data/dlc02/graphics/buildings/cultural/music_pavilion/music_pavilion.cfg`; no `music_pavilion.fc`. Populated pavilion assets 112486 / 114148–114151 (`music_pavilion_a..e.cfg`) each have their own sibling `.fc` (~51 KB): `music_pavilion_a.fc` 9 configs, 75 position dummies (`violin...`, `director...`, `bass_01/02...`, `trombone...`), actor GUIDs 112321 `special_orchestra_director_01_m`, 112320 `special_orchestra_violin`, 112317/112318 basses, plus residents/tourists. **Empty module has no people; the orchestra comes only from the `.fc` sibling of the chosen `_a..e.cfg`.**
  - Extra same pattern: `137996 service_colony01_02 (Chapel)` (eoy21) has `DefaultFeedbackSequence Work` and cfg `data/eoy21/.../chapel/service_colony01_02.cfg` with no `.fc`, while the identically-named `data/graphics/buildings/public/service_colony01_02/service_colony01_02.cfg` has `.fc` (preacher 1000251, gardener 101623, residents); full folder path rule, no basename/shared fallback.
- **(b) Reader chain and proof that no `.fc` means no FeedbackController people (PROVEN bytes).**
  - **`.fc` path rule `0x140ca8960` (`rdgs::CGUIDVariation::GetFilenames`):** lowercases wstring at `info+8` (chosen `.cfg` path), builds `.fc`: `0x140ca8c88 48 8D 1D 51 9B 46 04 lea rbx,[0x1451127e0]` (`.fc`, length 3 at `0x140ca8c93`), `0x140ca8cc4 E8 E7 98 3A FF call 0x1400525b0` (replace `.cfg`/`.prp` suffix with `.fc`; `.prp` at `0x140ca8d02`), `0x140ca8d37 E8 C4 09 3D FF call 0x140079700` exists probe, `0x140ca8d3e 75 28 jne 0x140ca8d68`; if missing output string cleared; no rewrite to another folder.
  - **`.fc` loader `0x140ca7ed0` (`LoadFcFile`, log string `0x145112930`):** calls path rule at `0x140ca7f3f`; opens file `0x140ca8081 call 0x14007ee90`; `0x140ca8088 0F 84 84 03 00 00 je 0x140ca8412`; on success only calls `.fc` root reader `0x140ca812a call 0x140cab680`; on fail logs `0x145112910 "Could not load GUIDConfig({})"` (length 0x1E at `0x140ca859e`) and returns without root reader; no fallback. Other loaders do same: `0x140ca74f0` (`0x140ca77ea`), `0x140ca9150` (`0x140ca9283`, via `0x140cadec0` at `0x140cae006`).
  - **`.fc` root reader `0x140cab680`:** `0x140cab7ca 49 89 86 40 03 00 00 mov [r14+340h],rax` allocates `FeedbackDefinition` (vtable `0x14549a968`) and stores at info **`+0x340`**; reads `FeedbackDefinition` tag `0x1451129a8` at `0x140cab7e7 call 0x14008b120`; fills configs `0x140cab81f call 0x140cc91f0` -> `0x14402ca20`; `DummyRoot -> +0x2c8`, `SplineData -> +0x330`; object-info ctor `0x140ca8da0` zeroes `+0x2c8` (`0x140ca8f6d`) and `+0x340` (`0x140ca8f74`); within GUIDVariation/object-info code only non-zero writer of `+0x340` is `0x140cab7ca`. FeedbackController asset settings (`0x14200ed90` -> struct from reader `0x1422115a0`) carry only state/night fields (`DefaultFeedbackSequence +0x10`, `DefaultActorVariation +0x1c`, etc.; `0x140d56500` reads `+0x1c` at `0x140d566cd`, `+0x10` at `0x140d5678f`); no actor list/script path.
  - **Track creation gated `0x140d56500`:** host at `controller+8` -> object info `host+0x30` (`t2 = q[host+0x30]`); `0x140d56576 4D 8B BF 40 03 00 00 mov r15,[r15+340h]`; `0x140d5657d 4D 85 FF test r15,r15`; `0x140d56580 0F 84 53 02 00 00 je 0x140d567d9` -> returns with `controller+0x30` (track) still 0; empty `FeedbackConfigs` also returns (`0x140d5658e je`); only then `0x140d566ea E8 C1 E3 17 00 call 0x140ed4ab0` spawner. Callers only `0x140d558a0` (sites `0x140d558fb/92d/a14/ab2/b0b`) and `0x140d56e50` (`0x140d56f12`).
  - **Spawner `0x140ed4ab0`:** `0x140ed4ab3 0F 84 FD 03 00 00 je 0x140ed4eb6` (arg2 FeedbackDefinition null returns); `0x140ed4aed`/`0x140ed4afe` iterate `[arg2+8]..[arg2+0x10]` FeedbackConfigs; `0x140ed4b14` loads each config; `0x140ed4b29` checks `+0xb8 & 1` (MainObject); `0x140ed4b53 call 0x140cdaa00` rolls CreateChance `+0xb0`; `0x140ed4c2f call 0x14402b6e0` rolls `[ActorCount, max(ActorCount,MaxActorCount)]`; actor cfgs from config GuidVariationList. Event 5 in `0x140d558a0` calls `0x140ed4ab0` only on existing track (`0x140d559d2`), and `CurrentSequence` start `0x140d56890` needs track `+0x30` and `track+0x40` non-null.
  - **Conclusion:** for a placed 1800 object with no `.fc` beside its own `.cfg` path, `info+0x340` stays 0 -> `0x140d56500` never creates a track -> `0x140ed4ab0` never runs -> **the game's FeedbackController system puts nobody on it.** No asset-self, template, shared-group or basename fallback in the exe.
  - **confirmed 2026-12-27** (checks, read again in the installed exe): the `.fc` with the name of the `.cfg` itself (`0x140ca8c88..0x140ca8d3e`), and without it or with an empty list no track (`0x140d56576..0x140d5658e`). `0x140d56e50` calls the spawner itself too (`0x140d56ed3`), but only for a track that is there (`0x140d56e91`), so the conclusion holds. For our program: those 133 (and the looks without a `.fc` of their own) show nobody, as in the game; nothing to mend.
- **UNKNOWN (Anno 1800 piece):** any non-FeedbackController source of visible people on these objects (ship passenger/tourist rendering, street-life/AreaFeedbackManager, population/dummy visuals, quest scripting); callers/purpose of third `.fc` loader `0x140ca9150` via `0x140cadec0`; why authored assets carry vestigial `FeedbackController` blocks without `.fc`.

## What the games themselves leave out, on the showpieces (F28, 2026-12-28)

- STAYS AS SHIPPED (the lead's word, 2026-12-28): `coliseum_large.cfg` of Anno 117 has two ships of the sea battle that nobody can show. Its
  figures 28673 and 28674 name `events/naumachia/ships/ship_01.cfg` and `ship_02.cfg`, and no archive has either. They are told as NOT
  FOUND; no other ship stands in for them.
  What Anno 117 does ship: `events/naumachia/ship/roman_ship_01.cfg`, `roman_ship_02.cfg` and `celtic_voada_ship.cfg` (folder `ship`). That these
  are the ones meant is a guess, so nothing takes their place.
- CHECKED: 13 showpieces, each with `--ask object` and one picture without a window (`--check --short`), looked at one by one. Anno 117: the
  coliseum, the hippodrome, the Roman baths, the Egyptian lighthouse. Anno 1800: the Palace, the World's Fair, the last looks of monuments 02,
  04 and 05, the airship hangar, the clipper, the battle cruiser, the skyscraper. All are whole and lit, and nothing is missing that is shipped. Also gaps
  of the files: 4 orders of the hippodrome and 1 of the baths for sequences that do not exist, and one ice cream of `monument_05_04` without a picture.
- NOT CHECKED: other sides and close views of them, and their shows.

## Which modules a building owns: fields, wings, enclosures (F30, 2026-12-28)

User: "every farm has farmfields and every building that have extensions to make it complete building are missing".

- ADDED: `rust/files/src/modules.rs` reads for each building with `ModuleOwner` what may be built for it (`ConstructionOptions/ModuleGUID`,
  `AdditionalModule`, Anno 1800 also `FertilizerModuleData/Module`) and how many (`ModuleLimits/<kind>/Limit`, the kind is the module's
  `BuildingModule/ModuleType`; what an asset leaves out stands in its base, its template or properties.xml).
- COUNTED, each game from its own files:

| | buildings with modules | different modules | modules without a shipped file |
|---|---|---|---|
| Anno 1800 | 61 | 95, and 145 filled enclosures that items make | 0 |
| Anno 117 | 45 | 59 | 0 |

- The tag stands in two more assets of Anno 117 that are settings and own nothing (6000017, 149721).
- Anno 117 names a folder of pieces for a field (`Polygon/Path`, 13 to 28 pieces) and no single file.
- NOT SAID by the data, so told as "no limit in the data": the wings of the Palace, the oil pumps (101331, 1010561), the gas pump (112690).
- ADDED: the card says "Owns: up to 72 Potato Field, ..." and a click copies every module with its GUID and files; the Debug report and `--ask object <game> <cfg>`
  list the same (`rust/app/src/owned.rs`). Data that cannot be read is said there as NOT FOUND; that line was not run on damaged data.
  Since 2026-12-28 that is the line "Modules" at the top of the card and in the panel "Info", instead of the shorter one that stood there; "Owns" under "Model"
  is gone. CHECKED with the lists of both games: 61 objects of Anno 1800 and 45 of Anno 117 say it once.
- NOT DONE: which item fits into which zoo, museum or garden; ~~the unit of `ModuleBuildRadius`~~ (done, `placement.rs`). **confirmed 2026-12-28 (job 104):** the unit is **tiles** in both games (1 unit = 1 tile = 1.0 world position). Anno 117: measured from the owner object position `(f[+0x9c],f[+0xa4])` to the centre of the candidate module's footprint tile rect +0.5, using `R_eff = ModuleBuildRadius + max(trunc(max(w,h)/2))`; Anno 1800: from owner Position `(f[+0x40],f[+0x48])` to candidate footprint tile centres `(x+0.5,z+0.5)`, allowed iff at least half the candidate rect cells are inside `R²`. Details: `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md` Job 104 (b) and `docs/anno1800/engine/runtime/ANNO1800-OBJECT-STATE-MAP.md` Job 104 (c).

**Where the games themselves put them (F30b, 2026-12-28).** `rust/files/src/layouts.rs` reads whole farms as they are shipped:
`Layouts::of(game, owners, cfg)` gives each with its modules, the `.cfg`, place and turn of each (`file`, `beside`), and the
borders of the drawn fields.

| source | game | farms | kinds | modules | time |
|---|---|---|---|---|---|
| stamps every player starts with, `data/config/defaultstamp/` | 1800 | 5 | 4 | 215 | 0.01 s |
| finished islands of scenario 3, `.a7m` | 1800 | 9 | 5 | 613 | 0.2 s |
| three saved cities of the game's benchmark, `.a8s` | 117 | 761 | 21 | 1,353, and 418 drawn fields with 133 fences | 3 to 4 s |

The stamps were counted WRONG until 2026-12-29 (9 farms, 1,361 modules): `ComplexOwnerID` 0 names nobody, and the stamp `schnaps` has it for its four potato farms and all 288 fields, so that each farm got all of
them; and a field at the place 0, 0 was left out, because the format leaves out what is 0 (one each of the potato and the banana farm). **[Job 222A, confirmed 2026-12-30: 16 defaultstamp files / 567 entries: 220 nonzero (5 main buildings + 215 modules in 4 stamps), 346 zero + 1 missing tag (`fishery`) = 347 name nobody; `schnaps` 297 entries all 0.]**

- Anno 1800, 8 of 61 (one kind is in both sources): potato, banana, cattle (scenario), corn (scenario), alpaca, goose, sanga, airship platform. None for the Palace, a zoo, a museum
  or a garden. Anno 117, 21 of 45: Latium and Albion; none of the Egyptian and Greco-Roman ones.
- FOUND IN THE DATA, not in the exe: a building tells its modules in `ModuleOwner/BinArray` as steps from one object number to the next (less 1;
  the last entry is none). All 612 modules of `scenario03_l_04` with the part `BuildingModule` and all 1,353 of the cities are named that way, none twice, and no number leads nowhere. **[Job 200, WRONG on "the last entry is none" and on "not in the exe", 2026-12-29: last 8 bytes are two u32 special-module indices (AdditionalModule then FertilizerModule, 1-based; 0=none), not a sentinel/module; writer/loader found in both exes (1800 0x14108b5e0 save 0x14108c046..0x14108c2dd/load 0x14108bd71..; 117 0x143601720 save 0x143601aa5..0x143601c37/load 0x143601810..); all shipped examples have both 0; step formula confirmed; see ANNO1800-OBJECT-STATE-MAP.md / ANNO117-OBJECT-CONDITION-BITS.md "Job 200".]** **[Job 222A, confirmed 2026-12-30: `0x14108b5e0` writes `n*8+8` B steps from `prev`, last 8 B are two u32 special-module indices (AdditionalModule then FertilizerModule, 1-based; 0 none); step formula confirmed.]**
- `Direction` against `Mesh/Orientation`: the same turn for all 22,920 upright objects of the maps of Anno 1800 and all 259,436 of Anno 117. **[Job 200, confirmed only for tag-form map documents, 2026-12-29: saves write Mesh/BinArray[0..15] (16 B quaternion, zero when within 0.001 of direction-derived quat) not Mesh/Orientation; 117 benchmark .a8s have 0 Mesh/Orientation under <Mesh>, 60,045 Mesh/BinArray; see "Job 200".]**
- `Variation` is the place in the asset's list of looks, from 0. The function that gives an asset its look takes that entry; a number past the end
  counts on from the start: place = `Variation` modulo the number of looks (unsigned). Anno 1800 0x140ca60e0 (at 0x140ca618e), Anno 117 0x143794ac0 (at
  0x143794b51), jobs 96 (e) and 97 (e), confirmed 2026-12-28. `layouts.rs` uses it to say which `.cfg` stands there; it reads nothing of this in the exe.
  Found again: Anno 1800 in the getter of `Object/Variations`, property 345; Anno 117 property 409. A skin has a list of its own, without the modulo.
  CHECKED 2026-12-28: no module of a shipped layout or of 33 saved games has a number past the end, so nothing looks different today.
- `Dir` of a stamp turns as `Direction` does, was INFERRED, PROVEN for Anno 1800 2026-12-28 (`checks`, and read again here). 0x140b45af0 to 0x140b45bc1 puts
  down each thing that a stamp holds, with a = the turn that the stamp is laid with: place = (x cos a - z sin a, x sin a + z cos a) + the place of the stamp **[Job 177, confirmed 2026-12-29: `0x140b45b0d..bc1`, `a = f[base+0x4c] - f[record+0x88]`; see ANNO1800-OBJECT-STATE-MAP.md "Job 177".]** **[Job 223, confirmed 2026-12-30: same code 0x140b453e0 serves pipette/move preview and commit through 0x140b47cb0; see "Job 223".]**
  + 0.5 of a tile on both axes; turn = a + `Dir`, brought to the next quarter: floor((turn + pi/4) / (pi/2)) x pi/2. `Layout::beside` leaves the rounding out,
  because all modules of the shipped stamps stand by quarters already (the test looks). Not read for Anno 117, which ships no stamp.
- Known since 2026-12-29 (`ANNO117-OBJECT-CONDITION-BITS.md`, "What the game lays on a drawn field"): the four bits of a tile are its triangles towards +x, +z, -x and -z, and which pieces the game puts into a drawn field. The 6 cattle modules of
  `scenario03_storyisland_04` name no building and no building names them, so they are left out.

**From saved games (F35, 2026-12-28).** Yes: `layouts::saved(file, owners)` reads a player's own save (`.a7s`, `.a8s`) with the reader that
was made for the cities of Anno 117, and gives the same `Layout`s. Nothing in the window calls it yet.

- CHECKED with the 33 saves on this computer, read only (sizes and times of the files unchanged): all are read, 0.8 s each in Anno 1800
  (40,000 objects) and 0.08 s in Anno 117. No object number stands twice, every module that is named is there, and every one has its file.
- Anno 1800, 29 saves: up to 24 buildings of 5 kinds in one, 9 kinds in all: grain, hop, potato, sheep, pig, cotton, hibiscus and goat farm, and the
  heavy industry of the New World. Except for the potato farm none of these is in a shipped layout.
- Anno 117, 4 small saves: no building with modules in them. Only the shipped cities show that this works for Anno 117.
- A save holds the buildings of all who play in it. Whose a building is, is not told; nobody has looked for it.
- No palace, zoo or museum was in these saves: not seen yet, though they name modules in the same way (`ModuleOwner`).
- Which saves the games ship: Anno 117 the three of its benchmark (`data/script/benchmark/*.a8s`, 5 to 8 MB, 761 buildings with modules, what `Layouts` has
  today); Anno 1800 none, only the maps with finished islands.
- NOT done: choosing among several layouts of one building.

**Where the saves lie (F36a, 2026-12-28).** `Saves::read(game)` in `rust/files/src/saves.rs` takes the names from the exe of each game, and `all(documents)` lists what
is there, with name, time and size, the newest first. Without one of the names it is None: NOT FOUND, and the window has to let the player choose a file.

- Both games: `<documents>/<the game>/accounts/<account>/<profile>/<name>`, ending `.a7s` in Anno 1800 and `.a8s` in Anno 117. The file `accountdata`
  beside the profiles has the same ending and is no save.
- Anno 1800: 0x140a70e20 puts the folder of an account together (`accounts` at 0x140a70f64); 0x140a70cd0 names the account's own file (`accountdata` at
  0x140a70d05, `.a7s` at 0x140a70d1a); the game's folder is the one of engine.ini (0x140a71800).
- Anno 117: 0x143214560 names the game's folder, 0x143214830 puts `accounts` in; 0x1431143f0 makes the list of saves: it looks for the ending in that folder.
- Found again by the texts `accounts` and `accountdata`. Our program reads all these names in the exe at run time and types none.
- CHECKED on this computer: 29 and 4 saves found, as many as there are, in 1 ms. What a save holds takes 0.8 s to read in Anno 1800, so never in the thread
  of the window, and one after the other.
- Memory, the highest of the whole test process: the largest save of Anno 1800 here 724 MB, of which 615 MB are also needed without it (the lists of the game);
  the three cities of Anno 117 1,127 MB instead of 241 MB, for each is about 100 MB unpacked.
  Since F37 (2026-12-28) no longer: a map is read one object after the other (`filedb::visit`) and not as a tree of all its tags. Highest memory of the test
  process, before and now: the three cities of Anno 117 1,124 and 334 MB (240 MB without them), the largest save of Anno 1800 723 and 616 MB (616 without
  it); time 5.2 and 1.9 s, 0.8 and 0.45 s. After the reading 2 MB more than before it are in use (Anno 1800: 10). The layouts are the same, by a number made
  of all that is in them: 761 of Anno 117, 18 of Anno 1800, 2 of that save.

**The ground that a building and its modules take, and what they may stand on (F38, 2026-12-28).** `rust/files/src/footprints.rs`, both games, each by its own
files; nothing is read in an exe. For the building plot: `Ground::read(cfg, game)` gives the tiles of one `.cfg`, `turned(quarters)` the four turns, `Rules::read(game)`
what the assets say, and `Rules::piece(guid, files, spots, game)` all of it for a building or one of its modules. Nothing in the window calls it yet.

- What was there already and is used: the outlines of the .ifo (`markers.rs`), whether the middle lies on a line (`work_area::is_whole`), the radius of the owner
  (`modules.rs`), the spot (`whole_building.rs`). The quay (`quay_1800.rs`) has tiles of its own, for its pictures.
- Shape: `BuildBlocker` of the .ifo, a tile is 1 x 1 and counts when its middle lies inside. All 54 + 45 buildings with modules and their 314 + 38 module files run
  along the lines of the tiles, and all looks of one asset take the same number. Without ground: `harbor_main_01.cfg` of Anno 1800 alone
  (WRONG since 2026-12-29: it has 7 x 6 tiles, see the next line).
- **Ground on no grid, Anno 1800 (2026-12-29, job 140; 0x141fbdd40 read again whole, confirmed 2026-12-29).** The function makes the tiles of an object out of
  the `BuildBlocker` outlines of its .ifo while that is loaded (called at 0x140caabdd; found again by the text "BuildBlocker" in the caller 0x140ca9660). The corners
  are not rounded. Along x and z each: beginning = floor(least corner * 2) / 2 (0x141fbde5d, 0x141fbde73), number of tiles = ceil(highest corner - beginning)
  (0x141fbde8e, 0x141fbdea8), the middle of tile i = beginning + i + 0.5; it is taken when it lies inside one of the outlines (even-odd, 0x141fbdf73 to 0x141fbdff9: a side
  is crossed when (az >= z) != (bz >= z) and its x there is >= x). An outline without any extent is left out. Ours: `work_area::grid_1800` and `on_lines`,
  `footprints::Ground::of`; the building plot lays such a piece then. CHECKED on all .cfg files with ground: 2,950 have the same tiles as before, 74 had none and
  have some now (the harbour of the docklands 42), and one gets none in the game either: `boardwalk_end_1x1.cfg`, 0.4 of a tile deep, with no middle
  in it. Not built: an outline of fewer than three corners is 1 x 1 in the game (no shipped file was looked for). Anno 117 is not read: ground on no grid stays NOT FOUND there.
- Turned by `Direction` d: (x, z) to (x cos d - z sin d, x sin d + z cos d), in quarters.
- What it may stand on: Anno 1800 `Building/TerrainType`, one of six (of 2,196 assets 1,889 Terrain, 185 Water_Including_Coast, 81 Coast, 16 Beach, 15
  Terrain_Including_Beach, 10 Water_Excluding_Coast). Anno 117 `TerrainType2`, one or more (of 880: 745 NormalLand, 44 Water;Coast, 30 Coast, 21 Embankment, 20 Marsh, 11
  Coast;NormalLand, 7 Water;Coast;NormalLand, 2 MarshStatic), and `CanBeBuildOnAreasWithState` (832 FullyClaimed).
- `BuildingModule/PlazaSize`: above 0 many are laid in one go ("allows drag build of farmfields", says the game's own description in Anno 1800). What the number means is
  not looked up. The fields of Anno 117 with a drawn border have no tiles of their own: the game puts the pieces in (mended 2026-12-29: `rust/app/src/fields/pieces.rs` does so by its rule, `ANNO117-OBJECT-CONDITION-BITS.md`, "What the game lays on a drawn field").
- CHECKED with all farms that the games ship (`the_farms_of_the_games_stand_on_one_grid`): Anno 1800 826 modules (1,972 until 2026-12-29, with the fields of a stamp counted
  for each farm) and Anno 117 1,170 on one grid with their building, none on another. Two fields of a corn farm of `scenario03_l_04` stand in the place of another one: the file has them twice. The modules look the same after half
  a turn, so which way round is checked with the lopsided buildings of all maps: on another building stand 5 of 238 in Anno 1800 and 57 of 689 in Anno 117; turned the other way it
  would be 14 and 470. Why those 5 and 57 do is not looked up. **Update 2026-12-29:** of the 5 four are two pairs that the map has in one place, which says nothing of the
  turn; without such pairs it is 1 of 234 against 14 in Anno 1800, and the same as before in Anno 117.
- **"May this module stand here, and if not, why" (2026-12-29, for the window's "Lay out", W20)**: `rust/files/src/plot.rs`. `Plot::new` once for a building (slow, reads the .ifo of each look), then
  `snaps`, `refuses`, `at` and `border` with each move of the mouse (the longest call 1.5 ms, with up to 127 pieces laid). The reasons: taken (by the building or by which piece), too far, no more
  allowed, touching nothing, not on this grid, no ground of its own, unknown. Not told, because a map says it: the kind of ground, whose land, the same harbour. `may_stand` tells whether a kind
  may lie straight and slanted, `tiles` the tiles a piece lies on, for its outline.
  - **A straight and a slanted piece in Anno 117, PROVEN:** both are counted in quarters of the same tiles. The check of a place (0x14352af20: it walks through all that forbids a place) hands what a piece takes
    to one function (0x14226e6c0), which names a tile and one of its quarters each time: 0 at +x, 1 at +z, 2 at -x, 3 at -z (bytes at 0x14555fc30). Straight: all four of each tile (0x14226ea00). Slanted: row by
    row, at the border only those inside (0x142271600). The step (a, b) of the slanted grid is the two quarters on both sides of the line between two tiles: a - b even: x = (a - b) / 2, z = (a + b) / 2, the quarter
    0 of (x - 1, z) and 2 of (x, z); a - b odd: x = (a - b - 1) / 2, z = (a + b - 1) / 2, the quarter 1 of (x, z) and 3 of (x, z + 1). Found again by the four bytes 00 01 02 03 that both walks count through.
  - **INFERRED:** that a shared quarter forbids the place. What the check asks for each quarter (0x143574620) goes on in code that was not read. **[Job 242, confirmed 2026-12-31: `0x143574620` is a 5-byte thunk `E9 BB 91 4B 0C` jumping to protected `0x14fa2d7e0` (>=0x1478ed000, body NOT read); per-quarter code still unread; "shared quarter forbids" stays INFERRED; see `docs/shared/fixes/ground-water-and-placement.md` Job 242.]** **UNKNOWN:** the box of tiles around a slanted piece for the
    radius; so its radius is told only where one tile more or less makes no difference.
  - **Without a radius every module has to touch, PROVEN 2026-12-29 (each game in its own exe).** `ModuleBuildRadius` 0 means "modules have to be build adjacent" (the words of properties-toolone.xml). While one
    builds, the game takes the modules of a building into a list and sorts it: Anno 1800 0x14108dcc0, Anno 117 0x143603540. It starts with the building, takes off the list what touches it, then what touches that,
    until nothing more is found. What is left in the list loses its mark that it may stand (Anno 1800 0x140b467e0, Anno 117 0x14351cdb4: a 0 into byte +0x40 of its entry). With a radius, or in a harbour that is free
    for them, nobody has to touch.
    - Touching on one grid (Anno 1800 0x141faa980, Anno 117 0x1422a08d0): shared(axis) = min(ends) - max(beginnings) of both rectangles, in tiles; it is >= 0 along both axes and > 0 along one. So a side on a side;
      a corner on a corner is not enough.
    - A straight and a slanted piece (Anno 117, 0x1422a0ae0 to 0x1422a0c11): a corner of one lies on a side of the other, not at its end. With the straight one from (x0, z0) to (x1, z1) and the slanted one from
      (a0, b0) to (a1, b1), a = x + z, b = z - x: x1 + z1 = a0 and b0 < z1 - x1 < b1, and so on for the eight corners (`touches` in plot.rs has all).
    - Both games can also ask that a tractor barn or a fertilizer silo touches the building itself (`AdditionalModuleMustBeMainBuildingAdjacent`, `FertilizerModuleData/MustBeMainBuildingAdjacent`). No shipped file
      of either game sets that, so it is not built.
    - Used for: `refuses` says `Loose`, and `hanging` tells of each piece whether it still hangs on the building (after one between was taken away). Found again by who calls the reach of a module (117: 0x143604fb0) and
      by the property 291 (1800) or 346 (117) asked beside it.
    - CHECKED: in the farms that the games ship, all 791 modules of Anno 1800 whose building has no radius hang on it; in Anno 117 all shipped farms have a radius, so there the rule rests on the exe alone.
  - **UNKNOWN: a limit of 0.** properties-toolone.xml says "set to 0 for unlimited modules" for `ModuleLimits`; the place in the exe that compares was not read. Then `refuses` says "not known", never "full".
  - CHECKED: all farms that the games ship, laid piece by piece: 826 pieces in Anno 1800 and 1,345 in Anno 117 (173 of them slanted) may stand as they do, none is refused once its neighbours lie there, 8 slanted ones at the edge are unknown.
    Every file of an owner or a module that names a ground takes a whole rectangle. Of 828 modules of Anno 1800 two are in the file twice, so 826 are laid; of 1,353 in Anno 117 1,172 are straight on the map and 181 slanted (173 and the 8).
    WRONG, 2026-12-29: "no shipped farm has straight and slanted pieces together". Four of Anno 117 have: two marsh farms for aurochs (8 straight and 2 slanted modules),
    one for sheep (3 slanted ones at a straight building) and one for pigs (2 straight ones at a slanted building). None of their pieces is refused.
- **The slanted grid and the radius, built since 2026-12-28 (job 104)**: `rust/files/src/placement.rs`, both read in the exe of the game; the formulas stand at its head.
  `Placement::slanted` tells what a piece of Anno 117 takes when it stands an eighth of a turn to the map, and on which of the two grids (`AllowAQ00`: its first corner on
  a crossing of the tiles; `AllowAQ10`: in the middle of one). `Placement::reach` and `is_near` tell how far a module may be from its building, in tiles: Anno 1800 asks
  for at least half of its tiles inside, Anno 117 adds half the longer side of the largest module and asks for the middle one.
- CHECKED with the farms the games ship (`the_farms_of_the_games_stand_as_their_games_allow`): 828 modules of Anno 1800 (1,974 until 2026-12-29, with the fields of a stamp counted for each farm) and 1,170
  straight ones at the straight farms of Anno 117 are all near enough; the 260 slanted pieces of the slanted farms (84 buildings and 176 modules; 145 on the one grid, 115 on the other) have their corner exactly on it, none
  on another. Not told apart by any shipped asset: which grid is which (each allows both or neither), so that rests on the exe alone.
- OPEN: how a slanted module of Anno 117 counts for the radius at its edge (its rectangle comes from 0x14a171ec0, not read again); the harbour of `AllowModulesInSameHarbor`, which
  needs a map.

## Which ground a building works on, and its trees (F33, 2026-12-28)

A woodcutter needs trees around it, a beekeeper a meadow. `work_area.rs` in `rust/files` tells for each such
building which tiles belong to that ground, how much must be free, and which tree objects the game's data names.
It draws nothing; the window and the picture take it from there.

**What the asset says** (`FreeAreaProductivity`; what is missing stands in the template, then in properties.xml):
`InfluenceRadius` in tiles, `FreeAreaType`, `CutTree`, and how much is needed. Anno 1800 says a share
(`NeededAreaPercent`), Anno 117 a number of tiles (`NeededArea`).

**Which tiles** (both read in the exe with `code`, confirmed 2026-12-28). r = the whole part of `InfluenceRadius`, not
above the largest, not below 1. x and z are the middle of a tile seen from the middle of the building, in tiles. Where
the middle of the building lies on a line between tiles, x (or z) is a whole number + 0.5, else a whole number.

| | Anno 1800 | Anno 117 |
|---|---|---|
| largest r | 30: 0x140d5ca25 in 0x140d5ca00, which gives everybody the radius | 20: 0x14372825b in 0x143728200, the same |
| least r | 1: 0x140d5d00f | 1: 0x143729257 |
| the 0.5 | loaded at 0x140d5d11a | loaded at 0x142d01085 |
| a whole tile is in it | x² + z² <= r² (0x140d5d150 to 0x140d5d198, in 0x140d5ca40, which counts the free ground) | x² + z² < r² (0x142d0110b in 0x142d00f40, which makes the list of tiles for a radius once and keeps it) |
| parts of tiles | none | a tile outside has four quarters, the triangles at its sides; one is in if the tile past its side is inside and also a tile past a side beside that one (0x142d01274, 0x142d014d8). It takes the steps off the rim |
| found again by | the bytes in `Rule::read` | the bytes in `Rule::read` |

Our program uses it for `Areas::tiles`; the three numbers are read from the exe at run time. If the bytes are not there,
the reader says NOT FOUND and gives no areas. In both games a tile then counts only if it is free and on the same island,
which only the ground can say.

**What the free tiles are worth (F47, 2026-12-29, `Areas::counted`).** It gives the free tiles, all tiles, how many are needed and
the productivity, from the outline of the building, whatever else stands there, and other such buildings near by. Both games count
in another way (jobs 119 and 120; the instructions named here read again today, confirmed 2026-12-29):

| | Anno 1800 (0x140d5ca40) | Anno 117 (0x143728bc0) |
|---|---|---|
| all tiles N | every tile of the circle, counted before it is looked at (0x140d5d198, then `inc edx` 0x140d5d19e): also those that the building stands on | not used by the game; told are the tiles of the circle |
| a tile, or in Anno 117 a quarter, is not free | anything stands in the box of 1 x 1 around it. The building itself is not left out there: a hit ends the tile (0x140d5d45b) | something stands on it (0x143728410) |
| other areas near by, measured from their middle, half a tile further if it lies on a line (0x140d5d726 to 0x140d5d75f, 0x1437297ad) | of the same kind: the tile counts 1 / (1 + n). Of another kind with a higher `Prio`: it is gone (0x140d5d76a) | the same for each quarter (0x14372980d, 0x1437297db) |
| free | S = the sum over the tiles | the smaller of int(W) / 4 and r * r * 270 / 100, both whole; W = the sum over the quarters (0x14372995f to 0x14372999b) |
| needed | `NeededAreaPercent` of N | `NeededArea` tiles |
| productivity | S * 100 / N >= percent: 1; else least + (1 - least) * (S * 100 / N) / percent (0x140d5df04 to 0x140d5df31) | free >= needed: 1; else least + min((1 - least) * free / needed, 1) (0x143729ae4 to 0x143729b6e) |

`least` is `MinProductivityFactor`; no asset of either game names it, and both exes then have 0 (0x142247187, 0x14292f189). The 270 is
read from the exe at run time.
CHECKED: every area of both games, the building alone on free ground: the lumberjack's hut of Anno 1800 (radius 9, 80 %) has 256
tiles, 240 free and needs 204.8; the players' wiki says 205 of 240. All reach 100 % but the two of the mission "Uncle's island"
(radius 3): 16 of 32 tiles, 83 %. Not looked at in a running game.
Not counted by us: what only a map can say (water, another island, the wrong kind of ground, streets); items; and for the beekeeper of
Anno 117 forest on the ground, which it uses only beside a building.

**Fields that are a meadow for the bees (Anno 117, 2026-12-29, job 134).** On a tile of a `Beehive` area (type 3, 0x143728695) that a laid field covers (bit 8,
0x14372869f) the game asks the field's asset for `Polygon/CountsAsMeadowForBeehives` (byte +0x2c, 0x143728710, `sete`: taken only if it is 0; the tag is read at
0x14276f580 to 0x14276f5a1, found again by its text). So flax, sesame, lavender, pomegranates, herbs and dye plants leave their tiles free for a beekeeper; every
other field and every building takes them. These instructions were read again, confirmed 2026-12-29; that the kind of field at 0x14d2bb250 lets all of them
through was read by `checks` only. Ours: `Areas::leaves_free(area, guid)`; who calls `Areas::counted` says "not taken" for such a field. 11 assets say it
themselves, and four take it from those (the dry ones of flax, sesame, lavender and pomegranates): 15. The building alone counts as before.

The middle comes from the `BuildBlocker` of the .ifo: a building covers whole tiles, so the lines between tiles are where
its corners are a whole number away. All 46 buildings give a clear answer. That the game sets them down like this is
taken from the corners, not read in the exe.

**The trees** do not stand with the building but with the region: `Region/Trees/<FreeAreaType>` has the asset (`GUID`), how
densely (`PlantPercent`) and which kind goes first (`Prio`). A building names its regions in `Building/AssociatedRegions`,
as `RegionID` calls them. The exe of Anno 1800 takes them from there too (0x140d5e180 and 0x140d60cc0 read entry number
`FreeAreaType` of the region's list). The asset lists its objects in `Object/Variations`: .prp files in Anno 1800,
.cfg files in Anno 117. All that are named are shipped.

- Anno 1800: Moderate 100721 (80 %), South America 100722 (80 %), Arctic 112784 (50 %), Africa 122967 (40 %) for
  woodcutters; coconut, camphor and citrus trees of the planters have their own.
- Anno 117: Roman 27743, Celtic 27744, Egyptian 149799, 80 % each, for `Forest`. NOT FOUND in the data: any plants for
  `Meadow`, `Beehive`, `Marsh` and `Embankment`; there the region says a percentage at most. What grows on such ground is
  what the island's own files put there.
- **confirmed 2026-12-28 (job 103, Anno 117 raw `code`/`bytes`):** Region `Trees` has six enum-indexed entries
  (`None, Forest, Meadow, Beehive, Marsh, Embankment`; reader `0x1427caa20`/`0x1427c9ea0`, tags `GUID`/`Prio`/
  `PlantPercent`, config `+0xDC + i*12`, stride 12). The Anno 117 **work-area fill does not use `PlantPercent` or the
  `0xB0BF` hash**: handler `0x14412d1b0` (event `0x1E678385:0x0F68E86E`) plants one tree on every whole tile whose four
  quarter bits are all set in the free-area grid (`0x14372b0b0`), so density is 100 % of fully free whole tiles and rim
  quarter tiles get none. Tree asset = `Trees[1]` (`Forest`) GUID (`0x142ccba20` reads config `+0xE8`). `PlantPercent` is
  read only by the Tree Painter `0x142d3ae80` (hash `seed*0xB0BF + ((z<<16)+x)`, `% 100 < PlantPercent`) and preview
  `0x143513790`. Formulas and bytes: `docs/shared/fixes/animation-and-feedback.md` "The woodcutter's trees, Anno 117
  (job 103)". **WRONG, 2026-12-28 (job 103):** the sentence above can be read as if `PlantPercent` chose the density in
  a 117 work area; it does not (in 1800 job 100 the free-area tick `0x140d5ca40` does use it).

**The Tree Painter of Anno 1800** plants the same assets. Its lists are the `ConstructionCategory` assets 502338 (Moderate,
seven kinds), 502339 (South America, five), 134880 (Arctic, one) and 134879 (Africa, two); the hut's asset does not point
at them, both point at the same trees. So the woodcutter of the Old World has the mixed forest 100721, which the painter
offers as well; those of the Arctic and of Africa have trees of their own, which the painter does not offer. How densely the
painter plants: NOT FOUND in the assets (`PlantPercent` belongs to the buildings).

**Counted** (test `both_games_say_which_ground_a_building_works_on`, 2026-12-28): Anno 1800 27 buildings, read in 0.30 s;
Anno 117 19, in 0.09 s. The tiles include those under the building itself.

| building | r | needed | tiles |
|---|---|---|---|
| 1800 Timber Yard 1010266 | 9 | 80 % | 256, 18 across |
| 1800 Hunter's Cabin 1010558 | 11 | 60 % | 377, 23 across |
| 1800 Bear Hunter 112673 | 13 | 60 % | 529, 27 across |
| 117 Roman woodcutter 2878 | 8 | 80 tiles | 216 with the quarters, 16 across |
| 117 Roman charcoal burner 2880 | 9 | 80 tiles | 258 |
| 117 Celtic eels 5299 | 9 | 140 tiles | 257 |

Not read: of which number the 80 % of Anno 1800 are; how trees are planted, grow and are felled (job 100).

## The build menus of both games, and what makes a building whole (F34, 2026-12-28)

`build_menu.rs` in `rust/files` reads the menu in which a player picks what to build; `whole_building.rs` tells what a
building needs besides itself. Both read only assets.xml with its templates, defaults and texts, at run time; nothing is
typed. The window does not show them yet.

**The menu.** Each game has one asset `ConstructionMenu`: 25000035 in Anno 1800, 41248 in Anno 117. For each region it
names lists of categories; a `ConstructionCategory` has a `BuildingList` of buildings, production chains and further
categories, in the order in which they are shown. A `ProductionChain` names its last building and in `Tier1` who
delivers to it, each with its own `Tier2`, then `Tier3`.

| | Anno 1800 | Anno 117 |
|---|---|---|
| regions | The Old World, The New World, The Arctic, Enbesa | Latium, Albion, Aegyptus |
| tiers | 7, 3, 3, 3 | 4, 5, 5 |
| lists | `CategoryMode/Tier` and `BuildingCategory` (materials, city, harbour, ...); `OrnamentsMode/OrnamentsSource` and `OrnamentsCategory`, not for the Arctic and Enbesa | `LinearBuildingsMenu` with `NeedCategories` (the tiers), `InfrastructureCategory`, `MaterialCategory`; `OrnamentsMenu` |
| categories, each counted once | 189 | 88 |
| chains | 115 | 129 |
| buildings and the like that stand in a list themselves | 1,143 | 359 |
| of these without a file of their own | 17, all streets | 64: painted grounds (`PolygonObject`), streets, canals, stamps, the tools for moving, copying and tearing down |
| numbers without an asset | 0 | 0 |
| a first look that is not shipped | 0 | 0 |
| time | 0.6 s | 0.25 s |

- The lowest tier of the New World (Jornalero, 25000193), in order: Dirt Road, Marketplace, Jornalero Residence, Small
  Warehouse, chain Sawmill from Lumberjack's Hut, chain Fried Plantain Kitchen from Fish Oil Factory and Plantain
  Plantation, Trade Union, chain Rum Distillery, chain Fur Dealer, chain Sailmakers, Small Harbour (8 inside), chain Poncho
  Darner, Caoutchouc Plantation, Orchard (4 inside), Fire Station, Police Station, Chapel.
- The Tree Painter is the first category of the parks: "Temperate Forest" (7 kinds of trees), "Tropical Forest" (5); see
  "Which ground a building works on, and its trees".
- Walls, hedges and aqueducts of Anno 117 are laid of pieces: their look is an empty file or none. For these the reader gives
  the file that they name to show one tile (`MeshGraphStyle/PerSkinConfig/FilePath1x1Preview`), 24 in the menu. **[Job 267, 2026-12-31: confirmed in substance for look (base walls/hedges/aqueduct connectors name `empty.cfg` which is NOT shipped; wall gates use 0-model `gate_stone_empty.cfg`/`gate_wood_empty.cfg` 595 B); "24 in the menu" WRONG/incomplete: 38 menu assets in the four kinds (15 Hedge, 12 Wall (6 MilitaryWall+6 MilitaryGate), 9 aqueduct pieces/buildings, +2 Canal), 32 with FilePath1x1Preview (21 piece previews + 11 bush previews), 6 aqueduct buildings without it; pieces live in `TileSetCfgFolder` folders (315 cfgs in 34 folders), shape only by filename suffix, no shape XML tag, no `_post`; walls/hedges/aqueducts use the same mesh-graph pipeline as streets with slot rows 1..5 (slot 1 Aqueduct strongly inferred, 2 Wall/3 Canal/4 Hedge/5 Sewer inferred); see Job 267 in ground-water-and-placement.md.]**
- Beside the menu Anno 117 has buttons (`AccessButtons`): Buildings, Ships, Units, Favourites, Building Slots, Ornaments,
  each with its icon. NOT FOUND in the data: what stands under ships, units and building slots. Anno 1800 has no ships in its
  build menu.
- Left out: the round menu for a gamepad (`RadialBuildingsMenu`, the same tiers), the buttons a player pins
  (`PinButtonRegions`, `PinButtons`), and what is locked by a tier or a DLC. All that the data lists is told.

**What makes a building whole** (`Spots::whole`): the spot it stands on, the piece that stands apart from it, its modules,
each with the spot that it needs itself, the ground it works on, and the fertility. Empty where the data has nothing.

- The spot: `Slot/SlotType` names a kind (Oil, GoldOre, Clay, River, Mountain, ...). An asset with `SnapsToSlot` has to stand
  on one, an asset without is one. PROVEN for that: 0x1440ae370 in Anno 117, the function behind `GetNeededSlotType` of the
  game's own scripts, gives the kind (+0x12) only if `SnapsToSlot` (+0x10) is set, else 0; the part is read by 0x14282d9f0
  there and by 0x1420d13f0 in Anno 1800, into the same places. Found again by the text `GetNeededSlotType`. Our program does
  not read the exe for it. The place where the game compares the kind of a building with that of the ground was not read.
  **Anno 1800 reader only, confirmed 2027-01-01 by shows (Codex desktop, Astra, Extra High).**
  In the installed 430808600-byte executable dated 2026-11-26 the Slot reader above takes
  `SnapsToSlot` at +0x10 (`0x1420d1415 4D 8D 45 10` prepares its destination), writes the
  `SlotType` word at +0x12 (`0x1420d1578 66 45 89 65 12`), then reads `WorkArea` at +0x14,
  `AutoChangeVariation` at +0x18, `HighlightOnSelection` at +0x19, `SlotCategoryName` at +0x1c,
  `WorkAreaPathSnapDummy` at +0x20 (`0x1420d1602 E8 09 FE FC FF` calls the string reader),
  `WorkAreaSupportsLogistic` at +0x28 and `WorkAreaStayVisibleWithoutSnapPartner` at +0x29.
  Find this reader by the two dummy and visibility tag names. The viewer reads settings in
  `whole_building.rs`. These offsets do not establish the placement test.

  **Mine package and viewer handoff, partly traced by shows (Codex desktop, Astra, Extra High),
  2027-01-01.** Installed Anno 1800, no mods. Reproduce with `1800 asset` for the IDs below,
  `Chains::whole_with` with default additions and `Markers::read` on each distinct CFG.

  1. Advanced Weapons 500029 starts with Iron 1010305 and Coal 1010304. Light Bulbs 500017
     stage 2 (zero-based) also uses Coal. Its stage 0 Sand Mine 1010560 is coastal with
     no Slot property in this asset. Both ore buildings inherit SnapsToSlot from SlotFactoryBuilding7.
  2. Coal requests Coal and WorkArea 1010542, which itself requests WorkAreaCave. Iron requests
     Iron and 1010543, which requests WorkAreaMountain. The two corresponding carriers 100419
     and 1000253 each use the same CFG as their respective work area, name `mining_mountain`
     for both the path snap and Bézier start and set TransformOnlyStartPoint. The work areas
     both name `mining_rail_01.cfg`. Coal slot 1010500 names `workareapath` and sets
     AutoChangeVariation. A CFG name alone cannot identify the role or recover the curve.
  3. All nine distinct files tested shipped (three Coal looks, Iron, two galleries, rail,
     moderate blocker and Sand). In local XYZ the three Coal `mining_ground` markers are
     (0.5,0,0), Iron (0.547051,0.06324143,0.02491695). Gallery `mining_mountain` is
     (1.295553,1.535034,-0.3575808) for Coal and (-0.6158457,0.1837871,0) for Iron.
     Both mines and the blocker have two BuildBlocker outlines, x ±1.5 z ±1.5 and
     x [1.5,6.5] z ±2.5. Coal middle, left, right and Iron have distinct `transporter_spawn`
     XZ positions (-1.195364,-1.013308), (-1.183197,-1.323402), (-1.156686,-1.275362),
     (-1.297808,-0.2828447). None is a world placement.
  4. **MISSING in the viewer.** `whole_chain.rs` supplies `Stage.whole.stands_on`, but
     `chain_scene::kinds` passes only GUID and first look to `furnished`, which starts with
     a default stand and handles modules. The road code transforms `transporter_spawn`
     and mirrors X in `gate`. It has no companion stand or gallery path to reserve.
     `desk/whole.rs` displays the required spot and second piece. In Build,
     `desk/building.rs` supplies a caption and `desk/town.rs` checks grid snap and
     `Piece::may_be` without enforcing a matching free island slot. For a single object
     `files/src/mounts.rs` reports an indexed path CFG as lacking a curve.
  5. **UNKNOWN here.** Island pair selection, transform, variation, occupied or invalid
     placement response, how the road reaches a placed package and what drives running
     gallery feedback. Zero island or visual tests in this probe. Keep mine curves separate
     from Railway streets in Electricity.

- The spots told are all of the same kind, each with the regions that it names. The region is no rule: spot 1010507 (GoldOre)
  says Moderate, and the sets of spots of the New World name it (`MineSlotSet` 141561, 141557, 141559), where the gold mine
  101311 stands. In Anno 117 the spots name no region. Spots of the kind `Random` are left out: what they become is not in the asset.
- The piece apart (`Slot/WorkArea`): the gallery of a mine, the wheel in a river; Anno 117 has another one for a volcano
  (`WorkAreaVulcan`).
- Counted: Anno 1800 40 assets that stand on a spot (the pieces apart are among them, they snap too), 35 that need a
  fertility (`Factory7/NeededFertility`), read in 0.31 s; Anno 117 76 and 50, in 0.10 s.
- The gold mine of Anno 1800 (1010311): spot 1010507, piece apart 1010549. That of Anno 117 (50280): any mountain, piece
  apart 50279, on a volcano 151867.
- The oil refinery of Anno 1800 (101331): its module is the oil pump 101332, which stands on the springs 102498 and
  101062, within `ModuleBuildRadius` 12. A limit for the number of pumps: NOT FOUND in the asset, its template or the
  defaults; the "3" in the user's picture is therefore no limit of the data.

## A production chain with everything that stands in it (F40, 2026-12-28)

`whole_chain.rs` in `rust/files`: `Chains::read` reads the build menu, the spots, modules and work areas once (1.1 s in Anno 1800,
0.8 s in Anno 117), `Chains::whole` gives one chain by its number. Everything comes from assets.xml with its templates, defaults and texts at run
time, only the rule for a work area also from the exe. No window shows it yet.

A chain is a list in the order in which the goods go: who delivers stands before who takes. Each building in it has its look, its customer, what makes
it whole (spot with the piece apart, fertility, modules with their limit and their own spot, work area), what it takes and makes (`FactoryBase`: `FactoryInputs`,
`FactoryOutputs`, `CycleTime`), what it hands on and to whom, and what it takes that nobody in the chain makes.

- Who delivers to whom: said by the chain. Which good goes there: NOT said. The reader tells each product that the one makes and the other takes.
- A module makes and takes goods of its own: the pasture of the nandus (8026) makes the feathers for the Costume Shop, a silo takes corn or grain, a
  tractor fuel, the fertilizer module fertilizer.
- Anno 1800: while a DLC is active, the game builds another asset in place of one (`DlcController/ReplaceBuildingsWhenDLCisActive`, asset 410027; its
  description in properties-toolone.xml says so). With New World Rising the pasture 101281 becomes 8002, which makes milk for the Ice Cream Factory, and 101283 becomes 8027,
  which makes saltpetre. With Empire of the Skies 112684 becomes the Post Office 4260. Anno 117 has the setting and no entry. The way in which the exe does it was not read.
- INFERRED from the order of the steps: a building that takes and makes nothing passes on what comes to it. Between the oil refinery and the power plant stand
  Railway, Oil Store and Small Oil Harbour; the oil is told as handed to the power plant. **Update 2026-12-28 (job 108c):** this is a **viewer rule only** — confirmed: the engine has no pass-through function. Goods go into each building's `LogisticNode` storage (`0x1410e4fa0`) and are moved by LogisticNode transporters; Oil Harbor/Oil Storage are storage nodes (`StorageBase`/`ProductStorageList`, `WarehouseStorage/StorageMax`) and Rails is a `Street` path layer (`IsRailway 1`), none has `FactoryBase`. See "Job 108 (Anno 1800)" below.
  **Replaced 2026-12-29:** the rule is out. `whole_chain.rs` now looks for the first building down the line that takes what a building makes, and says nothing of those between
  (the same 518 buildings with a number, no other difference in Anno 1800). In Anno 117 the obsidian, a good that stands in the chain itself, is handed to the next building as what it is:
  no building without a customer for its goods and none that lacks a good is left there (6 each before). How it gets into the store (land with obsidian, barter at the volcano) no chain says.

| | Anno 1800 | Anno 117 |
|---|---|---|
| chains | 115 | 129 |
| buildings in them, each time counted | 546 | 458 |
| have a customer, and their goods say nothing of what goes there | 23: 18 that only carry (oil), Power Station 4 times (electricity is no good), Water Pump | 6: Obsidian (145102), whose asset makes nothing |
| take a good that nobody in the chain makes | 7: Power Station 4 times (oil), Chemical Plant: Ethanol 3 times (wood, corn) | 6: the obsidian |

Mines and orchards of Anno 1800 also take "Mineral Resource" and "Cultivation Area", without an amount: the ground that they stand on, no good that is carried.

**Update 2026-12-28 (job 109, Anno 117):** the 6 menu-chain nodes without `FactoryBase` are confirmed: all 6 are
`145102 "Good Obsidian"`, which is a **Product** asset (`Template Product`, `ID PRODUCT_OBSIDIAN`, region Roman, DLC
67902), not a building — a raw good node, so the 1800 pass-through rule does not apply to them. Additionally **2
non-menu `ProductionChain` assets** contain 6 aqueduct buildings without `FactoryBase`: `18534 Roman Cistern` and `29529
Roman Celtic Cistern` (Basin `19691/29524` -> Connector `19723/29525` -> Distributor `19753/29526`), which carry water
through the aqueduct network (see "Job 109 (Anno 117)" below).

**How many buildings feed one of the next (F44, 2026-12-28, `Handed.needs` and `Stage.many` in `rust/files/src/whole_chain.rs`).** No file says it; it follows from how both games
count the goods of a building in a minute (jobs 108 and 109, read again by `checks`): 60000 / (`CycleTime` * 1000) * `Amount` * productivity, for what it takes and what it makes.
At the same productivity: makers for one taker = (amount taken / seconds of the taker) / (amount made / seconds of the maker). The oil: (1 / 5) / (1 / 15) = 3 refineries for a
power plant. `many` goes on so from the last building, which counts as 1, to the first. It holds with everything at 100 %: all modules, the ground free, no items, no electricity;
no asset of either game says a `BaseProductivity` of its own (all 100). No building of a chain makes two goods, so that the game counts the last output alone changes nothing.
CHECKED with all chains: Anno 1800 518 of 546 buildings have a number, Anno 117 452 of 458; the others are those whose goods say nothing, or a module makes or takes the good.

**With a silo, a tractor barn or power (F48, 2026-12-29, Anno 1800; `Chains::whole_with(chain, Added { module, fertilizer, power })`,
`rust/files/src/helps.rs`).** The numbers at 100 % stay the usual ones; each of the three is added by name, to every building of the
chain that has a use for it. A building then makes (own amount + sum of Amount / `AdditionalOutputCycle`) * productivity in the time of a
cycle, and takes its goods productivity times. The productivity is (B / 100 + E) with all modules and the ground free:
- B = (base + points) + percent * (base + points) / 100 in whole numbers, never below 0 (0x14220e270; confirmed 2026-12-29). Points and
  percent are the sums of `ProductivityUpgrade` of all buffs. The buffs of a module are those that its `BuffFactory` names, with the scope
  `ModuleOwner`.
- E = `ElectricityBoost` (1 unless said otherwise), if the building has `Electrifiable` and one of `BoostedByIndustrialization` and
  `MandatoryIndustrialization` (0x140d469a0, 0x140d46a00, the sum in 0x140d523b0; confirmed 2026-12-29).

| Added | What its buff says | Productivity | Goods for one at 100 % |
|---|---|---|---|
| silo of an animal farm (269978), silo for fertilizer (25713) | +100 %, one more every third cycle | 2 | 2 * (1 + 1/3) = 2.67 |
| tractor barn (269979; 269980 allows half as many fields again) | +200 %, one more every third cycle | 3 with all fields | 3 * (1 + 1/3) = 4 |
| barn and silo for fertilizer | the percents are one sum | 4 | 4 * (1 + 2/3) = 6.67 |
| power | +1 | 2 | 2 |

The barn's 3 needs the fields that it allows on top: the modules count min(built, limit) / limit, and the barn raises the limit
(0x140d4b67e to 0x140d4b6ce, confirmed 2026-12-29), so 144 of 216 fields give 2. Not counted: what the barn, the silos and the power
plants burn, items, and where power reaches. `Helps.needs_power` marks what stands still without power; its number at 100 % is then only
a number. Not counted either: a third term of the sum, M = min(boosted modules, limit) / limit * `MaxProductivityBoostForBoostedModules` / 100
(0x140d524ef to 0x140d52538, confirmed 2026-12-29; found by `checks`). Only the Goat Farm (114456) and the Sanga Farm (114439) name it, with 100: at most
1 more, and 0 until something boosts their pastures. Anno 117 has silos too (`FunctionalEffect`, `BuildingBuff` 77960: 100 points and one more every third cycle), but how its exe
adds them up was not read again: `Helps` is empty there.

**Which cart brings the goods (2026-12-29, both games, `rust/files/src/carts.rs`; for the scene of a chain, `chain_scene.rs`).**
`Chains.carts.of(building, region, To::Consumer, has_power)` gives the vehicles with their weights, how many carts, the load, the speed, and in Anno 1800
the seconds of loading and unloading. `Chains::regions(chain)` gives the regions whose menu has a chain.
- The way: `LogisticNode/TransporterAsset` -> `Transporter7/FeedbackType` -> the region's `FeedbackDescription` -> `TransporterClasses` -> `UnitAssets` -> `CfgPath`.
  No asset names 2001096, the description of Moderate and of Roman: the template `Region` does, in both games.
- A vehicle without a `RelativeProbability` has 100 (`DefaultContainerValues` of `TrafficFeedbackClass`). So a warehouse of Anno 117 has the ox cart 30 to 100.
- **Anno 1800 has several carts for one building** (0x1410eebf0, the asset number for a kind of cart; called where a cart is made, 0x1410f3a41; found again by the text
  "Create new transporter type {}"; read 2026-12-29): kind 0, `TransporterAsset`, goes to a consumer (0x140d4d4fb), `TransporterCountMax` of them (0x1410ef959); kind 1,
  `FactoryBase/WarehouseTransporterAsset`, always one (0x1410ef917), goes to a warehouse, but only from a building that has consumers assigned (0x140d4dea9), else kind 0 goes there, too
  (0x140d4dfce); kind 2 is `TrainAsset`. With power and `BoostedByIndustrialization` kinds 0 and 1 are `TransporterIndustrializationFactory` and
  `TransporterIndustrializationWarehouse` (0x1410eecca, 0x1410eec49): cars and scooters, loaded in 2 seconds and not in 20.
- Anno 117 has none of these tags but `TransporterAsset`; how it sends its carts was not read.
- CHECKED: all 115 and 129 chains. Every building that hands goods on has a cart with a file that is there, in each region of its chain, but the oil refineries
  (`TransporterCountMax` 0: by rail) and the obsidian of Anno 117 (145102, a good and no building). 110 chains of Anno 1800 stand in one region, 4 in two, 1 in more; those of Anno 117 in one.
- NOT read: how one of several vehicles is drawn, the unit of `TransporterSpeed`, and `LoadingTimeModifier` (0 for one module, 8027; else 1).

**What is put on an object goes with it (2026-12-29, both games, `Walk::start` in `rust/files/src/parts.rs`; found by `shows`).** FIXED: turrets, crews, gates,
the quay under a coastal building and all else of `mounts.rs` stood at the middle of the scene when the object stood somewhere else; now their place is the
object's place, then their own, and what hangs on a joint has the object's place as its parent. An object opened alone stands at zero, where nothing changes.
Test `what_is_put_on_an_object_goes_with_it`: 383 objects of Anno 1800 with 4,251 things on them and 47 of Anno 117 with 259 (40 on joints), moved and
turned: no difference. Parts stretched along one axis alone are off by 2 mm at most (an axe on a ship of Anno 117), since `Place::then` stretches after it turned.

**Fields side by side have one fence (2026-12-29, Anno 1800 only, `Quays::together` in `rust/files/src/quay_1800.rs`; found by `checks`).** FIXED: in a scene
each field had the closed fence of a field that stands alone, and each quay its own edge. The game picks the picture of a tile by its eight neighbours in the
raster of the map, whatever object they belong to: 0x140c68f00 (called at 0x140c68d36 for each tile that is laid) takes `cell = raster[wide * z + x]` from its
`arg1 + 8` and sets `mask |= 1 << n` for neighbour n when it has the same street, or one whose groups are among those the street adapts to; `mask` is the
number of the entry in `DecalMapping`. `Shelf::scene` now lays the tiles of all its objects together by that rule. One that stands off the raster of the
others (more than 0.01 of a tile, or turned by less than a quarter) keeps its own edge. A street with `CheckComplexID` (read at 0x1420eb914 into +0x67, bit 0
of +0x36, asked at 0x140c68fa7) also wants the neighbour to be of the same farm: only 101064 has it, which lies under nothing that is shown; not built. **[Job 253, confirmed 2026-12-31: CheckComplexID count 1 in assets.xml (101064), no referrer in assets/assetspc, no cfg → style 0 → nothing drawn; `0x140c68f00` at `0x140c68fa7` tests +0x36&1 and calls `0x140c610e0` in AdaptGroups path when rec+0x18!=0; see `docs/shared/fixes/ground-water-and-placement.md` Job 253.]**
Test `fields_side_by_side_have_one_fence`: 25 fields in a square have 16 pieces of fence, all at the edge, before it were 25; the same when each is turned
another way. All 359 objects with such a ground have the same tiles as before when they stand alone. Not known: the place on the map, by which the game picks
among the variations of a picture.

**Which look a field has and how it is turned (2026-12-29, both games, `rust/files/src/field_looks.rs`; for "Lay out its modules").** Anno 1800: while a player
pulls an area of fields, 0x140b2d460 goes over its tiles and asks 0x140b33930 for each (call at 0x140b2d7a5), confirmed 2026-12-29:
`look = hash(x + (z << 16) + 0xB0BF) % number of looks` (0x140b339aa, 0x140b33b01) and `angle = angle before + (hash(x + (z << 16) + 0x1617E) & 3) * 90 degrees *
BuildModeRandomRotation / 90`, to the nearest quarter (0x140b33a13 to 0x140b33adf); `hash` is that of the tiles of a quay, all in 32 bits:
`a = n + ~(n << 15); b = (a ^ (a >> 10)) * 9; c = b ^ (b >> 6); d = c + ~(c << 11); d ^ (d >> 16)`. The look goes by it only when `InfluencedByNeighbors` names
nothing (0x140b3399d) and `BuildModeStartVariation` is -1 (0x140b339a6). The two numbers are read in the exe, found again by the instructions that take them.
`Module::built` has the tags. Ours: x and z are those of the scene.

Anno 117 (job 138; 0x1435088c0 read again whole, confirmed 2026-12-29): asked for each piece of an area that is pulled (call at 0x1435031b8), not for one laid by a
click (0x1435031a1 to 0x1435031ab), and only if `VariationControl` is `ByPlayer` (0x143508994, number 1 in datasets.xml) and `BuildModeStartVariation` -1. The same
`hash`, and the same two numbers there (0x1435089aa, 0x1435089f8; read in that exe, found again by the instructions that take them). `look = hash(..0xB0BF) % number of
looks` (0x143508a9e). `turn = turn before - q * 90 degrees`, h = `hash(..0x1617E)`: q = h & 3 for a `BuildModeRandomRotation` of 90, (h & 1) * 2 for 180, else 0
(0x143508a2e to 0x143508a7c; each quarter goes two eighths back in the table 6 7 0 1 2 3 4 5 8 at 0x143508a50). So it turns the other way round than Anno 1800.
That N is the length of the asset's list is taken from the job, not read. It is so for 12 of 59 modules, the pastures and the marsh; the other fields are drawn from
a folder of pieces.

**A scene holds buildings turned by 45 degrees (F58, 2026-12-30, Anno 117; `rust/files/src/scene.rs`).** `Stand::snapped` knew quarters only, and pulled every place
to a whole metre. `Stand::snapped_on(piece, placement, off)` takes the nearest turn that the game lets that building have (`turns`), and there the tiles or
the slanted grid of `placement.rs`; one that may lie on only one of the two slanted grids goes to that. `offset` says where the tiles of a
scene begin: by its first straight building, as a slanted one fits also between the tiles. Tried on all buildings with a ground that the lists have:
412 of 421 of Anno 117 may stand slantwise, none of 1,565 of Anno 1800; each stays where it was put, and each place is allowed. `desk/arrange.rs`
uses both, with the tiles on which the scene stands now, and its choice of turns is that of the building.
OPEN: `desk/town.rs` takes the tiles from the first building; when that stands slantwise, the straight ones can lie half a tile off.

**A chain is saved with what it is (F57, 2026-12-30, both games; `Kept` in `scene.rs`, `desk/scenes.rs`).** The file of a scene has a line `chain`: the number of the last
building and what helps there (modules, fertilizer, power). Carts are in no file. *Load…* lays the chain anew and compares: when all stands are the same, the chain comes
back with its carts and its ride; else (the game or the program changed since) the scene is shown as the file has it, without carts, and a message says so. When something
in a chain is moved, added or removed, it is a scene as any other: its carts go, and its file names no chain. `--check` of a scene's file
shows no carts. Tried in the window with Porridge (Anno 117, 25 objects) and Bread (Anno 1800, 147): saved, cleared, loaded and saved again gives the same file. ~~NOT saved: modules laid with "Lay out its modules"; they stand in the layouts of the user, and a scene does not show them.~~ (Replaced the same day by the next entry.)

**A farm goes into a scene with its fields (F57, second part, 2026-12-30, both games; `Stand::farm`, `heads`, `with_farms`, `joined` in `scene.rs`, `joins` and `pulls` in `desk/scenes.rs`).**
*Add to scene* takes what one sees of the object on show: with *Fields and modules* the farm as the game ships it, with *As I laid it out* the user's own. In a scene it is one
thing: *Arrange…* has one line for it, a pull moves all of it, a turn turns the pieces around the building, and × takes all of it away. A piece alone is changed in "Lay out its modules".
- The rule is OURS, and so is the file: every object has `farm`, one number for a building and its modules, the building first; without the word it belongs to none. Older files are read as before.
- Moved or turned by d degrees, each piece stands at `building + R(d) (piece - old building)`, with R(d) (x, z) = (x cos d + z sin d, -x sin d + z cos d), the turn of the picture; its own turn grows by d.
  The places are rounded to a millionth of a metre. Only the building is put on the tiles; its pieces keep their places to it.
- In "Build on one ground" the pieces are objects of their own: when the building is taken away there, its modules stay and belong to nobody.
- NOT shown in a scene: the people on the fields, and the trees of a work area.
- What the games have of the kind, each read in its own exe on 2026-12-30: **Anno 1800** writes for each building of a stamp GUID, Skin, Variation, IsBluePrint and `ComplexOwnerID` (8 bytes; the writer of
  one entry 0x140b4c500, the field at 0x140b4cb00). **Anno 117** has the same word for the same thing: its writer of one entry 0x14357b020 has GUID, Skin, Variation, IsBluePrint and at 0x14357b1dc `ComplexOwnerID`,
  8 bytes from the entry's +0x44; the tag around it is opened by 0x143573e80. A second list of entries (0x14357b250: PreviewType, SubTileGrid, RelativePos, IsDiagonal) has the word, too, at 0x14357b3e0.
  Found again by the text `ComplexOwnerID`. Not read in Anno 117: who gives the number, so whether a farm shares it there. Our program uses none of these addresses: they only show that the word is in both.
- A savegame keeps it the other way: the building lists its modules (`ModuleOwner`/`BinArray`, job 200). We write no savegame and read none for this.

**What looks by its neighbours (2026-12-29, Anno 1800 only, `rust/files/src/joined_1800.rs`, asked with `Built::joins`; for "Lay out its modules").** A pier of
the docklands, the pathway of the hacienda and seven more modules pick look and turn by what touches them (job 139; 0x140d198e0, 0x140d1a110 and 0x140c18770 read again,
confirmed 2026-12-29; found again by the tags in the reader 0x14207af50). q = the quarters of `Direction` that the piece has:
- `sides` = the sum of 1 << n over the sides n that are touched: +X, +Z, -X, -Z of the map. Touched: the middles of both sides are less than 0.1 of a tile apart
  (dx^2 + dz^2 < 0.01, 0x140d1a284), and the other is one of `InfluencedByNeighbors`, of the same player.
- With `KeepRotationInBlock` the sides are told from the piece: `((sides << (4 - q)) | (sides >> q)) & 15` (0x140d19c8d to 0x140d19ccf).
- Entry number `sides` of `InfluencedVariationDirection` has `Direction` and `Type`; no such entry, or `DontCare`: nothing changes (0x140d19cf6, 0x140d19d0c).
- The list of that type in `BuildingBlockPool`: the first item with the look that the piece has already (0x140d19e74), else one is drawn, as likely as max(1, `Weight`)
  of their sum (0x140d19eba, 0x140d19f0f).
- `q = (Direction + DirectionOffet) mod 4`, only without `KeepRotationInBlock`, on square ground and not for `Single` (0x140d19fa5 to 0x140d19fe6).
- The pieces that touch it are then asked once more, each by its own table (0x140d19f31). Who lays the pieces does that, and finds out who touches whom.
CHECKED: 25224 (straight, corner, three ways, crossing, end, on eight kinds of sides) and the pier 601460 turned by 0 and 1 quarter, by hand from their tags. Not seen in a picture yet.

(Before 2026-12-28:) **NOT in the data:** how many buildings of one step feed one of the next. A chain has no numbers. The amounts and the seconds of both sides are given; what else counts
(how many modules stand, how much of the ground is free, electricity, items) the game works out, and that was not read. Also not told: where the
buildings stand to each other, and what is locked by a tier or a DLC. **Update 2026-12-28 (job 108):** confirmed no count/ratio tag exists
(ProductionChain reader `0x14233ae70` holds only Building/Tier1-3/ForceIcon/InfoTipHeight); the ratio is worked out from the engine's goods/min
formula `rate = 60000 / T_ms * Amount * productivityFactor`. Shipped oil example: 101331 Oil Heavy Industry, CycleTime 15 s, Amount 1 → 4/min
nominal; 100780 Oil Power Plant, CycleTime 5 s, Amount 1 → 12/min nominal; ratio 12/4 = 3 refineries per power plant (productivity equal). See
"Job 108 (Anno 1800)" below.

### Job 108 (Anno 1800): how goods go on through a production chain (2026-12-28, installed `Anno1800.exe` raw `short`/`code`/`about`/`tag` + shipped `assets.xml`, own checks)

confirmed 2026-12-28 by `checks`, read again in today's exe: (a) the length of a cycle (0x140d50b36 to 0x140d50b62, `CycleTime` in
seconds times 1000), the goods in a minute 60000 / length * amount * +0x1F0 (0x140d5347d for what it takes, 0x140d53591 for what it
makes), +0x1F0 = max(0, sum * +0x1DC * +0x1E4) (0x140d5267b), the present productivity 0x140d4e790 with its three ways to 0; that the
last product of `FactoryOutputs` counts alone (0x140d50e40 to 0x140d50e58); the `CycleTime` of 101331 (15) and 100780 (5). So the
example of three refineries for a power plant holds, with everything at 100 % and without modules' or items' extras. NOT read again:
where the parts of the sum come from, all of (c), and the reader of `ProductionChain` in (b).

#### (a) Output in a minute: CycleTime, Amount, productivity

**Tags and where they go (all PROVEN today):**

- `FactoryBase/CycleTime` (int seconds; templates/properties default 30) -> FactoryBase asset `+0x40`, read by FactoryBase
  reader `0x14220e360` at `0x14220ed9c` (`0x140090840(arg2,"CycleTime",+0x40)`). `0x140d50ad0` converts it to ms:
  `T_ms = trunc_i64(float32(i32[A+0x40]) * 1000.0f)` (`0x140d50b38 66 0F 6E 40 40`, `0F 5B C0`; constant 1000 at
  `0x14550df10`) and stores i64 at `Factory7+0x1F8` (`0x140d50b62`); with no FactoryBase it stores `0x7FFFFFFFFFFFFFFF`
  (`0x140d50b4f`). *Meaning:* cycle length in ms. *Viewer:* `rust/files` reads the same tag from XML (`facts/mod.rs`,
  `whole_chain.rs`), not this address. *Finds again:* `tag CycleTime`, string `0x1451632e8`, store `0x140d50b62`.
- `FactoryBase/FactoryOutputs/Item/{Product,Amount,StorageAmount}` and `FactoryInputs/Item/...` -> FactoryBase asset
  vectors `+0x28..+0x30` (outputs) and `+0x10..+0x18` (inputs), 12-byte records `{Product +0, Amount +4, StorageAmount
  +8}` (reader `0x14220e360`, around `0x14220e7d9..7ff`). `0x140d50e00` copies output items to `Factory7+0x168`
  (last Product) and `+0x16C` (last Amount) (`0x140d50e42`/`0x140d50e4f`, loop step 0xC — the last output vector entry
  wins in this build). `0x140d50cd0` sorts inputs by Product and copies 8-byte `{Product, Amount}` pairs into
  `Factory7+0x148..+0x150` (`0x140d50d59`; copies 2 floats at a time from each 12-byte record). `StorageAmount` is storage
  buffer size, not a rate term. *Viewer:* reads `factorybase/factoryinputs|factoryoutputs` from XML. *Finds again:*
  strings `Amount`@0x14507029c, `StorageAmount`@0x1452d99e0.
- `FactoryBase/BaseProductivity` (int, default 100) -> asset `+0x44` (`0x14220edaf`).
  `FactoryBase/ProductivityTimeMultiplier` (float, default 5) -> `+0x48` (`0x14220edc2`), read only by the separate
  timer `0x140d50e70` (called from reset `0x140d48d02`), which computes `t4=max(1,+0x48)`, `t5=max(1,
  float(i[+0x4c])*t4)`, `t6=int(float(CycleTime)*t4*1000/t5)` and registers at `Factory7+0x138` via `0x140980e00`; it is
  **not** in the goods/min or cycle formula. `ProductivityPoints` (int, default 30) -> `+0x4C`
  (`0x14220edd5`), same timer only (5 assets set 30/1 or 20). `WarehouseTransporterAsset` -> `+0x50` (`0x14220ede8`).
  `OutputAmountFactor` (int, default 100) -> `+0x54` (`0x14220edfb`; only 8026 Alpaca and 8027 Nandu electric modules
  set 0): **no reader found** in 60 callers of FactoryBase getter `0x14202a490` nor in Factory7 tick/transport/UI paths
  inspected — where it is read is UNKNOWN, not in the formula. `IsMainFactory` -> `+0x64` (`0x14220ee4d`).
  `FactoryUpgrade/ProductivityUpgrade` (`Value`, `Percental`): reader `0x14220fa10`, tags `0x14507044c` /
  `0x1452ac508`, entry `Value i16 +0x10`, `Percental byte +0x12` (`0x1420a2898`/`0x1420a28aa`).
- **Running totals (`Factory7` fields):** `T_ms` at `+0x1F8`; `F0` master factor at `+0x1F0`; `P` current productivity
  at `+0x1F4`; `RemainingTime` ms at `+0x134`; `InProgress` at `+0x130`.

**Formulas on paper:**

1. **Cycle length:** `T_ms = trunc_i64(float32(i32[FactoryBase+0x40]) * 1000.0f)` (tag `FactoryBase/CycleTime`,
   seconds -> ms; positive int, default 30 s -> 30000 ms; fallback `0x7FFFFFFFFFFFFFFF`).
2. **Effective base productivity (percent), `0x14220e270(FactoryBase, upgradeList)` (called from `0x140d50b82`):**
   `base = i32[A+0x44]` (`BaseProductivity`); `flat = Σ Value` over host `UpgradeList` (property `0x34E`=846) entries
   whose `ProductivityUpgrade` has `Percental == 0`; `pct = Σ Value` over entries with `Percental != 0`;
   **`B_eff = max(0, trunc((base + flat) * pct / 100) + (base + flat))`** (integer arithmetic, magic `0x51EB851F`
   `/100` at `0x14220e305`; `v1=percent`, `v2=base+flat`, `v1*v2/100 + v2`). Stored as factor
   `f[Factory7+0x1EC] = float(B_eff) / 100.0f` at `0x140d50ba2`.
3. **Per-tick factors, recomputed every tick by `0x140d523b0` (call at `0x140d49ad7`):**
   - `f[+0x1D4] = 0x140d50550(host,0,arg3)` — island/area factor from component `778` (`0x30A`) +`0x10`.vt2() ->
     vt40(..., i[host+8], ...): returns `f[r+0]` if byte[r+4] != 0 else 0; 0 if absent. Text alone: island factor.
   - `f[+0x1D0] = f[+0x1C8] + f[+0x1CC]`, written by `0x140d496c0` (`0x140d49850`): event/session bonus from
     `0x1409b5e10(...,15/13,...)/100`; 0 if none.
   - `f[+0x1D8]`: component `768` bonus: if host has component 768 and `0x140d469a0(comp768)!=0`, `f4 =
     0x140d46a00(host)` (asset `0x14202a290` × upgrade list `0x1421f8cc0`, default 1), else 0.
   - `f[+0x1E0]`: main-module bonus: if `ModuleOwner` (291) has `L = 0x14108e6d0(ModuleOwner) != 0`:
     `f[+0x1E0] = min(i[ModuleOwner+0x50], L) * ( f[ModuleOwnerAsset + 0xA4] / float(L) ) / 100`, asset `+0xA4` =
     `MaxProductivityBoostForBoostedModules` (reader `0x1422c8fb0` at `0x1422c9c5e/0x1422c9c68`, text `0x1452e8110`);
     `i[+0x50]` = main-module count clamped to full-productivity limit; else 0.
   - `f[+0x1DC] = 0x140d4b620(host)`: module/factory multiplier (default 1; if ModuleOwner exists uses limit
     `0x14108e6d0`, counter `0x14108ec20(comp,0,1)`, implicit modules `i[ModuleOwner+0x88]`; exact divisor register
     not resolved by `short` -> UNKNOWN detail), stored `0x140d52476`.
   - `f[+0x1E4]`: condition factor from component `772` (property numeric 772): 1 if absent; 0 if
     `i[comp+0x20] > i[comp+0x1C]`; -1 if `(b[host+0x58]&1)==0`; else `f[comp+0x18]`, stored `0x140d525a2`.
   - `f[+0x1E8] = 0x1410632c0(comp 779) * 0x14202b790(FactoryBase asset)` (asset factor +0x14, default 1; property
     789), stored `0x140d52636`.
   - **Master factor `F0 = f[Factory7+0x1F0]` (`0x140d5267b F3 0F 11 83 F0 01 00 00`):**
     `F0 = max(0, ((f[+0x1D4] + f[+0x1EC] + f[+0x1D0]) + f[+0x1D8] + f[+0x1E0]) * f[+0x1DC] * f[+0x1E4])`.
     Range: `F0 >= 0`, unitless, `1.0` = 100 %.
4. **Current productivity `P = f[Factory7+0x1F4]` from `0x140d4e790` (called from `0x140d52710` at `0x140d5272f`,
   and `0x140d48fd0` case 1):**
   ```
   if b[+0x21F] != 0: P = 1.0                      // per-terrain auto-productivity bit
   else if (b[+0x130]==0 and arg2==0) or (b[+0x200]!=0 and arg2==0) or b[+0x208]==0:
       P = 0.0                                     // idle / paused / no workers-conditions
   else:
       P = F0 * f[+0x1E8]
       if sessionByte==0 and b[+0x203]==0 and host.vt3(773)!=0:
           P *= f[0x14202a790(asset)+0x14] or 1.0
       if q[+0x228]!=0:
           r4 = 0x14022e6e0(q[+0x228]); if (r4!=0 or u8(r4)==b[+0x130]): P *= float(r4)
       if q[+0x230]!=0: P *= f[q[+0x230]+4]
   ```
   Fields: `+0x130 InProgress`, `+0x200 paused`, `+0x208 workers/conditions`, `+0x21F` per-terrain bit
   (`0x140d50cbc`). Range `P >= 0`; 0 when idle/paused/no workers/no condition/gated; can exceed 1 from bonuses.
   `0x140d4e790` never reads `+0x202` (input wait).
5. **Cycle progress and real output rate:** start `0x140d521e0` sets `b[+0x130]=1` (`0x140d52377 C6 86 30 01 00 00 01`)
   and `f[+0x134]=float(T_ms)` (`0x140d5238a`). Every 100 ms tick (`0x140d49a10` step 4, `0x140d49b13..2c`):
   `if b[+0x130]!=0 and |P| >= 1e-6 (9.99999997e-07 at 0x14550d424): f[+0x134] -= P * 100` (constant 100 at
   `0x14550dde8`), `<= 0` -> OnProductionFinish `0x140d527a0` (slot 44) which clears InProgress (`0x140d527c2`) and adds
   the produced goods to storage via `0x1410e4fa0` at `0x140d529e6` (output product `+0x168`, amount `+0x16C`;
   `FactoryUpgrade/AdditionalOutput` may add extras via `0x140d51070` with `AdditionalOutputCycle`, `Amount`,
   `Product`/`ForceProductSameAsFactoryOutput`). Therefore with constant working `P > 0`:
   **`actual cycle time = T_ms / P`; `actual output/min = (60000 / T_ms) * Amount_out * P = (60 / CycleTime_s) *
   Amount_out * P`** (check: P=1, CycleTime 60 s, Amount 1 -> 1/min).
6. **The engine's own "goods per minute" formula, transport scheduler `0x140d533d0` (called every tick from
   `0x140d49c49`; constant `60000` at `0x14550dfc4`):**
   **`rate_per_min = 60000 / float(T_ms) * float(Amount) * F0`** — input items (`Factory7+0x148`, stride 8,
   `Amount` at `+4`) at `0x140d5347d`; output (`i[+0x16C]`) at `0x140d53591` (`F3 0F 59 BF F0 01 00 00`), calls
   `0x140d53690` to (`re)book` or `0x140d538e0` to cancel; skipped when the goods asset's `+0x2a` word == 5. Uses
   **`F0 = +0x1F0`**, not `P = +0x1F4` (so without `f[+0x1E8]` and optional multipliers); actual production while running
   uses `P`.

**Other addresses used (each: what it does, viewer, finds again):** FactoryBase reader `0x14220e360` (3955 B; table
`0x1452da308`; viewer reads same tags from XML, not this address; find `tag CycleTime`/`BaseProductivity`); effective
base productivity `0x14220e270` (not used; call `E8 E9 D6 4B 01` at `0x140d50b82`, `Value` read `0x14220e2db 0F BF
48 10`); setup `0x140d50ad0` (not used; call `0x140d48ce2`); factor recompute `0x140d523b0` (not used; store `F0` at
`0x140d5267b`, call `0x140d50550` at `0x140d523e3`); island factor `0x140d50550` (not used; `0x140d5056e` vt3(778));
event bonus `0x140d496c0`/`0x140d49850` (not used; `movss [rdi+1D0h],xmm6`); module multiplier `0x140d4b620` (not
used; `0x140d4b679` call `0x14108e6d0`); productivity `0x140d4e790` (not used; gates `0x140d4e7a0`, product
`0x140d4e818`); tick `0x140d49a10` (not used; callers `0x140ccd7d3`, `0x140d152df`, `0x1410aaa3b`; bytes at
`0x140d49b1d`/`0x140d49b2c`); cycle start `0x140d521e0` (not used); finish `0x140d527a0` (not used); timer
`0x140d50e70` (separate `ProductivityTimeMultiplier`/`Points` timer, not in formula; reads `+0x48/+0x4c/+0x40` at
`0x140d50f8b`).

#### (b) What the chain view uses for "how many of A feed one B"

**No count/ratio tag exists in `ProductionChain`; PROVEN by its exe reader schema today.** Reader **`0x14233ae70`**
(1395 B, table `0x1452f0bf8`; strings `Building`@0x14511c218, `Tier1`@0x1452f63c4, `InfoTipHeight`@0x1452f63d8):
`Building` -> `+0x10` (last building GUID); `Tier1` -> vector `+0x18`, entry size 0x20; `InfoTipHeight` -> `+0x30`
(`0x140090960` at `0x14233b3b5`). Tier1/Tier2 class `0x14233a510` (`ForceIcon`@0x1452f5ef0, `Tier2`@0x1452f63cc):
`Building +0`, `ForceIcon +4`, `Tier2` vector `+8`. Tier3 class `0x142339f40` (`Tier3`@0x1452f5f18): `Building`,
`ForceIcon`, nested `Tier3`. Default-container reader `0x14233aa70`. Total 3 classes, 35 tags below `0x14233ae70`; **no
Amount, Count, Ratio, PerMinute, CycleTime or productivity tag anywhere**. `SupportBuildings` appears only in
properties/templatespc defaults (Dirt Street, Stone Street, Warehouse I) and `tag SupportBuildings` says string not in
the exe, not in the reader schema (data-only, UNKNOWN use). Shipped data counts (own parse): 128 ProductionChain assets,
keys only Building 604, Item 476, Tier1 128, Tier2 109, Tier3 40, ForceIcon 5, InfoTipHeight 36.

**Rule:** the ratio is worked out from (a) if the viewer wants to show how many A feed one B:
`n_A / n_B = rate_B(needed goods/min) / rate_A(goods/min of that product)`,
`rate = 60000 / T_ms * Amount * productivityFactor` (`F0` nominal engine transport rate or `P` actual working rate; 60000
cancels when comparing two buildings); with whole buildings `ceil(rate_B / rate_A)` of A per B.

**Shipped example — chain 500506 `electricity oil chain`** (assets.xml tree): `Building 100780` Oil Power Plant; `Tier1`
-> 100783 Oil Harbor I -> `Tier2`: 1010136 Rails -> `Tier3` 101331 Oil Heavy Industry; sibling `Tier2` 100784 Oil
Storage; `InfoTipHeight 600`. 101331: FactoryOutputs Product 1010566 Amount 1 StorageAmount 200, `CycleTime 15` ->
nominal `60000/15000*1*1 = 4.0/min`; 100780: FactoryInputs Product 1010566 Amount 1 StorageAmount 100, `CycleTime 5`,
`WarehouseTransporterAsset 120025` -> nominal need `60000/5000*1*1 = 12.0/min`; ratio **12/4 = 3 Oil Refineries per Oil
Power Plant** (at equal productivity `F0 = 1`); none of these numbers is in `ProductionChain`.

**UI types checked:** Halo `CProductionChainBehaviourObject`, `CProductionChainButtonBehaviourObject`,
`ProductionChainButtonsData`, `ProductionChainData` (string `0x145369260`, JSON `0x1453690d8`), infotips
`ProductionChainButtonInfotip`@0x1452d51d8, `RadialProductionChainInfoTip`@0x1452d5298; no arithmetic producing
building counts was found there (and the asset carries none); the only goods/min computation in Factory7 UI/runtime
callers verified is `0x140d533d0`. **UNKNOWN:** whether the game UI computes counts elsewhere client-side; no such
function found.

#### (c) Buildings that only carry or store (railway, oil harbour/store, canal, water pump, warehouse)

**Result: the engine has no chain "pass-through" function.** The `whole_chain.rs` rule "a building that takes and makes
nothing passes on what comes to it" is **INFERRED / a viewer rule only** (confirmed 2026-12-28): the chain asset is
UI-only; goods are not forwarded by a building without a FactoryBase. Production output goes into the producer's own
`LogisticNode` storage (**`0x1410e4fa0`**: resolves `host.vt3(778,1)` at `0x1410e4fcc` `FF 50 18`, calls
`(LogisticNode+0x18).vt18(..., product, amount, 18, 0, 0)` at `0x1410e5029`; called from OnProductionFinish `0x140d527a0`
at `0x140d529e6`); a Factory7 input check queries its own storage (`vt11(...,48)` in `0x140d49a10`), output-full check
`vt15(...,47)` in `0x140d4c2c0`; delivery/transport rates are booked by `0x140d4c5d0`/`0x140d533d0`, connections and
consumer assignments by `0x140d4e940` and `0x140d52f00`.

- **`0x140d4c5d0` TryStartDelivery** (3563 B, called from tick `0x140d49a10` at `0x140d49b45`; log string `0x14511fac0`
  "TryStartDelivery product {} storage amount {}"@0x14511faf0): skips when output product `+0x168`==0 or asset
  `b[r1+0x8c]!=0`; queries own storage `(LogisticNode+0x18).vt11(...,44)` at `0x140d4c64b..663`; loops the building's
  warehouse connection list `Factory7+0x20..0x28` (stride 0x38) and calls TryStartWarehouseDelivery `0x140d4d730`;
  rate work `0x140d53690`/`0x140d538e0`. *Viewer:* not used. *Finds again:* `text "TryStartDelivery"`, call `0x140d49b45`.
- **`0x140d4d730` TryStartWarehouseDelivery** (string `0x14511fea8`): reads component 778 -> `(+0x10).vt2()` -> target
  warehouse storage `(+0x18).vt13/vt15(...,44)` (`0x140d4da88`/`0x140d4db3b`), computes transfer amount/time with
  `0x140d4abe0` (`0x140d4dacf`/`0x140d4de36`), uses target free storage and `arg2+0x28`. *Viewer:* not used. *Finds
  again:* text `TryStartWarehouseDelivery`.
- **`0x140d4e940` CreateOrUpdateOutgoingConnection** (string `0x145120080`, log `0x14511fee0`): gets
  `f3 = (host.vt3(778,1)+0x10).vt18(arg2)` (`0x140d4e99c..9a9`); if `2 + f[arg3] > 1e-6`, `duration_ms =
  int((2 + f[arg3]) / f3 * 1000) + 1000` (`0x140d4e9d5`); checks target components 769/774/765 and updates connection.
  *Viewer:* not used. *Finds again:* text `CreateOrUpdateOutgoingConnection`.
  **Confirmed 2026-12-29 (job 128, read again):** formula bytes `0x140d4e9b7..9e6` (`addss xmm2,[rdi]`, `divss`, `cvttss2si`, `add rdi,3E8h` at `0x140d4e9e6`), speed `vt18` of property 0x30A; target components re-read as 0x301/0x306/0x2FD (`BA 01 03..` at `0x140d4ec8f`, `0x140d4ecc1`, `0x140d4ece7`) plus warehouse 0x31D (`0x140d4f0d2`); consumer list `Factory7+0x38..+0x48`, warehouse list `+0x20..+0x28`, entry stride 0x28 via `0x1410e54d0`; connection duration stored `+0x20`. See ANNO1800-OBJECT-STATE-MAP.md Job 128 (area manager `0x1410e3100`/`0x1410e3780`).
- **`0x140d52f00` AddConsumerAssignment** (string `0x1451200f0`): maintains `Factory7+0xD0` vector of 0x30-byte
  consumer assignment records (target ptr, rate/size +0x18/+0x1c, arg3 +0x20); called from `0x1410e3a3d` in
  `0x1410e3780`. *Viewer:* not used. *Finds again:* text `AddConsumerAssignment`.
  **Confirmed + expanded 2026-12-29 (job 128, read again):** record layout all fields: `+0` target component ptr, `+8` target host id (`q[host+0x28]`), `+0x10` host ptr, `+0x18` rate, `+0x1C` remaining=rate (`0x140d530A2/AC`), `+0x20` product id (`0x140d530B5`), `+0x24` share, `+0x28` remove-flag; sets `Factory7+0xE8=1` (`0x140d53328`); called only from `0x1410e3a3d` in `0x1410e3780` (bytes `e8 be f4 c6 ff`); all consumers chosen by `AreaEconomyDependencyManager` `0x1410e3100`/`0x1410e3780` (see ANNO1800-OBJECT-STATE-MAP.md Job 128).
- **`rdgs::CLogisticNode` methods** (source path string `0x14514d3e0`; vtables `0x145149380`/`0x14514bdb0`):
  `ReserveStorageSpace` `0x1410e8fe0`, `AddStorageAmount` `0x1410e9900` (goods into node storage, hash map keyed by
  product hash at +0x20/+0x38), `RemoveStorageAmount` `0x1410ea5a0`, `ReserveStorageAmount` `0x1410eaef0`,
  `RemoveReservedSpace` `0x1410ed8a0`, `CreateTransporterImpl` `0x1410f3790`, `OnPrepareSendTransporter` `0x1410efaa0`
  (slot 15 of `0x1450f4048`), `OnSendTransporter` `0x1410f01d0` (string `0x14514d3e0` log), `OnReceiveTransporter`
  `0x1410f04c0`; asset reader for LogisticNode `0x1422a8190` (`PathLayers`@0x1452e5970, `TransporterCountMax`,
  `TransporterAsset`, `TrainAsset`, `QueueConfiguration`). *Viewer:* not used. *Finds again:* `text
  "LogisticNode.cpp"` / method names, `about <address>`.

**What the 10 no-goods chain assets actually are** (scan of 128 ProductionChain assets, 224 building GUIDs; 10 distinct
assets have no FactoryInputs/FactoryOutputs anywhere; 8 BaseAssetGUID variants inherit their recipe from base:
1010561<-101331, 101260<-1010266, 101261<-100451, 101267<-100416, 101268<-1010283, 101296<-1010320, 101303<-1010310,
6264):

| Asset | Kind/template | Data | Runtime role |
|---|---|---|---|
| `100783` Oil Harbor I (also 101329 colony, 119031 Africa) | `HarborWarehouseStrategic` | `WarehouseStorage/StorageMax 500`; `StorageBase/ProductStorageList 120056`; LogisticNode (template `HarborWarehouseStrategic` `PathLayers Railway`, templates.xml line 37270); `TrainStation/MaxTrainCount 3` | oil storage node (500) + train station; no FactoryBase |
| `100784` Oil Storage (also 101330, 119034) | `HarborDepot` | `StorageMax 200`; `ProductStorageList 120056`; `LogisticNode/TransporterCountMax 0` | oil storage node (200); no FactoryBase |
| `1010136` Rails; `119035` AF Rails | `Street` | `IsRailway 1` (`0x1420eb540` reads tag into `+0x5d`; tag @0x1452b87c8), `IsLogicRoad 0`, `ConstructionMode Railway` | path layer for railway layer (trains, `TrainAsset 120025`); no storage/no goods |
| `112842` Canal | `Street` | `IsLogicRoad 0`; irrigation cfg files `irrigation_channel_*`; GroundDecalAsset of WaterFurrow 114545; `IrrigationPipe 112842` in AI | irrigation channel path; no goods |
| `114544` Water Pump | `IrrigationPropagationSource` | irrigation source | irrigation only; no goods |

Chain evidence: `electricity oil chain` 500506 = 100780 Oil Power Plant <- 100783 Oil Harbor <- 1010136 Rails <-
101331 Oil Refinery, + 100784 Oil Storage. `africa irrigation chain` 117782 = Building 112842 Canal, Tier1 Item 114544
Water Pump. Oil Refinery 101331: FactoryOutputs oil 1010566 Amount 1 StorageAmount 200 CycleTime 15, LogisticNode
TransporterCountMax 0 PathLayers Railway, ModuleOwner ModuleGUID 101332 (Oil Pump); Oil Power Plant 100780: FactoryInputs
oil 1010566 Amount 1 StorageAmount 100 CycleTime 5, template PowerplantBuilding LogisticNode PathLayers Street;Railway
(templates.xml line 38491), WarehouseTransporterAsset 120025. **Viewer:** a building without FactoryBase inputs/outputs is
neither producer nor consumer; matching goods across it by product GUID stays a viewer rule (there is no engine
pass-through). For later storage/carrier reading: `WarehouseStorage/StorageMax` reader `0x142127c80` (`StorageMax`
`0x1452bbb78`, `WarehouseStorage` `0x1452bbc18`), `ProductStorageList` reader `0x1420ea1d0` (tag `0x1452af738`), Street
`IsRailway` `0x1420eb540`; `whole_chain.rs` reads none of these yet.

**UNKNOWN (108):** where `OutputAmountFactor` (+0x54) is read; names of components 768/772/773/779/778(+0x10) and session
effects behind terms +0x1D4/+0x1D8/+0x1D0/+0x1E8/+0x1E4 (addresses proven, property names not mapped here); exact
internal formula of `0x140d4b620` (+0x1DC, unresolved registers); purpose/consumer of the `ProductivityTimeMultiplier`/
`ProductivityPoints` timer `0x140d50e70` (`Factory7+0x138`); whether game UI computes counts client-side (none found);
`CLogisticNode+0x10` subobject methods vt2/v6/v9/v13/v15/v18/v40 beyond call sites; `SupportBuildings` data-only use.
**Confirmations:** job 106 formulas (`0x14220e360`, `0x140d50ad0`, `0x140d523b0`, `0x140d4e790`, `0x140d49a10`,
`0x140d533d0`) confirmed 2026-12-28; component 778/0x30A used as LogisticNode storage/logistics confirmed by code;
`whole_chain.rs` pass-through INFERRED only, no engine function. — **Updated 2026-12-29 (job 122): component/property names now PROVEN from property-name table base `0x145f0a110` (entry = base + 8·id): 768 Electrifiable, 775 Industrializable, 824 FactoryUpgrade, 828 IndustrializableUpgrade, 846 UpgradeList, 789 Powerplant, 778 LogisticNode, 779 Maintenance, 773 Heated, 772 FreeAreaProductivity, 347 Pausable; term `+0x1D8` is the electricity/industrialization factor (ElectricityBoost effective) and `+0x1E4` is FreeAreaProductivity (see Job 122 below). `0x140d4b620` (+0x1DC) still UNKNOWN detail; `+0x1D4` source subobject in LogisticNode still UNKNOWN.**

### Job 122 (Anno 1800, 2026-12-29, installed `Anno1800.exe` raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`assetspc.xml`/`properties*.xml`): extra goods and electricity in the rate — PROVEN unless marked

confirmed 2026-12-29 by `checks`, read again in today's exe: the extra good, counter up to 100000 and (index + product) % cycle == 0
(0x140d510ba, 0x140d510cb, 0x140d51194 to 0x140d5119d); electricity counts when Boosted or Mandatory is set and the building has power
or the bit 0x1000 is set (0x140d469b7 to 0x140d469ed); E = (boost + flat) * (1 + percent / 100) with the clamp by sign (0x1421f8e4e);
the sum with +0x1D0, +0x1D8 and +0x1E0, then two factors, stored in +0x1F0 (0x140d523fc to 0x140d5267b); the base productivity
(0x14220e270 whole). To add: 0x140d4e790 begins with `b[+0x21f]`, and when that is set the productivity is 1 whatever else holds
(0x140d4e7a0). Also read: a building has power when it is forced, when a power plant in its list works (+0x238), or when an upgrade
brings the kind it takes (0x141049b63, 0x141049c1a, 0x141049cb9 to 0x141049ccb); a plant comes into the list only when its kind is the
building's (0x141049b08). NOT read again: how the power plant finds the buildings, the pause of a mandatory building beyond its test
(0x141049fa3), and the counts of the shipped files.

**Short answer.** (a) `FactoryUpgrade` (`824`, reader `0x14220fa10`) carries an `AdditionalOutput` vector (16-byte items `{Product +0, ForceProductSameAsFactoryOutput +4, AdditionalOutputCycle +8, Amount +0xc}`); `OnProductionFinish 0x140d527a0` calls `0x140d51070` at `0x140d52a44`, which advances the per-building cycle counter `i[host+0x140] mod 100000`, computes `idx = low32(ownerId + c)`, fires item `i` iff `(idx + product_i) mod AdditionalOutputCycle_i == 0`, adds `{product, amount}` to storage via LogisticNode `vt18(...,18,...)` and to the produced vector. Extras cost **no inputs**. Average: `output/min = (60000/T_ms) * P * (A_out + Σ Amount_i/AdditionalOutputCycle_i)`. (b) Electricity enters as **flat additive term `f[+0x1D8] = E`** in the F0 sum: `E = effective ElectricityBoost` (`Electrifiable` property `768`, default **1** = +100 points) when the building is *powered* and is `Industrializable` (`775`) with `BoostedByIndustrialization` (`+0x11`, default 1) or `MandatoryIndustrialization` (`+0x10`, default 0); else `E = 0`. Powered = `b[comp768+0x21]` (IsPowered, set from provider list/`ProvideIndustrialization`) or global cheat bit `0x1000`. For `MandatoryIndustrialization 1` without electricity, Pausable bit 9 (`0x1410a5bc0(comp347,9,1)`) sets pause `+0x200` → `P = 0` (no production). For boosted-only without electricity `E=0` → 100 %. With electricity default F0 = 1 (base) + 1 (E) = **2.0 = 200 %**. (c) Percent bonuses: flat points are added to the base; percent entries are summed and multiplied once onto `(base+flat)` (`0x14220e270`: `B_eff = clamp_sign((pct*(base+flat)/100)+(base+flat))`); then electricity, area, session, main-module terms are added as points into F0 and module/FreeArea factors multiply the whole sum.

**WRONG, 2026-12-29 (F48):** a farm with a silo does not work at P = 1 with a third more. `SiloBuff` and `Fertilizer_Buff` also say
`ProductivityUpgrade` 100 percent, `TractorBuff_Normal` 200: P = 2 and 3, and the goods 2.67 and 4 times. See "With a silo, a tractor barn or
power" under "How many buildings feed one of the next".

#### (a) Extra goods: `FactoryUpgrade` / `AdditionalOutput`

- **Data path.** `UpgradeList` (property **846/0x34E**) gives active entries (`host.vt3(846,1)`, pointers `+0x10..+0x18`); each entry's asset has property **824/0x338 `FactoryUpgrade`**, getter **`0x14202da90`** (`mov eax,338h` → `0x14209ef50(asset+8,…,824)`), layout from XML reader **`0x14220fa10`** (3765 B): `+0x10` `ProductivityUpgrade` {`Value i16 +0`, `Percental u8 +2`}; `+0x14` `AddedFertility`; `+0x18` `OutputAmountFactorUpgrade`; `+0x20..+0x30` **`AdditionalOutput` vector, stride 0x10**: `{Product i32 +0, ForceProductSameAsFactoryOutput u8 +4, AdditionalOutputCycle i32 +8, Amount i32 +0xc}` (push `0x14220fe6f..0x14220fe93`; tags `AdditionalOutput`@0x1452da018, `AdditionalOutputCycle`@0x1452d9ea0, `ForceProductSameAsFactoryOutput`@0x1452d9e80, `Amount`@0x14507029c, `Product`@0x1450f59a0); `+0x38..+0x48` `InputAmountUpgrade`; `+0x50..+0x60` `ReplaceInputs`; `+0x68` `NeededAreaPercentUpgrade`; `+0x6c` `MaxWorkerAmountUpgrade`. Second parser `0x1582d2d40` (calling `0x14220f4e0`, 104 B, same 16-byte item layout) reads the same tags into another property class (`0x14220f6b0`→`0x141ff4d70`, property id UNKNOWN, not factory path).
- **When/how.** `OnProductionFinish 0x140d527a0` (1133 B) clears `+0x130`, adds main output `{+0x168,+0x16c}` to storage (`0x1410e4fa0` fallback at `0x140d529e6`) and vector (`0x140d52a0e..2c`), then calls `0x140d51070(host, producedVector)` at `0x140d52a44` (and `0x140d53ba0` feedback pass at `0x140d52a50`). `0x140d51070` (1070 B): gets UpgradeList; increments `i[host+0x140]` (`0x140d510ba 41 FF 86 40 01 00 00`); wraps at 100000 (`0x140d510cb 41 81 F8 A0 86 01 00`; sequence 1..99999,0); `idx = u32(low32(qword[owner+0x28]) + c)` (owner id low dword; `0x140d5110c add ebx,r8d`); per item: skip if `Product==0 && Force==0`; skip if `Amount<=0 && Cycle<=0`; `product = Force ? i[host+0x168] : i[item+0]`; `amount = i[item+0xc]`; test `eax = idx + product` (`0x140d51194 42 8D 04 03`), `div dword[item+8]` (`0x140d5119a F7 76 08`), fire iff remainder `edx==0`; if fired binary-search product in sorted inputs `q[host+0x148]..+0x150` only to pick one of two storage paths, gets LogisticNode `host.vt3(778,1)`, calls `(storage+0x18).vt18(..., product, amount, 18, ...)` at `0x140d512f6` or `0x140d51408`, pushes `{product, amount}` to vector (`0x140d5142c..58`). Extras never call `0x1410e4fa0` (main-output fallback only) and never remove inputs; input consumption is in cycle start `0x140d521e0` at `0x140d52332` (`vt19(...,18,0,0)` per input entry).
- **Formula whole.** `T_ms = trunc(float32(CycleTime_s)*1000)`; `P` = current productivity (below); `A_out = i[host+0x16c]` (last FactoryOutputs entry, `0x140d50e00`). Per finished cycle `k` (counter `c = k mod 100000`), item `i` fires iff `(u32(low32(ObjectId)+c) + product_i) mod AdditionalOutputCycle_i == 0`. Average per cycle `A_out + Σ_i Amount_i/AdditionalOutputCycle_i` (exactly 1/cycle for cycles dividing 100000; ≤1 hit/100000 drift otherwise); average output/min `= (60000/T_ms) * P * (A_out + Σ_i Amount_i/AdditionalOutputCycle_i)`. Transport scheduler `0x140d533d0` books only `60000/T_ms * i[+0x16c] * F0` (extras not in booking rate). Note when `Amount>0 && Cycle<=0` would divide by zero; no shipped data has it.
- **Shipped check:** 178 `AdditionalOutput` places (112 GuildhouseItem, 63 GuildhouseBuff, 3 FestivalBuff); `269978 SiloBuff`, `269979 TractorBuff_Normal`, `25713 Fertilizer_Buff` = Force 1, Cycle 3, Amount 1 → farm at P=1 averages ×(1+1/3); `190619 Veteran Whaler` Product 1010234, Cycle 5, Amount 1; `142430 HarvestFestivalProductionBuff` 4 items (products 1010257/120016/1010259/1010258 @ cycles 8/9/10/11, Amount 1); Force 1 appears 14 times in assets.xml (plus 2 blank).

#### (b) Electricity / industrialization in productivity

- **Property/component ids (PROVEN via property-name table base `0x145f0a110`, entry = base + 8·id):** 768/0x300 **Electrifiable**, 775/0x307 **Industrializable**, 824/0x338 **FactoryUpgrade**, 828/0x33C **IndustrializableUpgrade**, 846/0x34E **UpgradeList**, 789/0x315 **Powerplant**, 778/0x30A **LogisticNode**, 779/0x30B **Maintenance**, 773/0x305 **Heated**, 772/0x304 **FreeAreaProductivity**, 347/0x15B **Pausable**.
- **Readers (PROVEN):** `0x1421f8ea0` Electrifiable (table `0x1452da8f8`): `+0x10` `ElectricityBoost` f32 (`0x1421f8ec4`; default **1** in properties.xml), `+0x14` `ElectrifiedEffect` int (`0x1421f8ed7`), `+0x18` `ShowPowerInObjectMenu` bool (`0x1421f8eed`). `0x142285b90` Industrializable (table `0x1452ecc88`): `+0x10` `MandatoryIndustrialization` bool (default 0), `+0x11` `BoostedByIndustrialization` bool (default **1**), `+0x14` `TransporterIndustrializationFactory`, `+0x18` `TransporterIndustrializationWarehouse`, `+0x1c` `ReceivingIndustrializationType` enum word (default Powerplant; enum table `0x1452d1028`). `0x142285f60` IndustrializableUpgrade (table `0x1452ecc38`): `+0x10` `ProvideIndustrialization` bool, `+0x12` `ProvidedIndustrializationType` enum word (default −1), `+0x14` `ElectricityBoostUpgrade` {`Value i16 +0`, `Percental u8 +2`} (`0x1420a2820` at `0x1422860f7`). `0x142336490` Powerplant (table `0x1452f1008`): `+0x10` `IndustrializationDistance` f32 (default 25; Oil 100780=35, Gas 117547=42, Fuel 7399=42, Colony Oil 5164=35, DLC12Dam 6006=50, one 500), `+0x14` `IndustrializationType` enum (default Powerplant). `0x14229ef60` IndustrializableUpgrade keys (`ProvideIndustrializationKey +0x78` etc.) is ItemKeywords UI only.
- **Powered (IsPowered) chain:** Electrifiable component 768 runtime block (`host.vt3(768,1)`), vtable `0x1451176a8` (39 slots): slot 30 `0x141049a10` remove provider, slot 31 `0x141049aa0` add provider, slot 36 `0x141049f50` update, slot 37 `0x1403f7470` returns `b[+0x20]`, slot 20 `0x141049d20` `IsPowered` reads `+0x21`. `0x141049aa0` (when provider in range): requires Powerplant (789) `w[PowerplantBlock+0x14] == w[IndustrializableBlock+0x1c]`; inserts provider into list `comp+0x28` (sorted, `0x140c26950`), calls `0x141049b40(comp,0,0)` if empty; `0x141049a10` removes (`0x140c319c0`). `0x141049b40` (455 B) sets `b[comp+0x20]`: true if `force!=0`; else any provider building != arg2 whose Powerplant block `b[comp789+0x238] != 0`; else any UpgradeList entry via `0x14202de90` (property 828) with `b[+0x10]!=0` ProvideIndustrialization and `w[+0x12]==w[Ind+0x1c]`; else false. `0x141049f50` (129 B): `old=b[comp+0x21]`; `new=comp.vt37(comp)=b[comp+0x20]`; `b[comp+0x21]=new`, if changed calls vt38 stub; then reads Pausable 347, `r3=0x141049d40(comp)` (asset's Industrializable block, property 775 via `0x14202a990`); if `b[r3+0x10]!=0` (**MandatoryIndustrialization**) and `0x140d469a0(comp)==0` → `0x1410a5bc0(comp347, 9, 1)` (`rdgs::CPropertyPausable::SetPaused`, bit **9**; `0x141049fc1`), else 0.
- **`0x140d469a0(comp768)` = electricity available** (debug text `"   Electricity available: "`@0x14511f950 in `0x140d48170` at `0x140d483ec`): true iff (`b[Industrializable+0x11]` Boosted !=0 OR `b[Industrializable+0x10]` Mandatory !=0) AND (`b[comp768+0x21]` IsPowered !=0 OR global bit `(i[q[globalObj 0x1462d5c60 -8 +0x50]+8] & 0x1000) != 0` — override/cheat bit, INFERRED from Lua `GetIsElectricityCheated` 0x14515baf8). Both flags 0 → always false.
- **Pausable → paused:** `0x140d49560` writes Factory7 `+0x200` (and `+0x203` = Pausable bit 10): `paused = b[+0x21E]!=0 || 0x1410a6870(Pausable)==0`; `0x1410a6870` returns 1 only if no pause bit 0..18 except {3,10,13} is set (bit 9 included), so missing mandatory electricity sets `+0x200`=1; `0x140d4e790` returns `P=0` when `b[+0x200]!=0` (arg2=0 from `0x140d52710` at `0x140d5272f`).
- **Electricity in F0:** `0x140d523b0` factor recompute (every tick from `0x140d49a10` at `0x140d49ad7`): `f[+0x1D4]=0x140d50550(host,0)` (component 778 LogisticNode +0x10 lookup; meaning UNKNOWN); `r2=host.vt3(768,1)` (`0x140d523f7 mov edx,300h`); if `r2!=0 && 0x140d469a0(r2)!=0`: `f[+0x1D8]=0x140d46a00(r2)` (`0x140d52420/0x140d5242c`), else 0 (`0x140d5243a`); added to running sum at `0x140d52431 addss xmm7,xmm0`. `0x140d46a00` (137 B): `asset = q[0x1462da330].vt3(i[q[comp+8]+8])`; `block=0x14202a290(asset)` (getter property 768 Electrifiable; immediate 768 at `0x14202a2b2`); if null 0; `r3=host.vt3(846,1)`; return `0x1421f8cc0(block, r3? r3+0x10 : 0)`. `0x1421f8cc0` (475 B): `base=f[block+0x10]` (ElectricityBoost, default 1); `flat=0,pct=0`; per UpgradeList entry `rec=0x14202de90(entry)` (property 828 IndustrializableUpgrade): if `b[rec+0x16]!=0` `pct+=i16[rec+0x14]` else `flat+=i16[rec+0x14]` (ElectricityBoostUpgrade); result `E = (base+flat) + pct*(base+flat)/100` sign-clamped by base sign (`max(0,·)` if base>0, `min(·,0)` if base<0; constant 100 @0x14550dde8). Default boosted building `E=1.0` = +100 points; `269201 "Productivity - Decree 4 Buff"` Value 50 Percental 1 → `E=1.5`.
- **F0 whole:** sum `f[+0x1D4]+f[+0x1EC]+f[+0x1D0]+f[+0x1D8]+f[+0x1E0]`, multiplied by `f[+0x1DC]` (`mulss xmm7,[rdi]` at `0x140d52645`) and `f[+0x1E4]` (`mulss xmm7,[r14]` at `0x140d5264e`), clamp ≥0 (`0x140d52658..0x140d52674`), stored `f[+0x1F0]` (`0x140d5267b`): **`F0 = max(0, (fArea + B_eff/100 + fSession + E + fMainModule) * fModule * fFreeArea)`**. `P = F0 * f[+0x1E8]` plus optional Heated/incident factors in `0x140d4e790`; `f[+0x1E8]=0x1410632c0(comp779 Maintenance)` unless asset has Powerplant block (`0x14202b790` property 789 non-null → 1.0) or no Maintenance component → 1.0. Consequences: powered Electrifiable+Boosted/Mandatory with default boost → `1+1=2.0` (200 %); unpowered boosted-only → `E=0` → 100 %; unpowered Mandatory → pause `+0x200` → P=0; ElectricityBoost 0 on 10 shipped assets (1010521 Steam Shipyard, 101269 colony Cattle Farm, 101272, 101262, 270044, 5457, 7319, electric modules 8027/8002/8026) → E=0 even powered, mandatory pause still applies.
- **Shipped counts:** Electrifiable 292 (274 empty defaults; ElectricityBoost 0 on 10); Industrializable 334 (BoostedByIndustrialization 0 on 69; MandatoryIndustrialization 1 on 51 e.g. 1010301/02/03 heavy_06/07/08, 1010323/24/26 workshops, 1010491/92 monuments, 1010521 shipyard, 118735 Telephones; Mandatory 1 + Boosted 0 on 3; default Boosted 1, Receiving Powerplant); ElectricityBoostUpgrade only 269201; ProvideIndustrialization 1 on 18 places (items incl. Nikola Tesla 191355, Dynamo 190827, Steam Turbine 190828, Parsons Turbo Generator 190829, 3 buffs); Powerplant distances as above.

#### (c) How bonuses join (whole formulas)

1. **Base productivity `0x14220e270(FactoryBase, upgradeList)`** (239 B; called `0x140d50b82` in `0x140d50ad0`, stored `f[+0x1EC]=float(B_eff)/100` at `0x140d50ba2`): `base=i32[FactoryBase+0x44]` (BaseProductivity, default 100); per host UpgradeList entry's `ProductivityUpgrade` (`Value i16 +0x10`, `Percental u8 +0x12` via `0x14202da90`→FactoryUpgrade block? actually entries' FactoryUpgrade `+0x10`): `Percental==0` adds `Value` to `flat`, `Percental!=0` adds to `pct`; **`B_eff = clamp_by_sign(base) of (pct*(base+flat)/100 + (base+flat))`** (integer i16 sums, `/100` trunc toward zero; `0x14220e328..0x14220e354`; initial `v2=base+flat`, `v1=pct`; result `v1*v2/100+v2`; base>0 clamp max 0, base<0 clamp min 0). Flat adds points; percent sums multiply once on `(base+flat)`, not compounded.
2. **Electricity boost `0x1421f8cc0`: `E = (ElectricityBoost + Σ flat ElectricityBoostUpgrade) * (1 + Σ pct/100)`**, sign-clamped (float; 100 @0x14550dde8).
3. **Join in F0 `0x140d523b0`:** base `B_eff/100`, E, area/session/main-module terms added as points; module multiplier `f[+0x1DC]` and FreeArea `f[+0x1E4]` multiply whole sum; maintenance `+0x1E8` and optional factors multiply P. Electricity is not a multiplier on base: default 1+1=2.0. Extra goods are not part of P/F0: added to output amount per cycle; `output/min=(60000/T_ms)*P*(A_out+Σ Amount/Cycle)`, while booking `0x140d533d0` uses `F0` only without extras.

### Address / byte table (what · viewer today · finds again)

| Address · bytes | What code does | Viewer today | Finds again |
|---|---|---|---|
| `0x14220fa10` (3765 B; table `0x1452da178`) | XML reader property 824 FactoryUpgrade: fills `+0x10` ProductivityUpgrade, `+0x14/+0x18`, `+0x20..+0x30` AdditionalOutput vector stride 0x10 (Product+0/Force+4/Cycle+8/Amount+0xc), `+0x38..+0x60` Input/Replace, `+0x68/+0x6c` | not used | `tag FactoryUpgrade`; getter `0x14202da90` immediate `0x338` |
| `0x14202da90` | getter property 824 FactoryUpgrade block on an upgrade entry (`0x14209ef50(asset+8,…,824)`) | not used | immediate 0x338 |
| `0x14220f4e0` (104 B) / `0x1582d2d40` (432 B) | second AdditionalOutput item parser / parser into another property class (not factory path) | not used | strings `AdditionalOutputCycle`/`ForceProductSameAsFactoryOutput`/`Amount`, `AdditionalOutput`@0x1452da018 |
| `0x140d51070` (1070 B) | OnProductionFinish extras: `inc dword [host+0x140]` (`0x140d510ba 41 FF 86 40 01 00 00`), wrap 100000 (`0x140d510cb 41 81 F8 A0 86 01 00`), `idx=low32(ownerId+0x28)+c` (`0x140d510de..110c`), test `(idx+product)%cycle==0` (`0x140d51194 42 8D 04 03`, `0x140d5119a F7 76 08`), AddGoods vt18 type 18 to LogisticNode storage (`0x140d512f6`/`0x140d51408`), vector push `0x140d5142c..53` | not used | call at `0x140d52a44`; bytes above |
| `0x140d527a0` (1133 B) | OnProductionFinish: clears `+0x130`, adds main output (`0x140d529e6` `0x1410e4fa0` fallback), pushes main (`0x140d52a0e..2c`), calls `0x140d51070` at `0x140d52a44` (`e8 27 e6 ff ff` bytes `0x140d52a44`), feedback pass `0x140d53ba0` at `0x140d52a50` | not used | call `0x140d51070` |
| `0x140d521e0` (454 B) | cycle start: consumes each input `vt19(...,product,amount,18,0,0)` at `0x140d52332`, sets `+0x130=1`/`+0x134=T_ms` (`0x140d52377/8a`) | not used | `vt19` call |
| `0x140d46a00` (137 B) | electricity factor: owner asset → getter 768 Electrifiable (`0x14202a290`, immediate 768 at `0x14202a2b2`), UpgradeList vt3(846,1), `0x1421f8cc0` (`0x140d46a62/76`) | not used | calls `0x14202a290`/`0x1421f8cc0` |
| `0x1421f8cc0` (475 B) | Electricity boost: base `f[block+0x10]`; per UpgradeList entry property 828 flat/pct `i16[+0x14]`/`b[+0x16]`; `(base+flat)*(1+pct/100)` sign-clamped (100 @0x14550dde8) | not used | reads `i16[+0x14]`/`b[+0x16]`; const 100 |
| `0x140d469a0` (85 B) | electricity available: Industrializable (getter 775 via `0x141049d40`) Boosted +0x11 or Mandatory +0x10, AND `b[comp768+0x21]` or global bit 0x1000 (`[0x1462d5c60]->+0x50+8`); debug text `"Electricity available: "`@0x14511f950 in `0x140d48170` at `0x140d483ec` | not used | bytes `80 78 11 00`, `80 78 10 00`, `80 7B 21 00` |
| `0x140d523b0` (854 B) | recomputes f[+0x1D0..1F0]; electricity `r2=vt3(768,1)` (`0x140d523f7 ba 00 03 00 00`), `0x140d469a0` (`0x140d52420`), `0x140d46a00` (`0x140d5242c`), store `+0x1D8` (`0x140d5243a`), add `0x140d52431`; multiply `f[+0x1DC]` (`0x140d52645 f3 0f 59 3f`), `f[+0x1E4]` (`0x140d5264e f3 41 0f 59 3e`), clamp/store `+0x1F0` (`0x140d5267b`) | not used | call `0x140d49ad7`; bytes above |
| `0x1421f8ea0` (95 B) | reader Electrifiable (768): `ElectricityBoost` float +0x10 (`0x1421f8ec4`), `ElectrifiedEffect` +0x14 (`0x1421f8ed7`), `ShowPowerInObjectMenu` +0x18 (`0x1421f8eed`) | not used | `tag ElectricityBoost`; table `0x1452da8f8` |
| `0x14202a290` (253 B; `home_8=768` at `0x14202a2b2`) | getter property 768 Electrifiable block on asset | not used | immediate 768 |
| `0x142285b90` (546 B) | reader Industrializable (775): Mandatory +0x10 (`0x142285bc9`), Boosted +0x11 (`0x142285bdf`), TransporterFactory/Warehouse +0x14/+0x18, ReceivingIndustrializationType enum +0x1c (`0x142285c38`, enum table `0x1452d1028`) | not used | `tag MandatoryIndustrialization`; table `0x1452ecc88` |
| `0x142285f60` (530 B) | reader IndustrializableUpgrade (828): ProvideIndustrialization +0x10 (`0x142285f96`), ProvidedIndustrializationType +0x12 (`0x142285fc8`), ElectricityBoostUpgrade +0x14 (`0x1422860f7`) | not used | `tag ElectricityBoostUpgrade`; table `0x1452ecc38` |
| `0x14202a990` (`mov eax,307h`) / `0x14202de90` (`mov eax,33Ch`) | getters property 775 Industrializable / 828 IndustrializableUpgrade blocks | not used | immediates 307h / 33Ch |
| `0x142336490` (489 B) | reader Powerplant (789): IndustrializationDistance float +0x10 (`0x1423364c6`), IndustrializationType enum +0x14 (`0x1423364f9`) | not used | `tag IndustrializationDistance`; table `0x1452f1008` |
| `0x14202b790` (`mov eax,315h`) | getter property 789 Powerplant block; in `0x140d523b0` presence test → power plants `f[+0x1E8]=1.0` | not used | immediate 315h |
| `0x141049d40` (169 B) | returns owner asset's Industrializable block (getter 775), default global block `0x14641c148` | not used | call `0x14202a990`; calls `0x140d469a9/b7` |
| `0x1403f7470` (5 B) | Electrifiable slot 37: returns `b[arg1+0x20]` | not used | class `0x1451176a8` slot 37 |
| `0x141049f50` (129 B) | Electrifiable update: `b[+0x21]=vt37`; if Mandatory (`b[Ind+0x10]`) and `0x140d469a0==0` → `0x1410a5bc0(comp347, 9, 1)` (`0x141049fc1`) | not used | call `0x140d469a0` at `0x141049fa8`; `0x1410a5bc0` |
| `0x141049b40` (455 B) | recomputes `b[+0x20]`: active provider in list `+0x28` (Powerplant block `b[+0x238]!=0`) or UpgradeList entry with ProvideIndustrialization + matching ProvidedType/ReceivingType (`0x141049ca8..ccb`) | not used | reads `0x14202de90(entry)` at `0x141049ca8` |
| `0x141049aa0` / `0x141049a10` | Electrifiable slots 31/30: add/remove provider building in `comp+0x28` (type match; sorted list `0x140c26950`/remove `0x140c319c0`) | not used | class `0x1451176a8` slots 31/30 |
| `0x1410a5bc0` (2146 B) | Pausable `SetPaused(bit, bool)`: bit mask at `comp+0x10`, logs `rdgs::CPropertyPausable::SetPaused`@0x145146490 | not used | string `rdgs::CPropertyPausable::SetPaused` |
| `0x140d49560` (350 B) | syncs Pausable 347 to Factory7 `+0x200` paused (skips bits {3,10,13} via `0x1410a6870`; `+0x203`=bit10) | not used | calls `0x1410a6870`; store `+0x200` |
| `0x1410a6870` (203 B) | returns 1 iff no Pausable bit 0..18 except {3,10,13} set (bit 9 included) | not used | constants 3,0xA,0xD |
| `0x140d4e790` (297 B) | current P: `+0x200` paused → 0; else `F0*f[+0x1E8]` (Heated property 773 factor at `0x140d4e855` via `0x14202a790`) | not used | call `0x140d5272f`; gate `+0x200` |
| `0x14220e270` (239 B) | base productivity B_eff: `flat` (Percental==0), `pct` (Percental!=0), `(pct*(base+flat)/100)+(base+flat)` sign-clamped (`0x14220e328..0x14220e354`) | not used | call `0x140d50b82`; `0x14220e2db 0F BF 48 10` |

**Shipped files checked:** `assets.xml`/`assetspc.xml`: `AdditionalOutput` 178; SiloBuff 269978 / TractorBuff_Normal 269979 / Fertilizer_Buff 25713 = Force 1, Cycle 3, Amount 1; Veteran Whaler 190619 Product 1010234 Cycle 5 Amount 1; HarvestFestivalProductionBuff 142430 4 products cycles 8/9/10/11; `properties.xml:13292` Electrifiable default ElectricityBoost 1; `properties.xml:13329` Industrializable defaults (BoostedByIndustrialization 1, Mandatory 0, Receiving Powerplant); Industrializable 334 (Mandatory 1 on 51, Boosted 0 on 69, Mandatory 1+Boosted 0 on 3); Electrifiable 292 (ElectricityBoost 0 on 10); ElectricityBoostUpgrade only 269201 (Value 50, Percental 1); ProvideIndustrialization 1 on 18 places; Powerplant distances Oil 100780=35, Gas 117547=42, Fuel 7399=42, Colony Oil 5164=35, DLC12Dam 6006=50, one 500, default 25.

**UNKNOWN:** identity/meaning of Factory7 `+0x1D4` source subobject in LogisticNode 778 `+0x10` (`0x140d50550`), internals of Maintenance factor `0x1410632c0`; event/feedback payload of `0x140d53ba0`; difference of the two AddGoods storage branches in `0x140d51070` (both call slot 18 type 18); who issues the power-plant range query calling Electrifiable slots 30/31 and exact meaning of Powerplant runtime byte `+0x238` ("active", INFERRED); global override bit `0x1000` (cheat, INFERRED from Lua string `GetIsElectricityCheated`); property class/id parsed by `0x1582d2d40`/`0x14220f4e0`; initial value of Factory7 `+0x140` counter (assumed 0); Frequency drift ≤1 hit/100000 cycles for cycles not dividing 100000; `0x141049d20` script getter `IsPowered` read path beyond name.

**Leads confirmed / WRONG (2026-12-29):** confirmed `0x14220fa10` FactoryUpgrade reader; `AdditionalOutputCycle`@0x1452d9ea0; item fields Product+0/Force+4/Cycle+8/Amount+0xc; `0x140d51070` call `0x140d52a44`, counter +0x140 wrap 100000, `(idx+product)%cycle`; readers `0x1421f8ea0`/`0x142285b90`/`0x142285f60`/`0x142336490` offsets; `0x140d469a0`+`0x140d46a00`; ElectricityBoostUpgrade tag; wiki lead "Silo/Tractor P += bonus, extra every 3rd cycle" matches formula (force=1 extra output; productivity bonuses join by flat+percent sums; `P=1+...`). **WRONG/corrected:** lead "adds extra goods via `0x1410e4fa0` after binary search" — `0x140d51070` calls LogisticNode `(storage+0x18).vt18(...,18,...)` directly; `0x1410e4fa0` is only the main-output fallback in `0x140d527a0`; lead "`0x1410aa7c0` Powerplant reader" — it is only a class namer (`0x14004f950(arg2,"Powerplant")`); tag reader is `0x142336490`, getter `0x14202b790` (789), runtime component `0x1410aab20`/`b[+0x238]`; lead "`0x140d46a00` factor is asset 0x14202a290 × upgrade list default 1" — asset lookup is the owner building's Electrifiable (768) block via asset registry + `0x14202a290`, factor from `0x1421f8cc0` = ElectricityBoost + IndustrializableUpgrade flat/pct; job 108 labels `+0x1D8` = electricity/industrialization (not generic asset factor), `0x14202b790` in `0x140d523b0` is a Powerplant presence test (power plants `f[+0x1E8]=1`), Heated factor in `0x140d4e790` is property 773 (+0x14).

### Job 109 (Anno 117): how goods go on through a production chain (2026-12-28, installed `Anno117.exe` raw `short`/`code`/`about`/`run` + shipped `assets.xml`/`properties.xml`/`templates.xml`/`texts_english.xml`; subagent 109A + own checks)

confirmed 2026-12-28 by `checks`, read again in today's exe: the length of a cycle (0x14ff08f6b to 0x14ff08f8f), the goods in a minute
60000 / length * amount * +0x1C4 (0x1437219b2 takes, 0x143721bac makes), +0x1C4 = max(0, (+0x1C0 + +0x1B0) * +0x1B4 * +0x1B8)
(0x14ff28f6e), the countdown by productivity * 100 for each 100 ms (0x143717e83). NOT read again: the Lua side of (b), the water of (c)
beyond its first step (0x142ec0244 to 0x142ec02db), and the counts of the shipped files.

**Confirmed today:** Factory7 working test `0x143725312 C5 F8 57 C0`, `0x143725316 C5 F8 2F 80 C8 01 00 00`,
`0x14372531e 0F 83` (job 107); cycle subtract `0x143717e73 vmulss xmm1,xmm2,[0x146324498]=100`; `0x143717e7b vsubss`;
`0x143717e83 C5 FA 11 96 3C 01 00 00`; target formula `0x14ff28f3e..6e`; remaining set from `q[+0x1d0]` at
`0x14371fe39/42`. **WRONG in job 107 (2026-12-28, job 109):** `0x14ff28e80` is not called directly at `0x143717e1d`;
`0x143717e1d` calls `0x14371fea0`; `0x143717e25` calls wrapper `0x143720210` -> `0x14ff28e80`; `0x14ff29fd0` is reached
through `0x1437203d0` at `0x143717e2f`, not `0x143717e25`.

#### (a) Output of a building in a minute — every term, tag, unit

- **`FactoryBase` (property 855) reader `0x142905170`** (table `0x1456771e8`; tags `"FactoryInputs"@0x145679ae8`,
  `"FactoryOutputs"@0x145679af8`, `"CycleTime"@0x145679b30`, `"BaseProductivity"`, `"OutputAmountFactor"`; find again:
  those strings + `0x140402180/0x14042c1b0/0x14042b7a0`; viewer `facts` reads only inputs/outputs/cycletime):
  - `FactoryInputs`: vector asset `+0x10`, entries **12 B**, reader `0x142904b60`: `Product +0`, `Amount +4`,
    `StorageAmount +8`.
  - `FactoryOutputs`: vector asset `+0x28`, entries **16 B**, reader `0x142904c70` (`0x142904c93 "Product"`,
    `0x142904ccc "Amount"`, `0x142904cf5 "StorageAmount"`, `0x142904d1e "OverrideTransporterRange"`): `Product +0`,
    `Amount +4`, `StorageAmount +8`, `OverrideTransporterRange +0xc`. Shipped: all 233 `FactoryOutputs/Item` have
    Amount=1; 264 FactoryBase assets have at most 1 output item.
  - `CycleTime` -> int `+0x48` seconds (`0x142905b27`; properties.xml line 8866 default **30**; shipped values
    {45,60,90,120,150,180,240,300,20}); `BaseProductivity` -> `+0x4c` int default 100; `OutputAmountFactor` -> `+0x50`
    int default 100; `NeedsFuelInput +0x40`, `FuelStorageAmount +0x44`, `MissingConnectionInfolayer +0x54`,
    `IsMainFactory +0x58`, `ProductionOutputInfotip +0x5c`, `TeleportProducedGoodsIntoAreaStorage +0x60`,
    `FetchesInputGoodsDirectlyFromAreaStorage +0x61`, `OverrideMaxTransporterRange +0x62`, `MaxTransporterRange +0x64`,
    `TransporterRangeEffectivePercentage +0x68`.
- **Runtime `Factory7` (854, vtable `0x14572cec0`):** output product/amount `i[+0x160]` / `i[+0x164]` loaded from the
  single FactoryOutputs entry by `0x14ff28c00` (`0x14ff28c40 mov eax,[rcx]` -> `+0x160` at `0x14ff28c42`; `0x14ff28c48
  mov eax,[rcx+4]` -> `0x14ff28c4f 89 83 64 01 00 00 mov [rbx+164h],eax`, stride 0x10 at `0x14ff28c4b`); called from
  `0x14371dce0` on config reload. *Viewer:* not used. *Finds again:* `89 83 64 01 00 00`.
- **Cycle length `L_ms = q[Factory7+0x1d0] = trunc_i64(float32(i[FactoryBase block+0x48]) * 1000.0f)`:**
  `0x14ff08f50` (`0x14ff08f60 vt3(asset)` -> `0x142a1d710` FactoryBase block; `0x14ff08f79 C5 FA 2A 40 48
  vcvtsi2ss xmm0,[rax+48h]`; `0x14ff08f7e C5 FA 59 05 36 B6 41 F6 vmulss xmm0,[0x1463245bc]=1000`; trunc; missing
  asset/block -> `0x7fffffffffffffff`); stored by `0x14ff24300` at `0x14ff24354 q[arg1+0x1d0]=r2`; called via `0x14371d740`
  from Factory7 event handler `0x14fef2070` cases 2/3/5/6/7 and `0x14c3df97b`. Range shipped 20 s..300 s -> 20 000..300 000
  ms. *Viewer:* not used. *Finds again:* tag `CycleTime` + `0x142a1d710`, bytes `c5 fa 2a 40 48`, `c5 fa 59 05 36 b6 41
  f6`.
- **Target productivity `P_target = f[Factory7+0x1c4]` (0x14ff28e80, called via `0x143720210` at `0x143717e25`):**
  **`P_target = max(0, (f[+0x1c0] + f[+0x1b0]) * f[+0x1b4] * f[+0x1b8])`** (`0x14ff28f3e vaddss xmm0,xmm8,[+0x1b0]`;
  `0x14ff28f46 vmulss`; `0x14ff28f4e vmulss`; `0x14ff28f60 vmaxss`; `0x14ff28f6e vmovss [rbx+1c4h],xmm0`; bytes
  `C5 BA 58 83 B0 01 00 00`). On change sets `i[+0x130]=ceil(max(1,P_target))`, `b[+0x134]=1`. Terms:
  - `f[+0x1c0]` = Buffable-modified `BaseProductivity/100`: `0x14ff24381` calls `0x14bd7b310(FactoryBase block,
    Buffable 905+0x10)`, `0x14ff24396 f[+0x1c0]=float(r4)/100`; `0x14bd7b310` starts `v2=i[block+0x4c]`, adds each
    Buffable item value `i16[itemdef+0x10]*weight` (item def `0x142a20550`, branch byte `b[itemdef+0x12]` selects
    accumulator) and returns `clamp>=0(v1*v2/100 + v2)`; no list -> `i[+0x4c]` (no buffs: 100/100 = 1.0).
  - `f[+0x1b0]` = `0x1437198d0`: no host area block `0x14c4ec090` or no ModuleOwner (346) -> 0; else
    `float(min(i[ModuleOwner+0x50], Lm)) * (f[areaBlock+0x68] / float(Lm)) / 100`, `Lm = 0x143603d90(ModuleOwner,0)`.
  - `f[+0x1b4]` = `0x1437197d0`: no ModuleOwner -> 1; else with area block `0x14c4ec090` and `i[+0x10] > 0`:
    `t4 = float(min(i[ModuleOwner+0x70]/4, Lm)) / float(i[areaBlock+0x10])`; if `t4 >= 1` -> `t4`; if `t4 < 1` and
    Fertility (856) block `0x142a1d5d0` has `f[+0x18] > t4` -> 0, else `t4`; missing block -> 0.
  - `f[+0x1b8]` = property 857 (`FreeAreaProductivity`) `f[+0x18]` if present and `b[host+0xb4]&1`; if present but host
    bit0 clear -> -1; absent -> 1 (`0x14ff28ed7..f15`).
  - `f[+0x1bc]` = property 860 (`Maintenance`) `f[+0x68]`, else 1 (`0x14ff28f23..f36`).
  - `f[+0x1e0]` = farmfield/area factor `0x14371cee0`: if `b[+0x1ec]` or `b[+0x1ed]` or no Fertility (856) block
    `0x142a1d5d0` -> 1; else `t=i[Fertility+0x10]`, `base = 0x1432ed900(world area map by host tile w[host+0x84],
    t)/100.0f`; if `base < 1`, adds `float(i[item+0x18])/100` for entries of `arg2` with `i[item+0x14]==t`; clamp
    `max(...,0)` (`0x14371cfc4..d03c`).
- **Current productivity `P_cur = f[+0x1c8]`:** computed each tick by protected `0x14ff29fd0` (via `0x1437203d0` at
  `0x143717e2f`; reads `+0x138,+0x1bc,+0x1c4,+0x1c8,+0x1d8,+0x1e0,+0x1f0`; body UNKNOWN). Event-1 fast path
  `0x14fef2070` at `0x14fef20d2..212b`: `P_cur = 1` if `b[+0x1f0]!=0`; `0` if `b[+0x138]==0` or `b[+0x1d8]!=0`; else
  `P_target*f[+0x1bc]*f[+0x1e0]` (`0x14fef210f c5 fa 10 83 c4 01 00 00`, `0x14fef211b/2121 vmulss`, `0x14fef212b vmovss
  [arg1+1c8h]`).
- **Per-tick cycle (100 ms game tick, tick `0x143717df0` vtable slot 26):** `0x143717e04` gates host `b[+0xb4]&1` and
  `b[+0x1f0]==0`; calls `0x14371fea0` (input availability over `+0x148`, sets waiting `b[+0x1da]`), target, current,
  `0x143717b20` display `+0x140`; `0x143717e3c..e90`: if `b[+0x138]!=0` and `|f[+0x1c8]| > 1e-6` (`0x146323764`):
  **`R (+0x13c) -= P_cur * 100.0f`** (`0x143717e73` constant `100` at `0x146324498`, `0x143717e7b vsubss`,
  `0x143717e83 vmovss [rsi+13ch]`); if `R <= 0` -> OnProductionFinish `0x143720470` (`0x143717e90 E8 DB 85 00 00`); then
  start gate `0x14371f990`, TryStartDelivery `0x143719e00`.
- **OnProductionStart `0x14371fa40`** (from `0x14371f990` at `0x14371fa2b`; string
  `"rdgs::CPropertyFactory7::OnProductionStart"@0x1457536b0`): consumes inputs at cycle start: for each `+0x148` 8-byte
  entry (`product +0`, `amount +4`), `r3=host.vt2(859,1)` LogisticNode, calls `0x143b2c720(r3+0x18, &home_8, &entry,
  product, amount, 19, 0)` at `0x14371fcca` (`0x14371fc40 mov ebx,[r14+4]`, `0x14371fc44 mov edi,[r14]`, `0x14371fcb0 mov
  dword [rsp+28],0x13`); insufficient stock `0x14371fea0` sets `b[+0x1da]=1`; `0x14371fe2e C6 86 38 01 00 00 01
  b[+0x138]=1`; `0x14371fe39` + `0x14371fe42 C5 FA 11 86 3C 01 00 00 f[+0x13c]=float(L_ms)`; `i[+0x1bc]=0`; sets bit2 of
  property 857 `b[+0x1c]`; charges balance `q[+0x20]` at `0x14371fd09..fd4c` by
  `int(float(L_ms) / max(1, P_target*f[+0x1bc]*f[+0x1e0]))`.
- **OnProductionFinish `0x143720470`** (called from `0x143717e90`, `0x1436081ae`, `0x1436087df`; string
  `"rdgs::CPropertyFactory7::OnProductionFinish"@0x145753710`): `0x143720726 41 C6 86 38 01 00 00 00 b[+0x138]=0`;
  product `i[+0x160]`, amount `i[+0x164]`: if `FactoryBase.b[+0x60]` (`TeleportProducedGoodsIntoAreaStorage`) != 0
  (`0x1437207b6 80 78 60 00`) -> `r5=0x143b24f20(arg1+0x18)`, `r5.vt18(... product, amount, 19, 0)` at `0x143720b21`
  (area storage); else local storage via `0x143252c0 -> 0x1509b0fd0(arg1+0x18, ..., product, amount, 19, 0)` at
  `0x143720f58`; calls `0x14371f990` for next cycle.
- **Per-minute formulas (60000.0f at `0x1463246ac`, loaded `0x143721946 C5 7A 10 05 5E 2D C0 02`):** actual at constant
  `P_cur`: `actual cycle = L_ms / P_cur`; **`output/min = O * 60 / CycleTime_s * P_cur`**, **`input_j/min = I_j * 60 /
  CycleTime_s * P_cur`** (`O = FactoryOutputs/Item/Amount`, shipped 1). Engine's nominal rate in **`0x143721920`**
  (called each tick at `0x143717ff8`, and from `0x14fef265e`), using **`P_target`**: output `0x143721b87..ba4`:
  **`rate_out = (60000 / L_ms) * O * P_target`**; input `0x14372198d..9aa`:
  **`rate_in_j = I_j * (60000 / L_ms) * P_target`**; stores via `0x143721e10 E9 EB F8 80 0C` (jmp `0x14ff31700`) or
  clears `0x1437220b0`: `0x1500b99e0((arg4?176:200)+factory, &(product,amount))` -> maps **`factory+0xb0` = input rates
  per product**, **`factory+0xc8` = output rates per product** (key i32 product, float value +4; printed by `0x143715f00`
  as `]: -` / `]: +`); also session economy map `[thread+0x1f0]+0x70` via `0x143026160`. *Viewer:* not used;
  `facts/mod.rs:95` only prints "every N s".
- **UNKNOWN (a):** body of `0x14ff29fd0` (CurrentProductivity) protected; consumer of `OutputAmountFactor +0x50` not
  found in 48 callers of FactoryBase getter `0x142a1d710` nor factory path (output amount is `+0x164` directly).

#### (b) What the game's own chain view uses for "how many of A feed one B"

**Answer: nothing in `ProductionChain`; no quantity tag exists. The game shows processing time and tells the player to
calculate the count.**

- `ProductionChain` (property id **709**, registrar `0x143adf436` uses string `"ProductionChain"@0x145557950`, getter
  **`0x14c6c8b00`** bytes `B8 C5 02 00 00 4D 8D 43 08 48 89 D9 66 41 89 43 08`; wrapper `0x142a12090`; reader
  `0x14277c210` 1559 B table `0x14564ab30`; entry reader `0x14277b630`): `ConstructionMenuAdditionalUnlock` (int) `+0x10`
  (`0x14277c278`), `Building` root `+0x14` (`0x14277c2a2`), `Tier1` vector `+0x18..+0x20` of **32-byte entries**
  (`0x14277c2c4/2fc`), entry `Building +0`, `ForceIcon +4` (`0x14277b6ae`, properties-meta requires Product), recursive
  `Tier2` vector `+8..+0x10` (up to Tier3 per properties-meta.xml:42679+), `InfoTipHeight` float `+0x30` (`0x14277c7a7`,
  template default 400 at templates.xml:22632). **No Amount/count/ratio field anywhere.** Shipped count own parse: 138
  ProductionChain assets, keys only Building 475, Item 337, Tier1 131, Tier2 90, Tier3 6, ConstructionMenuAdditionalUnlock
  4.
- **Generated Lua UI** (`script.rda`, `data/script/types/generated/rdui/gameobjects/...`): `CProductionChainEntryBtnData`
  fields BtnData, AdditionalElements, IsCurrentAvailable, IsChainFinalGood, PaginationData, ArrowLength, FocusPriority,
  SuccessorGUID, AdditionalEntry; `CProductionChainBtnPaginationData`: ChainGuid, BuildingGuid, TotalItemsCount,
  SelectedIndex, IsFocused, Context; `CConstructionMenuRadialProductionChainData`: BuildingsEntry (2-D array),
  HeighestInfoTip — **no quantity**.
- **Game text proves what the chain view tells the player** (`texts_english.xml`): LineId `-6908401270850116182`:
  "Every Production Building has a **processing time** per 1t of output. Compare processing times between buildings in
  a Production Chain in order to **calculate how many** you need! E.g. A building with a processing time of 01:00 will
  need twice as many buildings to match the production of one with 00:30."; LineId `-6905204880792576381`: "When
  Productivity falls off, processing time increases."; further lines: "Review processing times in the building's panel…
  if a building produces 1t / 30s and the next building requiring it produces 1t / 60s, placing two… allows for full
  efficiency" (processing time labels `-6906184289080758243`, `-6905994733872603190`, `-6900433335126630356`).
- **Building "Processing Time" exposed to UI:** Lua bindings in `0x144503c00` (7381 B; called from `0x1440ab4bc` in
  `0x1440a5ee0`): **`CycleTime`** registered `0x144504443` / string `0x145679b30`, callback `0x144547370` ->
  `0x15212bb80` -> raw `q[+0x1d0]` ms; **`RelativeCycleTime`** registered `0x144504575` / string
  `"RelativeCycleTime"@0x1457c3950`, callback `0x1445474f0` -> `0x15212d680` -> `0x14ff0a090(r3)` at `0x15212d70d`
  (body obfuscated region `0x14ff08fa0`; reads `+0x1d0,+0x1c4,+0x1bc,+0x1e0,+0x1f0`). Verified by `run 0x14ff0a090`:
  **`RelativeCycleTime_ms = L_ms` if `b[+0x1f0]!=0`; else `den = P_target*f[+0x1bc]*f[+0x1e0]`;
  `den > 0 ? trunc_i32(L_ms / den) : 0`** (samples: 60000/1->60000; /2->30000; /(1.5*1.2*0.8)->41666; f1f0=1->60000;
  P=0->0). *Viewer:* not used (`facts` only shows `CycleTime` seconds). *Finds again:* strings `"RelativeCycleTime"`,
  `"CycleTime"`, registrations in `0x144503c00`, fields read in `0x14ff0a090`.
- **Rule:** the chain view shows only the building tree and processing time; count is worked out from (a):
  **`N_A/B = (I_B / O_A) * (L_A / L_B) * (P_B / P_A)`** (with shipped `O=I=1, P=1`: `CycleTime_A / CycleTime_B`).
  *UNKNOWN:* exact native UI print path ("Processing Time" via Lua methods proven; native widget not found).

#### (c) Buildings that only carry or store — the function and the rule

- **117 data:** in 129 menu chains (458 building nodes), the only nodes without FactoryBase are 6 occurrences of
  `145102 "Good Obsidian"` (Template Product, not a building) in chains `145231` Roman Idols (root `145229`), `145232`
  Roman Boardgames (root `145230`), `154952`, `154953`, `157117`, `157125`; roots have `FactoryInputs Product 145102
  Amount 1`. Not a carrier; it already is the product, next stage consumes Product 145102 directly. The 1800 inferred
  pass-through rule is **not applicable in 117 and wrong for these nodes**. **2 extra non-menu ProductionChain assets:**
  `18534 Roman Cistern`, `29529 Roman Celtic Cistern`, each `Distribution (19753/29526 AqueductDistributor) <- Main
  (19723/29525 AqueductConnector) <- Basin (19691/29524 AqueductProducer)`, 6 building nodes with no FactoryBase — they
  carry **water**.
- **Water pass rule (117's "pipeline", PROVEN):** asset blocks/tags:
  - `AqueductProducer` (prop **357**) reader `0x142a62080`: `WaterVolumeSupply` (`0x14568c5a0`) -> `+0x10` int, shipped
    100; getter `0x1429f6890`.
  - `AqueductDistributor` (prop **359**) reader `0x14ca06740` (via `0x142a61ef0`): `WaterConsumption` -> `+0x10` int,
    template default 10 (templates.xml:9435); getter `0x14c4ff420`.
  - `AqueductConsumer` (prop **358**) reader `0x142a615c0`: `AqueductConsumptionType` -> `+0x10` word
    (Optional/Mandatory/None), `AqueductConsumedWaterSupply` (`0x14568c570`) -> `+0x14` int (shipped 5/10/15/25/50…),
    buff list -> `+0x18`; getter `0x1429f69d0`.
  - `AqueductSegment` (prop **360**) getter `0x14c502bc0` **[confirmed 2026-12-31 (Job 297), deepseek (DeepSeek V4.1 Flash, Max), read by deepseek's subagent and parent: property id 360 (0x168), lookup `0x142a91a10(asset+8,...,&360)`; address is in the protected part (≥ `0x1478ed000`), marked (protected part); thunk `0x1429f6c50`; fields live at property `+0x10..+0x24`: MinimumHeight +0x10, MaximumHeight +0x14, MaximumHeightDifference +0x18, MaximumSourceConnectionHeight +0x1c, MaximumSlopePercent +0x20, AvailableHeightUnderArch +0x24, GUIDs +0x28/+0x2c]**; `IrrigationSource` (prop **858**) reader `0x14c0a16a0`:
    `RequiredAqueductWater` (`0x1456803a8`) -> `+0x2c`; getter `0x14c759210`.
  - **Rule function `0x142ec01d0`** (2215 B, called from `0x14301fdf0` at `0x14302030b`; chain `0x14301ed70` ->
    `0x14301fdf0`):
    1. producer block `r1 = host.vt2(357,1)` (`0x142ec0244`); effective supply `S = 0x142c92870(r1)` at `0x142ec02db`:
       **`S = max(0, (base + Σ_direct int(float(i16[itemdef+0x14])*weight)) * (1 + (Σ_pct
       int(float(i16[itemdef+0x14])*weight))/100))`**, base `i[r1+0x10]`, Buffable (905) list, item def `0x14c7acaf0`,
       flag `b[itemdef+0x16]` selects direct vs percentage branch, integer `/100`.
    2. for each connected target entry in `arg1+0x18..+0x20` (16-byte entries; map at target `+0x30`): target property
       359 (`0x142ec0561`); demand `D_d = 0x142a61e10(block359, Buffable905+0x10)` at `0x142ec0577`: base `i[+0x10]`,
       item def `0x14c7acaf0` value `i16[+0x18]`, flag `b[+0x1a]`, same formula. If `S - used >= D_d` (`0x142ec0589
       jl`) mark link supplied and `used += D_d` (`0x142ec0593`); also add `IrrigationSource` (858) block `i[+0x2c]`
       `RequiredAqueductWater` if it fits (`0x142ec05cf/5d4`, getter `0x14c759210`).
    3. supplied link targets with `AqueductConsumer` (358): list via `0x142f7f770`; for each consumer demand
       `D_c = 0x142c91150(consumer)` at `0x142ec094c` = `0x14c9fc9b0(block358, Buffable905+0x10)`: base `i[+0x14]`
       `AqueductConsumedWaterSupply` (or `i[+0x10]` for block 359; here consumer base `i[+0x14]`), item def
       `0x14c7acaf0` value `i16[+0x10]`, flag `b[+0x12]`, same formula; if `S - used >= D_c` (`0x142ec0959`) add to
       supplied vector `arg1+0x20`, `used += D_c`.
    4. **`i[producer block+0x2c] = used`** (`0x142ec0a32 44 89 60 2C`); serialized as `TotalUsedWaterSupply`
       (`0x142c925e0`, string `0x1456c5ea8`; `ConnectedAqueductDistributors +0x10`, `MeshGraphNetworkId +0x28`).
       Range: integer volumes; shipped Basin 100, Distribution 10, consumer buildings 5..50; sequential in vector
       order, later entries unsupplied when supply runs out. *Viewer:* only `facts/rules_117.rs:26` reads consumer
       `AqueductConsumedWaterSupply`; no supply/network calculation.
- **Goods, warehouses/stores (no pass-through building; stock + delivery):** no warehouse/transporter is a
  ProductionChain node in 117; Warehouse/StorageBase (`StorageBase` 869, `Warehouse` 871, `LogisticNode` 859) add storage
  capacity/targets. **Inputs** are consumed at cycle start from the building's `LogisticNode (859)+0x18` stock via
  `0x143b2c720` at `0x14371fcca` (stock take only, no conversion). **Outputs** go to local storage or directly to area
  storage in `0x143720470`: if `FactoryBase.b[+0x60]` == 1 (`0x1437207b6 80 78 60 00`) -> `r5=0x143b24f20(arg1+0x18)`,
  `r5.vt18(... product i[+0x160], amount i[+0x164], 19, 0)` at `0x143720b21`; else local storage via `0x1509b0fd0` at
  `0x143720f58`. **Delivery `0x143719e00` TryStartDelivery** (3631 B; called every tick at `0x143717e98`; string
  `"rdgs::CPropertyFactory7::TryStartDelivery"@0x145753b08`, logs `0x145753cd0/3c00/3c60`): returns if output product
  `i[+0x160]==0` (`0x143719e40`) or `FactoryBase.b[+0x60]!=0` (`0x143719e58`, test `0x143719e66 0F 85`); checks LogisticNode
  (859)+0x18 stock type 45 for product (`0x143719ebd call 0x1509ded50`), requires Product block `0x14277a5d0(v2)` word
  `+0x3e == 1` (`0x143719f1b: 66 83 78 3E 01 0F 85`); tries warehouse connections `factory+0xe0..+0xe8` (48-byte entries)
  via `0x14371ac30` (`0x14371a1be`), or assigned consumers `factory+0x38..+0x40` (56-byte entries) via `0x14371b090`
  (`0x14371a446`). **[WRONG, 2026-12-29 (job 132, read again in today's exe): reversed.** `factory+0xe0` 48-byte entries = **assigned consumers** (`AddConsumerAssignment 0x143721430`, delivery `0x14371ac30` at `0x14371a1be`); `factory+0x38` 56-byte entries = **warehouse connections** (`0x1502a3de0`, `TryStartWarehouseDelivery 0x14371b090` at `0x14371a446`). Assigned consumers tried first; warehouse only if no consumer order can be made and (no assignments or own storage full). See ANNO117-OBJECT-CONDITION-BITS.md Job 132.]** *Meaning:* goods leave via LogisticNode transporter/delivery to warehouse/consumer; warehouses never
  pass goods through an input->output conversion. *Viewer today:* `whole_chain.rs:162-167` reads FactoryBase
  inputs/outputs/CycleTime, treats empty as idle; `flow()` line 311 skips empty `ways()` as pass-through; on 117 it
  therefore mis-treats Obsidian 145102 as idle pass-through and lists it `lacks` for Idols/Boardgames; aqueduct chains
  not in menu and not read; no rate/productivity/water supply used.
- **UNKNOWN (c):** builder of aqueduct network topology/order in `arg1+0x18` and `+0x30` maps not decoded; consumer
  consequence of being unsupplied (mandatory pause / optional buff; `0x142c911d0` + protected `0x14d349b90`) not
  decoded; internal capacity check `0x1437182c0` and consumer delivery `0x14371b090` not fully decoded; field name/meaning
  of Product block `+0x3e` gate UNKNOWN; warehouse connection creation linkage `+0xe0..+0xe8` not fully traced.
  **[Partly answered/corrected 2026-12-29 (job 132):** `0x14371b090` is **TryStartWarehouseDelivery** (not consumer delivery); consumer delivery is `0x14371ac30` (with `0x1437182c0` output cap: `T=L/P`, cycles in travel duration D, `available+n*amount` capped at capacity). `factory+0xe0` written by `AddConsumerAssignment 0x143721430`; `factory+0x38` by `0x1502a3de0` from `CreateOrUpdateOutgoingConnection 0x14371bfb0`; outgoing connections `factory+0x58`. See ANNO117-OBJECT-CONDITION-BITS.md Job 132.]**

## What the studio itself says a property is (2026-12-29)

Both games ship the description that the studio's own editor uses for the tags of assets.xml. It says what a tag *is*, not what the program does with it: PROVEN for type, default, limits and names; a description is a
lead, to be read in the exe before anything is built on it (the one on `ModuleBuildRadius` led to the rule that modules have to touch, which the exe then proved).

| | Anno 1800 | Anno 117 |
|---|---|---|
| File | `data/config/export/main/asset/properties-toolone.xml` | `data/base/config/export/properties-meta.xml` |
| Definitions (`ValueDefinition` with a type) | 9,534 | 12,018 |
| With a `Description` | 3,069 | none |
| With `Min` / `Max` | 407 / 255 | 140 / 292 |
| `Choice` and `Flags`, each with its `DataSet` | 790 | 922 |
| The names of a `DataSet` | `data/config/export/main/asset/datasets.xml` (472 sets) | `data/base/config/game/datasets.xml` (604 sets) |

- **Where a tag stands:** `Group` > `Property` (its `Name` is the tag right under `Values`) > `ValueDefinition` (`Name`: the tag, `DataType`, `NeededProperty`: what an asset named here must have) > `Items` > the tags in it.
- **Its default** stands in the same file, in the `DefaultValues` of that group, under the same path; for an entry of a list in `DefaultContainerValues`.
- **There is no unit** as a field of its own; where the studio wrote one, it stands in the description.
- **The two games are not the same:** 3,324 paths stand in both files, 92 of them with another type. A description of Anno 1800 says nothing about Anno 117.

Shown on what we use:

| Tag | Anno 1800 | Anno 117 |
|---|---|---|
| `FactoryBase/CycleTime` | Integer, default 30, "processing time in seconds" | Integer, default 30 |
| `FreeAreaProductivity/NeededAreaPercent` | Float, default 60, "if availabe area reaches this threshold, there is no impact on productivity anymore" | not there (it has `NeededArea`) |
| `Walking/ShortenSailsAfter` | Time, default 5000, "Sails are shortened when ship is idle for this time. 0:00:00 means "never"" | not there; `UnitFeature/Sequences/ShortenSailsWhenIdleTime`, Time |
| `FactoryUpgrade/AdditionalOutput/AdditionalOutputCycle` | Integer, at least 1, "The Nth cycle will produce the specified good. Use "1" for every cycle, "2" for every second, etc." | Integer, at least 1 |
| `ModuleOwner/ModuleLimits/<kind>/Limit` | Integer; the array: "Maximum allowed amount of building modules (set to 0 for unlimited modules)" | Integer |
| `ModuleOwner/ModuleBuildRadius` | Integer, "set to 0 if modules have to be build adjacent" | Integer |

The kinds of modules (`DataSet` `ModuleType`) by their numbers, Anno 117: Main 0, Connector 2, AdditionalModule 4, FertilizerModule 11, VillaModule 16; Anno 1800 begins with Main 0, Pavilion 1, Connector 2, Palace 3,
AdditionalModule 4.

`anno_research <game> about <tag>` shows this line first (`is:`) since 2026-12-29 (`rust/research/src/meant.rs`), each game from its own file.

## The maps as XML for Blender (F46, 2026-12-29)

The add-on for Blender (`tools/blender-addons/io_annocfg`) imports two XML files of a map: "Anno Island Files" takes `rd3d.xml` (the coarse ground and the props on it), "Anno Island Gamedata Files" takes `gamedata.xml` (every object with its place, turn, size, variation and paths). `extract::islands::islands_with_xml` writes both beside the unpacked files, `_a7m/<map>/rd3d.xml` and `gamedata.xml`; `islands` leaves them out as before. Python had them written by `FileDBReader.exe`, a program of others; the Rust program reads the file itself (`rust/files/src/extract/island_xml.rs`).

What stands in the XML: every tag and value of the file in its order. The file itself does not say what kind a value is (text, whole number, decimal). `KINDS` names those that the add-on reads, by the tag around them; the kinds follow from what the add-on does with each value, and the test holds them against every shipped map. All other values stand as their bytes in hex. The area data (`AreaManagerData/None/Data`) is a file inside of the file and is opened too (`Content`). A tag with a space in its name (`Delayed Construction`) stands with `_` and its true name as the attribute `name`.

Checked:

- All 301 maps of Anno 1800 and all 146 of Anno 117: none fails; the ground has as many heights as it says, every prop names a file of the map's list and has a place, a turn and a size, every object has a number and a place. Anno 1800: 2,181,668 props, 57,757 objects; Anno 117: 1,435,404 props, 30,238 objects. The largest XML is 125 MB, two to three times the file it is made of.
- In Blender 5.3 with the add-on, without a window: three maps of Anno 1800 (`moderate_dst_01`, `moderate_3rdparty06_01`, `colony02_3rdparty10_01`) and one of Anno 117 (`celtic_island_deco_01`), both files of each. All eight imports end with "Import completed!". 5,113 props, 7,340 objects and 691,204 heights of the ground stand in Blender where the bytes of the game's files put them, read by the old Python reader for the comparison: the largest difference is 0. A picture of `moderate_dst_01` with its models was looked at: `reports/screenshots/files/island_in_blender.png` (in the main folder).
- Ground and props fit each other: the height of the ground under a prop, H / 256 with H the number of `CoarseHeightMap/map`, and the height of the prop differ by 0.02 to 0.06 in the middle of each of five maps (67,419 props). The place of a height in the map: row * width + column, row = z / size * (width - 1) and column = x / size * (width - 1), size = GridWidth * UnitScale (metres), rounded to the nearest.
- The ground was made by a stand-in of a few lines, not by the real extension, which is not installed here. The order of its points is the one with which props and ground fit; that the real extension has the same is INFERRED.

NOT CHECKED: "the same bytes as Python writes", as the job asked. FileDBReader and its two type files (`Island_Gamedata.xml`, `Island_RD3D.xml`) were not found (looked in `tools/bin` of the project and in the installed VS Code extension for Anno mods). Whatever another program expects of a value that stands as hex here is therefore not known.

The add-on needs two things that are not the program's: the extension "A.N.T. Landscape" of Blender for the ground (it says so itself), and `assets.xml` of Anno 1800 in the folder of unpacked files for the objects. For Anno 117 it looks for the same Anno 1800 path, so the objects of an Anno 117 map come in only when that file stands there; which model belongs to an object it then cannot know. The ground and the props of Anno 117 come in as those of Anno 1800.

**A map with few props (F49, 2026-12-29).** The add-on told how far it was after each hundredth of the props and divided by that number:
with 1 to 99 props it was 0, and the import of the ground broke off with `ZeroDivisionError`. It now tells it after each prop at least
(`anno_objects.py`, `IslandFile.xml_to_blender`). CHECKED in Blender 5.3 without a window, with made-up islands of 0, 5, 99, 100 and 250 props:
before, 5 and 99 broke off with nothing imported; now all five end with every prop in its place, 100 and 250 as before.

## The mods that are installed here, and mods in the viewer (F51, 2026-12-29)

What modders make opens in the viewer: a mod lies over the game's files by path, as one more archive behind the last
(`rust/files/src/mods.rs`), off unless it is asked for. How to ask:

- `--model <game> <C:/any/where/x.cfg>`: a file on the disk. How the viewer finds what belongs to it, in this order; all but
  the first is the viewer's own help and no rule of a game:
  1. A folder around it is called `data`, and beside that lies a `modinfo.json`: the whole mod comes with it.
  2. What the files say, as a modder sends a folder without the rest of its path: a file in it names
     `data/me/graphics/inn/maps/x.psd`, the folder is called `inn`, and `maps/x_0.dds` is in it, so it is laid at
     `data/me/graphics/inn`. The path for which the most files speak counts, and of folders in each other the outer one; it is
     said in the log. Two paths with as many: it is not opened, and both are named.
  3. What lies beside it of the files that it names: in its folder, or in a folder there called as in the path (`maps`, `rdm`).
     It is called `data/mods/x.cfg` while it is open.
  4. A folder around it that is only called `data`. Last, because any folder of a disk can be called so (one was, in the first
     trial: the winery of a modder stood there without its walls). Only the file and what bears its name come from there: such
     a folder can be half a disk (3480 files came along in a trial of the window).
- A folder or a .zip in place of the .cfg: its first whole object opens (F52).
- `--mods <all, a ModID, a name or a folder>...` beside `--model`: these mods lie over the game, in the order of the game itself.
  `all` are those that the player has on; one that is named opens also when it is off.
- `Game::open_with` and `mods::wants` for the rest of the program.
- `--ask mods <game>` lists the installed ones, and why one is off. With a mod open the program says how many files the mod names, how many of
  them it brings itself, how many the game has, and by name those that are nowhere.

### A mod's lists of changes (step 3, 2026-12-29)

An .xml of a mod is never laid over the game's: it is a list of changes (`<ModOps>`), and the games make them in their own file.
The viewer does the same (`rust/files/src/patch/`), so a mod's building has its number, its name, its place in the list and in
the build menu, and its texts and changed numbers count everywhere, without a change in any other part of the program.

| File | What it does |
|---|---|
| `patch/tree.rs` | An XML text as a tree that can be changed. What nobody touched is not written anew: only the new pieces are kept |
| `patch/xpath.rs` | The paths in which a mod says what it means (XPath 1.0 for elements and texts; the rest is refused by name) |
| `patch/ops.rs` | The changes, each game by its own rules |
| `patch/order.rs` | In which order the mods come, and which is left out |
| `patch/changed.rs` | The changed files as one more archive over all others; a file is made when somebody first reads it |

What each game does, read again in its exe (addresses: "Job 153" in `ANNO1800-FILE-TYPE-ENGINE-MAP.md`, "Job 154" in
`ANNO117-07-EXECUTABLE.md`, with the marks of 2026-12-29):

- Both: `add`, `addNextSibling`, `addPrevSibling`, `remove`, `replace`, `merge`, in capitals or not; `GUID` with several numbers,
  `Template`, `Condition` with `!` and `#ModID`, `Content` with `ModOpContent`, `Skip`, `AllowNoMatch`, `Group`, `Include`.
- Anno 117 only: the short form (`Add="path"`), `Property`, `<Asset>` with `BaseAssetGUID`, `<Assets>`, options
  (`$name`), `MaxRepeat`, `ModValue`, `ModItem`.
- `@123/path` is `path` in the values of asset 123, in both. In Anno 1800 (the reader of every path, `0x140190230`, looks for the
  text `@%d` at `0x140190771` and puts `//Values[Standard/GUID='123']` before the rest) only where the change has no `GUID` of its
  own, and the number has to stand as one writes it: `@0123` is none.
- `ModItem` needs `Merge`: with only `Append` or `Prepend`, as some guides show it, Anno 117 refuses it ("ModItem needs attribute
  'Merge'", `0x14074dab3`), and the viewer says the same.
- A mod that says that it stands in for another (`DeprecateIds`; `Dependencies/Deprecate` in Anno 117) takes that one away whole:
  before the games put the mods in order they leave out each whose `ModID` stands in such a list (`0x140172900` of 1800,
  `0x14072a2a0` of 117). The viewer says which was left out, and for which.
- Without a `ModID` a mod of Anno 1800 has the name of its folder for it (`0x1400b7cfb`: where the text is empty the name of the
  folder is copied there) and takes its place among the others. Anno 117 does not load such a mod; here it comes on top.
- The order: Anno 1800 goes by the names of the folders, Anno 117 by the titles (`[Category] Name`, both in English, which
  `0x14044d303` writes over the name of the folder; only a mod without a name keeps that). First come those that want others
  before them, each behind what it wants, then all others (`0x1401714bc` of 1800 and `0x14072940c` of 117 leave out in a first
  round what wants nothing). Those with `*` in what they load after come behind all of these, by `ModID`, in the same two rounds.
  The games write in their `mod-loader.log` what they load: our order is the same for all 37 mods of 1800 and all 4 of 117. Of two with the same `ModID` the lower version is left out. A folder that begins with `-` or `.` is
  switched off (`0x1400a57fa` of 1800, `0x140405d09` of 117). That is so for `mods/.ubi` too, the four small mods that come with
  Anno 117: the game looks there on its own, but does not take them by default (`0x1404053a2`). They open by their folder.
  So `--mods` no longer lays mods in the order in which they are named; only loose files, and in Anno 117 what has no `ModID`, still
  come on top in that order.

Proof: all mods installed here. Anno 1800, 37 mods: 14 files, 938 changes in `assets.xml` (751 more wait for a mod or an asset that is
not there), 58 in the English texts; Anno 117, the 4 mods that are on: 169 in `assets.xml`, 46 in each of 12 languages. Not one failed. The mod with
floors for the quay of Anno 117 puts its category and its 37 quays into the build menu, all with names. A made-up building with
its own number, name and .cfg is found by that name in both games. The largest file takes 5 to 8 seconds the first time with
all 37 mods, 0.8 in Anno 117; without mods nothing is done.

NOT DONE, and told where it shows:

- `export.bin.xml` of Anno 1800 (11 mods): the tooltips lie in a file that is no text. Told as NOT DONE when the mods are open.
- Anno 1800: mods that were switched off in the menu of the game, and those that mod.io brings into its own folder. The game keeps
  that choice in an object in memory (`[0x14640f1e8]+0x138`); in which file it lies is UNKNOWN, so nothing is guessed.
- ~~`ModDependencies` that are missing are not told~~ (told since 2026-12-31, both games: `mods::lacking`; "MISSING: A needs the mod B"). Not loaded by itself.
- `$auto` in the lists of an `.fc`: the text is in neither exe, so it belongs to the loader of the community and not to the games. Left out.
- Mods in a `.zip` that lie among the installed ones: not found by themselves; a .zip opens when it is named (F52).
- NOT THE SAME: a mod's change is made in the file as it lies when all mods are there; the game makes it in the file as the
  mods before it left it. It differs only where a later mod brings the same .cfg whole. No two mods here do that.
- INFERRED, Anno 117: where a mod brings a .cfg under `data/`, that one is shown and not the game's copy under `shared/`
  (`Game::loaded_cfg`). No mod here brings such a file.
- Lua scripts, pictures for the menus and the native libraries that one mod has are not used.

### Files that the game names itself (2026-12-30)

FIXED: a mod's report said "0 nowhere" while the log said NOT FOUND for `<name>_decal_detail01.prp`. Anno 1800 makes this name itself for a
flat decal with `HasDetails` (the grass that grows on it; the text at `0x141dff1c2`, `Shaders::detail`), so it stands in no file. Now it
counts among the files that the mod names (`Shaders::details_of`). In the game's own files 1,097 of 1,122 such names are there. Anno 117
has none. Also FIXED: a .cfg that is no XML is called damaged, and no longer empty.

### The player's own lists: what is on, options, links (2026-12-29)

`rust/files/src/mods_on.rs` reads them as the game does, and never writes. The names of the files and of their lines are read in the
exe of the game; where one is not found, that is told and nothing of the list is used. In both games the outermost mod
decides for those in it, and mods are looked for beside `maindata` and in the player's documents (`<the game>/mods`).

- Anno 1800, `0x1400b7400` (asks whether a mod is on): off is what the list `disabledIds` in the `activations.json` of the same folder
  names (`0x1400aae40` reads it; found again by these two texts).
- Anno 117, `0x14044cb50` (the same question): `profile.txt` in the documents' `mods` has a line `ActiveProfile <name>`
  (`0x14040c5c0`), and `profiles/<name>.txt` has a mod on each line (`0x14040a990`); found again by the texts `ActiveProfile ` and
  `EnableNewMods`. The rule:
  - `#` before a mod: off. `##`: a remark. What follows a `#` behind a name is left out, with the character before it.
  - A mod that is not listed is on, unless `EnableNewMods` has a `#` before it. Those that come with the game (`mods/.ubi`,
    `0x14046573b`) are on only when they are listed so.
  - Without `profile.txt`, or without the list that it names, all are on (`0x14040c4c0`, `0x14040c540`); without a name in it none is
    (`0x14040c470`).
- Anno 117, options, `0x14040d410`: first each mod itself, by its ModID, is `true`; over it lies what the mods say
  (`Options/<name>/default`, called `<ModID>.<name>`), and over that what the player set in `active-options.jsonc`, or in
  `active-options.json` when that is not there: an object for each ModID with its names and values. Lists of changes ask for them
  with `$` (`patch/ops.rs`).
- Anno 1800, links, `0x1400a3ac0`: a file `x.dds.lnk` in a mod is a text with the name of another file. Who asks for `x.dds` gets that
  one, as the game with all its mods has it (`0x1400aa027` in `0x1400a9dc0` asks for it anew, so a link can lead to a link). Not
  used: whether a file of a stranger may stand for another one is the user's to say. Such a file is told as NOT DONE
  (`mods::links`); found again by the text `.lnk`. No mod here has one.

### A mod reads nothing outside its own folder (F54, 2026-12-29)

FIXED: an `<Include File="...">` with enough `..`, or with a whole path, read a list anywhere on the disk; a .cfg opened alone took in
files from outside its folder; a link in a mod's folder was followed; `\\server\x` would have called that computer. Mods come from
strangers, so all paths of a mod go through one gate, `rust/files/src/inside.rs`. This is our own rule, not one of the games.

- Refused by the text, before the disk is asked: `..` that leads out of the mod's folder, a drive or any `:`, a slash or backslash at
  the beginning (`//server`, `\\?\`, `\\.\`), names of devices (`NUL`, `COM1`), names of dots and spaces. One `/` before the `File` of an
  `<Include>` is the folder of the mod, as in the games.
- Refused by the disk: a link (symbolic link or junction) that leads out. Links are followed by hand, step by step, and nothing
  that one names outside is asked for. A link to a folder in the mod itself is not followed either: it could be the one around it.
- Each is told as `refused: reaches outside the mod: <what it named>: <why>`, and the rest of the mod still opens.
- What a .cfg names in a mod's folder is only looked up among the names of the game and its mods, never on the disk. A drive in such a
  path is common in the studio's own files (`D:/.../data/x.psd`) and counts from its `data`.
- A .cfg opened alone sees its own folder and what is below it, and only what it names. It took the whole folder that its names
  spoke for, or any folder called `data` around it (3,765 files in one trial). When it needs files beside its folder, open
  the folder around it.
- In the player's own `mods` folder a link is the player's doing and is followed; one inside such a mod is not.
- NOT covered: hard links, which Windows does not tell from the file itself. A .zip cannot bring one here, as nothing is unpacked.

### A mod in a .zip, and what a modder wants to know before publishing (F52, 2026-12-29)

`rust/files/src/disk.rs`: a path may lead through a .zip, which is then a folder like any other for all that reads mods. Nothing is
unpacked to the disk; a file is unpacked in memory when it is read, and its sum is checked. Not taken, and told by name: names that
lead out of it (`..`, a drive, a slash at the beginning), programs (`.exe`, `.dll`, `.bat`, ...: our own list), files with a
password or packed in another way than the usual two. Before the January 2 change the reader refused ZIP64.

**ZIP64 in the browser, confirmed 2027-01-02.** Main (Codex desktop, GPT-6.3 Astra,
Extra High), with Files and Checks (Codex desktop, Astra, Extra High). The old
description tied ZIP64 to 4 GB. A large entry count also triggers it. Azure's
All-in-One Decorations v1.1.0 for Anno 117 is 566,057,397 bytes. Both classic
entry counts are 65,535. The ZIP64 record gives 120,914 entries, a directory
length of 24,731,062 and a start at byte 541,326,237. The archive contains
1,562 directory records and 119,352 files. None needs a ZIP64 member field.

1. `rust/files/src/disk/directory.rs` follows the locator before the classic end
   record. It checks that the records agree, the archive occupies one volume
   and the directory ends at the expected offset. Exactly 65,535 entries can
   also be a valid classic ZIP if the directory accounts for all of them.
2. The browser streams directory entries. The ZIP64 extra field supplies just
   the overflowing member fields in order, from unpacked length through stored
   length, local header offset and disk number. See
   [PKWARE APPNOTE §§4.3 and 4.5.3](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT).
3. `disk.rs` indexes names and reads each requested file in memory. The viewer
   budgets 512 MiB for estimated index costs and limits each stored or decoded
   member to 1 GiB. It checks the file range and CRC before returning bytes.
   These limits belong to the browser. No new crate or game installation is needed
   to parse a ZIP directory.

Files and Checks ran the opt-in `disk::tests::zip64_mod` with `ANNO_ZIP` pointing
at the original download. It found one mod and 42,291 CFGs with zero refused
entries. Checks independently verified the CRCs of all 119,352 files
(1,282,261,064 bytes unpacked). Main confirmed the counts and directory data
separately. The archive declares `consolidated-menus` as required. An absent
dependency is a separate issue from reading the ZIP. Checks ran the viewer's
`--ask mod` on the original ZIP with Anno 117. The report identified 119,328
files under `data` and 22 XML change lists. It reported 664 unresolved references
and the missing required mod. These results describe this setup only.

**Checking ZIP references in a mod preview.** Files (Codex desktop, Astra
Extra High), Checks and Main (Codex desktop, GPT-6 family, effort unknown,
user label Astra Extra High), 2027-01-02. In `54c37591` the browser opens
the ZIP once per mod for the reference scan. It still resolves each name
against the active files first. An override from another folder, archive
or patch takes precedence. The scan builds the extra CFG tree for decal
details only when the file can contain a `HasDetails` tag.

Files compared the full results with the previous reader, including the
sorted list of 638 unresolved paths in Azure 1.1.0 for Anno 117. The two
readers agreed on 10,816 mod paths and 14,609 game paths. Files also
tested a folder overriding a ZIP in both games. Checks reviewed the
tests and results. The older count of 664 above comes from an earlier
run. The comparison here holds the input and game constant. It does
not establish why the historical count differs or whether each missing
path is required. Replacing the archive during a scan remains untested.

Main opened the same ZIP from the Anno 1800 window in both development
builds. The browser selected Anno 117 in both runs. With a second rendering
job active, the background reference check took 8.573 seconds before and
3.798 seconds after. The window requested the first model earlier in both
runs, at 11.074 and 10.833 seconds respectively. These timings describe one
pair of runs. They do not measure when the first frame appeared.

The command-line check waits for the report before sending the model
to the renderer. In two isolated runs on the same ZIP, the scan took
7.054 seconds before and 2.881 seconds after. Total time to handoff fell
from 14.809 to 9.979 seconds. Other stages also varied. The final frames
matched in all 9,216,000 pixels at 3840 × 2400. Both logs recorded 18
driver messages and no OpenGL error. No island was loaded.

The **Mod only** list had 25,219 assets and 90,411 files in each run.
Searching for `tavern_01.cfg` gave six assets and thirteen files. Switching
to **Game and mod** gave eleven assets and twenty files. Returning to
**Mod only** restored the six and thirteen. The archive entry count,
visible rows and unique references measure different things.

**Empty crowd files in Azure's Anno 117 ZIP.** Main (Codex desktop, GPT-6.3
Astra, Extra High), Files and Checks (Codex desktop, Astra, Extra High),
2027-01-02. Files and Checks independently counted 30,949 BFG files.
Of these, 24,637 have zero bytes and a matching CFG. Main opened the first
preview's `u1231/aligned/civilian_building_03_44a6.bfg` directly. The ZIP
stream ended immediately. The paired CFG has 1,485 bytes.

The original message said the BFG could not be read. The archive returned
bytes successfully. The crowd reader in `rust/files/src/audience.rs` calls
`filedb.rs`, which needs at least eight bytes to locate its tables.
In `parts.rs`, converting the archive result with `.ok()` also hid actual
read errors. The browser now
reports the companion's path and distinguishes an empty file, a read failure
and a rejected FileDB. An absent optional companion stays silent. The model
preview continues in each case. The author's reason for including empty files
and the game's handling of them remain unknown.

The browser's external preview and each game's installed-mod scan are separate.
Files and Checks confirmed the ordinary
[Anno 117 scan](../../anno117/engine/runtime/ANNO117-07-EXECUTABLE.md#a-folders-searched-order-zip-game-folder-modinfo)
skips loose ZIPs before the manifest reader. The
[Anno 1800 scan](../../anno1800/engine/resources/ANNO1800-FILE-TYPE-ENGINE-MAP.md#a-folders-searched-order-zip)
passes local ZIP candidates to its archive opener. Main reviewed their notes
and the viewer source. Checks independently read both executables. No live
game installation was attempted.

**End-to-end preview, Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-02.**
The isolated viewer from `841c4eb0` loaded the unmodified ZIP with the Anno 117
installation using `--model` and `--check`. It produced a 3840 × 2400 frame of
Civilian Building 03 in about 72 seconds. The saved PNG matched the original
frame in all 9,216,000 pixels. This checks the image conversion only. The
driver reported 18 messages and no GL error. The CFG has a zero-byte BFG in
the ZIP. The viewer reported that file as unreadable, skipped a binary infotip
patch and found 193 unresolved menu operations in `menu_fill.include.xml`.
The object rendered with those warnings. We did not check every decoration.

**Installed collections, Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-02.**
Files and Checks tested an unpacked parent containing an archive against both
game installations. `mods_on::every` excludes loose ZIPs for Anno 117. The
`Game::shared` cache keeps the source of each request so reloading an installed
parent cannot silently turn it into an explicit preview. The child was absent
from the Anno 117 installed overlay, present in the Anno 1800 installed overlay
and present when previewed explicitly in both. See `55f80011` and `23d7d499`.

`--ask mod <1800 or 117> <folder or .zip>` (`rust/files/src/mod_check.rs`, `checked`) tells of a mod, each with its number and by name:
its modinfo.json; files that it names and does not have, and by which file; paths that this game does not have, and how far it has
them; pictures of the artist (`.psd`, `.png`, ...) without the `_0.dds` that the games read; models without a mesh or a material;
files that nothing names (the coarser levels of a mesh, `_lod1` to `_lod4`, go with the finest); its whole objects; what was not taken. It says what the files say, and is no rule of a game. That a
model without mesh or material is a fault: of the games' own files 86 models of 7,927 .cfg files (Anno 1800) and 463 of 19,444 (Anno
117) are like that. Pictures of the menus are looked for as Anno 117 does it, which has them in another folder than the lists say.

### Whether the style report can be trusted, and how fast it is (F55, F56, 2026-12-30)

The report judged the games' own buildings as if a mod had brought them (`the_games_own_are_judged` in `rust/export/tests/style.rs`). This part
is newer than the pieces 1 to 3 that follow; where they differ, this one is right.

**Corrected on the same day:** the first version of this table spoke of three lots of 20 buildings for each game, the second and third as a check.
WRONG: they were the same kinds, 14 buildings were in all three and only 85 of the 119 were different ones. The limits were set again by
those 85, stricter, and tried on two lots of 40 that share no building with them or with each other. Only the rule for the packing of
corners was made after lot 2 was seen; lot 3 was seen once, at the end.

**Replaced on 2026-12-30 by the "Second mend" in this section: the table and the limits of this part are the state of e2897ae.**

| | set by | lot 2 (40) | lot 3 (40) |
|---|---|---|---|
| Anno 1800, remarks (before: 63 on 20 buildings) | 18 on 46 | 15 | 12 |
| Anno 117, remarks (before: 160 on 20 buildings) | 36 on 39 | 20 | 30 |

What still speaks in the 80 new buildings of each game, by how many of them: Anno 117 the pixels on a tile (7), the shine (5), the strength of the
normals (5), triangles (4), brightness, colours, detail levels (4 each), memory (3), all others at most 2; Anno 1800 the reach beyond the ground (5), contrast (3),
smaller sizes of a picture, shine, brightness, colours, draws (2 each). A building of Anno 117 has about 20 materials, each asked for six things.

What was changed (each number is our own choice):
- **Metal** is only told. A lamp or a glass is of metal, and its hue does not say so: it stood out in 10 of 20 buildings of Anno 117.
- **Other numbers of a picture** stand out only when they lie outside of the 40 kin by more than half of the way from their middle to that
  end; the **strength of the normals** when it is 2.5 times more or less than the end (it is a slope: how many times counts).
- **Form** stands out from 1.5 times beyond what is usual. Fewer draws, less memory, no overhang and a low height do no harm and are only told
  (fields and pits are low). With 40 of its kind it is compared with those, else with all.
- **Pixels on a tile**: from twice too few (one size of the picture), or four times too many. Below 8 a picture gives only its colour, and is not blamed.
- **How the corners of a mesh are packed** stands out only when no building has it so: the games have rare ways, and they do no harm.
- **Files**: a rule by which more than 10 of 100 of the game's own stand out is no longer called a weak sign; it blames nobody.

**Second mend (2026-12-30): what one hardly sees is told and not blamed.**
Both versions on the same buildings, 80 of each game; the lots 6 and 7 were seen by nobody before the last change:

| | lots 4 and 5: remarks (buildings with one) | lots 6 and 7, unseen |
|---|---|---|
| Anno 117, before | 80 (38 of 80) | 51 (30 of 80) |
| Anno 117, now | 16 (12) | 15 (8) |
| Anno 1800, before | 42 (27) | 43 (27) |
| Anno 1800, now | 9 (9) | 18 (13) |

Why buildings of the game stood out, and what was done (each number is our own choice):
- **Scraps**: a rope, the bark of a bush, a glass on a table counted as much as a wall. `Shape::shares` has the part of the whole surface that each picture
  covers: `area of all triangles with it / area of all`. Below 2 of 100 (`SEEN`) it is told and not blamed. A picture that no mesh has as the object
  stands (a decal, another state) is judged as before.
- **Pixels on a tile** were compared with all pictures of all kinds: monuments, sand and ground are coarse. Now with the pictures that cover 2 of 100 and more, on
  buildings of the same kind, or, when these are fewer than 40, of the same folder of the game (`buildings/production`, `public` and so on). There the usual is narrower
  (from 421 instead of 352 for the winery), so 1.5 times too few is enough, not 2.
- **Shine and normals** stood out on scraps and on pictures of the library. The rest is outside by more than three quarters of the way (0.5 before); normals as before.
- **Pictures that lie ready for all buildings** (ropes, trees, roofs) are not judged as a building's own: of a mod, too, only its own pictures are. This
  changes the test only, not the report on a mod.
- **Form** from 2.5 times beyond what is usual (1.5 before), and a reach of less than one tile does no harm.
- No fault any more: several detail levels where the game has one; one material of ten or more without a picture; a sequence that a kind of fewer than 20 plays.

The large winery of a modder: found are the flat normal maps of its stone (1.2, usual from 7.2) and its wall (1.9, from 5.6), the strong colour of its ground, and again
its blurred wall (252 pixels, usual 421 to 2,375, the middle 709), which the version before had lost. NOT found, before and now: its dark grapes. They have a brightness of
21, and their 40 kin go down to 18; they cover 0.3 of 100 of its surface.

**Each remark says how many of the game's own get it, too (2026-12-30):** "(2 of 287 of the game's own get this too.)". For form and sharpness each of the compared ones is held against all others by
the same limits (`Among::alike`); for people the .fc files of the 120 nearest are read, only when there is such a remark. That showed "nothing of it glows at night" being said where 13 of 28 had no
light: the rule that more than 10 of 100 of the game's own make a remark weak now holds for light and for sequences, too. With it Anno 1800 has 15 remarks on the lots 6 and 7 instead of 18.

**Pictures that cover little are not judged strictly:** below 2 of 100 of the surface brightness, colour and sharpness are only told, so a dark picture on grapes or a sign passes.

What still speaks is partly true: Anno 1800 ships pictures without smaller sizes and meshes with one level, both games send people to places that are not there.

**Speed.** The winery took 63 s in the test (up to three minutes beside other work). The nearest buildings are looked for in one reading of the game for all
objects (`neighbours::Town`), and what was measured of the game is kept in `style-1800.list` and `style-117.list` in the folder of the caches
(`style_kept.rs`; 6 to 31 MB; "Clear cache" takes them). The first report takes 18 to 21 s, the next ones 3.4 s (winery) and 11 s
(Community Bugfixes, 14 objects), with the same text. The file counts only for the same program and the same archives (name, size,
time) and with its check sum; else all is measured anew. Which program that is, is asked at the first line of `main`, and the archives right
after the game is opened: an update can put another file at the place of a program that still runs, and its measurements would pass for
those of the new one. When the archives were changed before the end, nothing is kept. The game is measured without any mod, so a mod that replaces a file of the
game is no longer compared with itself.

### The style report on real building mods of Anno 1800 (F59, 2026-12-30)

Tried on the Community Bugfixes, the one installed mod with buildings: a mezcal bar, three department stores, an orchard, a fan factory
and eight units. What was wrong in the report, and is FIXED:

- A mod that replaces a building was compared with everything but the original, as "never one of a mod" left it out: the fan factory got the
  Hacienda Farm as its nearest, the drug store the Scooter Factory and 0 of its kind. The buildings now come from the game without mods
  (`Town::new`, *bare*): the nearest are the Fan Factory, the Drug Store (18 of its kind) and the Orchard: Cinnamon. One that a mod
  replaces at the same path has its original as the nearest ("the one that it replaces").
- "WILL NOT WORK: nothing" stood under a building whose files are missing, as they were only told for the whole mod. Now each object names
  what its own .cfg files lack: the drug store its flagpole, the fan factory and the orchard the grass on their ground.
- The missing grass (`_decal_detail01.prp`) says why nobody finds that name, and what to do.
- A number beyond the usual range stood under FITS with no word. It says now that this is no fault.

What it finds in the mod: the mezcal bar takes 6.8 draws for each tile of ground, where 108 of 109 of its kind have less (usual up to 3.7).
With changed lists the catalogue is read twice, so the report on this mod took 16 s with the kept file and 44 s without, beside other work.

### The game's buildings nearest to one of a modder (F53, piece 1, 2026-12-29)

`rust/files/src/neighbours.rs`, called by `Shelf::neighbours(cfg, many)`: the viewer's own, and no rule of a game. Compared are the
buildings of the game's list that take ground (`BuildBlocker`), never those of a mod.

- Near = shared x ground. Shared: the sum of `ln(N / n)` over the files that both name, through the same sum over all that either
  names; N is the number of buildings, n how many of them name the file, so what all share counts nothing. Ground: the smaller
  number of tiles through the larger.
- Only the same kind (the group in the game's list) and region are given. An object that is in no list of the game, as a loose folder
  of a modder, gets the kind and the region for which the 12 nearest vote, each as strongly as it is near, and the answer says
  that the kind is guessed. It can be wrong: the winery comes out as "Infrastructure Building", since it borrows the props of the
  trading posts and warehouses.
- Tried on seven objects: the granary gives the granaries of Egypt, a pagoda the Dragon Garden, the temple the marvels. 2 to 8 seconds.

**Changed on 2026-12-30** (the winery stood between four trading posts on quays; where this differs, it is right):
- What stands on land is compared only with what stands on land, and what has a `QuayArea`, an `InvisibleQuayArea` or a `WaterBlocker`
  in its .ifo only with such. An object without a ground is asked neither.
- The words in the names of the file and of its folder count like files do (`ln(N / n)`, shared through all of both), and are added to the
  nearness. The kind is voted for by the square of the nearness, so that the one building that is the same outvotes eight that only
  are of the same trade.
- An object of the game's list is twice as near to a building that lays one of its modules or fields. A loose .cfg says nothing of fields.
- One of each folder is given, as looks of one building stood side by side; `Near.is_guess` says that the kind is guessed.
- The winery now has the Vintner as its nearest (157 files in common), then Brewery, Malthouse and Potter.

**The kit of a region** (`neighbours::Kit`, `Shelf::kit`): `of(region)` gives the files that at least two buildings of the region name, themselves
or through others, the most used first; `users(file)` the buildings that name a file. Read once: 1,900 buildings of Anno 1800 in
1.2 s, 675 of Anno 117 in 1.2 s. Nothing of an open mod is in it, and units, which take no ground, are not counted.

### An older mod of Anno 117 that still writes `Building/TerrainType` (2027-01-01)

It says nothing to today's game, and the viewer leaves it out as well: such a building stands where its template or the defaults let it
(`TerrainType2`, by default `NormalLand`). The program has no text `TerrainType` any more (`anno_research 117 tag TerrainType`: "string not in the
exe"); the settings of version 2.0 still had it (35 assets set it), with other words (`Terrain`, `Water_Including_Coast`), and today 69 assets set
`TerrainType2`, which takes a list (`Coast;NormalLand`). Our reader: `files/src/footprints.rs`, a tag of its own for each game. Of the mods of
Anno 117 looked at two write the tag, both the new one. NOT done: no warning that a mod writes the old one.
files (Opus 5.6, Medium), 2027-01-01.

### What of a mod stands out beside the game's own buildings (F53, piece 2, 2026-12-29)

`rust/files/src/style.rs` measures, `rust/files/src/style_report.rs` puts it into words, `modded::style` is for the window and
`--ask style`. All of this is the viewer's own, and no rule of a game. The game's values are read from the open game each time.

- **Compared with** the 120 nearest buildings of the same region (`neighbours::among`); states and light at night with those of the
  same kind. People, vehicles and props take no ground (no `BuildBlocker` in an .ifo): states and light are not asked of them.
- **Judged** are the mod's own files only. The game's pieces that it borrows are as they are; both numbers are told.
- **Measured** of the files, for each shader of its own: whether a material names a picture for colour, normals and metal; the format of
  each of these pictures; whether the smaller sizes are all there; what a vertex of a mesh has; whether a mesh has simpler ones for
  afar. A picture or a mesh counts once, however many materials use it. Since 2026-12-31 also format and sizes of the pictures of props,
  which stand in a .prp and in no .cfg one by one.
- **The rule**: a value has the share `count / all` in the mod. With `as_much` of `of` buildings having at least the same share of it, it
  stands out when `as_much x 100 <= of x 5`; it is said that none has it when no building has it at all. Fewer than 10 buildings
  with the trait say nothing. The 5 and the 10 are ours. The same rule is tried on each of the game's buildings against the rest, and the line
  tells how many of them stand out, too; more than 10 of 100 is called a weak sign.
- **States**: a SEQUENCE that 9 of 10 buildings of the kind have and the mod lacks. **Light**: more than half of its kind have a
  material with `NIGHT_GLOW_ENABLED`, and nothing of the mod does.
- **WILL NOT WORK** has only what cannot be found: files named and nowhere, pictures without their .dds, models without mesh or
  material, a ShaderID that the game does not know.
- The winery of a modder (Anno 117, 45 of 75 .cfg its own): nothing of its form stands out; seven files are nowhere. Its 32 meshes have
  one level each, which 15 of 120 buildings of the game have as well: seldom, and no fault. The Community Bugfixes for Anno
  1800: three flags whose mesh is nowhere, and three pictures that are there as .png only.
- **Places of people** (`people/unmet.rs`): a loop whose people start at a dummy or group that the .fc does not have, a walk (`ElementType` 0) to a
  `TargetDummy` that is not there, and a way (4) without its `SplineName`. People counted by a group without places
  (`MultiplyActorByDummyCount`) are nobody and are left out: the studio left many such behind. How many files of the games
  themselves are told: 9 of 2,017 in Anno 1800, 11 of 1,292 in Anno 117. So it is a sharp sign, and stands under STANDS OUT.

**Pictures of colours (`style_looks.rs`, F53, piece 3).** Each picture of the mod, also of a decal and of a prop in a .prp, beside those of the 120 buildings that the
same shader draws, all looked at with at most 128 pixels a side. A stored colour becomes CIE L\*a\*b\* (sRGB, white D65).

- Numbers: brightness = mean of L\*; contrast = standard deviation of L\*; strength of colour = mean of `sqrt(a*^2 + b*^2)`.
- Kin: the 40 pictures with the least sum of squared differences in (1) the shares of eight hues and of grey, and (2) the shares of
  the variance of L\* that vanish with each of five halvings of the picture (how fine the pattern is). The three numbers are not
  part of it, else a bright wall would only be compared with bright ones.
- Shine, metal and the strength of the normals are compared with the same 40. Read in the shader source that each game ships, both alike
  (2026-12-29): `model_common.fxh` takes the normal from red and green of the normal map as `2 v - 1` (blue is the glow) and adds up
  its alpha as the gloss, `Gloss = alpha x cGlossinessFactor`; `functions_pbr.fxh` takes the metal from the red of the metal map,
  its alpha is the shade of corners. Measured: shine = mean alpha x factor, at most 1; metal = mean red; strength = mean of
  `sqrt(x^2 + y^2)`; each x 100.
- A picture that cannot be read, or whose shader fewer than 41 of the game's pictures use, is named as NOT COMPARED.
- The stone and the wall of the winery: their normal maps are nearly flat, 1.2 and 1.9, where their 40 have from 3.5 on, the middle 18.
- Stands out: a number outside of all 40. Of the game's own 793 pictures 41 do so in brightness, 5 of 100.
- "The nearest of the game" is the one with the least difference in all of it. It can show something else: for the grapes of the winery
  it names a cloth, for its wine leaves the leaves of the game's own vines, for its ground the ground of a timber yard.

**Form (`style_shape.rs`, F53, piece 3).** The whole object as it stands (`parts::whole`, no people), with the game's pieces on it.

- For each tile of ground: triangles, and draws (groups of the meshes). Megabytes: the sizes of the files of all its pictures. Height: the highest
  corner. Reach: the farthest corner beyond the rectangle around its tiles.
- Slope of the roofs: the middle, by area, of the angles of all faces that look up, are between 10 and 70 degrees steep and lie above
  a quarter of the height.
- Pixels on a tile of surface, for each picture: `sqrt(width x height x area in the picture / area in tiles)`, summed over all triangles with
  it. Materials with
  `cEnableWorldSpaceTiling` are left out: their picture is not laid by the mesh.
- Usual is what 90 of 100 of the buildings have (the pictures: of all their pictures). So up to 10 of 100 of the game's own stand out
  in each number, by the way it is made.
- The winery: its wall has 252 pixels on a tile, its juice 266 and its jars 214, where the middle of the game is 698: blurred. Triangles, height
  and slopes are usual. Anno 1800: the slope of one factory (22 degrees, usual 23 to 50) and a cinnamon tree that is sharper than usual.
- **Since 2026-12-31, also for each tile of ground:** people, by its own .fc when it shows what it shows first; particles, by the .rdp of
  the effects that run then (one .rdp that cannot be read: not compared); sounds of all sequences of its own files, each sound once. Not
  counted: the sounds that only its asset names (`FeedbackSounds`), and those of its people. Few particles or sounds do no harm and are not
  advised against.
- 60 to 140 seconds for the 14 objects of one mod, 35 to 80 for the four wineries, by what else runs, each building of the game being read once.

### The first folder of a modder: a large winery for Anno 117

A loose folder `large_winery` without a `modinfo.json`, opened by its `food_wine.cfg` and its three variants (`_albion`, `_dark`,
`_egypt`). SEEN on 2026-12-29 in 4K, all four whole, with their walls, roofs, vines, people, water and smoke:
`reports/screenshots/files/mod_winery_four_variants.png`.

- Laid at `data/<modder>/graphics/aqueductindustry/large_winery`: 48 of the files that `food_wine.cfg` names there are in the folder
  (47 for `_egypt`).
- Of what its files name, 109 lie in the folder, 139 in the game, 7 nowhere.
- Six of the 7 lie in a folder beside it that was not sent, `large_shared/props`: `aq_std_wheel`, `aq_std_tailcap`, `aq_std_falls`,
  `aq_conn_win_l`, `aq_conn_win_r`, `fire_basket_04_daynight_nosmoke`. So the water wheel is missing. The seventh is a path that
  Anno 117 does not have: `data/graphics/props/terrain_props/vegetation/grass/decal_grass_single_01.cfg`.

Installed mods SEEN the same day: Anno 1800's cinnamon farm with a mod's tree, the shop signs of the department store, the bar with and without its mended flag;
Anno 117's quay with a mod's mosaic.

### What the files say (survey, 2026-12-29)

Read only, nothing was changed. All files of the folder `mods` beside `maindata` were read and compared with the lists of all
archives of the game. "Lists of changes" are .xml files with `<ModOps>` in them: all 219 .xml files of both games' mods are such
lists, none replaces a file whole. The other six columns count without them.

- PROVEN (files): a mod is a folder with a `modinfo.json` (four that come with Anno 117: `modinfo.jsonc`, with remarks in it, which
  plain JSON does not allow) and a `data` folder, which has the paths of the game. No mod here is a zip.
- PROVEN (files): mods lie in mods. The `Community_Patch` holds 35 others, two of them one level deeper; so a mod is found by its
  `modinfo.json` and not by its place directly below `mods`.
- Anno 117 has its own four examples in `mods/.ubi`. `how-to.txt`, which lies in the same folder, says that they are off unless
  the player takes a `#` away in `active-profile.txt` in the documents, that other mods are on when they are placed, and that
  mods can lie in the documents too. The file is called `profile.txt` today; the viewer reads it ("The player's own lists").
- Fields of `modinfo.json`, Anno 1800 (of 37): ModID, Version, ModName, Category 37; Description 36; CreatorName 35;
  IncompatibleIds, ModDependencies, CreatorContact 34; DLCDependencies 32; KnownIssues 26; LoadAfterIds 25; DeprecateIds,
  ModioResourceId 15; Image 13; changelog 8; GuidRanges 1. `LoadAfterIds` can hold a `*`.
- The same, Anno 117 (of 8): Anno (always 8), ModID, Version, Difficulty, Category, ModName, Description 8; GameSetup 7; Scripts 3;
  Dependencies 2 (with Require, Optional, LoadAfter, Deprecate, Incompatible); Author, Options, Development and four fields of
  the older form 1. The `modinfo.json` in the top folder of the game says `"Anno": 7` and no more than a name.
- What a ModOp looks like. Anno 1800, 1,415 of them: `Type` always, beside it `GUID`, `Path`, `Content`, `Condition`, `Template`,
  `AllowNoMatch`. Anno 117, 686: 557 in a shorter form that has the kind as the attribute (`Add="..."`, `Merge="..."`, with `GUID` or
  `Property`), the others as Anno 1800. Beside them `Group` (with or without `Condition`) and, in Anno 1800, `Include File`.
  The kinds are written with large and small letters (`AddNextSibling`, `addNextSibling`); counted here as one.
- What they change: Anno 1800: texts 121 files, assets.xml 26, included files 29, `infotips/export.bin.xml` 11, templates.xml 2,
  properties.xml 1. Anno 117: texts 24, assets.xml 5.
- Mods with models: Anno 1800 five (`Taludas_FixedBarFlag`, `Taludas_CampherCinnamonTrees` with meshes and pictures of its own,
  `Taludas_FixedFanFactory`, `Taludas_DLCTextureFixes`, `Taludas_DrugstoreFurnitureStoreIcons`), Anno 117 one
  (`roman-quay-ground-patterns`: 333 .cfg that use the game's pictures).

Anno 1800, 37 mods:

| ModID, version | Files of its own | Over a file of the game | New | Lists of changes | ModOps by kind | What it says of other mods |
|---|---|---|---|---|---|---|
| `Community_Patch` 1.0263 | 1 lua | 0 | 1 | 3 | add 123, merge 35, remove 20, replace 12, addnextsibling 5 | LoadAfterIds \*, 1_TextBugfixes, CycleShipSkins; DeprecateIds Community_Patch_small, Community_Patch_big |
| `1_TextBugfixes` 1.012 | - | 0 | 0 | 11 | replace 175, add 55 | - |
| `Taludas_FixedBarFlag` 1.0.0 | 3 dds, 2 cfg, 2 ifo, 1 fc | 6 | 2 | 0 | - | - |
| `Taludas_CampherCinnamonTrees` 1.21 | 5 rdm, 3 dds, 2 ifo, 2 prp, 1 png, 1 cfg, 1 fc | 1 | 14 | 12 | add 12, replace 6, remove 4, addnextsibling 3 | - |
| `Taludas_ConsumerPriorityforMultifactories` 1.0.0 | - | 0 | 0 | 1 | add 1 | - |
| `Taludas_DepartmentStoreIconSwap` 1.0.0 | - | 0 | 0 | 1 | replace 2 | - |
| `Taludas_FixedFanFactory` 1.0.0 | 1 cfg, 1 fc, 1 ifo | 0 | 3 | 1 | replace 1 | - |
| `Taludas_FixedFertiliserSiloUnlock` 1.0.1 | - | 0 | 0 | 1 | merge 1, add 1 | - |
| `Taludas_HaciendaArtistaNeedRepositioning` 1.0.1 | - | 0 | 0 | 1 | addprevsibling 2, merge 2, remove 2 | LoadAfterIds \* |
| `ToolTip_OtherResidences` 1 | - | 0 | 0 | 12 | add 11, replace 2 | - |
| `Taludas_DLCTextureFixes` 1.0.0 | 8 bfg, 8 cfg, 8 ifo | 24 | 0 | 0 | - | - |
| `Taludas_TransporterRange` 1.0.1 | - | 0 | 0 | 1 | merge 1 | - |
| `Taludas_UnhideArtistaOilChain` 1.0.0 | - | 0 | 0 | 1 | add 1 | - |
| `shared-pools-and-definitions` 10.16 | - | 0 | 0 | 20 | merge 150, addnextsibling 122, replace 87, remove 23, add 20, addprevsibling 3 | DeprecateIds jakob_shared_base |
| `Taludas_DrugstoreFurnitureStoreIcons` 1.0.1 | 6 bfg, 6 cfg, 6 ifo, 3 fc, 2 png | 0 | 23 | 1 | replace 6 | - |
| `Settle1stIslandDelay_Serp` 1.001 | - | 0 | 0 | 1 | merge 3 | - |
| `CycleShipSkins` 0.0.1 | - | 0 | 0 | 12 | add 12 | - |
| `Better_Pipette_and_Stamp_Tool_Serp` 1.011 | - | 0 | 0 | 1 | replace 2, merge 1 | - |
| `MP_LaFortune_Peace_Serp` 1.0 | - | 0 | 0 | 1 | replace 1 | - |
| `Harder_WinConditions_Serp` 1.011 | - | 0 | 0 | 1 | merge 1 | - |
| `shared_IncompatibleModsPopUp` 1.023 | 2 lua | 0 | 2 | 12 | add 23, replace 1, addnextsibling 1 | ModDependencies shared_EventOnGameLoaded_Serp; LoadAfterIds shared_EventOnGameLoaded_Serp, shared_LuaTools_Medium_Serp |
| `shared_EventOnGameLoaded_Serp` 1.02 | 1 lua | 0 | 1 | 1 | addnextsibling 1 | - |
| `infotip-jakob` 1.0.2 | - | 0 | 0 | 1 | addprevsibling 1 | - |
| `MoreInfoTooltipsNew_Serp` 1.0054 | - | 0 | 0 | 9 | addnextsibling 21, remove 15, replace 11, merge 8, add 6, addprevsibling 1 | ModDependencies TooltipBugFixes_Serp; LoadAfterIds TooltipBugFixes_Serp, ShipyardForBuffsTooltip_Serp, jakob-modular-factories |
| `TooltipBugFixes_Serp` 1.0421 | - | 0 | 0 | 27 | add 88, replace 42, addnextsibling 35, remove 18, merge 11, addprevsibling 2 | LoadAfterIds lion053_Enbesa_Tourism; DeprecateIds FixPopTooltip_Serp, FixTooltipGodlikePermitBuildCosts_Serp |
| `NumericSuccessChange_Serp` 1.031 | - | 0 | 0 | 11 | replace 132 | - |
| `Repair_All_Ruins_Key_Serp` 1.003 | - | 0 | 0 | 1 | add 1 | - |
| `shared_Downgrade_Keyind_Serp` 1.0 | - | 0 | 0 | 1 | add 1 | - |
| `shared_ItemsetTooltip_Serp` 1.0 | - | 0 | 0 | 13 | add 25, merge 6, addnextsibling 2 | LoadAfterIds \*, mod_adjustments_production_works_kurila |
| `Shorter_Notifications_Serp` 1.001 | - | 0 | 0 | 2 | merge 4 | LoadAfterIds \*, Community_Patch, NewHorizons, new_horizons_languages |
| `ShowBuffTargetsTooltip_Serp` 1.0 | - | 0 | 0 | 1 | replace 1 | - |
| `TradeRouteMinAmount0_Serp` 1.001 | - | 0 | 0 | 1 | replace 1 | - |
| `shared-infotip-fix-tourist-buildings-lion053` 1.0 | - | 0 | 0 | 1 | replace 12 | - |
| `shared_TT_MenuInputOutputAmounts_Serp` 1.12 | - | 0 | 0 | 12 | add 11, addprevsibling 2, remove 2 | - |
| `TooltipSupportModPalaceMinistryHacienda_Serp` 1.0 | - | 0 | 0 | 1 | replace 4 | - |
| `TT_MultipleInputAmountUpgrade` 1.02 | - | 0 | 0 | 13 | add 11, remove 3, addnextsibling 2, addprevsibling 1 | - |
| `AnnoFixes_Test_LoadNewWorld` 0.1 | - | 0 | 0 | 1 | addnextsibling 1 | - |

Anno 117, 8 mods:

| ModID, version | Files of its own | Over a file of the game | New | Lists of changes | ModOps by kind | What it says of other mods |
|---|---|---|---|---|---|---|
| `free-farmfields-ubi` 1.0.1 | - | 0 | 0 | 1 | merge 1 | - |
| `hot-reload-ubi` 1.0.1 | - | 0 | 0 | 1 | add 1 | - |
| `infinite-material-ubi` 1.0 | - | 0 | 0 | 0 | - | - |
| `infinite-money-ubi` 1.0.2 | - | 0 | 0 | 0 | - | - |
| `roman-quay-ground-patterns` 1.3.0 | 333 bfg, 333 cfg | 0 | 666 | 13 | add 482, remove 2, merge 1, addprevsibling 1 | - |
| `imperium-tools-taller-needs-list` 1.2.0 | 1 no ending | 1 | 0 | 0 | - | - |
| `anno117-islands` 0.1 | - | 0 | 0 | 1 | - | - |
| `cheat-keybinds-serp` 1.15.0 | 15 png, 1 lua | 0 | 16 | 13 | addnextsibling 94, add 73, replace 28, merge 3 | Dependencies/Optional console-ubi; Dependencies/LoadAfter hot-reload-ubi, console-ubi |

### Mods that only change settings, and the grounds of Anno 117 in the list (F61, steps 1 to 3, 2026-12-30)

Twelve mods as they were downloaded, each alone over the game it is for (`patch/changed.rs`, test `what_each_mod_of_a_set_does`;
`extract/needs.rs`, test `what_a_mod_names_is_there`; ANNO_MODS takes any folders or .zip files). "Condition not met": the change has a
`Condition` that is not so, for example that the game does not have a line yet. "Not there": files that the mod's .cfg files name and
neither the mod nor the game has. "New": numbers in the list that the game alone does not have.

| Mod (ModID) | Game | Files | Lists | Changes made | Condition not met | Not understood | New | .cfg | Files they name | Not there |
|---|---|---|---|---|---|---|---|---|---|---|
| roman-quay-ground-patterns | 117 | 666 | 13 | 524 | 0 | 0 | 37 | 333 | 157 | 0 |
| celtic-lumberjack-trees | 117 | 0 | 1 | 2 | 0 | 0 | 0 | 0 | | |
| latium-rain | 117 | 0 | 1 | 3 | 0 | 0 | 0 | 0 | | |
| Natura Animalia | 117 | 0 | 1 | 21 | 0 | 0 | 1 | 0 | | |
| gamblinghouse-variation | 117 | 14 | 1 | 7 | 0 | 0 | 0 | 3 | 84 | 0 |
| valetudinarium | 117 | 73 | 1 | 15 | 0 | 0 | 11 | 11 | 241 | 0 |
| governors-palace-skin | 117 | 201 | 12 | 14 | 0 | 0 | 1 | 1 | 96 | 0 |
| finchen-building-ornaments | 117 | 137 | 8 | 71 | 0 | 0 | 43 | 38 | 485 | 5 |
| aegyptian-architecture | 117 | 403 | 13 | 58 | 0 | 0 | 15 | 111 | 769 | 1 |
| temple-of-jupiter | 117 | 326 | 2 | 26 | 0 | 0 | 4 | 78 | 1086 | 27 |
| immersive-flagship-mod | 117 | 110 | 13 | 101 (before the mend: 12) | 0 | 0 (before: 1) | 3 | 35 | 232 | 28 |
| Community_Patch, 36 mods in one | 1800 | 76 | 189 | 1487 | 751 | 0 | 0 | 18 | 296 | 2 |

- **FIXED: the whole assets.xml of immersive-flagship-mod was refused.** It holds `<!--> Kassandra fix-->`. Our reader looked for the end of
  a remark from its first letter on and found it inside `<!-->`; now it looks behind the four letters `<!--` (`patch/tree.rs`). The mod's
  three new skins of the flagship stand in the list since then. `anno_research` had the same fault where it tells an element whole.
- "Not there" is as the mods were shipped: names of an older build of the mod, or of files the game no longer has.
- Community_Patch says no game in its modinfo.json; its changes fit Anno 1800 alone (none is made over Anno 117). Eleven of its mods also
  change the tooltips (`export.bin`), which is not done: see "Open issues".
- NOT checked: which of the 751 conditions the game itself would judge otherwise; whether a mod's object looks right (no picture yet).
- latium-rain changes 3 values and has no picture of its own: what the rain looks like then is not shown.

- **FIXED: a quay of Anno 117 was not in the list, neither the mod's nor the game's own.** The list took only assets that name a .cfg. A
  ground that is laid from pieces names a folder instead (`Values/Polygon/Path`), whose .cfg files are the pieces. Now the pieces
  in that folder are its files (`catalogue.rs`, `laid_of`). 99 assets of the game come in by it: 43 `ModulePolygonField` and 56
  `PolygonObject`, in 69 rows of the groups Cultivation Area (15), Ground Patterns (39) and Landscaping Patterns (15). Anno 1800 has no
  such tag; its list keeps its 4,080 rows.
- An asset that names a .cfg keeps it, and one that says no folder takes the pieces of its base as it takes files.
- **FIXED 2026-12-31: a ground opens as an area, no more as a single piece.** The first .cfg of its folder stands for it
  (`Catalogue::ground`), and `rust/app/src/laid_ground.rs` lays the pieces over 14 by 15 tiles by the rule of a farm's fields. The shape is
  the viewer's own: a slanted corner, a point, a notch and a hole, so that each kind of piece has a place. Any other .cfg of the folder still
  opens alone. All 70 rows (55 since the correction below): no tile stays bare; the game's Quay shows 9 of its 9 files, the rest are variants that chance did not choose.
  Looked at: the mod's quay, without a seam. "Open in Blender" and the export still take the single piece.
  **CORRECTED the same day (found by `checks`):** the 15 rows of Cultivation Area opened so too, and a field lost its bed: 66 pieces in the
  invented shape, on which shows for a single thing do nothing or lift one slab. `Polygon/Category` tells them apart: `Field` in all 43 assets
  with the pieces of a field, their own or from their base. Those open as one bed again (`Asset::is_field`, `grounds` in
  `rust/files/src/catalogue.rs`); the 56 others (`PolygonObject`: quays, patterns, floors of pastures) stay areas. That a field is not opened as an
  area is the viewer's choice: the game lays both by one rule, and a field is laid round its farm.
  What follows is how it was found: the rule that lays pieces over an area is built (`rust/app/src/fields/pieces.rs`), and
  was only called for a farm's fields. What speaks for one rule for all of them, read in today's exe on 2026-12-30:
  - 0x1438c7f30 (once for each region of the running game, from 0x1438c7a00; found again by its request for block 426, which is
    `Polygon`) goes through EVERY asset that has a `Polygon` and hands its `Path`, `FencePath` and `IsDirected` to the drawing. It asks
    for `Category` (+0x2a) only to choose one of three numbers: 0 for Quay, 1 for Field and Fence, 2 for Plaza and Garden.
    **confirmed 2026-12-30 (Job 226):** runtime word order is the exe string table `0x145656900` via `0x1427c4c30` (Quay 0, Field 1, Plaza 2, Fence 3, Garden 4; XML strings, default `Quay` 0), and `0x1438c7f30` maps 0→0, 1→1, 2→2, 3→1, 4→2, other→1; the sentence above is right (the `datasets.xml` `PolygonCategory` Ids differ and are not the runtime word). What the protected folder builder does with the number (`0x14a2999e0`, body NOT read) stays UNKNOWN; the piece rule below it reads no Category. See `docs/shared/fixes/ground-water-and-placement.md` **Job 226**. Our program does not use it yet.
  - The function that lays the pieces, 0x142637630, has one caller (0x142640740) and stands in no table. **confirmed 2026-12-30 (Job 226):** the same pipeline handles quay, field, plaza/mosaic, fence and garden Polygon grounds (pass 1 `0x1426389d0`, pass 2 `0x142637820`, rectangles `0x142637e40`, chooser `0x142641f70`); see **Job 226**.
  - The names of the nine quay pieces (`x000`, `x00x`, `x0x0`, `x0xx`, `01x01`, `02x02`, `04x04`, `tri02`, `tri04`) are those that
    `pieces.rs` reads (its rule: 0x142640ba0).
  That a quay's edge has walls (`FencePath`, folder `quay_01/walls`) and how those are laid was NOT read. **[Job 260, answered 2026-12-31: 13 wall cfgs `quay_walls_s001/2/4`, `d001/2/4`, `c045/c090/c135/c180/c225/c270/c315`; parser `0x142641700` table `0x145597230`; four border scanners `0x142639540`/`0x14263a5a0`/`0x14263b5e0`/`0x14263c710` + corner passes `0x14263da70` (tile centres)/`0x14263e310` (vertices); `c180` at internal junctions/shared seam; no water/land test below boundary; see ground-water-and-placement.md Job 260.]**
  READ 2026-12-31 (`confirmed 2026-12-31`, all of it in today's Anno117.exe): the walls stand like the fence of a field
  (`app/src/fields/fences.rs`), and a folder with files `c...` also has corners and posts:
  - **Posts between two pieces of a run**: the four functions that set the runs (the first is 0x142639540, the post at 0x142639d9c) take one
    of list 5 (`c180`) after each piece while the run goes on, where the two pieces meet, turned as they are.
  - 0x14263d850 goes over every tile and then every point between tiles, x from 0 to the width and z from 0 to the depth, and sets corners there.
  - **In the middle of a tile** (0x14263da70). `p` = the tile's four parts, +x = 1, +z = 2, -x = 4, -z = 8, each set if this area or
    another of the same owner covers it. For k = 0 to 3, `q` = p turned to the right by k of its four bits. `(q & 7) == 5`: list 7, `c270`;
    `(q & 15) == 2`: list 3, `c090`. Turn = k * 90 + 315 degrees.
  - **At a point between tiles** (0x14263e310). `p` = the eight parts around it, those of the tiles at (x, z - 1): -x = 1, +z = 2; (x, z): -z = 4,
    -x = 8; (x - 1, z): +x = 16, -z = 32; (x - 1, z - 1): +z = 64, +x = 128. For k = 0 to 7, `q` = p turned to the right by k of
    its eight bits; turn = (first + k) * 45 degrees. A row fits if `(q & mask) == wanted`:
    | wanted | 5 | 9 | 17 | 33 | 65 | 129 | 128 |
    |---|---|---|---|---|---|---|---|
    | mask | 7 | 15 | 31 | 63 | 127 | 255 | 255 |
    | first | 4 | 5 | 6 | 3 | 3 | 3 | 2 |
    | list | 8 `c315` | 7 `c270` | 6 `c225` | 5 `c180` | 4 `c135` | 3 `c090` | 2 `c045` |

    The row of `c180` counts only if this area alone would not fit it: then the posts of the run are there already.
  - Of several files in one of these lists: number `floor(min(0.9999, h) * count)`, `h` from the tile as for the pieces of a run. The shipped quay has one each.
  - Found again by the tables, which are written into the stack at 0x14263daf0 and 0x14263e38d.
  - Which way a straight piece turns: 0x142639540 counts two runs, [rsp+54h] where only the part above the line is covered (part 1 of the tile at z - 1)
    and [rsp+5Ch] where only the one below is (part 3 of the tile at z). It fills the first by its first loop, turned 180 degrees (half of it, 1.57079637, at
    0x142639bbd), the second by its second loop, turned 0 (half of it, 3.14159274, at 0x14263a187: a whole circle). So does `fences.rs`. **Job 260 has the
    two sides the other way round: WRONG, 2026-12-31.** Its tables of corners and names are the same as those read here.
    `checks` read all four functions again the same day: `fences.rs` turns them right.
  - **BUILT 2026-12-31**: `app/src/fields/corners.rs` reads the tables from the exe and sets the corners, `fences.rs` the posts, `fields::ground`
    puts the walls around every ground that has a `FencePath`. The fences of farms have no such files: their 1,959 pieces are the same as before.
- **DONE 2026-12-31: a mod that changes only the trees of a region opens on the building that plants them** (`modded::opens`, `planted_by`), no
  longer on one tree. Its work area grows the mod's list: 224 tiles of Production Forest Roman Celtic Wood, one kind of tree without the
  mod, many with it (two pictures, looked at). OPEN: the window shows the area only where "with its work area" is chosen.

#### Two mods of the user opened to nothing (F65, 2026-12-30)

- **Natura Animalia (Anno 117): the start page stayed.** The window opened only .cfg files that the mod itself brings, and this one only changes entries
  of the game's `assets.xml`. Now `patch/ops.rs` keeps the number of each entry that a mod touches, and `files/src/touched.rs` tells its name,
  whether it is new, and every .cfg that it names (an animal's stands in its herd, `AnimalCFG`). The bar says how many entries the mod changes;
  the list under it names each.
- **"Railing edit 1" of the Temple of Jupiter: an empty view.** All three of its materials say `cOpacity` 0.0, and v0.0.19 left such parts out without a
  word. The rule of the next part, which came after that version, draws them.
- **What opens first** (`app/src/modded.rs`, `first`; our own choice, no game has one): the first object that the mod brings, or else changes,
  in the game's settings and whose file is its own; else its first file that no other of its files names; else the first object of the game
  that it changes. So the temple opens, not its railing, which came first by name; the building sites
  of a great building (template `Monument`) are the last choice.

Every mod of the table was opened by itself without a window (`--check`):

| Mod (ModID) | Opened | What one sees |
|---|---|---|
| temple-of-jupiter | with a picture | the finished temple |
| finchen-building-ornaments | with a picture | a statue on its base |
| gamblinghouse-variation | with a picture | the building, 175 of 175 parts |
| valetudinarium | with a picture | the building, 167 of 167 parts |
| immersive-flagship-mod | with a picture | a piece of a deck |
| governors-palace-skin | with a picture | the palace, 140 of 140 parts |
| aegyptian-architecture | with a picture | the harbour warehouse |
| roman-quay-ground-patterns | with a picture | the paving, laid as an area (one tile of it until 3020e48) |
| Natura Animalia | with a picture | the peacock |
| celtic-lumberjack-trees | with a picture | the first of its 60 trees |
| Community_Patch (Anno 1800) | with a picture | a house with its clay pits |
| latium-rain | nothing to look at | it only changes settings; what is said names the entries that it changes (`modded::settings`) |

All twelve were opened again on 2026-12-31 with the rule for what opens first. NOT checked: the window itself was not opened.

#### Shared work ground and a farm that is torn down (F63, F62, 2026-12-31)

- **`files/src/shared_ground.rs`, `worked`** says for each lumberjack, hunter or beekeeper of a scene how many tiles are left to it and what it makes
  of them, 1 being as much as alone with all it needs. *In the game* (Anno 1800 0x140d5ca40): a tile whose middle is at most r from the building's middle
  is its own; it is worth 0 where something stands on it, else 1 / (1 + n), n being the other circles of the same kind that hold it. Then
  `share = 100 * worth / tiles`, `productivity = least + (1 - least) * min(share / needed, 1)` with `NeededAreaPercent` and
  `MinProductivityFactor` of the asset. The circle of a neighbour is measured from the middle of a tile, the own one from the building's middle
  (0x140d5d675 to 0x140d5d73f), so two equal buildings beside each other do not lose the same: 193 and 187 tiles of 256 for two
  lumberjacks 9 tiles apart. Anno 117 (0x14372995f) needs a number of tiles, not a share (`work_area.rs`).
- **Several assets show one file, each with its own radius** (the lumberjack: 9, on Uncle's island 3): the number of the asset decides, not its file.
- Checked: each such building alone and two at one radius from each other; Anno 1800's 27 buildings counted a second time by the formula, no
  difference; 16 of them make less beside another (lumberjack 94.2 %). None of the 19 of Anno 117 does at that distance: they need 45 to 180 tiles and
  have more left. NOT here: water, rock, the edge of the island, items.
- **[WRONG, 2026-12-31; `scene::torn_down` is taken out again, see the next point]** **`scene::torn_down`** gives the order in which a farm goes: its modules as the farm lists them, then the building; a module goes alone. *In the game*
  the function that destroys an object calls itself for each module first when bit 15 of its flags is set, as the tool for tearing down does: Anno 1800
  0x140c16b80 (`shr eax,0Fh; test al,1`, flags from 0x14027ef60) and Anno 117 0x143382190 (`bt edx,0Fh`), both confirmed 2026-12-31. **[Job 259, WRONG as normal demolish claim, 2026-12-31: tools' flags `0x37ff0`/`0x37fd0`/`0x37fb0`/`0x37f90` have bit15 clear; recursion only for `DestructionConfirmation` `0x3fff0`/`0x3ffb0`; normal modules via ModuleOwner teardown `0x141089b10`/`0x143600110` next tick.]**
- **What becomes of the modules when a farm is torn down is UNKNOWN in both games** (found by `window`, read again on 2026-12-31). The function that destroys an object does walk through
  the modules when bit 15 (0x8000) of its flags is set, but the calls of the tools do not set it: Anno 1800 0x14027ef72 hands over 0x37FF0 or 0x37FD0, the group move 0x140b4806a 0x37FF0; Anno 117 0x142fe0525
  0x37FB0 or 0x37F90. It is set only at 0x1408eeb99 of Anno 1800 (0x3FFF0) and 0x142ce0182 of Anno 117 (0x3FFB0); who calls those was not read. Whether something else takes the modules once their owner is gone was not read
  either. In our build mode the modules stay. **[Job 259, answered 2026-12-31: modules are removed by ModuleOwner teardown `0x141089b10` (1800) / `0x143600110` (117), queued next game tick `0x140c164e0(...,2,0x3fff2)` / `0x143381e60(...,2,0x3ffb2)` in module-vector order after the owner; the `0x3fff0` / `0x3ffb0` callers are `0x1408ee520`/`0x140c16a50` (1800) and `0x142ce4d40`/`0x142ce0080` (117) for `DestructionConfirmation` buildings (modules first, one batch); see Job 259.]**

#### Whole buildings of two mods were missing: which fields of a material Anno 117 takes (2026-12-30)

- **Seen:** of a gambling house and a valetudinarium (two mods of Anno 117) only the props were drawn. All of their materials say `cOpacity` 0, and the
  viewer took it: a building one sees through wholly.
- **The game's rule, PROVEN in the shipped shader sources (Anno 117):** an effect names the classes of materials it uses and opens options of them,
  `MaterialRef ModelCommon[ENABLE_NORMAL_MATERIAL_PARAMETERS, ...]` (data/shaders/fx/*.fx). The class says which option each section and
  each field needs, `[required: ENABLE_OPACITY_MATERIAL_PARAMETERS]` before `cOpacity` (data/shaders/materials/model_common.fxm). Without the option the
  shader does not have the field; include/model_common.fxh then writes `MODEL_FOOTER_OPACITY 1.0`. Opacity is opened by decal_pbr, model_decal,
  model_ocean_decal and model_street, and by no other effect: model_pbr, which draws walls and roofs, never takes it.
- **Now:** `rust/files/src/templates.rs` reads those lists from the shipped files (`untaken`), and a field that an effect does not take has the
  default of its class. That holds for all fields, not only the opacity. Anno 1800 keeps its own rule (`Asked::Only`).
- **The games' own objects stay as they are:** of 90,333 materials in the .cfg files of Anno 117, 17 say something else than the default in a field that their
  effect does not take: 6 `cEnableWorldSpaceTiling` and 5 `cWorldSpaceTilingScale` of model_water, 6 `cWorldSpaceTilingScale` of model_terrain.
  `apart` with 400 objects of each game: none changed, in either.
- Looked at after it: both buildings are drawn whole, walls, roofs and stairs.
- UNKNOWN: whether a field with a list of two options (`NIGHT_GLOW_ENABLED`) needs both; here one is enough, as before. UNKNOWN too: which
  fields the program itself reads past the shaders; a field that no class declares counts as before.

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

## Anno 1800: the flag of war on a building (job 81)

DeepSeek's own text for this place is not in the repository; its short form stands in `docs/shared/plans/mail.md` (2026-12-27, 21:53). Read again in the installed exe on 2026-12-27 (checks):

- **confirmed:** `Attackable/IslandWarFlag` (`+0x4c`) is the number of the object that is shown (`0x140cf1cb2`, `0x140cf1eba`); 74 times in `assets.xml`: 102303 (49), 102307 (24), 102308 (1). It stands at the dummy `warflag` of the building (`0x140cf1cbf..0x140cf1d19`), without that dummy at the place of the building itself (`0x140cf1d26..0x140cf1d71`). When a ruin is built up again it is put up only if the byte `+0x230` of the owner is set (`0x140cf16f8`); that this means war is INFERRED.
- **WRONG: "no shipped cfg warflag dummy".** 131 `.ifo` files have the dummy, `harbor_01.ifo` and `harbor_office_colony01.ifo` among them. How many of the 97 objects with a flag have it was not counted. Counted 2026-12-27 (job 88): 89 of the 97 objects' own first `.ifo` have it; the 8 without are listed under "Job 88" below.
- **The turn:** that of the dummy, 0 without one. When `vt22` gives something (`0x140cf1d88`) and a switch is not set (`0x140cf1dbd`), it is the direction from the middle of that box to the flag instead, in quarters (`0x140cf1df6..0x140cf1e5a`). That the box is the island, and that an object looked **[Job 250, confirmed 2026-12-31: `0x140cf1bb0` re-read (`short`): guard IslandWarFlag, dummy `warflag` else fallback yaw 0; vt22 slot 22 `0x14022f0c0`; switch byte `[0x1462da320]+0x1112+min(owner,168)`; quarter-snap yaw constants 0.785398185/1.57079637/6.28318548; NO wind call in `0x140cf1bb0`; "box is island"/"standing alone keeps dummy yaw" stays INFERRED (vt22 body not read); see `docs/shared/fixes/particles-and-effects.md` Job 250]** at alone therefore keeps the turn of the dummy, is INFERRED.
- Not read again: when it is put up in the other cases and taken away.


**Addendum, job 81 full text restored (own edit had been lost; 2026-12-27, installed exe raw `code` + shipped files; corrected where checks marked it):**

- **(a) Property and consumer.** `Attackable` reader `0x142069260` (class `0x13B`, table `0x1452a9d40`): `0x1420694bc lea r8,[rbx+4Ch]`, `0x1420694c0 lea rdx,[0x1452b1a80] "IslandWarFlag"`, `0x1420694ca call 0x140090840` -> `+0x4c`; clone `0x14206a100`; default 0. Consumer `0x140cf1bb0` (932 B; callers `0x140cea2c0` slot1 table `0x145123e70`, `0x140cf0ed0`, `0x140cf2150`): guard `0x140cf1cad cmp dword [r14+4Ch],0 / 0x140cf1cb2 je 0x140cf1ed5`; existing ID `+0x34..+0x3a`, dead bit `+0x3c&4`, owner `+0x58&1`, `0x140cf1c97 call 0x140ceb8c0`; dummy `"warflag"` (`0x14511bfb0`, len 7, `0x140cf1cb8..cc3`), lookup `0x140cf1ced call 0x140c1c8c0(owner,&pos,&"warflag",0,0)` in owner dummy map `q[owner+0x30]` (`0x140cac880`/`0x140cacf40`); found `0x140cf1cf9 cmp byte [rbp-0Dh],0` uses dummy pos+yaw; fallback `0x140cf1d26..d62` anchor/box centre vt3(338) -> `0x14106c3d0`/`0x14116dda0` else `[rbx+40h]/[rbx+48h]` building pos, yaw 0; yaw adjust `0x140cf1d76..e43` atan2 centre, wrap, quantise 90° (`0x144b9bb0c`, 6.28318548, 1.57079637); spawn `0x140cf1e5f call 0x140885340`, `0x140cf1eb3 mov edx,[r14+4Ch]`, `0x140cf1eba call 0x14088ae60(manager,assetId,0,logoOwner,&pos,yaw,0x47,ownerWord)`, ID stored `+0x34` at `0x140cf1ec4/ec8`, listener `0x140cf1ecf call 0x140cef920`. **Correction (checks, 2026-12-27):** 131 `.ifo` files DO have the dummy `warflag` (e.g. `harbor_01.ifo`, `harbor_office_colony01.ifo`); the dummy branch therefore applies where present, fallback only without it. How many of the 97 objects with a flag have the dummy was not counted.
- **(b) When it is shown and taken away.** Shown in states 0 and 3..6 of `0x140cea2c0` (`0x140cea396`, `0x140cea31c`); `ActivateFromRuinState 0x140cf0ed0` puts it up at `0x140cf16fd` after `0x140b17630` only if `byte [player+0x230]` (`0x140cf16f1`); `0x140cf1f60` ChangeOwner `0x140c1d670` at `0x140cf200b`; event `0x140cf2150`. Taken away `0x140cf2070` from states 3..6 (`0x140cea314`), `0x140cedbc0` at `0x140ceddba`, callback `0x140cf2110` at `0x140cf2136` event `0x1462c1bd8`, slot4 `0x14f5d7030`; unregister `0x140cefb70`, `0x14088a570(manager,id,127)`, `0x140c164e0(obj,0,0x37ff0)` DestructNextGameTick, clear `+0x34` at `0x140cf20e5`; `player+0x230` INFERRED island-war.
- **(c) What the int names.** `IslandWarFlag` int = VisualObject GUID passed unchanged (`0x140cf1eb3`): `102303` `island_war_flag1` `war_flag_01.cfg` (49 in assets.xml / 47 assetspc), `102307` `island_war_flag2` `war_flag_02.cfg` (24/12), `102308` `island_war_flag3` `war_flag_03.cfg` (1/1); 74 direct GUID references (130 with base), 97 objects, assetspc 60 with the same 74; `0` = no flag.


### Job 88: the flag of war put up and taken away, and the 131 .ifo files with the dummy "warflag" (2026-12-27, installed Anno 1800 exe raw `code`/`short` + shipped files)

- **The component and its flag id.** The code is the component with vtable **`0x145123e70`**: slot 0 `0x140ce8e60`, slot 1 `0x140cea2c0` (225 B), slot 4 `0x140ce9ff0 -> 0x14f5d7030` (329 B), slot 7 `0x140cedbc0` (808 B), slot 21 `0x14022f0a0` (27 B; returns `word [q[arg1+8]+0x2c]` through the out pointer, `48 8b 41 08 48 85 c0 75 07 66 89 02 48 8b c2 c3` at `0x14022f0a0..`; 0 if the object is null). The shown flag object's id is packed 8 bytes at component `+0x34..+0x3b`: `((((w[+0x3a] << 16) | w[+0x38]) << 32) | i[+0x34])`; 0 = none; the id is the object returned by `0x14088ae60` (`+0x28`).
- **Put up (`0x140cf1bb0`, 932 B) — four call sites:**
  1. **State 0 of `0x140cea2c0`** at `0x140cea396 jmp 0x140cf1bb0`: `arg2 == 0` (`0x140cea2cc test ecx,ecx / je 0x140cea336`) runs `0x140cebbb0(arg1,arg2,arg3)` (`0x140cea339`), copies `w[arg1+0x3e]=w[arg1+0x40]` (`0x140cea342`), requires **`(b[q[arg1+8]+0x58] & 0x11) == 0x11`** (`0x140cea34a test byte [rax+58h],11h / je 0x140cea39b`), calls `0x140cf42c0(arg1,1)` (`0x140cea355`) and `0x140cefe60(arg1,2)` (`0x140cea35f`); then if `q[arg1+8]` and its config `q[+8]+0x18` resolve via `0x14200dd90` to Attackable with `i[+0x4c] != 0` it calls `0x140cef8b0(arg1)` (`0x140cea389`); finally tail-jumps `0x140cf1bb0` (`0x140cea396`).
  2. **States 3, 4, 5, 6 of `0x140cea2c0`** at `0x140cea31c call 0x140cf1bb0`: `arg2` 3..6 (`0x140cea2d0 sub ecx,3` branches to `0x140cea2e8`); requires **`b[q[arg1+8]+0x58] & 1`** (`0x140cea2ec..2f0`); reads the 48-bit id; `0x140cea30f je 0x140cea321` skips everything when id == 0; with an existing id it calls `0x140cf2070(arg1)` at `0x140cea314` (take away) and then `0x140cf1bb0(arg1)` at `0x140cea31c` (put up again). Then if `b[arg1+0x3c] & 4` it tail-jumps `0x140cf4440(arg1,0)` (`0x140cea321..331`). Other `arg2` values (1, 2, >=7) return at `0x140cea39b`.
  3. **`0x140cf0ed0`** (3124 B; called from `0x140b12dd0`, `0x140c1b9c0`, `0x140e026a0`, `0x141457c20`, `0x14f4efd20`) at `0x140cf16fd call 0x140cf1bb0`: `r34 = 0x140c1f7e0(q[arg1+8])` (`0x140cf16ca`); if non-null calls `0x140b17630(r34+0x210, r34, arg1, home_20)` (`0x140cf16ec`), then **`cmp byte [r34+0x230],0 / je 0x140cf1702`** (`0x140cf16f1..f8`); nonzero puts the flag up at `0x140cf16fd`; then always `0x140cf1f60(arg1)` (`0x140cf1705`), which with an existing flag id gets the flag object (`0x14088a570(manager, id, 1)` at `0x140cf1ffa`) and calls `0x140c1d670(obj, owner)` at `0x140cf200b` (owner/logo sync; `[r34+0x230]` = INFERRED war state of the player).
  4. **Event listener `0x140cf2150`** (54 B) at `0x140cf2176 call 0x140cf1bb0`: registered by `0x140cef8b0` (`0x140cef8cc lea rax,[0x140cf2150]`, `0x140cef8e7 lea r8,[0x1462c1bf0]`, `0x140cef904 call 0x140b69bd0`, sets bit 0 of `b[arg1+0x3c]` at `0x140cef909`); also called at `0x14f5d7115` in `0x14f5d7030`. Callback: `call [rax+0xA8]` (vtable slot 21, `0x14022f0a0`) writes the component's owner word; `0x140cf216e cmp word [rax], bx` (bx = u16 event arg) / `jne 0x140cf217b`; equal calls `0x140cf1bb0`.
  - **Inside `0x140cf1bb0`:** exits if `b[q[+8]+0x58] & 1 == 0` (`0x140cf1be6`); calls `q[+8].vt3(331,1)` and `0x140d569a0` (`0x140cf1bf7..c02`); exits if the flag id != 0 (`0x140cf1c20`) or `b[+0x3c] & 4` is set (`0x140cf1c2a`); `0x140cf1c97 call 0x140ceb8c0` returning 0 exits; Attackable config null exits (`0x140cf1ca4..ca7`); **`cmp dword [r14+0x4c],0 / je`** (`0x140cf1cad..cb2`) exits when IslandWarFlag is 0; looks up dummy **`"warflag"`** (`0x140cf1cb8..cc3`, `0x140cf1ced call 0x140c1c8c0`); if not found falls back to anchor/box centre (`0x140cf1d26..d65`) else building pos/yaw 0; computes yaw (`0x140cf1d76..e5a`); spawns the VisualObject with `0x140cf1eba call 0x14088ae60(manager, i[r14+0x4c], 0, ownerLogo, &pos, yaw, 0x47, ownerWord)`; stores id `q[arg1+0x34] = q[r14+0x28]` at `0x140cf1ec8`; registers listener `0x140cef920(arg1)` at `0x140cf1ecf`.
- **Taken away (`0x140cf2070`, 156 B) — four call sites:**
  1. `0x140cea314` (states 3..6 with existing id and `b[q[+8]+0x58] & 1`, immediately re-put up at `0x140cea31c`, see above).
  2. **`0x140cedbc0`** (vtable slot 7, 808 B) at `0x140ceddba call 0x140cf2070`: `switch u16(arg2)`: `0,1,2,5` -> `0x140cedbf1`: if `(i[q[arg1+8]+0x58] >> 4) & 1` is set (`0x140cedbff`) it calls `0x140cf3600(arg1,0,arg3)` + `0x140cf3a00(arg1,0)` and returns (no removal); else requires `b[q[arg1+8]+0x58] & 1` (`0x140cedc26..2b`, else returns at `0x140cedeb5`); calls `0x140cf5070(arg1)` (`0x140cedc2f`), `0x140cefeb0(arg1)` (`0x140cedc37`); if `b[arg1+0x3c] & 4` runs the ruin effect block (`0x140cedc40..`); then `0x140cf3600(arg1,0)` (`0x140cedd90`), `0x140cf3a00(arg1,0)` (`0x140cedd9a`), `0x140cf42c0(arg1,0)` (`0x140cedda4`), then `0x140cf2070(arg1)` (`0x140ceddba`). States `3` (`0x140cede47`), `6,7` (`0x140cede7d`), `8` (`0x140cedea3`), `4` (`0x140cedeab`) do not call `0x140cf2070`.
  3. **Event listener `0x140cf2110`** (54 B) at `0x140cf2136 call 0x140cf2070`: registered by `0x140cef920` (`0x140cef93c lea rax,[0x140cf2110]`, `0x140cef957 lea r8,[0x1462c1bd8]`, `0x140cef974 call 0x140b69bd0`, sets bit 1 of `b[arg1+0x3c]` at `0x140cef979`). Callback compares the component owner word (`call [rax+0xA8]`, `0x140cf212e cmp word [rax], bx`) with the u16 event arg; equal calls `0x140cf2070` (`0x140cf2136`); unregistered by `0x140cefb70` when bit 1 is set (`0x140cefb90`, removes listener from event `0x1462c1bd8` and clears bit 1 at `0x140cefd2e and byte [arg1+3ch],0FDh`).
  4. **`0x14f5d7030`** (vtable slot 4 thunk `0x140ce9ff0 -> 0x14f5d7030`, 329 B) at `0x14f5d70de call 0x140cf2070`: after `0x140cebbb0` and the `b[q[+8]+0x58] & 0x11` branch, if the packed id != 0 (`0x14f5d70cb`) it calls `0x140ceba90(arg1,0)` (`0x14f5d70d2`); if that returns 0 it calls `0x140cf2070(arg1)` (`0x14f5d70de`), else re-registers the remove listener `0x140cef920(arg1)` (`0x14f5d70eb`). Then if Attackable config `i[+0x4c] != 0` it calls `0x140cef8b0(arg1)` (`0x14f5d7115`).
  - **Inside `0x140cf2070`:** reads the 48-bit id; `0x140cf2092 je 0x140cf2106` returns when 0; calls `0x140cefb70(arg1, id, arg3)` (`0x140cf2099`, listener/cleanup); looks the flag object up via `0x140885340()` / `0x14088a570(manager, id, 0x7F)` (`0x140cf20a2..b8`) and if found calls `0x140c164e0(obj, 0, 0x37FF0)` (`0x140cf20cd`, DestructNextGameTick); clears the 8-byte id: `0x140cf20e5 mov qword [rdi+34h], rax` with `rax = [0x14510c9f8]` (= 0, `0x140cf20d2`); calls `q[arg1+8].vt3(331, 1)` (`0x140cf20de..ec`) and if non-null `0x140d569a0` (`0x140cf2101`).
  - The two event objects `0x1462c1bd8` (remove) and `0x1462c1bf0` (put up) are runtime globals (not in the file); only that the callbacks compare the event's u16 arg with the component owner word (`q[arg1+8]+0x2c`) is proven; what game event fires them is UNKNOWN.
- **Which of the 131 `.ifo` files with the dummy `warflag` belong to the 97 objects (own count, shipped files 2026-12-27):**
  - All shipped `.ifo` (10,206 files extracted from `maindata`) contain the dummy `<Dummy><Name>warflag</Name>` in exactly **131** files.
  - The 130 assets with `IslandWarFlag` (74 direct + 56 through `BaseAssetGUID` chains; 49x 102303, 24x 102307, 1x 102308) give **97 different first `<Filename>` `.cfg`** (= the 97 objects; 5 assets have no own `<Filename>`: `101303` inherits `coastal_02.cfg`; `80035..80038` are empty skin-like assets). All 97 have a sibling `.ifo` with the same path stem.
  - **89 of the 97 objects' own first `.ifo` have the dummy `warflag`.** The **8 without** (all with flag asset 102303): `data/dlc03/graphics/buildings/special/airship_landing_platform/airship_landing_platform_v1.ifo` (112726), `..._v2.ifo` (116003), `..._v3.ifo` (116004); `data/graphics/buildings/special/harbor_12/harbor_12.ifo` (100781); `data/dlc06/graphics/buildings/storytelling/fortress/fortress_kontor.ifo` (123720); `data/graphics/buildings/production/coastal_colony01_01/coastal_colony01_01.ifo` (1010339); `data/graphics/buildings/special/harbor_01_colony_01/harbor_01_colony_01.ifo` (101278; its second cfg variation `harbor_01_colony_01_var02.ifo` does have `warflag`, the only one of the 8 with a warflag `.ifo` anywhere in its folder); `data/graphics/buildings/production/coastal_colony01_02/coastal_colony01_02.ifo` (101262). For these the consumer `0x140cf1bb0` takes the fallback (building position, yaw 0) when the dummy lookup at `0x140cf1ced` finds nothing.
  - The other **42 of 131**: **21** are non-first `<Filename>` variation `.ifo` files of the same 130 assets (`dlc07/graphics/buildings/special/harbor_module_01..06` corner/cross/tcross 18; `harbor_01_var02.ifo` for 1010519; `harbor_01_colony_01_var02.ifo` for 101278; `harbor_01_colony02_var02.ifo` for 117870) and **21** belong to no `<Filename>` `.cfg` of the 130 assets: `cdlc15` `kontor_01_01`, `kontor_02`, `kontor_03`, `kontor_04` (4); `dlc06` `kontor_01_colony_02/kontor_colony02_main_01` (1); `dlc10/scenario02` (11: coastal_01, coastal_02, coastal_colony01_02, harbor_01_colony_01_var02, harbor_02_colony01, harbor_07_colony_01, harbor_08_colony, harbor_office_colony01, kontor_colony01_01, kontor_colony01_02, kontor_colony01_03); `dlc11` `flak_cannon_tower_platform_arctic_no_decal` and `..._moderate_no_decal` (2); `dlc12` `game_object_beach_house_01` (1); `eoy21` `coastal_01` and `coastal_02/coastal_02_01` (2). If any variation of the 130 assets counts, 110 of 131 belong to them (and 90 of 97 objects have at least one `.cfg` whose `.ifo` has the dummy).

## Anno 1800: the rails of a mine and the water channels — `WorkAreaPath/AreaPathConfig` (job 82, 2026-12-27, installed exe raw `code` + shipped files; PARTLY — step/turn algorithm and standalone rendering still open)

**[Job 197, 2026-12-29: path chain, tiling/stretch, per-vertex bend/turn and standalone record/updater re-read and written whole; remaining UNKNOWN listed in "Job 197".]**

- **Where the curves are (PROVEN, counted 2026-12-31 in `gamedata.data` of all 301 maps of Anno 1800).** Not one stands in `assets.xml`: 5 `<BezierPath>`, all without points. They belong to the SLOT on the island, not to
  the mine: `BezierPath/Path/BezierCurve`, the points `p` in metres on the island. 1000253 (mountain): 293 slots, 4 to 15 points, 8.9 to 23.0 m; 618 (mountain, season 4): 106, 5 to 13 points, 7.8 to 20.8 m;
  100419 (cave): 295, 2 to 7 points, 5.1 to 11.6 m; 117742 (river slot): 4, 2 points, 1.3 to 4.3 m. The length is that of the straight lines between the points. In the first slot of each of the three mines the curve runs
  down from the place of the slot to a point at half or whole metres. So a mine that is opened alone has no rails in the game's files either: whoever wants to show them takes the curve of a real slot of a named island. Our reader
  for such curves is there for the lava rivers of Anno 117 (`files/src/lava_117/rivers.rs`). NOT checked: that the curve ends at the mine building.
- **Property and readers (PROVEN).** `WorkAreaPath` is property id **387 (`0x183`)**: property-name table built by `0x141ff4090` from base `0x145f0a110`; entry 387 at `0x145f0ad28` -> `0x14512b688` `"WorkAreaPath"`. Property-definition vtable `0x145116448`: slot 8 `0x140de3450` (`0x140de3465 lea rdx,[0x14512b688]` -> `0x14004f950`), slot 20 `0x140de3490` returns 387 (`0x183`). Type-id factory `0x141feb9b0` case 387 at `0x141feec2e`: alloc 24 B (`b9 18 00 00 00`), ctor `0x14212a750`. `AreaPathConfig` value class vtable `0x1452bfd28` (9 slots: ctor `0x14212a750`, dtor `0x14212a790`, reader `0x14212a8a0`, resolver slot 3 `0x14212a7f0`, clone slot 8 `0x14212a900`): layout `+0x00` vtable, `+0x08` parent, `+0x10` string pointer. Reader **`0x14212a8a0`** (95 B): `0x14212a8b6 48 8D 15 C3 14 19 03 lea rdx,[0x1452bbd80] "AreaPathConfig"`, `0x14212a8c0 E8 FB 22 F6 FD call 0x14008cbc0` (presence), clears/frees old `+0x10` (`0x14212a8c9/8cd`, free `0x1443d6500` at `0x14212a8da`), reads string `0x14212a8ed call 0x1420a1800(..., &this+0x10)` (`0x14212a8df lea r8,[rbx+10h]`). Getter `0x142012590`: `0x1420125a6 B8 83 01 00 00 mov eax,183h`, `0x1420125bb E8 90 C9 08 00 call 0x14209ef50`, returns `q[s_58+8]`; cfg path string at that object `+0x10`. Slot settings reader `0x1420d13f0` (vtable `0x1452c1c40`) reads `SnapsToSlot` `+0x10`, `SlotType` `+0x12`, `WorkArea` `+0x14`, `WorkAreaPathSnapDummy` string `+0x20` at `0x1420d1602` (`0x14008cbc0` presence at `0x1420d15d9`).
- **Shipped data (PROVEN, files checked).** `AreaPathConfig` non-empty in **13** asset uses: 10x `data/graphics/buildings/production/mining_01/mining_rail_01.cfg`; 3 water channels: `data/dlc06/graphics/buildings/production/production_colony02_15/production_colony02_15_channel_01.cfg`, `.../production_colony02_23/production_colony02_23_channel_01.cfg`, `data/dlc06/graphics/buildings/special/river_mine_colony_02/riverslot_waterpump_channel_01.cfg`. Two mining WorkAreas have empty `AreaPathConfig` (e.g. 100418 clay); template default only `test_data/.../coal_mining_rail.cfg`. `mining_rail_01.cfg` (8951 B): `<Models>` MODEL 3 materials (`conveyor`, `conveyor2`, `material5`), `FileName data\graphics\buildings\production\mining_01\rdm\mining_rail_01.rdm` (116093 B), sequences 1000/3000; bounds Center `(0.001953,-1.171547,0.001831)`, Extent `(1.001953,1.199547,0.261841)` -> x≈`[-1.000,1.004]` (2.004), y≈`[-2.371,0.028]` (2.399 long), z≈`[-0.260,0.264]` (0.524 high): origin at y≈0 end, piece extends along -Y; [WRONG, 2026-12-28 (job 87): the piece's long axis is local X, aligned to the curve tangent; local Z is lateral, local Y is up; supports extend down -Y; see Job 87 below] `mining_rail_01.ifo` (1468 B) has no `<Dummy>`. Path carriers: `1000253` "slot mining workarea mountain" / `100419` "slot mining workarea cave" (Template `WorkAreaSlot`): Object Variation `mining_02_slot_01.cfg` / `mining_01_slot_01.cfg`; Slot `SlotType` `WorkAreaMountain`/`WorkAreaCave`, `WorkAreaPathSnapDummy=mining_mountain`, `BezierPath`: `StartPositionDummyName=mining_mountain`, `TransformOnlyStartPoint=1`, `CreatedInPathEditor=0`; `117742` "Riverslot_workarea" (Template `WorkAreaRiverSlot`): `WorkAreaPathSnapDummy=slot_station`, `WorkAreaStayVisibleWithoutSnapPartner=1`, `BezierPath/StartPositionDummyName=slot_station`, `TransformOnlyStartPoint=1`. Dummies: `mining_01.ifo` has `mining_ground` at `(0.547051, 0.06324143, 0.02491695)`; `mining_01_slot_01.ifo`, `mining_02_slot_01.ifo`, `mining_colony03_slot_01.ifo` have `mining_mountain`; `production_colony02_15_station_01.ifo`, `production_colony02_23_station_01.ifo`, `riverslot_waterpump_station_01.ifo` have `slot_station` (waterpump also `irrigation_connector`).
  - **WRONG, 2026-12-27** (checks): "2.399 long, 0.524 high". Y is up in this game: a piece of rail is 2.004 long (x) and 0.524 wide (z), and its supports reach 2.37 down (y).
- **(a) Along which path the file is laid — start PROVEN, end partly INFERRED.** Property getter `0x142012590` (387) returns the AreaPathConfig object whose `+0x10` is the cfg path (`q[q[arg1+8]+0x18]` passed). Start point resolved from **BezierPath property (id 378, `0x17a`; type-id fn `0x140d01110` bytes `b8 7a 01 00 00 c3`)** on the object owning the spline: `0x140d01a10` gets BezierPath settings via `0x142011c90(q[BezierPath+8]+0x18)`, reads `StartPositionDummyName` (`0x140232bd0(r1+0x18, ...)`), resolves that dummy on the owning object by name via `0x140c1c8c0(q[BezierPath+8], &pos, &name, 0, 0)` at `0x140d01a94`, returns position + orientation (`s_38`/`s_30`). `0x14f624960`: gets cfg string from `0x142012590(q[q[arg1+8]+0x18])+0x10`, gets owner VisualObject, its BezierPath by `vt3(378)`, resolves start dummy with `0x140d01a10`, stores start at `arg1+0x14..0x1c`, posts render command `0x141c587d0(renderQueue, participant, op=1, id=[arg1+0x50], cfgString, arg1+0x14, session)`. Data: mine building has dummy `mining_ground`; WorkAreaSlot side has `mining_mountain` and `BezierPath/StartPositionDummyName`; old lead that `mining_ground` is the **end** of the laid path is consistent with data but not finished in code (INFERRED).
- **(b) Steps and turn per piece — partly PROVEN, algorithm NOT FOUND.** `0x14f624720`: loads same cfg via `0x140ca5e10` at `0x14f62479c`; takes width/half-dimension scalar (`f[r2+0x3b0]`, fallback `f[q[r2+0x68]+0x14]`) and stores `f[arg1+0x4c] = v7 * 0.5`; stores owner model id at `q[arg1+0x58]` via `0x140231d10`/`0x14026b970`; sets `w[arg1+0x54]` from `0x14026e040`. `0x14f6266b0`: updates flags (`+0x44` bits from byte `+0x10` and `+0xa4`) and sends path data to render system: `0x141c58a30(..., 4, id)`, `0x14f8eb540(..., id, &s_38)`, `0x141c58e60(..., id, flags, -1)`, `0x14f8ea5c0(..., id, BezierPath+0x10)` at `0x14f626999`. `0x14f8ea5c0` reads BezierPath points: vector begin/end `q[arg4+8]..q[arg4+0x10]`, stride 60 B (`0x3c`), count capped at **30** (`if t4 <= 30 else 30` at `0x14f8ea618`); writes 12-B points `(p[i].x-p[0].x, p[i].y-p[0].y, p[i].z-p[0].z)` into buffer plus scalar `f[arg4+0x20]`; sends chunk commands `vt6(73)` (`0x49`), `vt7(4,arg3)`, `vt7(4,n)`, `vt7(n*12,buf)`, `vt7(4,scalar)`, `vt8(1)`; fallback builder `0x141c55260`. Actual spacing/step and per-piece rotation along points sit in render-side command/visual handlers (`0x141c587d0`/`0x141c5f6a0`, `0x141c58a30`/`0x141c58d40`/`0x141c58ad0`, vt7 chunks) — not decoded (follow-up running).
- **(c) What an object shows alone, without a work area — partly PROVEN.** `0x140de34c0` (slot 4): calls `0x14f624960(arg1,arg2)`, `0x14f624720(arg1)`, then compares byte `b[arg1+0x10]` with `(i[q[arg1+8]+0x58] >> 5) & 1`; if changed stores it and calls `0x14f6266b0`. `0x140c1d0c0` raw at `0x140c1d110`: `48 8b 07 ba 83 01 00 00 41 b0 01 48 8b cf ff 50 18 ... 38 58 10 74 0b 48 8b c8 88 58 10 e8 cb 68 1c 00` — calls `vt3(387)`, writes byte `prop+0x10`, calls `0x140de3a00` (-> `0x14f6266b0`). `0x14026d190` (`0x14026d680..0x14026d6d3`): gets `vt3(387)`, calls `0x140de3720` (-> `0x14f624960`), `0x140de3560` (-> `0x14f624720`), calls `0x140de3660(r21,0)`, compares `b[r21+0x10]` with `(i[q[r21+8]+0x58] >> 5) & 1`, calls `0x140de3a00`. `0x140de3660` is gated first by `(b[q[arg1+8]+0x58] & 1) == 0` (nothing happens); reads template/owner `q[arg1+8]+0x18` -> `0x142012590` -> `q[v2+0x10]`; if nonzero calls `0x140de3500(arg1)` (id at `+0x54`), then either `0x140bf6f10(r2, q[arg1+0x58])` when arg2 != 0 or, when `b[arg1+0xa4] == 0`, `0x140bf5eb0(r2, q[arg1+0x58])` (the latter copies the owner BezierPath and reads `r6.vt3(387)+0x4c`, writes to `t12+0xd0`). `0x14f6266b0`: flag word `+0x44` sets/clears `0x80000` and `0x40` from `b[arg1+0x10]` and `b[arg1+0xa4]`; uses `(i[parent+0x58] >> 5) & 1` unless `(b[parent+0x58] & 0x21) != 0`, else global `0x1402b2560()+0x48`. Data corroborates a standalone rule: `117742` carries `WorkAreaStayVisibleWithoutSnapPartner=1`; mining slots `1000253`/`100419` do not. Exact rendered result when alone is still open.
- **UNKNOWN / left over (job 82):** render-side step/turn math along BezierPath points; standalone visibility/render branch details (`WorkAreaStayVisibleWithoutSnapPartner` reader and effect); end dummy (`mining_ground`) inferred only.

> **Read again by `checks` in today's exe, 2026-12-28.** Confirmed: 0x140cf1bb0 (the dummy, the number at `+0x4c`), 0x140cea2c0, 0x140cf2070 and their
> callers' places. **WRONG: "requires (b & 0x11) == 0x11".** 0x140cea34a leaves when neither bit is set: one of the two is enough.
> **WRONG: "anchor/box centre"** without the dummy: it is the place of the object (0x14106c3d0, see job 86 in sound.md).
> **New, PROVEN: the flag stands only in war.** 0x140cf1bb0 asks 0x140ceb8c0, and that 0x140ceba90: without byte `+0x230` of the owner's entry for the
> area there is no flag (0x140cebae1). `DisableOnIslandWar` asks the same byte (0x140d56b95). The number of `w[+0x3e]` must be below `w[+0x40]` too
> (0x140cebb49), and `w[+0x10]` of the Attackable settings must be 2 (0x140cebb67).
> Not read again: 0x140cedbc0, 0x14f5d7030 and the two events. The counts agree with those of `files` (97 first files).

**Job 82 additions (own check, 2026-12-27):** Slot reader `0x1420d13f0` reads `WorkAreaStayVisibleWithoutSnapPartner` into byte `[r13+0x29]` via `0x140077d90` (`1800 about WorkAreaStayVisibleWithoutSnapPartner`: element once in assets.xml/assetspc, properties-toolone line 9892; asset data 117742 carries it =1, mining slots 1000253/100419 do not). BezierPath value reader `0x14fb9ea80` reads `StartPositionDummyName` into `[rbx+0x18]` via `0x1420a1410` (presence `0x14008cbc0`) and `TransformOnlyStartPoint` into byte `[rbx+0x11]` via `0x140077d90` (assets.xml 5 times; templates WorkAreaSlot/WorkAreaRiverSlot lines 7572/7602); the island curve data (`1000253` = 995 curves, `100419` = 977 on the water map; BezierPath points are island curve data, not the slot cfg) feeds `0x14f8ea5c0`.

**Job 82 follow-up: step/turn along the BezierPath and standalone record (2026-12-27, installed exe `short`/`code`; addresses verified raw at `0x141ed7c0e`, `0x141ed96f5..0x141ed9733`, `0x140de36d2..0x140de36f5`, `0x1420d1624..0x1420d162e`).**

- **(b) Path visual chain and step/turn math — PROVEN from `short` formulas (instruction addresses; raw `code` verified at key points).** Command **73 (`0x49`)** from `0x14f8ea5c0` is dispatched by `CRenderInterface::ProcessCommands 0x141c46150` (`case 73` at `0x141c48afb` -> `0x141c55260` at `0x141c48bdf`); `0x141c55260` finds the render object `t3` by id in `[arg1+0x178]`, checks flag byte `[arg1+0x190]` (`0x141c552cd..0x141c552d6`), and if `[t3+0x48]&1` (`0x141c552ed`) gets model record `r2=0x141cbfb90(t3,2,0)` (`0x141c55311`), lazily allocates 1032 B path mesh `r2+0xb0` (`0x141c55373 0x1443d5968(1032)`, ctor `0x141ed3620`, vtable `0x145206470` at `0x141c5538f`, subobject vtable `0x1450fd6d0` at `+0x380` `0x141c553a4`, reset `0x141fb5b10` at `0x141c553c2`), and calls **`0x141ed7b30(r2+0xb0, q[q[q[r2+0x10]+0xd0]+0x38], count, points, scalar)` at `0x141c5545b`**; bounds `0x141cad850` at `0x141c554b2`. `0x141ed7b30` resets curve `+0x380` (`0x141ed7b60`), stores scalar `f[+0x3a0]` (`0x141ed7b6e`), adds `arg3` points of 12 B via `0x141fb5c30` (`0x141ed7bf6`), **tessellates `0x141fb6420(curve,0)` at `0x141ed7c0e`** (`33 D2 xor edx,edx; 48 8D 8E 80 03 00 00 lea rcx,[rsi+380h]; E8 0D E8 0D 00 call 0x141fb6420`), builds mesh `0x141ed7cf0(this, modelConfig)` at `0x141ed7c6a`, bounds `0x14239bd60` (`0x141ed7c89`), slots `0x141ed45d0`/`0x141ed4e60`/`0x141ed5020`, LOD `0x141ed3850`. BezierCurve (`+0x380`) defaults `0x141fb5b10`: `+0x20=0.16666667`, `+0x24=0.1`, `+0x28=0.001`, `+0x2c=0`, `+0x30=0xffff00ff`, `+0x5c/+0x60/+0x64=1.0`, `+0x68=0` (total length) -> `f[this+0x3e8]` is curve length; samples vector `+0x38..+0x40`, 24-B samples (`0x141fb69f0`): distance +0, position +4/+8/+0xc. Arc-length parameterization: `eval_position 0x141fb69f0` (`0x141fb6a71`) uses `s = clamp(t,0,1)*f[curve+0x68]`, binary search `0x141fb7180`, linear interpolation; `eval_direction 0x141fb6b50` (`0x141fb6c25`) same and normalized `(p2-p1)/|p2-p1|` (`0x141fb6d55`). **Stepping (`0x141ed7cf0`):** model segments = `arg2+0x60..0x68`, mesh `+0x20..+0x28`, vertex count `+0x44`, index count `+0x48`, vertex bytes `+0x50`, indices `+0x58`; segment bounds `0x14239c0c0` (`0x141ed7f3f`, `0x141ed8052`, `0x141ed8195`); reference length `v48 = floor(extent*100)/100` of selected segment `s_19c` (bounds loop `0x141ed7e60..0x141ed8009`, picks largest; exact component unclear); piece length `f4/100 = floor(extent*100)/100` per segment (`0x141ed81bd`); total `L = f[arg1+0x3e8]`. **"ramp_" segments** (`0x14520e304 = 72 61 6d 70 5f 00`, `home_20` at `0x141ed80c6`/`0x141ed815e`): 2 copies (`s_188=2`), `v74 = 1` if `L >= 2*v48` else `L/(2*v48)`, placed at base distance 0 and `L - v74*v48` (`0x141ed86ac`, `0x141ed8748`). **Normal segments:** if `2*v48 >= L` -> 0 copies; else `t7 = max((L-2*v48)/(f4/100),1)`, `N=int(t7)`; if piece > remaining `v74=remaining/pieceLen`, else `v74=(t7-floor(t7))/N + 1` (`0x141ed81fa..0x141ed8271`); copies at base distance `d0 = v48` (or 0 if no selected segment) and step **`v74*(f4/100)`** (`0x141ed8758..0x141ed8812`) — N copies evenly distributed, stretched to fill `L-2*v48` between the end margins. **Per-vertex bend/turn (`0x141ed92d0` called per copy at `0x141ed86ac`/`0x141ed8748`/`0x141ed87ff`):** per vertex position read `0x141ed8ca0`, then `t25 = arg8*v6 + arg7`, `t26 = clamp(t25 / f[this+0x3e8], 0, 1)` **[Job 197, WRONG incomplete, 2026-12-29: arguments adjusted first: +0.003 on arg8 (`0x141ed932b..9333`), -0.0015 on arg7 (`0x141ed93a5..93ad`), and v6 = x-min.x; station = (arg8+0.003)*(x-min.x)+(arg7-0.0015); see "Job 197".]** (`0x141ed96f5 maxss/minss`, `0x141ed96fd`); `eval_direction(curve,&s_f0,t26)` at `0x141ed9700 E8 4B D4 0D 00 call 0x141fb6b50`; `eval_position(curve,&s_108,t26)` at `0x141ed971b E8 D0 D2 0D 00 call 0x141fb69f0`; yaw `f3 = 0x14499a608(s_e8, s_f0)` at `0x141ed972a E8 D9 0E AC 02 call 0x14499a608`, wrapped `[0,2π)` via `0x144b9bb0c` (`0x141ed9733`, fmodf, `6.28318548`), `sinf((v9^sign)*0.5)` `0x141ed9783`, `cosf(v9*0.5)` `0x141ed97a5`, quaternion-style rotation about Y applied to vertex offset then curve position added (`t48=...+s_108`, `t49=...+(s_104+v8)`, `t50=...+s_100` at `0x141ed9902..0x141ed990f`); bounds updated `0x141ed9916..0x141ed995e`; result written by `0x141ed8f70` at `0x141ed9974`; up to 3 extra vertex-attribute streams rotated same way (`0x141ed9995..0x141eda1c2`). Optional branch `u8(arg19)!=0` (`0x141ed9485..0x141ed96c3`) does extra angle-space rebuild with `sin/cos(±1.57079637)` (possible ramp/curve wrap) — not decoded. [solved 2026-12-28 (job 87): `arg19=1` only for the second ramp; mirrors x (`max.x - x`), negates z, keeps y] Buffer output size `vertexCount*copies*stride` (`0x141ed859a..`, stride `0x144289870(seg+0x20)`), copy via `0x1443d82b0` (`0x141ed943f`), offset `[arg3] += vcount*stride` (`0x141ed9320`). `f[this+0x3a0]` stored at `0x141ed7b6e` not read in `0x141ed7cf0` (consumer UNKNOWN); index remapping (`+0x58`) not seen; [job 87: indices are copied per piece by `0x141eda280`, adding the vertex base offset; see below] exact yaw formula inside `0x14499a608` INFERRED (tool hint `atan2(z1-z0,x1-x0)`) [confirmed 2026-12-28 (job 87): `yaw = atan2(dir.z, dir.x)`, PROVEN by running `0x14499a608`]; which bounds component is `v48` unknown. [solved 2026-12-28 (job 87): `v48 = floor((|min.x|+|max.x|)*100)/100` of the longest mesh before the first, whose name begins with `ramp_`; 0 if there is none]
  - **confirmed 2026-12-27** (checks, read again in the installed exe): the pieces follow the curve by its length, each corner of a piece is set on the curve and turned by atan2(dz, dx) there (`0x141ed9700..0x141ed97a5`); at most 30 points, each less the first one (`0x14f8ea618..0x14f8ea6a0`).
  - **2026-12-27, "exact component unclear" is found:** the length of a piece is |smallest x| + |largest x| of the mesh, cut to hundredths (`0x141ed8195..0x141ed81bd`). `s_19c` is the longest mesh whose name begins with `ramp_`, and only such a one **[Job 197, confirmed 2026-12-29; comparison uses abs masks on both bounds `0x141ed7f8a`; see "Job 197".]** (`0x141ed7ee8`, `0x141ed7f8a`); v48 is its length, and 0 when there is none (`0x141ed8041`).
  - In short, for a mesh that is no ramp, total length L, piece length p: rest = L - 2 * v48; no piece when there is a ramp and 2 * v48 >= L; n = the whole number of max(rest / p, 1); each piece stretched to rest / n, the first one at v48 (`0x141ed820d..0x141ed8293`, `0x141ed875d..0x141ed8812`). A ramp stands at both ends, shortened when L < 2 * v48.
- **(c) Standalone / no work area — flows PROVEN, rendered result still UNKNOWN.** `WorkAreaStayVisibleWithoutSnapPartner`: slot reader `0x1420d13f0` line `0x1420d162e 0x140077d90(v1, "WorkAreaStayVisibleWithoutSnapPartner"@0x1452b7b40, arg1+0x29, 0)` (`0x1420d1624 lea rdx,[0x1452b7b40]`, `lea r8,[r13+29h]`) -> settings byte `+0x29`, default 0/false; siblings `WorkAreaSupportsLogistic` +0x28 (`0x1420d1618`), `WorkAreaPathSnapDummy` string +0x20 (`0x1420d1602`), `SlotType` +0x12, `WorkArea` +0x14, `AutoChangeVariation` +0x18, `HighlightOnSelection` +0x19, `SlotCategoryName` +0x1c. `0x140de34c0` calls `0x14f624960(arg1,arg2)` (`0x140de34c9`), `0x14f624720(arg1)` (`0x140de34d1`), compares `b[arg1+0x10]` with `(i[q[arg1+8]+0x58] >> 5) & 1` (`0x140de34e6`), if changed stores and calls `0x14f6266b0(arg1)` (`0x140de34ee`). `0x14f6266b0` sets flag word `+0x44`: bit `0x80000` from `b[+0x10]`, bit `0x40` from `b[+0xa4]`; uses `(i[parent+0x58]>>5)&1` unless `(b[parent+0x58]&0x21)!=0` then `0x1402b2560()+0x48`; sends cmd 72 `0x141c58a30(...,4,id)`, `0x14f8eb540` (`0x141c58d40`), cmd 0x4f `0x141c58e60(...,id,flags,-1)`, cmd 73 `0x14f8ea5c0(...,id,BezierPath+0x10)` at `0x14f626999`; render-side effect of flag bits 0x80000/0x40 NOT traced. `0x140de3660` (178 B): `0x140de3682 (b[q[arg1+8]+0x58] & 1)==0` returns immediately; gets WorkAreaPath 387 from `q[arg1+8]+0x18`, requires cfg string non-null/non-empty (`0x140de36a2/36a8`); saves/clears thread-local `q[q:thread[88]]+0x1570` (`0x140de36c2..36c8`, restored `0x140de36fb`); `r2=0x140de3500(arg1)` at `0x140de36c8`, return if 0; **if `arg2 != 0` -> `0x140bf6f10(r2, q[arg1+0x58])` at `0x140de36de E8 2D 38 E1 FF`**; **else (`arg2 == 0`, standalone) and `b[arg1+0xa4] == 0` -> `0x140bf5eb0(r2, q[arg1+0x58])` at `0x140de36f5 E8 B6 27 E1 FF`**; if `b[arg1+0xa4] != 0` nothing (`0x140de36e5..0x140de36ec`). Callers: `0x14026d190` at `0x14026d6b7` calls `(r21,0)`; `0x140931650` at `0x140931659` calls `(q[arg2],0)`; `0x140de3400` at `0x140de3430` calls `(arg1,1)`; `0x1410664a0` at `0x141066b64` calls `(r13,u8(v40))`. `0x140de3500` (87 B): needs `w[arg1+0x54]` nonzero, `(b[arg1+0x54]&0x3f)!=0`, `w[arg1+0x54] >= 8192` (`0x140de351e`), `0x1408f4ee0()`, `0x1408f6e40(rcx, w[+0x54])` (`0x140de3529`), requires `q[r1+0x98]`, returns `0x140ed8b60(q[r1+0x98], i[q[r1+0x98]+0xac])` (`0x140de354a`). `0x140bf6f10` (1152 B, remove): FNV-1a hash of 64-bit owner id (`0xcbf29ce484222325`/`0x100000001b3`), looks up table `arg1+0xc0/+0xd8`, compares 64-bit keys (`0x140bf7033`), removes matching entries from `arg1+0xa8` lists, calls `0x140bf7840` per child and `0x140c32770(t17+0x18)` (`0x140bf7347`), frees entry `0x1443d6500`, decrements `q[arg1+0xb8]` (numbers 1 and 1300 `0x14550df2c`). `0x140bf5eb0` (905 B, create record when alone): if no live entry for owner id -> `0x140885340()` / `0x14088a570(manager, arg2, 1)` (`0x140bf600e`) owner object by GUID; `r3 = owner.vt3(378,1)` BezierPath (`0x140bf602e`), return silently if 0; `0x140231d10`/`0x14026b970` resolve owner; `r6=0x14088a570(...,33)` (`0x140bf6081`); `0x1408f4ee0()` session, table `+0x38`, `+0x68cc8` entries count `+0x68d90`, stride 0x14, matched by `i[entry]==i[r6+8]` (`0x140bf60d3..60e3`), entry has 4 floats `t11` + int at +0x10 (`s_30`); inserts record via `0x140c2d120(arg1+0xa8,&s_40,&home_10)` (`0x140bf610b`; resets BezierCurve at `rec+0x20` via `0x141fb5b10` at `0x140c2d20d`); copies owner BezierPath settings **`0x140bf6240(rec+0x20, r3+0x10)` at `0x140bf611a`**; rec bounds `+0xb8..+0xd4` from BezierPath `f[r3+0x60..0x74]` ± constants **3.0 (`0x14550db48`) / 4.0 (`0x14550dbec`)** (`0x140bf6176..0x140bf61ae`); `rec+0xa8 = int(f[r3+0x78]/t11.z)*1000` (`0x140bf61d6`), `rec+0xb0 = int(f[r3+0x78]/t11.w)*1000` (`0x140bf61f2`); `i[rec+0x18]=i[r6+8]` (`0x140bf61ff`); `r9=r6.vt3(387,1)` (`0x140bf6205`); if nonzero `i[rec+0xd0]=i[r9+0x4c]` (`0x140bf621a`) = width/2 from cfg (`0x14f624720`). What is shown vs hidden when alone: with no snap partner (`arg2=0`) and `b[+0xa4]==0`, `0x140bf5eb0` attaches a BezierPath-following record to `r2` (copied BezierCurve, bounds from BezierPath, two durations from `f[BezierPath+0x78]/speeds`, width from WorkAreaPath `+0x4c`); when a partner exists (`arg2!=0`) `0x140bf6f10` removes it. **Consumer/rendering of that record (`r2` type, readers of `+0xa8/+0xb0/+0xb8..+0xd4/+0xd0`) and writer of `b[arg1+0xa4]` were NOT traced -> actual visible difference and whether `+0xa4` is StayVisible or its negation remain UNKNOWN.**
  - **2026-12-27, for our program:** the curve belongs to the place on the island (`BezierPath`). An object that is looked at alone has none, so there is no rail to draw for it (INFERRED: that no curve is made without an island was not followed); the report should say so.
- **Job 82 left over:** render handler of cmd 0x4f flags; hash-table record consumer in `0x140bf5eb0`; writer of property-instance `+0xa4`; use of `f[this+0x3a0]`; index buffer handling in `0x141ed92d0`; exact `arg19` trig branch and exact yaw formula inside `0x14499a608`; which bounds component defines reference length `v48` in `0x141ed7cf0`; end dummy (`mining_ground`) inferred only; actual standalone visible result unknown.

### Job 87: the mine rails, the rest of job 82 — from the fields to the places and turns of the pieces, the no-partner case, and which cfg each piece is (2026-12-28, installed Anno 1800 exe raw `code`/`short`/`run` + shipped files)

- **(a) From `WorkAreaPath/AreaPathConfig` to places and turns of the pieces (PROVEN; instructions).**
  - **Start point and render object `0x14f624960`:** reads AreaPathConfig cfg string via property 387 getter `0x142012590` (`q[obj+0x10]`), owner visual object (`q[q[arg1+8]+0x28]` GUID via `0x14026b970`/`0x14088a570(...,1)`), owner **BezierPath property (378)** (`vt3(378,1)`), resolves `StartPositionDummyName` on the owner with `0x140d01a10` (`0x140d01a23 mov rax,[rcx+8]; mov rcx,[rax+18h]; call 0x142011c90`; `0x140d01a42 call 0x140232bd0`; `0x140d01a94 call 0x140c1c8c0` dummy lookup; copies 12-B dummy xyz at `0x140d01aa3..ab7`). `0x14f624960` stores start at instance `+0x14..+0x1f`, identity quat at `+0x20..+0x2f`, scale `1.0f` at `+0x30`, `-1` colour at `+0x38/+0x40`, flags `+0x44`, and posts **cmd 0x45** (`0x141c587d0 -> 0x141c5f6a0`) with cfg string and 56-B block; `0x141c5f6a0` (`0x140051850`, `0x141e5d7f0 -> 0x141e570d0/0x141e571b0` creates render object from that cfg) and `0x141c43170` copies the block into visual state at `+0x78` (`0x141c43189/191/19c/1a8` movups/movsd): world placement = start dummy position, identity quat, scale 1, colour white, state+0x30 = `i[instance+0x44]`. Later cmd 0x4c/76 (`0x14f6266b0` at `0x14f6268a3 -> 0x14f8eb540 -> 0x141c5fa90 -> 0x14f8fa5e0`) writes the anchor xyz again into render object `+0x78..+0x80` (`0x14f8fa647/64f`).
  - **Curve to the renderer (`0x14f8ea5c0`, called at `0x14f626999` with `BezierPath+0x10`):** count = `(q[arg4+0x10]-q[arg4+8])/60` (60-B points), capped at **30** (`0x14f8ea618..62f`); writes `p[i]-p[0]` as 12-B floats (`0x14f8ea683..6a0`); scalar `f[arg4+0x20]` = BezierCurve `+0x20` at BezierPath+0x10, default `0x3e2aaaab` = 1/6 (`0x141fb5b10`, read `0x14f8ea6ac`); sends **cmd 73** (`vt6(0x49)`) + id + count + points + scalar + flush.
  - **Render side:** ProcessCommands `0x141c46150` case 73 at `0x141c48afb -> 0x141c55260` at `0x141c48bdf`; `0x141c55260` gets render object `t3` by id, model part `r2=0x141cbfb90(t3,2,0)` (`0x141c55311`), allocs path mesh `r2+0xb0` (1032 B, ctor `0x141ed3620`, vtable `0x145206470`, BezierCurve subobject `+0x380` vtable `0x1450fd6d0`, reset `0x141fb5b10`), calls `0x141ed7b30(r2+0xb0, q[q[q[r2+0x10]+0xd0]+0x38], n, points, scalar)` at `0x141c5545b`. `0x141ed7b30`: resets curve `+0x380`, stores scalar `f[this+0x3a0]=arg5` (`0x141ed7b6e`), adds points `0x141fb5c30(curve, point, zeros...)` at `0x141ed7bf6` (point record 60 B; position only), tessellates `0x141fb6420(curve,0)` at `0x141ed7c0e`, builds mesh `0x141ed7cf0(this, modelData)` at `0x141ed7c6a`. `0x141fb6420`: per point `0x141fb5e80` tangents, per segment `0x141fb71d0` subdivide, open curve (`arg2=0` stored `+0x2c`), 24-B samples `+0x38..+0x40` (distance +0, pos +4/+8/+0xC), total length curve `+0x68` = `f[this+0x3e8]`. `eval_position 0x141fb69f0` = clamp(t,0,1)*f[curve+0x68] with binary search `0x141fb7180`/sample lookup `0x141fb7000`/`0x141fb70c0`, linear interpolation; `eval_direction 0x141fb6b50` = normalized `(p2-p1)`. `0x14239c0c0` = vertex min/max xyz (arg2 min, arg3 max; init ±FLT_MAX `0x14239c0f4..117`).
  - **Mesh placement and tiling (`0x141ed7cf0`, raw + formulas):**
    1. **Ramp reference:** scan segments `q[arg2+0x60]..q[arg2+0x68]`; only those whose name starts with `"ramp_"` (`0x14520e304`; check `0x141ed7ee8`/`0x141ed8140..8167`) are considered; pick largest `max+min` bounds sum **[Job 197, clarified 2026-12-29: comparison uses abs masks on both bounds = largest x-extent |min.x|+|max.x| (`0x141ed7f8a`); same quantity as v48; see "Job 197".]** (`0x141ed7f3f..7f8f`), index `s_19c` or `-1`. `v48 = floor((|min.x|+|max.x|)*100)/100` of that segment else 0 (`0x141ed8041..8080`: `andps` sign mask `0x141ed805c/8065`, `*100` `0x141ed806d`, `floorf 0x144c0af48` `0x141ed8072`, `/100` `0x141ed807b`). This is the ramp stride / ordinary-piece margin; 0 when no ramp.
    2. **Piece length:** per segment `f4 = floor((|min.x|+|max.x|)*100)` (`0x141ed8195..81bd`; abs mask `0x141ed81a7/81b0`; `call 0x144c0af48` at `0x141ed81bd`), so `p = f4/100` m (cut down to 0.01). `L = f[this+0x3e8]`.
    3. **Ramp segment:** always 2 copies (`s_188=2`): at distance 0 and `L - v74*v48`, with `v74 = 1` if `L >= 2*v48` else `L/(2*v48)` (`0x141ed81cd..8208`, `0x141ed86ac`, `0x141ed8748`).
    4. **Non-ramp segment:** if a ramp exists and `2*v48 >= L` → 0 copies (`0x141ed8228..822e`); else `rest = L-2*v48` (or `L` if no ramp), `t7 = max(rest/p, 1)`, `n = int(t7)`; if `p > rest` → `v74 = rest/p`, else `v74 = (t7-floor(t7))/n + 1` (`0x141ed8236..8271`). Copies at `d0 = (s_19c>=0 ? v48 : 0) + k * v74 * p`, `k=0..n-1` (`0x141ed875d..8812`; `0x141ed880a addss xmm6,xmm7` step `v74*p`), so `n*step = rest`: evenly stretched between margins.
    5. **Per-vertex bend/turn `0x141ed92d0` (called at `0x141ed86ac/8748/87ff`):** **[Job 197, confirmed/refined 2026-12-29: arg19=1 second ramp mirrors x'=(|max.x|+|min.x|)-(x-min.x), z'=-z, y'=y; world rotation formula confirmed; see "Job 197".]** 19th arg `[rbp+110h]` = 0 for first/ordinary copies (`0x141ed862c`, `0x141ed8780`), **1 only for the second ramp** (`0x141ed86d3`). Vertex `(x,y,z)` read `0x141ed8ca0`. Normal (`arg19=0`): `x'=x-min.x`, `z'=z`, `y'=y`. Second ramp (`arg19=1`, `0x141ed9459` non-zero): with `sin(-π/2)`/`cos(π/2)` (`0x14550e1e4`, `0x14550d938`) and `|max.x|+|min.x|`: `x' = (|max.x|+|min.x|) - (x-min.x)` (= `max.x - x` symmetric), `z' = -z`, `y' = y` (reversed end-for-end). Effective distance: `0x141ed932b movss xmm0,[rbp+0B8h]; addss xmm0,[0x14550d47c]` (+**0.003** on factor arg8) and `0x141ed93a5 movss xmm0,[rbp+0B0h]; subss xmm0,[0x14550d464]` (−**0.0015** on start distance arg7); `t25 = (arg8+0.003)*(x'-min.x) + (arg7-0.0015)`, `t26 = clamp(t25/L, 0, 1)` (`0x141ed96ca..96fd`: mulss, addss, divss `[rax+3E8h]`, maxss 0, minss 1). `eval_direction(curve,&s_f0,t26)` at `0x141ed9700`; `eval_position(curve,&s_108,t26)` at `0x141ed971b`. **Yaw:** `0x141ed9720 movss xmm1,[rbp-78h]` (dir.x), `0x141ed9725 movss xmm0,[rbp-70h]` (dir.z), `0x141ed972a call 0x14499a608`; `run 0x14499a608 xmm0=1,0,0,-1 xmm1=0,1,0,0` → `π/2,0,0,-π/2` → **return = atan2(xmm0,xmm1)**, so **`yaw = atan2(dir.z, dir.x)`**; wrapped `[0,2π)` via `fmodf 0x144b9bb0c(yaw,6.28318548)` at `0x141ed9733` plus `+2π` if negative / `2π→0` (`0x141ed973f..974e`). **Turn/placement:** `f5=sinf(-yaw/2)`, `f6=cosf(yaw/2)` (`0x141ed9774..97a5`, 0.5 at `0x14550d700`, sign flip via `xorps` `-0` at `0x14550f8c0`), then `world.x = pos.x - sin(yaw)*z'`, `world.y = pos.y + y'`, `world.z = pos.z + cos(yaw)*z'` (`0x141ed9902/9908/990f`; short: `pos.x - 2sc z'`, `pos.y + y'`, `pos.z + (c²-s²) z'`). So **local X is the arc station** (each vertex gets its own curve position/yaw), **local Z lateral** rotated `+z' → (-sin yaw, 0, cos yaw)`, **local Y up**; long axis follows tangent `(cos yaw,0,sin yaw)`. Bounds updated `0x141ed9916..995e`; result written `0x141ed8f70` (`0x141ed9974`); up to 3 extra attribute streams rotated with same quaternion (`0x141ed9995..0x141eda1c2`). Index buffer per copy via `0x141eda280` (copies mesh indices `q[mesh+0x58]`, count `i[mesh+0x48]`, adds vertex base offset; ramps `0x141ed891d/8962`, normal `0x141ed89bc`), size from stride table `0x1454daf50 + indexSize*4`; vertex bytes = `vertexCount*copies*stride` (`0x141ed8582..8600`), buffers allocated `0x141ed8a20`/copied `0x141ed8a32`.
    6. **`f[this+0x3a0]`:** just BezierPath curve scalar `f[BezierPath+0x30] = curve+0x20` (default 1/6); written `0x141ed7b6e`, `field 0x3a0 --in 0x141ed0000 0x141ee0000` finds only that write plus unrelated stack slot in `0x141edd3f0`; not read in `0x141ed7cf0`/`0x141ed92d0`/`0x141fb5c30`/`0x141fb6420` → consumer NOT FOUND (likely unused/dead; global absence not proven).
  - **Checks' correction confirmed:** rail long = local X 2.004 m aligned to tangent, wide = local Z 0.524 m, Y up with supports down -Y; old "extends along -Y / 2.399 long" WRONG.
- **(b) What is drawn where a piece has no partner (PROVEN for render object/flags; separate manager track partly).**
  - **Partner bit/flags:** `0x140de34c0` compares `b[instance+0x10]` with `(i[q[arg1+8]+0x58]>>5)&1` (`0x140de34e6`), on change calls `0x14f6266b0`. `0x14f626799` sets `i[arg1+0x44] = (b[+0xa4]? ...|0x40 : ...) | (b[+0x10]?0x80000:0)` (bit `0x80000` from `b[+0x10]`, bit `0x40` from `b[+0xa4]`). `0x14f6266b0` sends cmd 72 twice (`0x141c58a30(...,4,id)` and `(...,1,id)`), cmd 76 (`0x14f8eb540`), **cmd 79/0x4f** (`0x141c58e60(...,id,flags,-1)`) and cmd 73 (`0x14f8ea5c0`).
  - **Cmd 79 `0x141c48ecd -> 0x141c5fc40` = SetFlags(id, flags, mask -1):** `0x141c5fc88 mov edi,[rbx+0A8h]; 0x141c5fc8e not eax; 0x141c5fc90 and eax,edi; 0x141c5fc92 and r8d,r9d; 0x141c5fc95 or eax,r8d; 0x141c5fc9b mov [rbx+0A8h],eax` writes render-object state+0x30 flags (`visual+0xA8`); then tests group `0xE40E0` and clears bit 2 of `[q[obj+0x58]+0x70]` if toggled (`0x141c5fcae..cd1`).
  - **Rail/channel object** (`state+0x3c=0`, `state+0x24=0xFFFFFFFF` white, materials ShaderID 8 — `mining_rail_01.cfg` conveyor/conveyor2/material5 all 8, channel15 papermill 8 — so `ShaderID==6` mask `& 0xffe1805f` at `0x141caa895..8a0` does not apply): in `BuildInstanceData 0x141caa610`, `q[arg1+0xb0]` is the cmd-73 path mesh if present (else cfg's own rdm `q[q[+0x10]+0xd0]`, `0x141caa66d..683`); initial mode `+0x58 = 0x12` (`0x141caa620..`), visible byte `+0x54` bit0 = 0; since `state+0x3c=0` branch `0x141caa8f7 -> 0x141caaf09` always.
  - **No partner (`state+0x30` bit19 0x80000 clear, `b[+0x10]=0`):** `0x141caaf09` bit31 clear → `0x141caaf1a` bit19 clear → `0x141caaf31` 0x20 clear → `0x141caaf61` bit18 clear → `0x141caaf78..0x141cab001` bits 8..14 clear → `0x141cab001 or byte ptr [rdi+54h],1` (visible), mode stays 0x12; `0x141caacc4` checks `q[+0xb0]!=0 && bt 19` false → no override; **instance pushed to draw list** (`0x141cab29a test byte [rdi+54h],1; jne push; test byte [rdi+58h],1Fh; jne push`; push append `0x141cab2ba..c5`). So the rail path mesh is still drawn (same mode 0x12/visible) with no partner: cmd 73 is sent unconditionally whenever cfg string, owner BezierPath and id exist (not gated on 0x80000).
  - **Partner (bit19 set) + path mesh present:** `0x141caacd4..f3`: mode `0x12`, `b[+0x54]|=1`, and **colour alpha halved**: `mov ecx,esi; mov eax,esi; and eax,0FFFFFFh; shr ecx,1; and ecx,7F000000h; mov esi,ecx; or esi,eax` (`state+0x24` ARGB → RGB, A>>1; raw verified at `0x141caacd4..f3`); visible effect of alpha nibble in model colour pack INFERRED. If owner has no BezierPath or no cmd-73 points, render object keeps ordinary model (`q[q[+0x10]+0xd0]`, one cfg rdm piece) at the start dummy instead of path mesh (PROVEN fallback at `+0xb0`; single-piece look INFERRED).
  - **`b[+0xa4]` reader (PROVEN):** slot 19 of vtable `0x145116448` = `0x140de34a0`: `0x140de34a3 4C 8D 81 A4 00 00 00 lea r8,[rcx+0A4h]`, `0x140de34ad lea rdx,[0x145125810] ; "RuinState"`, `0x140de34b4 xor r9d,r9d`, `jmp 0x140099a40` (named bool reader, default false); ctor `0x140cdb03d b[t1+0xa4]=0`. `about RuinState`: no shipped asset sets an element `RuinState` (only datasets Name and two TakeoverBehaviour values) → in shipped data `b[+0xa4]=0`; runtime writer beyond reader NOT FOUND.
  - **`WorkAreaStayVisibleWithoutSnapPartner`:** read into slot settings `+0x29` (`0x1420d162e` via `0x140077d90`, tag `0x1452b7b40`; only asset 117742 =1); **consumer of `+0x29` NOT traced → UNKNOWN**.
  - **Separate standalone manager record (`0x140bf5eb0`) — NOT the rail mesh; own follow-up:** `0x140de3660` (raw at `0x140de3682`): owner gate `b[q[+8]+0x58]&1`; cfg string non-empty; `r2=0x140de3500(arg1)` (needs `w[+0x54]` bits0..5 nonzero and `>=8192`, resolves `0x1408f6e40(building,w[+0x54]) -> q[r1+0x98]` -> `0x140ed8b60(q[r1+0x98],i[+0xac])`, a per-area manager object); if `arg2!=0` -> `0x140bf6f10(r2,ownerGUID)` removes; else if `b[+0xa4]==0` -> `0x140bf5eb0(r2,ownerGUID)` creates. `0x140bf5eb0` (short): gets owner visual by GUID (`0x14088a570(...,1)`), owner BezierPath `vt3(378,1)` (return if 0), kind-33 object `r6=0x14088a570(manager,ownerHandle,33)` (`0x140bf6081`), looks up session table `[0x1408f4ee0()+0x38]+0x68cc8` (count `+0x68d90`, stride 0x14) by `i[r6+8]`, inserts 512-B record into `r2+0xa8`/hash `r2+0xc0` keyed by owner GUID (`0x140c2d120`), copies owner BezierPath curve `0x140bf6240(rec+0x20,r3+0x10)`, bounds `f[r3+0x60..0x74] ± 3/4` (`0x14550db48=3`, `0x14550dbec=4`), durations `rec+0xa8=int(f[r3+0x78]/t11.z)*1000` / `rec+0xb0=int(f[r3+0x78]/t11.w)*1000`, `i[rec+0x18]=i[r6+8]`, `rec+0xd0=i[WorkAreaPath387+0x4c]`. Own follow-up (short, 2026-12-28): its updater is **`0x140bf7b70`** (vtable `0x14510f1b0` slot 25): looks up the record in the same island table, computes `n = min(16, ceil(clamp(f[rec+0x90],0.3,1.5)*f[rec+0x88]/2.5))` (0.3 `0x14550d630`, 1.5 `0x14550d908`, 2.5 `0x14550dad0`), walks two child groups, spawns child objects of **type 22** via `0x140eff800(session,22,1)` at `0x140bf802d` (case 22 `0x140eff896..0x140eff9f7`, 96-B pool item, vtable `0x14519bc90`), sets `child+0x20=q[r10+0x28]`, `+0x28=r10`, `+0x40=i[rec+0x18]`, bounds/width/bit flags (`0x140bf8070..0x140bf8197`), spawns via `0x141888b90` (`0x140bf818c`), appends ids to group list (`0x14f533570` `0x140bf81dc`), removes obsolete; `0x14187bd20` (slot 4 of `0x14519bc90`) resolves owner BezierPath `0x14f7b3780(child)=owner.q[+0x28].vt3(378,1)+0x10`, matches owner type in session `+0x38` table `+0x68cc8`, sets `f[child+0x34]=speed/f[BezierPath+0x68]*0.1` and calls `0x14f7b4620` -> `0x140c070d0(q[child+0x10],...)` map-object transform and `0x140c0a290` state/LOD; `0x140bf6530`/`0x140bf7980`/`0x140bf7840` toggle/remove those children. Thus a lone work area spawns/moves up to 16 type-22 map objects in two child groups along the copied BezierPath; exact asset/model of type-22 object and final visual remain UNKNOWN. (Subagent had marked record consumer NOT FOUND; this own trace supplies `0x140bf7b70` etc. by `short`.)
- **(c) Which cfg each piece is (PROVEN).** Every piece is the **AreaPathConfig cfg itself** (`WorkAreaPath/AreaPathConfig` string `+0x10`): 10 mining work areas use `data/graphics/buildings/production/mining_01/mining_rail_01.cfg` (assets `1010542` Coal, `1010543` Iron, `1010545` Zinc, `1010546` Copper, `1010549` Gold Ore, `116031` Arctic Gold, `1309` Bauxite, `1354` SA Gas, `1389` SAOre01, `1391` SAOre02); 3 river WorkAreaRiverBuilding assets use `120274 river_colony02_01_workarea (Clay Harvester)` -> `data/dlc06/graphics/buildings/production/production_colony02_23/production_colony02_23_channel_01.cfg`, `120273 river_colony02_02_workarea (Paper Mill)` -> `.../production_colony02_15/production_colony02_15_channel_01.cfg`, `120271 river_colony02_03_workarea (Water Pump)` -> `data/dlc06/graphics/buildings/special/river_mine_colony_02/riverslot_waterpump_channel_01.cfg`; 2 WorkAreas have empty cfg (e.g. `100418` clay). Each is a MAIN config with one `MODEL`: `mining_rail_01.cfg` (8951 B, 189 lines; 3 materials `conveyor`/`conveyor2`/`material5`, all ShaderID 8; `FileName data\graphics\buildings\production\mining_01\rdm\mining_rail_01.rdm` 116093 B; sequences 1000/3000); `production_colony02_15_channel_01.cfg` one MODEL `production_colony02_15_channel_01_lod0.rdm`, material `papermill` ShaderID 8; `production_colony02_23_channel_01.cfg` one MODEL `production_colony02_23_channel_01_lod0.rdm` (materials `20 - Default`, `conveyor`); `riverslot_waterpump_channel_01.cfg` one MODEL `riverslot_waterpump_channel_01_lod0.rdm` (material `waterpump`). Cfg string goes in cmd 0x45 (`0x141c587d0`) to `0x141c5f6a0 -> 0x141e5d7f0(q[0x1462bc7e8],...)`, creating one render object `t3` for the whole path (per WorkAreaPath instance); `0x14f6266b0`/`0x14f624720` also load same cfg via `0x140ca5e10` to read width scalar `f[r2+0x3b0]` (fallback `f[q[r2+0x68]+0x14]`) -> `f[instance+0x4c]=v*0.5` (used as `rec+0xd0` and in `0x140bf5eb0`; where width is consumed in drawing not traced). In `0x141c55260` path mesh attaches to `r2=0x141cbfb90(t3,2,0)` (`r2+0xb0`) and `0x141ed7cf0` takes segments/materials from cfg's loaded MODEL `q[q[q[r2+0x10]+0xd0]+0x38]` (`arg2+0x60..0x68` segments, `+0x78..0x80` materials) — pieces use `mining_rail_01.rdm`'s own segments/materials/bounds; the BezierPath is not a cfg (only curve points `p[i]-p[0]` and `StartPositionDummyName`). Shipped `mining_rail_01.rdm` strings include `rail_01`, `rail_004`, `conveyor`, `conveyor2`, `material5`, **no `ramp_`** -> `s_19c=-1`, `v48=0`, no ramp copies; ordinary pieces `p = floor(2.004*100)/100 = 2.00 m` (x bounds `[-1.000,1.004]`); exact rdm segment count/names not parsed (UNKNOWN).
- **Old notes / leads marked:** AreaPathConfig reader `0x14212a8a0` (+0x10) and getter `0x142012590` confirmed by `short`; BezierPath reader `0x14fb9ea80`/StartPositionDummyName +0x18/TransformOnlyStartPoint +0x11 confirmed by `short`; chain `0x141c46150` case 73 -> `0x141c55260` -> `0x141ed7b30` -> `0x141ed7cf0` confirmed raw (`0x141c48bdf`, `0x141c5545b`, `0x141ed7c6a`); curve length `f[this+0x3e8]`, eval_position `0x141fb69f0`, eval_direction `0x141fb6b50` confirmed; yaw `0x14499a608` semantics `atan2(dir.z,dir.x)` PROVEN by `run`; per-vertex bend `0x141ed92d0` confirmed and second-ramp `arg19` branch decoded; piece length `floor((|min.x|+|max.x|)*100)/100` confirmed raw (`0x141ed8195..81bd`); old "2.399 long along -Y / extends along -Y" WRONG (long axis local X, Y up, Z lateral). `f[this+0x3a0]` use resolved as above. Old left-over list updated: cmd 0x4f handler = `0x141c5fc40`; writer of `+0xa4` = `RuinState` slot 19 `0x140de34a0` (shipped 0); `f[0x3a0]` no reader found; index buffer `0x141eda280`; `arg19` decoded; `v48` = x-extent of longest `ramp_` segment (0 if none); hash record consumer own follow-up `0x140bf7b70`/type-22 children.
- **UNKNOWN / not checked (job 87):** consumer/effect of `WorkAreaStayVisibleWithoutSnapPartner` `+0x29`; runtime writer(s) of `RuinState` `+0xa4` beyond XML reader; visible effect of alpha-halving branch in model colour pack; exact semantics of visual state `+0x54/+0x58` modes (0x12, 0xF...) and cmd 72 op4/1 (`0x141c55040 -> 0x141e5dc20/0x141e5ddb0`); spline tangent/subdivide inner math `0x141fb5e80`/`0x141fb71d0`; end dummy `mining_ground` still INFERRED from data only; exact asset/model class of type-22 children spawned by the standalone record and its final visible result; `0x141c5f6a0` creation args op/participant flags; rdm segment counts.

> **Read again by `checks` in today's exe, 2026-12-28.** Confirmed: the points `p[i]-p[0]`, at most 30 (0x14f8ea5c0); the length of a piece, their number
> and how they are stretched (0x141ed7cf0); the bend of each corner along the curve (0x141ed92d0) with +0.003 (0x141ed9333) and -0.0015
> (0x141ed93ad); the rail is drawn without bit 0x80000 too (0x141cab02b; the 0x141cab001 below is another state).
> The station of a corner is `(arg8+0.003)*(x-min.x) + (arg7-0.0015)`: min.x goes off once, not twice as the text below reads.
> **WRONG: "partner bit".** `b[+0x10]`, bit 0x80000, has nothing to do with a partner: 0x140c1d0c0 sets it on the body of the object (part 338) and on
> the rails together, called by 0x140b33f90, which tints the object red, green or yellow in pulses, and by 0x14026faf0, which makes an object anew.
> It is the half transparent look of something that is being placed (INFERRED from the tints); a rail that stands has it not. So (b) below answers
> nothing about partners; for our picture of an object alone: always drawn, never half transparent.
> Not read again: the ramp's second copy, the curve's own tangents, the 16 objects of type 22, the list of the files in (c).

## Job 95 (Anno 117): when the game shows who stands on a tower or a gate (`HidesElementsWhenOutOfCombat`) (2026-12-28, installed exe raw `code`/`short`; own piece + subagents)

- **Short answer.** `HidesElementsWhenOutOfCombat` (values byte `+0x40`, read by `0x14282abd0` at `0x14282b557..57c`, copied to the unit record byte `+0xac` at `0x1435981a9`) makes the element play event 98 `MilitaryHiddenIdle` while the unit's `CPropertyUnit+0x1e8` is 1 (**out of combat**), and normal/combat events 94/99/100/105 while it is 0. `CPropertyUnit+0x1e8` is set by the out-of-combat tick `0x1437f9150` (and by the bulk unit tick `0x1433cb5d0`, same formula `al = (0x143801a80(unit)==0 && i[area+0x220]==0) ? 1 : 0`): **out of combat only when the unit has no recent lost health (within `Health.BlockBuildActionsAfterAttackDuration`, shipped 15,000 ms) or own under-attack timer (within `UnitFeature.Combat.UnderAttackDuration`, shipped 20,000 ms) and its area is in invasion state "No Invasion"**. The second switch, `AlwaysHide` (item byte `+0x10`), is not the opposite: it gives the same hidden event 98 `MilitaryHiddenIdle` unconditionally (`0x1435c4f86..90`), before the dead check, so the element is always hidden, also in combat.
- **(a) Who reads the two switches, and which state is asked.**
  - **Reader of the values (`0x14282abd0`)**: reads `PreConfiguredElements` → vector `+0x10..+0x20`, `ElementCountHealthThresholds` `+0x28..+0x38`, and **`HidesElementsWhenOutOfCombat`** (`0x14282b557 lea rax,[0x14565ff60]`, length `0x1c`, output `lea r8,[r12+40h]`, `0x14282b57c call 0x140400350`) into byte `+0x40` of the values object (vtable `0x145669fd0`). *What it does:* parses the asset's per-unit actor settings. *Viewer use:* `rust/files/src/elements_117.rs` reads the tag as `hides` for the mount report; today it only tells the user "hidden out of combat" and shows the element. *Finds it again:* the wide text `HidesElementsWhenOutOfCombat` `0x14565ff60` (len 0x1c) and the call to `0x140400350`.
  - **Reader of the item (`0x14282a790`)**: per `Item` (0x18 B) reads `ElementAsset` (`+0x00`), `DummyName` (`+0x08`) and **`AlwaysHide`** (`0x14282a846 lea rax,[0x14565f6d8]`, length 10, `0x14282a856 call 0x140400350`) into byte `+0x10`. *What it does:* reads one entry of `PreConfiguredElements`. *Viewer use:* `elements_117.rs` (`AlwaysHide` → element not shown). *Finds it again:* the text `AlwaysHide` `0x14565f6d8`.
  - **Unit record and runtime selector:** `0x143597090` (called from `0x1430f8550`/`0x1430f9250`) builds 336-byte unit records; at `0x1435981a9 C6 87 AC 00 00 00 ...` it copies `b[values+0x40]` into `unitRec+0xac` (`0x1435981a9 mov byte ptr [rdi+0ACh],al`), stores item count at `+0x5d`, and if `unitRec+0xac != 0` calls `0x143598321 call 0x14fab0f00(..., 98)` (`0x1438c40e0` GlobalConfig asset 2001270 `SequenceEvents`, reader `0x14294bf00`) to start with event 98. Per-element selector **`0x1435c4f80`** (425 B, slot 0 of 4-slot table `0x145742c18`) decides the event for an element: `0x1435c4f86 80 B9 89 00 00 00 00 cmp byte [rcx+89h],0` / `0x1435c4f90 0F 85 88 01 00 00 jne 0x1435c511e` → **`0x1435c511e B8 62 00 00 00 mov eax,62h`** = 98 when `AlwaysHide` was stored into `elem+0x89` (`0x1435b1ddc movzx eax,[rbp+98h]` / `0x1435b1de3 mov [rsi+89h],al` in `0x1435b1820`); else `0x1435c4f96 cmp byte [rcx+88h],0` / `0x1435c4f9f mov eax,7Ah` = 122 `MilitaryDeath` if dead; else `0x1435c4faa mov rcx,[rcx+8]` / `0x1435c4fae cmp word [rcx+28h],0` / `0x1435c4fb5 call 0x14358f530` (unit record) / **`0x1435c4fba 80 B8 AC 00 00 00 00 cmp byte [rax+0ACh],0`** / `je 0x1435c4ff8` (flag off → turning/idle events); when set, `0x1435c4fc3 mov rax,[rbx+8]`, `0x1435c4fd4..df` calls `q[q[rax+0x20]].vt2(385,1)` (component **385 = `CPropertyUnit`**), `0x1435c4fe5 je` if null, **`0x1435c4feb 80 B8 E8 01 00 00 00 cmp byte [rax+1E8h],0`** / **`0x1435c4ff2 0F 85 26 01 00 00 jne 0x1435c511e`** → **event 98 when `CPropertyUnit+0x1e8 != 0`**; else `0x1435c4ff8..5118`: yaw delta >0.08 → 99, <-0.08 → 100, else `0x1435906a0` (`0x14fa9f2a0`) ? 105 : 94. **Who calls the selector:** `0x1437ff2f0` (448 B; called from `0x1435a5e79` in `0x1435a5c40` and `0x1435b0dd8` in `0x1435b0d20`, loops over the unit's elements) calls `arg3.vt15(arg3)` at `0x1437ff3ac` — slot 15 (`+0x78`) of the element record's vtable `0x145742ba0` = **`0x1435c4f80`** — and stores the returned event id in the 56-byte buffered element visual record at `word[t4+0x10]` inside the `CPropertyUnit` vector `+0x2c0..+0x2c8` (also copies element position/yaw etc.); the buffered visuals are then applied by `CPropertyUnit::ApplyBufferedElementVisuals 0x1438517c0` (called from `0x1437ff4b0` at `0x1437ff970`; `0x1437ff4b0` is called by the component loop `0x1433cb5d0` at `0x1433cb70d` and at the end of tick `0x1437f9150` at `0x1437f923c`). So the switch path is: `PreConfiguredElements` → values object (`0x14282abd0`, flag +0x40) + item (`0x14282a790`, AlwaysHide +0x10) → unit record `+0xac` (`0x143597090` at `0x1435981a9`) / element `+0x89` (`0x1435b1820` at `0x1435b1ddc/1de3`) → per-element event selector `0x1435c4f80` (element vtable `0x145742ba0` slot 15 `+0x78`, called by `0x1437ff2f0` at `0x1437ff3ac`) → event id in buffered visual record `+0x10` → `ApplyBufferedElementVisuals 0x1438517c0` plays the `Military*` event (98 `MilitaryHiddenIdle`, 122 `MilitaryDeath`, 94/99/100/105). *What the selector does:* picks which `Military*` sequence event an element plays; *viewer use:* `rust/files/src/elements_117.rs`/`mounts.rs` (today `hides` elements are shown anyway, report says so); *finds it again:* the tag text above, event table 98 `MilitaryHiddenIdle` (`0x14566dc00` via `0x1456723a0` in `0x145672090`), and the constants/bytes `0x62`, `0x7A`, property `181h`, byte `+0x1E8`, `+0xAC`.
  - **Which state `CPropertyUnit+0x1e8` asks (a):** tick **`0x1437f9150`** (method of `CPropertyUnit`, vtable `0x145728a58` slot 26 `+0xd0`; table slot `0x145728b28`): guards `q[0x1472e6608]` non-null/not 8 and `i[(q[0x1472e6608]-8)+0x44] != 0` (`0x1437f9179..197`), game object `q[rbx+8]` flag byte `+0xB4 & 1` (`0x1437f919d..a8`), obtains world via `0x140472030()` (`0x1437f91ae`, returns `q[session+0x288]`), looks up the **area** by `0x1432e39a0` (→ `0x14ef2e1c0`, a 16-bit-keyed `std::map` lookup in `world+0x78`, map root at `+0x50` = `world+0xC8`) with key low word of `i[CPropertyUnit+0x54]` (fallback `w[gameobject+0x84]` if bits 16..23 of `+0x54` are 0): `0x1437f91b8..da`; then `0x1437f91ea call 0x143801a80(rbx)` and **`0x1437f91f3 83 BF 20 02 00 00 00 cmp dword ptr [rdi+220h],0`** / `0x1437f91fa jne 0x1437f9200`. Result `al = (0x143801a80==0 && i[area+0x220]==0) ? 1 : 0` (`0x1437f91fc B0 01` / `0x1437f9200 32 C0`); `0x1437f9202 3A 83 E8 01 00 00 cmp al,[rbx+1E8h]` / `0x1437f9208 je`, store **`0x1437f9213 88 83 E8 01 00 00 mov [rbx+1E8h],al`**; on change calls property 399 (`0x1437f920e mov edx,18Fh`, `vt2(399,1)` → `0x1437253f0` re-evaluation) at `0x1437f921f..2a`. **Second writer (same formula):** bulk unit tick `0x1433cb5d0` (slot 4 of table `0x14572b8e0`; loops the `CPropertyUnit*` vector `arg1+0x28..0x30`) calls `0x1438014a0` at `0x1433cb63e`, `0x143801a80` at `0x1433cb6c5`, compares `i[area+0x220]` at `0x1433cb6ce`, stores **`0x1433cb6e5 88 87 E8 01 00 00 mov [rdi+1E8h],al`**, calls property 399 (`0x1433cb6ef mov edx,18Fh`, `0x1433cb705 call 0x1437253f0`) and `0x1437ff4b0` at `0x1433cb70d`. *What it does:* keeps a byte on the unit's `CPropertyUnit` saying whether the unit is out of combat; *finds it again:* `mov [rbx+1E8h],al` (`0x1437f9213`) and `mov [rdi+1E8h],al` (`0x1433cb6e5`); *viewer use:* today `rust/crowd`/`elements_117.rs` do not compute this state — the viewer shows the elements and prints the "hidden out of combat" note from the name only; with this rule the viewer can show them only when the game would (state 0) and show event 98's hidden sequence otherwise; *finds it again:* vtable slot `0x145728b28` (CPropertyUnit vtable `0x145728a58` +0xd0), the area lookup `0x1432e39a0`, `cmp dword ptr [rdi+220h],0`, and `mov [rbx+1E8h],al`.
- **What `area+0x220` is, and who sets it (b).** The area object is **0x250 bytes** (`0x14f056863 mov ecx,250h` alloc, at map node `+0x28`, key word at node `+0x20`), vtable `0x145722d18` (slot 0 `0x1432e5e60`, ASCII `"TargetArea"` at `0x145722d28`), built by `0x1432e5ab0` (direct callers `0x1432e2b20` at `0x1432e2de5`, `0x1433376c0` at `0x14333781f`, `0x14f0567d0` at `0x14f056888`; `CAreaLoader::CreateArea 0x1432e56f0` reaches it through thunk `0x143320270` -> `0x14f0567d0` at `0x1432e59c1`). Its fields: word id `+0x24`, vector `InvadingLandUnits` `+0x208..+0x210` (16-byte entries), `i[+0x220]` = **`InvasionState`** (named by area serializer `0x1432e71d0`: `"InvasionState"` text `0x145708228` at `0x1432e79f5`, field pointer `lea r8,[rdi+220h]` at `0x1432e7a1c`), `b[+0x224]` = **`IsAnyEnemyOnIsland`** (`"IsAnyEnemyOnIsland"` `0x145720768` at `0x1432e7a36`). Constructor `0x1432e5ab0` zeroes both at `0x1432e5cc7 89 AE 20 02 00 00 mov [rsi+220h],ebp` and `0x1432e5ccd`. **`InvasionState` is index 0..2** in table **`0x145722bd8`**: 0 -> `0x145722c10` **"No Invasion"**, 1 -> `0x145722bf0` **"Feud Invasion"**, 2 -> `0x145722c00` **"War Invasion"**; description builder `0x1432e60b0` (only caller `0x1431cd360` jmp at `0x1431cd3d5`) reads `i[area+0x220]` at `0x1432e66f4`, checks `<=2`, picks the table string at `0x1432e6700` else `"Undefined"` `0x14543cf58`, under `"Invasion"` `0x145720780` / `"Status"` `0x1454cdb70`, plus `"#Enemy Units"` = `(q[area+0x210] - q[area+0x208]) >> 4`. **Only runtime writer `0x1432ee920`** (only caller `0x1432e7f50` at `0x1432e7f5c`, which is called from `0x143060c90` at `0x143060d40`; `0x143060c90` in tables `0x145705090`/`0x14573b388`) recomputes it: effective owner = `i[area+0x28]` (if 34 then `i[area+0x18]` VassalOwner if nonzero; `0x1432ee93f..964`), if 0 state is left untouched; it assembles `InvadingLandUnits` from the relation tree `q[0x140a70760()+0x48]` participants (`i[node+0x1c]`) filtered by area word `w[area+0x24]` (`0x1436231a0`), the item-803/788/807 profile predicates (`0x1433024a0`, `0x14efdf830` via `0x1433024e0`, `0x1433025a0`, `0x143302680`) and hosts a list in `area+0x208`, sets `b[area+0x224]` = any enemy unit on island (`0x1432eec82`), and computes **`InvasionState = vector_empty ? 0 : 1 + (warBit != 0)`** (`0x1432eecb3..cc5`: `esi = 0` or `setne sil; inc esi`), where `warBit = r12b` is ORed with **`0x1434919c0(owner, participant, 1)`** (non-feud war) for each counted hostile participant (`0x1434919c0(...,0)` any hostile; flag 1 true only if relation state `w[+0x10]==4`, war object `q[+0x48]` non-null, `0x1509213f0(war)==0`, and **`IsFeud = b[war+0xD0]==0`** — war serializer `0x143b13d50` names `+0xD0` `"IsFeud"`, `+0xD1` `"IsPirateWar"`, strings `"Feud"`/`"PirateWar"`/`"Full War"`; special ids 44 and 97381 `"Human Enemy"` and component-788/797 fallback also make it true). So **0 = no invading land units, 1 = Feud Invasion (only feud-qualified hostiles or no non-feud war participant), 2 = War Invasion (at least one non-feud Full/Pirate war participant)**; when the new value differs from `i[area+0x220]` it calls listeners in `[0x1474CB020]` with `w[area+0x24]` and `&area+0x220` (`0x1432eed20..38`), then stores `0x1432eed64 41 89 B7 20 02 00 00 mov [r15+220h],esi`. *What it does:* names and updates the area invasion state from active feuds/wars; *viewer use:* not used yet — the viewer needs `i[area+0x220]` (0 = No Invasion, 1/2 = Feud/War Invasion) to decide `HidesElementsWhenOutOfCombat`; *finds it again:* texts `"InvasionState"` `0x145708228`, `"IsAnyEnemyOnIsland"` `0x145720768`, `"No Invasion"`/`"Feud Invasion"`/`"War Invasion"` table `0x145722bd8`, vtable `0x145722d18`, `0x1432eed64`. **Other readers of `i[area+0x220]`:** `0x1438014a0` at `0x143801715` (start of the unit tick helpers: `cmp dword [rbx+220h],0; setne [rbp+0B0h]`), bulk unit tick `0x1433cb5d0` at `0x1433cb6ce` with the same `(0x143801a80==0 && state==0)` formula, `0x1430464d0` (CAreaIncidentResolverManager, `mov ecx,[rcx+220h]` at `0x14304655f`; states 0/1 share a path, only state 2 branches at `0x14304685c`), `0x1430f76e0` at `0x1430f792c` (maps 1->0, 2->1, else -1 and sends a tracking signal), `0x1432d5a60` (CNavalSquad::TickSupportLandTask) at `0x1432d5cd9`, `0x143805c80`, `0x143807250`, `0x143807bd0`, `0x14372d760`, `0x143610ba0`, `0x143262a60`, `0x143262fc0`, `0x1430348e0`.
- **`0x143801a80` — the unit's own "recent combat/damage" half (b).** `0x143801a80(CPropertyUnit)`:
  1. gets property 386 = `Health` (`0x143801a9d mov rcx,[rcx+8]`, `0x143801aa1 mov edx,182h`, `1`, `vt2`), calls **`0x143732350(health)`**; if it returns 1 → `0x143801ac0 mov al,1; ret`. `0x143732350` compares signed `now - q[health+0x100] < threshold` (`0x143732408/430 sub rax,[rsi+100h]`, `0x14373240f/437 cmp rax,r8`, `0x143732412/43a setl al`), where `now` is the thread clock object `[gs:58]->[+0x1C0]`: state `[obj+0x2c]` 5/6 → `q[0x1472e6600]+0x98+0x64`, else `q[obj+0x618]` (`0x1437323e4..415`, `0x143732425..44c`); threshold = **`q[healthGroup+0x30]` = `Health.BlockBuildActionsAfterAttackDuration`** (reader `0x14295f310`: text `0x14567ede8` at `0x14295f4bd`, field `lea r8,[r12+30h]` at `0x14295f4d2`, call `0x14042ead0`; shipped default 15000 ms, `UnitCamp` template 0) with `healthGroup = 0x1429f8cd0(q[q[health+8]+0x20])`; fallback if no health group `q[q[q[q[0x1472e6668]-8]+0xD0]+0xA8 +0x128]` = **`UnitFeature.Combat.UnderAttackDuration`** (`0x1437323c5 mov r8,[rbx+128h]`). `q[health+0x100]` is written to the current time by **`CPropertyHealth::OnDamageTaken 0x14372e450`** (`0x14372e560`/`0x14372e5dd mov [rdi+100h],...`, via `0x1429f8cd0` lookup; `0x14372df20` = `AddDamage` calls it at `0x14372e20c`). So this half is true when the unit **took damage within `BlockBuildActionsAfterAttackDuration` (15 s shipped)**.
  2. else if `b[CPropertyUnit+0x60] != 0` (`0x143801acd 80 7B 60 00 cmp byte [rbx+60h],0`), loads 16 bytes at `CPropertyUnit+0xf8` (`0x143801ad7 vmovups xmm0,[rbx+0F8h]`), tests byte `+0x100` (`0x143801adf vpextrb eax,xmm0,8`, `0x143801ae5 test al,al`), then returns signed `now - q[CPropertyUnit+0xf8] < q[t2+0x128]` (`0x143801b12..b76`: `sub rax,[rbx+0F8h]` at `0x143801b5b`, `cmp rax,[r8+128h]` at `0x143801b62`, `setl al` at `0x143801b69`), where `t2 = q[q[(q[0x1472e6668]-8)+0xD0]+0xA8]` = the `Feature Unit` (asset 28044) `UnitFeature` record (`0x143597090` stores it at owner+0xA8: `0x1435971cf mov edx,6D8Ch`, `0x1435971e9 mov [rsi+0A8h],rax`), and **`q[t2+0x128]` = `UnitFeature.Combat.UnderAttackDuration`** (reader `0x1428ad455` text `0x145666760`, field `lea r8,[r13+118h]` at `0x1428ad464`, call `0x14042ead0`; shipped 20000 ms in asset 28044 line 222310); now is the thread clock object: state 5/6 → `q[0x1472e6600]+0x98+0x64`, else `q[obj+0x618]`. *What it does:* says the unit was recently in combat (health damaged recently or its own under-attack timer still running). **PROVEN meaning — in combat/under attack:** `0x1437fc9e0` (called from per-frame movement tick `0x1437f9d30`) calls `0x143801a80` at `0x1437fcab7` and picks the event pair `UnitRegular*` (139 `UnitRegularIdle`, 140 `UnitRegularMovePositive`, 141 `UnitRegularMoveNegative`, 142 `UnitRegularTurnClockwise`, 143 `UnitRegularTurnCounterClockwise`; strings `0x14566d3f8/408/420/438/458`) vs `UnitCombat*` (144 `UnitCombatIdle` `0x14566d478`, 145, 146, 147, 148; strings `0x14566d478/488/4a0/608/620`) via `with_low(139, u8(r5)!=0 ? 144 : 139)` etc. at `0x1437fcb42..b9c`; `0x1432cff90` `CNavalSquad::RequestAttackWithAllUnits` skips a unit when true (`0x1432d01fe`), `CNavalSquad::TickRouteTask/TickExploreTask/TickSupportLandTask/TickTransferTask` (`0x1432d3570/4280/5a60/72e0`) and `CallNavalForHelp` (`0x14331bc80/0x14331ecb0`) use the same predicate; `0x143802a30` returns status code 3 when true (`0x143802b37`), `0x1438014a0` gates the unit's HUD/bar state (`0x143801911`), `0x14405d270` is a wrapper predicate (`0x14405d2b6 call 0x143801a80`). So true = **in combat / recently damaged or under attack**, false = out of combat. *Viewer use:* to compute `CPropertyUnit+0x1e8` for `HidesElementsWhenOutOfCombat`; not used yet; *finds it again:* property `182h` (`Health`), text `BlockBuildActionsAfterAttackDuration` `0x14567ede8`, text `UnderAttackDuration` `0x145666760`, `0x14372e450` (`OnDamageTaken`, byte `+0x100`), strings `UnitRegularIdle`..`UnitCombatTurnCounterClockwise`, `0x143801b69 setl al`.
  - **CPropertyUnit `+0x60`, `+0x61`, `+0xF8`, `+0x100`:** constructor `0x14f33e430` (vtable `0x145728a58` at `0x14f33e451`) zeroes word `+0x60/+0x61` (`0x14f33e48d 66 89 69 60 mov word ptr [rcx+60h],bp`) and byte `+0x100` (`0x14f33e517 40 88 AF 00 01 00 00 mov [rdi+100h],bpl`); `+0xF8` is not written in the constructor. `+0x60` is the master gate for live/HUD unit paths (reads: `0x1437f8fab` per-frame tick 25/26 periodic append, `0x1437fcfe9`, `0x1437fe6f7` near-camera test, `0x14380163e` HUD state, `0x143801acd`, `0x143802a69` status code, `0x15026ea86` element timing). `+0x61` halves two periodic update periods: 50 → 25 ticks (`0x1437f8fb5 mov eax,19h` / `0x1437f8fba mov r9d,32h` / `0x1437f8fc0 cmp byte [rbp+61h],0` / `cmovne r9d,eax` / `div`) and 10 → 5 ticks (`0x1437fcff3 mov eax,5` / `0x1437fcff8 mov r9d,0Ah` / `0x1437fcffe cmp byte [rcx+61h],0` / `cmovne` / `div`). `+0xF8` is a qword ms timestamp, `+0x100` its valid byte; only read in `0x143801a80` (`0x143801ad7 vmovups xmm0,[rbx+0F8h]`, `0x143801adf vpextrb eax,xmm0,8`, and if `+0x60` and `+0x100` are set, `now - q[+0xF8] < UnderAttackDuration`). **No plain readable writer of CPropertyUnit `+0x60/+0x61/+0xF8/+0x100` was found (UNKNOWN)**; probable protected/obfuscated CPropertyUnit vtable slots 23/24 (`0x14d31b720`/`0x14d31c290` via wrappers `0x142c8ee80`/`0x142c8eea0`) were not decoded. Warning: `0x1437fef65 vmovups [rdi+0F8h],xmm1` is not CPropertyUnit+0xF8 but the 0x148-byte element-visual record (`rdi = q[CPropertyUnit+0x28] + index*0x148`, `0x1437fef3a imul rdi,r9,148h`). *Viewer use:* the `+0x60/+0x100/+0xF8` timer branch cannot be reached from constructor state (all zero); in the shipped game the recent-combat part that is proven is the Health `BlockBuildActionsAfterAttackDuration` timestamp unless protected code sets `+0x60/+0x100/+0xF8`.
- **(c) The second switch, `AlwaysHide` — same hidden event, always, not the opposite.** `AlwaysHide` is read into item `+0x10` by `0x14282a790` (`0x14282a846`/`856`), copied by `0x1435b1820` into `elem+0x89` at `0x1435b1ddc/1de3` (and ANDed into `actor+0x50` at `0x1435b189d`). The selector `0x1435c4f80` checks it **first**: if `b[elem+0x89] != 0` → returns **98 `MilitaryHiddenIdle`** immediately (`0x1435c4f86..90`, `0x1435c511e..5128`), before the dead check (`+0x88` → 122) and before the `HidesElementsWhenOutOfCombat`/`CPropertyUnit+0x1e8` branch. So `AlwaysHide=1` is hidden in every state (also in combat); `HidesElementsWhenOutOfCombat=1` is hidden only while out of combat; they are not opposites, both use the same hidden event 98 (whose sequence in the shipped `.cfg` raises the parts' visibility gate so nothing is drawn). **Shipped-data confirmation (2026-12-28, job 95):** in today's `data/base/graphics/roman/units/army/archer_stationary_01/archer_stationary_01.cfg` (`graphics_roman.rda`) the four `VISIBILITY_TRANSFORM` parts gate on `Conditions` 1024, 32, 256 and 16384 (lines 23, 56, 89, 109), while `SequenceID 16810497` (= 1<<24 | 130<<8 | 1, event 98) has a single `TrackElement` of `Type 2` with `Condition 0` (lines 849-863): under event 98 it raises no condition bit, so none of the four parts passes its gate (the default sequence 100691457 instead has model/animation tracks and raises condition 17408 in another track). This confirms the old job 74 sentence for archer_stationary_01 (old job 74's serialization lead for `+0x89`, `0x1435ea760`/`0x14fae0360`, `0x1435ee110`, was not re-read this turn). `AlwaysHide` is also copied by `0x1435b1820`; and its secondary AND with `actor+0x50` (`0x1435b189d`) is only stored when `actor+0x50` was already 1 (`0x1435b0e4e` in `InitializeElements`), not read by the selector.

- **`confirmed 2026-12-28` by `checks`, read again in today's exe:** the reader of the switch (`0x14282b557`, into `+0x40`) and its copy (`0x1435981a6`, into `+0xac`); `AlwaysHide` (`0x14282a842`, into
  `+0x10`; `0x1435b1de3`, into `+0x89`); the choice of the event (`0x1435c4f80`, whole); both writers of `+0x1e8` (`0x1437f9150` whole, `0x1433cb6c5` to `0x1433cb6e5`); `0x143801a80` and `0x143732350` whole; the
  end of `0x1432ee920`; the shipped numbers. The rule on paper:
  - hidden = `AlwaysHide` or (not dead and `HidesElementsWhenOutOfCombat` and out of combat), asked anew in each tick of the unit;
  - out of combat = not (now - last damage < `Health/BlockBuildActionsAfterAttackDuration`) and not (its own timer runs and now - its begin < `UnderAttackDuration`) and `InvasionState` of its area = 0;
    times in ms, 15,000 (properties.xml; the template UnitCamp has 0) and 20,000 (asset 28044);
  - `InvasionState` = 0 when the list of enemy land units in the area is empty, else 1, or 2 when one of them is at war and it is no feud.
  - `UnderAttackDuration` is stored at `+0x118` and read at `+0x128`: the same place, its reader gets the record from `+0x10` on (`0x1428b9f06`).
  - *What our program uses of it:* the note on the card and in the Debug report, "shown that the game hides out of combat" (`mounts.rs`, `elements_117.rs`), which is right. They stay shown (the user's choice, 2026-12-27).
  - *Finds it again:* the two tag texts, then the byte they are stored in; `0x1435c4f80` ends in `mov eax,62h` (event 98).
  - NOT read again: who fills the list of enemy units and what makes a 2 of the 1 (`0x1432ee920`, middle; as job 95 says it), the writers of the unit's own timer (UNKNOWN there too), the other readers of `InvasionState`.

## Job 222 — Anno 1800 and Anno 117: how a farm and its fields belong together in the game's own stamps and saves (2026-12-30; 222A Anno 1800 + parent Anno 117)

**[`checks`, 2026-12-30: job 222, the places that carry the answer read again in both exes of today.** Confirmed, Anno 1800: where the owner's number of a copied object comes from, all three ways (`0x140b45130`
to `0x140b45158`: the module's owner `q[part+0x10]`, else its own number when it has modules, else none), its place in the entry (`0x140b451e3`) and its tag (`0x140b4cadb`); a building that is torn down
first sends away what stands in its list of modules, with bit 15 cleared (`0x140c16b9d` to `0x140c16bf3`). Confirmed, Anno 117: the tag's place in both kinds of entry (`0x14357b1e0`, `0x143519bb6`), the
field record's 16 bytes (`0x142c7605f`), modules first when a building goes (`0x14338219f` to `0x1433821e7`), only polygons of category 3 left out of a copy (`0x14351945a`), a laid field finds its building by the
same number (`0x14351c8e0` to `0x14351c955`). **WRONG in the Anno 117 part, "Moved": `ComplexOwnerID +0x44 = own object ID`.** That is one of three ways, as in the head of the job: a module gets its owner's number
(`0x1435191f6` to `0x14351920a`, through `0x143707a40`, of which only the beginning was read), a building that has modules its own (`0x143519220`), all others the constant for none. **What it means for us:** our `farm` in a scene (0: none, one number for
the building and its modules) is made as both games do it. On moving they differ: Anno 1800 takes only what was picked, Anno 117 takes the fields along by itself (`0x143519420` to `0x143519491`).
NOT read by me: the counts in the shipped stamps, the new numbers at set-down, everything above `0x1478ed000`.**]**

### Job 222A — Anno 1800: how a farm and its fields belong together in the game's own stamps and saves (2026-12-30; installed `Anno1800.exe` (`Steam\steamapps\common\Anno 1800\Bin\Win64\Anno1800.exe`) raw `about`/`short`/`code`/`bytes`/`callers`, plus shipped `data27.rda` default stamps and `scenario03_l_04.a7m` (`data26.rda` → `gamedata.data`); static only, no game/viewer run; nothing of Anno 117 used or carried; scratch `job222a` deleted)

**Short answer (Anno 1800 only).**

- **(a) Stamps / copy records (`.a7m`, `data/config/defaultstamp/*`, player stamps, copy/pipette record).** The tie is the **8-byte u64 tag `ComplexOwnerID`** inside each 0x50-byte `BuildingInfo` entry, at **entry `+0x44`**, read/written by **`0x140b4c500`** (tail-jumps to the 8-byte field helper `0x14025d470`; tag string `ComplexOwnerID` at `0x1451083e0`; called directly from writer `0x140b5e8f0` (`0x140b5ec85`/`0x140b5f187`) and from `0x140b6a580` (`0x140b6a5ac`/`0x140b6a5e2`; reader `0x140b5e750` calls `0x140b6a580` at `0x140b5e8a9`) via document reader/writer `0x140b4bf80`). It is filled when an object is added to the record by **`0x140b44eb0`** (`0x140b451e3 48 89 42 44`): if the object has the runtime **`CPropertyBuildingModule` part, id 277 (`0x115`)**, value = **`q[part+0x10]`** (owner object ID); else if it has **`ModuleOwner` component 291 (`0x123`)** and **`0x14108eb70(comp, 7) > 0`** (at least one module count in the first three counters of any of the 16 module categories), value = **the object's own `ID` `q[obj+0x28]`**; else **0** (names nobody; 0 is also what a missing tag reads as, `0x14025d470` load branch writes 0 when the tag is absent). A bridge (`Bridge` property block 275 via `0x14200b590`) and objects with `word[obj+0x2e] & 0x4000` are not added at all.
- **(a) Saves / maps (`objects` list, `.a7s`, `.a7m`).** There is **no `ComplexOwnerID` tag in an object record** and no owner ID in a module's saved component. The only direction stored is **on the main building**: its **`ModuleOwner` component 291** serializes **`BinArray`** = the list of module object IDs (u64 step-encoded, `n*8+8` bytes; last 8 bytes = two u32 1-based list indices for `AdditionalModule` then `FertilizerModule`, 0 = none; writer/reader **`0x14108b5e0`**, save branch `0x14108c046..0x14108c2dd`, load branch `0x14108bd71..0x14108bfb9`, vtable slot 0 of property table `0x145148918`). Each module object itself carries a **`BuildingModule` component node** whose **only** tag is **`CultureSlotIndex`** (4-byte int32 at part `+0x18`, default −1; serializer slot 19 = **`0x140d1a550`** → `0x140099720(arg2, "CultureSlotIndex", part+0x18, -1)`, vtable `0x145123868`). The owner handle **`part+0x10`** is runtime-only: not written by `0x140d1a550`; `0x140d1a570` returns `i[+0x18] != -1` and omits the whole component node when it is −1 (`0x140c13180` write path). Shipped `scenario03_l_04`: 612 `BuildingModule` nodes, all with only `CultureSlotIndex(4)`; 0 `ComplexOwnerID` tags.
- **(b) What the value is.** A **number of an object: the owner's object `ID` (u64 object number)** (`q[obj+0x28]`, the same value as `ID` in the save/object record; handles in `ModuleOwner/BinArray` are these same u64 object IDs). **Not an index, not a position.** `CultureSlotIndex` is a per-owner 0-based ordering index only (`i[ownerMO+0x48]++` assigned when part `+0x18 == -1` in `0x14108c8d0`; used to sort the owner's module vector at `0x14108c8d0`), not an owner reference.
- **(c) Main building moved.** Move is target mode **2001042** (`0x140281660` → `0x140281d40` on release, `0x14028177c`). It fills the same 0x188 record with **selected objects only** (`0x140b44eb0` per object; no walk of a building's `ModuleOwner` list: both callers of `0x140b44eb0` are `0x140281d40` at `0x140282072` and `0x140282ae0` at `0x140282f0d`). So a moved main building carries fields only if the fields were selected too (multi selection/rect): fields have `ComplexOwnerID = owner ID`, the main building (with modules) has `ComplexOwnerID = its own ID`. At set-down commit **`0x140b47cb0`**: `0x140b453e0` lays the preview/entries, `0x140b47a30` tests the group, then it first destroys the objects in the removal list at record `+0x100` with **`0x140c16b80(obj, 0x37ff0)`** (`0x140b4806a`), then loops the entries building each new object with **`0x140b30390`** (queues command `0x14f5047b0` hashes `0x193e457e`/`0x93155352` → handler `0x1414fe490` → `BuildGameObject 0x1408c3e30`); in that entry loop the original source object is destroyed with `0x140c16b80(..., 0x37ff0)` at `0x140b483d9` on the skip branch `0x140b483a3` (entry not placed / blueprint filter) when multi flag record `+0x58 != 0`. Owner re-link of newly built modules: for a main-building entry (no part 277, has `ModuleOwner`, `ComplexOwnerID != 0`) the commit reserves a key **`h = i16(localPlayerId) + (i[manager+0x2e0]++ << 6)`** (`0x14f3abcd0` local player id, `0x1408718e0` manager, `0x140b4829c..cb`) and stores it under key `entry+0x44`; each module entry with the same `ComplexOwnerID` gets that key as its owner argument (`arg5` of `0x140b30390`). `BuildGameObject 0x1408c3e30` then calls `0x140875300` (manager `0x1408718e0()`, map `manager+0x2e8`, `0x140912bd0`): the new main building is registered as the owner for the key, and each new module with part 277 gets **`0x140d1a690(part, q[ownerObj+0x28])`** (`0x1408754ac`): stores `part+0x10 = owner ID` and calls `0x140d1ab90` → `0x14108c8d0(ownerMO, part, 0)` registering the module in the new owner's `ModuleOwner` vector (sorted by `CultureSlotIndex`; own handle `q[moduleObj+0x28]` pushed at `0x14108cab9`). For commands without that complex-group flag, `BuildGameObject` also sets `part+0x10 = arg7` directly at `0x1408c536e` when `arg8 bit8 == 0` (bytes `bt r15d,8; jb` at `0x1408c5350`). **When the old main building is destroyed, its fields die with it**: `0x140c16b80` with flags `0x37ff0` has bit 15 set (`0x140c16b9d`), walks `ModuleOwner` component 291 vector `+0x10..+0x18` (`0x140c16baa`), resolves each module object `0x14088a570(area, handle, 127)` (`0x140c16be4`) and calls `0x140c16b80(module, flags & 0xffff7fff)` at `0x140c16bf3` **before** building the owner's own destroy stream (`0x140b7aaf0` at `0x140c16d0f`); handler `0x1414ed750` → `CGameObject::Destruct 0x140c160f0`. So moving a farm building alone (only its entry in the record) destroys all its old fields and creates no new ones; moving it with its fields selected rebuilds owner + fields linked by the commit map above.
- **(c) Main building taken away (demolish).** Target mode **2001044 "Delete"** → `0x14027e880` → `0x140d17930` demolishable test → **`0x140c16b80(obj, flags)`** at `0x14027ef72` with flags **`0x37ff0`** (≤1 selected) or **`0x37fd0`** (several): both have bit 15 set, so `0x140c16b80` recursively destroys every module/field in the owner's `ModuleOwner` vector `+0x10..+0x18` first (emits their destroy streams, bit 15 cleared) and then the owner's destroy stream; actual removal is `CGameObject::Destruct 0x140c160f0` (handler `0x1414ed750`). No refund/other special field handling differs: refund record `0x140d18470` is built for the demolished set (caller `0x14027e880`); no neighbour look refresh was found on destroy (already confirmed Job 207: `0x140d198e0`/`0x140c18770` callers not on this path). **[Job 259, refined 2026-12-31: normal demolish flags `0x37ff0`/`0x37fd0` have bit15 clear so `0x140c16b80` does not walk modules; modules are removed next game tick by ModuleOwner teardown `0x141089b10` in vector order; `DestructionConfirmation` buildings do use flags `0x3fff0` with bit15 via `0x1408ee520`/`0x140c16a50`.]**

**Formulas (whole).**
1. **Which `ComplexOwnerID` an object gets when added to a stamp/copy record (`0x140b44eb0`, 909 B).** For object `O` (`cfg = q[O+0x18]`, own id `id = q[O+0x28]`):
   - if `(w[O+0x2e] & 0x4000) != 0`: not added (returns `0x4000`); if `cfg != 0` and `0x14200b590(cfg) != 0` (Bridge property block 275): not added (returns block pointer);
   - `part = vt3(O, 277, 1)`; if `part != 0`: `ComplexOwnerID = q[part + 0x10]`;
   - else `mo = vt3(O, 291, 1)`; if `mo != 0` and `count7(mo) > 0`: `ComplexOwnerID = q[O + 0x28]`; else `ComplexOwnerID = 0`.
   - `count7(mo) = Σ_{i=0}^{15} ( i[mo + 0x58 + 20·i] + i[mo + 0x5c + 20·i] + i[mo + 0x60 + 20·i] )` — mask 7 of `0x14108eb70` adds the first three int32 counters of each 20-byte category slot; `mo + 0x48` is the next `CultureSlotIndex` counter. (Handle `q[part+0x10]` is set by `0x140d1a690` to the owner's object ID; `0x140b45135 48 8b 46 10` reads it; `0x140b451e3 48 89 42 44` stores it.)
   - Stored as little-endian **u64** in `BuildingInfo` tag `ComplexOwnerID` (`0x14025d470`: write mode always writes 8 bytes; read mode missing tag → 0, `0x14025d4b8..bf`). GUID stored in entry `+0x0c`; note `0x140b44f3f..f46` replaces the GUID by `i[Building276 block +0x20]` when one is copied alone and the game is not in creative mode (record `+0x58 == 0`, not creative); unrelated to `ComplexOwnerID`.
2. **Save `ModuleOwner/BinArray` encode/decode (`0x14108b5e0`, 3520 B; size `n*8 + 8` at `0x14108c077 lea rdx,[rax*8+8h]`, omitted when `n == 0`).** For module IDs `m[0..n−1]` (u64 object IDs, the owner's runtime vector `+0x10..+0x18`), `A = q[comp+0x28]` (AdditionalModule), `F = q[comp+0x38]` (FertilizerModule):
   - **Write:** `prev = 0`; for `i = 0..n−1`: `step_i = (m[i] − prev) mod 2^64` (`0x14108c185 48 2B C7 sub rax,rdi`), append u64 LE; `prev = (m[i] + 1) mod 2^64` (`0x14108c1e3 inc rdi`); if `m[i] == A` set `idxA = i+1`; if `m[i] == F` set `idxF = i+1`; after loop append u32 LE `idxA`, then u32 LE `idxF` (0 if not found; offsets `0x14108c210..0x14108c288`). Tags written: `BinArray`, then `SlotIndexGenerator` int32 at `comp+0x48` default 0 (`0x14108c33e`).
   - **Read (`0x14108bd71..`; first 8 bytes per step at `0x14108bd95`, add `prev` at `0x14108bdae`, append to vector at `0x14108be0a`):** `prev = 0`; for `i = 0..n−1` (n = `(len−8)/8`): `id = (prev + step_i) mod 2^64`; append `id`; `prev = (id + 1) mod 2^64`. Then last 8 bytes: `a = u32 at n*8`, `f = u32 at n*8+4` (`0x14108be32..`); if `a != 0`: `q[comp+0x28] = m[a−1]` (`0x14108bf12`); if `f != 0`: `q[comp+0x38] = m[f−1]` (`0x14108bfa5`). If `BinArray` is absent, load fallback reads tags `BuildingModules` (`0x140842d70`), `AdditionalModule`, `FertilizerModule` (`0x14070bf00`) at `0x14108c008..0x14108c03c`.
3. **`CultureSlotIndex` and owner vector registration (`0x14108c8d0`, 4604 B).** On registration mode 0 (`0x140d1ab90` → `0x14108c8d0(ownerMO, part, 0)`): reads module asset `BuildingModule` block (`0x14200b790` at `0x14108c98f`); if `i[part+0x18] == -1`, assigns `i[part+0x18] = i[ownerMO+0x48]; i[ownerMO+0x48]++` (`0x14108ca3f..4a`); if GUID `v11 = i[q[part+8]+8]` equals owner block `+0x70` (AdditionalModule) caches wrapper at cache `+0x28/+0x30` (`0x14108cb1e`), if equals `+0x78` (FertilizerModule) at `+0x38/+0x40` (`0x14108cc16`); inserts the module handle `q[moduleObj+0x28]` into owner component vector `+0x10..+0x18` sorted by ascending `CultureSlotIndex` (`0x14108ca56..0x14108caf6`, push at `0x14108cab9 48 89 39 48 83 46 18 08`). On unregistration modes 2/3/4/5 removes/sorts the vector and clears cached special wrapper.
4. **Part 277 (`CPropertyBuildingModule`) layout and save node (`vtable 0x145123868`, slot 0 function `0x140d1a4c0` writes `q[obj]=0x145123868` at `0x140d1a4d0` and frees when `arg2 & 1`).** `+0x08` back object pointer, **`+0x10` u64 owner handle/ID**, **`+0x18` int32 `CultureSlotIndex` default −1**. Slots: 8 (`+0x40`) `0x140d1a500` name `"BuildingModule"` (`0x14511d610`); 9 (`+0x48`) `0x140d1a570` `⇔ i[+0x18] != −1` (`83 79 18 FF 0F 95 C0 C3`); 10 (`+0x50`) `0x140d1a580` resets `i[+0x18] = −1` (`C7 41 18 FF FF FF FF C3`); 19 (`+0x98`) `0x140d1a550` writes/reads tag `CultureSlotIndex` (`0x14511d5f8`) at `+0x18` default −1 via `0x140099720`; 2 (`+0x10`) `0x140d1a590` event handler: event 2/3 → `0x140d1ab90(part, q[part+0x10])` re-register, event 6 → `0x14108c8d0(ownerMO, part, 5)`, event 8 → owner component 284 `0x140d43e20`; 6 `0x140d1ac10` re-resolves `q[+0x10]` through a tree; 7 `0x140d1ac40` mode switch. `0x140d1a690(part, ownerID)`: if old handle differs, `0x140d1a7c0(part, old, 0, 0)` (`rdgs::CPropertyBuildingModule::RemoveFromOwner`, log string `0x14511d678`; unregisters from old owner via `0x14108c8d0(ownerMO, part, (u8(arg3)^1)+2)` at `0x140d1ab21`), then stores `q[part+0x10] = ownerID` (`0x140d1a6fd 48 89 5F 10`) and calls `0x140d1ab90(part, ownerID)` → register at new owner (`0x140d1abf3`); then ground-decal layout `0x140d051b0`.
5. **Stamp lay-down formula (`0x140b453e0`, `0x140b45b0d..0x140b45bc1`, re-read; unchanged from Job 177):** `δ = f[base+0x4c] − f[record+0x88]`; per entry `(x,z,Dir)` at record `+0x60` stride 0x50: `x' = x·cos δ − z·sin δ + f[base+0x40] + 0.5`; `z' = z·cos δ + x·sin δ + f[base+0x48] + 0.5`; `t = wrap_2π(Dir + δ)`; `q = wrap_2π(floor((t + π/4)/(π/2))·(π/2))`. `ComplexOwnerID` is not part of this transform; the lay-down uses it only to pair each module ghost with its owner ghost: modules (part 277 present) look up owner ghost by key `entry+0x44` in map built with `0x140b586e0` (`0x140b46352..`), main entries (`ModuleOwner` 291, no part 277, `entry+0x44 != 0`) register key `entry+0x44` → own ghost (`0x140b46476..`); after the entry loop, per owner it reads `ModuleOwner` vector `+0x10..+0x18` and runs `0x14108dcc0` (Additional/Fertilizer touching partition, `0x140b46752`/`0x140b46d87`, pass `0x140b46650..467f7`).
6. **Move/demolish destroy recursion (`0x140c16b80`, 415 B).** If `(flags >> 15) & 1` (`0x140c16b9d`, flags `0x37ff0`/`0x37fd0`/`0x37ff0` all have `0x8000`): `r1 = vt3(obj, 291, 1)`; for each handle `h` in `q[r1+0x10]..q[r1+0x18]`: `sub = 0x14088a570(area, h, 127)`; if `sub != 0`: `0x140c16b80(sub, flags & 0xffff7fff)` (emits module destroy stream first, `0x140c16bf3`). Then builds stream `0x140b7aaf0(&buf, 2, flags, u16(player))` with hashes `0x9FF09E6D`/`0x84CB8F43` (`0x140c16d0f`). Queue handler `0x1414ed750` → `CGameObject::Destruct 0x140c160f0`. **[Job 259, WRONG as normal demolish claim, 2026-12-31: `0x37ff0=229360` and `0x37fd0=229328` both have `&0x8000=0`, so the tool does not recurse modules; recursion only for `0x3fff0` (DestructionConfirmation `0x1408ee520`/`0x140c16a50`); normal modules removed via ModuleOwner teardown `0x141089b10` next tick `0x140c164e0(...,2,0x3fff2)`.]**
7. **New-owner key in move/copy commit (`0x140b47cb0`, 4488 B):** `r18 = 0x14f3abcd0()` (local player id, i16); `r17 = 0x1408718e0()`; `t13 = i[r17+0x2e0]`; `i[r17+0x2e0] = t13 + 1`; key `h = i16(r18) + (t13 << 6)` (`0x140b48293 8b 93 e0 02 00 00` … `0x140b4829c 89 8b e0 02 00 00`, `0x140b482a2 c1 e2 06`, `0x140b482a5 0f bf f0`, `0x140b482a8 03 f2`); lookup/insert map node `0x1402be210(&s_188, …, entry+0x44)` and store `i[q[mapnode]+0x18] = h` (`0x140b482c3..cb`); module entries of the same group read `h = i[q[mapnode]+0x18]` from their map node and pass it as `arg5` (`owner`) to `0x140b30390` (`0x140b48389`, `0x140b4860f`). `0x140b30390` queues it via `0x14f5047b0` (`0x140b305d1`), handler `0x1414fe490` passes it as 7th arg (`arg7`) to `BuildGameObject 0x1408c3e30` (`0x1414fe738`); inside, `0x140875300` maps key → owner building (`0x140912bd0(manager+0x2e8, …, &key)` at `0x140875339`; registers a building with ModuleOwner as owner if key not yet resolved) and for a module part 277 sets `0x140d1a690(part, q[ownerObj+0x28])` (`0x1408754ac`) i.e. **owner's real object ID**; for direct entries `0x1408c536e` calls `0x140d1a690(part, arg7)` when `arg8 bit8 == 0`.

**Address / byte table (address · bytes / finds again | what code does in the engine | viewer today (read-only) | finds again).**

| Address · bytes | What code does in the engine (Anno 1800) | Viewer today | Finds again |
|---|---|---|---|
| `0x140b44eb0` (909 B; `0x140b4510a BA 15 01 00 00`, `0x140b45115 FF 50 18`, `0x140b45122 BA 23 01 00 00`, `0x140b45135 48 8B 46 10`, `0x140b45149 E8 22 9A 54 00 call 0x14108eb70`, `0x140b45152 48 8B 43 28`, `0x140b451e3 48 89 42 44`) | Adds one selected object to copy/stamp record `+0x60` (0x50 B entry): Pos relative to dummy+0.5, Dir, GUID, Skin, Variation, IsBluePrint, refs, **`ComplexOwnerID` at `+0x44`** = `q[part277+0x10]` else own ID `q[obj+0x28]` only if `ModuleOwner(291)` has `count7 > 0`, else 0; skips `w[obj+0x2e]&0x4000` and Bridge block 275; calls `0x140b45300` | `layouts.rs::stamp` reads the tag on the file side only; `scene.rs` has no owner link at all; not used for new stamps | callers `0x140282072` (single pipette/move) and `0x140282f0d` (multi rect); `vt3` ids `0x115`/`0x123`; store `42 44` |
| `0x14108eb70` (165 B; loop `0x14108ebb0..0x14108ebfb`, 16 cats ×20 B at `comp+0x58`, mask bits 1/2/4 = `+0x58/+0x5c/+0x60`) | Module count helper on `ModuleOwner` runtime component: `count7 = Σ_{i=0..15}(i[+0x58+20i]+i[+0x5c+20i]+i[+0x60+20i])`; used by `0x140b44eb0` to decide whether a building has modules | not used | call at `0x140b45149`, mask 7 at `0x145148948` |
| `0x140b4c500` (1547 B; `0x140b4cad7 4C 8D 46 44`, `0x140b4cadb 48 8D 15 FE B8 5B 04` → `0x1451083e0`, `0x140b4cb00 E9 6B 09 71 FF` tail to `0x14025d470`) | `BuildingInfo` entry ↔ FileDB fields with tags: `Pos` +0x00, `Dir` +0x08, `GUID` +0x0c, `Skin` +0x10, `Variation` +0x14, `IsBluePrint` +0x18, **`ComplexOwnerID` +0x44 (8 B u64)**; `ComplexOwnerID` write always 8 B, read missing = 0 (`0x14025d470` at `0x14025d4b8..bf`) | `layouts.rs::stamp` reads `ComplexOwnerID`, `Pos`, `Dir`, `GUID`, `Variation` directly via FileDB; not through exe | direct callers `0x140b5e8f0` (`0x140b5ec85`/`0x140b5f187`) and `0x140b6a580` (`0x140b6a5ac`/`0x140b6a5e2`; reader `0x140b5e750` calls `0x140b6a580` at `0x140b5e8a9`); tag string `0x1451083e0` |
| `0x140b5e750` (409 B) / `0x140b5e8f0` (2329 B) / `0x140b4bf80` (119 B) | `BuildingInfo` list reader / writer and whole copy-record document (`BuildingInfo`, `StreetInfo`, `StreetCount`, `RailwayInfos`); writer calls `0x140b4c500` at `0x140b5ec85`/`0x140b5f187`; reader calls `0x140b6a580` at `0x140b5e8a9` (which calls `0x140b4c500` at `0x140b6a5ac`/`0x140b6a5e2`) | `layouts.rs::stamp` reads tree itself | tags `BuildingInfo` `0x145108380`, `ComplexOwnerID` `0x1451083e0`; calls in `0x140b4bf80` |
| `0x140b453e0` (8038 B; formula `0x140b45b0d..bc1`; `ComplexOwnerID` reads `0x140b46385`, map `0x140b586e0` at `0x140b463cf`, owner register `0x140b46476..`, partition `0x14108dcc0` at `0x140b46752`/`0x140b46d87`) | Lays/previews a stamp/copy record: rotates Pos/Dir by `δ`, creates/moves objects, validates, pairs each module ghost to its owner ghost by `entry+0x44` and calls `0x14108dcc0` per owner's module vector | not used (layouts static only) | callers `0x140b28d71` (preview), `0x140b47ddb` (commit) |
| `0x140b47cb0` (4488 B; `0x140b47ddb call 0x140b453e0`, `0x140b47deb call 0x140b47a30`, `0x140b4806a E8 11 EB 0C 00 call 0x140c16b80`, `0x140b4829c..cb`, `0x140b48389 E8 02 80 FE FF call 0x140b30390`, `0x140b483d9 E8 A2 E7 0C 00 call 0x140c16b80`, `0x140b4860f E8 7C 7D FE FF call 0x140b30390`) | Commit of a stamp/copy/move group: lays preview, group gate, destroys removal-list objects `0x140c16b80(...,0x37ff0)` at `0x140b4806a`, then builds new entries `0x140b30390` (and destroys original source ref at `0x140b483d9` in the not-placed/multi branch); maps `entry+0x44` → new owner key `h = i16(localPlayerId)+(i[manager+0x2e0]++<<6)` (in map node `+0x18`) and passes `h` as owner for main+modules | not used | callers `0x140b36e71` (`0x140b36dc0` mouse-up); tags none |
| `0x140b47a30` (636 B) | Whole-group gate before commit (empty→1; ghost state→2; record+0x58==0→0; else tests entries and returns 0/1/2/3/4; 4 = proceed not popup) | not used | call at `0x140b47deb` |
| `0x140b30390` (1192 B; `0x140b3041d` owner qword test, `0x140b30428` flag bit8 test, `0x140b304a1 E8 5A 8A 5B 00 call 0x14108e400`, `0x140b305d1 E8 7A AA 04 00 call 0x14f5047b0`) | Build command for one object/module: owner `arg5` (handle/key), quota check `0x14108e400` on owner's ModuleOwner, blueprint/state handling, queues `0x14f5047b0` with guid/variation/skin/pos/dir/owner/flags/player | not used | callers `0x140b2d460`, `0x140b2e770`, `0x140b34ef0`, `0x140b47cb0` (`0x140b48389`/`0x140b4860f`) |
| `0x14f5047b0` (438 B; hashes `0x193e457e`/`0x93155352` at `0x14f5047fc`/`0x14f504803`) → `0x1414fe490` (869 B; `0x1414fe738 E8 F3 56 FC FF call 0x1408c3e30`) | Object command queue entry and handler; carries owner handle (8 B) to `BuildGameObject` `arg7` | not used | `0x1402aa9b0` dispatcher; call `0x140b305d1` |
| `0x1408c3e30` (5816 B; `0x1408c5350 41 0F BA E7 08; 72 35`, `0x1408c536e E8 1D 53 45 00 call 0x140d1a690`, `0x1408c5373..87 call 0x140d1ad20`, `0x1408c53e6 call 0x140875300`, `0x1408c4b9f call 0x14088ae60` new object) | `BuildGameObject`: creates the object (`0x14088ae60` → `0x1407b9720` → Create), if has part 277 and `arg8 bit8==0` sets owner `0x140d1a690(part, arg7)` + `0x140d1ad20`; then `0x140875300(manager, newObj, arg7)` links module key to owner building and sets part owner to owner's real ID; sends create event | not used | callers list above; bytes `bt r15d,8`/`call 0x140d1a690`/`call 0x140875300` |
| `0x140875300` (480 B; `0x140875339 E8 92 D6 08 00 call 0x140912bd0` on `manager+0x2e8`, `0x140875476 vt3(new,277,1)`, `0x1408754ac E8 3F 52 44 00 call 0x140d1a690`) | Resolves owner-key map `manager+0x2e8` (`0x140912bd0`): registers a new building with ModuleOwner as the owner for key `arg3` if not yet present; for a module part 277 sets owner ID = `q[ownerObj+0x28]` and registers with owner | not used | call `0x1408c53e6`; map +0x2e8 |
| `0x140d1a500` / `0x140d1a570` / `0x140d1a580` / `0x140d1a550` / `0x140d1a540` (vtable `0x145123868` = ctor `0x140d1a4c0`) | `CPropertyBuildingModule` (component 277): name `"BuildingModule"` (`0x14511d610`), `has-data ⇔ i[+0x18]!=-1`, reset `+0x18=-1`, save serializer writes/reads only `CultureSlotIndex` int32 at `+0x18` default −1, `0x140d1a540` returns property id 277 | not read (`fields.rs`/`layouts.rs`/`scene.rs` do not read component 277 or `CultureSlotIndex`) | vtable bytes `0x145123868`; string `0x14511d5f8`; `0x140d1a500` at `0x1451238a8`, `0x140d1a550` at `0x145123900` |
| `0x140d1a690` (295 B; `0x140d1a6f5 call 0x140d1a7c0`, `0x140d1a6fd 48 89 5F 10`, `0x140d1a704 call 0x140d1ab90`, string `rdgs::CPropertyBuildingModule::RemoveFromOwner` `0x14511d678` at `0x140d1aa60`) | Sets part 277 owner ID: if changed, removes from old owner (`0x140d1a7c0` → `0x14108c8d0` mode 2/3) then stores `q[part+0x10] = owner` and adds to new owner (`0x140d1ab90` → `0x14108c8d0` mode 0); updates ground-decal layout | not used | callers `0x14022ea32`, `0x1408754ac`, `0x1408c536e` |
| `0x14108c8d0` (4604 B; `0x14108c98f call 0x14200b790`, `0x14108ca47..4a` slot index, `0x14108cab9 48 89 39 48 83 46 18 08`, `0x14108cb1a`/`0x14108cc16` GUID +0x70/+0x78) | `rdgs::CPropertyModuleOwner::ChangeModuleRegistration`: registers/unregisters a module with owner `ModuleOwner` component; assigns `CultureSlotIndex` if −1; caches Additional (`+0x28/+0x30`) and Fertilizer (`+0x38/+0x40`) wrapper refs; keeps sorted handle vector `+0x10..+0x18`; updates overflow counters `+0x58+20*cat` | not used | callers `0x140d1a590`, `0x140d1a7c0`, `0x140d1ab90`, `0x140d1ac40`, `0x141089b10` |
| `0x14108b5e0` (3520 B; `0x14108b61e` branch on doc+0x40, `0x14108c077 lea rdx,[rax*8+8h]`, `0x14108c185 48 2B C7`, `0x14108c1e3 inc rdi`, `0x14108c210..0x14108c288` indices, `0x14108c2dd call 0x140098810`; load `0x14108bd71..0x14108be32`, `0x14108bf12`/`0x14108bfa5`; fallback `0x14108c008..0x14108c03c`) | `ModuleOwner` component serializer: writes `BinArray` module IDs as steps + last 8 B two u32 indices (Additional then Fertilizer, 1-based, 0 none), `SlotIndexGenerator`; load decodes steps and sets `+0x28`/`+0x38` from indices; does **not** set module side part 277 | `layouts.rs::steps` reads `ModuleOwner/BinArray` and pops the last 8 bytes; `saved`/`islands` use owner list to place modules; no owner back-link read | vtable slot 0 `0x145148918`; tags `BinArray` `0x1451441b0`, `SlotIndexGenerator` `0x145145658`, `BuildingModules` `0x145145670` |
| `0x140c16b80` (415 B; `0x140c16b9d 74 67`, `0x140c16baa vt3(obj,291,1)` bytes `48 8B 01 BA 23 01 00 00 … FF 50 18`, vector loop `0x140c16bbd..0x140c16bff`, recursive `0x140c16bf3 E8 88 FF FF FF`, stream `0x140c16d0f E8 … 0x140b7aaf0`) | Destroy command: first walks `ModuleOwner` component 291 handles `+0x10..+0x18`, resolves each module and recursively queues its destroy stream with bit 15 cleared; then queues owner's destroy stream (hashes `0x9FF09E6D`/`0x84CB8F43`) | viewer `plot.rs` right-click/takes is viewer-own, no module recursion | callers `0x14027e880`, `0x140b47cb0`, `0x1415fdb70`, `0x1408ee980`, itself |
| `0x14027e880` (4816 B; `0x14027ef60..72`: `q[v29+0xe8] <= 1 ? 0x37ff0 : 0x37fd0`, `E8 09 7C 99 00 call 0x140c16b80`) | Demolish apply: rect/selection, `0x140d17930` checks, calls `0x140c16b80` with flags `0x37ff0` (single) or `0x37fd0` (multi) — both include bit 15 (modules die first), refund preview via `0x140d18470` | not used | callers `0x14027b6ad`, `0x1402780fc`; bytes `0x14027ef60` |
| `0x140281660` (308 B; `0x14028177c E8 … call 0x140281d40`) / `0x140281d40` (2999 B; `0x140281ed1 call 0x140b44470`, `0x140282072 call 0x140b44eb0`, `0x140282259 call 0x140b45240`, `0x1402825eb call 0x140872400`, `0x14028266b call 0x140b447f0`) | Move target 2001042 release → single pick handler: builds empty copy record, adds selected objects (`0x140b44eb0`: main building gets own ID, modules get owner ID) and tile cells, starts build mode/record copy; no automatic `ModuleOwner` walk to add modules | not used | caller `0x14028177c`; calls `0x140b44eb0`/`0x140b45240` |
| `0x140282ae0` (multi-cell rect pipette/move) | Loops tile rect, resolves object/street per tile, adds selected objects with `0x140b44eb0` at `0x140282f0d` (no `ModuleOwner` recursion) | not used | caller `0x140281b02`; `0x140b44eb0` caller list |
| `0x140b45240` (189 B) | Adds one tile cell to record map `+0x90[guid]` relative to dummy, increments `+0xa0`, calls `0x140b45300`, inserts `+0xe8` map if multi flag | not used | caller `0x140282259` |
| `0x14108b5e0` load / `0x140d1a690` writers (listed above) | The save file has only owner→module list; any re-link on load must come from load path; direct writer of part+0x10 is only `0x140d1a690` (3 callers, none on load path) | not used | see UNKNOWN |

**Shipped checks (counted today with `anno_research.exe 1800 files` and read-only parsing of the extracted files).**
- **`data/config/defaultstamp/`: 16 files** (`1800 files maindata defaultstamp` = 16, `data27.rda`, 200–1727 B, all zlib `78 da`), **567 `BuildingInfo` entries** total:
  - `ComplexOwnerID` present: **566 entries**: **220 nonzero**, **346 equal to 0**; **1 entry has no tag** (`fishery`, 1010278; default 0) → **347 entries name nobody**.
  - Nonzero only in 4 stamps: `sanga_farm` 6/6 nonzero (owner `0x220600000272` ×6 = Sanga Farm 114439 + 5 Sanga pasture 114499); `sleeping_bags` 12/13 nonzero (two owner IDs `0x2c45000000c2`, `0x2c45000000c9` each ×6 = 2 Goose Farm 112676 + 10 Goose module 112677; one 112675 entry = 0); `banana` 129/132 nonzero (owner `0x21c300001194` ×129 = Banana Farm 101263 + 128 Banana Field 101280; 3 unrelated factories/warehouse = 0); `potato_farm` 73/74 nonzero (owner `0x21c2000001c8` ×73 = Potato Farm 1010265 + 72 Potato Field 1010273; one Schnapps Maker 1010294 = 0). That is **5 main buildings (owner = own ID) + 215 modules (owner = main ID) = 220**, matching F30b's 5 farms / 4 kinds / 215 modules.
  - `schnaps`: 297 entries (`1010265` ×4, `1010273` ×288, `1010294` ×4, `1010371` ×1), **all 297 have `ComplexOwnerID = 0`** (tag present, 0); `schnaps` therefore yields 0 layouts when 0 names nobody (`assets-and-packages.md:281` confirmed).
  - 11 other stamps: **45 entries**: 44 have `ComplexOwnerID` present = 0, and 1 (`fishery`, GUID 1010278) has no tag (defaults to 0); totals 567 = 522 named stamps + 45, zero entries 346 = 302 named stamps + 44 (refute-checked 2026-12-30).
- **`scenario03_l_04.a7m`** (extracted from `data26.rda`, 3,881,678 B; `gamedata.data` 1,869,608 B, wide FileDB with 8 embedded `objects` lists): **9 `ModuleOwner` component nodes** (`BinArray` lengths 16×1, 40×2, 56×2, 1032×2, 1352×2 → n = 1, 4, 6, 128, 168; `SlotIndexGenerator(4)` on 8 of 9); **612 `BuildingModule` component nodes**, **all 612 with only `CultureSlotIndex` (4 B)** (values 0..); **0 `ComplexOwnerID` tags**. No 1800 save `.a7s` in installed maindata (`1800 files maindata .a7s` = 0 files).
- **No shipped 1800 savegame** to check binary `.a7s`; object-list map document is tag-form, same serializer (`0x140c102a0`/`0x140c13180`) as saves.

**Old-doc marks (read again today in installed exe; old files not edited).**
- `docs/anno1800/engine/runtime/ANNO1800-OBJECT-STATE-MAP.md:2599` "`+0x44` qword ComplexOwnerID = `q[comp277+0x10]` else `q[obj+0x28]`" → **confirmed 2026-12-30 + refined**: the second branch is taken only when `ModuleOwner` (291) exists and `0x14108eb70(comp,7) > 0`; otherwise 0 (and objects with Bridge block 275 / flag `word+0x2e & 0x4000` are not added). Tag is u64 at `+0x44` (`0x140b4cad7 4C 8D 46 44`).
- `:2629` Document tags `BuildingInfo`, `StreetInfo`, `StreetCount`, `RailwayInfos`, per-building `Pos/Dir/GUID/Skin/Variation/IsBluePrint/ComplexOwnerID` and `:2666` tag check `ComplexOwnerID → +0x44` etc. → **confirmed 2026-12-30** (`0x140b4c500` tail `jmp 0x14025d470`; `0x1451083e0` = `"ComplexOwnerID"`).
- `:2634` "second pass for ComplexOwnerID groups (`0x140b46650..467f7`, `0x14108dcc0` Additional/Fertilizer partition)" → **confirmed 2026-12-30** (owner-key map via `0x140b586e0`, per-owner module vector read and `0x14108dcc0` at `0x140b46752`/`0x140b46d87`).
- `:2642` `0x140b44eb0` row "add one selected object ... ComplexOwnerID" → **confirmed 2026-12-30** with the gate above and early skip for flag/Bridge.
- `:2659` record ↔ FileDB doc row and `:2592` 0x188 record ctor `0x140b44470`, `0x140b453e0` formula, 16 default stamps → **confirmed 2026-12-30** for the parts re-read.
- `docs/shared/fixes/assets-and-packages.md:281` "`ComplexOwnerID` 0 names nobody, and the stamp `schnaps` has it for its four potato farms and all 288 fields" → **confirmed 2026-12-30** (346 zero + 1 missing tag = 347 entries name nobody; all 297 `schnaps` entries carry 0).
- `docs/shared/fixes/assets-and-packages.md:277` table defaultstamp 5 farms / 4 kinds / 215 modules → **confirmed 2026-12-30** (5 and 215 = the 220 nonzero entries: 5 main buildings + 215 modules in 4 stamps).
- `docs/shared/fixes/assets-and-packages.md:287` Job 200 mark "last 8 bytes are two u32 special-module indices (AdditionalModule then FertilizerModule, 1-based; 0 none), writer/loader `0x14108b5e0` ... all shipped examples have both 0; step formula confirmed" → **confirmed 2026-12-30** (`0x14108be32..` sets `+0x28`/`+0x38` from `m[a−1]`/`m[f−1]`; size `lea rdx,[rax*8+8]` `0x14108c077`). `:286` "the last entry is none" re-confirmed **WRONG** (unchanged mark).
- `rust/files/src/layouts.rs:6` "those of one farm with the same ComplexOwnerID; 0 names none" → **confirmed 2026-12-30**; `:12-13` "the last is not a module" is **true** (last 8 bytes are the two u32 special indices, not a module; the earlier WRONG was on the older phrase "the last entry is none" at assets-and-packages line 287); `steps()` at 183-192 computes one extra value from the 8-byte index word and pops it, so it returns the module IDs correctly (refute-checked 2026-12-30).

**Viewer today (read-only; not edited).** `rust/files/src/layouts.rs::stamp` (314-347) groups stamp `BuildingInfo` entries by nonzero `ComplexOwnerID`, takes module GUIDs from the owner asset's `ModuleOwner` list, computes relative `Pos`/`Dir`; `Layouts::of`/`layouts::saved`/`islands` read `ModuleOwner/BinArray` via `steps()`; `rust/files/src/scene.rs` has only flat `Stand { cfg, x, z, turn }` in `.annoscene.json` (`FORMAT=anno-asset-browser-scene`, VERSION 1.0), no owner/module link or farm grouping; `rust/app/src/fields.rs::Farm` builds a flat scene (`building` first, then `Placed` modules) from `Layout`. Nothing in viewer reads component 277/`CultureSlotIndex` or models move/demolish module recursion (plot.rs right-click/takes is viewer-own).

**UNKNOWN / NOT PRESENT.**
- **How/where a loaded save or map restores the module-side owner handle `CPropertyBuildingModule+0x10`:** the file has only the owner's `ModuleOwner/BinArray` and the module's `CultureSlotIndex`; `0x14108b5e0` load branch only fills the owner vector `+0x10..+0x18`, and the only writer of `+0x10` (`0x140d1a690`) has 3 callers (`0x14022e9b0`, `0x140875300`, `0x1408c3e30`), none on the object load path (`0x140c102a0`/`0x140c13180`). Whether a later pass or gameplay event (vtable slot 2 `0x140d1a590` event 2/3/6/8) rebuilds it was not found/read → **UNKNOWN**. (The save link itself is proven one-way: owner list → module IDs.)
- Whether the generated owner key `h = i16(localPlayerId) + (i[manager+0x2e0]++ << 6)` equals the new main building's actual ID assigned by `GetNewObjectID 0x1407ba130` (`areaManager+0x568`/`+0x570`, local player id `w[t1+8]`): only the map lookup path `manager+0x2e8` → `q[ownerObj+0x28]` is read; exact equality not traced → **INFERRED**.
- Which queue order the destroy handler `0x1414ed750` uses for module streams vs owner stream (emission order is modules first, owner last; handler execution order not traced) → **UNKNOWN**.
- All callers/event sources of `CPropertyBuildingModule` vtable slot 2 (`0x140d1a590`) and slot 6 (`0x140d1ac10`) were not traced; only the bodies and event numbers 2/3/6/8 are read.
- Insertion site(s) of the `record+0x100` list (read for refund preview in `0x140b453e0` at `0x140b4718f..` and destroyed by `0x140b47cb0` at `0x140b4806a`): node writer not identified → **UNKNOWN**.
- Full branch meanings of the `0x140b47cb0` entry loops (flags `0x100`, argument 8 values 1/2/3, single vs multi old-source destruction) were only partly read; what is stated above is from the read branches; no game frame or viewer run.
- No `ComplexOwnerID` in any Anno 1800 `.a7s`/save object record and no owner ID in a saved `BuildingModule` node: **PROVEN for map document** (`0` tags/`612` nodes with only `CultureSlotIndex`) and code-proven for saves (`0x14108b5e0`, `0x140d1a550`); no shipped 1800 `.a7s` was available to test on disk.

### Anno 117 — which farms have a shipped field layout (Job 222 follow-up)

**PROVEN for the installed data sampled, files (Codex desktop, Astra, Extra High),
2027-01-01.** At revision `cb7ae03c`, 21 of 45 owners have a layout for their
first CFG. Five others use individual modules. The remaining 19 use 29 field
modules with folders. The sampled data contains **zero** of those 19 owner
GUIDs in object records and **zero** of their 29 module GUIDs in polygons,
even before the reader checks positions, dimensions or owner links.

**Archive coverage.** After `both about Farmfield` and `both about a7t`,
`anno_research 117 index` counted 496,123 entries including superseded
versions. The only three saved cities were the benchmark .a8s files. No
.a7s or default stamp files appeared. The stamp name matches were scripts
and graphical assets. Effective `Game::names` counts were three .a8s,
146 .a7m islands and 51 .a7t province templates. No DLC city was excluded
by the suffix check in `rust/files/src/layouts.rs::cities`.

**Reader check.** A scratch Rust probe used `Owners::read` and counted
GUIDs at entry to `Standing::object` and `Standing::polygon` in the same
layout reader. It counted each polygon record before looking for
`ModuleOwner/ObjectID`, then counted the records retained in `Standing::drawn`.
The reader requires a usable owner ID and grid, checks row lengths,
`BoundingRectWS` and `SubTileCount`. A retained ID can still lack a matching
object. `Standing::layouts` joins by ID and keeps known buildings with
placed or drawn modules. A layout can have multiple fields.

| City | Polygon records | Retained | Retained without matching object | Layouts |
| --- | ---: | ---: | ---: | ---: |
| benchmark | 254 | 109 | 48 | 146 |
| benchmark1 | 463 | 259 | 28 | 276 |
| benchmark2 | 1,356 | 450 | 191 | 339 |
| Total | 2,073 | 818 | 267 | 761 |

**Test case.** `Layouts::of` considers owners sharing a CFG and takes the
first nonempty source among stamps, cities and islands. Trying every owner
CFG added no layouts for the missing 19. Roman Celtic Grapes 23723 and its
field 23743 had no hits. Roman Celtic Wheat 5972 had 59 object records,
51 polygons for 8425 and 17 layouts. The other 18 missing owners were
Celtic Barley 2799 and 17 Egyptian or Greco Roman owners. In
`rust/app/src/chain_scene.rs::furnished` the fallback skips modules with
folders. Relaxing grid validation cannot supply the absent GUIDs.

**Other sources and limits.** `layouts::islands` excludes Anno 117.
Its comment “No map of Anno 117 has one” remains unverified beyond the
sample. The game guard alone establishes only what the viewer reads.
Reading the game data member directly with `standing` for four campaign
player islands, the first Celtic and Roman traders, DLC01 Roman medium 01
and both files for DLC03 valley large 08 gave zero polygons and zero
known owners in all nine files. No other island was opened.
The .a7t files comprise three campaign, two event and 46 pool templates.
The Roman campaign 01 template contained a game session with terrain,
island and game object managers. Its two object GUIDs were 54652 and
95121, with no polygons. This verifies one template only.
**UNKNOWN** for the other 137 islands, 50 templates, unrecognised record
types and runtime generation. The reasons for each rejected polygon were
not classified. No renderer or game execution was tested.

### Job 222 (Anno 117, parent own piece) — how a farm and its fields belong together in Anno 117's own stamps and saves (2026-12-30; installed `Anno117.exe` build 390 below `0x1478ed000`, raw `about`/`short`/`code`/`bytes`/`callers`/`refs`/`field`; static only)

**Target:** `docs/shared/fixes/assets-and-packages.md` under `## Job 222` (the Anno 1800 piece is 222A). **Scope:** Anno 117 only; no Anno 1800 value or rule is carried over. Every address is below `0x1478ed000` unless marked protected (`>= 0x1478ed000`, body not read, UNKNOWN). Protected addresses cited in this piece: `0x148282980`, `0x14a29e690`, `0x14b019f98`, `0x14c5528f0`, `0x14e865400`, `0x1511c24c0`; what their bodies do is INFERRED from old notes or UNKNOWN, never PROVEN below boundary.

#### Short answer

- **(a) What ties a module or a drawn field to its main building in Anno 117:** there are **three carriers**, for runtime/save, drawn-field save record, and copy/stamp (pipette) record:
  1. **Main building → its module objects (runtime and save): component/property 346 `ModuleOwner`.** In memory its record has a vector at **`+0x10..+0x18`** of 8-byte entries, each the **object ID `q[moduleObj+0x80]`** of one module. It is filled/removed by `CPropertyModuleOwner::ChangeModuleRegistration 0x143602810` (`0x143602a1f s_b20 = q[moduleObj+0x80]`; push at `0x143602a33 q[q[arg1+0x18]] = q[s_ae0+0x80]`; insert/erase in `arg1+0x10..+0x18`; callers list 7 functions: below boundary `0x143600110`, `0x143707900`, `0x143707ad0`, `0x143731850`, `0x143737d20` plus protected `0x14fe68570`/`0x14fe6cae3` whose bodies were not read). Readers resolve each entry through `0x143176430(island, id, 33)` (e.g. `0x143726370` calls it at `0x1437264e2`); `0x143382190` does NOT call `0x143176430` directly: it calls `0x143382050` at `0x1433821db`, which resolves via `0x143176430(...,127)` at `0x143382070`. In a saved game it is serialized as **`ModuleOwner/BinArray`** (`0x143601720`; save branch `0x143601aa5`, decode branch `0x143601810..`): n u64 steps that rebuild the module object IDs, plus the final 8 bytes = two u32 1-based special indices (`AdditionalModule` record +0x28, `FertilizerModule` +0x38; 0 = none) (Job 200, confirmed today below boundary).
  2. **Drawn field → its main building (save record): tag `ModuleOwner` at the field record's `+0x68`.** The polygon/field record serializer `0x142c75be0` writes/reads the tag literally `"ModuleOwner"` (`0x14563bc60`) at `0x142c7605f` through the 16-byte object-reference helper `0x142c97830` into field record **`+0x68`** (16 bytes = object ID at +0 plus qword at +8). That reference is resolved by `0x1437c4a40(&field+0x68)` in `0x142c77650` (`0x142c777c7`): if resolved, the field's order record gets the **48-bit building object number** `((u16(s_88>>32)<<32) | s_88)` (`s_68`, computed at `0x142c777e4`; copied into field record **`+0x14`** by `0x14b019f98`, Job 142); if not resolved `s_68 = 0` (`0x142c777e9`). `+0x14` is used (and `0x14b022300` is protected/UNKNOWN today) for grouping fields that share a fence (Job 142).
  3. **Copy/stamp (`PipetteData`, player stamps and the MoveBuilding/Copy record): tag `ComplexOwnerID`, an 8-byte qword, at two offsets.** The stamp/pipette serializer `0x143522270` writes under `PipetteData` the tags `StampVersion`, `BuildingInfo` (via `0x14353ace0`), `MeshGraphData`, `Polygons` (via `0x14353b1e0`), `DragRectCenter`:
     - **`BuildingInfo`** entries (stride **0x60 B**, vector at stamp+0x20): `ComplexOwnerID` is at entry **`+0x44`**, written/read by `0x14357b020` (at `0x14357b1fa`, tag string `0x145742110`, qword helper `0x142c969a0`; same helper as the save `ID` field).
     - **`Polygons`** entries (stride **0x60 B**, vector at stamp+0x5f8): `ComplexOwnerID` is at entry **`+0x3c`**, written/read by `0x14357b250` (at `0x14357b40b`, same tag and qword helper; other fields there: GUID +0, PreviewType +4, SubTileGrid +8, RelativePos +0x30, IsDiagonal +0x38, CreateRect +0x48).
- **(b) What the value is:** **a 64-bit object ID (object number), not a list index and not a position.** `0x14357b020`/`0x14357b250` read/write it with the 8-byte ID helper `0x142c969a0`; ''s own object ID, written at `0x143519289`) and each `Polygons` entry built from a module by `0x1435199b0` gets `+0x3c = q[mainObj+0x80]` (the main building's object ID, written at `0x143519bb6`). `0` means **no owner/buildings without an owner** (in placement finalization `0x14351b640` an entry with `ComplexOwnerID == 0` is skipped from owner matching; polygons with no matching building get owner reference 0). Positions are separate fields (`Pos`/`Dir`/`RelativePos`/`SubTilesGrid`/`BoundingRectWS`), not this link.
- **(c) What happens when the main building is taken away or moved:**
  - **Taken away (demolish/destroy) — order: modules first, then the building.** `0x143382190(obj, flags)` with bit 15 set (demolish flags `0x3ffb0`): at `0x1433821a3` tests bit 15, at `0x1433821b0` gets property 346 (`arg1.vt2(346,1)`), loops its vector `+0x10..+0x18` (stride 8) and at `0x1433821db` calls `0x143382050(q[v1], flags & 0xffff7fff)` for each module ID; `0x143382050` resolves the module (`0x143176430(...,127)`) and calls `0x143382190(module, flags without bit 15)` (so modules are destroyed recursively, each with its own bit 15 clear), then the loop ends and the main object continues: call `0x14e865400` with main `+0x9c/+0xa4` at `0x143382261`, optional event path `0x1433822df`, else call `0x1511c24c0(&s_28, 2, arg2)` at `0x143382354` (both `0x14e865400` and `0x1511c24c0` are protected ≥ `0x1478ed000`; their bodies were NOT read, old Job 142 lead only → UNKNOWN what they do). Thus **all module objects of the farm (pasture/dry field modules are module objects in component 346) are destroyed first in vector order, then the main building** (Job 143 confirmed today). For a **drawn polygon field** (a field record with `ModuleOwner` reference at +0x68) no removal call sits in `0x143382190`: once the owner object is gone, its reference fails to resolve (`0x1437c4a40`) and its owner number `+0x14` becomes 0 when the order is rebuilt; **what removes the drawn field record itself on destroy is UNKNOWN/not found in this piece** (not in `0x143382190`; protected code not read).
  - **Moved:** the MoveBuilding click `0x142fe12c0` initialises a copy record (`0x143518510` at `0x142fe15aa`), fills it per selected object (`0x143518d60`) and stores it as `CPipetteInfo` (`0x143518a50(manager+0x170, &s_be8, 1)` at `0x142fe1d15`), starting build mode `117653 MultiCopyDummy` (`0x14314d520` at `0x142fe1ce7`). In `0x143518d60`, for each selected object it adds a `BuildingInfo` entry with `ComplexOwnerID +0x44 = own object ID` and then, through component 346 module IDs (`0x143076160` list) for modules whose asset's Polygon block is absent or has `Category != 3` (only `Category == 3` is skipped at `0x14351945f`), adds `Polygons` entries via `0x1435199b0(arg1, moduleObj, q[mainObj+0x80], ...)` with `ComplexOwnerID +0x3c = main building's old object ID` (plus relative position, IsDiagonal, CreateRect, grid cells `+0x18`, `+0x20`, `+0x28`). So **the fields of a moved building are collected with it as `Polygons` entries whose `ComplexOwnerID` is the building's old ID**. At placement finalization `0x14351e8a0` → `0x14351b640`, each `Polygons` entry with `b[entry+0x45] != 0` has `q[entry+0x3c]` compared with every `BuildingInfo` entry's `q[entry+0x44]` (`0x14351c8fc`); on equality `v47 = q[buildingEntry+0x20]` (that building entry's object reference, `0x14351c955`) and `0x143070960(..., v47, 2, ...)` is called at `0x14351cb3c`; `0x143070960` resolves `arg7` via `0x14306bcd0(t2, arg7, 127)` (`0x143070a08`) and gets the owner's property 346 (`0x143070a20`) to add the polygon subtiles to that owner. If no building entry matches, `v47 = 0` (ownerless polygon). **Original building/field removal at the end of a move was not traced here (UNKNOWN; Job 223, old Job 143 `0x14351e8a0`/`0x14f905140`)**, so the moment old fields disappear is not claimed.
- **Viewer today (read only):** `rust/files/src/scene.rs` is the viewer's own scene list (`Stand { cfg, x, z, turn }`, format `anno-asset-browser-scene` 1.0); it has no owner/module/field link in the saved scene. `rust/files/src/layouts.rs` reads the 1800 `BuildingInfo/ComplexOwnerID` for stamps (`stamp`, line 326) and reads 117 saved-city `ModuleOwner/BinArray` steps (lines 10-15) and drawn fields (its comment line 15 cites `Polygons/ModuleOwner/ObjectID`); `rust/app/src/fields.rs:109` groups drawn fields by the same owner building for fences (comment cites `0x14b022300`, +0x14). No code in `rust/` writes or reads the 117 `ComplexOwnerID` tag, the 117 `Polygons` `ComplexOwnerID` +0x3c, or the copy/move matching (`0x14351b640`/`0x143518d60`).

#### Proof and field layout (what the code does)

**(1) Main building's `ModuleOwner` (property 346) — runtime and save.**
- Property getter/serializer: `0x143601720` (property 346 component; vtable table `0x14574de08`) writes/reads `BinArray` on save/load: save branch `0x143601aa5..` builds `n*8+8` bytes from module IDs: `step[0] = m[0]`, `step[i] = m[i] - m[i-1] - 1` (mod 2^64), then two u32 indices of `record+0x28` (AdditionalModule) and `record+0x38` (FertilizerModule), 1-based, 0 = none (`0x143601b94 sub rax,r8`, `0x140459030` appends, `0x143601bd8/0x143601beb` u32 indices, `0x143601c37 call 0x148282980`). Load side `0x143601810..` decodes steps into the vector at `arg1+0x10..` (`0x1436018d1 q[q[arg1+0x18]] = home_18`; `0x1436019a8 q[arg1+0x28] = q[q[arg1+0x10] + (idx-1)*8]`), last 8 bytes -> two indices.
- Runtime list: `CPropertyModuleOwner::ChangeModuleRegistration 0x143602810` (`arg1` component, `arg2` module object, `arg3` event 0..7): guard `q[arg2+8]` module object with config; `q[arg2+0x80]` = module object ID stored in `s_b20` (`0x143602a1f`); inserts into vector `arg1+0x10..+0x18` (push `q[arg1+0x18]` at `0x143602a33`, or insert at `v11` with move `0x143602a50..a66`, grow at `0x143602a83 call 0x140aa50f0`); removal at `0x143602a96..`; also counters `+0x50` and `+0x70/+0x74/+0x78`.
- Consumers: `0x143726370` at `0x143726449` `r3 = host.vt2(346,1)`; loops vector `+0x10..+0x18` in 8-byte steps (`0x143726490..594`), resolves each module with `0x143176430(island, id, 33)` (`0x1437264e2`). `0x143382190` destroys the same vector (below). `0x143176430` (317 B) validates the object ID (`t1 = (u16(id>>32)<<32) | (id & 0xffff000000000000) | id`; registry lookup `q[island+0x40].vt2(..., t1, ...)`; checks `u16(r1) == (id.y & 0x3f)`; `0x14306bcd0(t3, id, arg3)` returns object) — this is an **object ID** lookup, not a tile lookup.

**(2) Drawn field record in a save.**
- Field/polygon record serializer `0x142c75be0` (1300 B, called from `0x1430ce4d0`): tags GUID `+0x0` (`0x1403f7790`), Type `+0xc`, CreateStartPos `+0x24`, SubTileCount `+0x2c`, BoundingRectWS `+0x30`, SubTilesGrid `+0x40`, **`ModuleOwner` at `+0x68`** (`0x142c7605f`, helper `0x142c97830`; tag string `0x14563bc60`), IsInvalid `+0x78`, IsDiagonal `+0x79`.
- `0x142c77650` builds the field order for drawing/fence: `s_88 = q[field+0x68]`, `s_80 = q[field+0x70]` (`0x142c7770c/714`); `r6 = 0x1437c4a40(&s_88)` (`0x142c777c7`); if resolved `s_68 = (u16(s_88 >> 32) << 32) | s_88` (`0x142c777e4`), else `s_68 = 0` (`0x142c777e9`); `s_68` is passed in the order struct (`&s_78`) to `0x14a29e690` (protected ≥ `0x1478ed000`, body NOT read); old Job 142` `0x1437c4a40` resolves a 16-byte object reference: builds ID `(((w[+6]*0x10000)|w[+4])<<32)|i[+0]` (`0x1437c4a7c`) and looks it up through the island/session object registry; returns 1 if found, 0 otherwise. So the save link is the 16-byte object reference at field `+0x68`, and the runtime/fence owner number is the 48-bit object number at field `+0x14`.
- `0x14b022300` (shared-fence helper that reads `+0x14`) is **protected `>= 0x1478ed000`, body UNKNOWN today** (Job 142/214 marks); only its caller and the `+0x14` value are below boundary.

**(3) Copy/stamp / pipette record (`PipetteData`, `BuildingInfo` and `Polygons` with `ComplexOwnerID`).**
- `0x143522270` (stamp/pipette data serializer, called from `0x142ffc6d0` and `0x14308dad0`; the outer stamp JSON serializer is `0x142ffb950` that writes Name (`0x142ffb982`), FolderName (`0x142ffb995`), RegionGUID (`0x142ffb9d6`), **PipetteData** (`0x142ffba78`), IconGUID (`0x142ffba93`), CreationTime (`0x142ffbb49`); `0x142ffbb90` writes the `PipetteData` tag (`0x142ffbfb1`) and calls `0x14308dad0` at `0x142ffbfe0`; `0x142ffd380` does JSON `"Json IO"`/`"ToJson"`/`"FromJson"` and logs `"Save current stamp"` at `0x142ffd77a`; `"In this folder, the game stores your stamps"` is in `0x143001e30` at `0x14300206a`): writes/reads:
  - `StampVersion` (`0x1403f7790` at `0x1435222ce`), `BuildingInfo` (`0x14353ace0` at `0x14352230c`), `MeshGraphData`, `Polygons` (`0x14353b1e0` at `0x143522447`), `DragRectCenter` (`0x1403f8360` at `0x14352249b`).
  - `0x14353ace0` iterates `arg3` (vector at stamp+0x20) in **0x60-byte steps** (`(q[arg3+8]-q[arg3])/96`, `v3 += 0x60`) and calls `0x143573e80(arg1, &key, q[arg3]+v3)`. `0x143573e80` -> `0x14357b020`: writes `Pos` (`0x1403f8360` at `0x14357b07a`), `Dir` (`0x142ee7c30` at `0x14357b0b8`), `GUID` (`0x1403f7790` at `0x14357b0f9` -> `+0xc`), `Skin` (`0x1403f78e0` at `0x14357b13a` -> `+0x10`), `Variation` (`0x1403f7790` at `0x14357b17b` -> `+0x14`), `IsBluePrint` (`0x1403f7e00` at `0x14357b1bc` -> `+0x18`), **`ComplexOwnerID`** (`0x142c969a0` at `0x14357b1fa` -> **`+0x44`**, qword), `RotateRandomly` (`0x1403f7e00` at `0x14357b23b` -> `+0x19`).
  - `0x14353b1e0` iterates `arg3` (vector at stamp+0x5f8) in 0x60-byte steps and calls `0x143574230` -> `0x14357b250`: writes GUID `+0`, PreviewType byte `+4` (`0x14357b2aa 0F B6 43 04`; serialized through the 4-byte helper from a zero-extended temp), SubTileGrid `+8` (`0x142c97720`), RelativePos `+0x30` (float2 via `0x1403f8360`), IsDiagonal `+0x38` (byte), **`ComplexOwnerID`** (`0x142c969a0` at `0x14357b40b` -> **`+0x3c`**, qword), CreateRect `+0x48` (`0x142c975d0`).
- Building a copy/move record: `0x143518510` (init) clears/starts a 0x690-ish record (`arg1+0x20` BuildingInfo vector, `arg1+0x5f8` Polygons vector, `+0x610` DragRectCenter, `+0x618` extra vector, `+0x38` MeshGraphData, `+0x640` flag). `0x143518d60` (per selected object `arg2`, called from MoveBuilding click and stamp code) adds one `BuildingInfo` entry at `q[arg1+0x28]` (grows to next +0x60):
  `f[+0x0..+7] = (f[obj+0x9c], f[obj+0xa4])`, `b[+8] = direction octant` (`0x142266620(f[obj+0xa8])`), `i[+0xc] = i[obj+8]` asset GUID, `i[+0x10] = i[obj+0x94]` skin, `i[+0x14] = i[obj+0x90]` variation, `b[+0x18] = blueprint` (`(i[obj+0xb4]>>5)&1`), `b[+0x19] = v34`, `+0x20/+0x28 = 0`, `+0x30 = v31`, `w[+0x40] = 0x100`, **`q[+0x44] = v35`: part 340 → `q[part340+0x10]` (via `0x143707a40` at `0x143519205`), else part 346 with `0x1436042f0>0` → `q[obj+0x80]`, else 0** (`0x143519289`; see (b)), `d[+0x4c] = s_fc`, `i[+0x54] = s_f4`, `b[+0x58] = s_f0`. Then for the object's `ModuleOwner` (`r18 = obj.vt2(346,1)` at `0x1435191ec`): `0x143076160(v39, &s_e8, q[q[v36+8]+0x80], 0)` collects module entries (`0x143076160` walks a list and matches object ID `((u16(q[v1+0x90]>>32)<<32)|(q[v1+0x90]&0xffff000000000000)|i[q[v1+0x90]]) == id`); the loop `0x143519420..0x14351948a` takes each module object `t11 = q[v40]`; if the asset has a `Polygon` block (`0x14c5528f0` property 426) and `w[+0x2a] == 3` (`0x14351945f`), it skips adding a Polygons entry (goto 0x14351948a); otherwise it calls **`0x1435199b0(arg1, t11, q[arg2+0x80], &s_168)`** (`0x143519485`) with the main building's object ID as `arg3`. `0x1435199b0` writes a 0x60-byte `Polygons` entry at `q[arg1+0x600]`: asset `i[module]` at +0, type byte at +4 (`(b[+0xc]==1)+2`), grid pointer/rect at +8/+0x10, cells at +0x18/+0x1c/+0x20/+0x28, relative pos at +0x30/+0x34 (from `arg4`), IsDiagonal at +0x38, **`q[+0x3c] = arg3` (main building's object ID, `0x143519bb6`)**, flags at +0x44/+0x45 (`0x143519bbe/bc5`), CreateRect at +0x48, `i[+0x58]`.
- Placement finalization `0x14351b640` (called from `0x14351e8a0` at `0x14351ea2a`; `0x14351e8a0` called from `0x14350be10` at `0x14350bf0d`): loops the `BuildingInfo` vector (`arg1+0x20`, stride 0x60; `v14+0x20` = object reference, `b[+0x40]` valid flag, `q[+0x44]` = ComplexOwnerID, `b[+0x45]` polygon flag):
  - for valid entries it read `q[v14+0x44]` (as 64-bit via `((w[+0x4a]*0x10000|w[+0x48])<<32)|i[+0x44]`) and compares with `t6` (initial 0 at `0x14351bb09`); nonzero keys are grouped through `0x14356af90(&s_628+0x2b0, v14+0x44)` (`0x14351c756`) and `0x142c9ca10(&s_628+0x2b0, ...)` (`0x14351c6a0`); entries with key 0 skip that grouping (`0x14351c660`, `0x14351c749`).
  - for each `Polygons` entry `v43` (stride 0x60 at `arg1+0x5f8`): if `b[v43+0x45] == 0` skip (`0x14351c89b`); else compare `v55 = q[v43+0x3c]` (full qword) with `q[v52+0x44]` of each `BuildingInfo` entry `v52` (`0x14351c8fc`); on match `v47 = q[v52+0x20]` (`0x14351c955`, that building entry's object reference), on no match `v47` stays 0; then call `0x143070960(q[ctx+0x148], i[v48], v58, 0, &rect, &pos, v47, 2, ..., b[v48+0x38], 0, &callback)` at `0x14351cb3c` — `arg7 = v47` is the owner object reference passed to the polygon field manager.
  - `0x143070960` (3004 B): `t3 = ((((arg7>>48)*0x10000)|u16(arg7>>32))<<32)|arg7` (`0x143070a00`); if nonzero, resolves owner object `0x14306bcd0(t2, arg7, 127)` (`0x143070a08`), then `r2 = owner.vt2(346,1)` (`0x143070a20`) and registers the field subtiles on the owner's `ModuleOwner` (and DryReplacement logic).

**(4) Order on destroy.**
- `0x143382190` (466 B): `0x1433821a3 if ((flags>>15)&1)==0 skip module loop`; `0x1433821b0 r1 = obj.vt2(346,1)`; `if r1 == 0 or q[r1+0x10]==q[r1+0x18] skip`; loop `0x1433821d6..1e7` over vector entries; `0x1433821db call 0x143382050(q[v1], flags & 0xffff7fff)`; then after loop: snap (`0x143382261 0x14e865400(v3, &{f[obj+0x9c], f[obj+0xa4]})`), event test (`0x1433822bf..2e7` `0x143d1bff0/0x143d1be00`), else `0x143382354 r9 = 0x1511c24c0(&s_28, 2, flags)`. `0x143382050` (109 B): resolves `0x143176430(...,127)` and calls `0x143382190(object, flags)`; so each module ID is resolved and destroyed first, with bit 15 cleared (`flags & 0xffff7fff`) so a module does not loop its own modules, then the main object's continuation runs. `0x142ce4d40` builds destruction context and calls `0x143382050(q[obj+0x80], 0x3ffb0)` (`0x142ce530e`); demolition loop `0x142fde810` -> `0x142fdfeb0` -> `0x142ce4d40` at `0x142fe0389`.

#### Address / byte table (what code does in engine · viewer today · finds again)

Viewer facts read from current `rust/files/src/scene.rs`, `rust/files/src/layouts.rs`, `rust/app/src/fields.rs` (read only). No viewer code changed.

| Address · bytes / key | What code does in the engine | Viewer today | Finds again |
|---|---|---|---|
| `0x143601720` (CPropertyModuleOwner serializer; save `0x143601aa5`; `0x143601ad2 lea rdx,[rdx*8+8h]`; `0x143601b94 sub rax,r8`; `0x143601c37 call 0x148282980`; load `0x143601810..`; `0x1436018d1 q[q[arg1+0x18]]=home_18`; `0x1436019a8 q[arg1+0x28]=...`; `0x1436019b4` second index) | `CPropertyModuleOwner` save/load: `ModuleOwner/BinArray` = n u64 steps of module object IDs + last 8 bytes two u32 1-based special indices (AdditionalModule +0x28, FertilizerModule +0x38; 0 none); load rebuilds vector `+0x10..`; Job 200 confirmed today. | `rust/files/src/layouts.rs:10-15,313+` reads `ModuleOwner/BinArray` steps from 117 saved cities for modules, last 8 B not treated as module. | `BinArray` tag `0x1456fb368`, string `CPropertyModuleOwner`; `0x143601810` step decode; Job 200 |
| `0x143602810` (2964 B; `0x143602a1f s_b20 = q[s_ae0+0x80]`; `0x143602a33 q[q[arg1+0x18]] = q[s_ae0+0x80]`; vector `arg1+0x10..+0x18`; `0x143602a83 0x140aa50f0`; `0x143602ab4` removal push) | `CPropertyModuleOwner::ChangeModuleRegistration`: inserts/removes module **object ID** `q[moduleObj+0x80]` into owner's vector `+0x10..+0x18` (stride 8), increments `i[arg1+0x48]` only when it assigns a free slot (`0x1436029b6..9bc`); it does NOT touch `+0x50/+0x70/+0x74/+0x78` (those counters are read by `0x1436042f0` at `0x143519217`; 7 callers incl. protected `0x14fe68570`/`0x14fe6cae3`, bodies not read). | Not used; `rust/files/src/scene.rs` has no runtime module list (Stand cfg/x/z/turn only); `layouts.rs` reads saved ID lists. | `q[obj+0x80]` store at `0x143602a1f/a33`; vector offsets; callers list in Job 214/104 |
| `0x143726370` (at `0x143726449..594`: `r3 = host.vt2(346,1)`; vector `+0x10..+0x18` stride 8; `0x1437264e2 call 0x143176430(...,33)`) | Owner FeedbackController apply: walks owner's component 346 module IDs (8 B each), resolves module object with `0x143176430(island,id,33)`, propagates owner's packed sequence/working state to Mesh-only modules. | Not used. | `vt2(346,1)`; `0x143176430(...,33)`; vector `+0x10/+0x18` |
| `0x143176430` (317 B; `0x14317646b t1=(u16(arg2>>32)<<32)|...`; `0x143176487 if u16(r1)!=(arg2.y&0x3f)`; `0x1431764d1 0x14306bcd0(t3,arg2,arg3)`) | Resolves an object by its 64-bit object ID/handle: registry lookup `q[island+0x40].vt2(...,t1,...)`, checks low kind bits, returns object via `0x14306bcd0`. | `layouts.rs` resolves 117 saved objects by `ID` (its own map); no handle resolver. | `0x143176487` check; `0x14306bcd0` call |
| `0x142c75be0` (1300 B; `0x142c7605f 0x142c97830(arg2,&s_48,arg1+0x68)`; `0x142c760ac "IsDiagonal"`; `0x142c760e1` writes `+0x79`) | Save serializer of drawn field/polygon record: tags GUID +0, Type +0xc, CreateStartPos +0x24, SubTileCount +0x2c, BoundingRectWS +0x30, SubTilesGrid +0x40, **`ModuleOwner` at +0x68** (16-byte object reference, helper `0x142c97830`), IsInvalid +0x78, IsDiagonal +0x79. | `layouts.rs` reads 117 drawn fields from saved city `Polygons/ModuleOwner` (comment lines 14-15); `rust/app/src/fields.rs` draws them. | tag string `0x14563bc60` at `0x142c7605f`; helper `0x142c97830` |
''s owner reference at `field+0x68` via `0x1437c4a40`; if found writes 48-bit building object number into order/field record +0x14 (Job 142: `0x14b019f98`), else 0; used for fence sharing (`0x14b022300`, protected). | `rust/app/src/fields.rs:109-110` groups fields by same owner building (`is_fence` extra filter INFERRED; comment cites +0x14). | call `0x1437c4a40`; computation `0x142c777e4`; zero `0x142c777e9` |
| `0x1437c4a40` (529 B; `0x1437c4a7c` builds ID from arg1+0/+4/+6; `0x1437c4aa6 q[thread+0x1c0].vt2`; `0x1437c4b05 r3=v2.vt3`) / `0x1437c4a10` (36 B; `0x1437c4a19 call 0x1437c4a40`; `0x1437c4a33 return q[arg1+8]`) | Resolves a 16-byte object reference `{ID qword, qword +8}`: forms object ID from `[+0]` low dword, `[+4]` word, `[+6]` word; looks up in session object registry; returns 1 found, 0 otherwise. `0x1437c4a10` returns the object pointer `q[arg1+8]` when `0x1437c4a40` succeeds, else 0. | Not used for 117 fields (viewer reads IDs directly from saves). | `0x1437c4a7c` ID form; `0x1437c4a20` success; `0x1437c4a33` object getter |
| `0x143522270` (581 B; `0x1435222ce StampVersion`; `0x14352230c 0x14353ace0 -> BuildingInfo`; `0x143522447 0x14353b1e0 -> Polygons`; `0x14352249b DragRectCenter`) | Stamp / `PipetteData` data serializer (called by `0x142ffc6d0` and `0x14308dad0`): writes/reads StampVersion, BuildingInfo, MeshGraphData, Polygons, DragRectCenter; entry serializers `0x143573e80->0x14357b020` (`ComplexOwnerID` +0x44) and `0x143574230->0x14357b250` (`ComplexOwnerID` +0x3c). | Not used; 1800 stamp reader in `layouts.rs::stamp` reads `BuildingInfo/ComplexOwnerID` from 1800 stamps, not 117 `PipetteData`. | tag names `StampVersion`/`BuildingInfo`/`Polygons`/`PipetteData`; `0x14357b1fa` (+0x44), `0x14357b40b` (+0x3c) |
| `0x143573e80`/`0x14357b020` (265/560 B; `0x14357b1c8` lea `"ComplexOwnerID"`@`0x145742110` (`48 8D 05 41 6F 1C 02`); `0x14357b1fa 0x142c969a0(... arg2+0x44)`) | `BuildingInfo` entry serializer (0x60 B, called per entry from `0x14353ace0`): Pos, Dir, GUID +0xc, Skin +0x10, Variation +0x14, IsBluePrint +0x18, **ComplexOwnerID qword +0x44**, RotateRandomly +0x19. | Not used for 117; 1800 reader uses 1800 stamp tag. | tag string `0x145742110`; qword helper `0x142c969a0`; offset `+0x44` |
| `0x143574230`/`0x14357b250` (265/526 B; `0x14357b3d2 "ComplexOwnerID"@0x145742110`; `0x14357b40b 0x142c969a0(... arg2+0x3c)`) | `Polygons` entry serializer (0x60 B, called per entry from `0x14353b1e0`): GUID +0, PreviewType byte +4 (`0x14357b2aa 0F B6 43 04`), SubTileGrid +8, RelativePos +0x30, IsDiagonal +0x38, **ComplexOwnerID qword +0x3c**, CreateRect +0x48. | Not used. | tag string; offset `+0x3c`; qword helper |
| `0x143518510` (init) / `0x143518a50` (clone) / `0x143518d60` (`0x143519289 q[t8+0x44]=v35`; `0x143519485 0x1435199b0(arg1, t11, q[arg2+0x80], ...)`; `0x143519402 0x143076160`; `0x1435194b2` branch) | Copy/stamp record builder: `0x143518510` initialises `BuildingInfo` vector +0x20, `Polygons` vector +0x5f8, flags; `0x143518a50` clones a whole record (including +0x20/+0x5f8); `0x143518d60` adds one building entry (`+0x44`: part 340 → `q[part340+0x10]`; else part 346 with `0x1436042f0>0` → `q[obj+0x80]`; else 0) and its polygon field entries (module list from component 346 via `0x143076160`; `0x1435199b0` writes +0x3c = main building ID) for each selected object. | Not used; `rust/files/src/scene.rs` has no copy/stamp/move record with BuildingInfo/Polygons; `layouts.rs` only reads shipped stamps. | `0x143519289` (+0x44 store); `0x143519485` call; `0x143519bb6` (+0x3c store in `0x1435199b0`) |
| `0x1435199b0` (629 B; `0x143519bb6 q[t9+0x3c]=arg3`; `0x143519bc5 b[t9+0x45]=s_73`; `0x143519ba8/0x143519bad` pos +0x30/+0x34; `0x143519bb2 b[+0x38]`) | Builds one `Polygons` entry from a module object (`arg2`) for the polygon field manager: asset id +0, type +4, grid/cells +8..+0x28, relative pos +0x30/+0x34, IsDiagonal +0x38, **ComplexOwnerID +0x3c = arg3 (main building object ID)**, flags +0x44/+0x45, CreateRect +0x48, grid cells +0x58. | Not used. | `0x143519bb6`; `0x143519485` caller |
| `0x14351b640` (9946 B; `0x14351c8fc` compare `q[v52+0x44]==v55`; `0x14351c955 v47=q[v52+0x20]`; `0x14351cb3c call 0x143070960(...,v47,2,...)`; `0x14351c660/749` skip ComplexOwnerID==0; `0x14351c756 call 0x14356af90`) | Placement finalization (for ghost placement and pipette/stamp placement via `0x14351e8a0`): matches each `Polygons` entry ComplexOwnerID +0x3c to a `BuildingInfo` entry ComplexOwnerID +0x44; uses that entry's object reference as owner (`v47`) passed to polygon field manager `0x143070960`; groups entries by nonzero ComplexOwnerID. | Not used. | `0x14351c8fc`, `0x14351c955`, `0x14351cb3c` |
| `0x143070960` (3004 B; `0x143070a00` builds owner ID from arg7; `0x143070a08 0x14306bcd0(t2,arg7,127)`; `0x143070a20 vt2(346,1)`) | Polygon field manager: resolves `arg7` owner object reference; gets owner's property 346 `ModuleOwner`; adds polygon subtiles to owner's counters/lists (also DryReplacement handling). | Not used. | `0x143070a08`, `0x143070a20`; caller `0x14351cb3c` |
| `0x143382190` (466 B; `0x1433821a3` bit15 test; `0x1433821b0 vt2(346,1)`; `0x1433821db call 0x143382050(q[v1], arg2&0xffff7fff)`; `0x143382261 0x14e865400` protected; `0x143382354 0x1511c24c0` protected) / `0x143382050` (109 B; `0x143382070 call 0x143176430(...,127)`; `0x14338207f call 0x143382190`) | Destroy object: when flags bit15 set (demolish `0x3ffb0`), first resolves and destroys every module object in component 346 vector (module IDs resolved by `0x143176430(...,127)`), in vector order, with bit15 cleared for the recursive call; then calls `0x14e865400`/`0x1511c24c0` (both protected, NOT read, UNKNOWN body). | Not used; viewer `plot.rs` removes objects immediately (Job 220/223). | `0x1433821db`; `0x1433821b0`; `0x143382050` |
| `0x143076160` (376 B; `0x1430761e0` walks list; `0x143076207` compares object ID; pushes `v1+0x28`) | Collects a list of entries (8-byte pointers) matched by object ID from a list tree (used by `0x143518d60` at `0x143519402` to list component 346 module objects for copy/move); not a removal. | Not used. | `0x143519402` caller; ID compare `0x143076207` |
| `0x1435199b0`'s flag `b[+0x45]` (set from `s_73` at `0x143519bc5`) and `0x14351b640` `0x14351c89b` test | polygon entry is only attached to an owner building when this flag is nonzero; otherwise skipped (owner 0). | Not used. | `0x14351c89b`; `0x143519bc5` |

#### Old-doc marks (read again 2026-12-30; old files not edited by this piece)

- **`ANNO117-OBJECT-CONDITION-BITS.md` Job 142 (lines 1885-1890)** — **confirmed 2026-12-30**: `0x142c77650` takes field `+0x68` ModuleOwner reference, resolves via `0x1437c4a40`, computes building number `s_68` (`0x142c777e4`) into order struct; copy to +0x14 sits behind protected `0x14b019f98`/`0x14a29e690` → INFERRED/UNKNOWN below boundary; `0x14b022300` shared-fence helper is protected/UNKNOWN (as D13/Job 214 mark already says). **Add:** save tag is literally `ModuleOwner` at field record +0x68 (`0x142c7605f`, 16-byte ref via `0x142c97830`); value is 48-bit building object number `(u16(s_88>>32)<<32)|s_88`; 0 if unresolved.
- **`ANNO117-OBJECT-CONDITION-BITS.md` Job 200 (lines 3840-3847, 3882)** — **confirmed 2026-12-30** for `ModuleOwner` serializer `0x143601720`/decoder `0x143601810`, BinArray step encoding n*8+8 bytes, last 8 bytes two u32 1-based special indices; **add** the runtime vector `+0x10..+0x18` holds `q[moduleObj+0x80]` object IDs, written by `ChangeModuleRegistration 0x143602810` at `0x143602a33`.
- **`ANNO117-OBJECT-CONDITION-BITS.md` Job 143 (lines 3932-3940, 3959)** — **confirmed 2026-12-30**: `0x143382190` with bit15 set loops component 346 vector and destroys modules before main object; `0x1433821db` passes `flags & 0xffff7fff` so modules destroy recursively; **add** the vector entries are 8-byte module object IDs and fields that are module objects (pasture/dry field modules) are among them; drawn polygon field record removal on destroy not found/UNKNOWN.
- **`ANNO117-OBJECT-CONDITION-BITS.md` Job 214/214A and D13** — confirmed the below-boundary facts used here (`0x143070960` polygon field builder, owner ref arg7, component 346 counters); above-boundary fence helper `0x14b022300` stays UNKNOWN.
- **`rust/files/src/layouts.rs` lines 10-15 (viewer comment)** — matches today's exe below boundary: `ModuleOwner/BinArray` steps are module object IDs; a 117 drawn field names its building (`Polygons/ModuleOwner/ObjectID`) — i.e. field record `ModuleOwner` at +0x68 (object ID qword) — and 1800 stamp `BuildingInfo/ComplexOwnerID` is the 1800 piece (222A), not carried here.
- **No WRONG found** in the old statements checked here; `ANNO117-05-CONFIG`/Job 200's old counts were not recounted in this piece (old lead only).

#### UNKNOWN / not read

- **Removal of a drawn polygon field record when its main building is destroyed:** no call in `0x143382190`; polygon field manager/record destruction trigger not found below boundary; protected code (`>= 0x1478ed000`) not read.
- **Removal/fate of original building and drawn fields when a MoveBuilding finalizes:** `0x14351e8a0`/`0x14f905140` not traced here (old Job 143 UNKNOWN; Job 223).
- **`0x14356af90`/`0x142c9ca10` grouping map internals** read at short level only; exact owner→dependent list consumers beyond `0x14351b640` not traced.
- **Protected `>= 0x1478ed000`:** `0x14b022300` (shared fence), `0x14f905140`, `0x14f9...`/other move finalizers not read.
- **Not run / not read:** no shipped 117 defaultstamp `.json` or benchmark saves extracted in this piece (no archive listing counted; old Job 200 counts not re-checked); no game frame, no viewer run, no Binary Ninja. All exe reads below `0x1478ed000`.

**Ran 2026-12-30:** `117 about`/`short`/`code`/`bytes`/`callers`/`refs`/`field` on `0x143601720`, `0x143602810`, `0x143726370`, `0x143176430`, `0x142c75be0`, `0x142c77650`, `0x1437c4a40`, `0x1437c4a10`, `0x143522270`, `0x14353ace0`, `0x14353b1e0`, `0x143573e80`, `0x14357b020`, `0x143574230`, `0x14357b250`, `0x143518510`, `0x143518a50`, `0x143518d60`, `0x1435199b0`, `0x14351b640`, `0x143070960`, `0x143382190`, `0x143382050`, `0x143076160`, `0x14356af90`, `0x142ffbb90`, `0x142ffd380`, `0x142ffc6d0`, `0x14308dad0`; `both about ComplexOwnerID`; read-only checks in `rust/files/src/scene.rs`, `rust/files/src/layouts.rs`, `rust/app/src/fields.rs`. Scratch working files `job222parent` under Temp; no repo file edited except this merge and old-doc marks.

## Job 239 — Anno 1800: which ruin belongs to which house (2026-12-30; subagent 239; installed Anno1800.exe + shipped maindata cfgs/properties/templates; static only)


**Read again by `checks`, 2026-12-31: confirmed, one line WRONG, one rule added.** Confirmed in today's Anno1800.exe: no tag names a ruin's file (the three tags of Anno 117 are neither in the
files nor in the exe); `HasRuinState` (0x1420694d6, asked at 0x140cf02b8), what has it not is destroyed (0x140cf046d); no hit points left leads there (0x140cf302c); the bit of `Ruin` goes up
(0x140cf05f0 to 0x140cf060c); sound 22 (0x140cf075a); smoke and explosions (0x140cf07ec). A house keeps its own file.
**WRONG, 2026-12-31:** "`ruins::dims` likely reads the wrong 0.5". Our pattern ends with the operand of 0x141c9d7b0, and `place(.., 36, 36)` takes that one: 0x14550d7c8 = 0.8. Nothing to change.
**Added, for whoever plays the explosions:** 0x140cf4440 leaves at once when the building has no smoke: least above most (0x140cf46fd), a draw of 0 (0x140cf4711) or an empty list
`RuinSmokeParticles` (0x140cf471f) all go to its end, 0x140cf500d, past the explosions, which begin at 0x140cf4b59. So `ExplosionEffects` go off on entering the ruin state only where smoke rises too: a
house has no smoke (job 239), so none. Not read again: the counts of templates, the props of a container (0x141cbd122).

**Front summary (answer first).**
- **No ruin-file tag exists in Anno 1800** (`RuinStateConfig`, `UsedRuinStateBehavior`, `CustomRuinStateCfg` are Anno 117 `Health` tags — NOT PRESENT in 1800 settings/exe). **A building's ruin is the building's own asset/cfg shown under the `Ruin` render-condition bit;** no size/tier rule picks another file.
- **Gate `Attackable/HasRuinState`** (Boolean default 0) read by `0x142069260` at `0x1420694d6`/`0x1420694e0` into **Attackable cfg `+0x50`** (`0x140077d90`); 63 templates (incl. `ResidenceBuilding`, `FactoryBuilding7`, `HarborDepot`, `OrnamentalBuildingRuin`) and 237 assets.xml entries (236×1, 1×0; assetspc 212×1). `1` = enters ruin state; `0` = destroyed.
- **`Ruin` = RenderConditionIDs no. 26** in `properties.xml` (GlobalBalancing 2001270) → bit **`1 << 25 = 0x02000000 = 33554432`**, stored at component 338 `+0x14`.
- **Trigger:** `CPropertyAttackable::SetHitpoints` `0x140cf2d00` (hp ≤0 (`t6/t7` clamp), obj `+0x58` bit4 clear) → `DeactivateToRuinState 0x140cf0090` at `0x140cf302c`. Guard already ruin `b[+0x3c]&4` at `0x140cf00c9`. If `HasRuinState 1` (or valid module on land): set `b[+0x3c]|=4`, set Pausable 347 bit6, raise bit `1 << (i[[0x1462da328]+0x82c]-1)` = `0x02000000` at `0x140cf05f0..0x140cf0612`, play sound event **22 `BuildingRuined`** at `0x140cf075a`, call `0x140cf4440(property,1)` at `0x140cf07ec` (explosions, ruin smoke, sequence `i[+0xea0]`), send `RuinStateEnteredEvent`. With `HasRuinState 0` (and not module on land) destroys next tick `0x140c164e0(obj,1,0x37ffc)` at `0x140cf046d`. `ActivateFromRuinState 0x140cf0ed0` clears the bit at `0x140cf14b1..b7` (`~t8 & i[+0x14]`) and sends `RuinStateEndedEvent`.
- **What shows in ruin state:** MODELS with `IgnoreRuinState 0` (MODEL `+0x15a`, 17,427/18,054) are collapsed/hidden (`0x141caaf31..f58`, bit 0x20 + IgnoreRuinState); PROPCONTAINER props hidden (`0x141cbd122`); decals darkened by **0.8** (constant `0x14550d7c8`, `0x141c9d7b0`; computed `round(v·0.8)` via `v/255·0.8·255+0.5` at `0x141c9d794..0x141c9d855`; the 0.5 at `0x14550d700` is only the rounding addend — refute fix); parts gated `VISIBILITY_TRANSFORM Conditions 33554432` show. Smoke from `Attackable/RuinSmokeParticles` list (`+0x58..+0x60`), `Min +0x70`/`Max +0x74` (default empty; 19 assets/22 assets.xml occurrences), `RectBorderPercent +0x78`; formula: `n = uniform_int_inclusive[rng](Min,Max)`; half extents from `q[obj+0x30]+0x3a8/+0x3b0` (not proven to be component 338; `vt3(338)` used for position only — refute fix): `halfX = f[objBox+0x3a8]·0.5·(1−border)`, `halfZ = f[objBox+0x3b0]·(1−border)`, X/Z uniform in box around object, yaw `[0,2π)`, path uniform from vector, terrain cell bit8 reject redraw max **25** tries, spawn `0x141c587d0` cmd 0x45, per smoke sequence `seqId=i[settings+0xea0]` via `0x141c59440` at `now+100`, speed 1.0. Explosions only when `dl!=0` from `ExplosionEffects` `+0x80..+0x90`, Min `+0x98`, Max `+0x9C` (default `harbor_generic_xpl_01.cfg`), synchronous `0x141c58910`.
- **Shipped examples:** house **1010343 `residence_tier01`** (template `ResidenceBuilding` `HasRuinState 1`, MaxHP 1500; look 1003911 `residence_tier01_01.cfg`: 1 MODEL `IgnoreRuinState 0`, no ruin-gated part/no smoke) → ruin is itself (model hidden, decal darkened), no other file; harbor **1010519 `harbor_01`** cfg (9 MODELs) has **4 ruin-gated models** (`VISIBILITY_TRANSFORM Conditions 33554432`: 4× `building_rubble_decal/plane_2x1.rdm`, cfg lines 425/476/527/578) + 4 `plane.rdm` models with Conditions 0 and IgnoreRuinState 0 (collapsed, not ruin-only) + 1 ground model (counts 4 ruin-gated/5 others — refute fix); coastal **1010278** `RuinSmokeParticles damage_smoke_01.cfg` Min1/Max3/border0.2. Campaign `burned_ruins/burned_01..06` (asset 101901 "Burned Ruins") and `destruction/destruction_0*` (101957 "Island Ruins", 16 `OrnamentalBuildingRuin`) are standalone map/quest VisualObjects/OrnamentalBuildings, not chosen per house. `burnt_1800.rs` is damage holes (`RenderPropertyFlags` bit 0x10000 at `0x141cc6176`), not ruin mapping.
- **Counts:** PROVEN 15, INFERRED 2, UNKNOWN 4; old marks: assets-and-packages 143 confirmed, sound 2777 confirmed, particles-and-effects 787-792/829-834 confirmed, show-effects-polish 959 "ours to choose" WRONG/clarified (true only for campaign ruin files).


### Job 239 — Anno 1800: which ruin belongs to which house (subagent 239)

Date: 2026-12-30. Static only; installed `Anno1800.exe` (Steam) read with `anno_research.exe 1800 about/short/bytes/tag/class/files`; shipped files read from `maindata` via `files --out` into `job239\files` (properties.xml, templates.xml, residence/harbor/coastal cfgs); existing docs and rust read only. No repo file edited.

## Short answer

**Anno 1800 has no tag that names a ruin file for a building, and no size/tier rule that picks one.** A building's ruin is **the building's own asset and its own `.cfg`**, shown in the render-condition state **`Ruin`**:

- `Attackable/HasRuinState` (Boolean, **default 0**) decides *whether* a building enters ruin state (`1`) or is simply destroyed (`0`). It is read into Attackable config **`+0x50`** by `0x142069260` at `0x1420694d6`/`0x1420694e0` (`0x140077d90(parser, "HasRuinState", rbx+0x50, 0)`). It is set on 63 templates (incl. `ResidenceBuilding`, `ResidenceBuilding7_Colony`, `FactoryBuilding7`, `HarborDepot`, `OrnamentalBuildingRuin`, ...) and directly on 237 assets.xml entries (236×1, 1×0; assetspc 212×1).
- `Ruin` is **RenderConditionIDs no. 26** in `properties.xml` (GlobalBalancing asset 2001270): `Ruin 26` → bit `1 << (26-1) = 0x02000000 = 33554432`. A ruin render-condition mask lives at **component 338 `+0x14`**.
- When hit points reach 0, `CPropertyAttackable::DeactivateToRuinState` **`0x140cf0090`** raises that bit (refute fix: if `HasRuinState 0` but `v8!=0` valid module on land, `0x140cf045b`→`0x140cf02d1` still takes ruin path) (`0x140cf05f0..0x140cf060c`), fires `RuinStateEnteredEvent`, plays sound event **22 `BuildingRuined`** (`0x140cf075a`), runs the ruin smoke/explosion/sequence helper `0x140cf4440` (`0x140cf07ec`). With `HasRuinState 0` it destroys the object next tick (`0x140c164e0(obj, 1, 0x37ffc)` at `0x140cf046d`) unless `v8 != 0` (valid module on land), which branches at `0x140cf045b` → `0x140cf02d1` into the ruin path (refute fix).
- The ruin look is defined **inside the same `.cfg`** by the Ruin bit: every `MODEL` with `IgnoreRuinState 0` (MODEL `+0x15a`, 17,427 of 18,054) is collapsed/hidden (`0x141caaf31..0x141caaf58`), every `PROPCONTAINER`'s props are hidden (`0x141cbd122`), decals are darkened (multiplier from `0x141c9d794` / `ruins::dims`), and parts gated on the Ruin bit show (e.g. rubble-decal planes with `VISIBILITY_TRANSFORM Conditions 33554432`). Smoke comes from the asset's `Attackable/RuinSmokeParticles` list (19 assets/22 assets.xml occurrences; residence template has none; default empty).
- **In Anno 117** the ruin file IS named by the asset (`Health/RuinStateConfig/UsedRuinStateBehavior = ReplaceWithCustomMesh` + `CustomRuinStateCfg`, read by `0x14295d800`/`0x14295f310`). In Anno 1800 these tags are **NOT PRESENT** (`about RuinStateConfig/UsedRuinStateBehavior/CustomRuinStateCfg`: not in any 1800 settings file, no exe reader).
- The files `data/graphics/campaign/buildings/burned_ruins/burned_01..06.cfg` (asset 101901 "Burned Ruins") and `.../destruction/destruction_01...` (asset 101957 "Island Ruins", 101342.. CampaignQuestObject `CQO_Ruins*`) are **static scenario/campaign ruin props** (VisualObject/OrnamentalBuilding/CampaignQuestObject) placed on maps; no shipped table maps a house asset to any of them.

## Shipped examples (PROVEN, data)

- **House**: asset **1010343 `residence_tier01`** (ResidenceBuilding; template `ResidenceBuilding`), values `Attackable > AttackableType IslandBuilding, MaximumHitPoints 1500`. Template `ResidenceBuilding` (templates.xml line 38981) carries `<Attackable><HasRuinState>1</HasRuinState></Attackable>` and `SoundEmitter/DestroySounds 9818756`. Its looks are VisualObjects 1003911 `residence_tier01_01` → `data/graphics/buildings/residence/residence_tier01_01/residence_tier01_01.cfg` etc. (`.cfg` read: 1 MODEL, `IgnoreRuinState 0`; no `33554432` condition anywhere; only `16777216` = `NoInhabitants 25` on two particle COLOR_TRANSFORMs). So its ruin is **itself under the Ruin bit**: the one model is collapsed/hidden, its ground decal is darkened, no ruin mesh part and no ruin smoke is defined for it. No other file is substituted.
- **Ruin-only parts in a building's own cfg**: asset **1010519 `harbor_01`** (HarborDepot; template `HarborDepot` has `HasRuinState 1`), `data/graphics/buildings/special/harbor_01/harbor_01.cfg`: 9 MODELs, of which **4 are gated `<VISIBILITY_TRANSFORM><Conditions>33554432</Conditions>`** (shown **only** in ruin state): 4× `data\graphics\shared_textures\building_rubble_decal\plane_2x1.rdm` (conditions lines 425/476/527/578). The 4 `data\graphics\shared_textures\plane.rdm` models have only `Conditions 0` and `IgnoreRuinState 0` (they collapse/hide in ruin state, not shown-only), plus 1 ground model (`habor_01_ground.rdm`); total 4 ruin-gated + 5 other = 9 (refute fix).
- **Smoke example**: asset **1010278 `coastal_01`** (FactoryBuilding7; template `FactoryBuilding7` has `HasRuinState 1`): `Attackable/RuinSmokeParticles = data/graphics/effects/military/explosions/damage_smoke_01.cfg`, `RuinSmokeParticlesMin 1`, `Max 3`, `RectBorderPercent 0.2`. Its cfg (`coastal_01.cfg`) also has 2 `IgnoreRuinState 1` `shared_textures/plane.rdm` models whose `ORIENTATION_TRANSFORM` has `Conditions 33554432` (placed only when ruin).
- **Campaign ruins**: 101901 "Burned Ruins" (VisualObject, `burned_ruins/burned_01..06.cfg`, includes `scorched_soil_decal.cfg`), 101901/101957 "Island Ruins" (`destruction/destruction_0*.cfg`), 16 `OrnamentalBuildingRuin` assets (e.g. 25901 "CDLC12 Ruin"). These are ordinary placeable/map assets, not chosen by the ruin transition.

## Transition, condition, timing (PROVEN, exe)

1. **Trigger (health 0).** `CPropertyAttackable::SetHitpoints` `0x140cf2d00`: clamp new hp `t6 = i16(arg2)<=0 ? 0 : u16(arg2)`, `t7 = min(i16(w[arg1+0x40]), t6)`, store `w[arg1+0x3e]=t7`; if `i16(t7) <= 0` and `((i[obj+0x58] >> 4) & 1) == 0` → `0x140cf0090(arg1)` at `0x140cf302c`. Other callers of `0x140cf0090`: `0x14089e0c7` (`CIncidentManager::ExecuteIncidentExplosion`), `0x140b10de3`, `0x140b12392`, protected `0x14f4efd9d`.
2. **Already a ruin guard.** `0x140cf0090` returns at `0x140cf00c9` if `(b[arg1+0x3c] & 4) != 0` (dead/ruin bit, also set `|4` at `0x140cf015e` and cleared on reverse).
3. **Ruin or destroy.** Get Attackable config `r10 = 0x14200dd90(obj+0x18)`. If `r10 == 0` or `b[r10+0x50] == 0` (`HasRuinState`, `0x140cf02bc`) → `0x140cf0458`: unless `v8 != 0` (the object is a valid module on land: `0x14200b790(obj+0x18)` and land grid `0x140231c50`/`0x140296d70` checks at `0x140cf024b..0x140cf0289`; if `v8 != 0` it branches at `0x140cf045b` → `0x140cf02d1` into the ruin path), call `0x140c164e0(obj, 1, 0x37ffc)` at `0x140cf046d` (DestructNextGameTick → sound event 7 DestroySounds / collapse, per sound.md). With `HasRuinState 1`: mark `b[+0x3c] |= 4`, call `vt25(arg1,1)`, set Pausable component 347 bit 6 `0x1410a5bc0(...,6,1)`, and continue.
4. **Ruin bit raised.** Component 338 (`obj.vt3(338,1)`, r21): `t13 = 1 << (u8(i[settings + 0x82c]) - 1)`; if `(t13 & i[r21+0x14]) == 0` then `i[r21+0x14] = t13 | i[r21+0x14]` and `0x141065f50(r21)` (`0x140cf05f0..0x140cf0612`). With RenderConditionIDs `Ruin 26`, `t13 = 0x02000000`. The settings global is `[0x1462da328]`; field `+0x82c`.
5. **Sound.** `r30 = obj.vt3(665,1)`; `0x140db8630(r30, 22, 0xffffffff)` at `0x140cf075a` (sound event ordinal 22 = `SoundEmitter/BuildingRuined`, +0x2b0, per sound.md line 2777) then `0x140db9560(r30)`.
6. **Explosions, ruin smoke, ruin sequence** `0x140cf4440(arg1, dl=1)` at `0x140cf07ec`. Config from Attackable: `+0x80..+0x90` `ExplosionEffects` vector, `+0x98` Min, `+0x9C` Max; `+0x58..+0x60` `RuinSmokeParticles` vector (`SmokeParticleFilePath`), `+0x70` Min, `+0x74` Max, `+0x78` float `RuinSmokeParticleRectBorderPercent` (reader `0x142069260`; refute note: second reader `0x14fb8ef60`; asset count 19 assets/22 assets.xml occurrences — old note "19 (21)" differs).
   - Smoke loop (`0x140cf46f3..0x140cf4b59`): if `Min > Max` or vector empty → none. `r10 = uniform_int_inclusive[rng](Min, Max)` (`0x141fa95d0`, 0 allowed → none). Half extents from `q[obj+0x30]+0x3a8/+0x3b0` (not proven component 338; `vt3(338)` used for position only — refute fix): `halfX = f[box+0x3a8] * 0.5 * (1 - border)`, `halfZ = f[box+0x3b0] * (1 - border)`; each smoke: X,Z uniform in `[-halfX,+halfX]` / `[-halfZ,+halfZ]` around object position (`0x141fa9690`), yaw uniform `[0, 2π]` (`6.28318548`), path uniform from vector; object box point rejected if the terrain cell has bit 8 (`byte [cell+0x34] & 8`), redrawn at most **25** times then dropped; spawned via `0x141c587d0` (cmd 0x45) at `0x140cf4a30`; per smoke starts object sequence `seqId = i[settings + 0xea0]` (0, called "default" by `as_ruin.rs`) through `0x141c59440` at `0x140cf4a92` with start `now+100`, speed 1.0, `0xA6`.
   - Explosion loop only when `dl != 0` (true from DeactivateToRuinState): same Min/Max/dummy `"expl"`/box rules, paths from `ExplosionEffects` (default `harbor_generic_xpl_01.cfg` in properties.xml; assets override), random yaw 0..2π, scale 1, all spawned synchronously (`0x141c58910`), no per-explosion delay. `dl=0` callers (`0x140ce8fc0`, `0x140cea2c0`) do smoke/sequence only.
7. **Event.** Later in `0x140cf0090`: builds event name `"RuinStateEnteredEvent"` (string `0x14511bf70`, `0x140cf0b91`, log `rdgs::CPropertyAttackable::DeactivateToRuinState` `0x140cf0d87`) and sends it.
8. **Back (repair/rebuild).** `CPropertyAttackable::ActivateFromRuinState` `0x140cf0ed0` (callers `0x140b12dd0`, `0x140c1b9c0`, `0x140e026a0`, `0x141457c20`, protected `0x14f4efd20`) clears the bit: `t8 = 1 << u8(i[settings+0x82c]-1)`, `i[r20+0x14] = (~t8) & i[r20+0x14]` at `0x140cf14b3..0x140cf14b9` (block incl. `jz` `0x140cf14b1`; refute fix); fires `RuinStateEndedEvent`.

## Address / byte table (what it does · viewer today · finds again)

| Address · bytes (today's exe) | What it does | Viewer today (rust, read-only) | Finds again |
|---|---|---|---|
| `0x142069260` Attackable XML reader; site `0x1420694d6` (lea rdx `"HasRuinState"` at `0x1452b1be0`), call `0x1420694e0` `e8 ab e8 00 fe` | `0x140077d90(parser,"HasRuinState", rbx+0x50, 0)` → bool at Attackable cfg `+0x50`, default 0; same reader fills smoke `+0x58/+0x70/+0x74/+0x78` and explosions `+0x80/+0x98/+0x9c` | `ruins.rs:86,112-116` reads `HasRuinState` from XML for both games; `sound/src/rules_1800.rs:44,265` | tag string `HasRuinState`; reader table slot `0x1452a9d40` |
| `0x140cf2d00` → `0x140cf3027` `75 08 48 8b cb` / `0x140cf302c` `e8 5f d0 ff ff` | SetHitpoints: hp ≤ 0 and obj `+0x58` bit4 clear → call DeactivateToRuinState `0x140cf0090` | not used | bytes; call target `0x140cf0090` |
| `0x140cf0090` `0x140cf00c9` guard `b[+0x3c]&4`; `0x140cf02bc` `0f 84 96 01 00 00` (`HasRuinState` test); `0x140cf046d` `e8 6e 60 f2 ff` | DeactivateToRuinState: ruin state if `HasRuinState 1` (or valid module on land), else DestructNextGameTick flags `0x37ffc` | `app/src/as_ruin.rs:4-11` describes it; does not call exe | name string `rdgs::CPropertyAttackable::DeactivateToRuinState` `0x14511bf38`; call site `0x140cf302c` |
| `0x140cf05f0` `48 8b 0d 31 9d 5e 05 8b 89 2c 08 00 00 ff c9 ...` .. `0x140cf060c` `89 57 14` | Raises RenderCondition bit `1 << (i[[0x1462da328]+0x82c]-1)` = `0x02000000` on component 338 `+0x14` | `files/src/placed.rs:13-17,25-28,41-67` reads `Ruin 26` → `1<<25` from properties.xml; `files/src/parts.rs:737-746` treats bit as ruin | immediates `0x82c`/`0x14`; `RenderConditionIDs` asset 2001270 |
| `0x140cf075a` `e8 d1 7e 0c 00` | Sound event 22 (`BuildingRuined`) on SoundEmitter component 665 | `rust/app` as_ruin does not play it; sound rules exist | event ordinal 22; `0x140db8630` call |
| `0x140cf07ec` `e8 4f 3c 00 00` | `0x140cf4440(property, 1)`: smoke, explosions, sequence `i[+0xea0]` | `app/src/as_ruin.rs:75-87` starts sequence named `"default"`; `:115-170` rebuilds smoke positions/count from asset data | call target `0x140cf4440`; settings offset `0xea0` |
| `0x140cf4600..0x140cf4b59` (inside `0x140cf4440`) | Smoke: count inclusive `[Min,Max]`, box X 0.5×(1−b), Z 1.0×(1−b), 25 terrain tries, sequence start `now+100` | `app/src/as_ruin.rs:145-170` uses half X ×0.5, Z ×1.0 (its test asserts 3.8..4.0 / 7.6..8.0 for size 10, border 0.2) | constants `25`, `6.28318548`, reader fields; call `0x141c59440` |
| `0x140cf14b1..b9` (`74 0f f7 d0 23 c1 89 43 14`) | ActivateFromRuinState clears same bit (`~t8 & i[+0x14]`, clears at `0x140cf14b3..b9`, block incl. jz `b1`) | not used for 1800 | bytes; caller list of `0x140cf0ed0` |
| `0x141caaf31` `f6 c3 20 74 2b 41 80 bf 5a 01 00 00 00 75 21` / `0x141caaf3e` | Model draw node: ruin flag bit `0x20` of v15 + MODEL `IgnoreRuinState` (`+0x15a`) → model not drawn (collapse ghost only) | `files/src/parts.rs:1226-1231` (`is_fallen`), `as_ruin.rs:9-11` | bytes; MODEL `+0x15a`; `IgnoreRuinState` reader `0x141cb04b0` |
| `0x141cbd122` (in `0x141cbcc50`) | Propcontainer props colour/alpha zeroed in ruin | `files/src/parts.rs:1777-1782` hides container props | docs/job 81 + bytes; not re-disassembled here (UNKNOWN detail) |
| `0x141c9d794..0x141c9d855` (in `0x141c9d590`) | Decal colour × ruin dims **0.8**: computed `round(v·0.8)` via `v/255·0.8·255+0.5`; 0.8 constant at `0x14550d7c8` (`0x141c9d7b0`); 0.5 at `0x14550d700` is only the rounding addend (refute fix) | `files/src/ruins.rs:22-25,44-53` `dims` (likely reads wrong 0.5 constant); `files/src/parts.rs:1562-1569` multiplies RGB | pattern 36 B at `0x141C9D794`; 0.8 at `0x14550d7c8` |
| `0x141cc6176` `41 8b 44 24 38 0f ba e0 10 0f 83 46 07 00 00` | `bt eax,0x10` = `RenderPropertyFlags` bit `0x10000` — **burn holes (.bfg)**, NOT ruin | `files/src/burnt_1800.rs:1-7,16-24,125-132` reads .bfg `DamageImpacts`/`VoxelVolume` for damage holes; unrelated to ruin asset/state | bytes; flag bit 16 |

## Old-note marks (2026-12-30, read again today)

- **Confirmed**: `shared/fixes/assets-and-packages.md:143` — `HasRuinState` read, 0x140cf05f0 raises the `Ruin` bit; `placed.rs` comment 0x140cf05f0..060c (today: exact bytes read; bit is `1<<(26-1)`).
- **Confirmed**: `shared/fixes/sound.md:2777` — `DeactivateToRuinState` 0x140cf0090 at 0x140cf075a plays sound event 22 `BuildingRuined`; without `HasRuinState` (0x140cf02bc) → Destruct 0x140c164e0 flags 0x37ffc.
- **Confirmed**: `shared/fixes/particles-and-effects.md:787-792,829-834` — trigger 0x140cf07ec to 0x140cf4440(dl=1); smoke loop; sequence start with `i[+0xea0]`; 25-try terrain rule.
- **Confirmed**: `app/src/as_ruin.rs:4-11` — 1800 ruin = same file, models without IgnoreRuinState and props gone, decals darker, smoke; 117 uses another file.
- **WRONG (clarified)**: `shared/plans/show-effects-polish.md:959` "which ruin belongs to which house is nowhere said: ours to choose" — true only for the campaign ruin *files* (`burned_*`, `destruction_*`), which the engine never picks per house; for the game's own ruin state the answer is determined: same asset + `Ruin` condition bit, `HasRuinState` gate. Also job lead `burnt_1800.rs` is about burn holes (0x141cc6176 bit 0x10000), not ruins.
- **NOT PRESENT in Anno 1800**: `RuinStateConfig`, `UsedRuinStateBehavior`, `CustomRuinStateCfg` (`about`: not in 1800 settings files, no exe reader) — those are Anno 117 `Health` tags (see ANNO117-OBJECT-CONDITION-BITS.md lines 138-177, 244-247).

## Viewer today (read-only, with lines)

- `rust/app/src/as_ruin.rs:4-11` doc names 1800 `DeactivateToRuinState` 0x140cf0090, `Placed::ruin`, bit 2 of +0x3c, parts rules; `:29-31,75-87` starts sequence named `"default"` (the game uses seqId `i[+0xea0]`, default 0); `:89-113` builds `AsRuin` (1800 keeps `file` and uses `Placed::ruin`); `:115-170` smoke positions/count formula.
- `rust/app/src/desk/bars.rs:550-572`, `desk/mod.rs:4198-4246`: "As a ruin" picker choice `RUIN = i64::MIN`.
- `rust/files/src/ruins.rs:55-144` parses `Attackable/RuinSmokeParticles`, `HasRuinState`, `RuinStateConfig` (mesh only when `UsedRuinStateBehavior == ReplaceWithCustomMesh`, 117); `:63-75` `is_shown`: 1800 requires `sequences.waits_for(game.placed()?.ruin) && is_left`.
- `rust/files/src/placed.rs:13-17,25-28,41-67`: reads `RenderConditionIDs` from properties.xml, `Ruin 26` → `1<<25`, `GroundDecalDefault 28` → `1<<27`, `GroundDecalVariation 29` → `1<<28`.
- `rust/files/src/parts.rs:737-746` (`is_ruin = wish_raised & ruin != 0`), `:1226-1231` (MODEL without `IgnoreRuinState` is `Unseen::Collapsed`), `:1562-1569` (decal RGB × `ruin_dims()`), `:1777-1782` (PROPCONTAINER props hidden), `:554-556,611-646` (condition-bit visibility/colour gates).
- `rust/files/src/sequence.rs:421-423` `waits_for(bits)`; `:553-558` gathers `<Condition>`/`<Conditions>` masks.
- `rust/files/src/burnt_1800.rs:1-7,16-24,125-132`: **not** ruin mapping — damage holes from `.bfg` (`DamageImpacts`, `VoxelVolume`), enabled by `RenderPropertyFlags` bit 0x10000.
- `rust/files/src/game.rs:357-364`: `ruins()` cache, `ruin_dims()`.

## Counts

- **PROVEN**: 15 (no ruin-file tag in 1800; HasRuinState reader/tag/offset/default; Ruin=26→0x02000000; DeactivateToRuinState raise/guards/Destruct branch; SetHitpoints trigger; sound event 22; smoke/explosion/sequence helper fields; smoke/explosion formulas; ActivateFromRuinState clear; residence/harbor/coastal shipped examples; campaign ruin assets separate).
- **INFERRED**: 2 (that `v15 & 0x20` in `0x141caaf31` is the mapped Ruin draw flag; `v8` module-on-land exception branch exact purpose).
- **UNKNOWN / not decoded**: 4 (`0x141cbd122` propcontainer bytes not re-disassembled today; exact constant consumed by `ruins::dims` at `0x141c9d7a5` vs pattern site; which of the 4 non-`0x140cf0090` callers of `0x140cf0ed0` corresponds to UI repair vs upgrade; real-time collapse animation length for ruin entry through this path — `0x141caa610` timed-state details are in OBJECT-STATE-MAP job 181/213 and not re-read here).


## Job 243 — Anno 117: where a troop's banner and the chariot's wagon come from (subagent 243; merged 2026-12-31)


**Read again by checks, 2026-12-31, in today's Anno117.exe and its shipped files:**
- **confirmed 2026-12-31:** the leader. An element is the leader when its number is the one kept at +0x48 and the byte +0x49 is set
  (`0x1437fecd0` to `0x1437feceb`); with `HasLeader` it takes the model `LeaderIndex` of the list instead of a drawn lot
  (`0x1437fed32` to `0x1437fed44`). Shipped: `HasLeader 1` for 8 soldiers. In the viewer: which soldier of a troop is the officer.
- **confirmed 2026-12-31:** the wagon's flag goes to +0x4c4, its file to +0x4f8, its stiffness to +0x4c8, the last only when both
  models load (`0x1435975ff`, `0x14359761f`, `0x143597789`). `HasTrailer` stands once in the files, at 37502; the files
  `chariot_front.ifo` and `chariot_rear.ifo` have the points `vehicle_back` and `trailer_front`; `chariot_rear.cfg` holds the crew and
  `chariot_rear_linked.cfg` the wagon.
- **confirmed 2026-12-31:** the formulas of `0x1404eb870`, at rest and following, as they stand below, with the numbers pi, 0.0872664601,
  3.8397243, 0.17453292, 0.8 and 0.2. When the pull is under 0.000001 (`0x1404eba1f`) the trailer keeps its place and only its height
  follows; the answer does not say that.
- **INFERRED, stays so:** that the chariot's wagon hangs by this formula; the call for its two models (`0x1437f74e0`) leads to code that
  is not read. At rest both points on each other is the natural reading and safe to build with that label.
- Not read again: which element is number 0 and where it stands (Job 198), the readers of the tags, the banner's cfg, the places of
  the two points.

## Short answer

**(a) Banner and banner bearer.** No shipped Anno 117 tag names a separate "banner bearer" model or a formation place for a
banner. A troop's banner is named by `Unit/Actor/Values/CompositeUnitActor/BannerConfig/BannerCfg` (3D model `.cfg`;
`EnableBanner` comes from template `LandUnit` = 1). All 12 `LandUnit` troops set `BannerCfg` (8 distinct `.cfg` files; the
Celtic Chariot 37501 uses `banner_equites_cavlary.cfg`). The **bearer** is the troop's **leader/officer model**, selected by
`DetachedElement/BaseElement/Visual/HasLeader` (+0x28) and `LeaderIndex` (+0x2c) on the soldier asset: the leader = element
index 0 (from Job 198, not re-read today = INFERRED), and if `HasLeader` is set the element visual takes `Models[LeaderIndex]`
instead of the weighted pick (confirmed today). Its place is formation grid place 0 (`k=0`), which for an odd
`ElementsPerRowDefault` (Legionary C=11) is the unit origin and for an even one (Chariot C=4) is `0.5*dX` lateral
(Job 198, not re-read today = INFERRED). 8 of 12 soldier `DetachedElement` visuals set `HasLeader 1, LeaderIndex 1`; the
Celtic Chariot 37502 does **not** (one model only, `chariot_front.cfg`), so it has no officer bearer model. The leader's
officer model carries the standard `roman_standard_01.cfg` by `BONELINK_TRANSFORM` (Job 198 lead, not re-read today =
INFERRED). The 3D `BannerCfg` model (`banner_*.cfg`, own model .rdm at `Position.y = 1.5` m) has **no consumer in plain
code below 0x1478ed000**; the only second caller of its reader is in the protected region (`0x14cb2cff5` in `0x14cb2cf10`,
call-site only), so where/whether the `BannerCfg` model floats is **UNKNOWN**.

**(b) Chariot wagon.** The wagon is the `DetachedElement/Visual/Trailer` block of asset 37502 "Soldier Celtic Chariot":
`HasTrailer 1`, `ModelPath data/base/graphics/celtic/units/army/chariot_01/chariot_rear.cfg`, `Stiffness 0.5`. The front
(animal + cart) is `BaseElement/Visual/Models[0] = chariot_front.cfg` (weight 1). The hang joints are the shipped `.ifo`
dummies: **`vehicle_back`** on `chariot_front.ifo` at `(xf -0.30225468, yf 0.0867607, zf 0)` and **`trailer_front`** on
`chariot_rear.ifo` at `(xf 0.16925102, yf 0.09416115, zf 0)`. **Refute fix:** the element-record builder `0x143597090` calls the thunk `0x1437f74e0` (`jmp 0x150256850`, protected body NOT read) at `0x1435977a3`/`0x1435977c6` with the two model handles and flags 0/1 (no dummy-name pointers passed); that `0x150256850` reads the dummy names `trailer_front`/`vehicle_back` is INFERRED from the shipped `.ifo` and `0x1437f7260`, not proven.
(call-site only; for the front model and
the trailer model; results stored as two doubles at record `+0x4cc`/`+0x4d4`), so the exact per-element attach formula is
**UNKNOWN/protected**. The same two dummy names are used by the plain vehicle-trailer builder `0x1437f7260` (Job 76):
scale `t3` from `0x14337e220`, offset = `(vehicle_back.x - trailer_front.x, vehicle_back.z - trailer_front.z)*t3` (x,z only;
dummy y ignored; trailer_front z forced to 0 at `0x1437f745e`), rear origin = `prevPos + R(prevYaw)·offset`, rear yaw =
`prevYaw` at rest (`arg6=1`); moving follow uses `0x1404eb870` with stiffness. Whether the chariot's element wagon uses that
same call is not visible in plain code (INFERRED that it does, because the same dummy names and `Stiffness` are shipped and
the record carries stiffness +0x4c8).

## Shipped data checks (Anno 117 maindata, extracted to job243 scratch)

- `assets.xml` line 24527 ff., asset 37501 "Troop Celtic Chariot" (LandUnit): `ElementAsset 37502`, `Elements 8`,
  `ElementsPerRowDefault 4`, min 2 max 4, `DistanceSpotToSpotInRowBtB 0.12`, `DistanceRowToRowBtB 0.6`, `Jaggedness 0.12`,
  `BannerConfig/BannerCfg data/base/graphics/ui/3d_objects/unit_banners/banner_equites_cavlary.cfg`.
- `assets.xml` line 24816 ff., asset 37502 "Soldier Celtic Chariot" (DetachedElement): `RadiusElementCollision 0.2`;
  `Visual/Trailer/HasTrailer 1`, `ModelPath .../celtic/units/army/chariot_01/chariot_rear.cfg`, `Stiffness 0.5`;
  `BaseElement/Visual/Models/Item/ModelPath .../chariot_front.cfg`, `RelativeWeight 1` (no HasLeader/LeaderIndex).
- `HasTrailer`: exactly 1 element in `assets.xml` (line 24837, asset 37502) — `both about HasTrailer`.
- `BannerConfig`/`EnableBanner`/`BannerCfg`: `EnableBanner 1` once (templates.xml line 25367, template `LandUnit`);
  14 `BannerConfig` blocks in assets.xml; 12 `BannerCfg` entries on troops, 8 distinct files (`banner_legionary`,
  `banner_slinger`, `banner_catapult`, `banner_auxilia`, `banner_equites_cavlary`, `banner_pretorian_cavlary`,
  `banner_axe_infantery`, `banner_peasant`); 2D `UnitBannerIcon` is separate HUD (Job 198).
- `properties-meta.xml` (Anno 117): `CompositeUnitActor/BannerConfig` has only `EnableBanner` (Boolean) and `BannerCfg`
  (FileName); `DetachedElement/Visual/Trailer` has only `HasTrailer`, `ModelPath`, `Stiffness`; `BaseElement/Visual` has
  `Models`, `HasLeader`, `LeaderIndex`; no tag containing `Bearer`, `Signifer`, `Vexillum`, `Aquila`, `BannerBearer` exists
  in assets.xml/properties-meta.xml (search: no hit; for `Bearer` only unrelated Torch Bearer/Axe Bearers names).
- `banner_legionary.cfg` (extracted): one MODEL, ORIENTATION_TRANSFORM `Position (0, 1.5, 0)`, file
  `data\base\graphics\ui\3d_objects\unit_banners\rdm\banner_legionary.rdm`, no skeleton/bone link.
- `chariot_front.ifo` dummy `vehicle_back`: Position xf -0.30225468, yf 0.0867607, zf 0 (lines 57-81);
  `chariot_rear.ifo` dummy `trailer_front`: Position xf 0.16925102, yf 0.09416115, zf 0 (lines 83-107).
- **Refute fix (WRONG corrected):** `chariot_rear.cfg` has NO `chariot_rear.rdm`; it is a crew/rider cfg (MODELs `resident_tier02_lean_m_01_lod0.rdm` and `warrior_lean_f_01.rdm`) + `Files` `torch_01.cfg` (Conditions 1024, BONELINK BoneHash 3963261774, ModelID 1, SkeletonID 0), `javelin_01.cfg` (Conditions 32, same BoneHash), `chariot_rear_linked.cfg` (a FILE; holds the wagon models `celtic_chariot_rear_body_01`, `celtic_chariot_rear_wheels_01`), `shield_warrior_01.cfg` (Conditions 512, BoneHash 734730020). Original text: model `chariot_rear.rdm` + `Files` `torch_01.cfg`/`javelin_01.cfg` on BONELINK BoneHash 3963261774
  (ModelID 1, SkeletonID 0), `chariot_rear_linked.cfg`, `shield_warrior_01.cfg` on BoneHash 734730020.

## Formula (whole, from `short` 0x1437f7260 and 0x1404eb870, confirmed today)

For the plain vehicle-trailer path (`0x1437f7260` called from `0x1437f75b0`, `TrailerType == 0` Coach):
- `scale = f[0x14337e220(actor+8, ...)]` (dimensionless; from 0x1437f72bc).
- `trailer_front` dummy from the new part model (`0x1437f73a8`): default if absent `(x,z) = (+scale, 0)`; else
  `(f[dummy+8]*scale, f[dummy+0x10]*scale)` (dummy Position x and z, metres × scale).
- `vehicle_back` dummy from the previous model (`0x1437f7405`): default if absent `(x,z) = (-scale, 0)`; else
  `(f[dummy+8]*scale, f[dummy+0x10]*scale)`.
- `trailer_front.z` is forced to 0 (`0x1437f745e`).
- **Refute fix:** block at `r3+0x20` layout `{+0x20 stiffness, +0x24 vehicle_back.x, +0x28 vehicle_back.z, +0x2c trailer_front.x, +0x30 trailer_front.z}` (`0x1437f7447 vmovups`, `0x1437f744c`); the clamp `0x1437f7461..7482` reads `[rbx+0x20]` stiffness but writes result to `[rbx+0x24]` (= vehicle_back.x quirk); `0x1404eb870` reads the RAW stiffness at `[arg3]` (`0x1404ebada`) and block+4/+8 as vehicle_back. Shipped stiffness 0/0.5/0.85 never triggers the clamp.
- Rest placement (`arg6=1`, `0x1437f74b1` → `0x1404eb8be..95f`):
  `dx = VeB.x - TrF.x`, `dz = VeB.z - TrF.z`;
  `pos.x = prevPos.x + cos(prevYaw)*dx - sin(prevYaw)*dz`;
  `pos.y = 0`; `pos.z = prevPos.z + sin(prevYaw)*dx + cos(prevYaw)*dz`; `yaw = prevYaw`.
  (Equivalently the rear model's `trailer_front` dummy point lands on the front model's `vehicle_back` dummy point.)
- Shipped example (chariot_front/rear, scale 1, yaw 0): `dx = -0.30225468 - 0.16925102 = -0.4715057 m`,
  `dz = 0 - 0 = 0` → rear origin 0.4715057 m behind the front origin along local -x; y offset 0 (dummy y 0.0867607 vs
  0.09416115 is ignored by the x/z formula).
- Moving follow (`arg6=0`, `0x1404eb870`, `short` 0x1404eb9be..bc31): allowed yaw deviation =
  `(1-stiffness)*pi + stiffness*0.08726646 rad` (0.5 → 1.61443 rad ≈ 92.5°); correction cap =
  `(1-stiffness)*3.8397243 + stiffness*0.17453292 rad` (0.5 → 2.00713 rad ≈ 115°); yaw error wrapped with `fmod(..., 6.28318548)`. **Refute fix (WRONG corrected, PROVEN today `short` 0x1404eb870 `0x1404ebb20..0x1404ebb67`):** let `err = wrapped yaw error`, `excess = abs(err) - t9`, `m = min(1, excess/(2π - t9))` (`0x1404ebb20..2c`); `t11 = t9 + ((1 - m)*0.8 + 0.2)*excess` (`0x1404ebb30..48`); `mag = clamp(min(t11, t12), 0)` (`0x1404ebb4c..5d`, `t12 = (1-s)*3.8397243 + s*0.17453292`); `yaw = prevYaw - sign(err)*mag`; position = `prevPos + R(prevYaw)·vehicle_back - R(yaw)·trailer_front` (`0x1404ebbc9..e4`). Factor is 1.0 at m=0 down to 0.2 at m=1, depends on excess fraction beyond the cone, NOT on stiffness (stiffness only in t9/t12); no "position pulled back by the factor". Old INFERRED linear `0.8 - 0.6*stiffness` is WRONG.

## Evidence table (address: what the code does; viewer use; finds again after update)

| Address / bytes | What the code does (caller, inputs, decision) | Viewer use | Finds it again |
|---|---|---|---|
| `0x142aaac50` (`0x142aaac62` "EnableBanner"@0x145694b80, `0x142aaaca2` "BannerCfg"@0x145694b70, calls 0x140400350/0x14279fe40) | BannerConfig reader: bool EnableBanner → arg1+0, wide BannerCfg → arg1+8; called from CompositeUnitActor reader 0x142aab0f0 at 0x142aab5b0 and from protected 0x14cb2cf10 at 0x14cb2cff5 (call-site only) | parse notes: troop banner model path comes from here (BannerConfig at CompositeUnitActor value +0xa8, BannerCfg +0xb0) | tag strings "EnableBanner"/"BannerCfg" + calls 0x140400350/0x14279fe40 |
| `0x142b3b4c0` (table 0x14569d8d8) and `0x142b3ae90` at `0x142b3b657` | DetachedElement property reader (table 0x14569d8d8): Gameplay +0x10 via 0x142b3aa90; Visual at +0x50 via 0x142b3ae90 (HighlightRadius +0x50, SelectionRadius +0x54, SelectionRadiusZoomedOut +0x58, ThresholdSpeed +0x5c/+0x60/+0x64, Trailer +0x68…) | viewer reads DetachedElement/Visual/Trailer for the chariot wagon (troops_117.rs) | table 0x14569d8d8, tag strings "HighlightRadius"/"SelectionRadius"/"Trailer"@0x14563cd80 |
| `0x14ce102c0` (called at `0x142b3afda` via thunk `0x142b3ad40`), flags +0, +8, +0x10 | DetachedElement Trailer reader: HasTrailer → +0x0 via 0x140400350, ModelPath wide → +0x8 via 0x14279fe40 at 0x14ce10371, Stiffness float → +0x10 via 0x14042e8e0 at 0x14ce1039c | viewer: chariot_rear.cfg path + stiffness 0.5 | tag strings "HasTrailer"/"ModelPath"/"Stiffness"; 51 instructions |
| `0x143597090` (table entry for element record build; 1296 B = 0x510 stride records) `0x1435975ff`, `0x143597605`, `0x14359762a..714`, `0x143597789..7cf`, `0x1435977a3`, `0x1435977c6` | Builds per-element 1296-byte record from DetachedElement struct r15: HasTrailer → record+0x4c4; +0x508=0; ModelPath → record+0x4f8 wide/string; **refute fix:** +0x4c8 stiffness initially 0 (`0x143597689`) and written `0x143597789` only if BOTH model handles load non-null (main `0x143597714`, trailer `0x14359777c` via global cache [0x1472e6630]/`0x143391670`; null skips to `0x1435977d7`); doubles +0x4cc/+0x4d4 likewise only when both load; calls thunk `0x1437f74e0`→protected `0x150256850` on both handles (dummy names INFERRED) | viewer: the chariot's trailer flag/path/stiffness come from record +0x4c4/+0x4f8/+0x4c8; viewer currently ignores them (troops_117.rs notes "how it hangs not known") | call 0x143391670 with [0x1472e6630], constants 1296/0x510, tags "HasTrailer"/"ModelPath"/"Stiffness" |
| `0x142995310` (table slot 0x145675018) `0x14299581D..8A1` | BaseElement/Visual + LandUnitSkin reader: Models vector +0x10 (entry +0 path, +8 RelativeWeight), HasLeader +0x28, LeaderIndex +0x2c, TrailerModelPath +0x30, BannerIcon etc. | viewer: leader model choice HasLeader/LeaderIndex (not yet implemented) | tag strings "Models"@0x1454cdca4, "HasLeader", "LeaderIndex", "TrailerModelPath" |
| `0x1437feb30` (1927 B; callers 0x1435a39a0 @0x1435a3cff, 0x1435b0e20 @0x1435b11a8, 0x1437ff4b0 @0x1437ff753) `0x1437fecd0..e9`, `0x1437fecf5..fe2`, `0x1437fed30..4b`, `0x1437fee33..62` | Creates an element visual model path: v2 = BaseElement visual config (via 0x15018ff70/0x142995b30). **Refute fix:** loop counter `r12b` (0..byte[CPropertyUnit+0x40]−1, `xor r12b` 0x1437fec7a, `cmp r12b,1` 0x1437fecf1, `inc r12b` 0x1437ff1d5) selects the second/trailer slot, NOT arg6==1: v2 and r12b==1 → TrailerModelPath v2+0x30 if nonzero, else EMPTY path (`0x1437fecfe je 0x1437fed7e` sets empty, does not fall to leader); r12b==0 runs leader/weighted pick; arg6 is only passed to 0x143800930 at 0x1437fefc9/0x1437ff107. Leader: is_leader (arg1+0x49 valid && arg1+0x48==element index) && HasLeader (v2+0x28) → Models[LeaderIndex] (v2+0x2c×16 from +0x10) else weighted pick 0x143851610. If v2==0: record branch also gated by r12b==1 (`0x1437fee47`), record+0x508 && +0x4f8 path; `+0x58/+0x48` branch additionally gated by is_leader (`0x1437fee4b..6b`); else weighted pick over record Models. | viewer: implement leader model pick Models[LeaderIndex] and trailer branch; proves banner "bearer" = leader model | bytes `0F B6 46 49` (0x1437fecd0), `84 C0` (0x1437fecdd), `3C 00` (0x1437fece1), `44 38 6E 48`, `41 80 7E 28 00`, `49 63 4E 2C`; call 0x143851610 |
| `0x1435a39a0` `0x1435a3ab7..adb`, `0x1435a3cf5..cff` | **Refute fix:** if `byte[actor+0x231] != 0` (`0x1435a3ac6`): `CPropertyUnit+0x48 = byte[actor+0x230]` (`0x1435a3ac8`) and `CPropertyUnit+0x49 = literal 1` (`0x1435a3ad3 C6 45 68 01`), written word at `0x1435a3adb`; index only copied, valid byte is literal 1 (not copied). Loops live 424-B elements (stride 0x1a8; alive word +0x19a) and calls 0x1437feb30(CPropertyUnit, index, pos+0xd0/+0xe4, yaw +0xd8, 0x1435b71a0(element)=definition record, …) | viewer: place 0 / leader index 0 source of truth; not implemented | call 0x1437feb30, stride 424/0x1a8, `66 41 89 47 48` |
| `0x1437f7260` (636 B; called from 0x1437f75b0 @0x1437f7a40) `0x1437f72bc`, `0x1437f7397..d2`, `0x1437f73e6..423`, `0x1437f7447..4b1` | Coach trailer attach helper: scale t3 from 0x14337e220; looks up dummy "trailer_front" on new part model (0x14339c7a0; default (scale,0)), "vehicle_back" on previous/vehicle model (default (-scale,0)); forces trailer_front z=0; stiffness from config+0x48 clamped [0,1]; calls 0x1404eb870(..., prevPos, prevYaw, 1) | viewer: applies to vehicle trailers; same dummy names/formula candidate for chariot wagon (INFERRED) | dummy strings "trailer_front"@0x14544b2d8, "vehicle_back"@0x14544b290, call 0x14339c7a0, call 0x1404eb870 |
| `0x1404eb870` (211 B) `0x1404eb8be..95f`, `0x1404ebb1e..bbc9` | Trailer follow/placement: arg6=1 → yaw=arg5, pos=prevPos+R(prevYaw)*(arg3[4..8]=vehicle_back − arg3[0xc..0x10]=trailer_front), pos.y=0; arg6=0 → yaw cone and pull-back using stiffness | viewer: rest formula directly usable; moving follow formula for chariot wagon is NOT FOUND used by element code | constants 3.14159274, 0.0872664601, 3.8397243, 0.17453292, 0.8/0.2; sin 0x14076e2d0 cos 0x14076e070 |
| `0x143851610` (weighted pick; weight getter 0x14386feb0) | Sums RelativeWeight (entry+8), draws uniform roll 0x140458ad0(rng, 0, total), picks first cumulative ≥ roll; zero total → no model | viewer: used for non-leader soldiers | bytes `add rbx,0x10`, call 0x140458ad0 |
| `0x143391670` (miss creates 3144-B model object), global `[0x1472e6630]` | Model cache lookup used by 0x143597090 for the element's model and trailer model path (record+0x4f8) | viewer: model loading of chariot_front/rear; not tied to viewer cache | global 0x1472e6630, call at 0x143597714/0x14359777c |
| `0x150256850` (PROTECTED, >= 0x1478ed000; call-site only: called at 0x1435977a3 and 0x1435977c6 via thunk `0x1437f74e0 E9 6B F3 A5 0C jmp 0x150256850`; also protected `lea r8,[0x150256850]` at 0x1493c8b11) | **Refute fix:** takes a model handle + flag 0/1 (raw args: rcx=&model handle, rdx=handle, r8=0 then 1, xmm3=0.5; no dummy-name pointers); returns a double stored at record +0x4cc/+0x4d4. That it reads dummies `trailer_front`/`vehicle_back` is INFERRED from shipped .ifo and 0x1437f7260, not proven | not read (protected); body UNKNOWN — do not cite contents | call sites only; thunk `0x1437f74e0`; do not decode body |
| `0x14cb2cff5` in `0x14cb2cf10` (PROTECTED) | Calls BannerConfig reader 0x142aaac50; possible banner consumer above boundary, body not read | not used; banner consumer UNKNOWN | call site only |

## Evidence labels and counts

- **PROVEN:** 13 clauses/claims after refute fixes (12 original rows plus moving-follow exact formula; tags BannerConfig/BannerCfg; DetachedElement Trailer schema HasTrailer/ModelPath/Stiffness;
  reader 0x142b3b4c0/0x142b3ae90 offsets +0x68/+0x70/+0x78; record copy +0x4c4/+0x4f8/+0x4c8; visual reader fields
  0x142995310 HasLeader/LeaderIndex; 0x1437feb30 leader/trailer branches; 0x1435a39a0 leader word copy; 0x1437f7260 dummy
  defaults/formula; 0x1404eb870 rest formula and stiffness cone; shipped data of 37501/37502; chariot dummies/positions;
  no Bearer-signifer tag in assets/properties-meta). Confirmed today, 2026-12-31.
- **INFERRED:** 5 (leader place = grid place 0 from Job 198 not re-read today; officer cfg's roman_standard BONELINK from Job
  198 not re-read today; chariot element wagon uses the 0x1404eb870 rest/follow formula; 0x150256850 reads dummy names `trailer_front`/`vehicle_back` (refute fix); whether +0x508 is set anywhere else). (Refute fix: pull-back factor is now PROVEN expression, no longer INFERRED; refute 4 WRONG corrected: moving-follow pull-back formula, 0x1437feb30 r12b loop not arg6==1 + zero TrailerModelPath empty, `80 7E 49 00` byte pattern → `0F B6 46 49`/`84 C0`/`3C 00`, chariot_rear.cfg crew cfg not chariot_rear.rdm; MINOR: clamp writes +0x24 vehicle_back.x while raw stiffness read, +0x49 literal 1, +0x4c8 only if both models load; UNSUPPORTED: dummy assertion INFERRED, BITS 3809 absence claim Job 198 lead not re-read today.)
- **UNKNOWN:** 5 (where/whether the 3D BannerCfg model is placed — consumer in protected ≥0x1478ed000 or unused; exact
  address of that consumer; what protected 0x150256850 computes from the two handles; which runtime function
  spawns/positions the DetachedElement rear actor (record +0x4cc/+0x4d4 reader not found in plain code); meaning of record
  +0x508 flag and r12b==1 trailer selection in 0x1437feb30).

## Old-note marks (today, 2026-12-31)

- `ANNO117-OBJECT-CONDITION-BITS.md` Job 198 line 3809 "No plain code below 0x1478ed000 reads BannerConfig +0xa8/+0xb0":
  **confirmed 2026-12-31** (reader 0x142aaac50 has only plain caller 0x142aab0f0 plus protected 0x14cb2cff5; no plain
  consumer; no new plain reader found). At old place: not edited (scratch-only job).
- `ANNO117-ENGINE-MAP.md` Job 76 line 1606 "`trailer_front` default `(0, +scale)`": **WRONG already marked at line 1608;
  confirmed 2026-12-31** it is `(+scale, 0)` in (x,z) (`short` 0x1437f73b4..d2: null → x=t3, z=0); `vehicle_back` default
  `(-scale, 0)` (`0x1437f740d..423`).
- `ANNO117-ENGINE-MAP.md` Job 76 line 1606 formula `pos = prevPos + R(yaw)*(vehicle_back − trailer_front)`:
  **confirmed 2026-12-31** (`0x1404eb954`/`0x1404eb95f`, sin/cos 0x14076e2d0/0x14076e070, y=0).
- Job 76 line 1609 "z of trailer_front becomes 0 always (`0x1437f7451..e`)": **confirmed 2026-12-31** (0x1437f745c test,
  0x1437f745e write 0).
- Job 76 line 1604 DetachedElement Trailer reader 0x14ce102c0 fields (+0 HasTrailer, +8 ModelPath, +0x10 Stiffness; asset
  37502): **confirmed 2026-12-31**; added nesting at DetachedElement property +0x68/+0x70/+0x78 and record copy
  +0x4c4/+0x4f8/+0x4c8.
- BITS Job 198 leader place 0 / leader index 0: not re-read today → INFERRED (lead) in this answer.

## Left over

`banner_equites_cavlary.cfg` is shared by Troop Equites and Troop Celtic Chariot (asset 37501); if the viewer draws a
`BannerCfg` model, it would show the Equites banner over the chariot troop. Not edited: repo docs (scratch-only job); parent
to place marks in `ANNO117-OBJECT-CONDITION-BITS.md` / `ANNO117-ENGINE-MAP.md` and `rust/files/src/troops_117.rs`.

## Job 259 — Both games: what becomes of a building's modules when it is demolished (subagent 259; merged 2026-12-31)

**Read again by `checks`, confirmed 2026-12-31, each game in its own exe:** the tool sends the building alone (Anno 1800 0x14027ef5a, Anno 117 0x142fe0508: bit 15 is not set), and its modules follow by themselves when it is taken down (0x141089b10 with 0x140c164e0; 0x143600110 with 0x143381e60, flags 0x3ffb2).
With `DestructionConfirmation` in Anno 117 another way is taken (0x142fe036f). The sum of the refund of Anno 1800 at 0x140d185ec to 0x140d18668 is as written. Not read again: the lists of assets, the other way of Anno 1800, and that "next tick" is one step of the game's clock (told only by the name in the log text).

Scope: Anno 1800 and Anno 117 separately, each in its own exe and shipped files; Anno 117 only below `0x1478ed000` (protected targets named as call targets only, bodies UNKNOWN). Static only; no viewer/game run. All addresses below re-read today.

### Short answer

- **Anno 1800 demolish tool:** Target mode 2001044 Delete, `0x14027e880` (callers `0x14027b5e0`@`0x14027b6ad`, `0x140277ff0`@`0x1402780fc`), calls `0x140c16b80(obj, flags)` at `0x14027ef72` with **`0x37ff0`** (≤1 selected) / **`0x37fd0`** (several). `0x140c16b80` walks modules only when **bit 15 (`0x8000`)** of flags is set (`0x140c16b9d`); both flags have bit15 clear (`229360 & 0x8000 = 0`, `229328 & 0x8000 = 0`). The earlier lead ("demolish tool takes modules along") is **WRONG**.
- **DestructionConfirmation exception (1800):** asset `Building/DestructionConfirmation` (`Building+0x68`, reader `0x14207af50` at `0x14207bf68/70`; 8 assets + 12 templates shipped) routes `0x14027eef5` → `0x1408ee520` → functor `0x140c16a50` with flags **`0x3fff0`** (bit15 set; `0x1408ee7d8`) → `0x140c16b80(obj,0x3fff0)`: component 291 ModuleOwner vector `+0x10..+0x18` walked in order, each module queued `0x140c16b80(module, 0x3fff0 & 0xffff7fff = 0x37ff0)` at `0x140c16bf3` **before** owner destroy stream `0x140b7aaf0`/`0x1402a88a0` at `0x140c16d0f`. Modules first, one batch, no delay.
- **Normal 1800 building/farm (e.g. Grain Farm 1010262 not in list):** only owner destroy stream sent (`0x1414ed750` → `CGameObject::Destruct 0x140c160f0` → `0x140c14650`; bit4 fires ObjectDestroyed events at `0x140c1484b/57`). Modules still removed by ModuleOwner teardown **`0x141089b10`** (function-table `0x145148898` slot 4): when `dx==0` walks module vector in order, resolves module `0x14088a570(area, handle, 33)`, part 277 (`vt3(277)`), unregisters `0x14108c8d0(ownerComp, part, 1)` at `0x141089c31` (ModuleRemovedEvent), queues **`0x140c164e0(moduleObj, 2, 0x3fff2)`** at `0x141089c44` = DestructNextGameTick (context 2, flags `0x3fff2`). So owner goes in current command/tick; each module follows **next game tick**, module-vector order (ascending CultureSlotIndex, INFERRED from Job 222A), not left standing, not before owner in same stream.
- **117 demolish tool:** TargetMode 10 `CTargetModeDemolish`: `0x142fde810` → `0x142fdfeb0`: checks `Building` block (`0x1429f5210(asset)`) `b[+0x88]` DestructionConfirmation at `0x142fe0365/0x142fe0376`. Direct normal call `0x143382190(obj, count<=1 ? 0x37fb0 : 0x37f90)` at `0x142fe0525`; neither has bit15 (`229296 & 0x8000=0`, `229264 & 0x8000=0`). `DestructionConfirmation=1` (22 assets + 8 templates shipped) → `0x142ce4d40` at `0x142fe0389` → `0x143382050(..., 0x3ffb0)` at `0x142ce5302/530e` (functor form `0x142ce518c`); `0x143382190` bit15 gate `0x1433821a3`; component 346 ModuleOwner vector walked in order, each module `0x143382050(handle, flags&0xffff7fff=0x37fb0)` at `0x1433821db` **before** owner queue at `0x143382354` (thunk `0x143dc4a50` → protected `0x1511c24c0`, body UNKNOWN).
- **Normal 117 path:** `0x143382190(obj,0x37fb0/0x37f90)` sends owner only; modules removed by ModuleOwner teardown **`0x143600110`** (table `0x14574dda0` slot 0) with `u16(arg2)==0` (`0x143600113`): loops component 346 vector in order, resolves `0x143176430(island,handle,33)`, part 340 (`vt2(340)`), unregisters `0x143602810(ownerComp, part, 1)` at `0x143600205` (ModuleRemovedEvent), queues **`0x143381e60(moduleObj, 2, 0x3ffb2)`** at `0x143600218` = DestructNextGameTick (context 2, flags `0x3ffb2`, bit15 set). Modules follow owner **next game tick**, vector order, not left standing.
- **117 refund:** runtime refund formula/consumer **UNKNOWN** below boundary in the read path (no refund formula/consumer found in `0x142fde810..0x142fe0525`; a CBuildCost affordability/cost gate `0x1434efb10` is called at `0x142fe04fa`, result gates destroy at `0x142fe0502`/`0x142fe0525`, not a refund calculation); do not carry 1800 formula over. **[Job 268, 2026-12-31: readable demolition refund builder `0x143703830` found (called from `0x142fd2f90`/`0x142fdfeb0`), but it skips every MeshGraphStyle asset (streets, walls, hedges via `0x1429f8a50`→protected `0x14c52fc60` NOT READ) and calls the same protected goods adder `0x14f8e6e10` (actual goods integers UNKNOWN/BLOCKED); its CostPercent money term `trunc(M·count·C/100)` is readable; street refund is the negative-L branch of `0x142f59320` (goods integers also protected, PayCredits money term readable `trunc(trunc(|L|/N)·M·C/100)`); do not call building refund equal to street refund; see Job 268 in ground-water-and-placement.md.]**
- **1800 refund (PROVEN formula `0x140d18470`; refute-fixed):** demolish `0x14027e880` calls it for building (`0x14027eb58`, `0x14027ff30`→`0x14027ffc0`) and loops owner component 291 modules (`0x14027eb77..0x14027ec32`): each alive (`b[+0x58]&1`), non-blueprint (`(i[+0x58]>>5)&1==0`), non-ruin (`b[comp315+0x3c]&4==0`) module calls `0x140d18470(record, out, assetGuid i[module+8], count 1, rate = raw HP/maxHP, resFlag 1, workforceFlag 1, extraFlag 0)`; `rate = float(i16(w[comp315+0x3e]))/float(i16(w[comp315+0x40]))` raw i16→f32 ratio with **no clamp** when comp315 exists/not ruin, else 1. **Rounding branch is dead code:** `b[out+0xb]` is cleared at `0x140d18549` before the cost loop and set to 1 only at `0x140d18683` after it, so `0x140d1862c/30 cmp [rsi+0Bh],0; je 0x140d18659` always jumps; effective **`q = trunc(t7)/D`** signed idiv (`0x140d18628 cvttss2si`, `0x140d18659 idiv`); adjustment at `0x140d18632..57` unreachable from this function.
- **Shipped tags/counts:** 1800 `DestructionConfirmation` 8 assets + 12 templates (`Building` block `+0x68`; templates incl. AirshipPlatform, DocklandMain, Monument, HarborWarehouse7; 6× TowerRestaurant etc); 117 22 assets (15×1,7×0) + 8 templates (+0x88; Monument/HarborWarehouse/Villa); 1800 grain farm 1010262 normal path; 1800 ModuleOwner 61 uses, 117 45 assets (Job 97).

### Exe evidence table (both games today; address · bytes | what code does | viewer use / finder)

| Address · bytes | What code does | Viewer use / finder |
|---|---|---|
| 1800 `0x14027e880` (4816 B; `0x14027ef60 83 bf e8 00 00 00 01 b8 f0 7f 03 00 0f 46 d0 49 8b ce e8 09 7c 99 00`) | Demolish tool: `0x140d17930` demolishable; `Building+0x68 !=0` → `0x1408ee520` at `0x14027eef5`; else `0x140c16b80(r19, single?0x37ff0:0x37fd0)` at `0x14027ef72`. Refund `0x140d18470` at `0x14027eb58`/`0x14027ffc0`; module refund loop `0x14027eb77..0x14027ec32` call at `0x14027ec32` | S31/`scene.rs` take-away/desk/plot.rs should use engine order; not built | call at `0x14027ef72`, immediates `0x37ff0`/`0x37fd0`; module call `0x140d18470`@`0x14027ec32` |
| 1800 `0x140c16b80` (415 B; `0x140c16b9d 74 67`, `0x140c16baa FF 50 18`, `0x140c16bf3 E8 88 FF FF FF`, `0x140c16d0f E8 DC 3D F6 FF`) | Destroy stream sender: bit15 test `(arg2>>15)&1`; if set `r1=obj.vt3(291)`, for each handle `+0x10..+0x18`: `sub=0x14088a570(area,handle,127)`, recurse `0x140c16b80(sub,arg2&0xffff7fff)` (module stream before owner); then `0x140b7aaf0(&buf,2,arg2,ownerWord)` at `0x140c16d0f` | S31 apply only when bit15 set | bytes/test, vt id 291, call `0x140c16bf3` |
| 1800 `0x1408ee520` (824 B; `0x1408ee7d8 C7 44 24 30 F0 FF 03 00`; `0x1408ee7f7 E8 44 A9 A6 FF`) | DestructionConfirmation path: queues command mode 6/39 functor `{fn=0x140c16a50, flags=0x3fff0, guid=q[obj+0x28]}`; functor calls `0x140c16b80(obj,flags)` at `0x140c16a7f` | S31 confirmation buildings modules first | immediate `0x3fff0` @`0x1408ee7d8`; call `0x1408ee7f7`; functor `0x140c16a50` |
| 1800 `0x1414ed750` (695 B) / `0x140c160f0` (993 B) / `0x140c14650` (2013 B) | Dispatch handler `(0x9FF09E6D,0x84CB8F43)` → `CGameObject::Destruct` (`0x1414ed95b`, `0x140c16487` call `0x140c14650`) → flag dispatch bit4 fires `0x140c14e30` events (`0x140c1484b` test, `0x140c14857` call), bit5 DestroySounds, removal from area/container | Not used; sound already event7; bit4 ObjectDestroyed events | call sites/strings `rdgs::CGameObject::Destruct` |
| 1800 `0x141089b10` (614 B; table `0x145148898` slot 4; `0x141089b10 66 85 D2`, `0x141089c31 E8 9A 2C 00 00`, `0x141089c44 E8 97 C8 B8 FF`) | ModuleOwner teardown: `dx==0` copies vector `+0x10..+0x18`, loops handles in order: resolve `0x14088a570(area,handle,33)`, part 277 vt3, unregister `0x14108c8d0(ownerComp,part,1)` at `0x141089c31` (ModuleRemovedEvent), queue `0x140c164e0(moduleObj,2,0x3fff2)` at `0x141089c44` (next tick, context2) | S31/scene: normal demolish modules next tick, vector order | bytes `66 85 D2`; calls; table `0x145148898` slot4 |
| 1800 `0x140c164e0` (1309 B; `0x140c16916 E8 D5 41 F6 FF` call `0x140b7aaf0`) | DestructNextGameTick: stream `0x140b7aaf0(&s_230, u16(v1), arg3, 0xffffffff)` queued; log string `rdgs::CGameObject::DestructNextGameTick` | Delay next game tick | call `0x140c16916` |
| 1800 `0x140d18470` (961 B; `0x140d185ec`, `0x140d18630`, `0x140d18668`) | Refund/cost record builder; formula below; called building and per module | S31/build refund display (not built) | calls `0x14027eb58`/`0x14027ec32`/`0x14027f69a`/`0x14027ffc0` |
| 1800 `0x14207bf68 4D 8D 44 24 68`, `0x14207bf70 ... "DestructionConfirmation"`, `0x14207bf7a E8 11 BE FF FD` | Building reader tag DestructionConfirmation → Building+0x68 via `0x140077d90` | data rule | string/tag, offset +0x68 |
| 117 `0x142fde810` (1421 B) → `0x142fdfeb0` (2104 B) | CTargetModeDemolish ApplyDestructionRect/object loop: resolve `0x143176430(area,handle,64)`, skip comp381, comp339 health; `0x142fe0365 r16=0x1429f5210(asset Building block)`, `0x142fe0376 if b[r16+0x88]==0` normal; else `0x142ce4d40` at `0x142fe0389` (`E8 B2 49 D0 FF`) | S31/plot.rs 117 same two paths | call `0x142fe0389`, check `0x142fe0376` |
| 117 `0x142fe0525 E8 66 1C 3A 00` | Normal destroy call `0x143382190(obj, count<=1 ? 0x37fb0 : 0x37f90)`; bit15 clear | S31 normal no modules in call | call/immediates |
| 117 `0x142ce4d40` (1599 B; `0x142ce518c C7 45 28 B0 FF 03 00`, `0x142ce5302 BA B0 FF 03 00`, `0x142ce530e E8 3D CD 69 00`) | DestructionConfirmation context: functor flags `0x3ffb0`@`0x142ce518c`; direct `0x143382050(q[arg2+0x80],0x3ffb0)` at `0x142ce530e` | S31 modules-first route | immediate `0x3ffb0`; call |
| 117 `0x143382050` (109 B) / `0x143382190` (466 B; `0x1433821a3 73 4E`, `0x1433821b0 FF 50 10`, `0x1433821db E8 70 FE FF FF`, `0x143382354 E8 F7 26 A4 00`) | `0x143382050` resolves handle `0x143176430(...,127)` then `0x143382190(obj,flags)`; `0x143382190` bit15 gate at `0x1433821a3` (`jae` skip); if set, vt2(obj,346) component 346 vector, each handle `0x143382050(handle, args&0xffff7fff)` at `0x1433821db` modules first; then snap protected `0x14e865400` (named only), comp341 entries 6/7/8 → event `0x9ff09e6d/0xe75ef2a0`, else owner queue `0x143382354` thunk `0x143dc4a50` → protected `0x1511c24c0` (UNKNOWN) | S31 `0x3ffb0` modules first; `0x37fb0/0x37f90` none | bit15 byte, id346, call `0x1433821db` |
| 117 `0x143600110` (554 B; table `0x14574dda0` slot 0; `0x143600113 0F 85 07 02 00 00`, `0x143600205 E8 06 26 00 00`, `0x143600218 E8 43 1C D8 FF`) | ModuleOwner teardown: `if u16(arg2)!=0 return`; on 0 loops vector `arg1+0x10` via `0x1403f3a10`; resolve `0x143176430(island,handle,33)`, part 340 vt2(340,1), unregister `0x143602810(ownerComp,part,1)`@`0x143600205` (ModuleRemovedEvent), queue `0x143381e60(module,2,0x3ffb2)`@`0x143600218` (next tick context2); session bookkeeping `0x143076aa0` | S31/scene: 117 normal modules next tick after owner | bytes/calls/table |
| 117 `0x143381e60` (316 B; `0x143381f22 E8 29 2B A4 00` call `0x143dc4a50`, thunk `E9 6B DA 3F 0D` → protected `0x1511c24c0`) | DestructNextGameTick: log `rdgs::CGameObject::DestructNextGameTick`, queues via `0x143dc4a50` → protected `0x1511c24c0` (UNKNOWN) | Next-tick delay | log strings `0x14572fe68`/`90`, call `0x143381f22` |
| 117 `0x1429f5210` (314 B; `0x142a91a10(arg1+8,&s_30,&home_8)` block id 339, variation/control branch, returns s_18 or q[s_30+8]) | Building-block lookup wrapper (not `[arg1+0x20]`; caller computes `q[q[obj+8]+0x20]` at `0x142fe0320`/`0x142fe0363` before calls at `0x142fe0322`/`0x142fe0365`); +0x88 DestructionConfirmation (reader `0x142a78c40`) | data rule | tag reader/offset 0x1429f5210 |

### Formulas whole

1. **Flag bit 15 (both games):** module recursion iff `(flags & 0x8000) != 0`. 1800 tool flags `0x37ff0=229360` (`&0x8000=0`), `0x37fd0=229328` (`0`), confirmation `0x3fff0=262128` (`0x8000`); recursion child flags `flags & 0xffff7fff` (`0x3fff0 → 0x37ff0`). 117 tool `0x37fb0=229296` (`0`), `0x37f90=229264` (`0`), confirmation `0x3ffb0=262064` (`0x8000`), next tick flags `0x3ffb2=262066` (`0x8000`), `0x3fff2=262130` (`0x8000`); recursion child `0x3ffb0 → 0x37fb0`.
2. **1800 refund per resource (`0x140d18470`; refute-fixed):** inputs `R = f[DifficultySettings+idx*20+0x18]` RefundPercent (%), `D=i[costBlock+0x28]` (cost-list divisor int), `(id,a)` cost entries at `q[cost+0x10]..q[cost+0x18]` (amount game units), `n=arg4` count int, `rate=arg5` f32 raw HP fraction (raw i16 HP/maxHP, no clamp; 1.0 full), flags arg6/7/8 (`b[out+0xb]` is **not** an input). `t6 = R*rate/100*(-1)`; skip if `|t6|<1e-6 || n==0 || id==0`; `t7 = a*n*t6` (f32); `t8 = int(t7)` (C truncation); **effective `q = trunc(t7)/D`** signed idiv (`0x140d18628` cvttss2si, `0x140d18659` idiv); the alternative adjustment at `0x140d18632..57` (`v=exact?t8:t8−1`, `v<0 ? v−D+1 : v+D−1`, `v2/D`) is **unreachable** because `b[out+0xb]` is cleared at `0x140d18549` before the loop and set 1 only at `0x140d18683` after it; output added by `0x140b21960(out,id,q)` (negative=refund). Numeric: `R=100,rate=0.5,n=1,a=2,D=1 → t6=-0.5,t7=-1.0,t8=-1,q=-1`; `R=50,rate=1,a=3,D=2 → t6=-0.5,t7=-1.5,trunc=-1,q=0` (trunc toward zero); range `q≤0` for `R,rate≥0`; at most `a*n*R/100` returned per good.
3. **Module vector order:** component 291 (1800)/346 (117) `+0x10..+0x18` 8-byte handles; filled/updated by `0x14108c8d0` (1800, ascending CultureSlotIndex INFERRED) / `0x143602810` (117); both teardown and bit15 loops walk front-to-back (PROVEN today).
4. **Next-tick delay:** 1800 `0x140c164e0(module,2,0x3fff2)` / 117 `0x143381e60(module,2,0x3ffb2)` both log `Destruct next GT with context {} ({})` and send a queued command; modules are queued by DestructNextGameTick for the next game tick (name/log; exact scheduler timing/tick length not read; 117 100 ms prior doc not part of job, 1800 length not read). No delay in DestructionConfirmation path (module streams before owner in one call; queue scheduling not traced).

### Old-note marks placed (2026-12-31)

- `assets-and-packages.md:1821-1823`: **WRONG/confirmed:** lines' old bit15 statement confirmed for `DestructionConfirmation` paths but demolish tools do not set bit15 (`0x37ff0/0x37fd0/0x37fb0/0x37f90`); normal module removal is ModuleOwner teardown next tick. (Line 1821 already WRONG Job 222).
- `assets-and-packages.md:1824-1827` "what becomes of modules UNKNOWN... who calls 0x3FFF0/0x3FFB0 not read": **ANSWERED 2026-12-31:** ModuleOwner teardown `0x141089b10` (1800) / `0x143600110` (117) queues modules `0x140c164e0(...,2,0x3fff2)` / `0x143381e60(...,2,0x3ffb2)` next tick in vector order; 0x3fff0 callers `0x1408ee520`/`0x140c16a50` (1800), 0x3ffb0 callers `0x142ce4d40`/`0x142ce0080` (117).
- `assets-and-packages.md:2168,2183` (Job 222A "both 0x37ff0/0x37fd0 have bit15 set" + formula 6): **WRONG, 2026-12-31:** `0x37ff0=229360`, `0x37fd0=229328`, both `&0x8000=0`; formula 6 condition/body right but these flags do not satisfy it; normal modules via `0x141089b10`.
- `ANNO1800-OBJECT-STATE-MAP.md:2386,3501` "modules die with building via flags bit15": **clarified:** bit15 only for confirmation/group paths; demolish tool clears it; modules die through ModuleOwner teardown next tick.
- `ANNO117-OBJECT-CONDITION-BITS.md:3938-3941`: **partly WRONG/clarified 2026-12-31:** true for `0x3ffb0` route (`0x142ce4d40`, `0x142ce0080`, DestructionConfirmation); direct demolish `0x142fe0525` uses `0x37fb0/0x37f90` no bit15 → modules next tick via `0x143600110`/`0x143381e60(...,2,0x3ffb2)`; lines 3966/3967 stay for `0x3ffb0` route.
- `sound.md:3688-3689`: **clarified:** Destroy chain module recursion only if flags bit15 set; normal demolish flags clear it.
- `ANNO1800-OBJECT-STATE-MAP.md` ~3775/3896 `0x140c14650` bit4 fires `0x140c14e30`: **confirmed 2026-12-31** (`0x140c1484b` test, `0x140c14857` call).

### Counts

- **PROVEN:** 24 (listed in job answer: tool/flags/paths both games, bit15 gate, ModuleOwner teardowns/next tick, confirmation paths, refund formula/loop, tags/counts, grain farm normal).
- **INFERRED:** 4 (teardown invoked during owner destruction; ObjectDestroyed event bit4 leads to teardown or another callback; next-tick = 100 ms INFERRED from prior 117 doc, 1800 length not read; 117 vector order = placement order).
- **UNKNOWN:** 4 (caller/dispatcher of teardown slots; 117 refund formula/consumer; whether all 1800 selection paths reach module refund loop; 117 polygon field record removal and protected queue bodies `0x1511c24c0`/`0x14e865400` named only).
- **NOT FOUND:** 1 (no plain-code caller of ModuleOwner teardown slot in either game; only data table refs).
- **Viewer notes:** `rust/app/src/check.rs:458-468` `--take-away` and CHANGELOG:32; `scene.rs` no ModuleOwner owner link; implement owner removed now/modules next tick vector order, confirmation modules-first; 1800 per-module refund HP fraction; 117 refund UNKNOWN.


## Job 315 — Anno 117: an ornament's second text (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01. Subagent pieces code and data read 2027-01-01 (`deepseek's subagent, not read again by deepseek`); parent merged.

**The two texts of an ornament in Anno 117 (PROVEN):**
- `Values/Ornament/OrnamentDescription` (Text, 107 uses: 100 OrnamentalBuilding, 6 OrnamentalSlotBuilding, 1 OrnamentalAqueductBuilding; e.g. asset 80820 "HoF Ornament Roman 1x1 Lion Statue", assets.xml line 259920 `OrnamentDescription -6902341628013363145`). Property block `Ornament` (property 349 / `0x15D`); XML reader `0x14274d310`: `OrnamentDescription -> arg1+0x20` (8-byte LineId) via `0x14279ff70`, bytes `0x14274d3c8..3d8` (`lea` tag string `0x14554f468`, call `0x14274d3d3`). Same reader: `PlazaSize +0x10` (`0x14274d364`, tag `0x145645af8`), `OrnamentUnit +0x14` (`0x145645b30`), `OrnamentIconInfotip +0x18` (`0x145645b18`, 0 shipped), `MusicHall +0x28..+0x30`, `MoodImage +0x38`.
- `Values/Standard/InfoDescription` (Text, 3111 uses in 117 assets.xml; 123 OrnamentalBuilding carry it, 31 write 0). Property `Standard` = number 2 (`0x143ad9db6`); XML reader `0x14284b810` (396 B, table `0x145669940`): `GUID +0x10`, `Name +0x18`, `IconFilename +0x20`, `+0x28` vector, `InfoDescription -> arg1+0x30` (8-byte LineId), bytes `0x14284b964..97b`, string `0x145660750`; second registrar/copy path `0x14284ba70` (table `0x145669948`). 117 stores both as int64 LineIds (1800 uses int32 ids).
- Shipped counts (Template OrnamentalBuilding, 144 assets): both own 100; own OrnamentDescription without own InfoDescription 0; InfoDescription only 23; neither (both inherited) 21. Template default `InfoDescription` = LineId `-6900699390049055044` ("Ornaments generate a small amount of Prestige for the city."). 15 assets have own InfoDescription and own OrnamentDescription with **different** LineIds; 85 have both equal.
- Which one the card shows in Anno 117: **`InfoDescription`** (the ornament's own when set, else the template default). Evidence: facts module test of commit 55fe0f70 (`rust/files/src/facts/mod.rs`, `texts_of_ornaments`) passes 107 of 107 Anno 117 ornaments with the rule "117 gives each ornament its own InfoDescription, which its card shows"; shipped card template in `data/infotips/export.bin` (template 25000020) uses `ToolOneHelper:GetInfoDescription(RefGuid)` (InfoDescription). **The 117 picker function/rule for `OrnamentDescription` is UNKNOWN** — no 117 function choosing between the two was traced; `OrnamentDescription` string `0x14554f468` has 3 code users in 117: readers `0x14274d310`, `0x1446b2b60` (descriptor/string path), and `0x141ec7df0` (UI binding factory building `"OrnamentBtn"`/`"OrnamentDescription"` nodes, callers `0x141eba3f0`; helper `0x141eeb460` uses `halo::CShopOrnamentData`, likely shop/Ha...). Getter for property 349 not located (`B8 5D 01 00 00` gave false/protected hits); `MenuTypeOrnamentInfoTip` `0x1456996a8`, user `0x142b1d200` not read. Anno 1800 rule (`0x142e4f090` slot of table `0x145406bc0`, bytes `0x142e4f262..71`: OrnamentDescription if != 0 else InfoDescription, field `0x14231c940`, 777 ornaments) is **Anno 1800 only**, not evidence for 117.
- Three shipped ornaments with both texts (assets.xml + texts_english.xml from `data/base/config/gui/texts_english.xml`):
  1. Asset 182468 "HoF Ornament Egyptian 1x1 Excavation": InfoDescription line 266369 `-6901070781079847525` → texts line 166508 "A chance find of old amphoras turned into a veritable discovery when workers found the '77 wine still fit for human consumption."; OrnamentDescription line 266439 `-6902341628013363145` → texts line 153640 "The sculptor got up close to the subject and made a few hasty sketches."; card shows InfoDescription (amphoras).
  2. Asset 93614 "Ornament Roman Structure 1x3 Arch 02": InfoDescription line 278220 `-6901402483503478410` → texts line 163123 "Teasingly showy— a little arch, even."; OrnamentDescription line 278375 `-6905519714961790004` → texts line 121476 "Let's make an entrance."; card shows InfoDescription.
  3. Asset 182470 "HoF Ornament Egyptian 1x1 Obelisk": InfoDescription line 266747 `-6901492924664284834` → texts line 162126 "In case you need to make a point."; OrnamentDescription line 266820 `-6902341628013363145` → texts line 153640 "The sculptor got up close to the subject and made a few hasty sketches."; card shows InfoDescription.
  More differing examples: 182469 "HoF Ornament Egyptian 1x1 Chariots" (Info `-6913322004661991352` line 42502; Orn `-6902341628013363145` line 153640); 80574 "Ornament Roman Shrub 1x1 Flowers" (Info `-6905929249431133230` line 117445 "Every colour a different signifier."; Orn `-6916954394450918976` line 5987 "A touch of colour for your city."); 182966 "Connect Ornament 1x1 Statue Golden Emperor" (Info `-6908219956392687787` line 94162; Orn `-6912794440445268793` line 47830).
- Facts doc of 55fe0f70: commit wrote no file under `docs/` (only `rust/files/src/facts/mod.rs`; rule comment lines 127-137 `description_of`, ornament texts helper 383-397); this answer stands in `docs/shared/fixes/assets-and-packages.md` (`## Job 315`). Docs mentions of the tags: `ANNO117-NAMES-WORDS.md:34453`, `ANNO117-SETTINGS.tsv:9962`, `ANNO1800-SETTINGS.tsv:8097`, `ANNO117-07-EXECUTABLE.md:1503,1544`.

Gaps: 117 card picker code and rule for the second text NOT FOUND; card text rests on 55fe0f70 test + template handler (no UI frame read). Asset 80604 OrnamentDescription LineId `-6913855506829785790` absent from texts_english.xml (not used as example).

## Job 324 — Both games: how much a building makes (2027-01-01, partly)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01. Subagent piece read 2027-01-01 (`deepseek's subagent, not read again by deepseek`); parent merged. **Partly:** 117 actual P_cur normal-tick body `0x14ff29fd0` (protected part, 13,438 B) NOT UNDERSTOOD (only readable event-1 branch gives `P_target × workforce × fertility`); 117 BuildingBuff ProductivityUpgrade/AdditionalOutput path to Buffable/OnProductionFinish not traced (protected); 1800 island/area factor `+0x1D4` source (`0x140d50550`), maintenance factor `0x1410632c0`, worker-shortage path UNKNOWN; no worker/workforce term found in 1800 P/F0/fertility.

### (a) Productivity whole

**Anno 1800** — Factory7 fields: `+0x1F8` T_ms, `+0x1EC` base/100, `+0x1D4` island/area factor, `+0x1D0` session/event bonus, `+0x1D8` electricity E, `+0x1E0` main-module bonus, `+0x1DC` module multiplier, `+0x1E4` FreeAreaProductivity factor, `+0x1E8` maintenance factor, `+0x1F0` F0, `+0x1F4` current P, `+0x134` remaining ms, `+0x130` InProgress, `+0x200` paused, `+0x208` fertility gate.
1. **Cycle length** `0x140d50ad0` (509 B): `T_ms = trunc(float(i[FactoryBase block+0x40]) * 1000)` (`0x140d50b38 movd xmm0,[rax+40h]; cvtdq2ps; 0x140d50b40 mulss [0x14550df10]=1000; cvttss2si; 0x140d50b62 mov [arg1+1F8h]`); no FactoryBase → `0x7FFFFFFFFFFFFFFF` (`0x140d50b4f`). `CycleTime` tag seconds (default 30, reader `0x14220e360`).
2. **Base productivity with items/buffs** `0x14220e270(FactoryBase, UpgradeList[846]+0x10)` (239 B): `base = i[block+0x44] BaseProductivity` (default 100); per UpgradeList entry FactoryUpgrade block (property 824 via `0x14202da90`): `Value i16 [+0x10]`, `Percental b[+0x12]`; Percental==0 → `flat += Value`; else `pct += Value`; `B_eff = clamp_by_sign(base) of (pct*(base+flat)/100 + (base+flat))` (i64 trunc toward 0, `0x14220e300..354`); stored `f[+0x1EC] = float(B_eff)/100` (`0x140d50ba2`).
3. **Factors every 100 ms tick** `0x140d523b0` (854 B, called `0x140d49ad7`):
   - `f[+0x1D4] = 0x140d50550(host,0,arg3)` (112 B): `host.vt3(778 LogisticNode,1)` → `(comp+0x10).vt2()` → `r2.vt40(&home_8, assetId, 0, ...)`; returns `f[r3]` if `b[r3+4]!=0` else 0 (meaning UNKNOWN; area factor candidate, not proven workforce).
   - `f[+0x1D0] = f[+0x1C8]+f[+0x1CC]` written `0x140d496c0` (561 B): `+0x1C8` from session map keyed asset GUID + participant; `+0x1CC = 0x1409b5e10(session, 15, v3, 0)/100` when asset matches event table else `"...13..."/100` (`0x1409b5e10` 270 B; event types 15/13, names UNKNOWN).
   - `f[+0x1D8] = E`: only if `host.vt3(768 Electrifiable,1)` non-null and `0x140d469a0(comp)` true (`0x140d469a0` 85 B: Industrializable 775 byte `+0x11 Boosted` or `+0x10 Mandatory` nonzero AND `b[comp+0x21] IsPowered` or session global bit `0x1000` at `[q[0x1462d5c60]->0x50+8]`). Then `0x140d46a00` (137 B) reads `+0x10 ElectricityBoost` (default 1) and `0x1421f8cc0` (475 B) adds UpgradeList 846 entries' property 828 IndustrializableUpgrade `i16[+0x14]` to flat (`b[+0x16]==0`) or pct (`!=0`), result `E = (base+flat) + pct*(base+flat)/100` clamped by sign of base (`0x1421f8e4e..5f`); E=1 default = +100 points.
   - `f[+0x1DC] = 0x140d4b620(host)` (208 B): needs asset ModuleOwner block 291 (`0x14200c590`), runtime `ModuleOwner` comp 291; `L = 0x14108e6d0(comp)` (189 B: base_limit `i[block+0x10]` + `sum(i[0x14202e390(entry)+0x10] ModuleLimitPercent)*base_limit/100`, `0x14108e75f..84`), `R = i[block+0x50] ModulesRequiredForFullProductivity`, `I = i[block+0x88] ImplicitProductivityModules`. If R==0: `R = I + L`; if still 0 return 1. `Lsafe = (L==0)?0x7fffffff:L`; `C = 0x14108ec20(comp,0,1)` (Main category working count, 88 B); return `float(min(C,Lsafe) + I) / float(R)` (`0x140d4b6b0..ce`); no clamp at 1; if session byte `q[0x1462d5b88]->+0x93 != 0`, `0x140d523b0` replaces by `max(1, f)` (`0x140d5247d..9b`).
   - `f[+0x1E0] = min(i[comp291+0x50], L) * (f[ModuleOwnerBlock+0xA4] / float(L)) / 100` when `L!=0` and asset block present (`0x140d524fd..5253b`; `MaxProductivityBoostForBoostedModules` = +0xA4); else 0.
   - `f[+0x1E4] = 1` if no FreeAreaProductivity(772); else if `i[comp+0x20] > i[comp+0x1c]` (target trees > good tree count) → 0; else if `(b[host+0x58]&1)==0` (inactive owner) → −1; else `f[comp+0x18]`; session byte !=0 → `max(1, f)` (`0x140d525c5`).
   - `f[+0x1E8] = 0x1410632c0(comp779 Maintenance)` unless no Maintenance comp or asset has Powerplant block 789 (`0x14202b790`) → 1 (`0x140d525c8..2636`); `0x1410632c0` (219 B) calls `0x1407c0580` (44 B) with comp `+0x10c/+0x104`; exact meaning UNKNOWN, treated as 1 in examples (INFERRED default 1).
   - **`F0 = f[+0x1F0] = max(0, (f[+0x1D4] + f[+0x1EC] + f[+0x1D0] + f[+0x1D8] + f[+0x1E0]) * f[+0x1DC] * f[+0x1E4])`** (`0x140d5267b`): add all points first, then multiply module and free-area factors, clamp 0.
4. **Current P** `0x140d4e790(host,arg2)` (297 B, called `0x140d52710`): `if b[+0x21F]!=0 return 1.0` (per-participant table flag: `0x140d50cbc` reads `b[ownerId<=168 ? ownerId : 0 + [0x1462da320]+0x11bb]`); `if b[+0x130]==0 && arg2==0 return 0` (not InProgress); `if b[+0x200]!=0 && arg2==0 return 0` (paused e.g. Pausable bit 9 without power); `if b[+0x208]==0 return 0` (fertility gate); `P = F0 * f[+0x1E8]`; heated factor if `globalSessionByte==0 && b[+0x203]==0 && host.vt3(773 Heated,1)` → `f[0x14202a790(asset)+0x14]` else 1.0 (`0x140d4e820..6e`); incident `q[+0x228]`: `r=0x14022e6e0(...)`; if r!=0 or `u8(r)==b[+0x130]` → `P *= float(r)` (`0x140d4e872..8f`); optional `q[+0x230]` → `P *= f[q+0x230 +4]`.
   - **Fertility gate** `0x140d50280` (404 B): 1 for special classes Monument 292 / Powerplant 789 / `0x140c208e0` / HeatProvider 774 / BuffFactory 765 or session byte +0x93 != 0; else if Factory7 asset block 769 (`0x14202a390`) `i[+0x10] NeededFertility != 0`: island `0x140afdf50(player+0x50, w[host+0x2c])`, set `0x140b0eec0(island, fertilityId)`; if not set scan UpgradeList 846 FactoryUpgrade 824 `i[+0x14] AddedFertility == fertilityId` → 1 else 0; missing asset/block/player leaves initial 1.
5. **Cycle/output** tick `0x140d49a10` (646 B, every 100 ms): inputs `+0x148..+0x150` checked `(LogisticNode+0x18).vt11(...,48) < Amount` or incident `0x14022e6e0 <= 0` → `b[+0x202]=1` else 0 (`0x140d49a4a..acd`); recompute factors; `0x140d52710`; if `b[+0x130]!=0 && |P|>=1e-6` → `f[+0x134] -= P*100` (`0x140d49b13` const 100 `0x14550dde8`); `<=0` → `OnProductionFinish 0x140d527a0`. Start `0x140d521e0` (454 B): consumes each input `vt19(...,product,amount,18,0,0)` (`0x140d52332`), sets `b[+0x130]=1`, `f[+0x134]=float(T_ms)`. Finish `0x140d527a0` (1133 B): clears `b[+0x130]`, adds main `{i[+0x168],i[+0x16c]}` to own LogisticNode storage via `0x1410e4fa0` (`0x140d529e6`), then calls `0x140d51070` (`0x140d52a44`) for AdditionalOutput.
   - **Extras** `0x140d51070` (1070 B): increments `i[host+0x140]` wrap 100000; `idx = low32(ownerId+0x28) + c`; per UpgradeList 846 FactoryUpgrade 824 `AdditionalOutput` item stride 0x10 `{Product+0, Force+4, Cycle+8, Amount+0xc}`: product = Force ? `i[host+0x168]` : `i[item+0]`; fires iff `(idx + product) %u Cycle == 0` (`0x140d5119f`), adds Amount via LogisticNode vt18 type 18, pushes `{product, amount}`; never consumes inputs.
   - **Output/min** = `(60000/T_ms) * P * A_out`; with extras avg = `(60000/T_ms) * P * (A_out + Σ Amount_i/Cycle_i)`; cycle while working = `T_ms/P`; inputs/min = `(60000/T_ms) * Amount_in * P`. Transport booking `0x140d533d0` uses F0 (no extras/maintenance/incidents): `60000/T_ms * Amount * F0` (`0x140d5347d` take, `0x140d53591` make).
6. **Not in P:** streets — no street/distance/SpeedFactor term in `0x140d523b0`/`0x140d4e790` (roads only change cart round trip; storage full/missing input stops cycle, P=0 via gates); workers/workforce — no worker count or workforce factor found in `0x140d523b0`/`0x140d4e790`/`0x140d50280` (shortage path UNKNOWN; `+0x1D4` only unread candidate); item counts only via UpgradeList buffs; modules via `+0x1DC` and farm tracker `+0x1E0`; fertility gate (0/1) not multiplier; electricity additive point E then × module/free-area; free ground `+0x1E4`; working conditions/island buffs only in `+0x1D4`/`+0x1D0` (UNKNOWN names).

**Anno 117** — Factory7 fields: `+0x1D0` L_ms; `+0x1C0` buffed base/100; `+0x1B0` boosted-module points; `+0x1B4` farmfield factor; `+0x1B8` free-area factor; `+0x1BC` **WorkforceProductivityFactor**; `+0x1C4` P_target; `+0x1C8` P_cur; `+0x1E0` fertility factor; `+0x138` cycle active; `+0x13C` remaining ms; `+0x1EC/+0x1ED` fertility bypass flags; `+0x1F0` forced-1 flag; `+0x1D8` blocked flag.
1. **Cycle length**: tick `0x143717df0` calls `0x14ff28e80` (protected part, 449 B) which stores target; `0x14ff08f50` (protected part) computes `L_ms = trunc(float(i[FactoryBase block+0x48] CycleTime) * 1000)` else `0x7fffffffffffffff`, stored `0x14ff24300` (protected part, 671 B) at `q[+0x1d0]` (`0x14ff24354`).
2. **Base productivity with Buffable 905 items**: `0x14ff24300` calls `0x14bd7b310` (protected part, 228 B) with `FactoryBase block` and `(Buffable 905 +0x10)`; `base=i[block+0x4c] BaseProductivity` (default 100); per 16-B Buffable entry `{item*, weight f32 +8}`, item def `0x142a20550`: `Value i16 [+0x10]`, `Percental b[+0x12]`; flat/pct add `int(Value * weight)` (weighted); `B_eff = clamp_by_sign(base) of (pct*(base+flat)/100 + (base+flat))`; stored `f[+0x1c0]=float(B_eff)/100` (`0x14ff24396`).
3. **Target productivity** `0x14ff28e80(comp)` (protected part, 449 B; wrapper `0x143720210`, 109 B; called every tick `0x143717e25`):
   - `+0x1b0 = 0x1437198d0(comp)` (160 B): needs asset ModuleOwner block 346 (`0x14c4ec090`, protected part) and runtime comp 346; `L = 0x143603d90(comp,0)` (811 B: `base = i[block+0x10]` Main limit; `bonus = trunc(sum int(i[0x142a20a50(buff)+0x10] ModuleLimitPercent * weight))` over active Buffable 905 OR participant buffs; return `L + L*bonus/100`; L==0 → 0x7fffffff per Job 124 INFERRED, not re-read today). Return `float(min(i[comp+0x50], L)) * (f[ModuleOwnerBlock+0x68] / float(L)) / 100`; `+0x68 MaxProductivityBoostForBoostedModules` (4 shipped assets set 50; default 0); `i[comp+0x50]` = boosted main-module count (from `0x143600340`: Farmland/BoostedByFarmland modules whose irrigation/water test passes).
   - `+0x1b4 = 0x1437197d0(comp)` (245 B): no runtime ModuleOwner(346) → 1; no asset block → 0; `baseLimit = i[block+0x10]`; if <=0 → 0; `t3 = i[comp+0x70]/4` (working Main quarters / 4 = tiles/modules); `L = 0x143603d90(comp,0)`; `t4 = float(min(t3, L)) / float(baseLimit)`; if t4 >= 1 return t4 (can exceed 1); if t4 < 1 and `Factory7(854) block f[+0x18] MinFarmfieldProductivity > t4` (default 0.15, properties.xml:8862) → 0 else t4.
   - `+0x1b8 = FreeAreaProductivity(857) block f[+0x18]` if present and host active `b[+0xb4]&1`; present & inactive → −1; absent → 1 (`0x14ff28ed7..f15`).
   - `+0x1bc = f[Maintenance(860) block +0x68]` else 1 (`0x14ff28f23..f36`, getter `0x142a1dd50`); name proven by game's own debug printer `0x143715f00` (5645 B): string `"   WorkforceProductivityFactor "` prints `f[+0x1bc]` (`0x14371635a vmovss xmm2,[r13+1BCh]` then `0x1437163a9`); where Maintenance +0x68 is computed (workforce deficit) NOT traced.
   - **`P_target = f[+0x1c4] = max(0, (f[+0x1c0] + f[+0x1b0]) * f[+0x1b4] * f[+0x1b8])`** (`0x14ff28f3e..f6e`, `vmovss [rbx+1c4h]`): base + boosted points, then × farmfield and free-area factors, clamp ≥0.
4. **Current P** `f[+0x1c8]`: every tick `0x143717df0` calls `0x1437203d0` (24 B) → `0x14ff29fd0` (protected part, 13,438 B; body NOT UNDERSTOOD via short; summary reads `+0x138b, +0x1bc f32, +0x1c4 f32, +0x1c8 f32, +0x1d8b, +0x1e0 f32, +0x1f0b`, writes `+0x1c8 f32`; numbers 1e-6, 1; exact formula UNKNOWN, readable branch below has same inputs). Readable event-1 branch `0x14fef2070` (protected part, 508 B) case arg2==1 (`0x14fef20d2..212b`): `if b[+0x1f0]!=0 -> P_cur=1`; `else if b[+0x138]==0 or b[+0x1d8]!=0 -> P_cur=0`; `else P_cur = f[+0x1c4] * f[+0x1bc] * f[+0x1e0]` (PROVEN for that branch).
   - **Fertility factor** `0x14371cee0` (410 B, called `0x14fef2182`/`0x14fef2221`): if `b[+0x1ec]` (host has component 347) or `b[+0x1ed]` (`0x14f20dff0` protected part, 82 B: asset has blocks 343, 353 and ModuleOwner 346) → `+0x1dc=0`, `+0x1e0=1`, return; else read `Factory7(854) block i[+0x10] NeededFertility`; if 0 → 1; else world fertility `r4 = 0x14ef2e1c0(area+0x78, host tile)` (protected part, 40 KB; body not read) and `0x1432ed900(r4, i[fertype])` (77 B) returns percent; `v1 = float(r5)/100`; if v1 < 1, each buff entry from `0x14f1eaa80(host)` (protected part) whose item def `0x142a20550 i[+0x14] == ferttype` adds `float(i16[+0x18])/100`; clamp `max(...,0)`; store `+0x1e0`.
5. **Cycle/output**: tick `0x143717df0` (545 B, 100 ms): gate owner active `b[host+0xb4]&1` and `b[+0x1f0]==0`; `0x14371fea0` input availability; target, current, display; if `b[+0x138]!=0` and `|f[+0x1c8]|>=1e-6` (`0x143717e69`, const `0x146323764`) → `f[+0x13c] -= f[+0x1c8]*100` (`0x143717e83`, const 100 `0x146324498`); `<=0` → `OnProductionFinish 0x143720470` (`0x143717e90`): clears `b[+0x138]`; adds main `{i[+0x160] product, i[+0x164] amount}` to area storage if `FactoryBase.b[+0x60]!=0` (`0x1437207ba`) else local storage (`0x1509b0fd0`, `0x143720f58`); no AdditionalOutput loop (`0x143720470`).
   - Cycle time = `L_ms / P_cur`; output/min = `(60000/L_ms) * Amount_out * P_cur`; inputs/min = `I * (60000/L_ms) * P_cur`.
   - Nominal rate `0x143721920` (938 B) uses **P_target**: input `float(i[v2+4]) * (60000/float(q[+0x1d0])) * f[+0x1c4]` at `0x1437219b2`; output `60000/float(q[+0x1d0]) * float(i[+0x160?]) ... * f[+0x1c4]` at `0x143721bac`; booking uses P_target not P_cur.
   - Extras: 117 data has `FactoryUpgrade/AdditionalOutput` on 58 BuildingBuffs (e.g. 77960 `BuildingBuff Silo`: Force 1, Cycle 3, Amount 1) and `ProductivityUpgrade` on 225 BuildingBuffs; consumer applying them to Buffable 905 and AdditionalOutput loop NOT found in readable code (likely protected ≥0x1478ed000; job work-list same) → UNKNOWN in output rate.
   - Workers: 117 factor = `WorkforceProductivityFactor` = Maintenance(860)+0x68 (`f[+0x1bc]`), multiplied into P_cur (not P_target) in readable event-1 branch and read by protected tick; how +0x68 computed NOT traced.
   - Streets: no term in productivity; only cart arrival/input wait (`b[+0x1da]` waiting; `b[+0x1d8]` zeroes P_cur in fast branch), same as 1800.
   - Boosts: 117 has no electricity property; boosts = (i) Buffable 905 item/buff flat/percent on BaseProductivity (`0x14bd7b310`, protected part), e.g. water buff 28480 +50 flat; (ii) boosted pasture modules `MaxProductivityBoostForBoostedModules` via +0x1b0; (iii) FreeAreaProductivity via +0x1b8; (iv) fertility via +0x1e0; (v) `MinFarmfieldProductivity` threshold in +0x1b4.

### (b) Work-area overlap vs "radii must not overlap"

- **Work areas (FreeAreaProductivity radii) DO overlap in both games — sharing, not refusal.** No rule forbids two work-area circles to overlap.
  - **1800** `0x140d5ca40`: free tile covered by n other same-`FreeAreaType` areas gets weight `w = 1/(1+n)` (`0x140d5d9d0`; cover++ `0x140d5d7fd`); `S = Σ w`; `area% = S*100/N` (`0x140d5df04`; N all circle cells before tile tests); different type: only strictly higher `Prio` observed (`0x140d76890` observer: same type or `other.Prio > own.Prio`, and `dist <= R_own+R_other`, `0x140d76908..7a`; Prio region `Trees[type]+0x1144`), higher Prio takes tile whole (own tick skips `0x140d5d76a if v198 > s_328`). Radius `R = min(trunc(InfluenceRadius),30)` (`0x140d5ca00` 59 B, `0x140d5ca33`). Factor: 1 if `area% >= needed`; else `Min + (1-Min)*area%/needed` (`0x140d5df12/31`); Min = `MinProductivityFactor` born 0 (no shipped asset sets it). Needs `NeededAreaPercent (+0x14)`; special zero when target==0, good trees==0 and PlantTree==0; streets count unless street record bit2 IsGroundDecal=1; buildings block; granted tiles by same-type buildings share, higher Prio steals.
  - **117** `0x143728bc0` (4578 B): per quarter (`usable`); candidate list `0x143774f20` (478 B) includes same owner active, same `FreeAreaType` OR foreign `Prio > own`, radius>0, `R_own+R_other >= distance` (`0x14377503f..9c`). Per quarter: if covering foreign Prio > own → stolen/skipped (`0x1437297db`); else `n++`, weight `1/(1+n)` (`0x14372981f`; self n starts 1 → two same-type = 1/2 each); `W = Σ weights`; `usable = min(int(W)/4, Rmin²*270/100)` (`0x14372999b`); needed = `NeededArea` + item `NeededAreaUpgrade` flat/pct (`0x1437299d6..a8e`, `*arg5 = int(float(v160*arg6)/100 + float(v160))`, real arg6=0); factor 1 if `usable >= needed` (`0x143729ae2`), else `Min + min((1-Min)*usable/needed, 1)` (`0x143729b6e`); Min never set in data (0). Radius `R = min(trunc(R_eff),20)` (`0x143728200` 125 B, `0x14372826f int(f3)<20?int(f3):20`; R_eff = base + Buffable 905 InfluenceRadiusUpgrade flat/pct at `0x14292f1b0`); circle `x²+z² < R²`. All shipped Prio = 0 (no `<Prio>` tags in 117 regions) → different FreeAreaTypes ignore each other; same type shares quarters `1/(1+n)`. 19 building assets use FreeAreaProductivity (NeededArea 45..180 etc.).
- **Where the game DOES forbid overlapping radii (placement refusal, not work areas):**
  - **1800 — `ItemContainer/SocketScopeRadiusOverlapCategory`**: block `+0x20 SocketScope` (2=Radius), `+0x24 SocketScopeRadius` int, `+0x28` category u16 (default None 0). `0x140b331c0` (654 B) requires held asset `SocketScope==2 && category!=0`, queries property 740 objects; callback `0x140b33450` (403 B) skips different category; computes `R = r_held + r_cand`, `d2 = dx²+dz²` float32, refuses iff `float32(R*R) > d2` (strict; tangent allowed; bytes `0x140b33590..5b2`); refusal mask bit 7 (`0x140b2c30b bts edi,7`), red ghost state 0, text 13497 "Overlapping optimization radius not allowed". Different categories/None may overlap. Shipped: category elements 9 in assets.xml — Postbox (7 post office assets, e.g. 3741, radius 24), HarborOffice (Dockland-Main 601470 radius 30, HarborOffice template radius 20), Townhall (100415, template Guildhouse radius 20); template Guildhouse category Guildhouse radius 20 (Guildhouse 1010516 radius 15 uses category Guildhouse), template HarborOffice category HarborOffice radius 20. So buildings: Guildhouse, Townhall, HarborOffice/Docklands, Postbox (same category only). Effects: socketed effects reach target when `r_source² >= dx²+dz²` (inclusive) same owner; same effect GUID once per target.
  - **117 — `BuildingRestriction` property 370** (`RestrictionRadius`, `RestrictionCategory`, `CheckAgainstList`, colours): `0x1434fa650` (1908 B): per object with property 370 (`0x1433a7680(r1,370,0)`), skips itself; candidate block 370; category `w[+0x14]` must be <4; held's `CheckAgainstList` bit for category (`0x1434fab7f bt`); `R_cand = 0x1434fae60(candidate asset)` (330 B: `RestrictionRadius +0x10`; if candidate tower (block property 363 via `0x14c519680` protected part) multiply by `clamp(1 − Σ f[prop919 block+0x10]/100, 0, 1)` from protected lists `0x14f69bed0`/`0x14c7b05a0`); held radius in farg4; **refuses iff `(R_cand + R_held)² > dx² + dz²`** (`0x1434fabc4 t3=[v19+0xa4]-[held+8]; t4=t3*t3; t5=[v19+0x9c]-[held]; if (f8+farg4)^2 > t4+t5*t5 goto refusal`): strict, tangent allowed. Shipped templates: **Villa** 31032/149838 radius 16 category Villa CheckAgainstList Villa;GuestHouse; **GuestHouse** 87350/51/149839 radius 12 category GuestHouse CheckAgainstList Villa;GuestHouse; **MilitaryTowerUnit** (10 assets) radius 8 category Tower CheckAgainstList Tower; some assets override 24/36 (3×24, 2×36). Different category not in list may overlap.
  - 1800 has no `BuildingRestriction` in this sense; 117 has no ItemContainer overlap category. Both keep free work areas sharing. So "radii must not overlap" is true only for those special placement radii (1800 Guildhouse/Townhall/HarborOffice/Postbox same category; 117 Villa/GuestHouse/Tower), NOT work areas/free-area radii.

### (c) Three buildings a game worked through

**Anno 1800:**
- **(1) Grain Farm 1010262** (`agriculture_01`, FarmBuilding): CycleTime 60 → T_ms 60000; output 1010192 Amount 1 Storage 2; Base 100; NeededFertility 1010571; ModuleOwner Main limit 144, ModulesRequiredForFullProductivity absent 0, Implicit 0; AdditionalModule 269839 Harvester → Buffs 269979 `TractorBuff_Normal` (ProductivityUpgrade 200 Percental 1, AdditionalOutput Force1 Cycle3 Amount1), 269980 `TractorBuff_Fields` (ModuleLimitPercent 50); FertilizerModuleData 25240 → Buff 25713 `Fertilizer_Buff` (ProductivityUpgrade 100 Percental 1, AdditionalOutput Force1 Cycle3 Amount1); Industrializable default (Boosted 1), no Electrifiable; Maintenance 20 money/20 workforce etc. Examples: 144 fields no barn/silo: f_Module=144/144=1, B_eff=100, P=1, output 1.0 grain/min cycle 60 s. 216 fields + tractor (L=144+50%·144=216, f_Module=1, pct=200 → B_eff=100+200%·100=300 → P=3; extra 1/3): output `1*3*(1+1/3)=4.0/min`, cycle 20 s. 216 fields + tractor + silo (pct=300 → B_eff=400 → P=4; extras 2×1/3): output `1*4*(5/3)=6.6667/min`, cycle 15 s; with only 144 of 216 fields: f_Module=144/216=0.6667 → P=2.6667 → output 4.444/min. Needs fertility 1010571 on island (or item AddedFertility) else +0x208=0 → P=0.
- **(2) Oil Refinery 101331** (`heavy_10`, FarmBuilding): CycleTime 15 → T_ms 15000; output 1010566 oil Amount 1 Storage 200; no inputs; Base 100; ModuleOwner ModulesRequiredForFullProductivity 1, ModuleGUID 101332, Main limit unset (=0 unlimited per schema), Implicit 0, ModuleBuildRadius 12; no Electrifiable (E=0); WarehouseTransporterAsset 120025; Logistics Railway. L=0, R=1, I=0, Lsafe=0x7fffffff, f_Module=(min(C,∞)+0)/1=C; P=1.0*C. Examples: 1 pump f_Module=1 → P=1 → output 60/15·1·1=4.0 oil/min cycle 15 s; 2 pumps (Main limit 0 unlimited) f_Module=2 → P=2 → 8.0/min cycle 7.5 s (refuter: factor not capped at 1); 0 pumps P=0. Electricity does nothing (no Electrifiable).
- **(3) Timber Yard 1010266** (`agriculture_05`, FreeAreaBuilding): CycleTime 15 → T_ms 15000; output 120008 Wood Amount 1 Storage 8; no ModuleOwner; no Electrifiable; FreeAreaProductivity: InfluenceRadius 9 (R=min(9,30)=9), NeededAreaPercent 80, MaxWorkerAmount 3, AdditionalWorkerForForestation 9, WorkerPause 10000; defaults FreeAreaType Lumberjack, GrowingTime 480000, InitializeForestMinTreeAreaPercent 20, Cut/CleanWrong/Plant 1; region Moderate Trees[Lumberjack] Prio 0, PlantPercent 80. N = cells in circle R=9 (tile-centred x²+z²<=81 → N=253 counted today; corner-centred half-tile offset N=256); `S=Σ_free accepted w`, `w=1/(1+cover)`, `area%=S*100/N`; `P = (area%>=80) ? 1 : area%/80` (Min 0); F0 = 1·f_Module(1)·P; output/min = 60/15·1·P = 4P. Examples: all 253 tiles free alone: area%=100 → P=1 → 4.0 wood/min cycle 15 s; second same-type Lumberjack overlaps 120 of 253: shared cover=1 → w=1/2, S=253−120+60=193, area%=193*100/253=76.2846, P=0.95356, output 3.814 wood/min cycle 15.73 s (higher-Prio type e.g. Coconut Prio 1 takes tiles whole → S lower); 0 free tiles area%=0 → P=0.

**Anno 117:**
- **(1) Production Field Roman Wheat 2693** (Production Field): CycleTime 60 → L=60000; output 2069 Amount 1 Storage 3; no inputs; Base 100; Factory7 empty (NeededFertility 0); ModuleOwner Main limit 140, ModuleGUID 2732 (polygon field module; working quarters/4 counts tiles; 1 field tile = 4 quarters), FarmType PlantFarm; Buffable; AqueductConsumer Optional 5 water, ProductivityBuff 28480 (BuildingBuff ProductivityUpgrade Value 50 Percental 0 → +50 flat). base/100 = (100+50 if water buff else 100)/100; +0x1b0=0; +0x1b4 = min(quarters/4, 140)/140 (if <1 and 0.15 > factor → 0); free area 1; P_target = base*farmfield; P_cur=P_target*workforce(1)*fertility(1); output/min = 60/60·1·P_cur. Examples: 140 tiles no water: farmfield=1, P=1, output 1.0 wheat/min cycle 60 s; 70 tiles: farmfield=0.5 ≥0.15 → P=0.5 → output 0.5/min cycle 120 s; 14 tiles: 14/140=0.1 <0.15 → +0x1b4=0 → P=0; 140 tiles with aqueduct buff 28480: base=(100+50)/100=1.5 → P=1.5 → output 1.5/min cycle 40 s (insertion path of 28480 into Buffable 905 not traced here).
- **(2) Production Field Roman Grapes 2694**: CycleTime 90 → L=90000; output 2070 Amount 1 Storage 2; Factory7 `NeededFertility 2205`; ModuleOwner Main limit 100, ModuleGUID 2743, PlantFarm; Buffable; Aqueduct Optional 5 water buff 28480 too. target = base(1.0) * farmfield(min(quarters/4,100)/100) * freeArea(1); P_cur = P_target * WorkforceProductivityFactor * fertilityFactor +0x1e0 = island fertility level for 2205/100 (`0x1432ed900`) + item `FactoryUpgrade +0x18/100` if `+0x14==2205`, clamp ≥0; bypass flags +0x1ec/+0x1ed → fertility 1. Examples: 100 fields fert 100% workforce ok: P=1 → output 0.6667 grapes/min cycle 90 s; 100 fields island fert 50%: P=0.5 → 0.3333/min cycle 180 s; 50/100 fields fert 100%: farmfield 0.5 → P=0.5 → 0.3333/min cycle 180 s.
- **(3) Production Pasture Greco Roman Sheep 152256** (Production Field): no CycleTime → default 30 s → L=30000; output 2073 Wool Amount 1 Storage 6; no inputs; Factory7 empty; ModuleOwner Main limit 3, ModuleGUID 152260 (ModuleIrrigatedPasture Requirement BoostedByFarmland 3), AdditionalModule 152268 (silo), ModuleBuildRadius 8, **MaxProductivityBoostForBoostedModules 50**, FarmType AnimalFarm; Buffable; Aqueduct empty; silo BuildingBuff 77960 ProductivityUpgrade Value 100 Percental 0 (+100 flat) and AdditionalOutput Force1 Cycle3 Amount1 (consumer path into Buffable/OnProductionFinish NOT traced). L_limit=3 (base 3 + bonus 0); +0x1b0 = min(boosted,3)·(50/3)/100; +0x1b4 = min(working,3)/3; +0x1b8=1; P_target=(1.0++0x1b0)·+0x1b4; P_cur=P_target·workforce·fertility(1); output/min=60/30·1·P_cur=2·P_cur. Examples: 3 boosted modules no silo buff: +0x1b0=0.5, +0x1b4=1 → P_target=1.5 → P_cur=1.5 → output 3.0 wool/min cycle 20 s; 3 dry modules: +0x1b0=0 → P=1 → 2.0/min cycle 30 s; 1 of 3 boosted & working: +0x1b0=0.16667, +0x1b4=0.3333 → P_target=0.38889 → 0.7778/min cycle 77.14 s; 3 boosted + silo buff ProductivtyUpgrade 100 (if applied to Buffable): base=2.0 → P_target=(2.0+0.5)·1=2.5 → output 5.0/min (not counting AdditionalOutput 1/3 whose consumer is UNKNOWN).

**Refuter (a):** four exceptions/limits: (1) not always multiplier ≤1 — 1800 module factor `0x140d4b620` NOT clamped to 1 (C over R; shipped 101331/112690/859 R=1 Main limit 0 unlimited; 24844 R=8; 2 oil pumps 101331 → f_Module=2.0 → P=2.0, 8 oil/min not 4); 117 `0x1437197d0` divides by base Main limit but caps count at effective `L` (buff 43610 `CeresMoreFields` ModuleLimitPercent 50 → 1.5× base fields → farmfield factor 1.5). (2) special bypass returns 1.0 ignoring everything (1800 `0x140d4e790` `b[+0x21F]!=0 → 1.0`, table `[0x1462da320]+0x11bb`; 117 `0x14fef2070` `b[+0x1f0]!=0 → P_cur=1`; fertility bypass `+0x1ec/+0x1ed → fertility factor 1`). (3) fertility is gate not factor in 1800 (`+0x208` 0/1, `0x140d50280`; special classes skip; session byte +0x93 skip); 117 fertility IS factor `+0x1e0` but bypassable; MinFarmfieldProductivity default 0.15 turns field factor 0 only when t4<1 and 0.15>t4. (4) session/creative clamp: 1800 `0x140d523b0` when `q[0x1462d5b88]+0x93 != 0` raises `f[+0x1dc]` and `f[+0x1e4]` to `max(1, ·)` (`0x140d5247d`, `0x140d525c5`); 117 P_cur normal tick protected body UNKNOWN (`0x14ff29fd0`, protected part; 13,438 B NOT UNDERSTOOD); 117 BuildingBuff ProductivityUpgrade/AdditionalOutput path to Buffable/OnProductionFinish not traced; 117 OnProductionFinish `0x143720470` has no AdditionalOutput loop; 1800 island/area factor +0x1D4 source (`0x140d50550`), maintenance factor `0x1410632c0`, any workforce term remain UNKNOWN — user's "workers" term explicit only in 117 (`WorkforceProductivityFactor`, Maintenance(860)+0x68, computation not traced).

### Job 315 addendum — 117 card path proven InfoDescription; OrnamentDescription is shop-UI (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01; helper card retry read 2027-01-01 (deepseek's subagent, not read again by deepseek). The 117 building-card path is proven: `ToolOneHelper:GetInfoDescription` binding implementation `0x1444b3d60` (registered at `0x1444b2249` by `0x1444d5df0(q[r7], 0x1444b3d60, "GetInfoDescription"@0x1457c1ff8)` inside `0x1444b1db0`) resolves `this`, area id `w[arg1+0x28]`, calls `0x1433f8160(RefGuid)` at `0x1444b3dab`; `0x1433f8160` (104 B) gets asset record `q[0x14746f648].vt3(guid)`, if present `r2 = 0x1429dacf0(r1)`, `v2 = q[r2+0x30]` (`0x1433f8185`), else empty string `0x149072850()`; `0x1429dacf0` (314 B) looks up property block **2 = Standard** (`0x1429dad03 B8 02 00 00 00`, call `0x142a91a10`), `q[block+0x30]` = 8-byte InfoDescription LineId. Formula: `description(guid) = assetRecord==null ? "" : Standard = lookupPropertyBlock(asset, key=2); LineId = Standard==null ? 0 : q[Standard+0x30]; text = LineId==0 ? "" : localized(LineId)`. No branch/fallback referring to OrnamentDescription (block 349 `+0x20`) exists in this path; no other picker found in readable code or protected-part byte-pattern search (`pattern 488d5908488bf9b85d010000` 0 hits; `b85d010000` 31 hits all false/settings/enum/protected data; no property-349 block accessor). `OrnamentDescription` runtime use: shop UI `rdgs.CShopOrnamentData` property descriptor `0x1446b2b60` (field `+0xb8`, getter `0x140a750c0`, setter `0x1446b2d50`, sibling descriptors `OrnamentName` `+0x88` `0x1446b2a90`, `OrnamentLocation` `+0xa0` `0x1446b2c30`), Lua binding factory `0x141ec7df0` (registered from `0x141eba3f0` at `0x141eba685`, type `"ShopOrnamentData"`; getter `0x141eeb460` reads `+0xb8`, setter `0x141eeb5c0`), generated stub `data/script/types/generated/rdui/gameobjects/shopornamentdata.lua`; who fills `+0xb8` from data NOT FOUND (Lua setters only writers located, no fallback). Other leads: `OrnamentIconInfotip` `0x145645b18` only user `0x14274d310` (block `+0x18`, 0 shipped); `MenuTypeOrnamentInfoTip` `0x1456996a8` user `0x142b1d200` parses into settings struct `+0x2c` (template id 90971 at assets.xml:1470927, selects infotip template for ornament menu button); infotips export.bin has only `{ToolOneHelper:GetInfoDescription(RefGuid/RefOid)}` and `AreaNeedAttributes.OrnamentPrestige`, no OrnamentDescription string; all 2,544 Lua files extracted, only shopornamentdata.lua mentions it. Shipped 107 assets carry OrnamentDescription (100 OrnamentalBuilding, 6 Slot, 1 Aqueduct); 92 equal InfoDescription, 15 differ (e.g. 80820 line 259847 Info = line 259920 Orn `-6902341628013363145`; Hall of Fame Egyptian 182468/182469/184727/182486/182470/182471/182472/182485 distinct Info, all Orn `-6902341628013363145`). Both 8-byte LineIds. Verdict: 117 card always shows `Standard.InfoDescription`; OrnamentDescription is shop UI data only as far as readable code shows; picker/any card consumer of block 349 NOT FOUND/UNKNOWN.

### Job 315 main recheck — current Anno 117 source/data (2027-01-01)

main (Codex Astra, Extra High), 2027-01-01: current installed `both about` queries and the
two LineId lookups confirm asset 93614's differing values at `assets.xml` lines 278220
(Standard/InfoDescription `-6901402483503478410`) and 278375
(Ornament/OrnamentDescription `-6905519714961790004`). Current `117 short` and focused
raw code confirm reader `0x14274d310` stores OrnamentDescription at `+0x20`;
`0x14284b810` stores InfoDescription at `+0x30`; `0x1429dacf0` selects property key 2;
the `GetInfoDescription` registration at `0x1444b2249` maps to wrapper `0x1444b3d60`,
which calls `0x1433f8160` to read the Standard `+0x30` LineId and localize it. Re-find the
readers with the two tag strings, the key selector with `B8 02 00 00 00`, and the handler
with `GetInfoDescription`. `rust/files/src/facts/mod.rs::description_of` still selects
Standard.InfoDescription for Anno 117, so no source change is needed. The current
infotips template payload was not re-read; the complete shipped card binding is not
confirmed here. No tests/build were run.

### Job 324 addendum — refuter corrections (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01; helper refute read 2027-01-01 (deepseek's subagent, not read again by deepseek). Skeleton stands (T_ms, B_eff, E added, modules/free-area multiplied, extras per cycle), with these corrections:
1. **Cycle is tick-quantised:** at constant P a cycle takes `100 * ceil(T_ms / (100*|P|))` ms (not T_ms/P; e.g. T=1000 ms, P=0.55 → 19 ticks = 1900 ms, not 1818.18); P < 1e-6 never finishes even if >0 (`0x140d49b10..13` 1800, `0x143717e51..73` 117 threshold `0x14550d424`/`0x146323764` 9.99999997e-07); P recomputed every tick (1800 `0x140d523b0` at `0x140d49ad7`), integrated in 100 ms steps (tick cadence itself INFERRED, scheduler not re-read). Engine's logistic booking `0x140d533d0` uses **F0**, not P: inputs `60000/float(q[+0x1F8])*float(i[v2+4])*f[+0x1F0]` (`0x140d5347d`), outputs `...*float(i[+0x16C])*f[+0x1F0]` (`0x140d53591`) — excludes maintenance `+0x1E8`, optional multipliers, AdditionalOutput extras, ignores P=0 gates. Actual production at running P = `60000/T_ms*Amount*P`; booking = `60000/T_ms*Amount*F0`.
2. **F0 exact:** `f[+0x1F0] = max(0, (f[+0x1D4] + B_eff/100 + f[+0x1D0] + E + f[+0x1E0]) * f[+0x1DC] * f[+0x1E4])` (`0x140d5267b`); single max after both multiplications; `+0x1E4` can be −1 (`0x140d5257f` owner inactive bit0 clear), so sign can come from a factor. `+0x1D4` = `0x140d50550`: LogisticNode comp 778 (`0x140d50563 BA 0A 03 00 00`), `(comp+0x10).vt2()` slot +0x140 (`vt40`) with asset id `i[host+8]`, returns `f[record]` if `b[record+4]!=0` else 0 (added in points; semantic name UNKNOWN, not a multiplicative workforce factor). **P (`0x140d4e790`):** `b[+0x21F]!=0 → return 1.0` (`0x140d4e7a0..af`; table `[0x1462da320]+0x11bb+type` owner id low16 ≤168 else 0, meaning UNKNOWN); else 0 if idle `b[+0x130]==0 && arg2==0` or paused `b[+0x200]!=0 && arg2==0` or gate `b[+0x208]==0`; else `t2 = F0 * f[+0x1E8]` maintenance, optional Heated/incident `q[+0x228]`/`q[+0x230]` factors (`0x140d4e818..8b8`). So expected `P=(B/100+E+M)*modules*free_area` leaves out `+0x1D4`, `+0x1D0`, maintenance `+0x1E8`, `+0x21F` override, idle/pause/gate zeros, optional multipliers.
3. **CreativeMode** `b[CGameSetup+0x28+0x93]` (`0x140d52471`): lifts module factor `f[+0x1DC]=max(1.0, f)` (`0x140d5247f..9b`), free-area `f[+0x1E4]=max(1.0,f)` (`0x140d525c5`), and skips idle gate (`0x140d4e7cf`) and Heated multiplier (`0x140d4e818`).
4. **1800 module factor `0x140d4b620` exact:** missing host/owner/block 291 → 1.0; `L = 0x14108e6d0(comp291)` (Main limit + UpgradeList 846 `ModuleLimitPercent` `0x14202e390` +0x10, integer trunc), `I = i[block+0x88] ImplicitProductivityModules`, `R = i[block+0x50] ModulesRequiredForFullProductivity`, `C = 0x14108ec20(comp291,0,1) = i[comp291+0x58]` category-0 count; `L'=(L!=0?L:0x7fffffff)`; `D=(R!=0?R:L+I)`; if R==0 and L+I==0 return 1.0; return `(min(C,L')+I)/float(D)` (not `min(built,limit)/limit`; not capped 1; `MinFarmfieldProductivity` in 117 is zero below threshold not floor; 117 module factor uncapped).
5. **117 fertility is continuous multiplier on P_cur** (may exceed 1 with items), 1800 fertility is 0/1 gate (`+0x208`); **electricity** boost is item-modified `(base+flat)+pct*(base+flat)/100` and additive; **streets** have no direct F0/P term but reduce 1800 free-area tiles and block 117 quarters (free-area share) and affect delivery stops; **1800 workers** no workforce ratio in P/F0 (only fertility gate; `+0x1D4` area/economy term added, name UNKNOWN); 117 `P_cur` body protected.
6. **Overlap rule (b):** work areas (FreeAreaProductivity) may overlap in both games (`1/(1+cover)` in 1800; `1/n` per quarter in 117; higher `Prio` steals; no placement refusal). True no-overlap rules are 1800 `ItemContainer/SocketScopeRadiusOverlapCategory` (same-category Townhall/Guildhouse/HarborOffice/Postbox, strict `>` test, mask bit 7/text 13497) and 117 `BuildingRestriction` (Villa/GuestHouse/Tower via `CheckAgainstList`, strict `>` test, `"radius overlapping"`). 117 `ModuleBuildRadius` is module containment; `BlockedByBuildingRadiusOverlap` is only a MeshGraph problem name (not a rule).
