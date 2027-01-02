# Sound (Anno 1800 + Anno 117)

Object, sequence and feedback sounds, Wwise banks, mixing.

Inside a section, entries are in the order they were written; a later one can correct an earlier one.

## Contents

- [Open issues](#open-issues)
- [Object sounds of Anno 1800](#object-sounds-of-anno-1800)
- [Object sounds of Anno 117](#object-sounds-of-anno-117)
- [Object sounds, both games](#object-sounds-both-games)
- [Sounds of feedback actors (both games, 2026-12-21)](#sounds-of-feedback-actors-both-games-2026-12-21)
- [Sounds in step with the animation (both games, 2026-12-21)](#sounds-in-step-with-the-animation-both-games-2026-12-21)
- [Random picks of the sound engines (both games, 2026-12-23)](#random-picks-of-the-sound-engines-both-games-2026-12-23)
- [The sounds in Rust (both games, 2026-12-25)](#the-sounds-in-rust-both-games-2026-12-25)
- [Anno 117: audio language and the Wwise bank/media loader (job 129, 2026-12-27, installed exe + shipped files)](#anno-117-audio-language-and-the-wwise-bankmedia-loader-job-129-2026-12-27-installed-exe--shipped-files)
- [Anno 117: sequence sound elements (TrackElement type 3) in the installed exe (job 128, 2026-12-27)](#anno-117-sequence-sound-elements-trackelement-type-3-in-the-installed-exe-job-128-2026-12-27)
- [Anno 117: Wwise mixer — buses, volumes, RTPCs, distance and side (job 127, 2026-12-27, installed exe + shipped files)](#anno-117-wwise-mixer--buses-volumes-rtpcs-distance-and-side-job-127-2026-12-27-installed-exe--shipped-files)
- [Anno 1800: Wwise mixer — buses, volumes, RTPCs, distance and side (job 35, 2026-12-27, installed exe + shipped files)](#anno-1800-wwise-mixer--buses-volumes-rtpcs-distance-and-side-job-35-2026-12-27-installed-exe--shipped-files)
- [Sound panning left/right and echo sends, both games (job 54, 2026-12-27, installed exes + shipped files)](#sound-panning-leftright-and-echo-sends-both-games-job-54-2026-12-27-installed-exes--shipped-files)
- [Anno 1800: when ProjectileLaunch and ProjectileVolley are heard (job 45, 2026-12-27, installed exe + shipped assets)](#anno-1800-when-projectilelaunch-and-projectilevolley-are-heard-job-45-2026-12-27-installed-exe--shipped-assets)
- [Anno 1800: sequence sound elements (TrackElement type 3) — where the Wwise event is posted and what hides it (plan line 36, 2026-12-27, installed exe)](#anno-1800-sequence-sound-elements-trackelement-type-3--where-the-wwise-event-is-posted-and-what-hides-it-plan-line-36-2026-12-27-installed-exe)
- [Anno 1800: a sound's side from its place (job 57, 2026-12-27, installed exe)](#anno-1800-a-sounds-side-from-its-place-job-57-2026-12-27-installed-exe)
- [Sounds of the shows (both games, 2026-12-27)](#sounds-of-the-shows-both-games-2026-12-27)
- [Anno 117: bank-node positioning modes 0, 1, 2 and left/right of one- and two-channel sounds (job 60, 2026-12-27, installed exe)](#anno-117-bank-node-positioning-modes-0-1-2-and-leftright-of-one--and-two-channel-sounds-job-60-2026-12-27-installed-exe)
- [Anno 117: the volcano's eruption (job 68, 2026-12-27, installed exe and shipped files)](#anno-117-the-volcanos-eruption-job-68-2026-12-27-installed-exe-and-shipped-files)
- [The sounds of the shows (both games, 2026-12-27)](#the-sounds-of-the-shows-both-games-2026-12-27)
- [The voices of Anno 117 in the picked language, and sound files by name (2026-12-27)](#the-voices-of-anno-117-in-the-picked-language-and-sound-files-by-name-2026-12-27)
- [Anno 117: the language of speech (job 75, 2026-12-27, installed exe, raw code/short; addresses verified today)](#anno-117-the-language-of-speech-job-75-2026-12-27-installed-exe-raw-codeshort-addresses-verified-today)
- [Anno 117: from where the game hears a sound (job 86, 2026-12-28, installed exe raw code/short + shipped files)](#anno-117-from-where-the-game-hears-a-sound-job-86-2026-12-28-installed-exe-raw-codeshort--shipped-files)
- [Anno 1800: from where the game hears a sound (job 86, 2026-12-28, installed exe raw code/short + shipped files)](#anno-1800-from-where-the-game-hears-a-sound-job-86-2026-12-28-installed-exe-raw-codeshort--shipped-files)
- [The sounds of ten objects of each game, Python beside Rust (F18, 2026-12-28)](#the-sounds-of-ten-objects-of-each-game-python-beside-rust-f18-2026-12-28)
- [Anno 117: does the make-up gain of a bus reach the sound? (job 90, 2026-12-28, installed exe raw code/short + field scan)](#anno-117-does-the-make-up-gain-of-a-bus-reach-the-sound-job-90-2026-12-28-installed-exe-raw-codeshort--field-scan)
- [What the sound costs in memory (F16, 2026-12-28)](#what-the-sound-costs-in-memory-f16-2026-12-28)
- [How many sounds may play at once (Anno 1800, 2026-12-31)](#how-many-sounds-may-play-at-once-anno-1800-2026-12-31)
- [Many that are alike sound as one (Anno 1800, 2026-12-31)](#many-that-are-alike-sound-as-one-anno-1800-2026-12-31)
- [The echoes (Anno 1800, 2027-01-01)](#the-echoes-anno-1800-2027-01-01)
- [The noise of a place (Anno 1800, 2027-01-01)](#the-noise-of-a-place-anno-1800-2027-01-01)
- [The noise of a place, Anno 117: read, not built](#the-noise-of-a-place-anno-117-read-not-built-2027-01-01)
- [What people murmur at a place, and the speech of Anno 1800 (2026-12-31)](#what-people-murmur-at-a-place-and-the-speech-of-anno-1800-2026-12-31)

## Playback in the window

Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-01.
The user reported silence on both buildings and build clicks. In v0.0.20
the running viewer and its Windows output both reported full volume and
no mute. All 100 readings of the viewer's session meter in a four-second
check were nonzero. The user later confirmed hearing the viewer again.
The original loss of sound remains unexplained. No device setting changed.

Files (Codex desktop, Astra, Extra High), 2027-01-01, tested the Anno 1800
Weapons chain with power at 120 seconds. The ambient and cue peaks were
5151 and 10686 for the chain and 9519 and 8752 for the factory alone.
These are mixer samples. The new playback log records pause and mute
conditions, first signal submission and output failures. Turning Play
sounds off and on retries a failed output.

There is also a reproducible omission. The v0.0.20 window reported the
Oil Power Plant silent in Electricity and the Heavy Weapons Factory silent
in Advanced Weapons because each came after four other assets. This limit
cannot explain silence from a single building.

Files (Codex desktop, Astra, Extra High), 2027-01-01, removed the limit in
`cf0a37a0`. The installed bank test compared the plant alone, four preceding
assets and the combined set. The fifth asset now adds
`wwe_sfx_bld_electricity_01_lp`. Grouping nearby sounds is unchanged.
This check measures event membership. It does not measure speaker output.

## Open issues

The Rust program:

- OPEN, Anno 117: equal buildings close together are not heard as one; one number of the rule is not confirmed. Built for Anno 1800. See "Many that are
  alike sound as one".
- OPEN, Anno 117: what an event sets before it plays (actions of the type 0x1901) is not carried out, so a small and a large building sound like a medium one when they are placed or torn **[Job 217B, 2026-12-30: self-destroy events `51725/51727/51729/51731` and 4 water events default `sw_building_size=medium`; their own ActionSetSwitch (`0x1901`) sets small/medium/large/small_wood, but viewer drops non-Play actions (`tree.rs:315-318`), so small/large buildings sound medium; see "Job 217" 217B]**
  down; the order in the exe was not read. See "OPEN: what an event sets before it plays (Anno 117)" in "The sounds of the shows". **[Job 195, 2026-12-29: 0x1901 is Wwise ActionSetSwitch (154 actions in 1412296107.bnk match XML 154 ActionSetSwitchEntry); viewer still drops it (bank_172.rs:108-113 reads only kind/target/props; tree.rs:315-318 filters PLAYS only), so construction events still play the medium Default branch; event also carries ActionSetState 0x1204 also dropped; event-dispatcher execution order/lifetime remains UNKNOWN (protected >=0x1478ed000); see animation-and-feedback.md "Job 195".]**
- OPEN, both games: of an event only the actions that play something are followed (`tree.rs::action`); the others are named in the log. Of those Anno 1800 has 31 that jump in a sound (Seek), 3 of
  0x1204 and 1 of 0x1303, Anno 117 has 119 of 0x1E03 (counted 2026-12-12). **[WRONG counts as all-live-bank counts, 2026-12-30 (Job 237/237b): all live banks have 1800 Seek 0x1E03 74, 0x1204 107, 0x1303 2 (and 0x1901 2); 117 0x1E03 1,328 raw = 332 unique × 4 language copies, 0x1204 264, 0x1303 58; old numbers counted a subset; exact record tails/layouts and exe readers in sound.md Job 237.]** **[Job 257, confirmed 2026-12-31: bank 3951764496 en_us parsed 84,918 objects, 332 `0x1E03`; ×4 language copies = 1,328 raw, matches Job 237b; see Job 257.]**
- **BUILT for Anno 1800, 2026-12-31 ("How many sounds may play at once (Anno 1800, 2026-12-31)"); still OPEN for Anno 117, where which voice goes is not known.** Was: OPEN, both games: voice limits. In the game a container that starts a child at a fixed rate starts the next copy also while the last one still plays; ours keeps one copy when the child
  never ends (`timeline.rs`), because how the engines choose which voice to drop is not decoded. 33 such pairs in the banks of Anno 1800 (2026-12-23); not counted in Anno 117. **[Job 194, 2026-12-29: 1800 limits/priority/victim selection now decoded (`0x1449f97d0`, `0x144a00340/510`, `0x144a14cc0`, priority `0x1449ff220`/`0x1449fa8d0`); 117 limits/priority/call sites decoded below 0x1478ed000, victim selection `0x15617dcc0` above boundary UNKNOWN; STMG 512/120 confirmed, max dangerous virtual 1000 both; 33 pairs not reproduced: today 28 pairs/19 containers in 1800, 4/4 in 117 under viewer endless rule; see animation-and-feedback.md "Job 194".]**
- **BUILT for Anno 1800, 2027-01-01, where the echo is an equaliser ("The echoes (Anno 1800, 2027-01-01)"); OPEN there: the room and the delay, whose formulas are not read whole. OPEN, Anno 117: all of it.** Was: OPEN, both games: no echo sends; see "Sound panning left/right and echo sends, both games". Sound for more than two loudspeakers: **built for Anno 1800 on 2026-12-31 (57.6)**, NOT FOUND for Anno 117, which plays on two. **[Job 265, confirmed viewer 2026-12-31: viewer stereo-only end to end (clip Frame [i16;2], mixer [f64;2], output channels 2, side Sides [[f64;2];2]); both engines do have >2-speaker rules (1800 `0x144a33670` placed sharing / `0x144a37791` 2ch→5.1/7.1; 117 `0x145015da0` types 0/1/2 + placed sector split `0x14500f670`), speaker angles only protected/NOT FOUND in both games; see Job 265.]**
- NOT FOUND, Anno 117: the nine numbers of a third stage that lifts the high tones; see "Filters of a sound: the rule that is built" in "The sounds in Rust".
- INFERRED, Anno 117: that a bus is among the objects whose make-up gain is read; see "Anno 117: does the make-up gain of a bus reach the sound?".
- NOT CHECKED in any section: by ear, beside the running game.

Written about the Python program, answered since for the Rust one (the entries as they stood, from 2026-12-12 to 2026-12-23):

- **Built in Rust since 2026-12-26:** distance and side, curves (RTPC), states, switches, both filters, the volumes of the buses of both games, the voices in the picked language. Still open of
  the first two: the actions named in the list for the Rust program.
- OPEN (object sounds, not modelled): 3D attenuation and panning, RTPC / states / switches (a switch plays its default), LPF/HPF, the crossfade curve (linear), Seek actions (31), actions 0x1204 (3) and 0x1303 (1). InitialDelay on containers and the step-mode rules: DONE 2026-12-23. **[counts WRONG, 2026-12-30 (Job 237/237b): all-live-bank counts 1800 Seek 0x1E03 74, 0x1204 107, 0x1303 2; tails/layouts in sound.md Job 237.]** **[Job 257, confirmed 2026-12-31: en_us `3951764496.bnk` has 332 `0x1E03`, ×4 = 1,328 raw; old 119 remains WRONG; see Job 257.]**
- OPEN, from "Object sounds of Anno 117": the same playback limits as 1800 (no bus volumes, 3D attenuation/panning, RTPC/states/switches beyond a switch's default); 119 117 actions of type 0x1E03 are not played **[count WRONG as all-live-bank count, 2026-12-30 (Job 237/237b): 1,328 raw = 332 unique × 4 language copies; 0x1204 264, 0x1303 58; see sound.md Job 237]** **[Job 257, confirmed 2026-12-31: bank 3951764496 en_us parsed 84,918 objects, 332 `0x1E03`, ×4 = 1,328 raw, matches Job 237b; old 119 remains WRONG; see Job 257.]**; only the en_us language banks are loaded; 7 of 400 sampled 117 OBJ_Active media are not shipped and stay silent. The heaviest layered loop (warehouse, 375 voices) still stalls 4 times (8.6 s of audio) in its first 2 minutes while a long ambience variant decodes (~4 s for one media); the granary and forum loops render without stalls, and a replayed building hits the clip cache. Not verified in the live GUI after the last edit: the running app keeps the old modules until it is restarted. The bus volumes of 1800 are applied since 2026-12-15.
- **BUILT for Anno 1800, 2026-12-31, where such a child has a limit.** Was: OPEN (2026-12-23): a trigger-rate container whose child never ends holds one copy of it. The 1800 engine starts another copy at every interval (PROVEN, `0x144a4db60` has no test for it) until its voice limits act; those limits (Init bank STMG: 512 voices in 1800, 120 in 117) and which voice they drop are not decoded, and stacking without them would grow without end. 33 such pairs in the 1800 banks, 7 reached by events of the two banks followed (for example `wwe_sfx_bld_factory_col01_04_lp`). 117 has such pairs too (bronze, reed); not traced there. **[Job 194, 2026-12-29: limits read: 1800 AdvSettings u16 at node+0xba &0x3ff (reader 0x144a15270), 117 node+0xc2 &0x3ff (0x14507c110); 1800 victim selection decoded (`0x1449f97d0`: lowest priority <= new, tie oldest if bKillNewest=0 else newest with equal-priority rejection; return 80 virtual if bUseVirtualBehavior else 2 discarded; global cap 512); 117 victim selection behind protected 0x15617dcc0 UNKNOWN; pairs recount 28/19 in 1800, 4/4 in 117 under viewer endless rule (old 33 not reproduced); see animation-and-feedback.md "Job 194".]**
- OPEN (2026-12-23): the engine waits at least 512 samples between two children in delay mode (117, seen by a reviewer); the viewer uses its own small guard. When the start-up code gives the 1800 generator its clock seed is INFERRED (the caller is in obfuscated code).

## Object sounds of Anno 1800

- FIXED (feature: object sounds, Anno 1800, 2026-12-12): buildings had no sound in the viewer. A "Sound ▾" menu in the viewer toolbar now plays the asset's ActiveSounds while Play is on. It is OFF by default and has a viewer gain (0 to +48 dB, default +36). New: app/wwise_vorbis.py (Wwise Vorbis decoder, codebooks read from Anno1800.exe), app/wwise_bank.py (BKHD/DIDX/HIRC v0x87 reader, event -> voices), app/sound_output.py (timeline, mixer, winmm waveOut thread), app/sounds_1800.py (assets.xml + soundbanksinfo.json index, caches), app/viewer_sound.py (menu). Hooks: mesh_viewer (menu, set_sound_source, close on destroy), anno_asset_browser (attach after a package loads). Test: tests/test_object_sounds.py.
  - PROVEN chain (corrected same day: the first scan searched for the word "sound" and missed that CFG sequences do start sounds, as TrackElement Type 3 with an Audio GUID: 1800 5,342 in 510 CFGs, 117 2,977 in 338, the counts anno-editor reports; .fc / .ifo / .prp name none). assets.xml Values/SoundEmitter/ActiveSounds/Item/Sound -> Audio asset GUID -> WwiseStandard/WwiseID = Wwise event id (BaseAssetGUID inherits SoundEmitter); soundbanksinfo.json IncludedEvents -> bank; HIRC Event -> Play action (0x0403) -> Sound / RanSeqCntr / LayerCntr / SwitchCntr; media in the bank (DIDX, stream type 0) or loose data/sound/generatedsoundbanks/windows/<id>.wem (stream type 1/2). Engine side: ANNO1800-22-UNREAD-FORMATS-SOUND §8 (CAkIOHookBlockingImpl::Open 0x14401b400 builds %u.bnk / %u.wem; AK::SoundEngine::LoadBank 0x1449e9c00). Anno1800.exe holds the field names ActiveSounds (0x52b7188), SoundEmitter and WwiseID.
  - PROVEN decoder: the 598 packed Vorbis codebooks are a table of 599 ascending pointers at file offset 0x5E600F0 in Anno1800.exe (the last is the end), 71,991 bytes, each book bits//8+1 bytes; all build complete Huffman trees. Checked against the 27 PCM twins the game ships: lag 0, gain 0.966-1.017, length exact, SNR 8.6-23.5 dB (flat across block phase; ~0 dB above 16.5 kHz is the encoder lowpass). Every in-bank medium the 446 ActiveSounds events reach (7,001 Vorbis + 1 PCM; 3 more are loose prefetch .wem, 28 are Silence plugin): 1,622,374 packets, 23,895 s of audio, 0 unread tails, 0 early ends, 0 short (276 s wall on a process pool). Speed ~1 s per 10 s of stereo.
  - PROVEN playback: fountain (cdlc11 ornamental/fountain.cfg, asset 20866, event wwe_sfx_bld_culture_03_fountain 2232430187, bank 2949497804): the stream written to waveOut equals the clips summed at the bank's dB (2 voices, -33 / -45 dB; max difference 0 over 4.25 s; -65 dBFS at 0 dB gain). Pause writes 0 blocks, the thread exits on close. Grain farm (agriculture_01.cfg): RanSeq transition times are milliseconds (trigger rate 10 s hay, 25 s chickens).
  - Fixes found while building: HIRC Reader used native struct alignment (now "<"); RanSeq transitions were read as seconds; prefetch media (stream type 1) hold only the head in the bank, so the loose .wem is read; 28 "missing" media are the Silence plugin (0x00650002, fDuration), now timed silence.
  - INFERRED: ActiveSounds play while the building works. The viewer plays them whenever Play is on, for any sequence; no CFG sequence names a sound, so timing is not tied to the sequence.
- DONE (solved 2026-12-15, see "1800 levels; was OPEN"), was OPEN (object sounds, 1800 levels): bus volumes are not applied. init.bnk and 1394120207.bnk are v0x84 and 2687330899.bnk v0x86, which wwise_bank does not parse (media kept, HIRC skipped). Authored node levels are low (fountain -65 dBFS), hence the viewer gain.
  - Closed later: see the FIXED 2026-12-15 entry "object sounds, 1800 levels" in this file.
- FIXED (1800 Play action delays ignored, 2026-12-12): wwise_bank read a Play action's delay from property 0x3B (InitialDelay), which no action carries; 1800 actions carry DelayTime 0x0F as integer ms (wwiser AkPropID_128: 0x0F DelayTime, 0x10 TransitionTime, 0x11 Probability; 52 Play actions in the v0x87 banks, 200-10000 ms). Now read as delay_ms for v0x87 and 0x3A for v0xAC (AkPropID_168). Probability (0x11 / 0x3C) and TransitionTime fade-ins are still not applied.
- FIXED 2026-12-15 (object sounds, 1800 levels; was OPEN "bus volumes are not applied"): the 1800 Init bank is 1355168291.bnk (soundbanksinfo.json SoundbankVersion 135 lists it as "Init"; 1355168291 = FNV-1 of "init"), v0x87 with 216 Bus objects. The loose init.bnk (v0x84, 190 buses) is a stale Wwise 2018.1 build the manifest does not list, as are 1394120207.bnk (v0x84) and 2687330899.bnk (v0x86); they stay unread. wwise_bank now parses Bus objects (type 8: OverrideBusId parent, device shareset on a root bus, AkPropID_128 bundle; tail skipped) and keeps each node's OverrideBusId. A voice's level adds its nodes' MakeUpGain (0x06) and OutputBusVolume (0x18) and the output bus chain's Volume (0x00) + BusVolume (0x05) up to the master (names from wwiser wdefs AkPropID_128; additive dB is Wwise semantics, INFERRED, not traced in the exe). All 111,812 Sound objects in the v0x87 banks reach an Init bus (1,797 did not with init.bnk). Chains: 0 dB for 59,232, +33 for 21,063, +21 for 10,141, others -2..+43. Fountain voices -33/-45 dB -> 0/-12 dB (+19 +4 +10 on three buses). Viewer gain: 18 sampled building .cfg, 30 s each, now measure -41..-17 dBFS RMS and -18..+5.5 dBFS peak at 0 dB, so 1800 suggests -6 dB (was a fixed +36 standing in for the buses) and the menu gains -6 / -12 dB; +30 dB if the Init bank cannot be read (one note per package). 117 unchanged (its v172 head reader does not keep the bus).

## Object sounds of Anno 117

- FIXED (feature: object sounds, Anno 117, 2026-12-12, continuing the interrupted session): 117 buildings had no sound in the viewer, and the browser called a `sounds_1800.attach_viewer` that did not exist (every preview logged a traceback). The rule is now proven: a 117 CFG reaches its sounds through its asset's `SoundEmitter/OBJ_Active/Item/Sound` (1800's `ActiveSounds` analogue), not through sequence sounds; Anno117.exe has no `ActiveSounds` string and its SoundEmitter reader `sub_142841a70` reads `OBJ_Active` (string at 0x14565f050).
  - Data: 16,448 Audio assets with a WwiseID in `data/base/config/export/audio_generated.xml`; 926 assets carry sounds, 573 an OBJ_Active loop (Production, OrnamentalBuilding, Warehouse, monuments, animals, units); 6,751 CFGs link to an asset and 1,084 reach an OBJ_Active event; 335 distinct events, 5 play no voice.
  - New in app/sounds_117.py: assets.xml index (Object/Variations CFG links stored under both the `data/` and `shared/` spelling, SoundEmitter inherited through `BaseAssetGUID`) plus the audio_generated.xml index, cached as one pickle keyed by both entries; `cfg_rows`/`cfg_playback`; every event resolves through the 6 loaded v0xAC banks (`link_v172`, 146,173 HIRC objects, 11,738 media); media decode lazily on first use, with the opening of the tree decoded before playback (the warehouse loop is 375 voices in 8 layers / 62 containers, a 20 s pass starts 34 of them) and a 128-clip LRU; a resolved event is reused when the building is reopened.
  - sounds_1800 gained the missing `attach_viewer`; both games hand the viewer a `sound_common.SoundSet` through `sequence_sounds.package_loader` (the previewed CFG plus the package's rigged part CFGs), and anno_asset_browser dispatches by game id. `sequence_sounds.CuePlayer` starts a CFG's type-3 sound elements on the mixer as the viewer clock crosses them (CueClock existed but was unused); viewer_sound plays the SoundSet's ambient timelines and polls the cues every 50 ms. The output queue is 50 blocks (2.5 s), and a timeline now owns its random generator (`_SequenceTrack` used the shared bank Sequence's rng, so warming and playing picked different variants and always missed the media cache); the first pick of every layer is decoded before playback starts. The game's listening gain is applied until the user picks one (117 loops are mixed near -36 dBFS where 1800's are near -65: +6 dB vs +36 dB; at +12 dB the warehouse's transients clipped).
  - Tests: tests/test_sounds_117.py (15: index, inheritance, alias, lazy media, failure notes, attach, plus a real-game class that merges the 44 archives, checks 6 banks and 146,173 objects, decodes a warehouse medium with 0 unread tails and a door CFG's cue); tests/test_sequence_sounds.py (15: cue clock, cue player, package CFGs/loader); tests/test_viewer_sound.py (4: loader -> player, empty/failing sets, cue tick on a real Tk root with a fake device); 1800 attach and suggested-gain tests in tests/test_object_sounds.py. Full suite at the end: 1,282 OK.
- FIXED (117 single-mode Vorbis media decoded silent, 2026-12-12): all 1,050 media the 117 sequence clips reach decode with the 1800 codebooks (Anno117.exe holds the same 598 books, byte-identical, at file offset 0x6BADE70), 1,905 s of audio. Six mono files left ~93 % of every packet unread and came out at peak 0: harbor repair crane 990736396, 483409594, 430658276 (6 kHz), 832856934 (24 kHz), warehouse crane rope stress 549624909, 736928781 (24 kHz). All six have one Vorbis mode; the decoder took the mode field as ilog(0) = 0 bits, but every one of their 1,633 packets starts with a 0 bit there, so the floor flag read that bit and every floor came out unused. The mode field is now at least 1 bit: all six decode with 0 unread bits, peaks 1,672-5,522. No 1800 medium has a single mode (all 7,002 decoded with no unread bits before). Test: tests/test_sounds_117.py test_a_single_mode_medium_is_not_silent. Still open: media/996194579.wem (evt_env_spt_volcano_explosion) is not in the archives.

## Object sounds, both games

- FIXED (object sounds ignored Play action Probability and random pitch, both games, 2026-12-12): a Play action with Probability (AkPropID_128 0x11 / AkPropID_168 0x3C, percent) now fires on that share of plays (wwise_bank.Chance, rolled once per play; a skipped one ends at its start, so a looped cue does not re-roll every block). Pitch (0x02 / 0x01, cents) and its per-play randomizer are summed down the node chain like volume and applied by resampling the clip (sound_output.pitched, cached in 25-cent steps; 5 s of stereo takes 69 ms). Reach on 117 sequence events: 1,289 of 2,052 voices pitched, 4 actions with a probability. Clips longer than 5 s play unshifted, so a long clip cannot stall the audio thread. Tests: tests/test_object_sounds.py ProbabilityAndPitchTest (5). Still not applied: TransitionTime fade-ins, 3D attenuation and panning, LPF/HPF, bus levels.
- FIXED 2026-12-12 (user: "sounds make laggy app"): object sound decoding and mixing held the GIL. Pure-Python Vorbis decoded lazily on the audio thread (117 warehouse loop: one 50 ms block took 5.7 s and the stream starved), and the mixer summed samples in a Python loop. Media now decode in child processes (app/sound_decode_worker.py, 2 workers; in-process fallback when none starts). A lazily needed voice that is not decoded yet plays silent once and is decoded in the background (sound_common.DECODE_POOL); `warm` still waits. The mixer's per-sample add and clamp run through map(). Measured on the warehouse loop: 20 s of audio renders in 1.19 s (was 10.5 s), slowest block 49 ms (was 5,714 ms).
- FIXED 2026-12-12 (sound/effect sync, both games): sequence sound cues and particle clip windows ran on raw playback seconds while the animation runs at elapsed x <Speed> (rdm_skin.sequence_pose; anno-editor playback.rs `time += dt * speed`). sequence_sounds.Cue.clock and particle_playback.effect_time now scale by the sequence Speed. Affected: 117 824 of 2,977 sounds (Speed 0.7 x182 seqs, 0.3 x123); 1800 197 sounds + 77 particle clips (Speed 3.0 x29). Tests: SequenceSpeedTest, test_clip_windows_run_at_the_sequence_speed.

## Sounds of feedback actors (both games, 2026-12-21)

- FIXED (user: "sounds like someone shooting or poping a baloons ... everysingle asset"): the viewer started `wwe_sfx_fbd_ani_hammer_os` (Audio 239298) on nearly every 1800 building. `sequence_sounds` gave every CFG but the top one its default sequence (`particle_playback.effect_sequence`: Work first). For a feedback actor that is wrong: its .fc steps name the sequences it plays. In 118 of the 124 unit CFGs holding the hammer sound the default is 3000, a hammering loop of 1.5-1.8 s.
- NOW: `actor_sounds.package_actors` / `actor_cues` place each sound inside the step that plays its sequence, on the same clock as the step's clip window (sequence Speed applied, one sound per pass). A looped sound stops at the end of its step (`Cue.end`). A person's body, hat and tool are one actor. Actors without a skeleton (`GlbModel.rigid_actors`) are included. Cues of several scene assets get separate numbers (they all counted from 0, so one asset's loop could block another's).
- MEASURED (hits per minute, old -> new): food_service_02 117 hammer -> 0; coastal_01 78 -> 0; mining_01 189 hammer -> 56 (hammer and shovel); agriculture_02 78 hammer -> 7 shovel; workshop_01 196 hammer -> 134 (broom, hammer, wrench). 15 buildings of 1800 and 8 of 117 compared; 117 forest_resin and residence_tier01_estate01_skin_02 changed, the other six had no sound cues before or after.
- PROVEN (2026-12-25, both games): an actor that is hidden, or at home for the night, is silent; the addresses are in `docs/shared/engine/feedback-actors-timing.md` §17. Its loops start again when it comes back.
- TESTS: `tests/test_actor_sounds.py` (7).
- DONE (2026-12-23, `AssetBrowser._actor_effects` plans an actor's effects under each sequence its script plays; the missing distance falloff is part of the open entry on object sounds), was OPEN, from "Sounds of feedback actors (both games, 2026-12-21)": particle entries of actor CFGs still take the default sequence (`particle_playback.plan_runs`); to check with the feedback port. No distance falloff, as before.

## Sounds in step with the animation (both games, 2026-12-21)

- FIXED (user: "all souns are dysinchronized from animations"): a triggered sound was heard up to 2.5 s late. `viewer_sound` started a cue when the picture reached it, but `sound_output` keeps `QUEUED_BLOCKS` = 50 blocks (2.5 s) rendered ahead and the cue joined the end of that queue.
- NOW: the audio thread asks before each block which stretch of the animation is on screen while that block is heard (`sequence_sounds.CuePlayer.place`; device position from `waveOutGetPosition`) and starts each cue at its own sample (`Mixer.start_live(at=)`). A scrub, speed change or stall throws the queue away (`WinmmOutput.flush`). Cues and ambience have separate streams, so a scrub does not cut the ambience. `CueSchedule` replaces `CueClock`; the viewer's `playback_clock` publishes the clock.
- FIXED: a feedback step wrapped its clip at the clip's length while its sound repeats at the sequence's length, and played only the sequence's first clip. The step window now plays the whole sequence (`timing` inside the window, `rdm_skin.sequence_pose`). Unit/feedback CFG sequences with sounds, model clips whose pass differs from the sequence length: 1800 103 of 1,826, 117 747 of 2,315.
- FIXED: a sound stopped at the end of its step although the animation runs on through waits (`actor_sounds._sequence_runs`); a sequence with Looped 0 sounded once per length instead of once.
- PROVEN (1800): sequence node clock `0x141dbb960`: time += (now - last) * Speed, wrapped at the sequence length +0x1c when Looped, else held at length - 0.001; `0x141dbc1d0` dispatches clip and sound elements from that same clock. Sound times are only in the CFG (0 of 1,510 1800 and 0 of 2,816 117 unit sound GUIDs occur in the .ifo).
- NOT FOUND (1800): the function that posts the Wwise event of a type 3 element (`0x141dbc3a0` only marks it started); an object's sounds as a whole are switched on by `0x141c59700`. PROVEN (117, analysed): sequence step `0x142475ac0`, dispatcher `0x14a8c2fb0`; a one-shot `0x14a8cb980` needs a sound source of its node (`0x14a8cf410`) and is dropped when more than 100 ms late; loops start in `0x14a8cc5f0`, stop in `0x14a8cdcc0`.
- MEASURED: real sound device, muted, 14 s with a jump: heard minus seen 0-18 ms with the queue 2.5 s deep. workshop_01, mining_01, heavy_01, agriculture_02 (1800) and forest_resin (117): 243 of 243 checked part cues on the sound's own clip frame, the rest (47) are tools held by an animated body. Not listened to. Bluetooth or driver delay behind the device position is not visible to the app.
- TESTS: `test_sequence_sounds` (heard-with-the-picture simulation), `test_viewer_sound`, `test_actor_sounds`, `test_feedback_actors`; suite 1,798 OK.

## Random picks of the sound engines (both games, 2026-12-23)

User: "Fix the sounds". The viewer started every event from a fixed seed of its own (`sound_common.event_rng`) and drew with Python's generator. Both are gone; each game's rule was decoded in its own exe. Shared rules: `app/sound_random.py`; numbers and addresses per game: `app/sound_random_1800.py`, `app/sound_random_117.py`, read from the installed exe with the instruction checked. Unreadable: the event is reported NOT FOUND and not played. 117 addresses are of the analysed exe.

| Rule (PROVEN) | Anno 1800 | Anno 117 |
|---|---|---|
| Generator: state = state * factor + 1, number = state >> 33, seeded from the clock | state `0x1462b82a0`, `0x1597f4fb0` | state `0x1472da5e0`, `0x144fbb690` |
| Random pick, shuffle, avoid list, weights (only when one differs from 50000) | `0x144a4cb90`, `0x144a4da40` | `0x145005f70`, `0x155d1ff90` |
| One child per start; memory for the game or for each object | `0x144a4c240` | `0x145004b70`, `0x145006d00` |
| Continuous: passes, loop count with its range | `0x144a4cec0`, `0x144a4c4b0` | `0x1450046a0`, `0x1450038d0`, `0x1450058e0` |
| Transition time and trigger rate minimum | `0x144a4d820`, `0x144a4db60` | `0x14500bcd0`, `0x145003f40` |
| Volume, make-up gain and pitch: one draw for each node of the parent chain | `0x144a13dc0` | `0x1450762b0` |
| Start delay with its range, on every node (containers and layers too) | `0x144a148f0` | `0x145076d90` |
| Delay range of a Play action, whole ms | `0x144a5f780` | `0x155efe500` |

- The games differ in two places, both kept apart: a continuous container ends at a child it cannot find in 1800 and goes on in 117; a kept sequence that turns back goes on at its second child in 1800 (`0x144a4c610`) and at its first in 117 (end of `0x1450046a0`).
- FIXED beside it (117): property 5, the make-up gain, and 13, the output bus volume, were not read (`0x145031c40` adds them, `0x145028cc0` and `0x145066d60` use them). 59,671 of 85,110 sounds had the wrong level, 55,408 of them 9 dB too quiet.
- FIXED beside it (both): a sound whose media was not decoded in time was left out, which could silence a workshop for 100 s. It is now asked for 3 s ahead and starts late if it must; only a sound that goes with the picture is left out when late. The next play of a repeating cue is picked in order, for its own object, and decoded before what is merely fetched ahead.
- FIXED beside it: loop ranges are signed; ranges of whole-number properties are read as whole numbers; a faded child stays in its container's choices, as the engine counts it.
- REVIEW: three independent reviewers. The 1800 rules equal a separate simulation of the disassembly on 40,000 random containers except the turn-back case, since fixed; the 117 functions were compared one by one; 5,000 random trees give the same sounds in 50 ms steps as in one pull.
- MEASURED: every prepared event of both games plays 30 s without an error (2,920 of 1800; all 16,448 sound assets of 117). In real time, at the listening gain: warehouse_01, granary_tier01 and forum_01 (117) peak at 29,403, 23,509 and 15,827 of 32,767, so +6 dB stays; factory_01 (1800) 14,206; workshop_01 (1800) reached the top of the scale in 5 of 290 blocks. Not listened to.
- TESTS: `tests/test_sound_random.py` (33); suite 2,415 OK; `audit_games_apart`: 0 of 80 objects changed in either game (it does not cover sounds).

## The sounds in Rust (both games, 2026-12-25)

- DONE: `rust/sound` (`anno_sound`) reads the banks, sound files and lists of both games and plays them; `rust/app/src/desk/sounds.rs` is the menu "Sound", `listen.rs` the page of one .wem file, `rust/app/src/heard.rs` what the picture tells the sounds (its second, its pace, who is at home, the share of the building that is there). `rules_1800.rs` and `rules_117.rs` stand for themselves; what they need from an exe is read there at the addresses of the installed builds, with the instruction checked (`code.rs`).
- COMPARED with Python, no difference unless named: playback trees 280 (1800) and 32,896 (117); samples of 29 and 30 files; lists of 5,284 and 6,749 objects; all 23,696 and 16,448 sound assets; which lists and values go with a sequence, 1,282 and 2,148 sequences; whole sets (what goes on, cues, names, "Play once") 658 and 502, for the object's own .cfg only. DIFFERENCE: one resident of 117 is named with `//` in the assets; Rust knows the file by its real name.
- NOTE (117): the exe names a sequence event by its place in the list `SequenceEvent` of datasets.xml, the data files by its id there. `people::events` gives them by place, `Assets::events` by id.
- NOTE: `assets::Entry` has no template name with a space ("Production Field", 114 assets of 117); `index::template` reads it itself.
- SEEN in the window, one building each (Tabulus, Steelworks): on, volume, pause, "Play once", quiet while the images are shown; the level of the sound card was measured. The page of a sound file: play, another place, its end, again. The line shows what is heard; in Python it runs 2.5 s ahead.
- NOT CHECKED: the sound beside the picture by ear or by measure, sounds of moving parts and people against Python, a Show that takes the building away, people at home at night, a scene, a sound card that is taken out. The limits under "Open issues" are the same in Rust.

### Values that nobody has set (both games, 2026-12-26)

- PROVEN (1800): `0x144a1e170` gives the value of a game parameter, 0 without an entry (`0x144a1e1b9`); the entry gets its
  default from the part STMG of the bus bank (`0x144a0dba6` to `0x144a21620`, +0x10). `0x1449c8db7` to `0x1449c8dfd` looks the
  curve up with it, so a curve counts also when nothing set its parameter.
- PROVEN (117): loader `0x145004590`, setter `0x144fdf330` to `0x1450562e0` (node+0x70), getter `0x1562f2d60`, used at
  `0x144fdd91b` to `0x144fdd97c`.
- FAULT: the viewer left out a curve whose parameter it had no value for. Layers for one, two and many like buildings sounded
  together, and rain or a crowd that is not there was heard. Now `Bank::defaults` reads STMG (278 values in 1800, 74 in 117).
- `gp_cluster_count` (1800) is the number of buildings that share a sound (`0x140c50d91` to `0x140c50dce`): 1 here.
- Scalings of the curves for volume, pitch and time in the shipped banks: only 0 and 2; 3 and 4 are not built.
- FAULT, found by a test and mended before it was installed: the pattern of `gp_cluster_count` in `rules_1800.rs` lacked one byte (`90` after the call).
  Then no rule of the sounds of Anno 1800 was read, and what works was silent. The test `the_sounds_that_are_silent` now ends when a rule is NOT FOUND.
- BUILT on 2026-12-26, see "By region, time of day, switches and states" in this section: the daylight and the hour of the picture.
  **E31 answered 2026-12-26 (installed exes, PROVEN):**
  - **Anno 1800 sender** `0x1409b1b00` (rcx = per-listener cache): at every step it takes from the clock of the day
    (`[0x1462D6E38] - 8`) three values and hands them on when they changed:
    +0x40 (float, `0x1409b1b9b`) to the parameter at +0xC20 of the global sound settings, +0x44 (float, `0x1409b1bdb`)
    to the one at +0xC1C, and the period +0x32 (`0x1409b1c12`) as the state [+0xC0C + 4 · period] of the group +0xC08.
    **Tag at each offset (resolved):** **[Job 185, confirmed 2026-12-29: offsets/tags `+0xC20/+0xC1C/+0xC08/+0xC0C`, manager global, tick values, shipped 2.4/7.2/19.8/22.8 and 1e-6 thresholds confirmed; see "Job 185".]** `0x1420bb9a2` stores `DaytimeProgressRTPC` at settings+0xC1C, `0x1420bb9b8`
    stores `DaylightPercentageRTPC` at +0xC20; `0x1420bb859` stores `DaytimePeriod_StateGroup` at +0xC08 and
    `0x1420bb8b0..` fills the four state ids +0xC0C.. from `DaytimePeriodMapping`. Thus +0x40 = daylight percentage
    (DaylightPercentageRTPC), +0x44 = day progress (DaytimeProgressRTPC) **[Job 185, WRONG wording, 2026-12-29: it is progress inside the current period, resetting at each period boundary; see "Job 185".]**, +0x32 = period 0..3. Floats are sent when
    |value - cached| >= 1e-6 (`0x1409b1bbe`, `0x1409b1bef`), the period when the word differs (`0x1409b1c1c`); cached at
    cache+0x38, +0x34, +0x30.
  - **1800 clock of the day** = `DaytimeManager` (ctor `0x14099a2f0`, vtable `0x1450f43f8`, name `0x1450f6f70`,
    global `0x1462D6E38` = manager+8): mode word +0x30, period word +0x32 (initial 0xffff), hour +0x38 (13.0 default),
    hours per tick +0x3c (0.1; init `0x14f466170` sets `24/(DayCycleDuration/100)`), daylight +0x40, progress +0x44. [confirmed 2026-12-28 (job 94): 0.1 is only the ctor default (`0x14099a36f`), overwritten by init to `24/14,400 = 0.0016666667 h` per 100 ms fixed tick for shipped DayCycleDuration 1,440,000; 100 = 100 ms; see docs/anno1800/engine/rendering/ANNO1800-LIGHTING-MAP.md "The step of the day".]
    Tick `0x14099ae10` (slot 11) advances H by +0x3c in mode 1 and calls `0x14099bb80` -> `0x14f466d40(manager,
    &period +0x32, &progress +0x44, &daylight +0x40, H)` **[Job 185, WRONG calling convention, 2026-12-29: no manager argument; signature `f32 H (xmm0), u16* period (rdx), f32* progress (r8), f32* daylight (r9)` (`0x14f4648a0/8a4/8ad/8b1`); see "Job 185".]** (virtualized; the whole formula is proven in
    `docs/anno1800/engine/rendering/ANNO1800-WATER-ENGINE-MAP.md` §10.1.4): period/progress/daylight from H and the
    `DayNightFeature` NightTimespans s0..s3; defaults period 1, progress 0.5, daylight 1.0; Sunrise `H<s1`:
    progress=(H-s0)/(s1-s0), daylight=progress; Day `H<s2`: progress=(H-s1)/(s2-s1), daylight=1; Sunset `H<s3`:
    progress=(H-s2)/(s3-s2), daylight=1-progress; Night: progress=(H-s3)/(s0+24-s3), daylight=0. Shipped asset 142671:
    BeginSunset 19.8, EndSunset 22.8, and from the defaults of `properties.xml` (DefaultValues/DayNightFeature)
    BeginSunrise 2.4, EndSunrise 7.2 -> Night until 2.4, Sunrise to 7.2, Day to 19.8, Sunset to 22.8. Which banks use the parameters: the bus bank 1355168291 names all of them (not counted again here).
  - **Anno 117, its own values.** **[Job 184, confirmed 2026-12-29: offsets/tags `+0x974/+0x978..+0x984/+0x988/+0x98C` confirmed; see "Job 184".]** Sound settings asset (`0x970BFC`): offsets +0x974 = `DaytimePeriod_StateGroup`
    (`0x14281191f`), +0x978..+0x984 = four `DaytimePeriodMapping` state ids (`0x142811988..0x142811a25`), +0x988 =
    `DaytimeProgressRTPC` (`0x142811b02..0x142811b14`), +0x98C = `DaylightPercentageRTPC` (`0x142811b2e..0x142811b40`).
    `CDaytimeManager` (global `[0x14746ECB8]-8`): +0x40 word current daytime setting, +0x42 word period, +0x44 hour,
    +0x48 rate, +0x4C daylight percentage, +0x50 progress, +0x54..+0x68 six game→render map floats (`0x14348bd6a`:
    `lea r9,[rdi+4C], lea r8,[rdi+50], lea rdx,[rdi+42]` passed to `0x14348c290`; debug `0x14348aea0` prints
    `[+0x44]` as "Current Daytime", `[+0x4C]·100` as "DaylightPercentage", word `+0x42` as "DaytimePeriod" and
    `[+0x40]` as "Current Daytime Setting"). Formula `0x14348c290` (proven in
    `docs/anno117/engine/rendering/ANNO117-06-ATMOSPHERE.md` §7): same four arms from H and the runtime record's
    NightTimespans +0x50..+0x5c; defaults period 1, progress 0.5, daylight 1.0; shipped asset 142671 has
    BeginSunset 19.8, EndSunset 22.8; BeginSunrise 2.4 and EndSunrise 7.2 come from the defaults of `properties.xml`
    (DefaultValues/DayNightFeature/NightTimespans), as for every value that an asset does not say. So: Night until 2.4,
    Sunrise to 7.2, Day to 19.8, Sunset to 22.8 (corrected 2026-12-26; an earlier version said "no Sunrise"). **[Job 184, confirmed 2026-12-29; see "Job 184".]**
    **117 sender** inside `0x1434b8d40` **[Job 184, confirmed 2026-12-29: reads manager `+0x4C/+0x50/+0x42` -> settings `+0x98C/+0x988/+0x974` and cache `+0x48/+0x44/+0x40`; SessionSoundConfig 9899004 lines 73964/73979/73980 values 205110/205105/205111; see "Job 184".]** (vtable table `0x145737fc8`, rcx = per-listener cache r14; r15 = sound settings
    via asset `0x970BFC` -> `[0x14746F648]` + `0x142a13c10`; r13 = DaytimeManager from `[0x14746ECB8]-8`): **[Job 195, confirmed 2026-12-29: 0x142a13c10 resolves SessionSoundConfig asset 9899004 record (+0x958 MultiActionBuildingCountRTPC 32807, +0x95c MultiActionBlueprintCountRTPC 32808, +0x550 EnvironmentTypeMapping table); old short note calling it DaytimeManager is WRONG wording; see "Job 195".]**
    `0x1434b9081..0x1434b90c1` daylight `[mgr+0x4C]` -> RTPC `[settings+0x98C]` via `0x142ff7280` -> `0x14e1f1380`
    (asset handle -> Wwise id `[rax+0x10]` -> `ChangeRTPCGlobal 0x1445a5090`); `0x1434b90c9..0x1434b90f3` progress
    `[mgr+0x50]` -> `[settings+0x988]`; `0x1434b90f9..0x1434b911d` period word `[mgr+0x42]` -> state
    `[settings+0x978+4*period]` of group `[settings+0x974]` via `0x142ff8200`. Thresholds: |delta| >= 1e-6 for floats,
    word difference for period; cached at listener+0x48, +0x44, +0x40. Which Wwise objects of 117 bind the parameters
    was not counted.
  the camera's height and distance keep 0, as if heard from near by; the curves of the mixing buses are not read.
### Transition curve: seconds added, not a factor (job 4c, 2026-12-26)

- **1800 (PROVEN, `0x144a4d820`, transition time of a container):** reads `transition` fields of the container (`rcx+0x110` base ms, `0x114/0x118` random range: `xmm6 = [0x114]; xmm0 = [0x118]-xmm6; if !=0 random(0..1)*xmm0 + xmm6; xmm6 += [0x110]`). Then, when the property `0x0F` exists (`0x144a4d8d4`), it takes the property value `0x1449fc420(rcx+0x18, 0x0F)` into `xmm7` and, if the node's flag bit `0x00008000` is set (`bt rax,0Fh` at `0x144a4d918`), adds the curve result `0x1449c8e40([0x1462B82E0], node, 0x0F, ...)` (`addss xmm7, xmm0` at `0x144a4d936`); then **multiplies by 1000** (`mulss xmm7, [0x14550df10]` = 1000.0 at `0x144a4d93a`) and **adds it to the container's transition time in ms** (`addss xmm6, xmm7` at `0x144a4d942`). So the curve (property `0x0F`, the bars' `Drives::Transition`) supplies **seconds that are converted to ms and added to the container's own transition/rate time**; it neither replaces the base nor scales it. This matches `rust/sound/src/tree.rs:235` (`more = 1000 * sum(Transition curves); transition += more`). The 1800 bank reader maps curve property `15` (=0x0F) to `Drives::Transition` (`bank_135.rs`).
- **117 (PROVEN 2026-12-26, installed exe, `0x14500bcd0`):** the same: base `[rsi+110h]`, range `[rsi+114h]`, then property `0x37` (`0x14500bd5d`, `0x14500bdda`) and its curve (`0x14500be33`), together times 1000 (`0x14500be3c`), added (`0x14500be44`). Our code does it so. `0x1450070e0` of older notes is another function in this build.

### State volume: added in decibels to the node that carries the state change (job 4a, 2026-12-26)

- **1800 (PROVEN).** Each node of a bank has a state manager sub-object at `node+0x18` (vtable `0x144f7f178`); the base node reader `0x144a02110` calls its slot `+0x68` = `0x144a12e20`, which calls the StateChunk reader `0x144a11fb0` (the two lists of `bank_135.rs::skip_states`: first `var` count with `var`+2 bytes entries, second `var` count with a group id, one byte, a `var` state count and pairs of `u32`; `0x144a11fb0` stores them through `0x144a11540`). The live value of a state group is applied by `0x144a11c10`: for each state group it looks up the bundle object of the group's current state, reads the bundle's property list (`u16` count at `[bundle]`, `u16` property ids after it, `f32` values after them) and copies each **float value** into the group's active-property table at `[group+0x20]` (`0x144a11cf0..0x144a11e55`).
  The node's effective parameters are accumulated by `0x1449ff490` (called from `0x144a13dc0` at `0x144a14119`): it writes into one output array with a presence bitmask at `+0x80`, adds this node's own Prop values from the Props blob at `[node+0xA8]` (`addss xmm0,[slot]`), adds RTPC curve results, and, if `[node+0x20]` is set, walks the active-property tables of all state groups (`0x1449ff640..0x1449ff70c`). For every state property it maps the property id to the same output slot via the table at `0x144f79ed0` / `0x144f79ac0` and does **`addss` of the state float onto the slot** (`0x1449ff6d1..0x1449ff6e3`). So a state's volume is a **dB offset added to the same Volume slot as the node's own Volume, MakeUpGain/OutputBusVolume and RTPC curves** — not a multiplier and not a replacement. The code walks only the node's own state-group list; it does not write into a parent or bus. The final voice level sums the nodes of the parent chain (`tree.rs::above/voice`) and then the bus chain (`tree.rs::buses`): a state on a parent or bus therefore reaches the sound only when that parent/bus has its own state change (then its own volume adds in dB), not by propagation from the child.
- **117, FOUND (PROVEN, installed exe, 2026-12-26; way in: `0x1450360f0`, pseudo code sent by the user):** how a node takes the values of its states.
  - `0x145007e30` (property list of the node at `+0x28`, property number): from 0 it goes through all state groups of the node (its slot `+0x90`, first at `+8`, next at
    `+0x18`), looks the property up in the values of each (`+0x38`, `0x145008fc0`, 16 bytes each, number first, value at `+4`) and ADDS it (`addss` `0x145007e91`).
  - `0x1450c3250` is the same, but from 1 and MULTIPLIES (`mulss` `0x1450c32b1`). Its only caller `0x1450c37e0` asks it for property 0x23.
  - The caller then adds the curve of the same property (`0x144feba10`): seen for 0x37 (`0x14500bcd0`), 0x2D (`0x1450360f0`), 0x21 and 0x22 (`0x14507a9a0`).
  - `0x15632ebc0` puts a new value in when a state changes and hands old and new to the node (its slot `+0x50`, `0x15632ec9e`). The upper 16 bits of the property
    say how: 3 begins at 1 (a factor), all others at 0 (a sum) (`0x15632ebf2` to `0x15632ec02`).
  - `0x1450360f0` itself is about the place of a sound: 0x2D above 0 sets bit 0x40 of its flags (`0x145036248`), 0x2C (else 100), 0x4B (else 0) and 0x38 (else 1,
    times its curve, `0x1450363e2`). It goes up to the parent until a node has one of these of its own (`0x145036127`).
  - `0x14507a9a0` is about MIDI notes and of no use to us: channels (0x47), key (0x21, 0 to 127, range 0x43 and 0x44) and its strength (0x22, 1 to 127, range
    0x45 and 0x46); outside of them it gives 0x52, else 1. It adds states and curves in the way above.
  - **The loudness, PROVEN as a sum as far as the running sound** (it is not asked for by `0x145007e30`, it is sent when it changes):
    - A state change: `0x15632ebc0` gives old and new to the node (table `0x1453ad928`, slot `+0x50` = `0x14505e310`). That one sends to every listener that has
      the bit of this property: new, old and NEW MINUS OLD (`subss` `0x14505e3fb`, stored `0x14505e42b`, sent `0x14505e431`, slot `+0x18` of the listener).
    - A change of the value of the node itself makes the same three numbers for the properties 0 to 5 (`0x145039540`: `subss` `0x1450395c6`, slot `+0xB8` =
      `0x145037630`). So a state counts from 0 beside the own volume, both in the same measure: decibels, added. That is what our code does.
    - Not opened: the listener itself (what it does with the three numbers).
  - Defaults of all properties: one table of floats at `0x146baa4e0`, 4 bytes each by number (`0x1450394b9`); 0x1D is at `0x146baa554`, 0x21 at `0x146baa564`.
  - `0x144feea20` (properties 0x1D, 0x1E) and `0x144fee910` (0x1F), pseudo code sent by the user: here a curve takes the PLACE of the own value, and no state
    is asked. By their place in the list probably the loudness window of a bus (threshold, ratio, release): INFERRED; our viewer does not have it.
- **117 StateChunk path in the installed exe (PROVEN, 2026-12-26, confirms the job 14 proof above).** The node vtable method `0x14505e4a0` calls `0x14505aec0`, which reads the StateChunk from the bank: first the changed-property list (var count, each varint property number + 2 bytes), then the state-group count; for each group it creates a group record through `0x14505a040` (size `0x60`, vtable `0x1453b2c30`, node back-pointer `+0x20`, group id `+0x48`, hash `+0x50`, registered in the global map `[0x1472DFDE0]`), and parses each state's property list and game-parameter curves through `0x14505ac20` / `0x14505a770`. On a live state change, `0x14505b550` (node slot +0x28) compares the new state list (4-byte entries `{u16 group, u8 state, u8 flag}`) with the old one, stores it and calls `0x14505a3c0`; `0x14505b6b0` (state-group slot +0x18) sets one group's state. Both write the bundle's `f32` value into the group record's property table at `+0x38` (16-byte entries `{u16 property id, value at +4, transition object at +8}`, count `+0x40`) and notify via `0x14505e310` with new, old and new-minus-old (`subss` at `0x14505e3fb`). The lookup that sums the node's own value with the group values is `0x145007e30` (`addss` at `0x145007e91`, as proven above). The helper `0x1450762b0` / `0x14505edd0` is only a parameter-node copy between parent and voice structs and is not the accumulator.

### Switch/state child fades: milliseconds, linear, on changes and (117) on start (job 4b, 2026-12-26)

- **Per-child data.** 1800 `0x144a6b420` (switch/state container reader) builds the map at `container+0x158` keyed by child node id; its 12-byte value is `+0: fade-out dword`, `+4: fade-in dword`, `+8: flag byte` (the reader parses two flag bytes into bits 0..4 and reads the two dwords at `0x144a6b860..0x144a6b8c7`; `0x144a6b340` copies them as an 8-byte + 4-byte record). 117 `0x145088350` builds the vector at `container+0x110`: each `0x20`-byte entry has `+0: child id`, `+4: fade-out`, `+8: fade-in`, `+0xC: flag bit 0`, `+0xD: flag bit 1` (`0x1450886dd..0x14508871d`); its switch-group list is the vector at `+0x100`. The two times are passed on as raw integers (engine action fade-time fields, in milliseconds; neither engine converts them from floats or scales them).
- **1800, when used (PROVEN).** On a switch/state change of an active container, `0x144a6b930` calls `0x144a6a640` for each playing instance. `0x144a6a640` compares the current switch value with the new one, finds the old and new group child lists, and updates only the affected children:
  - old children leaving: `0x144a6a640` → `0x144a6bc70` finds the child's record; if the child is also in the new list and record bit `0x10` (bit 4) is set it is left playing untouched; otherwise, if the record's low 3 flag bits equal `1`, the child stop is sent with **fade-out = record+0** and **curve = 4** (`0x144a6bdca..0x144a6bdde`; the struct gets `[rsp+44h]=fade`, `[rsp+48h]=4`), and with any other low-3 value it calls the child's immediate-stop slot `+0xB0` instead (`0x144a6bd58..0x144a6bdf3`).
  - new children entering: after checking record bit `0x10` for a kept child, `0x144a6a640` reads **fade-in = record+4** (`0x144a6a953..0x144a6a960`) and builds the play action's fade record as `{fade time = record+4, curve = 4, 0}` at `[rsp+20h..28h]`, linked into the play parameters at `+0x18` (`0x144a6a8ba`, `0x144a6a8f2` → `0x144a4c7a0`).
  - the first-play path `0x144a6aa10` looks up the same record only for its flag byte (`0x144a6adfc..0x144a6ae8b`) and does not load either time; the two times appear only on the change path.
- **117, when used (PROVEN).** `0x145087940` handles a switch/state change while the container plays (it returns if `[rsi+8]` already equals the new value): it looks up old/new switch lists via `0x145086ea0` and each child's record via the `+0x110` vector (`0x144ffa1b0`).
  - old children leaving (`0x145087a50..0x145087b0b`): if the child is in the new list and record byte `+0xD` is non-zero it is kept playing; otherwise `0x145079310` stops it with **fade-out = record+4** (`psrldq xmm1,4`, `0x145087acb..0x145087ad7`) and **curve = 4** (`[rbp-3Dh]=4`).
  - new children entering (`0x145087b40..0x145087bf3`): if the child is already in the old list and record byte `+0xD` is non-zero it is skipped; otherwise `0x145087da0` starts it, reading **fade-in = record+8** into the action's fade-time field and setting **curve = 4** (`0x145087e98..0x145087eb9`; `0x145075b60` copies these to action parameters `+0x20` time / `+0x24` curve).
  - first play `0x145088740` also starts each selected child through `0x145087da0` (`0x1450888e1..0x14508890c`), so here the fade-in time is also used when the container starts; when the switch value did not change (`[rbp+67h]==0`), a child whose record byte `+0xC` is non-zero is skipped (`0x1450888e8..0x1450888fa`).
- **Curve (PROVEN):** both games store the constant **4** in the fade-curve field for fade-in and fade-out (`0x144a6a86a`, `0x144a6a943`, `0x145087aef`, `0x145087eb9`). In the engine's curve-shape table (`0x1449c5540` / jump table `0x144a04ac0`, mirrored by `curves.rs::bent`), shape 4 is the **linear** interpolation (`t`); both fades are therefore linear. No other curve is used for these fades in either game.

### Low-pass and high-pass filter values 0..100: a formula, not a table (job 4d, 2026-12-26, PROVEN in both exes)

Both games convert the filter strength 0..100 to a cutoff frequency with the same piecewise formula (1800 scalar `0x144a9c8c0`; 117 vectorized `0x145063fc0` for LPF and `0x145063680` for HPF, and inlined twice in `0x1450657c0`). Let `G(v)` be the 1800 core `0x144a9c8c0` (and the 117 0x145063680/0x145063fc0 core):

- If `v < 30`: `G(v) = 7000 + (30 - v) * 433.333344` (`0x144a9c8d0..0x144a9c8dc`; constants `30`, `433.333344`, `7000`).
- If `v >= 30`: let `y = 100 - v`, `i = trunc_signed(y * 1042939.9375 + 1065353216.0)` (`0x144a9c8f2..0x144a9c902`), `m = float_bits((i & 0x7FFFFF) + 0x3F800000)` (normalised mantissa), `e = float_bits(i & 0xFF800000)` (power of two), and
  `G(v) = ((m * 0.325189769 + 0.0208057724) * m + 0.653043449) * e * 16.7974434` (`0x144a9c922..0x144a9c94d`).
  This is an exponential-like approximation (`~16.78 Hz` at 100, rising to `~7000 Hz` at 30); it is not a lookup table.
- Finally the result is clamped to the engine's rate limit: `min(G, 0.45 * sample_rate)` (`0x144a9c955..0x144a9c96b` using global `0x145e5cdf8`; 117 `minps` with `0.45 * [0x146baa484]` at `0x1450637f6..0x145063824` / `0x145064136..0x14506415d`).
- **LPF** takes `G(value)` directly: 1800 wrapper `0x144a9c8b0` jumps to `0x144a9c8c0`; 117 `0x145063fc0` (and the first half of `0x1450657c0`). Value 0 gives ~20 kHz (no filtering), 30 = 7 kHz, 100 = ~16.78 Hz.
- **HPF** takes `G(100 - value)`: 1800 wrapper `0x144a9c890` subtracts the value from 100 at `0x144a9c898` before jumping to `0x144a9c8c0`; 117 `0x145063680` computes `100 - pos` before the same core. Value 0 gives ~16.78 Hz (no filtering), 70 = 7 kHz, 100 = ~20 kHz.
- Both games use the same constants and branches; 117 only vectorises the polynomial over four channels, and its two cores are the same two sides of the 1800 wrappers (`0x145063fc0` = LPF, `0x145063680` = HPF).

### Filters of a sound: the rule that is built (both games, checked in both exes 2026-12-27)

**This replaces the parts "value (a)" of job 33 ("Filters in the playback row"). Wrong there:** that one filter takes the larger of the sound's own value and that of its bus or
distance (they are two filters, one after the other), and that Anno 117 adds the values up (it takes the highest).

For each sound, pairs of filters stand in a row; each pair is a low pass, then a high pass; one that takes 0.1 or less is left out.

- **Pair A, the sound itself:** property 3 (low) and 4 (high) in Anno 1800, 2 and 3 in Anno 117, of the node, of all above it and of **all buses up to the
  top**, with their curves and states and what each start draws.
  - Anno 1800: the **sum**, cut to 0..100. Per node 0x1449ff490 (caller 0x1449f7410), buses 0x144a28bb0; drawn ranges 0x144a1416e to 0x144a142e0; targets
    0x144a52cc0; run 0x144a435a0 -> 0x144a7f7f0 -> 0x144a8de30 (low 0x144a89320, high 0x144a87e90).
  - Anno 117: the **highest single value** (it begins at 0: 0x145060be5 to 0x145060c15, `maxss` 0x145060c5e) plus the sum of what was drawn (0x145060c81 to
    0x145060cdc), cut to 0..100 (0x14502ccdf). Per node 0x14507aea0. Highest or sum is a setting of the project: the first number of the part STMG in the init
    bank (1 = highest), compared at 0x14503691c, 0x145036aa9, 0x14503544b, 0x145060bdc. Run 0x144fec130 -> 0x1450675d0 -> 0x1450657c0.
- **Pair B, the way to its bus:** the larger of the output-bus filter of the nearest node with a bus of its own (1800: 0x144a140a9 to 0x144a140d2; 117:
  0x14507b1cd to 0x14507b2a8) and the value by distance, cut to 0..100. 1800: 0x144a7c050 (`maxss` 0x144a7c13b, 0x144a7c1b9); 117: 0x14506e48a, 0x14506e492, run
  0x14506dca0. By distance: use 3 is the low pass, use 4 the high pass, in 1800 at 0x144a2d6aa and 0x144a2d6cb, in 117 at 0x144fd5c37 and 0x144fd5c62.
- **Pair C:** one more for each bus above whose own way out has a filter (only by curves: bus 2764240573 in 1800; 1821810158, 2753384918, 3991942870, 984691642
  in 117).
- **A new value** is reached in 8 steps of 128 samples. When it goes to nothing, 1800 goes there and then lets what is left of the difference fade over one
  block (0x144a8a5f0); 117 keeps the old filter once more and fades to the plain sound (0x145064da0).
- **NOT FOUND:** Anno 117 has a third stage behind each pair that lifts the high tones as a whole (0x1450642f0; use 5 of a curve by distance). Its nine numbers
  (0x1472E01F8 to 0x1472E0218) are written only by protected code. It concerns 36 entries, 2 curves and 124 curves by distance of 865,503; the program tells it.
- Volume of an output bus counts only for that nearest node as well. We added those of all: in 1800 1 dB too little for 62 % of the entries.

Built in `rust/sound/src/filter.rs`; not in the project yet.
A sound that gets almost silent by them (Anno 1800, 2026-12-27): `ornamental/uplay_props/fountain_01.cfg`, -34.6 dB at 5 units. No mistake of ours was found. Its low pass is 35, its high pass 80, before the
camera's curves, and the banks say both: three containers in one another have low 10, 5, 20 and high 0, 30, 40 (492867058, 985539673, 1071010955), a bus adds 10. The exe adds them (`0x1449ff550`) and makes
of 80 a high pass at 11.3 kHz (100 less the value, `0x144a9c890`, then `0x144a9c8c0`). In all 50 banks of this version 168 of 39,056 sounds have two filters that add up to 100 or more without buses. Not checked: by ear in the game.
The two others, node by node, also as the banks say: `dam_construction_state_03` (event 1399974128): container 794039775 low 30, high 20, bus 1213198520 high 10 and by the camera's height up to 36 and 22 more:
from high up 66 and 52, a low pass at 314 Hz with a high pass at 1,485 Hz, at best -27 dB; from close by 35 and 32, nearly nothing. `cultural_02_module_04_green_giraffe` (event 1153627447): containers
667729990 high 39 and 670533502 low 20, high 20, bus 949388280 low 10: a high pass at about 2.8 kHz, and most of that sound lies below it (-28 dB in all, only -8 dB above 4 kHz).

### Filters in the playback row: value, block, and place (job 33, 2026-12-26, PROVEN by instructions and numbers; a few links marked INFERRED)

**1800 — value (a).** The node's parameters are resolved into one accumulator struct by `0x144a13dc0` (the vtable slot `+0x150` called for each node of the chain writes into the same `rsi`; 32 float slots at `+0..+0x7C`, a presence bitmask for property ids at `+0x80..+0x8C`). Per node `0x1449ff490` **adds** (`addss`), it does not take a maximum:
- own `Props` blob at `node+0xA8`: `u8` count, then byte property ids, then `f32` values; `slot[prop] += value` (`addss` `0x1449ff550`; `0x1449ff537` tests the presence bit of the property id, `0x1449ff53d` maps the property id through table `0x144f79ac0` to its slot (default `0x1B` = not stored));
- RTPC/game-parameter curves: for every bit of the curve mask at `node+0x38`, the bit index `b` gives property id `B[b]` from table `0x144f79ed0`; `0x1449c8e40` evaluates the curve and `addss` adds it into the same slot (`0x1449ff5cd..5ee`);
- states: if `node+0x20` is set, `0x1449ff612` walks the state bundle's property tables (`u16` count, `u16` property ids, 16-byte value entries); `0x1449ff6d1..6e3` does `slot[prop] += state value` (`addss`).
The slot tables decoded from the exe: `0x144f79ac0[3] = 2` (LPF), `[4] = 3` (HPF), `[0] = 0` (volume), `[2] = 1` (pitch). Thus property **3 = LPF** and **4 = HPF** (the wwiser names are right), and own value, parent chain, RTPC curves and states are all **sums** in one slot, not alternatives. (INFERRED link: that slots 2 and 3 become the block fields read as `[r14+0x80]`/`[r14+0x84]` in the next step is from the struct layout; the add itself is proven.)
Per voice `0x144a52cc0` reads `[r14+0x80]`/`[r14+0x84]` (`r14 = [[voice+0x130]+0x18]`), cuts each to **0..100** (`maxss 0` then `minss 100`: `0x144a52dbd..dc3` and `0x144a52e37..e41`), and when it changed stores the new target (`+0xD4`, `+0xE4`) and ramps the current value (`+0xD0`, `+0xE0`) by `delta / 8 * step` (`0x144a52df6..e26`, `+0xE8` step word). `0x144a81c20` fills the other pair `[voice+0xD8]`/`[voice+0xDC]` per bus: either raw listener fields `[r13+0x94]`/`[r13+0x90]` (`0x144a81ea5..eb9`) or sums (`addss`) of the matching 0x20-byte entries of `[bus+0x38]` (`+0x14` and `+0x18`, `0x144a81f0a..15`), zero when none. Finally `0x144a7c050` takes the **larger** of the two, then cuts to 0..100 again: LPF `target = clamp(max([voice+0xE0], [voice+0xD8]), 0, 100)` (`maxss 0x144a7c13b`, clamp `0x144a7c14b..155`), HPF `clamp(max([voice+0xE4], [voice+0xDC]), 0, 100)` (`maxss 0x144a7c1b9`, clamp `0x144a7c1c1..1c9`). So a filter of the bus/listener side is one operand of that **max**, not added on top; own+above+RTPC+states are added before the max.
*(Number check, float32: value 30 gives `G(30) = 7015.9575 Hz` — the `>=30` branch, not 7000; 1800 LPF at 48,000: `b = (0.125777, 0.251553, 0.125777)`, `a = (-0.777398, 0.280505)`; exact double Butterworth differs by <= 7.8e-8. Value 10 gives `G = 15666.667 Hz`, `b = (0.449158, 0.898315, 0.449158)`, `a = (0.567534, 0.229097)`; value 50 gives `G = 1246.5175 Hz`, `b = (0.005957, 0.011914, 0.005957)`, `a = (-1.770109, 0.793937)`. The earlier job text's `0.125318` was a rounded-side example.)*

**1800 — filter and callers (b).** One 2nd-order biquad per active filter, formulas already proven in 4d above (`0x144a8d700` low, `0x144a8d280` high, `tanf 0x144b9b450`, sqrt2 `0x144f16a60`). Callers: `0x144a7c050` (called once per voice by the bus mix loop `0x144a42fc0`, `0x144a43270`) is the per-voice mix into its bus buffer: normal filtered path `0x144a51080` -> `0x144a8de80` -> `0x144a8bd10` (LPF) + `0x144a87e90` (HPF); optional callback path `0x144a8de30` -> `0x144a89320` (LPF) + `0x144a87e90`; with LPF absent the HPF-only variant `0x144a8a750` is used (`0x144a8dedd..eeb`). `0x144a8e0a0` only checks whether either filter exists and is not bypassed (`0x144a8d700`/`0x144a8d280` return 1 when the stored bypass byte `[rcx+0xD]` is 1). All four filter routines are the same voice filter in two buffer/state layouts, not separate bus effects.

**1800 — block and bypass (c).** Bypassed when the strength is **<= 0.1** (float `0x14550d580 = 0.1`; `comiss`/`setbe` at `0x144a8d72d..747`, stored in `[rcx+0xD]`; high at `0x144a8d280` analogous). Block constants in the exe: sample rate `[0x145e5cdf8] = 48000` (`80 bb 00 00`), `[0x145e5ce00] = 128` frames per step, `[0x145e5ce04] = 1024` frames per block, `[0x145e5ce08] = 8` steps per block. A new target ramps linearly over the 8 steps (both the current value `0x144a52df6..e26` and the coefficient rebuild in `0x144a8d700`, which recomputes `G` and the coefficients at every step, four samples at a time; `0x144a89320`/`0x144a8bd10` do the same at `0x144a89400..5b`). A set `[rcx+0xC]` flag makes it jump at once to the target (`0x144a8d728..738`).

**1800 — place in row (d).** Filter **before** volume/pan (sides). `0x144a7c050` computes the two side/volume factors from `[voice+0x10..0x1C]` (`[rbx+0x10]*[rbx+0x18]`, `[rbx+0x14]*[rbx+0x1C]`, `0x144a7c309..341`) and puts them in the stack arguments of `0x144a51080` / `0x144a50fd0`. `0x144a51080` first runs the filters into a temp buffer (`0x144a8de80` at `0x144a5114c`) and only afterwards calls the mix function `[0x145e5d358]` = `0x144a86dc0` (`0x144a5117c`), which multiplies the filtered samples by those two factors (`mulss` `0x144a86ebe`, `0x144a86ec7`) and adds them. The unfiltered path `0x144a50fd0` calls `0x144a8db90` (copies the last two input samples into the filter history) and then the same mix function.

**117 — filter and callers (b).** The same 2nd-order Butterworth maths, with one difference: 117 does **not** call `tanf`; it evaluates a degree-9 Maclaurin polynomial for `tan` at `x = (pi/rate) * frequency` (pi `0x146324188 = 3.14159274`, rate `0x146baa484 = 48000`): `P(x) = x + 0.333333343 x^3 + 0.13333334 x^5 + 0.0539682545 x^7 + 0.0218694881 x^9` (`0x145065b96..bef`, constants at `0x1453b3270/3260/3250/3230`). Low: `t = P(x)`, `q = 1/t`, `D = 1 + 1.41421354 q + q^2`, `b0=b2=1/D`, `b1=2/D`, `a1=2(1-q^2)/D`, `a2=(1-1.41421354 q+q^2)/D` (`0x145065bf6..c9d`); high: `t = P(pi/rate * G(100-v))`, `D = 1 + 1.41421354 t + t^2`, `b0=b2=1/D`, `b1=-2/D`, `a1=-2(1-t^2)/D`, `a2=(1-1.41421354 t+t^2)/D` (`0x145065f30..100a`). Numbers at 48,000 (LPF; HPF gives the same a with b = `(c, -2c, c)` where `c=1/D`):
| value | G (Hz) | 117 b | 117 a | max difference to exact tan Butterworth |
|---|---|---|---|---|
| 10 | 15666.667 | (0.445160, 0.890320, 0.445160) | (0.554235, 0.226406) | **1.33e-2** (poly tan 1.6276017 vs true 1.6479491; 117 t too low at wide open) |
| 30 | 7015.9575 | (0.125776, 0.251552, 0.125776) | (-0.777402, 0.280506) | 3.6e-6 (1800: 7.8e-8) |
| 50 | 1246.5175 | (0.005957, 0.011914, 0.005957) | (-1.770109, 0.793937) | 5.3e-8 |
At value 30 HPF: 117 `b = (0.514477, -1.028954, 0.514477)`, `a = (-0.777402, 0.280506)`; exact b `(0.514476, -1.028952, 0.514476)`. So up to about value 30 it is Butterworth to a few millionths; for very wide-open low-pass (value 10) the polynomial deviates by about 1.3 %. Roles: `0x1450657c0` is the combined per-record processor (LPF, HPF and a third gain ramp; record layout at `entry+0xC0`: `+4/+8` current/target LPF, `+0x10/+0x14` HPF, `+0x1C/+0x20` gain, flags `+0xC/+0x18/+0x24`, see below), called from the channel mixers `0x1450675d0` (from voice mixer `0x144fec130` and CAkBusFX `0x14506dca0` -> `0x1450675d0`) and `0x1450677e0` (from `0x14506d990`); both mixers are the bus/voice output chain, not two different filter kinds. `0x145063fc0` (LPF only), `0x145063680` (HPF only) and `0x1450639c0` (gain ramp) are single-purpose versions using the same formulas; `0x1450648e0` (called from `0x145065180`) invokes LPF+HPF on a record array and `0x145064ab0` (from `0x145066b80`) invokes LPF+HPF+gain; both mixes run in the same chain after `0x1450657c0`. So `0x145065180`/`0x145066b80` are further bus/output filter passes (not a separate voice filter), and there is no extra filter added to the voice value.

**117 — value (a).** A per-voice/per-listener entry (`entry` from the bus list) gets its own values copied at `0x14506b950`: `[entry+0x198] = [voice_ctx+0xBC]` (LPF, `0x14506bc66`), `[entry+0x19C] = [voice_ctx+0xB8]` (HPF, `0x14506bc77`), `[entry+0x1A0]` from `[voice_ctx+0xC0]` converted dB to linear (`0x14506bc9b..bd29`) where `voice_ctx = [voice+8]`. Property values are again **added**: the node property resolver `0x145007e30` adds own property list and state values (`addss 0x145007e91`), and the curve evaluator `0x144feba10` result is added to the same float (`addss 0x14507baa4` in `0x14507b980`, a generic routine that takes the property number in `edx`). The distance/spatial value is computed per listener by `0x144fd5b40` (called through `0x144fd8220` at `0x14506c303`; it evaluates curves through `0x144fd2a80`) and stored in `[entry+0x1A4]` (LPF), `[entry+0x1A8]` (HPF), `[entry+0x1AC]` (gain). Then `0x14506e380` selects the final values: LPF `clamp(max([entry+0x1A4], [entry+0x198]), 0, 100)` (`maxss 0x14506e48a`, clamp `0x14506e4db..4fc`), HPF `clamp(max([entry+0x1A8], [entry+0x19C]), 0, 100)` (`maxss 0x14506e492`, clamp `0x14506e504..525`), gain `[entry+0x1A0] * [entry+0x1AC]` (`mulss 0x14506e49a`) — **max** between the node's own accumulated value and the 3D/distance value, cut to 0..100 *after* the max, gain multiplied. The results are written as targets `entry+0xC8`, `+0xD4`, `+0xE0` with dirty bit 0 of the flag bytes `+0xCC`, `+0xD8`, `+0xE4` (`or byte ...,1`, `0x14506e4f5`, `0x14506e51e`, `0x14506e536`). A bus's own filtering runs at its own mix pass (`0x145065180`/`0x145066b80`), not added to the voice.

**117 — block and bypass (c).** Bypassed when target **<= 0.1** (`0.1` at `0x1463238f4 = 0.100000001`; `comiss`/`setae` at `0x14506594b..954` for LPF `[r13+8]` and `0x145065959..964` for HPF `[r13+0x14]`, stored in flags at record `+0xC`/`+0x18` bit 2). New target ramps from current `[rec+4]` to target `[rec+8]` linearly over **8 steps** (`[0x146baa490]` word = 8, loaded at `0x145065808`, divide at `0x145065aa5`; 4 steps at a time with `(1,2,3,4)` vector at `0x1463274e0`), recomputing `G` and coefficients for every step (`0x145065ae0..c9d` low, `0x145065e16..100a` high). Block framing: sample rate `[0x146baa484] = 48000`, 8 steps, `[0x146baa492]` word = 128 frames per step (`0x146baa490`: `08 00 80 00`), block = 1024 frames (`[0x146baa48c] = 512` is half of it). Filter errors at 48,000 are listed above: value 30 gives `b = (0.125776, 0.251552, 0.125776)`, `a = (-0.777402, 0.280506)`; value 10 gives about 1.3 % coefficient error from the tan polynomial.

**117 — place in row (d).** Inside `0x1450657c0` the order on the buffer is LPF block (`0x145065a7d..`), then HPF block (`0x145065e16..`), then the gain-ramp record `[r13+0x1C]/[r13+0x20]` (`0x145066152..`). The side/pan gains of the listener entry (`[rdx+0x78]`, `[rdx+0x7C]`) are multiplied into the sample buffer in `0x14506d990` (`mulss 0x14506dbd9`, `0x14506dbe3`; `0x14506d990` loops over entries from `0x14506e380`), and only afterwards `0x1450677e0` runs the chain with `0x1450657c0` (`0x145067c67`/`0x145067c39`). So in 117 the sides come **before** the filter, and the filter comes **before** the gain record; in 1800 the filter comes before the side/volume matrix. (Mathematically linear gain and linear biquad commute except for float rounding/overflow; the engine's order is as stated.)

**What is INFERRED or not opened here.** The bank property numbers 3/4 (1800) and 2/3 (117), and the 4th/5th distance-curve use indices, are the wwiser/bank names; in 1800 the property table maps 3→slot 2 and 4→slot 3 and those slots are the filter slots by layout, but the literal `prop 3` operand into the LPF record was not chased through every vtable hop. In 117 the property resolver is generic in `edx`; property 2/3 mapping is from the bank `PROPS` list and the same generic resolver. In both games the exact curve use index 3/4 was not seen as an immediate in the exe; the curve-by-distance tables (7 and 24 uses) are evaluated in the 3D/listener update (`0x144a81c20`/`0x144fd5b40`) and merged by max with the property sum as above. Struct names of the 3D/listener objects were not assigned.

### Listener azimuth and elevation: which side is right (job 4e, 2026-12-26, PROVEN)

- **1800 `0x144a30500` (callers `0x1449e7760` and `0x144a58220`):** `rel = emitter position (rdx+0x18/0x1C/0x20) - listener position (rcx+0x78/0x7C/0x80)` (floats). It forms `dA = rel·[rcx+0x3C..0x44]` (xmm6, `0x144a30552..0x144a30588`), `dB = rel·[rcx+0x48..0x50]` (xmm4), `dC = rel·[rcx+0x54..0x5C]` (xmm8). Output `[r8]` = azimuth = fast `atan2(dA, dC)` (polynomial `atan(x) ≈ x/(1+0.28*x*x)` for |x|<1, `pi/2 - ...` otherwise; branches at `dC==0`, `0x144a305ab..0x144a306cc`); `[r9]` = elevation = polynomial `asin(dB / |rel|)` using `|rel|` from `rdx+0x24` (clamped ±1, `0x144a306cc..0x144a30758`). Radians.
- **117 `0x144fda660` (called by `0x14509e5f0` at `0x14509e6e7`, also `0x144fbb770`):** identical formula and row offsets: `dA = rel·[rcx+0x3C..0x44]`, `dB = rel·[rcx+0x48..0x50]`, `dC = rel·[rcx+0x54..0x5C]`, azimuth = fast `atan2(dA, dC)`, elevation = polynomial `asin(dB/|rel|)`. Differences: 117 stores emitter position as doubles at `rdx+0x18/0x20/0x28` and listener position as doubles at `rcx+0x78/0x80/0x88` (subtracted with `subsd`, converted to float), and computes `|rel|` itself (`sqrtss` at `0x144fda6c7`). In `0x14509e5f0` the two angles are multiplied by `57.2957764` (degrees) and sent as parameters 2 (azimuth) and 3 (elevation) through `0x144fdf1b0` when bits 2/4 of byte `[rbx+0x48]` are set (`0x14509e6eb..0x14509e738`); no negation.
- **Answer: the row at `+0x3C..+0x44` is the RIGHT vector; `+0x48..+0x50` is UP; `+0x54..+0x5C` is FORWARD.** Evidence in the instruction itself: an emitter along the `+0x3C` row gives `dC = 0, dA > 0` and the branch at `0x144a30614` / `0x144fda7d7` returns `+pi/2` (+90° azimuth), while along `+0x54` it returns 0° azimuth; `dB > 0` gives positive elevation. So positive azimuth is to the listener's right, negative to the left (clockwise seen from above); both games agree. (Same matrix rows as the listener transform object whose position is at `+0x78`.)

- PROVEN in each game's exe (2026-12-26): six values for all sounds that go with the camera. While the camera moves, Anno 1800 hands them on at
  `0x140269792` to `0x1402698e0` (function `0x140269540`, to `0x144020180`) and Anno 117 at `0x142d0e44f` to `0x142d0e5d0` (function `0x142d0e130`,
  to `0x1445a5090` = `rdse::CSoundEngine::ChangeRTPCGlobal`):

  | number (Wwise) | value |
  |---|---|
  | 587070286 (0x22FDFB4E, `camera_height`) and 3568377244 (0xD4B11D9C) | the camera's height, +4 of its place |
  | 3787491416 (0xE1C08858) | the same less the height of the ground below the camera (0 where there is none) |
  | 3697869225 (0xDC6901A9, `listener_height`) | the height of the ear |
  | 2183616677 (0x822758A5) | the same less the height of the ground below the ear, never below 0 |
  | 1899712512 (0x713B5000) | the angle between where the camera looks and straight down, in degrees |

  So the sounds `evt_bld_rom_tc_..._tag_start` of Anno 117 (376 objects) are heard only from about 12 m above the ground, and many near sounds fade with
  the height. The viewer leaves all six at the default of the bank, 0: these were silent in it. Built since (`ear.rs`).

### By region, time of day, switches and states (both games, 2026-12-26, in the source, not yet in `tools/bin`)

- What the game tells its sounds (`rust/sound/src/around.rs`, addresses there): the region as a state, the part of the day as a state, its progress and the
  daylight as values. The app gives the region that also chooses the light (`Shelf::region`) and the time of day of the picture (`heard::is_at`).
- Containers of switches play what belongs to the state, or to the switch that a value turns. Without an entry Anno 1800 plays the usual one, Anno 117
  nothing (`tree.rs`, addresses there). What never gets louder than the quietest of the banks (-50 dB in 1800, -60 dB in 117) is not played.
- What a state adds to a node is read from the banks of both games, in decibels beside the volume of the node. Anno 1800 PROVEN (`0x1449ff6db` adds it to the slot of
  the property, checked again in the exe); in Anno 117 the loudness is sent as new minus old by `0x14505e310`: PROVEN up to the running sound.
- A choice of the viewer: when the menu changes the time of day, the sounds are read again and start anew. The games change them while they play.
- NOT TOLD, noted in the log, the usual one plays: health of the island, algae, heat wave, drought, screen, phase of a volcano, mood of the people.
  Switches that go by the height of the camera do not follow it.
- MEASURED with all sounds that objects have from the start, at work, in every region and part of the day (`the_sounds_that_are_silent`):

  | | sounds | silent by day | sunrise, sunset | night | the old code |
  |---|---|---|---|---|---|
  | Anno 1800 | 446 | 4 or 5 | 7 or 8 | 47 or 48 | 4 |
  | Anno 117 | 260 | 13 | 13, 12 | 12 | 11 |

  By region: one sound of 1800 (209210) is silent in the Old World and in Africa only; in 117 none differs. New in 117: 180567 (building site of the
  pyramid), below the quietest. 36 unit tests. NOT CHECKED: by ear, and in the window.
- **Scenes (2026-12-25).** `Plays.sounds` has one `Asked` for each different .cfg of the scene (`plays::heard_in_scene`); `Library::sets` plays the first 4, a choice of the viewer as in Python, and names the silent ones.
  The same person with the same script and night is heard once in the whole scene. Checked with the shipped files, one scene of 6 objects (one of them twice) in each game: loops and names are those of the objects alone;
  Anno 117 also 588 cues of 588. Not heard in the window, not compared with Python.

## Anno 117: audio language and the Wwise bank/media loader (job 129, 2026-12-27, installed exe + shipped files)

**Why spoken sounds are always English in the viewer.** `rust/sound/src/rules_117.rs` has the fixed constant
`LANGUAGE = "en_us"` (line 36) and uses it in two places: `bank_names()` (lines 194-208) chooses the localized
`.bnk` files from `<ROOT><LANGUAGE>/…` and `file()` (lines 366-369) makes the speech media path
`<ROOT>media/<LANGUAGE>/<media>.wem`. Nothing in the viewer reads the chosen language. The engine does read it:

- **LanguageConfig (PROVEN, shipped `data/base/config/export/assets.xml` lines 209449-209604).** Asset 51206
  `LanguageConfig`, `Languages` has 12 entries in order: English `en_us`, German `de_de`, Spanish `en_us`,
  French `fr_fr`, Italian `en_us`, Japanese `en_us`, Korean `en_us`, Polish `en_us`, Brazilian `en_us`,
  Russian `ru_ru`, Simplified_Chinese `zh_cn`, Traditional_Chinese `en_us`. Eight map to `en_us`; only
  `de_de`, `fr_fr`, `zh_cn` and `ru_ru` differ. Shipped archives in `maindata`: `de_de0.rda`, `en_us0.rda`,
  `fr_fr0.rda`, `zh_cn0.rda` (there is **no** `ru_ru0.rda`).
- **CLanguageManager state (PROVEN).** The manager base is `[0x14746eca0] - 8` (e.g. `0x142deb700` zeros the
  global, its callers pass `q[0x14746eca0] - 8`). `SetTextLanguage` `0x142deb920` validates `0x142dec510`, loads
  asset 51206 via `[0x14746f648].vt3(51206)` -> `0x14c5d58a0`, reads the entry at `id*0x50 + 0x18`
  (`0x142deb997`), and writes the current text language word at **`+0x42`** (`0x142deb9be 66 89 73 42`); it fires
  `TextLanguageChangedEvent` (`0x1456ed620`) and calls listeners `0x1474ca208` (`0x142debbda..0x142debc3a`).
  `SetAudioLanguage` `0x142debd30` validates through protected `0x14d9dac00` (not inspected), writes the current
  audio language word at **`+0x44`** (`0x142debd66 66 89 7b 44`), fires `AudioLanguageChangedEvent`
  (`0x1456ed600`) and calls listeners `0x1474ca228`. The script-facing setters `0x14439cdf0` (text) and
  `0x14439d070` (audio) call these with the language id. Word `+0x46` is a first choice checked before `+0x42`
  (text path `0x142e222a8`) and before `+0x44` (sound path, below); its writer is UNKNOWN.
- **Archive check and fallback (PROVEN).** `0x142dec610(arg1, id)`: id > 11 -> false; loads asset 51206, takes
  the entry's `AudioLanguage` text at `id*0x50 + 0x28`, formats the wide string `maindata/{}{}.rda`
  (`0x1456ed590`: string `maindata/`, `{}` argument 0, then the language text), and checks it through
  `0x1403deaa0(..., 0x8000000)`. Caller `0x142deca60` walks ids 0..11 with the platform/language-list checks
  and this archive test; a directory language with no archive is skipped (relevant for `ru_ru`).
- **Sound engine init (PROVEN).** `0x142ffa600` allocates 0x280 bytes, constructs `0x1521fc9a0`, loads asset
  51206 (`0x142ffa64f..0x142ffa6c3`) and selects the language id: `rbx = [0x14746eca0]` then `sub rbx,8` is
  the manager base; `0x142ffa673 0f b7 4b 46 66 83 f9 0b 76 04 0f b7 4b 44` uses `w[base+0x46]` if <= 11,
  else `w[base+0x44]`. It copies that language's `AudioLanguage` string from `entry + 0x28` with
  `0x140b5d160` (`0x142ffa69b`), loads asset 9899005 (`0x970bfd`) -> `0x142a13490`, and calls
  `rdse::CSoundEngine::Init` `0x1445a3070(t2, i[r6+0x88], language_string, i[r6+0x84], i[r6+0x88])` at
  `0x142ffa6fd`.
- **CSoundEngine::Init `0x1445a3070` (PROVEN where below threshold).** Builds the wide base path
  `data/sound/GeneratedSoundBanks/Windows/` (`0x1457d5ca0`, copied at `0x1445a34d5`) and `Media/`
  (`0x1457d5c90`, at `0x1445a3501`), lower-cases ASCII A-Z (`0x1445a3550..0x1445a356d`, and the same for the
  media part) and converts `\` to `/` (`0x1403af590(&s, 92, 47)` at `0x1445a357e`), then stores the two
  lower-case prefixes in the wide buffers `0x146c12c28` (banks base) and `0x146c13038` (media base) with
  `0x1521d8900(..., 260)` (`0x1445a3916`/`0x1445a39a0`). It passes the language string (`arg3`) to
  `0x15663ffa0(home_18)` at `0x1445a39ac` and calls `0x156635f30` at `0x1445a31dc` (that writes the wide
  language-folder global `0x1472e11b0`; both bodies lie >= `0x1478ed000`, **UNKNOWN**). The separate protected
  Wwise callbacks `0x15663ffa0`/`0x156635f30` are therefore not decoded here.
- **File hooks and the language folder (PROVEN).** `0x1445a0760` and `0x14459fb50` are the two
  `CAkIOHookBlockingImpl::OpenLegacy` bodies (name string `0x1457d5b60`). In `0x1445a0760` the wide path is
  built from the engine base `arg1+0x18`, then `arg1+0x220` for bank ids (`i[arg4+4]==0`) or `arg1+0x428` for
  media (`!=0`), then the wide language-folder global `0x1472e11b0` plus a separator when byte
  `[arg4+0x18] != 0` (`0x1445a0943..0x1445a09cb`), then the file name from `0x148f948e0` at `0x1445a0a53`:
  `%u.wem` (`0x1457d65d8`) when `i[arg4+4]!=0`, else `%u.bnk` (`0x1457d65e8`). `0x14459fb50` builds the same
  language-qualified path for a bank with a wide name in `arg2` (`0x14459fdd5..0x14459ff31`).
  **Missing file:** `0x1403deaa0` returns false, branch `0x1445a0f60` tests `b[arg4+0x18]`: if it is a bank
  (byte 0) it formats `"Soundbank '{}' not found.\n"` (`0x1457d5b40`, len 26) and logs; if it is a media file
  (byte != 0) it skips the log; all failure paths return raw value **2** (`0x1445a1079`, `0x1445a1112`), and
  only a successful open returns 1 (`0x1445a0d8a` call of `0x6b9d484`). There is no fallback to English and no
  error sound: a missing `.wem` simply stays silent.
- **Shipped sound data (PROVEN, archive listing).** `audio_generated.xml` lines 651967-652044 has the five
  `SoundBank` assets used by `GlobalSoundbankConfiguration` (`GUID 9899002`, `RequiredSoundBanks` lines
  72943-72960): BNK_VO_MAIN 1648518890, BNK_MUS_MAIN 2558193660, BNK_VO_MURMUR 4028561937, BNK_PREPARED
  3951764496, BNK_NONPREPARED 1412296107; all five have `<SoundBankLocalized>1</SoundBankLocalized>`
  (reader `0x14282de40` reads `SoundBankLocalized` at asset+0x10 and `LoadMedia` at +0x11). Shipped
  `data/sound/generatedsoundbanks/windows/` holds 19 `.bnk`: four each in `de_de/`, `en_us/`, `fr_fr/`,
  `zh_cn/` (ids 1648518890, 2558193660, 3951764496, 4028561937) plus root `2558193660.bnk` (zz_patchfiles_300),
  `1355168291.bnk` and `1412296107.bnk` (zz_patchfiles_301). `.wem`: 10,005 in `media/`, 14,774 in
  `media/de_de/`, 14,775 in `media/en_us/`, 14,746 in `media/fr_fr/`, 14,744 in `media/zh_cn/` (69,044
  visible paths; no `ru_ru` folder).
- **Viewer impact (PROVEN).** The viewer already sends speech media to `<ROOT>media/<LANGUAGE>/<media>.wem`
  via `Source::is_speech` and looks in the banks first for `stream == 0`; a missing file makes
  `Library::read` fail, is recorded once in `problems()` (`the sound <id>: …`) and the sound stays silent
  (`library.rs:175-207`). That matches the engine's missing-media result (silent, no log in the engine's
  media branch), but the folder is fixed to `en_us`, so German/French/Simplified Chinese speech plays the
  English banks/media. To match the engine, the viewer must take the chosen audio language id (option or
  runtime `CLanguageManager+0x44`), map it through LanguageConfig asset 51206 `AudioLanguage` (with the
  archive/exists rule of `0x142deca60`/`0x142dec610`), and use that folder for both `bank_names()` and
  speech `file()`.
- **Checked 2026-12-27, one correction.** Byte `[arg4+0x18]` is the flag for the folder of the language, not for media: only when it is set does the path get that folder
  (0x14459fddb, 0x1445a0943). So a bank that is not in that folder is passed by without a word (0x1445a0f6b), and one that is not in the main folder is logged. INFERRED:
  the sound library asks for the folder of the language first and for the main one after it. `bank_names()` does the same: a bank of the language takes the place of the
  one in the main folder, as `2558193660.bnk` is shipped in both. UNKNOWN: where the game keeps the chosen language between two starts.
- **UNKNOWN.** Bodies of protected Wwise calls `0x15663ffa0`, `0x156635f30`, `0x156637920` and the exact
  content/source of the global language-folder string `0x1472e11b0` (its writer is `0x156635f30`); how the
  asset flag `SoundBankLocalized` (`asset+0x10`) reaches the file-hook flag `b[arg4+0x18]`; the writer of
  `CLanguageManager+0x46`; whether and how Wwise retries another language after a missing language archive
  for `ru_ru` (the archive loop in `0x142deca60` skips it, but the protected Wwise side was not read).

## Anno 117: sequence sound elements (TrackElement type 3) in the installed exe (job 128, 2026-12-27)

**Confirmed 2026-12-28 (job 101, raw read again in today's exe):** sequence load `0x1424d8740` (duration `+0x4C = max EndTime`, type-3 set `+0x38`), clock `0x142476c10` (Looped `+0x58`, duration clamp/fmodf/loop index, RestartEffects), run tick `0x1424cec30`, type-3 reader defaults `0x1424d8428..449` and copy-out `0x142478c40` offsets all match this section.

**Boundary and exe.** All addresses are of the installed `Anno117.exe` (SHA-256
`4FCB96B3706A1126615B8BEC855A00610F8E66C89C4C323BEBAD2FB73B9D9F65`, byte-identical to `tools\Anno117.exe`).
Only code below `0x1478ed000` (the start of the `.code` section, protected/scrambled) was inspected; every
target at or above that line is recorded **UNKNOWN** below and was not read. The old lead addresses
`0x14a8c2fb0`, `0x14a8cb980`, `0x14a8cc5f0`, `0x14a8cdcc0`, `0x14a8cf410`, `0x14a8de940` are all >= that line
(and belong to another build); nothing here depends on them.

### 1. Element layout, defaults and tags (PROVEN where plain; reader body UNKNOWN)

- **Factory/parser `0x1424d8120`** reads `Type` and switches on `0`..`3`; the type-3 branch allocates from the
  config manager's type-3 pool `[0x1472e72d0]+0x7b08` and initializes it at `0x1424d8428..0x1424d8449`:
  `q[e+0x08]=0` (`0x1424d8428`, so StartTime=EndTime=0), `q[e]=0x145587d48` (`0x1424d8430..37`),
  `i[e+0x10]=0` GUID (`0x1424d843a`), `b[e+0x14]=0` Looped (`0x1424d843d`),
  `q[e+0x18]=-1` (ModelID=-1, SkeletonID=-1, `0x1424d8441`), `i[e+0x20]=-1` BoneID (`0x1424d8449`).
  Then `e.vt3(reader, ...)` is called (`0x1424d85c1..cc` `call qword ptr [rax+18h]`). The same defaults are
  written by the pool getter `0x14255b680` (`0x14255b6fb..0x14255b718`) used by the SEQUENCE property handler
  `0x1424d90a0` (`0x1424d922d`, `0x1424d93fa`). The Track reader `0x1424d7ca0` reads `TrackID` (`0x1424d7da6`)
  and calls `0x1424d8120` to append parsed elements to the Track's vector (node `+0x28`, push at
  `0x1424d85e6..601`).
- **Type-3 vtable `0x145587d48`** (6 slots): slot 1 `0x1404c2290` = `B8 03 00 00 00 C3` returns **3**;
  slot 3 `0x142478b50` = `E9 9B 33 5D 08` jumps to protected `0x14aa4bef0` (**body UNKNOWN**);
  slot 4 `0x142478c40` copies the element out (after checking type==3); slot 5 `0x142478cb0` copies it in.
  The field offsets are proven by the bytes of slot 4 (`0x142478c61..89`):

  | off | field | type | evidence (slot 4 `0x142478c40`) |
  |---|---|---|---|
  | `+0x08` | `StartTime` | i32 (ms) | load `0x142478c61`, store `out+0x04` (`0x142478c65`) |
  | `+0x0C` | `EndTime` | i32 (ms) | load `0x142478c68`, store `out+0x08` (`0x142478c6c`) |
  | `+0x10` | `GUID` (Audio asset) | i32 | load `0x142478c6f`, store `out+0x0C` (`0x142478c70`) |
  | `+0x14` | `Looped` | u8 (bool) | load `0x142478c73`, store `out+0x10` (`0x142478c77`) |
  | `+0x18` | `ModelID` | i32 | load `0x142478c7a`, store `out+0x14` (`0x142478c7d`) |
  | `+0x1C` | `SkeletonID` | i32 (u32 hash in data) | load `0x142478c80`, store `out+0x18` (`0x142478c83`) |
  | `+0x20` | `BoneID` | i32 (u32 hash in data) | load `0x142478c86`, store `out+0x1C` (`0x142478c89`) |

  `StartTime`/`EndTime` are common to all TrackElement types: base helper `0x142478d50` reads the tags
  `"StartTime"` (`0x145588e00`) into `+0x08` and `"EndTime"` (`0x145588e18`) into `+0x0C` through
  `0x14042dec0` with default 0 (`0x142478d74..db`). `Looped` is a plain bool reader (`0x140400350`).
  **No `LoopCount` or `Scale` tag exists on type 3** (those are ANIMATION entries for type 0); a scan of
  all 2,977 shipped type-3 elements found 0 with either tag.

### 2. Sequence load: order map, type-3 set and duration (`0x1424d8740`, PROVEN)

`0x1424d8740` is called when a sequence config is (re)built (`0x1424d73f5`, `0x1424d778c`, `0x1424d797f`,
`0x1424d7a95`, `0x1424d947c`). It clears the map at `config+0x28` and the set at `config+0x38`
(`0x1424d8763..76`) and resets duration `i[config+0x4C]=0` (`0x1424d877b`). It walks every TrackElement
pointer in every Track vector and for each non-null element `e`:

- inserts a map node into `config+0x28` keyed by `StartTime` (`esi = i[e+0x08]` at `0x1424d87bd`,
  `i[node+0x20]=esi` `0x1424d87e5`, `q[node+0x28]=e` `0x1424d87e8`, insert `0x1403d8dd0` at `0x1424d8874`).
  This is the ordered start-time map the clock uses; equal StartTimes are kept in order.
- sets duration `config+0x4C = max(config+0x4C, i[e+0x0C])` (`0x1424d8879..0x1424d8884`). **A type-3
  `EndTime` therefore counts in the sequence duration** (as does every type's EndTime).
- if `e.vt1() == 3` (`0x1424d888d` call, `0x1424d8890 cmp eax,3`), inserts `e` itself into the ordered set
  at `config+0x38` (`cmp qword ptr [rax+20h],r14` `0x1424d88b3`, `q[node+0x20]=r14` `0x1424d891c`,
  insert `0x1424d894d`). **No plain path inspected reads `config+0x38`**; it is an all-type-3 pointer set
  kept for a protected consumer (UNKNOWN).
- the later pass `0x1424d8a00..` computes `e+0x18` overlapEnd only for type 0 (`vt1()==0`, `0x1424d8a23..90`).

Consequence: if a sequence has only elements with EndTime 0 (possible), duration is 0 and the start
scheduler `0x142477260` returns without doing anything (`0x14247729f`).

### 3. Run start and sequence clock (`0x1424ceed0`, `0x142476c10`, `0x1424cec30`, PROVEN)

Run node (started by `0x1424ceed0`; caller chain `0x1424ce3e0 -> 0x1424cf1a0 -> 0x1424ceed0`):

| off | meaning | evidence |
|---|---|---|
| `+0x10` | layer pointer | `0x1424cefcd` |
| `+0x18` | sequence config pointer | `0x1424cefd1` |
| `+0x20` | SequenceID | `0x1424cefd9` |
| `+0x24` | flags byte (bit0 active/advance, bit1 ended; init bit0=1) | `0x1424cf001..13` |
| `+0x28` | start time (context ms) | `0x1424cf007` |
| `+0x2C` | end limit = `0x7ffffffe` | `0x1424cf00c` |
| `+0x30` | word blend-in (clamped 0xFFFF) | `0x1424cf02d..3a` |
| `+0x32` | word fade-out | `0x1424cf031` |
| `+0x34` | speed f32 = caller speed * `config.Speed(+0x50)` | `0x1424ceff3`: `48 8B 47 18`, `0x1424ceffc`: `C5 CA 59 40 50 vmulss xmm0,xmm6,[rax+50h]`, store `0x1424cf01f` |
| `+0x38` | weight scale f32 | `0x1424cf03e` |
| `+0x3C` | local time f32 (ms), init 0 | `0x1424cf043` |
| `+0x40` | previous local time f32, init -1.0 (`BF800000h`) | `0x1424cf047` |
| `+0x44` | wrapped local time f32, init 0 | `0x1424cf04e` |
| `+0x48` | last game ms, init -1 | `0x1424cf052` |
| `+0x4C` | loop index, init 0 | `0x1424cf059` |
| `+0x50` | active-event list head (cleared by `0x142495ba0`) | `0x1424cf05d` |
| `+0x58` | active-event count | `0x1424cf075..80` |
| `+0x60/+0x68` | vector of 24-byte records, purpose UNKNOWN (see below) | `0x1424ceed0` leaves zero; updated in clock |

**Clock `0x142476c10(run, ...)`** (called once per picture per child run by `0x1424cec30` at `0x1424cec8e`):

1. Current time `ms` (`ecx`): if `layer+0x44 & 0x1000` then `[0x14746f0c8]+0x320`, else
   `[[0x14746f610]+0x3dc8]+0x2c` (`0x142476c57..7b`). If `ms < i[run+0x28]` or `ms < i[run+0x48]`, return.
2. First tick (`i[run+0x48] == -1`): set `[run+0x48] = [run+0x28]`; if layer bit `0x800` is set call
   protected `0x14aa3e430` via wrapper `0x1424786c0` (`0x142476ccb`).
3. `delta = float(ms) - float(lastMs)` (`0x142476cef vsubss`), `step = delta * f[run+0x34]`
   (`0x142476cf3 vmulss`), `local = step + f[run+0x3c]` (`0x142476cf8 vaddss`), store `f[run+0x3c]`
   (`0x142476cfd`). **All sequence element times are compared against this raw local time in ms; Speed is
   multiplied in here.**
4. If flags bit 1 already set or `local >= float(u32[config+0x4C])`, set flags bit 1 (`0x142476d02..26`).
5. If `config+0x58` (`Looped`) == 0: `local = min(local, float(duration) - 0.001f)` (constant `0.001f` at
   `0x1463237a4`; store `0x142476d44`). If Looped != 0 raw `local` keeps growing without clamping.
6. If `duration > 0`: `f[run+0x44] = fmodf(local, duration)` (`call 0x1451e0328` at `0x142476d60`, store
   `0x142476d71`); `i[run+0x4c] = int(local / duration)` (`0x142476d76`). For duration <= 0 both become 0.
   (RestartEffects field `+0x5a/+0x54` has a separate effect-time adjustment at `0x142476da6..dc7`, not sound.)
7. If time advanced (`step > 0`) and current time is below the run's end limit `[run+0x2c]` and the run is
   eligible (`[run+0x4c]==0` or `config.Looped(+0x58)!=0`, plus `step != 0 || firstTick`): call
   **`0x142477260`** at `0x142476f11`, then **`0x1424777d0`** at `0x142476f24`. Otherwise call `0x1424777d0`
   directly at `0x142476f39` (no start-event scan).
8. At `ms >= [run+0x2c]`: call protected `0x14aa2f540(run,0)` and `0x14aa429a0(run)` (`0x142476f48..50`),
   clear bit0 and set bit1 of `[run+0x24]` (`0x142476f5d`). Then `[run+0x24] &= 0xF3`,
   `f[run+0x40] = f[run+0x3c]` (`0x142476f78`), `i[run+0x48] = ms` (`0x142476f7d`).
9. `0x1424cec30` removes runs whose flag bit0 is cleared, calls protected `0x14aa2d250(run)` (`0x1424cecd2..d6`)
   and frees the node.

**Vector at run `+0x60/+0x68` (purpose UNKNOWN):** when time advanced and `[[0x14746f0c8]+0x88]` is
non-zero, the clock loops over 24-byte records (`count=(+0x68-+0x60)/24`, `0x142476deb..e11`); for a null
first pointer it uses `arg2` position data (`0x142476e2f..3f`), else follows `[rbx+0x38]` linked list
`vt1()==9` or uses `double [rbx+0x100]`/`double [rbx+0x60]` (`+0x108`/`+0x68` int), then calls
`[[0x14746f0c8]+0x88].vt6(record, id, &value, 0)` (`0x142476e20..ec2`). Whether these records are sound
sources for type-3 `ModelID/SkeletonID/BoneID` or something else is not proven; recorded UNKNOWN.

### 4. Start-crossing scheduler `0x142477260` (PROVEN; only plain path that sees type 3)

Called by the clock right before the active-event tick whenever time advanced. With
`dur = u32[config+0x4C]`, `raw = f[run+0x3c]`, `prev = f[run+0x40]`, `wrapped = f[run+0x44]`,
`loop = i[run+0x4c]`, `prevWrapped = fmodf(prev, dur)` (`0x1424772bb` call `0x1451e0328`):

- If `dur == 0` return immediately (`0x14247729f`).
- **Loop-wrap branch** (`if int(prev/dur) < loop`, `0x1424772c8..dc`): compute
  `ecx = int(max(wrapped, prevWrapped))` (`0x1424772e2..ec`), find first map node with `StartTime > ecx`,
  iterate to the end of `config+0x28`. For each element with
  `StartTime + dur*loop == EndTime + dur*loop` (**StartTime == EndTime only**, `0x142477341 cmp r8d,r9d;
  jne skip`):
  - build event `{start=StartTime+dur*loop, end=EndTime+dur*loop, kind=8, -1, element=e}` (`0x142477347..6f`),
    call `0x142477610` (`0x14247737d`; thunk `E9 5B D6 5B 08` -> **protected `0x14aa34c70`**).
  - if it returns true, allocate a 0x38-byte record, copy the event into `rec+0x10..0x37`, append to the
    circular list at `run+0x50` (`0x142477386..3d4`; limit `0x492492492492492` otherwise `"list too long"`).
  - afterwards the window start `xmm8` is set to `-1.0f` (`0x142477439`, constant `0x14632489c`).
- **Normal branch**: if no loop wrap, `xmm8 = prevWrapped`; find first map node with `StartTime > int(xmm8)`
  (`0x142477441..71`). Iterate successors while `wrapped >= float(StartTime)` (else break, `0x142477480..92`):
  - `startAbs = StartTime + dur*loop`, `endAbs = EndTime + dur*loop` (`0x142477498..4b2`);
  - skip if `float(startAbs) < xmm8` (`0x1424774c1 vcomiss; jb`) or `raw < float(startAbs)`
    (`0x1424774cc..d5`);
  - build event `{start=startAbs, end=endAbs, kind=0, -1, element=e}` (`0x1424774db..4e7`), call
    `0x142477610` -> protected `0x14aa34c70` (`0x14247750e`); if true append the same 0x38-byte record to
    `run+0x50` (`0x142477517..565`).
- Meaning: **every TrackElement (all four types) is passed to protected `0x14aa34c70` when its sequence-local
  time crosses `StartTime + dur*loop`**; for looped sequences that is once per loop, with the loop index
  `int(local/dur)`; for non-looped sequences once (local clamped to `dur-0.001`). A zero-duration event
  (`StartTime==EndTime`) in the tail of a wrapped frame is additionally passed with `kind=8`; non-zero-length
  events in that tail are not passed by this branch (the normal branch breaks because `wrapped < StartTime`).
  What accepted events do (start sound, reject late/missing source) is inside protected `0x14aa34c70`.

### 5. Active-event tick `0x1424777d0` (PROVEN)

Walks the circular list at `run+0x50`. Each 56-byte record: `+0x00/+0x08` links, payload at `+0x10`:
`StartTimeAbs` i32 `+0x10`, `EndTimeAbs` i32 `+0x14`, state dword `+0x18` (initial 0 or 8; bit0 = started,
bit1 = ended), `+0x1C = -1`, element pointer `+0x20`, `+0x28..+0x37` context copy.

- If `raw` is still before `EndTimeAbs` (`float(end) > raw`, branch at `0x142477820..38`):
  - if bit0 already set, skip (`0x14247783e..42`).
  - call `e.vt1(e)` (`0x142477848..4f call qword ptr [rax+8]`). Result `0`: call `0x142477cf0` (type-0 clip
    start, `0x142477935..40`); `1`: particle path at `0x142477894` (resolves ParticleID through
    `0x1424cabe0(layer,4,id)` and calls protected `0x14ab80ab0`); `2`: call `0x1424779f0` (condition handler,
    `0x142477868..75`); **any other result (3 = type 3 sound) jumps to `0x14247794d` with no action and
    without setting bit0**.
  - only results 0/1/2 that returned true reach `0x142477949 or dword ptr [rbx+18h],1` (set started).
- End path (`0x14247799e`): once `raw >= float(EndTimeAbs)` and bit1 not set: if bit0 is set, call
  `0x142477c00` (`E9 CB 17 5C 08` -> protected **`0x14aa393d0`**, `0x1424779bc`); then unlink and free the
  record, decrement `[run+0x58]` (`0x1424779c1..e2`). **Because type 3 never sets bit0, the tick never calls
  the stop path for a type-3 element and never starts one either.**

### 6. Shipped 117 CFG check (all 19,444 `.cfg` extracted from the installed archives)

2,977 `TrackElement` type-3 elements in 338 CFGs (same count as the earlier scan). All 2,977 carry
StartTime, EndTime, GUID and Looped; 0 carry LoopCount or Scale.

| field/stat | count of 2,977 |
|---|---|
| `Looped 0` (one-shot) | 2,713 (91.1 %) |
| `Looped 1` | 264 (8.9 %) in 103 CFGs; 156 at StartTime 0, 108 at nonzero (104 at 1000 ms) |
| `StartTime == EndTime` | 708 (672 non-looped, 36 looped) |
| `StartTime > EndTime` | 15 |
| `EndTime - StartTime` (non-equal, 2,269) | 1 ms: 2,189; 2-10 ms: 14; 11-100 ms: 5; 101-1000 ms: 40; >1000 ms: 6; negative: 15 |
| `ModelID != 0` / `SkeletonID != 0` / `BoneID != 0` | 9 / 9 / 30 |

Most frequent GUIDs: 108370 (617), 51235 (544), 51232 (342), 51440 (168), 51234 (167), 79744 (128),
93959 (104), 51231 (104), 51233 (103), 112163 (89). Examples (from the extracted files):
`library\props\cranes\roman_harbor_crane_large_01\roman_harbor_crane_large_01.cfg`: sequence 100691457
(Speed 1, Looped 1) has type3 `Start=0 End=0 GUID=37756 Looped=0 BoneID=1`; sequence 100691458 (Looped 1)
has `GUID=37756 BoneID=1`; sequence 251691777 (Looped 0) has `GUID=37755 Start=0 End=0 BoneID=2`.
`roman\buildings\harbor\kontor_01\props\large_door_single_animated_01.cfg`: `GUID=37757 Start=1769
End=1769 Looped=0 BoneID=0` and `GUID=37758 Start=0 End=0 BoneID=2` (zero-length cues at 1769 ms / 0).
`celtic\units\inhabitants\residents\resident_tier01_lean_m_01\resident_tier01_lean_m_01.cfg`: TrackID 2
`Start=1865 End=1865 GUID=108370 Looped=0`; another track `Start=1000 End=1001 GUID=93959 Looped=1`.
`dlc03\graphics\egypt\buildings\ornaments\hall_of_fame\statues\ancient_portal_01.cfg`: `GUID=185343
Start=0 End=1 Looped=1`. `library\effects\fire\fire_burst_01.cfg`: `GUID=41895 Start=0 End=1 Looped=0
ModelID=693 SkeletonID=3107782656 BoneID=192` (the rare fully attached case).

### 7. Viewer impact (`rust/files/src/sequence.rs`, `rust/sound/src/cues.rs`, `rust/app/src/desk/sounds.rs`)

- `sequence.rs` (`Sounded {guid,start,is_looped}`, lines 44-49 and the `"3"` branch ~180-192) reads only
  GUID, StartTime and Looped; it drops EndTime, ModelID, SkeletonID and BoneID. Its `Looped` default for an
  absent tag is false, which matches the engine's type-3 default `b[+0x14]=0` (unlike the sequence's own
  `Looped`, whose default is true). Its `length = max(EndTime)` includes type-3 EndTime, matching the engine
  builder `0x1424d8740`.
- `cues.rs` `of_sequence`/`Cue::crossings` schedules a cue when picture seconds * Speed crosses `start`, and
  `repeats = sequence.is_looped` repeats one-shots on every pass; a looped cue (`is_looped`) plays from
  `start` until the sequence stops. This matches the plain start-crossing rule (per loop, Speed-scaled,
  wrapped local time) and the duration rules (length 0 fires nothing, non-looped StartTime >= length-0.001
  never fires). Differences left open by the protected code: the viewer has no 100 ms late-drop
  (`sound.md` old lead), no `kind=8` wrap-tail rule for zero-length events, starts a looped cue at its
  `StartTime` rather than at sequence start (old lead said loops ignore StartTime and stop with the sequence;
  not verifiable here), and does not use ModelID/SkeletonID/BoneID as a sound source or check whether that
  model is hidden. `CueFeed::start` only suppresses a cue when `cue.who` is hidden/unseen (script sounds get
  `who` in `of_script`; sequence-own sounds have `who=None`).
- To match the proven plain rule: run sequence sound scheduling on the sequence-local clock
  `local += dt_ms * (callerSpeed * sequence.Speed)`, clamp non-looped at `length - 0.001 ms`, use
  `fmodf(local,length)` / `int(local/length)` for loops, and trigger each element once when its
  `StartTime + length*loop` is crossed (and on the `StartTime==EndTime` wrap-tail only per the protected
  acceptance). Do not tie type-3 scheduling to the MODEL clip-use counter `+0x6E` or draw test `0x1424b4110`:
  no plain sequence-sound path checks them; whether protected `0x14aa34c70` resolves a node/bone source and
  drops when missing/hidden is UNKNOWN.

### 8. UNKNOWN (protected `.code` >= 0x1478ed000; old lead not verified in installed exe)

**Resolved / corrected 2026-12-28 (job 101, raw `code`/`short` in today's exe):** the boundary assumption "code >= 0x1478ed000 is protected/scrambled" is wrong for these functions in this build — `0x14aa34c70` (event acceptance), `0x14aa393d0` (end/stop), `0x14aa2f540`, `0x14aa429a0`, `0x14aa2d250` (run end/removal), `0x14aa3afb0` (sound start), `0x14aa3e430` (source records), `0x14aa43510` (source lookup), `0x14ab80ab0` (particle start) are readable today. Job 101's answer is in `docs/anno117/engine/managers/ANNO117-OPTIMIZATION-MAP.md` §3.4.2 (c): type 0/1/2/3 handling, type-3 source records `run+0x60` and `CSoundInterfaceImpl` queue `[0x14746f0c8]+0x88` vtable `0x14571d4d0`, non-looped late drop >100 ms at `0x14aa3b005`, looped started once at activation / non-looped per loop, model `+0x6E` decrement at `0x14aa39409`; consumer of the sound interface command types remains UNKNOWN (obfuscated).

- Type-3 field reader body `0x14aa4bef0` (behind `0x142478b50`): tags/default application beyond the
  defaults proven in the factory/pool getter; **body not inspected**.
- Sound trigger/dispatcher `0x14aa34c70` (behind `0x142477260` via `0x142477610`): whether it queues the
  Wwise event directly or calls another dispatcher, one-shot vs `Looped` handling, repeated start per loop,
  use of `kind=8`, late-drop threshold (old lead 100 ms), missing sound source / node / bone resolution,
  and whether it uses `config+0x38` (the type-3 pointer set) — **all UNKNOWN**.
- Stop/end dispatchers: protected `0x14aa393d0` (behind `0x142477c00`; called by tick only for types 0-2),
  `0x14aa2f540` and `0x14aa429a0` (called at run end limit), `0x14aa2d250` (called on run removal), and
  `0x14aa3e430` (called on first tick when layer bit `0x800` is set): what they do to looped/one-shot
  type-3 sounds (e.g. old lead "looped stop with sequence") — **UNKNOWN**.
- All old analysed-build addresses (`0x14a8c2fb0` dispatcher, `0x14a8cb980` one-shot/late rule,
  `0x14a8cc5f0` looped start, `0x14a8cdcc0` stop, `0x14a8cf410` sound source, `0x14a8de940` reader) are
  >= `0x1478ed000`; they were not inspected and their installed-build equivalents are **UNKNOWN**.
- `run+0x60/+0x68` 24-byte-record vector and the render-engine call at `0x142476ec2` (purpose/sound-source
  link) — UNKNOWN. Whether hidden feedback actors/models suppress type-3 sequence sounds: **UNKNOWN** in this
  path; the documented hidden-actor waiting-sound rule (`0x143723b24`/`0x143c30f3d` in
  `feedback-actors-timing.md` §17) is a separate actor-controller path, not shown to gate type-3 elements.

## Anno 117: Wwise mixer — buses, volumes, RTPCs, distance and side (job 127, 2026-12-27, installed exe + shipped files)

**Boundary and exe.** All addresses are of the installed `Anno117.exe` (same build as job 128/129). Only code
below `0x1478ed000` was inspected. Every target at or above that boundary is listed under UNKNOWN and was not
read. The viewer is `rust/sound` (read-only here; line references are to that source as it stands on
2026-12-27).

### 1. Shipped 117 Wwise data, initialization and settings loader (PROVEN)

- **Bank format and version (shipped).** All 19 shipped 117 `.bnk` files are Wwise bank version **0xac (172)**
  (`BKHD+8`, e.g. Init `1355168291.bnk`). Init bank `data/sound/generatedsoundbanks/windows/1355168291.bnk`
  (21,859 B): chunks `BKHD 48`, `INIT 235`, `STMG 3823`, `HIRC 17693` (170 objects: 114 Bus type 8, 1
  Attenuation type 14, 11 type 16, 23 type 17, 18 type 18, 3 type 21), `ENVS 4`, `PLAT 8`. The `INIT` chunk is
  plugin-registration data only (strings `AkSilenceGenerator`, `AkParametricEQ`, `AkDelay`, `AkCompressor`,
  `AkPeakLimiter`, `AkMatrixReverb`, `AkRoomVerb`, `AkConvolutionReverb`, `AkMeter`, `MasteringSuite`,
  `AkAudioInput`, `AkMotion`), no mix values.
- **Banks loaded by settings/meta (shipped XML, job 129 cross-reference).** Asset 9899002
  `GlobalSoundbankConfiguration` (`assets.xml` line 72938) `RequiredSoundBanks/SoundBanks` names assets
  234859..36910; `audio_generated.xml` lines 651967-652044 give all five as `SoundBankLocalized=1`:
  `BNK_VO_MAIN` 1648518890 (GUID 234859), `BNK_MUS_MAIN` 2558193660 (234861), `BNK_VO_MURMUR` 4028561937
  (234867), `BNK_PREPARED` 3951764496 (32799), `BNK_NONPREPARED` 1412296107 (36910). Init `1355168291.bnk`
  is the bank of the mixing buses (114 Bus objects, section 2). Patch and language copies are in job 129.
- **Settings/meta assets.** `SessionSoundConfig` 9899004 (assets.xml line 73011): listener rule fields
  `ListenerPositionInterpolationValue 0.2`, `ListenerPositionInterpolationValue_WorldMap 0.2`,
  `ListenerPositionExponent 3`, `ListenerCameraHeightLow 6`, `ListenerCameraTransitionHeight 24`,
  `ListenerMaxHeight 30`; RTPC/state ids `DaytimeProgressRTPC 205105`, `DaylightPercentageRTPC 205111`,
  `DaytimePeriod_StateGroup` + mapping (asset 9899004 offsets +0x974/+0x988/+0x98C, sound.md earlier section).
  `MetaSoundConfig` 9899005 (line 74341): `MusicEvent 203678`, `EnvironmentEvent 37988`, `MoodEvent 37928`,
  `GlobalAudioTimerRTPC 214099`, `VoiceChatVolumeRtpc 32814`, screen state events `STScreenConfig`, region
  states `STRegionConfig`/`STRegionGroup 203339`, `STMinimizedGroup 216864`, `STMinimizedConfig`
  `Minimized 218228` / `NotMinimized 218229`. In `audio_generated.xml`, `StateGroup` asset 216864
  `st_window_minimized` has `<WwiseID>2820230474</WwiseID>`, `StateChoice` 218228 `A_minimized_true` ->
  `765829618`, 218229 `B_minimized_false` -> `2989689436`; these are the ids used in the Init bank curves/states
  below.
- **STMG (shipped Init bytes + plain loader).** The STMG payload was parsed with the layout of
  `rust/sound/src/bank.rs::Settings::read` (117: skip 2, f32 quietest, skip 8, then transition/state groups,
  switch groups, value list) and confirms: **quietest = -60 dB** (bytes `00 00 70 c2` at STMG+2), **61
  state-transition groups**, **74 game-parameter defaults** (parse consumes 3,819/3,823 bytes; 4 trailing zero
  bytes). The plain loader `0x145004590` is called from the bank parser `0x145002b00` at `0x145002de6`
  (`e8 a5 17 00 00`) and reads the chunk through `0x144ffd820`; it installs game-parameter defaults through
  `0x144fdf330` at `0x145004a5d` (`e8 ce a8 fd ff`) and `0x144fdf400` at `0x145004ae7` (`e8 14 a9 fd ff`), and
  switch/state tables through the other plain helpers seen in its body; its protected callees (section 8) are
  not inspected. The runtime quietest comparison is `0x14505fc60`: constant `0.0500000007` (`0x14632388c`,
  i.e. /20 for dB) -> dB-to-linear -> compares `f[0x146baa498] >= linear(f[node+0x88]) * f[node+0x10c]`
  (`0x14505fca5..0x14505fd3d`).
- **Volume constants in `audio_generated.xml` (game Audio template, not bus volume).** 2,358 `<MaxAttenuation>`
  tags in 2,358 Audio assets (17 values: 0x874, 20x679, 30x235, 170x196, 1000x104, 35x114, 100x26, ...);
  template reader `0x142a6b970` reads `IsLooping` -> +0x18, `Cluster` -> +0xe0, `ClusterRange` -> +0xe4,
  `ClusterCount` -> +0xe8, `ActivationRangeOffset` -> +0xec (`0x142a6bc6e`), `MaxAttenuation` -> +0xf0
  (`0x142a6bc9f`), `StopEvent` -> +0xf4, `ClusterEvent` -> +0xf8. `properties.xml` default is
  `MaxAttenuation -1`. Its consumer in the Wwise mixer was not found; it belongs to the game-side activation
  range (`ActivationRangeOffset`), not to a Wwise bus fader (consumer UNKNOWN, section 8).
- **Global volume sliders are global RTPCs, not bus constants.** Five CSoundEngine wrappers each call
  `0x144fc6a60` -> `0x144fca250` (RTPC command queue, 6 args: ID, value, game object -1, 0, curve 4, bypass 0):
  - `SetMasterBusVolume 0x142ff86e0`: `mov ecx,0B874E8A2h` at `0x142ff872e` (`b9 a2 e8 74 b8`), `[rsp+20]=4`
    (`0x142ff8723`), `r8=-1` (`0x142ff8733`), call `0x144fc6a60` at `0x142ff873a`, stores value at
    `[CSoundManager+0x108]` (`vmovss [rbx+108h],xmm6` at `0x142ff8853`, `c5 fa 11 b3 08 01 00 00`).
  - `SetMusicBusVolume 0x142ff88a0`: `mov ecx,245ACFF1h` at `0x142ff88ee`, call at `0x142ff88fa`, stores
    `+0x10c`.
  - `SetSFXBusVolume 0x142ff8a60`: `mov ecx,0D6E3E525h` at `0x142ff8aae`, call at `0x142ff8aba`, stores
    `+0x118`.
  - `SetUIBusVolume 0x142ff8c20`: `mov ecx,0AC949626h` at `0x142ff8c6e`, call at `0x142ff8c7a`, stores
    `+0x110`.
  - `SetVoiceBusVolume 0x142ff8de0`: `mov ecx,0AD94978Dh` at `0x142ff8e2e`, call at `0x142ff8e3a`, stores
    `+0x114`.
  These hashes are named in `1355168291.xml/json` `GameParameters`: `0xB874E8A2`=3094669474 `gp_volume_master`,
  `0x245ACFF1`=609931249 `gp_volume_music`, `0xD6E3E525`=3605259557 `gp_volume_sfx`,
  `0xAC949626`=2895418918 `gp_volume_ui`, `0xAD94978D`=2912196493 `gp_volume_vo`. Startup
  `rdgs::CSoundManager::RegisterGlobalSoundGameObjects 0x142ffa8e0` sends all five from the CSoundManager fields
  `+0x108/+0x10c/+0x110/+0x114/+0x118` (`0x142ffa914` `vmovss xmm1,[rcx+108h]`; calls `0x142ffa91c`,
  `0x142ffaa2e`, `0x142ffab3a`, `0x142ffac46`, `0x142ffad52`). Options callbacks pass `option * 100.0`
  (constant 100.0 at `0x146324498`): `0x14440b790` (master), `0x14440b900` (UI), `0x14440ba70` (music),
  `0x14440bbe0` (voice), `0x14440bd50` (SFX); e.g. `0x14440b790` calls `0x142ff86e0` with `farg2 * 100` at
  `0x14440b80f`/`0x14440b8af`. **STMG defaults:** master/music/ui/vo/sfx = **100**, ramp kind 1
  (`Rate`, up=down=100); `gp_volume_voice_chat` 4046020955 = 0.7. Value 0..100 is mapped by RTPC curves on the
  buses (section 2).

### 2. Buses in the 117 Init bank (shipped bytes; PROVEN)

- Format of HIRC type 8 in v0xac (`bank_172::bus`): `parent u32`; if parent==0 skip 4 (device shareset); one
  property list (`count u8`, property ids, one `f32` per id); `place` (u8 + byte + optional cone/points +
  optional 16-byte block + skip 10); `skip_bus(6,1)` (skip 10, `u32 lowered`, `18*lowered` bytes, effects byte,
  `1+6*effects` bytes, 1 extra byte); curves (u16 count, then parameter u32, skip 2, var drives, skip 4, scaling
  u8, points); states (skip changed list, groups with `group u32`, skip 5, states with added props). A replica
  of these steps consumed **all 114 Bus objects exactly to their last byte** in `1355168291.bnk` (object sizes
  41..519 B), so `bank_172::bus` matches the shipped layout.
- Statistics of the 114 buses: 47 have curves, 29 have state groups. Property ids used: `0x00` x4, `0x01` x1,
  `0x02` x2, `0x03` x3, `0x04` x11, `0x05` x1, `0x08` x10, `0x0a` x5, `0x0d` x1, `0x11` x1, `0x2b` x48 (always
  100.0; maps to ignored slot 28, priority-like). Curve parameters: 40x `3787491416` (Camera_Height_to_terrain),
  7x `3605259557` (gp_volume_sfx), 3x `764322276`, 2x each `587070286` (Camera_Height), `2912196493`
  (gp_volume_vo), `3094669474` (gp_volume_master), `4224002231`, 1x each `354635976`, `609931249`
  (gp_volume_music), `2895418918` (gp_volume_ui), `2013706579`, `3231709762`, `3339982403`, `3571975397`.
- Bus tree and volume examples (names from `1355168291.xml/json`):
  - `3803692087 Master Audio Bus` parent=0, props `0x2b:100`.
  - `2709433292 Muted_When_Minimized` parent Master: curve `par=3094669474` (gp_volume_master) on **prop 0x4**
    (BusVolume), scaling 2, points `(0,-1,6)(100,0,4)` (0 -> gain -1 = silence, 100 -> 0 dB); state group
    `2820230474` (`st_window_minimized`) state `765829618` (`A_minimized_true`) adds **prop 0x4 = -108 dB**.
  - `984691642 INGAME` parent Muted_When_Minimized: prop `0x5:2` (MakeupGain +2 dB); curve
    `par=3605259557` (gp_volume_sfx) prop 0x4 sc=2 `(0,-1,6)(100,0,4)`; curve `par=4224002231` prop 0xf
    (Transition) `(0,0,9)(1,0,4)`; state group `3799715075` (`st_screen`) lists 13 states at `0x4=-108` (loading,
    pause, title, bink, credits, ...).
  - `3991942870 MUSIC` parent Muted_When_Minimized: props `0x0:-6` (Volume -6 dB), `0x4:-1.5` (BusVolume),
    curves `par=609931249` (gp_volume_music) prop 0x4 sc=2 `(0,-1,6)(100,0,4)`, `par=2013706579` prop 0x4 sc=2,
    `par=3339982403` prop 0x0, `par=587070286` prop 0x0.
  - `1541719291 UX_2D`: props `0x2:10`, `0x4:-2`; curve `par=2895418918` (gp_volume_ui) prop 0x4 sc=2.
  - `1534528548 VO`: props `0x0:-3`, `0x2b:100`; curve `par=2912196493` (gp_volume_vo) prop 0x4; state group
    `3799715075` states `960620113,2182592203,2801058124` at `0x4=-108`; `3132327733 VO_commands` (parent
    `1701182122`) props `0x4:-16`, `0x2b:100`, curve gp_volume_vo prop 0x4 and two camera curves.
  - Other example: `1229948536 ENVIRONMENT` (parent INGAME) curve gp_volume_sfx prop 0x4 `(0,0,9)(100,0,4)`,
    state group `4042673479` (`st_gen_meta_mute`) state `3737012943` (`gen_meta_mute_on`) `0x4=-108`.
- gp_volume_ui/music/vo/sfx/master curves all have the same shape: value 0..100 -> BusVolume dB via scaling 2
  (gain -1..0 -> silence..0 dB), so the engine's 0..100 slider value is the gain domain; with the STMG default
  100 the five curves add 0 dB.
- **Engine semantics of the node slot array (PROVEN).** Every runtime parameter node (voice actor-mixer and
  bus) has 28 float slots at `node+0x88`. The 33-entry `int32` table at `0x1453b2de0` maps bank property id to
  slot (bytes `0x1453b2de0..0x1453b2e63`): 0..5 -> 0..5; 6,7 -> 28 (dropped); 8..28 -> 6..26; 29..31 -> 28;
  32 -> 27. Therefore
  | property | slot | offset in node |
  |---|---|---|
  | 0x00 Volume (dB) | 0 | +0x88 |
  | 0x01 Pitch | 1 | +0x8c |
  | 0x02 LPF | 2 | +0x90 |
  | 0x03 HPF | 3 | +0x94 |
  | 0x04 BusVolume (dB) | 4 | +0x98 |
  | 0x05 MakeupGain (dB) | 5 | +0x9c |
  | 0x08 | 6 | +0xa0 |
  | 0x0d (0x0D) OutputBusVolume (dB) | 11 | +0xb4 |
  | 0x0e | 12 | +0xb8 |
  | 0x0f | 13 | +0xbc |
  | 0x10 | 14 | +0xc0 |
  - Accumulation `0x145036830`: loops the node's property-id list `[node+0x80]` and adds each value into
    `slot[table[prop]]` (`f[t4] += f[prop]` at `0x1450369b6`, `f3 42 0f 11 34 86`); calls `0x1450351c0` at
    `0x1450369ea` for curves (each curve value from `0x144fd2a80` evaluated with the current game-parameter value
    from `0x144fde130` is added into the same slot, max over duplicate cache), and adds the node's state
    property tables (`w[prop]`/`f[value+4]` from `node+0x28.vt12/vt18`) into the same slots at
    `0x145036b30` (`f3 42 0f 11 34 86`). `0x145007e30` adds the node's state-group values in the same way
    (sound.md job 4a); live state deltas new-old are sent in dB through `0x14505e310`; own property changes of
    0..5 are sent by `0x145039540`.
  - Inheritance/fold in `0x145060810`: copies the parent parameter struct into `arg1+0x88` via
    `0x14505edd0(arg1+0x88, arg2)` at `0x14506089f`; zeroes the 28 slots at `0x145060947..`; **adds slot 4
    (BusVolume, +0x98) into slot 11 (+0xb4)** at `0x145060a7d..0x145060a98` (`movss xmm0,[rbx+98h]`,
    `addss xmm0,[rbx+0b4h]`, `movss [rbx+0b4h],xmm0`; bytes at `0x145060a8c` `f3 0f 58 83 b4 00 00 00`,
    store at `0x145060a98`); adds base list values `+0x260/+0x268/+0x26c/+0x270` to slots 0..3
    (`0x145060c94..0x145060cdc`); applies max-list updates (`+0xf8` count `+0x100`, entries 12 bytes)
    `f[arg1+0x88+4*slot] = max(value, slot)` at `0x145060c1d..0x145060c76`; calls `0x14505f560` at
    `0x145060ce4`. On a live property change, dispatcher `0x145061cc0` adds prop 4 into `+0xB4` at
    `0x145061e65..0x145061e72` (`addss xmm0,[rbx+0b4h]; movss [rbx+0b4h],xmm0`), or queues it under key
    `0x000D` into the `+0xf8` list when global `0x1472dfe08==1` and node `+0x130` bit 13 (`0x145061deb..`).
    So slot 11 `+0xb4` is the node's effective **output-bus volume in dB = BusVolume + OutputBusVolume**.
  - Two linear fade/gain factors in `0x14505f560`: `+0x108` = product of `f[list+0x250 + i*16 + 8]` (capped
    min(product,1)); `+0x10c` = product of `f[list+0x240 + i*24 + 0x10]` (capped 1); `0x14505f568..0x14505f672`.
  - **Voice gain (PROVEN):** `0x144ff0df0` (and `0x14502a080` for the 2D/other path) converts
    `f[voice_node+0x88]` dB to linear with the exp2 polynomial (`t = x*0.05`; `2^(t*log2(10)*2^23)` via constants
    `0.05` `0x14632388c`, `27866352` `0x1453a1858`, `1.06535322e9` `0x1453a185c`, cubic `0.325189769`,
    `0.0208057724`, `0.653043449` at `0x1453a1840..0x1453a1848`, range ±37) and multiplies by the two linear
    factors: `voice+0x10 = lin(slot0 dB) * [node+0x10c] * [node+0x108]`; `voice+0x14 = lin(slot0 dB) *
    [node+0x10c]`; identical formula at `0x14502a1c4/0x14502a250`. The same dB-to-linear of slot 0 times
    `+0x10c` is the quietest test in `0x14505fc60`.
  - **MakeupGain (PROVEN):** `0x14502d8b0` (called from the render loop `0x144fec5e0` at `0x144fec82c`)
    computes `t2 = f[node+0x264] + f[node+0x9C]` (`movss xmm4,[rcx+264h]` at `0x14502d8be`,
    `addss xmm4,[rcx+9Ch]` at `0x14502d8c6`), converts dB->linear, multiplies by a 2D/3D factor from
    `[voice+0xe8]+0x10`, and writes the result to `voice+0x170/+0x174`; this value is passed as `farg3` into
    the second `0x14506b950` call at `0x144fec839`.
    (Confirmed 2026-12-28 by raw re-read of `0x14502d8b0`, `0x14506b950`, `0x144fec5e0`; the object is the list-730
    active-node runtime object, not a voice only — the bus node reaches the same reader, see "Anno 117: does the make-up gain of a bus reach the sound?".)
  - **Output-bus volume applied (PROVEN):** in `0x14506b950` (per voice/per listener copy)
    `movss xmm0,[rsi+0B4h]` at `0x14506bafc` (rsi = `[voice+8]` parameter node) is converted dB->linear
    (cache compare +0x218/+0x214) and multiplied into the 3D/listener gain `xmm7` at `0x14506bc4b`
    (`mulss xmm0,xmm7`); briefly, the voice's slot 11 (BusVolume+OutputBusVolume) is a linear gain factor on the
    listener path. The same function also copies slots at `[rsi+0xBC]` -> listener `+0x198`,
    `[rsi+0xB8]` -> `+0x19C`, and dB->linear(`[rsi+0xC0]`) -> listener `+0x1A0` (`0x14506bc58..0x14506bd11`);
    listener `+0x198/+0x19C/+0x1A0` are merged in `0x14506e380` with the distance side values
    `max(f[+0x1A4],f[+0x198])`, `max(f[+0x1A8],f[+0x19C])`, `f[+0x1AC]*f[+0x1A0]` (`maxss` at `0x14506e48a`,
    `0x14506e492`, `mulss` at `0x14506e49a`) into targets `+0xC8/+0xD4/+0xE0` with dirty bits `+0xCC/+0xD8/+0xE4`
    (`0x14506e4f5`, bytes `80 88 cc 00 00 00 01`).
  - Bus output pass: `0x144fec130` selects global nodes of type 45/17 and calls `0x1450675d0` -> effect/gain
    chain `0x1450657c0` (record `+0xC0` with +4/+8 current/target LPF, +0x10/+0x14 HPF, +0x1C/+0x20 gain, flags
    +0xC/+0x18/+0x24; sound.md job 33). Bus filters use property 2/3 of buses and their curves through the same
    slot table.
- **Viewer status for buses (important: plan line "bus volumes are not applied for 117" is outdated).**
  `rust/sound/src/bank_172.rs` already reads Bus objects (lines 105, 122-132) with all 114 shipped Init buses
  matching; `tree.rs::buses` follows `What::Bus` parent chains and `voice()` adds
  `VOLUMES_OF_BUS = [Volume, BusVolume, MakeupGain, OutputBusVolume]` of every bus, bus curves with drives
  Volume (0,4,5,0x0d) and bus states from `told.states` (lines 376-392, 432-451). That matches the proven engine
  slots 0,4,5,11 (with slot4 folded into slot11) and additive dB state semantics up to rounding and ordering.
  Remaining gaps: viewer only supplies region/daytime state groups (`around.rs`); it never supplies the 61
  state groups in STMG, in particular `st_window_minimized` 2820230474 (`A_minimized_true` 765829618: -108 dB
  on 2709433292, the parent of every bus), `st_screen` 3799715075 (INGAME and children muted -108 dB in
  loading/pause/title/... states), `st_gen_meta_mute` 4042673479 (3737012943: -108 dB on 1229948536); it
  leaves out the bus props `0x08`/`0x0a` (sends to echo buses, see "What one hears") and bus curve properties other
  than volume and the filters; and it applies
  STMG defaults (100 = 0 dB) instead of live option RTPC values (gp_volume_master/music/sfx/ui/vo from
  `0x14440b790..`).

### 3. RTPC curves, parameter mapping and built-in values (PROVEN where cited)

- **Curve shapes and scaling:** the evaluator is `0x144fd2a80` (and `0x144feba10` adds a property curve result;
  sound.md job 33 and `rust/sound/src/curves.rs` document the same nine shapes, scaling 2 = decibels, 117's
  silence = -127 * 6.0206 = -764.6 dB). In the node accumulator `0x145036830`/`0x1450351c0`, each curve value is
  added into the property slot from `0x1453b2de0`; states are added as well. `0x1450351c0` resolves the current
  game-parameter value through `0x144fde130` (recursive resolver: looks up the parameter entry, follows its
  parent at `+0x20` and evaluates a parent RTPC curve with `0x144fd2a80` at `0x144fde266`), evaluates the curve
  with `0x144fd2a80` (`0x1450353f4`), and stores running value per evaluator entry (`+0x30/+0x34` last/current,
  `+0x38/+0x3c` result).
- **STMG built-in game parameters:** 74 defaults parsed; builtin tag values: `1240670792` (builtin=1, distance;
  default 0, ramp 0), `1437246667` (builtin=2, azimuth; default 0, ramp 1 up=down=180), `2530703640` and
  `3073745436` (builtin=3, default 0, ramp 0), `900629543` (builtin=7, default 0, ramp 1 up=down=5). Viewer
  `ear.rs` recognises only builtin 1 and 2 (`built_in::DISTANCE/AZIMUTH`) and computes 3D Euclidean distance and
  planar azimuth (right vector = `[-ahead.z,0,ahead.x]`, `atan2(dot(rel,right), dot(rel,ahead))` degrees), which
  agrees with the engine azimuth formula `0x144fda660` (right/up/forward rows +0x3C/+0x48/+0x54; sound.md job
  4e). Builtin 3/7 are not consumed by the viewer (UNKNOWN meaning in engine; likely listener motion, no curve
  uses them in shipped data).
- **Global RTPCs sent by the camera:** `0x142d0e130` sends height/above-ground/ear-height/ear-above/angle
  `0x22fdfb4e`, `0xd4b11d9c`, `0xe1c08858`, `0xdc6901a9`, `0x822758a5`, `0x713b5000` through
  `ChangeRTPCGlobal 0x1445a5090`, plus three motion values `0x22354579`, `0xf8d8a8cc`, `0x400da102` (already
  in sound.md); `0x142d0d870` sends a global RTPC read from SessionSoundConfig+0x940 (`0x142a149d0`->+0x10)
  with value a ratio out of `0x140a9be80()` fields +0xec/+0xf0 (function at 0x142d0d936 `vdivss xmm6,xmm2,
  [rax+0xF0]`) when the difference exceeds 1e-6. Viewer implements the six camera/ear values and daytime
  RTPCs; the motion and ratio RTPCs default to 0 in the viewer.
- **Parameter values:** defaults come from STMG (section 1); game code sets them through
  `ChangeRTPCGlobal 0x1445a5090` / `ChangeRTPCValue 0x1445a4ee0` -> `0x144fc6a60` queue; per-object RTPC
  curves are summed/evaluated in each node's slot (section 2). Viewer: `bank_172::drives` maps 0/4/5/0xd -> Volume, 1 -> Pitch, 2/3/0xe/0xf -> the filters,
  0x37 -> Transition; the rest (MIDI 0x21/0x22 and so on) is Drives::Other and left out.

### 4. Distance attenuation and side/panning (PROVEN core; spatialization details partial UNKNOWN)

- **Shipped Attenuation objects (bank v0xac):** type 14 has 24 uses (`BY_DISTANCE = 24` in `bank_172.rs`),
  optional cone (flag bit0, 20 bytes), then `u8 count` of curves. `bank_172::attenuation` takes the first-use
  byte to pick the volume curve (use 0); it skips the cone. Engine: attenuation curve set is read by
  `0x144fdad80(obj, use)` inside `0x144fd5b40` (e.g. uses 9,10,11,17,18 at `0x144fd5ce4..0x144fd5d2c`; filter
  uses 3/4 at `0x144fd5c37`/`0x144fd5c62`; sound.md job 33). Use 0 is the sound's own distance gain; use 3 LPF,
  use 4 HPF; the remaining uses (spread/focus/obstruction/occlusion/etc) are UNKNOWN by name.
- **Distance and per-listener update (PROVEN addresses/formulas):** the per-voice 3D context keeps a vector of
  `0x88`-byte entries at `voice_node+0x1A8` (count at +0x1B0). `0x144fda930(arg1=voice_node, arg2=&vector)` is
  called from `0x144ff0df0` at `0x144ff0f60` and `0x14502a080` at `0x14502a270`; if
  `0x145042e80(arg1)` (`[arg1+0x1e0] != 0`) it takes the path at `0x144fda980..0x144fdaa02`:
  `t1=1-[e+0x4c]/100`, `t2=1-[e+0x48]/100`, `t3=1-[e+0x54]/100`,
  `t4=t2^2/([e+0x30]/[0x1472dfef4]+1)*t3^2`, `t5=1-[e+0x50]/100`,
  `[e+0x40]=[e+0x44]=t4*t5^2`, `[e+0x3c]=t1^2*t4*t5^2`; otherwise `0x144fd6ae0(arg1,arg2)`.
  `0x144fd6ae0` iterates the 0x88 entries (stride 136): `t2 = f[e+0x30] / v2` (v2 = maxdist from
  `voice_node+0x188` if `+0x198 & 0x40`, else 1), evaluates two curve pointers `s_f8`/`s_f0` through
  `0x144fd2a80` into `[e+0x40]`/`[e+0x44]`, optionally writes `[e+0x78] = clamp((f[e+0x34]-
  f[voice_node+0x18])/(f[voice_node+0x1c]-f[voice_node+0x18]),0,1)` (`0x144fd7071`, bytes
  `f3 0f 11 43 78`) and multiplies `[e+0x3c]` by dB->linear(`v64 * f[voice_node+0x18c] * 0.05`).
- **Distance curves and listener values (PROVEN surface):** `0x144fd8220` -> `0x144fd5b40(voice_node,
  arg2, listener_obj)` (called from `0x14506b950` at `0x14506c303` when `[listener+8]` non-zero and observer
  mode allows) looks up attenuation curves (`0x144fdad80`), evaluates distance ratio
  `t4 = f[entry+0x30] / v2` through `0x144fd2a80` at `0x144fd6001..0x144fd6042`, checks curves in the `0x27x`
  index table of the attenuation object, and writes the listener object's **distance-side LPF `+0x1A4`**
  (`0x144fd6a96` bytes `f3 45 0f 11 b0 a4 01 00 00`), **HPF `+0x1A8`**, **gain `+0x1AC`**
  (`0x144fd6ab1/0x144fd6ac2`), and an entry gain `+0x7C` at `0x144fd67de` (`f3 44 0f 11 53 7c`). In
  `0x14506e380` these are merged with the node-side values by max for the filters and multiplication for the
  gain (section 2); result goes to the filter/gain record `+0xC8/+0xD4/+0xE0` and to `0x14506d990`.
- **The pair at `+0x78`/`+0x7C` is NOT left and right (corrected 2026-12-27, PROVEN).** `0x14506d990` multiplies a pair of gains with
  `[rdx+78h]` and `[rdx+7Ch]` (`0x14506dbc5`, `0x14506dbde`). There `rdx` is a connection of a sound to a bus, a record of `0x118` bytes
  (`imul rcx,rcx,118h` at `0x14506e4a2`), not one of the `0x88`-byte entries by distance; so `+0x78`/`+0x7C` of those entries, written by
  `0x144fd6ae0` and `0x144fd5b40`, are other fields. There is one pair for each connection, however many channels it has
  (`0x14506e555`, `0x14506e55b`), made of `[v]*[v+8]` and `[v+4]*[v+0Ch]` of the sound (`0x14506e44a` to `0x14506e485`), and the second of
  the pair is set to 0 for a sound in state 17 with something left to end (`0x14506e58a`). INFERRED from this: the gain at the beginning and
  at the end of the block, as `mixer.rs` does it too. The sides must lie in the two pointers of the connection, `+0x100` and `+0x108`, handed on
  beside the pair (`0x14506dbeb`, `0x14506dbf7`); who fills them is UNKNOWN.
- **Viewer status (PROVEN by source read).**
  - **No sides:** `rust/sound/src/mixer.rs` gives both channels the same gain, so every sound is in the middle; the azimuth acts only through
    curves that follow it.
  - **Distance:** loudness (use 0) and the two filters (uses 3 and 4, `Filter::Far`) are applied. Left out: the cone, the sends by
    distance, `MaxAttenuation`. The constant `GAIN = 6.0` dB (`rules_117.rs`) is ours and the same for all sounds.
  - **Housekeeping:** `curves.rs::SILENT` is still `-4096.0` for both games (117 engine silence is
    `-127*6.0206 = -764.6`, already tracked in `hand-written-values.md`); the filters are wired in
    (`mixer.rs` runs `filter::Chain`).

### What one hears against the game (compared with `rust/sound` and the shipped banks, 2026-12-27)

- **Loudness between sounds: no difference found.** Volumes of the nodes, the buses, their curves and the states of region and daytime are all added
  as in section 2. The states not told (`st_screen`, minimised, muted) mute whole screens and change nothing between sounds. The sliders stand
  at 100.
- **Distance: loudness and dullness as the files say** (uses 0, 3, 4).
- **Side: built for Anno 1800 since (57.5); missing for Anno 117.** Of 597 nodes in the banks of effects and of English voices that say themselves where they play, 545 have
  mode 1 (170) or 2 (375), 24 have mode 0 and 28 are flat; nearly all other sounds take it from above. (Corrected: 0 is at the object, 1 beside it, 2 beside
  the ear, PROVEN in 57.5; built for Anno 1800 there.) In the game a sound at the edge of the picture comes from that side, here from the middle.
- **Echo: missing.** The bus props `0x08` and `0x0a` are the loudness of the first and third send to an echo bus: PROVEN by the files, all 10 buses with
  `0x08` name a bus in the first of four places, all 5 with `0x0a` in the third, and no other. The sends, by bus:

  | From | To | dB |
  |---|---|---|
  | rain, wind | `FX_REV_EXT_PARK` | none written |
  | groups of buildings | `FX_REV_EXT_PARK` | -6 |
  | rocks of the volcano | `FX_REV_EXT_PARK` | -10 |
  | units, fights included | `FX_REV_EXT_PARK` | -12 |
  | incidents | `FX_REV_EXT_PARK` | -16 |
  | feedback of people | `FX_REV_DEFAULT` | -10 |
  | moods, spots | `FX_REV_DEFAULT` | -6 to -10 |
  | murmur of a crowd | `FX_REV_DEFAULT` | -18 |
  | buildings | `FX_REV_DEFAULT` | -20 |
  | ships | `FX_REV_DEFAULT` | -21 |

  So ours sounds drier: clearly for falling rocks and fights, hardly for single buildings and ships. How loud the echo itself is stands in the
  settings of the plug-ins (RoomVerb, convolution), not decoded.
- **Effects on buses: small.** The equalizer of the topmost bus names -3 dB at 8 and 10 kHz and -4 dB at 6 kHz; which of its bands are on is
  not proven. The equalizers of `INGAME`, `UNITS` and `env_location` have no band that lifts or lowers (one of `INGAME` names +1 dB at
  20 kHz). The compressor of the murmur evens a crowd out (from -4 dB on, 2:1). The peak limiter at -24 dB hangs on the bus `Meter`, whose
  own volume is -96 dB: nobody hears it. The `Mastering Suite` of the device is not decoded.

### 5. Shipped checks done

- Init bank `1355168291.bnk` HIRC: all 170 objects walked; 114 type 8 bus objects reproduced to exact end with
  `bank_172::bus` layout; 114 bus names resolved from `1355168291.xml/json`; curve/state statistics as in §2.
- STMG parsed to 74 values and -60 dB quietest; identified gp_volume_master/music/sfx/ui/vo/voice_chat ids and
  their defaults/ramps; `st_window_minimized`, `st_screen`, `st_gen_meta_mute` names and Wwise ids confirmed
  from `audio_generated.xml`/`1355168291.json`.
- `audio_generated.xml`: the five required SoundBank assets (lines 651967-652044; all `SoundBankLocalized=1`)
  and their GUID/name/WwiseID resolved; 2,358 `MaxAttenuation` values counted in `audio_generated.xml`.
- No viewer run was made here (DeepSeek read-only for code); viewer statements are source-line citations.

### 6. UNKNOWN / not inspected

- **Protected `>= 0x1478ed000` (not inspected):** `CSoundManager` constructor `0x14e1e4f60` (initial values of
  fields `+0x108/+0x10c/+0x110/+0x114/+0x118` before options load), `rdse::CSoundEngine::SetListenerPosition`
  `0x15221d440`, `PlaySoundEffect 0x1521ffec0`, `StopSound 0x152201830`, `SetState 0x15221af80`, `SetSwitch
  0x15221c0f0`, `HandleWwiseCallbacks 0x152223460`, `UnregisterGameObject 0x15220a860`, `SetCameraPosition`'s
  target `0x155fabf10` (via `0x144fc68d0`), STMG protected callees (`0x155fa1fb0`, `0x155faa4a0`,
  `0x155fa5c90`, `0x155fad390`), and Wwise bank/media callbacks already listed in job 129 (some addresses are
  of the old build; the installed-build ones in the calls above are >= boundary).
- **Bus output pass:** the exact writer that turns a bus node's slots (0 Volume, 5 MakeupGain) into the gain
  record read by `0x1450657c0` (`+0x1C/+0x20`) was not followed line by line; the voice-node/player path
  proven in §2 covers slot 0, 4, 5, 11. properties 14/15/16 map to slots 12/13/14 (+0xB8/+0xBC/+0xC0) and `0x14506b950` copies
  them into listener `+0x198/+0x19C/+0x1A0`, but their bank-level names beyond the slot table are not proven
  here.
  **WRONG, 2026-12-28 (job 90):** `+0x1C/+0x20` at `0x1450657c0` are not a gain ramp but the HPF biquad
  coefficients b2/a1 (`0x145068320..0x14506834b`: `f[rec+0x1C]=t14`, `f[rec+0x20]=(1-f4^2)*t14*-2`). The
  MakeupGain writer is not in `0x1450657c0` at all; it is `0x14502d8b0` → `0x14506b950` connection target gain,
  see "Anno 117: does the make-up gain of a bus reach the sound? (job 90)".
- **Spatialization:** the complete formula from listener azimuth/elevation, spread/focus/cone and the 24-use
  attenuation set to the 0x88-entry fields (`+0x30`, `+0x34`, `+0x48..+0x54`, `+0x78`, `+0x7C`, output
  `+0x3c/+0x40/+0x44`) is only partly decoded; which curve-use indices feed `s_f8`/`s_f0` in `0x144fd6ae0`
  and the `+0x27x` fields in `0x144fd5b40`, and the meaning of table `0x1472dfef4`, are UNKNOWN.
- **Game-side Audio template fields:** consumer of `MaxAttenuation` (+0xF0), `ActivationRangeOffset` (+0xEC),
  `Cluster*` (+0xE0..+0xE8), `StopEvent` (+0xF4), `ClusterEvent` (+0xF8) in the sound/mixer runtime is not
  traced; only the template reader `0x142a6b970` and shipped counts are proven.
- **Game-parameter builtins 3 and 7** (`2530703640`, `3073745436`, `900629543`) have no named consumer in the
  plain code inspected; likely listener-motion RTPCs (compare the three `0x142d0e130` motion sends), not
  confirmed.
- 4 trailing zero bytes of STMG (3,823-byte payload parsed to 3,819 by the `Settings::read` layout) have no
  read site in `bank.rs`; significance UNKNOWN (zero, no effect observed).

## Anno 1800: Wwise mixer — buses, volumes, RTPCs, distance and side (job 35, 2026-12-27, installed exe + shipped files)

**Boundary and exe.** All Anno 1800 addresses are of the installed
`C:\Program Files (x86)\Steam\steamapps\common\Anno 1800\Bin\Win64\Anno1800.exe`, SHA-256
`C323FD6BE31BEF2CFD30A80CC6585818BA01E99799DC48E47862AB5A150DA1E7`, byte-identical to `tools\Anno1800.exe`
(430,808,600 bytes). Anno 1800 has no protected-code boundary; all addresses below were read and byte-checked in this
file. No Anno 117 value is used for 1800. The viewer is `rust/sound` as it stands on 2026-12-27 (read-only here; line
references are to that source). No viewer run was made for this job.

### 1. Shipped 1800 Wwise data, Init bank and STMG (PROVEN)

- **Banks and Init bank (shipped).** The archives list 59 `.bnk` files: 51 in
  `data/sound/generatedsoundbanks/windows/` and 8 in `de_de/`, `en_us/`, `fr_fr/`, `ru_ru/` (two banks each:
  1648518890, 4028561937). `soundbanksinfo.json` is 97,994,431 bytes (`SchemaVersion 12`, `SoundbankVersion 135`).
  Three root files are older builds (`init.bnk` v0x84 42,534 B, `1394120207.bnk` v0x84 169,274 B, `2687330899.bnk`
  v0x86 474,870 B); the audio loader uses the bank named `Init`, **`1355168291.bnk`** (49,100 B, v0x87):
  chunks `BKHD` at 0 size 32 (version `0x87`, bank id `1355168291`), `INIT` at 40 size 268, `STMG` at 316 size
  14,570, `HIRC` at 14894 size 34,002, `ENVS` at 48904 size 168, `PLAT` at 49080 size 12. `1355168291.xml` (16,701 B)
  and `.json` (21,610 B) name the bank's 6 `IncludedAuxBusses` and the 13 game parameters / 9 state groups it
  includes; the companion `1355168291.txt` (110,648 B) holds the full name tables: 152 switch groups (lines 1-153),
  their switches (154-461), 52 state groups (462-515), 254 states (516-770), 14 game parameters (943-957), 216 audio
  buses (962-1179), 6 auxiliary buses (1180-1187), 27 effect plug-ins (1188-1215). **[Job 271, 2026-12-31: WRONG count/old list: live Init bank has 26 Fx objects (10 FxShareSet + 16 FxCustom) + 6 AuxBus; across 52 live v0x87 banks 245 Fx: target Delay 1 (2180422931), PEQ 59, RoomVerb 3; old 27/plug-in list mixes 117/stale init; see Job 271 at end.]**
- **HIRC of the Init bank (shipped).** 423 objects: 170 type 1 (`State` — state value bundles), 216 type 8 (`Bus`),
  1 type 14 (`Attenuation`, id 820374732), 10 type 16, 16 type 17, 6 type 18, 2 type 19, 2 type 21. The 216 buses
  all parse to their last byte with the `bank_135::bus` layout (see §2); 170 state bundles are type 1 with
  `{u16 count, u16 prop ids[count], f32 values[count]}` (checked on all 170; e.g. bundle 698596086 has prop
  `0x05 = -108`, bundle 142326930 `0x05 = -96`, bundles 474476315 / 155012157 `0x02 = 400` / `800`).
- **STMG payload (file offset 324, 14,570 B) and its loader `0x144a0d7a0` (1579 B; called at `0x144a0beb1` in
  `0x144a0bb20`).** Bytes `00 00 48 c2` = f32 **quietest -50.0 dB**; next `00 02` = u16 **512**, `e8 03` = u16
  **1000** (the loader reads the f32 at `0x144a0d7e1` and passes it to `0x1449f05c0` (jmp `0x15980a050`) at
  `0x144a0d7f2`, then reads two u16 at `0x144a0d807` and `0x144a0d82c` and passes them to `0x1449ef210` (jmp
  `0x159808d30`) at `0x144a0d817` and `0x1449ef1c0` at `0x144a0d83c`; the frames of those three external setters
  were not followed, so their names beyond quietest/max-voice-like counters are **UNKNOWN**). Then `34 00 00 00` =
  **52 state-transition groups** (read at `0x144a0d85a`; each record: group u32 at `0x144a0d8a6`, one u32 at
  `0x144a0d8c1`, change count u32 at `0x144a0d91a`, then change entries of 12 bytes read at
  `0x144a0d956..0x144a0d98e`; group lookup `0x144a07e10` at `0x144a0d8db`, field set `0x144a08e00` at
  `0x144a0d8ff`, transition entry `0x144a07fe0` at `0x144a0d9ae`). Only groups 429095583 (2 changes), 220323992 (4),
  2868148442 (2), 3799715075 (23) have changes; all others 0. Next **152 switch groups bound to game parameters**
  (count read at `0x144a0d9ed`; loop from `0x144a0da10` reads group/parameter/byte/steps at
  `0x144a0da2a..0x144a0da84` and stores through `0x144a24ed0` at `0x144a0dad8`; each: group u32, parameter u32, u8 0,
  step count u32, steps `{f32 x, u32 switch, u32 zero}`). All 152 group
  ids match the 152 switch groups of `1355168291.txt` (exact set). Next **278 game-parameter defaults** (count at
  `0x144a0db29`; each 21 bytes: id u32, value f32, ramp kind u32, up f32, down f32, builtin u8; saved by
  `0x144a21620` at `0x144a0dba6`, ramp by `0x144a22140` at `0x144a0dc12`, built-in list by `0x144a1d0f0` at
  `0x144a0dc41`). The loader consumes 14,566 of 14,570 bytes; 4 trailing zero bytes are not read (**UNKNOWN**,
  likely padding, no effect).
- **Quietest threshold (PROVEN).** STMG's -50 dB enters through `0x1449f05c0` (jmp `0x15980a050`). The runtime
  test `0x1449f4830` computes `v1 = db_to_linear(f[voice_obj+0x60])` (see §2 polynomial) and returns
  `f[0x145e5d370] >= v1 * f[voice_obj+0xc8]`; a voice is silent when true. The companion setter `0x1449f04a0`
  accepts only `-96.3 <= dB <= 0` (`-96.3000031` at `0x144f6f0a0`), stores the dB at `0x145e5d374` and the linear
  threshold at `0x145e5d370` (`max(db_to_linear(dB), 10^(dB*0.05))`, constants same as §2).
- **Notable STMG defaults in 1800 (shipped bytes).** `Menu_Volume_Master` 1322396954 = **100**, ramp kind 0;
  `Menu_Volume_Music` 3299253673 = 100 (0); `Menu_Volume_SFX` 1363744781 = 100 (0); `Menu_Volume_UI` 3289179582 =
  100 (0); `Menu_Volume_VO` 3305957125 = 100 (0). `gp_day_light_percentage` 623618941 = 1, ramp 1 (0.2/0.2);
  `gp_festival_music_volume` 1294525760 = -60, ramp 2 (4/3); `gp_ui_notif_ani_volume` 3231709762 = -48, ramp 1
  (10/5); `gp_voice_vol` 3571975397 = -50, ramp 2 (0.5/5); `Camera_Height` 587070286 = 0, ramp 1 (80/80);
  `Camera_Height_01` 3568377244 = 0; `Camera_Height_to_terrain` 3787491416 = 0; `Listener_Height_to_terrain`
  2183616677 = 50; 3697869225 = 50; 1899712512 = 0. Built-ins: 1240670792 = builtin 1 (0, ramp 0), 1437246667 =
  builtin 2 (0, ramp 0), 2141048674 and 2530703640 = builtin 3 (0, ramp 0), 900629543 = builtin 7 (0, ramp 1 5/5).
  `Productivity` 4245494245 = 0, ramp 0; `ES1_coastline_cliff` 334204036 = 0, ramp 2 (0.5/3);
  `gp_sfx_env_weather_rain` 239104670 = 0, ramp 0. (Names from `assets.xml`: Productivity asset 9818519 →
  4245494245; ES1_coastline_cliff GameParameter 9818615 and SwitchGroup 247002 → 334204036; gp_sfx_env_weather_rain
  9818744 → 239104670; SW_rain SwitchGroup 323625776; SW_productivity SwitchGroup 206382.)
- **Global RTPC wrappers and option callbacks (PROVEN).** The five Anno 1800 volume calls are not named
  `gp_volume_*`; they drive the five `Menu_Volume_*` RTPCs through one queue wrapper:
  - `SetMasterBusVolume 0x144020760`: `b9 1a 2d d2 4e` at `0x144020797` = `0x4ED22D1A` = **1322396954**; call
    `0x1449efd00` at `0x1440207a0` (`e8 5b f5 9c 00`).
  - `SetMusicBusVolume 0x144020960`: `b9 a9 9d a6 c4` at `0x144020997` = **3299253673**; call at `0x1440209a0`.
  - `SetSFXBusVolume 0x144020b60`: `b9 0d 18 49 51` at `0x144020b97` = **1363744781**; call at `0x144020ba0`.
  - `SetUIBusVolume 0x144020d60`: `b9 be e5 0c c4` at `0x144020d97` = **3289179582**; call at `0x144020da0`.
  - `SetVoiceBusVolume 0x144020f60`: `b9 05 e7 0c c5` at `0x144020f97` = **3305957125**; call at `0x144020fa0`.
  Each checks `b[arg1+8]!=0` (sound engine running) and calls `0x1449efd00(id, value, -1, 0, 4, 0)`; on failure it
  logs the matching `Changing ... Volume using Set...BusVolume() failed!` string (0x1454999c0, 0x145499958,
  0x145499760, 0x1454996f8, 0x145499810) and returns 0. `0x1449efd00` jumps to `0x1449f1c40`, which stores the
  command at `[0x1462b82c8]`: `+0xc` id, `+0x10` value, `+4` game object (**-1** = global), `+0x14` 0, `+0x18` 4
  (curve shape, linear), `+0x1c` 0, `+0x20` 0 (`0x1449f1cbd..0x1449f1ce0`). `ChangeRTPCGlobal 0x144020180` uses
  the same queue call at `0x1440201c2` with `(id, value, -1, 0, 4, 0)`; `ChangeRTPCValue` lives at `0x14401ff80`
  and `0x144022ab0`.
  - **Options callbacks:** 0x1403f1e90 (master, call site 0x1417e917c), 0x1403f1f90 (music, 0x1417ecc83),
    0x1403f1f10 (UI, 0x1417ebfd5), 0x1403f2010 (voice, 0x1417ebf11), 0x1403f2090 (SFX, 0x1417ea7fb), all inside
    the options/UI builder `0x1417e8900`. Each receives a normalized float `farg2`, calls the matching `Set*` with
    **`farg2 * 100.0`** (constant `100.0` at `0x14550dde8`), and on success rounds (`0x14499c6a4`) and stores the
    integer 0..100 into the settings object `[0x1462bc270]` at `+0x14c` (master), `+0x150` (music), `+0x154` (UI),
    `+0x158` (voice), `+0x15c` (SFX).
  - **Startup/apply:** `rdgs::CSoundManager::RegisterGlobalSoundGameObjects 0x14076de10` reads those five ints
    (`+0x14c/+0x150/+0x154/+0x158/+0x15c`) and calls `SetMasterBusVolume` (0x14076de71), `SetMusicBusVolume`
    (0x14076e022), `SetUIBusVolume` (0x14076e1c4), `SetVoiceBusVolume` (0x14076e36c) and, for SFX, wrapper
    `0x14076c2e0` (0x14076e505 → 0x144020b60). Failure logs `SoundManager FAILED to set initial Master/Music/UI/Voice/
    SFX Volume` (0x1450c95a0, 0x1450c9570, 0x1450c9540, 0x1450c9698, 0x1450c9668). `0x14076e7d0` resets all five to
    100 (calls at 0x14076e800/843/87d/8b3/8f2, callers 0x14249ab40, 0x1425cb1d0). Script/console setters
    `rdgs::CScriptGame::SetMasterVolume 0x1415f7910` / `SetMusicVolume 0x1415f75e0` call `0x14076c220` /
    `0x14076c280`, which pass the value **without** ×100 (0..100), and log `Could not set ... Volume from Console
    command!` (0x1451821b0, 0x145182270).

### 2. Buses, node slots and gains (PROVEN unless marked)

- **The 216 Init-bank buses (shipped).** Two roots: `Master Audio Bus` 3803692087 and `Master Secondary Bus`
  805203703 (both parent 0, same device/shareset id 3859886410). 216 of 216 have names in `1355168291.txt`.
  76 buses carry curves, 40 carry state groups. State groups used by buses (number of buses with a state entry):
  3349761223 `ST_region` 16, 3799715075 `ST_screen` 18, 2178957281 `ST_in_promo_popup` 2, 2235834131 `ST_mus_type`
  3, 2820230474 `ST_window_minimized` 1, 220323992 `st_daytime_period` 3, 429095583 `st_aui_game_speed` 6,
  1118841078 `sound_system` 1, 1432334847 `sf_aui_gen_meta_mute` 7. Own bus property rows (id: buses): `0x00`
  Volume 7, `0x02` Pitch 4, `0x03` LPF 27, `0x04` HPF 19, `0x05` BusVolume 108, `0x0E` 204, `0x13` 15, `0x14` 1,
  `0x15` 1, `0x1B`/`0x1C`/`0x1D`/`0x20` each 216. Curve drive indices (bit numbers, see below): 0:28, 3:18, 4:11,
  5:47, 39:4, 40:1, 41:2, 44:2, 45:2 (115 curves).
  - **Chain and examples:** `Master Audio Bus 3803692087` → `Muted_When_Minimized 2709433292` (prop-free; curve
    parameter 1322396954 (Menu_Volume_Master), drive 5 (BusVolume), scaling 2, points `(0,-1,6)(100,0,4)`; state
    group 2820230474 state 765829618 → bundle 698596086 prop `0x05 = -108`) → `PREMASTER 3090939626` (BusVolume
    +10) → `INGAME 984691642` (BusVolume +4) → `SFX 393239870` (BusVolume **+19**; curves gp_volume_sfx
    1363744781 dr5 sc2 `(0,-1,7)(100,0,4)` and Camera_Height_to_terrain 3787491416 dr5 sc2
    `(0,-0.20567,9)(9,-0.20567,4)(47,0,9)(200,0,4)`; states ST_screen/ST_aui_game_speed (Pitch +400/+800 cents on
    SFX via bundle 474476315/155012157)/sf_aui_gen_meta_mute (-108 on bundle 231051797)), `Buildings 1213198520`
    (HPF `0x04=10`, no BusVolume; 4 curves: dr41 dr4 dr0 dr3; states ST_screen in_meta/in_newspaper → -96 bundles),
    `Animals 949388280` (LPF `0x03=10`, BusVolume +10, prop `0x15=-13`, curves dr41/dr3), `Combat 2764240573`
    (BusVolume -13, curves dr44/dr0/dr45); `MUSIC 3991942870` under INGAME (BusVolume -8; gp_volume_music
    3299253673 dr5 sc2 `(0,-1,1)(100,0,4)`; states ST_screen, ST_in_promo_popup, sf_aui_gen_meta_mute);
    `VO 1534528548` directly under PREMASTER (BusVolume -10; Camera_Height dr0 and gp_volume_vo 3305957125 dr5
    curves; ST_screen states); `VO_3d 1701182122` → `VO_commands 3132327733` (BusVolume -16; camera dr0 and
    gp_volume_vo dr5 curves); `UI 1551306167` under PREMASTER (LPF 10, BusVolume -2; gp_volume_ui 3289179582 dr5
    curve; ST_screen states). `3d_music 35781156` and `Mid_Impact` etc carry prop `0x13=-16/-13` etc.
- **Node property slots (PROVEN tables).** `0x1449ff490` (accumulator, called by node resolve `0x144a13dc0` at
  `0x144a14119` and bus resolve `0x144a28bb0` at `0x144a28c14`) uses a **73-entry int32 table at `0x144f79ac0`**
  mapping bank property id → 32-bit float slot (sentinel **27** = dropped; property ids ≥ 73 skipped at
  `0x1449ff518`):
  | prop | slot | | prop | slot | | prop | slot |
  |---|---|---|---|---|---|---|---|
  | `0x00` Volume | 0 | | `0x06` MakeupGain | 5 | | `0x18` OutputBusVolume | 11 |
  | `0x02` Pitch | 1 | | `0x13` | 6 | | `0x19` | 12 |
  | `0x03` LPF | 2 | | `0x14` | 7 | | `0x1A` | 13 |
  | `0x04` HPF | 3 | | `0x15` | 8 | | `0x21` | 14 |
  | `0x05` BusVolume | 4 | | `0x16` | 9 | | `0x3C..0x45` | 15..24 |
  | | | | `0x17` | 10 | | `0x48` | 25 |
  (props `0x01`, `0x07..0x12`, `0x1B..0x20` and the rest map to 27 = dropped). `0x1449ff490` first adds each
  f32 of the node's own `Props` blob at `node+0xA8` (u8 count, byte ids, f32 values) into `slot[table[id]]` by
  `addss` (`0x1449ff555`), then adds evaluated curves (§ below) and state bundle values (`if b[node+0x20]!=0`,
  `0x1449ff608..`; state values are `addss` into the same slots — earlier job 4a proof at `0x1449ff6d1..6e3`).
  The 27 sentinel explains the `0x1B/0x1C/0x1D/0x20 = 100/0/100/0/100` present on all 216 buses: they are
  deliberately dropped and are not volume.
- **Curves: `drives` is the bit index, not the property id (PROVEN, corrects the comment in `bank_135.rs`).**
  The curve-add virtual method at `0x144a02820` (slot `+0x1D8` of node vtable `0x144f7ef10`) jumps to
  `0x144a06870(arg1=node+0x30, parameter, byte1, byte2, drives_varint, u32, scaling, points, count, bool)`. It
  registers the curve with `0x144a22180` (at `0x144a06955`) and then tests and sets bit **`drives`** in the 64-bit
  mask at `q[q[node+0x30]+8]` (`bt rax,rdx` / `bts rax,rdx` at `0x144a06975..7f`). The accumulator walks the set
  bits of that mask (`0x1449ff598`), maps bit `b` through the 64-entry table at **`0x144f79ed0`** to a property id
  (table: bit 0..5 → `0x00,0x01,0x02,0x03,0x04,0x05`; 6 → `0x3B`; 7 → `0x06`; 11..14 → `0x2F,0x30,0x36,0x0B`;
  17..19 → `0x07,0x0C,0x0D`; 23 → `0x47`; 24 → `0x0E`; 34..45 → `0x1B,0x1D,0x1C,0x21,0x17,0x13,0x14,0x15,0x16,
  0x18,0x19,0x1A`; 47..57 → `0x48,0x3C..0x45`; value `73 (0x49)` = drop), evaluates the curve by bit with
  `0x1449c8e40(manager, node+0x30, bit, ctx)`, and if `table[bit]<73` and the target slot is not 27 adds the
  result into the same slot array (`addss` at `0x1449ff5ee`). Bit 15 has table entry 73: it is the **Transition**
  curve index, read explicitly at `0x144a4d936` (see job 4c), and adds nothing to slots. Bank `0x87` curve record
  layout (`bank_135::curves`) therefore matches, but `bank_135.rs::drives` currently maps only `0|5` → Volume,
  `2` → Pitch, `15` → Transition and marks **all other indices Other**: this drops curves on MakeupGain (bit 7),
  OutputBusVolume (bit 43), filters (bits 3/4) and props `0x13..0x1A` (bits 39..42,44,45); in the Init banks alone
  40 of 115 bus curves use indices 3,4,39,40,41,44,45 and are ignored by that mapping (their slots 2/3/6..13 are
  not applied as curves; filters not built in this source).
- **dB→linear and linear→dB formulas (PROVEN, identical polynomial to the engine's other users).**
  - dB→linear (`0x144a520d0` at `0x144a52130..9a`, `0x144a53b60` at `0x144a53bb9..c1b`, `0x1449f4830`,
    `0x144a2db20`, `0x144a82340`, etc.): `t = dB * 0.0500000007` (float at `0x14550d530`: `cd cc 4c 3d`); if
    `t >= -37` (`-37` at `0x144f6f114`): `i = trunc(t * 27866352 + 1.06535322e9)` (constants at `0x144f6f108`,
    `0x144f6f10c`), `m = float_bits((i & 0x7FFFFF) + 0x3F800000)`, `e = float_bits(i & 0xFF800000)` (written as
    `(m * 0.325189769 + 0.0208057724) * m + 0.653043449) * e`), constants `0.325189769` `0x144f6f0f4`,
    `0.0208057724` `0x144f6f0f0`, `0.653043449` `0x144f6f0f8`; else **0**.
  - linear→dB (`0x144a81c20` at `0x144a82053..d2`): for positive `t7`: `m = float_bits((bits(t7)&0x7FFFFF)+
    0x3F800000)`, `((m^3-1)*1.15811861/(m+1)^3)*20 + (exp-127)*6.02060032` (`1.15811861` `0x144f6f0fc`,
    `6.02060032` `0x144f70998`, `20` `0x14550dce0`, `127` `0x14550de04`).
- **Voice gain, MakeupGain, bus chain (PROVEN formulas; some field roles UNKNOWN, named below).**
  - Per active voice the render update `0x144a40d00` calls `0x144a520d0` (`0x144a40d3c`). It checks
    `q[voice+0x130]+0x18` flags, then `f[voice+0x10] = db_to_linear(f[node+0x60]) * f[node+0xc8]`
    (`0x144a52130..0x144a5219a`, node = `q[voice+8]`). The same product is tested against the quietest threshold
    in `0x1449f4830`. If `b[node+0x10c]&8` is set it calls `0x1449f2d10(node)` (3D listener entries update) and
    `0x144a2db20(node, node+0x140)` (distance-attenuation curve evaluation, §3), then `0x144a81860(voice)`
    (refreshes connection list). The writer of `node+0x60` and `node+0xc8` was not followed (**UNKNOWN**).
  - `0x144a53b60` (called from `0x144a52cc0` at `0x144a52d53` and `0x144a53241`) forms
    `dB = f[node+0x1ec] + f[node+0x8c]`; if changed, `v1 = 1` or the ramp factor from
    `q[q[voice+0x130]+0x10]` (`f[ptr+4]`, or `* f[ptr]` when flag bit 0x20 is set), then
    `f[voice+0x1b0] = db_to_linear(dB) * v1`, `f[voice+0x1ac] = dB` (`0x144a53b7a..0x144a53c28`).
    `f[node+0x8c]` is **slot 5 = MakeupGain** (INFERRED: embedded slot array base `+0x78`, consistent with
    LPF slot 2 read at `+0x80`, HPF slot 3 at `+0x84` in `0x144a52dcb..` and the table `0x144f79ac0`; the base
    addition was not read as a separate instruction). `node+0x1ec` is a
    second dB field whose only reader in the sound range is this instruction; its writer was not found in
    `0x1449e0000..0x144a90000` (**UNKNOWN**). `f[voice+0x1b0]` is the linear Makeup/level factor passed as
    `arg4` into `0x144a813f0` at `0x144a52daf` / `0x144a532ba`.
  - `0x144a813f0(voice, node+0x18, listener_id, f[voice+0x1b0], flag, ...)`: for each connection in
    `q[voice+0x30]` (walked through `+0x48`) it sets target gain `f[conn+0x14] = (f[voice+0x1b0] *
    f[voice+0x10]) * f[conn+0x160]` (or 0 when the connection's fade bit 1 is set), swaps/copies the channel
    matrices `q[conn+0x30]`/`q[conn+0x38]`, updates pan matrix through `0x144a2e890` or `0x144a2ea60`, and applies
    fades using `conn+0x10..+0x1c`, `+0x160`, `+0x164`, `+0x170` (`0x144a81573..0x144a817e0`).
  - `0x144a81c20(node, arg2)` (called from `0x144a40d00` at `0x144a40e50`/`0x144a40f3e`): maintains
    `f[node+0x184] = db_to_linear(f[node+0x8c])` (MakeupGain slot 5, cached in `+0x188`), multiplies it with
    `v3 = 0x144a16430(q[node+0x50], &home_8)` (1 when `+0x50` is null) and each connection's 3D/gain factors;
    stores `conn+0x164` in dB (linear→dB approximation plus `f[buffer+0x14]`) and `conn+0x160` linear, sets the
    quietest bit by `f[0x145e5d374]`, rotates `conn+0x10/18` from `+0x14/+0x1c`, and calls `0x144a2d620` for the
    distance filters (`0x144a8202c..0x144a822a3`).
  - `0x144a82340(voice)` (called from `0x144a40d00` at `0x144a4110f`, and from `0x144a52cc0` at
    `0x144a53233`): walks the bus/duck list at `voice+0x48` (count `+0x50`, 16-byte entries, bus pointer
    `q[entry]`): `dB = f[bus_node+0x14] - max(f[bus_node+0x360], f[entry+8])`; `f[voice+0x160] *=
    db_to_linear(dB)` and `f[voice+0x164] += dB`; quietest bit 0 of `voice+0x170` = `f[0x145e5d374] >=
    f[voice+0x164]` (`0x144a823b4..0x144a8247c`). The roles of `bus_node+0x14`, `+0x360`, `entry+8` beyond the
    arithmetic are **UNKNOWN** (this is the bus output/duck gain path feeding the voice connections).
  - `0x144a7c050(voice, source_buffer, conn)` mixes a voice into its bus: it clamps the two filter targets
    (`max(voice+0xe0, voice+0xd8)` and `max(voice+0xe4, voice+0xdc)` to 0..100, `0x144a7c14e..0x144a7c225`) and
    computes the two gain factors `home_10 = f[conn+0x10]*f[conn+0x18]`,
    `home_14 = f[conn+0x14]*f[conn+0x1c]` (`0x144a7c309..0x144a7c341`). It calls `0x144a51080` / `0x144a50fd0`,
    which filter the source (if non-bypassed) and call `0x144a86dc0` (`[0x145e5d358]`). `0x144a86dc0` loops over
    every source channel and target channel and calls `0x144a86cb0` with ramped gain
    `start = f[matrixA + idx] * home_10`, `end = f[matrixB + idx] * home_14` (`matrixA=q[conn+0x38]`,
    `matrixB=q[conn+0x30]`, `idx = aligned(dst_channels)*src + dst`, ramp slope `* (1/block_samples)` from
    `arg6`; `0x144a86ebe..0x144a86ee4`). So pan/channel gains act per source→target channel pair, ramped over the
    block. The two connection float pairs `+0x10/+0x14` and `+0x18/+0x1c` are used as start/end scalars here; the
    engine writes them in `0x144a813f0`/`0x144a81c20` (above).

### 3. RTPCs, curves, built-ins and camera values (PROVEN where cited)

- **Curve evaluator `0x1449c5540`** (called for every curve; shapes jump table `0x144a04ac0`): scaling byte
  `i[table+0xc]`: **2** = gain→dB (`<= -1` → `-4096` at `0x14550df6c`? exact bytes: `-4096` `00 00 80 c5` at
  `0x144f7099c`, `+4096` `00 00 80 45` at `0x14550df6c`; otherwise `20*log10(1+x)` through the mantissa
  polynomial at `0x1449c5951..0x1449c59e4`), **3** = `10^x` (`0x1449c58e1`), **4** = `10^(x/20)` (`0x1449c5881`,
  multiplies by `0.05` at `0x14550d530`), any other = raw. Shipped 1800 banks use only scaling 0 and 2 for the
  curves examined (Init buses, 47 sampled attenuation objects). `curves.rs` implements the same shapes and
  scaling 2, but its `SILENT = -4096.0` is still a typed constant (the exe bytes were read here, not yet in the
  Rust source); `Drives` does not distinguish slot 7/43 etc (see §2).
- **Parameter lookup/defaults:** `0x144a1e170(manager, id, opt_found)` returns `f[record+0x10]` or 0; records are
  created by `0x144a1e500`; default written by `0x144a21620`; ramp kind at `+0x14`, up/down at `+0x18/+0x1c`
  written by `0x144a22140`; built-in lists appended by `0x144a1d0f0`. `0x144a219f0` / `0x144a21690` ramp a value
  (main chat already documented in `curves.rs`). The viewer `bank.rs::Settings::read` matches the STMG layout
  except it ignores the trailing 4 bytes, and treats all 152 switch groups as `follows` (verified: parsed all
  152 of the Init bank).
- **Built-ins and camera/listener values:** `ear.rs::built_in` knows only `DISTANCE=1` and `AZIMUTH=2`. In 1800
  STMG the built-ins are 1240670792 (1), 1437246667 (2), 2141048674 and 2530703640 (3), 900629543 (7);
  `0x144a58220` sends per-object parameters 1..7 through `0x144a21560` at `0x144a5830f..0x144a583d1`:
  1 = `f[entry+0x24]` (distance ratio), 2 = azimuth in degrees (`home_8*57.2957764`, constant `0x144f7cef0`),
  3 = elevation in degrees (`home_10*57.2957764`), 4 = `f[entry+0x28]*57.2957764`, 5 = `f[entry+0x40]`,
  6 = `f[entry+0x3c]`, 7 = `f[entry+0x2c]*57.2957764` (entry/listener structure `t1`). The six camera/listener
  global values are sent by `0x140269540` through `0x144020180`: 587070286, 3568377244, 3787491416,
  3697869225, 2183616677, 1899712512 (already proven in the 2026-12-26 section; addresses rechecked here, the
  caller list of `0x144020180` includes `0x140269540`).
- **Ear/region/daytime assets:** 1800 `SessionSoundConfig` asset **9899004** (assets.xml line 2340735) has
  `ListenerPositionInterpolationValue 0.2`, `ListenerPositionInterpolationValue_WorldMap 0.2`,
  `ListenerPositionExponent 3`, `ListenerCameraHeightLow 6`, `ListenerCameraTransitionHeight 24`,
  `ListenerMaxHeight 30`, `DaytimePeriod_StateGroup 205110`, `DaytimeProgressRTPC 205105`,
  `DaylightPercentageRTPC 205111`; `MetaSoundConfig` asset **9899005** (line 2341721) has `STRegionConfig` and
  `STRegionGroup` (ST_region 3349761223 as read by `around.rs` through the asset's Wwise id mapping). The ear rule
  `0x14026a280` / sender `0x140269540` and day clock `0x1409b1b00` are the addresses already proven in the
  2026-12-26 sections above; `ear.rs` implements the formula with these asset values.
- **Azimuth/elevation formula in 1800:** `0x144a30500` (callers `0x1449e7760`, `0x144a58220`) uses listener
  position `+0x78/+0x7C/+0x80` and rows `+0x3C..0x44` right, `+0x48..0x50` up, `+0x54..0x5C` forward (proven
  earlier in the 2026-12-26 job 4e section; rechecked caller chain) and returns `[r8]` azimuth = fast
  `atan2(dA,dC)`, `[r9]` elevation = fast `asin(dB/|rel|)` in radians.

### 4. Distance attenuation and side/panning (PROVEN core; spatialization details partial UNKNOWN)

- **Attenuation object bank layout (shipped + parsed).** `bank_135::attenuation` reads flag u8 (bit 0: cone
  present → skip 20 bytes), **7 use-first-index bytes**, u8 curve count, then each curve `{u8 scaling, u16
  point count, points f32 x,f32 y,u32 shape}`. All 47 attenuation objects in four sampled v0x87 banks (1009614236
  has 3, 226190933 7, 2436901765 30, 3079772663 7) parse exactly to their last byte. None has a cone (flag=0 in
  all 47). In every sample the first three use bytes are 0 (`uses[0..2] = 0,0,0`), and uses 3..6 point to later
  curves; e.g. object **64846912** (210 B) uses `[0,0,0,1,2,3,4]`, 5 curves: #0 `sc=2` points
  `(0,0,9)(0.001,0,9)(5,0,1)(20,-0.80047375,7)(25,-1,4)`, #1 `sc=0` `(0,0,9)(0.0020832,0,4)(25,78,4)`, #2 `sc=0`
  `(0,0,7)(25,26,4)`, #3 `sc=0` `(0,50,4)(25,0,4)`, #4 `sc=0` `(0,0,4)(15,30,9)(25,30,4)`; object 145262014
  (78 B) uses `[0,0,0,255,255,255,255]` with only curve #0 (to 25, -1). Curve x runs up to the object's distance
  scale (15..37 units in samples); 255 = use absent. `bank_135.rs` reads only `uses[0]` and keeps only curve #0
  (use 0) as a Volume curve; uses 1..6 are not kept.
- **Runtime attenuation set and distance inputs.** `0x1449f44e0(node+0x120)` resolves the active attenuation
  record (hash by id, global manager `[0x1462b82f8]+0x180`); `0x1449f55f0(node, record)` copies scalars
  `record+0x20/+0x24/+0x28` to `node+0x128/+0x12c/+0x130` and adds each 0x30-byte curve record `record+0xe0`
  through `0x144a22180`; `0x144a2d620` and `0x144a2db20` read seven use indices at `record+0xd8..+0xde`.
  Per emitter/listener entry (0x68 bytes, array at `node+0x140`, count `+0x148`), `0x144a2e620(emitter, scale,
  entry)` computes `d = sqrt((entry+0x18 - emitter+0x78)^2 + (entry+0x1c-0x7c)^2 + (entry+0x20-0x80)^2)`,
  stores **`entry+0x24 = d / (scale * f[emitter+0x84])`** (`0x144a2e6b1..0x144a2e6e0`), and fast angle
  approximations into `+0x28` and `+0x2c` (polynomial constants `84.3146591`, `-242.719955`, `262.813049`,
  `-131.11235`, `29.6615391`, `-1.45183837`, `1.53795266`, `π`; `0x144a2e720..0x144a2e857`).
- **Use 0,1,2 = per-distance values; use 3,4 = distance filters; use 5,6 = two more curves (PROVEN addresses).**
  - `0x144a2db20(node, entries)` reads use pointers `use0`/`use1`/`use2` at `record+0xd8/+0xd9/+0xda`; for each
    entry it evaluates `0x1449c5540(curve, entry+0x24)` into `entry+0x30` (use0), `+0x34` (use1), `+0x38` (use2);
    if `record+0xdf & 1` is set it computes a cone factor from `entry+0x28` against `record+0x18/+0x1c`,
    stores `entry+0x5c` (0 inside, 1 outside, linear between), converts `(entry+0x5c * f[node+0x128])/20` dB to
    linear (`0x144a2ddbf..0x144a2de1a`) and multiplies `entry+0x30` (`0x144a2de20`). Global curves at
    `[0x1462b82d0]+0x50` (if byte `+3` set) evaluated with `entry+0x3c` multiply `+0x30/+0x34/+0x38`, and
    `[0x1462b82d0]+8` (if byte 0 set) with `entry+0x40` multiplies `+0x30` (`0x144a2de2a..0x144a2dec8`). These
    values feed the multi-emitter/listener weighting in `0x144a2ea60` (entries matching game object/listener at
    `+0x50 == conn+0xd0`; selection among `+0x30/+0x34/+0x38` by `i[conn+0x4e8]? conn+0x16c` value 0/1/2, 1
    otherwise; weights copied at `0x144a2ec50..0x144a2ec93`). `0x144a2ea60` also writes the connection's channel
    matrix via `0x144a36fe0` (`0x144a2eee2` and `0x144a2f20f`) and blends multiple listeners by weights
    (`0x144a30080..0x144a3011a`).
  - `0x144a2d620(node, entries, voice)` (wrapper `0x144a2e610`, called from `0x144a81c20` at `0x144a8229e`)
    reads use3/use4 at `record+0xdb/+0xdc`, evaluates them at `entry+0x24` and combines with global curves at
    `[0x1462b82d0]+0x68/+0x80` (angles `entry+0x3c/+0x40`), cone-weight polynomials (constants
    `9.30272222e-07`, `-0.000175465437`, `-0.00115175906`, `0.984305203`, `0.00316785835`, `-1.31912758e-10`,
    `0.982247949`) into `entry+0x60/+0x64`, clamped 0..100, averaged and written to `voice+0xe0/+0xe4` (the
    distance LPF/HPF targets). `0x144a7c050` clamps `max(voice+0xe0, voice+0xd8)` and `max(voice+0xe4, voice+0xdc)`
    to 0..100 as the active low/high pass strengths (`0x144a7c14e..0x144a7c225`).
  - `0x1449f3830(node, value)` evaluates use6 (`record+0xde`) and `0x1449f38d0(node, value)` use5 (`record+0xdd`)
    (both 155-byte functions returning the curve value at `value`, called from `0x144a75690/75770` and
    `0x144a75120/75200` respectively). Their consumer is proven in job 57 (57.4): use5 = spread, use6 = focus,
    both percent 0..100, entering `0x144a2ea60` → `0x144a38110`; use 0/1/2 are the three parallel attenuation
    curve values selected by `conn+0x16c`.
- **Distance volume in the Rust viewer:** `ear.rs::Hearing::values` supplies parameter 0 = Euclidean distance
  from the ear to the object's place plus the camera/ear values; `tree.rs::by_distance` picks the nearest node
  with a `Reach` of its own and attaches only that `Attenuation` object's **first** curve (use 0) as a
  `Drives::Volume` curve with parameter 0 (`ear.rs FAR=0`). Uses 1..6, the cone, the global curves, the per-listener
  entry array and the distance filters (`0x144a2db20`/`0x144a2d620`) are not in the viewer (no filter module in
  `rust/sound/src` as read).
- **Side/panning (listener-relative channel gain matrix).** The node/3D state object read by `0x144a2e890` holds
  four live inputs at **`+0x100` (x), `+0x104` (y), `+0x108` (spread/focus), `+0x10C` byte (mode, low 3 bits and
  bit 3)** and cached copies at `+0x110/+0x114/+0x118/+0x11C` (`0x144a2e898..0x144a2e8f7`). `0x144a2e890(state,
  target_channel_config, connection)` compares them; when equal and connection bit 1 of `+0x170` is clear it
  copies the previous 2D channel matrix `q[conn+0x38]` to `q[conn+0x30]` (`0x1443d82b0` memcpy,
  `0x144a2e943`); otherwise it calls **`0x144a36fe0(x*0.005+0.5 clamped 0..1, y*0.005+0.5 clamped 0..1,
  spread*0.01, mode&7, target_channel_config, source_channel_config, matrix q[conn+0x30] (flat), speaker_config
  from 0x144a3dc90(q[conn+0x58]+0x70))`** (`0x144a2e97b..0x144a2ea2c`). `0x144a2e890` is called for each
  connection by `0x144a813f0` at `0x144a816da`. `0x144a2e350(conn..)` builds the matrix request for sources
  with `q[conn+0x50]` (called `0x144a816ea`).
  - `0x144a36fe0` (810 B) is the channel-matrix generator. It clears the matrix, branches on the two channel
    config high nibbles `(arg>>8)&0xf` and low counts: identical configurations call `0x144a3a430` (identity /
    copy; for stereo 0x200 it copies identically) or for type 1 call `0x144a37310` (big up/downmix+pan matrix
    builder); mono/one-channel to stereo uses the speaker angle tables at `0x145e5d130` and `0x145e5d290`/
    `0x145e5d200` (values `π/2 = 1.5707963`, `π/4 = 0.7853982`) with `0x144993860` and spherical-harmonic
    coefficients in `0x144a3ba60` (`√3/2 = 0.866025388`, `√3 = 1.73205078`, `√(5/8)=0.790569425`,
    `√15/2=1.93649173`, `√(3/8)=0.612372458`); other configs call `0x144a359f0` (stereo/multi-channel downmix
    and upmix; includes a per-channel-config cache keyed by `(arg1,arg2)` at `arg4+0x68` and the
    `0x145e5cf18`/`0x145e5cf58` layout tables). The exact per-layout gain equations inside `0x144a37310` and
    `0x144a359f0` were not expanded line-by-line; the coordinate scaling, mode dispatch, matrix buffers and mixer
    application are proven.
  - **Mixer application (PROVEN):** `0x144a7c050` multiplies each matrix entry by the start scalar
    `f[conn+0x10]*f[conn+0x18]` (start) / `f[conn+0x14]*f[conn+0x1c]` (end) and `0x144a86dc0` ramps per
    source→target channel pair across the block via `0x144a86cb0` (loop `0x144a86eb0..0x144a86ef4`; 0x144a86cb0
    builds 4-sample arithmetic gain vectors when the delta is large, constant when small). A voice with 1 source
    channel and stereo output therefore gets its L/R from the mono→stereo matrix entries; a 2D/non-3D voice has
    no 3D matrix change and is copied from the previous matrix.
  - **Viewer:** `mixer.rs` lines 114-118 add every frame to `mix[0]` and `mix[1]` with the same `gain`; `timeline.rs`
    has no channel-matrix or pan fields; `ear.rs` only evaluates `Drives::Volume|Fade` curves as one overall
    loudness (`loud`), so azimuth affects only bank curves, never left/right. This is the side/pan gap.

### 5. Switch/state variant selection and randomness (PROVEN)

- **Switch container first play `0x144a6aa10`** (called from `0x144a72660` / node start path; vtable table
  `0x144f7f148`): it builds a context (`s_350 = q[arg2+0x10]`, `s_348 = i[arg2+0x34]`, plus bytes from the
  playing node) and resolves the current switch value `r2 = 0x144a1c850(arg1+0x100, &s_350,
  i[arg1+0x124], i[arg1+0x120])` at `0x144a6aab6`. `0x144a1c850`: if `arg4 == 1` (state kind) it calls
  `0x144a081e0(q[0x1462b82d8], arg3)` on the **state manager** `0x1462b82d8`; otherwise it calls
  `0x144a25110(q[0x1462b8300], arg3, arg2)` on the **switch-group manager** `0x1462b8300` (both at
  `0x144a1c873`/`0x144a1c862`). `0x144a25110` looks the group record up by `arg2`; if `i[record+0x20]==0` it
  uses direct lookup `0x1449c9d40(record+0x38,&ctx)`, else it evaluates the RTPC threshold table through
  `0x144a1e3b0(manager, record, &ctx)` and returns `0` when the index `>= i[record+0x18]`, else
  `i[q[record+0x10] + index*4]` (the switch id array). That array is built by `0x144a24d50` from the STMG
  steps: the second dword of each STMG step (the switch id) goes to the `record+0x10` u32 array; the table
  `0x144a1f520` gets `{threshold bits, sequential float index, third dword}` (the third dword is not used by
  `bank.rs`; in all 152 groups the byte between parameter and steps is 0).
- **Usual fallback (PROVEN):** if the resolved switch id is not a key of the container's switch map (lookup walk
  at `0x144a6ac91..0x144a6acc6`), `0x144a6aa10` jumps to the fallback at `0x144a6acc8` / `0x144a6ace2`, which
  uses the `usual` child list (`container+0x128` / the list read after the usual id); a present-but-empty child
  list plays nothing. On a switch change while active, `0x144a6b930` (called from state/switch notification)
  loops playing instances and calls `0x144a6a640`, which compares old/new switch values, finds old/new child
  lists in `container+0x130` (`+0x10` children, `+0x20` fade record) and does the per-child fades already proven
  in the 2026-12-26 job 4b section (fade-out record+0 at `0x144a6bdca..`, fade-in record+4 at
  `0x144a6a953..`, curve 4 linear; retention bit record bit 4 = 0x10). `0x144a6aa10`'s `0x144a6aa5a..` also
  reads the "retrigger" byte (container `+0x98`, stored as record/again at bank `usual` + 1 byte; viewer reads
  and ignores it).
- **Shipped 1800 switch examples and why the viewer always plays one variant:**
  - `SW_productivity` 1844637358 has STMG mapping to **Productivity** 4245494245 (asset 9818519; default **0**):
    steps `0->A_lazy 3974162015`, `0.9->A_lazy`, `0.901->B_busy 1501130079`, `200->0` (switch id 0 is not a
    container key → usual). Bank `1009614236.bnk` has four Switch objects (ids 120694881, 280978011, 604395914,
    673121174): all `bykind=0 group=1844637358 usual=1501130079`, `A_lazy` has **empty child list**, `B_busy`
    has one child ([638094988], [428999551], [662727424], [988358050]), plus one trailing 14-byte record
    (skipped by `bank_135`). `rules_1800.rs` tells Productivity = 100 while the object shows `work01` else 0 (read at
    `0x140db8334`), so only working buildings switch from A_lazy to B_busy.
  - `SW_rain` 323625776 maps to `gp_sfx_env_weather_rain` 239104670 (asset 9818744; default **0**): steps
    `0->A_rain_off 2050148609`, `0.00507->A_rain_off`, `0.00607->B_rain_on 3633993954`, `1->B_rain_on`. The
    viewer never tells this parameter, so the value stays 0 and A_rain_off always plays.
  - `ES1_coastline_cliff` 334204036 is both GameParameter 9818615 and SwitchGroup 247002 (same Wwise id): steps
    `0->inactive 646500564`, `1->active 894613961`, `100->active`; STMG default 0 ramp 2 (glide 0.5/3). The
    viewer never tells it, so inactive always plays. (All 152 Init-bank switch groups have STMG RTPC mappings;
    many of their parameters are game values the viewer does not supply, so they stay at the STMG default and
    always pick the same switch. Every parameter the game changes while playing through
    `ChangeRTPCGlobal`/`ChangeRTPCValue` is otherwise only represented by its static STMG default in
    `bank.rs::Settings::values`; `rules_1800.rs` adds only Productivity, gp_cluster_count, gp_cmd_ship_motion_speed;
    `around.rs` adds region/day states and progress/daylight; `ear.rs` adds camera/listener values.)
  - Viewer `tree.rs::turned` handles `By::State` from `told.states` and `By::Object` from STMG `follows` with
    `Steps::at`; missing entry → usual (`rule.falls_back = true` for 1800); present empty list → nothing; no
    live switch changes while a container plays (engine does `0x144a6a640` on change). In addition the viewer
    tells only state groups `ST_region` 3349761223 and `st_daytime_period` 220323992 (`around.rs`); bus states
    in the other 7 used groups (e.g., `ST_window_minimized` -108 dB on `Muted_When_Minimized` bundle 698596086,
    `ST_screen` -96 dB on SFX/Buildings/VO_3d/MUSIC/UI, `st_aui_game_speed` Pitch +400/+800) are never told, so
    those state changes and mute levels do not play in the viewer.
- **Randomness (PROVEN addresses; viewer implements).** One generator per engine at `0x1462b82a0` seeded from
  clock seconds (`0x1597f4fb0`): `state = state * factor + 1; number = state >> 33` (`rules_1800.rs::numbers`
  reads factor and shift from the instructions at `0x144a4cceb`; constants also `scale` `0x144a14883`, percent
  scale `0x144a908a4`, `half` `0x144a4b93e`, plain weight 50000 at `0x144a4d6c7`, least rate `0x144a4deed`).
  `0x144a4cb90` random pick and shuffle/avoid-repeat (`random_mode` 1 = shuffle: each played once before
  repeat; `played` bitset at container; `0x144a4da40` avoid list adds last picks and removes oldest when over
  `avoid_repeat`; weights only applied when the playlist is not all plain 50000); `0x144a4c240` one child at a
  time; `0x144a4cec0`/`0x144a4c4b0` next in order / continuous (flag bit 3, all children; flag bit 4 = global
  shared place); `0x144a4d820` transition time: container+0x110 base ms + random range +0x114/+0x118, plus
  property 0x0F curve ×1000 added (proven in job 4c), `0x144a4db60` minimum trigger rate. Viewer `chance.rs`
  implements generator/seed/shuffle/avoid/weights/global/one-at-a-time/order/continuous using those exe numbers;
  `tree.rs::Row` flags mode/random_mode/flags from `bank_135::Turns` (`flags & 8` continuous, `&2` starts over,
  `&4` turns back, `&16` global).

### 6. What the viewer has and what is missing for Anno 1800 (source read, PROVEN by lines)

- **Has:** `bank_135` reads 216/216 Init buses and all nodes' property blobs/curves/states; `bank.rs::Settings`
  reads STMG quietest, 52 state groups, 152 switch groups, 278 defaults; `tree.rs` follows parent chains, adds
  node Volume/Pitch/BusVolume/MakeupGain/OutputBusVolume in dB, bus chain volumes (`VOLUMES_OF_BUS`), node and
  bus curves (only Volume/Pitch/Transition/Fade), state bundle adds, attenuation use 0 as distance curve, and
  switch container state/switch selection with usual fallback; `curves.rs` implements shapes/scaling/ramps;
  `ear.rs` implements the camera ear rule, distance/azimuth built-ins, camera RTPCs and loudness; `chance.rs`
  implements the exe random rules; `rules_1800.rs` gives the four object lists and Productivity/cluster/speed.
- **Missing / wrong for 1800 (all proven above unless marked):**
  1. `bank_135.rs::PROPS` lacks **LPF 0x03, HPF 0x04, and 0x13/0x14/0x15** (27+19+15+1+1 = 63 bus property
     rows in Init bank) so these own values are never put into slots 2,3,6,7,8; it correctly drops
     0x1B..0x20 (slot 27). No filter module exists in `rust/sound/src` (filters and distance LPF/HPF uses 3/4
     are not applied).
  2. `bank_135.rs::drives` uses property-id-like mapping (0|5 Volume, 2 Pitch, 15 Transition, rest Other);
     the exe maps curve **bit index** through `0x144f79ed0`. Curves with indices 7 (MakeupGain), 43
     (OutputBusVolume), 39..42,44,45 (props 0x13..0x16,0x19,0x1A) and 3/4 (filters) are currently dropped
     (`Other`); 40 of 115 Init-bank bus curves are in those indices.
  3. `curves.rs::SILENT = -4096.0` is still typed; exe bytes were read here (`0x144f7099c`, `0x14550df6c`).
  4. `tree.rs` adds bank dB volumes uniformly but misses the separate MakeupGain/level dB chain and bus-chain
     linear/duck fields of §2 (`node+0x1ec`, `voice+0x160/0x164`, `0x144a82340`); bus state/filter outputs are
     not fed into the voice path; no live updates when values change.
  5. **Distance:** only use 0 curve per nearest node is used; missing uses 1..6, cone, global distance curves,
     per-listener entries (`0x144a2d620`/`0x144a2db20`), distance filters, and the engine's smoothing/weights.
  6. **Side/panning:** no channel matrix, no pan x/y/spread/mode inputs, no `0x144a36fe0`/`0x144a37310`/
     `0x144a359f0`, no listener speaker config; `mixer.rs` writes the same gain to L and R. Azimuth only affects
     curves.
  7. **Switches/states/options:** only 2 of the 9 bus-state groups are supplied (plus no state changes live);
     the five Menu_Volume sliders and other option callbacks are not read (viewer gain is its own `GAIN = 6.0`
     dB from `rules_1800.rs`); unknown RTPC values stay at STMG defaults, so switch groups driven by game
     parameters (rain, coastline, etc.) always play one variant; no `SetSwitch`/`SetState` live changes.
  8. Viewer still makes its own speaker distance constant (`ear.rs`/`rules_1800.rs GAIN = 6.0 dB`); this is a
     viewer choice, not a game value.

### 7. Shipped checks done

- Init bank `1355168291.bnk` v0x87: chunks and counts as §1; HIRC 423 objects all walked; STMG parsed 14,566 of
  14,570 B (quietest -50, 512, 1000, 52 state groups, 152 switch groups, 278 values; 4 zero pad bytes); all 216
  buses named from `1355168291.txt` and each parsed to exact end with the `bank_135::bus` layout; 76 buses have
  curves (115 curves, drive distribution above), 40 have states (9 groups); 170 state bundles parsed; 216 names
  in txt = 216 bus HIRC objects.
- Four v0x87 banks extracted from archives and parsed: `1009614236.bnk` (269,523 B; 61 HIRC: 18 Snd, 9 Act,
  9 Event, 7 RanSeq, 4 Switch, 5 Mixer, 6 Blend, 3 Atten), `226190933.bnk` (1,430,896 B; 112: 6 State, 70 Snd,
  4 Act, 4 Event, 12 RanSeq, 3 Mixer, 6 Blend, 7 Atten), `2436901765.bnk` (2,403,071 B; 142: 6 State, 66 Snd,
  6 Act, 6 Event, 14 RanSeq, 5 Mixer, 9 Blend, 30 Atten), `3079772663.bnk` (201,641 B; 77: 2 State, 28 Snd,
  8 Act, 8 Event, 4 RanSeq, 4 Mixer, 16 Blend, 7 Atten). All 47 Attenuation objects parsed to exact end (all
  flag 0 = no cone, first 3 use bytes 0, curves sc 0/2). Switch containers of 1009614236 parsed (4 ×
  SW_productivity). Name/ID checks from shipped `assets.xml`: Productivity 9818519 → 4245494245; SW_productivity
  206382; A_lazy 3974162015 / B_busy 1501130079; gp_sfx_env_weather_rain 9818744 → 239104670; SW_rain 323625776;
  ES1_coastline_cliff GameParameter 9818615 and SwitchGroup 247002 → 334204036; SessionSoundConfig 9899004 and
  MetaSoundConfig 9899005 values listed in §3.
- No viewer run was made; viewer statements are source-line citations.

### 8. UNKNOWN / not followed (1800)

- Writer of the pan/3D state fields `+0x100/+0x104/+0x108/+0x10C` (and cache `+0x110..+0x11C`) on the node
  sub-object read by `0x144a2e890`/`0x144a2ea60`: `storers 0x100..0x10c` in `0x1449e0000..0x144b00000` found no
  sound-engine writer (only stack false positives), so how game emitter/listener positions become normalized pan
  x/y/spread/mode was not traced; the per-speaker equations inside `0x144a36fe0`/`0x144a37310`/`0x144a359f0` and
  the fields of the speaker config returned by `0x144a3dc90` are not written out.
- Writer of `node+0x1ec` (only reader `0x144a53b60`; no writer in `0x1449e0000..0x144a90000`), writers of
  `node+0x60` and `node+0xc8` used by `0x144a520d0`'s voice gain, and the semantic names of the `0x144a82340`
  bus/duck fields `bus+0x14`, `bus+0x360`, `entry+8` are not traced; `0x144a55c20`/`0x144a55d00` and
  `0x144a16430` factor internals were not opened.
- Attenuation uses 1,2,5,6 names (and whether use 0 curve is dB or linear in memory after the conversion table):
  the curve evaluation and all consumers in `0x144a2db20`/`0x144a2d620`/`0x144a2ea60` are cited, but the
  semantic label of uses 1,2,5,6 and the exact cone record fields (`record+0x18..+0x28`) beyond the arithmetic
  are not named.
- The 52 state-transition group records' 12-byte header fields (group id, four bytes skipped/passed to
  `0x144a08e00`, change count, 12-byte change records passed to `0x144a07fe0`) are not fully name-mapped beyond
  the STMG layout; only the four groups with changes are listed.
- `0x15980a050`, `0x159808d30`, `0x155b4984c`/`0x159807a10` external setters called from the STMG loader (u16
  512 and 1000, quietest) lie in `.text1` and were not followed; the meaning of 512/1000 beyond being two u16
  fields passed there is UNKNOWN.
- `0x144a1e3b0`/`0x144a1f520` threshold interpolation internals were not opened line by line; the switch id
  table construction (`0x144a24d50`) and result array are proven.
- `rust/sound/src` did not contain `filter.rs` in the project copy read today; the earlier note in this file that
  it was built remains a note for the main chat's copy, not a source-read fact here.
- Versions of the 8 localized banks and of the remaining root banks were not re-read byte-by-byte; only the Init
  bank and four root banks were parsed here.

### 9. What one hears against the game (compared with `rust/sound` and all shipped banks, 2026-12-27)

Counted over the 51 banks of version `0x87` of all languages together with the English voices: 56,550 sounds, each followed up to its topmost node
and through its buses; no object failed to read. "Sounds" are the sound objects in the banks, not places in a city. Part 6 was written against an
older copy of our code: the filters (own, by value, of the bus, by distance: points 1, 2 and the filter half of 5) are in the main chat's copy since
the package of 2026-12-27, 07:00.

- **Loudness: no gap since the cone is built (57.6).** Volumes of nodes and buses, their curves, and the states of region and daytime are added as in section 2. The
  **cone** of 8 attenuations belongs to 2,946 sounds, 2,925 of them of `Carriages` (all by object 37218952: full loudness within 115 degrees, -12 dB from 250 on); fights and riots have the rest
  (90 to 245 degrees, -6 dB). It counts for place mode 0 too, and it points up, not ahead (both PROVEN, 57.6): a carriage is quieter from low beside it, not when it drives away.
  Part 4 says "no cone": that was true of its four banks only.
- **Side: built for Anno 1800 since (57.5); missing for Anno 117.** **[Job 265, confirmed 2026-12-31: `rules_117.rs` has no `sides`/`cones`, every 117 sound plays centre AS_IT_IS; `side.rs` is 1800-only 2×2 (headphone rule, 4 rays INFERRED); counts below mix 1800 and 117 banks — re-count in each game's own banks before quoting.]** 34,745 of 56,550 sounds have mode 1 (1,798) or 2 (32,947); 21,793 have mode 0 (14,690 of them
  speech, `VO`), 12 are flat. **Corrected 2026-12-27, 16:10, PROVEN (57.5): 0 is at the object, 1 beside the object, 2 beside the EAR. So 2 never comes from a side of the picture; it is weather, moods and speech.** Two more things belong to it:
  - 5,287 sounds are set to a side by hand (props `0x0c` and `0x0d`, -100 to 100; `0x144a2e890` brings such numbers to 0..1): the moods (3,885), `Location` (744), wind
    (416), waves (158), rain (80). In the game wind and rain are wide, ours come from the middle.
  - 16,063 sounds have prop `0x47` between 50 and 90: how far place counts against the set side (INFERRED from the public tools).
  - The curves for width by distance (uses 5 and 6) begin at 50 or 100 for most and end at 0 far away (5), or rise from 0 to 10-50 (6).
- **Echo: missing (WRONG since 2027-01-01 for the equalisers: built, see "The echoes (Anno 1800, 2027-01-01)").** 35,342 sounds reach one: 34,879 through a bus that sends to it, 9,686 by a send of their own, 9,223 by both. Own means here: from the nearest node that overrides (bit 2 of the byte before the four numbers,
  INFERRED; confirmed 2027-01-01 by files (Opus 5.6, Medium): bit value 4, `0x144a01e00`), 5,772 of these at -6 dB or louder. Many follow the height of the ear (curves 39 and 41: 8,114 sounds of the moods are dry near the ground and get half
  of it from 50 up).

  | Echo | Sounds of their own | Buses that send there |
  |---|---|---|
  | `FX_mucho_reverbo` | 5,097 | animals, savanna, meadows, stone coast |
  | `FX_REV_EXT_PARK` | 3,184 | buildings, carriages, ships, wind, rain, waves, rivers, waterfalls, moods, feedback of people |
  | `FX_REV_EXT_WALD` | 1,387 | what falls and breaks (`*_Impact`), `Mid_Shot`, mountain sides |
  | `FX_DELAY_EXT_CITY` | 16 | music of the pavilion, music at buildings |
  | `FX_MUSIC_REAR_REVERB` | 2 | music of the pavilion |

  The echoes are RoomVerb, Matrix Reverb and Delay; their settings are not decoded. **[Job 264, updated 2026-12-31: live 1800 Init bank has 2 AuxBus RoomVerb (MUSIC_REAR_REVERB, mucho) + 1 regular bus InternalVoice Matrix Reverb; PARK/WALD/Worldmap/DELAY are PEQ/Delay only; 28 buses/29 aux refs; sound counts 35,342 not re-checked.]**
- **Effects on the sounds themselves: missing, small.** 4,950 sounds have one that runs live: a compressor (`0x6c0003`, 4,524: 1,808 of the murmur of a crowd, 1,624 of animals,
  861 of expeditions), an equalizer (`0x690003`, 2,192: the murmur too, 270 of buildings) or another (42). What they are set to is not decoded.
- **What plays (switches): as told.** Rain and `ES1_coastline_cliff` stay at their default, as an object alone has neither rain nor a coast: no fault.

**Still open for job 54, for Anno 1800** (nothing of 117 answers it): what makes left and right out of the angle, uses 5 and 6 (`0x144a37310`), with the numbers written out;
what modes 0, 1, 2 do; how props `0x0c`, `0x0d` and `0x47` come in; whether the cone counts at mode 0; which echo wins (own, above, bus) and
what is added up to its loudness; the settings of RoomVerb and Matrix Reverb.
Side first: it changes 6 of 10 sounds and needs no plug-in.

## Sound panning left/right and echo sends, both games (job 54, 2026-12-27, installed exes + shipped files)

**Scope and boundary.** Installed `tools\Anno1800.exe` and `tools\Anno117.exe` (117 below `0x1478ed000` only; every
protected target is listed as UNKNOWN, never read). Shipped files: both `1355168291.bnk` Init banks and their
`.xml`/`.json`/`.txt` extracted from the installed archives into scratch, plus the `rust/sound/src/bank_135.rs` and
`bank_172.rs` bank layouts (read only). This section corrects/completes the "Side" and "Echo" parts of §127 (117) and
§35 / §9 (1800); earlier text stands where not corrected here. "Mode" below is used for two different numbers that
must not be mixed: **(i) speaker-panning type** (live property `0x40` low 3 bits, used by `GetSpeakerVolumes2DPan` /
the 1800 matrix builder), and **(ii) bank positioning mode** (bits 5..6 of the bank positioning byte, stored in
node `+0xB8 & 7` in 1800). Names of enum values are not in the exes (INFERRED from public Wwise names); the
branches and arithmetic below are PROVEN.

### Anno 117 (installed Anno117.exe, below 0x1478ed000)

#### 1. The two pointers `+0x100` and `+0x108` of a connection: what they are, who fills them, what reads them (a)

- **Record and constructor.** A voice's connection records are `0x118` (280) bytes (`imul ..., 118h`/stride in
  `0x14506e380` at `0x14506e4af`, `0x145069b40` at `0x145069d22`, `0x14506a1d0` at `0x14506a434`, etc.). The
  constructor `0x14503e4b0` (273 B) zeroes both pointer fields: `0x14503e590 mov qword ptr [rbx+100h],rdi`,
  `0x14503e597 mov qword ptr [rbx+108h],rdi` (also `+0x110` byte =0, `+0x112` word=0, `+0x114` dword=0,
  `+0x78/+0x7C` =1.0f, `+0xC0` = `0x145064520`). Its only callers are protected `0x15625ee10` (`0x15625ee89`,
  through the 3-instruction wrapper `0x14503e9c0`) and `0x15625f930` (`0x15625f9f8`); connection creation/lookup
  is `0x14503ed50` (existing hash lookup, else tail-call to that protected creator). So the **pointers themselves**
  are allocated/assigned in protected code (UNKNOWN); below the boundary they are only **swapped and filled**.
- **They are pointers to float matrices (per connection, per block), not left/right gains.** `0x14506dca0` reads
  `q[conn+0x108]` (`0x14506e2de`) and `q[conn+0x100]` (`0x14506e2af`) and multiplies both into the two gain
  scalars that go to the filter/gain record: `xmm0 = f[conn+0x78]*f[per-channel start]*f[q[conn+0x108]]`,
  `xmm1 = f[conn+0x7C]*f[per-channel end]*f[q[conn+0x100]]`, stored at `[rcx+0x58]`/`[rcx+0x5C]`
  (`0x14506e2bb..0x14506e2f7`). So **`+0x108` is the start-of-block matrix, `+0x100` the end-of-block matrix**,
  and the `+0x78/+0x7C` pair (per connection) is confirmed as the block's start/end scalar gain (not L/R).
  `0x14506d990` copies the per-connection pointers into two stack arrays at `0x14506dbeb`
  (`48 8B 82 08 01 00 00 mov rax,[rdx+108h]`; `49 89 44 36 FC`) and `0x14506dbf7`
  (`48 8B 82 00 01 00 00 mov rax,[rdx+100h]`; `49 89 44 37 FC`), applies `f[conn+0x78]`/`f[conn+0x7C]`
  (`mulss 0x14506dbca/0x14506dbe3`), and hands the arrays to `0x1450677e0` (`call 0x14506dc66`), which passes
  them through `0x1450667d0` to `0x145074500` = Binary Ninja name
  `?ProcessMix@AkMixer@@YAXPEAPEAM0PEAUAkRamp@@PEAPEBM2III@Z` (27 B: `0x1450b5190` or `0x1450bd720` selected by
  `[0x1472e1100]`). The two arrays are the `float const**` start and end channel matrices for the ramp.
- **Swap and fill.** `0x14506ad50` calls the real-time update when the positioning state changed; the per-connection
  worker `0x145069f70` (called at `0x14506af81` when the node's channel config type is not 0) swaps the two
  pointers before filling the new target:
  `0x14506a06d mov qword ptr [rdi+10h],rax` / `0x14506a071 mov qword ptr [rdi+18h],rcx`, where `rdi` = conn+0xF0
  (i.e. conn+0x100 and conn+0x108) — old `+0x100` becomes `+0x108` (start), old `+0x108` buffer is refilled as the
  new `+0x100` (end). It then calls `0x144fd91c0(flag, &config, voice, conn)` (`0x14506a11f`), which fills
  `q[conn+0x100]`:
  - output config type `0x300`: identity via `0x145018690(&in,&out,q[conn+0x100])` (`0x144fd9234`);
  - unchanged/2-D (`arg1==0` and node flag `[node+0x1c4]>>1 & 1 == 0`): **copy previous matrix to new**
    `0x1451e6510(q[conn+0x100], q[conn+0x108], t1*4)` (`0x144fd92b1`), i.e. `+0x100 = +0x108` content;
  - single-listener 2-D/panner path: call to protected `0x15601e340(conn+0x58, &in, &out, 0, bus+0x118, q[conn+0x100])`
    at `0x144fd932d` (this protected helper calls `GetSpeakerVolumes2DPan` at `0x15601e39a`; body UNKNOWN);
  - multi-emitter/3-D path: zeros `q[conn+0x100]`, then `0x144fd8a50(conn+0x58, conn+0x28, 1, ...)` (`0x144fd9455`)
    writes the 3-D matrix into `q[conn+0x100]` through `0x145016410` (preceded, if `f[conn+0x58+0x10] < 1`, by a
    2-D focus blend: `GetSpeakerVolumes2DPan` at `0x144fd8e7a`, then scaling of the 3-D matrix by focus at
    `0x144fd8ec8..0x144fd8f84`, then `0x144fd9455`).
  - When the node's channel config type is 0 (`0x14506af77` branch), `0x14506ad50` calls `0x145069b40` instead
    (`0x14506af8b`): it writes an **identity matrix** of 1.0f entries into `q[conn+0x100]`
    (`mov dword ptr [rax+...],3f800000h`: bytes at `0x145069dd0 c7 04 91 00 00 80 3f`; loop
    `0x145069db0..0x145069e8b`), e.g. 2-D pass-through; and copies `q[conn+0xc0? +0x48]` to `+0x40` at
    `0x145069f32`.
  - `0x14506a1d0`/`0x14506a720` (listener-list paths) similarly swap two matrix pointers at
    `q[v10+0xa4]`/`q[v10+0xac]` (`0x14506a450..0x14506a459`; `v10` is a connection sub-pointer, not the
    connection base).
- **Content = per-connection channel/speaker matrix**: for a mono source and stereo output it is the pair
  `[L,R]` at the first row of the matrix (see §2).

#### 2. From which values and the two-speaker formula (b)

- **`GetSpeakerVolumes2DPan` `0x145015da0` (1636 B; Binary Ninja name
  `?GetSpeakerVolumes2DPan@CAkSpeakerPan@@SAXMMMMW4AkSpeakerPanningType@@UAkChannelConfig@@1IPEAMPEAUSpeakerInfo@1@@Z`)
  is the 2-D panning engine.** ABI as read from the code: `xmm0=farg1=panX` (range -1..+1), `xmm1=farg2=panY`
  (-1..+1), `xmm2=farg3` (third coordinate/pan used only in the multi-channel branch), `xmm3=farg4=spread`
  (0..1); stack `arg5` = speaker-panning type (read `[rbp+57h]` at `0x145015e54`), `arg6` = pointer to input
  channel config, `arg7` = pointer to output channel config, `arg8` = flags, `arg9` = `float*` output volumes
  (row-major, padded), `arg10` = `SpeakerInfo*`. Channel config word: byte 0 = channel count; bits 8..11 = type
  (0x100 standard, 0x200 ambisonic, 0x300 object; 0 = anonymous); bits 12+ = speaker mask (0x3 stereo, 0x637 7.1,
  0x633 6.1, 0x607 5.0, 0x603 quad, 0x7 3.0). Dispatch in `0x145015da0`: same-type standard configs; if
  `arg5==0` or normalized input channels==1 → direct path `0x145015ef9` → `0x145018830`; if `arg5==1` → **[Job 265, WRONG word 2026-12-31: normalised OUTPUT channels==1 (mono output), not input; job 60 line 2985 right; parity fix not in dispatcher; see Job 265.]**
  `call 0x145019190` (`0x145015ea0`); if `arg5==2` → `call 0x14501a2d0` (`0x145015ed8`); after modes 1/2 it calls
  protected `0x15619cee0(&in,&out,volumes)` via `0x145018c90` (`0x145015eef`; body UNKNOWN).
- **Mode 0 (direct assignment, `0x145015ef9` → `0x145018830`)**: mono input, output stereo (default branch not
  matching 0x637/0x633/0x607/0x603/0x7000): L=R=**0.70710677f** (`0x3f3504f3`, bytes at `0x1450188c8:
  f3 0f 11 07 f3 0f 11 47 04` storing the constant loaded at `0x1450188c0` from `0x146323?`/displayed constant
  `0x3f3504f3` in short). Mono→3.0 (output mask 0x7000): L=R=`sqrt((1-spread)*0.5)`, C=`sqrt(spread)`. Mono→mono:
  `1.0`. Non-mono input goes to `0x14500fdd0`. Pan is ignored.
- **Mode 1 (balance/equal-power, `0x145019190`)**: first normalizes
  `v1=clamp((panX+1)*0.5,0..1)`, `v2=clamp((panY+1)*0.5,0..1)`, `v3=clamp((farg3+1)*0.5,0..1)`
  (`0x14501920c..0x14501924d`). For **mono input** (`u8(inConfig)==1`, branch `0x1450192af`) it branches on the
  **output** mask (derived output config `v4`):
  - **stereo output (mask 0x3, default branch `0x1450195ce`)**:
    `f[vol+4] = sqrt(v1)` (R), `f[vol+0] = sqrt(1-v1)` (L) — bytes `0x1450195de f3 0f 11 4f 04` (mov
    [rdi+4]) and `0x1450195e2 f3 0f 11 07` (mov [rdi]) after `sqrtss xmm1,xmm6` (1-v1) and `sqrtss xmm0,xmm7`
    (v1). **Equal power: L=sqrt(1-((x+1)/2)), R=sqrt((x+1)/2)**; pan -1→L=1,R=0, 0→L=R=0.70710678,
    +1→L=0,R=1. `farg2`, `farg3`, `farg4` do not enter stereo output.
  - 7.1 output (mask 0x637, `0x145019337..0x14501944a`): with `if v1>0.5: v5=(v1-1)*spread+v1,
    v6=1-v1 else v5=(1-spread)*v1, v6=v1`; `t5=(spread+spread)*v6`;
    `t6=max((v2*4-1)/3,0)`; `f0=sqrt((1-v5-t5)*t6)`, `f4=sqrt(v5*t6)`, `f8=sqrt(t6*t5)`;
    `t7=max((3-v2*4)/3,0)`; `f12=sqrt(t7*(1-v1))`, `f16=sqrt(t7*v1)`;
    `t8=1-(t7+t6)`; `f20=sqrt(t8*(1-v1))`, `f24=sqrt(t8*v1)` (addresses `0x145019337..0x14501944a`).
  - 0x633 → `0x14501db60(v1,v2,arg7,1587)` (`0x145019472`); 0x607 → 5.0 formula (`0x145019488..0x145019526`);
    0x603 → `0x14501da00(v1,v2,arg7,1539)` (`0x14501954e`); 0x7000 → 3.0 formula
    (`0x145019573..0x1450195c4`): `if v1>0.5: v9=((v1-1)*spread+v1), v10=1-v1 else v9=(1-spread)*v1, v10=v1;
    t10=v10*(spread+spread); f4=sqrt(v9); f0=sqrt(1-v9-t10); f8=sqrt(t10)`.
  - Non-mono input goes to `0x1450195ee` (multi-channel rounding/mixing; not expanded line by line here). **[Job 265, confirmed + expanded 2026-12-31: `0x1450195ee` is type 1 multi-channel-input branch; branch chosen by INPUT layout mask `home_8=(inCfg>>12)&0x637` (`0x1450195f6`), union mask = in|out, gain vector, `*sqrt(nIn)`, then union→output remap `0x14501c8d0` by output mask. 2ch→5.1/6.1/7.1: only FL/FR `sqrt(2)*sqrt(1-v1)*L_in`, `sqrt(2)*sqrt(v1)*R_in` (√2=√inputChannels), rest 0. WRONG if read as output mask in short; helper gain formulas `0x14501da90`/`0x14501dc60` apply when input itself 5.1/7.1.]** **[Job 265 refute, WRONG front-pair claim 2026-12-31: type 1 stereo→5.1/6.1/7.1 is NOT front-pair-only — union-mask branch tests `0x1450199f3..a26` call helpers `0x14501da00`/`0x14501db60`, so surrounds get real energy; corrected whole formulas and same correction at L3055/Job 265 section; branch-by-input-layout conclusion stands, register attribution corrected.]**
- **Mode 2 (steering, `0x14501a2d0`)**: separate 880 B function; it builds vectors with `0x14501c2e0`, applies
  steering matrix `0x145010c50`, optional spread attenuation when output mask has surround bits and `spread<1`
  (`0x14501a41a..0x14501a5aa`), then `sqrt` of the matrix entries (`0x14501a5b4..0x14501a626`) and a 0x200
  ambisonic special path `0x14501a640`. **Its stereo formula was not expanded line by line (UNKNOWN)**; it is
  proven to be a distinct code path from mode 1.
- **From the node to the pan values (live state of 117).** The parameter node keeps live 3-D positioning fields:
  `+0x154/+0x158/+0x15C` floats (x,y,z, hundredths), `+0x160` float (spread, hundredths), `+0x180` float
  (focus, hundredths), byte `+0x164` (low 3 bits = panning mode, bit 3 = 3-D flag), plus flags `+0x198`
  bit 6/7. They are written by the live property handler `0x145042fa0` (680 B; called by `0x145044250` from
  `0x145061cc0`, and by protected caller `0x1563e5270`): property `0x25` adds to `+0x154` (`0x145043007`),
  `0x26` adds to `+0x158`, `0x27` adds to `+0x15C`, `0x2B` copies `+0x160` (`0x1450430b4`), `0x2C` copies
  `+0x180` (`0x145043107`), `0x40` sets low 3 bits of `+0x164` (`0x1450430d4: 88 8B 64 01 00 00
  mov byte ptr [rbx+164h],cl`), `0x45` sets bit 3 of `+0x164` (`0x1450430fb`), `0x2D/0x41` set bits 6/7 of
  `+0x198`. `0x14506ad50` compares live `+0x154..+0x164` with cached `+0x168..+0x178` (`ucomiss` at
  `0x14506ad6c..0x14506add7`), scales by `0.01` (`0x146323810`, `mulss` `0x14506adf2..0x14506ae57`) into a
  stack struct: `s_68=+0x160*0.01` (+0), `s_64=+0x154*0.01` (+4), `s_60=+0x158*0.01` (+8),
  `s_5C=+0x15C*0.01` (+0xC), `s_58=+0x180*0.01` (+0x10), `s_50=mode&7` (+0x18), `s_4C=1` (+0x1C),
  `s_48=changed` (+0x20); it copies the live values into the cache at `+0x168..+0x178` (`movups
  [rsi+168h],xmm0` at `0x14506b07a`). `0x145069f70` folds that struct into the connection's 3-D parameters
  (`conn+0x58..`: `f[conn+0x58]*=s_68`, `conn+0x5C+=s_64`, `conn+0x60+=s_60`, `conn+0x64+=s_5C`,
  `conn+0x68*=s_58`, `conn+0x70=mode`, `conn+0x74&=mask`, at `0x14506a082..0x14506a0f5`) and calls
  `0x144fd91c0` (and through it `0x144fd8a50`→`0x145016410` or the protected 2-D wrapper). **The exact
  conversion inside `0x145016410`/`0x144fd8a50` from `conn+0x58` to 3-D gains and to `GetSpeakerVolumes2DPan`'s
  `farg1..4` was not expanded (UNKNOWN); the stereo formula above is the proven 2-D panning path, and the
  2-D pan struct fed to `0x1450109e0` (`+0x30..+0x3C`, `+0x44`, `+0x48` mode) is read at
  `0x145010a2e..0x145010a8c` (`xmm0=[+0x34], xmm1=[+0x38], xmm2=[+0x3C], xmm3=[+0x30]`) and built by
  `0x14501ecb0`/`0x145021920`/vtable methods; its writers from the node state were not closed.**
- **Per-connection `0x144a`-analogue attenuation/cone**: 117 uses `0x145016410` (8.7 KB) and `0x144fd8a50`
  for 3-D (spherical harmonic/ambisonic basis `0x1450116d0`, 0x1451d...; spread/focus scaling with
  `sqrt(max(farg3,0)*0.5*max(farg3,0)+0.5)` at `0x14501684b`/`0x1450168e0`; its complete per-speaker equations
  are not expanded here; residual UNKNOWN). **[Job 265, 2026-12-31: readable placed-path parts decoded: 3-D builder `0x145016410` (called from `0x144fd8a50` at `0x144fd8ba8/8d2f/8dca` when `conn+0x6c!=0`), sector split `0x14500f670` (`p=x*a0+z*a1+eps`, `q=x*a2+z*a3+eps`, `w*p²/(p²+q²)` / `w*q²/(p²+q²)`, eps 1.1920929e-7 at `0x14632375c`), stereo special case, scale `1/(inCh*K)`, sqrt; sector angles `(a0..a3)` from layout-record cache `0x145015770`; on miss for typed config it calls protected `0x156198bc0` (`0x1450157e4`, >=0x1478ed000 BLOCKED, last readable address cited) → speaker angles of placed path NOT FOUND; protected ray count `0x15619a040` call at `0x1450173e4`; `0x15619cee0` after modes 1/2 BLOCKED; see Job 265.]**

#### 3. Where the listener is and its axes (c)

- Listener transform object read by the azimuth/elevation function `0x144fda660`: position is **doubles** at
  `+0x78/+0x80/+0x88` (`d[arg1+0x78]`, `+0x80`, `+0x88`); orientation rows are floats at `+0x3C..+0x44` (right),
  `+0x48..+0x50` (up), `+0x54..+0x5C` (forward). `0x144fda660` computes `rel = emitter(double at
  rdx+0x18/0x20/0x28) − listener`, `dA=rel·right`, `dB=rel·up`, `dC=rel·forward`; azimuth=fast
  `atan2(dA,dC)`, elevation=poly `asin(dB/|rel|)` (radians); `0x14509e5f0` at `0x14509e6e6` converts to degrees
  (×57.2957764) for parameters 2/3. Rows confirmed same axes as §4e: +0x3C right, +0x48 up, +0x54 forward.
- **Where the listener position comes from:** the camera/ear updater `0x142d0e130` computes the ear point
  through `0x142d0efd0` (session asset `9899004`, same camera-height/angle interpolation as `ear.rs::Rule::ear`),
  then calls `(q[0x14746ed58]-8).vt51(..., &s_88, v3+0x28, v3+0x18)` at `0x142d0e42c` (`s_88` = ear position;
  `v3+0x28` = camera forward vector, `v3+0x18` = camera up vector — passed as `v3` of the camera object built
  at `0x142d0e130` from `q[0x14746f648]`/`0x142d0efd0`). The `CSoundEngine` listener setter wrapper is
  `0x1445a5220` (`r1 = 0x15221d440(arg1,arg2,arg3,arg4)`; body of `0x15221d440` is protected ≥0x1478ed000, [WRONG, 2026-12-28 (job 86): `0x15221d440` is plain code below `0x1478ed000`; it normalizes forward/up and builds the 48-byte listener transform passed as command 3/queue 7 via `0x144fc68c0(q[CSoundEngine+0x220], &buf, 3)` at `0x15221d61a`; `0x14e1efdd0` is plain code too — see the job 86 Anno 117 part at the end of this file]
  UNKNOWN); its only caller `0x14e1efdd0` is also protected. **Listener = the ear point on the camera's line of
  sight (NOT the raw camera place and NOT the point the camera looks at; the ear is lowered toward the ground
  by the session rule), turned as the camera looks (forward/up vectors).** `0x142d0e130` also sends the six
  camera/ear RTPCs (`0x142d0e44f..0x142d0e5d0`). [confirmed 2026-12-28 (job 86): listener = ear point on camera line of sight, turned with camera forward/up; exact ear formula in the job 86 Anno 117 part at the end. WRONG: the setter is plain code, see there] The protected setter's storing of these 9 values into the
  listener object fields above is UNKNOWN by direct read, but the fields and caller values are proven.

#### 4. Mode numbers of a node (d)

- **Speaker-panning type (live):** property `0x40` sets `+0x164 & 7` (0..7, modes 0/1/2 used) and property
  `0x45` sets bit 3 (`+0x164 & 8`); `0x14506ad50` stores `+0x164 & 7` as `s_50` and passes it as the
  `AkSpeakerPanningType` argument to `GetSpeakerVolumes2DPan`. Proven behavior: **0** = direct assignment
  (`0x145018830`: pan ignored, mono→stereo L=R=0.70710677f); **1** = balance/fade (`0x145019190`: mono→stereo
  L=sqrt(1-p),R=sqrt(p) with p=(panX+1)/2); **2** = steering (`0x14501a2d0`, separate path; stereo formula
  UNKNOWN). The enum names "DirectAssignment / BalanceFade / Steering" are INFERRED from public Wwise; the
  branches and formulas are PROVEN. (Corrects §127's "position mode numbers INFERRED": the live mode is a
  panning-type dispatch, not an unknown.)
- **Bank positioning mode** (from `place` byte in a bank node; counted as 545 mode 1/2, 24 mode 0, 28 flat in
  the previous check): in 1800 the engine reads it as bits 5..6 (`(place>>5)&3`) into node `+0xB8 & 7`
  (`0x144a02530`: `0x144a025b4/0x144a025dc`); for 117 the corresponding bank-reader function was not located
  (UNKNOWN). Semantic names of 0/1/2 (e.g. "2D / user-defined / 3D") are still INFERRED; only the encoding and
  the 3-D automation branch condition (`(b[node+0xB8]&7)-1 <= 1`, i.e. modes 1 or 2, `0x144a02625`) are PROVEN. **[Job 265, WRONG "not located" 2026-12-31: 117 bank reader found `0x14503a0c0` (Job 60); bit gates `0x14503a130`/`0x14503a162` read second byte only when place&3==3; shared `bank.rs::place` matches; 0x14503a0c0 is below boundary.]**

#### 5. Echo sends (bus props 0x08 and 0x0a) and what the echo is (117)

- **Property → slot (PROVEN bytes).** The node slot table at `0x1453b2de0` (33 int32): 0..5→0..5; 6,7→28
  (dropped); 8→6, 9→7, 10→8, 11→9, 12→10, ..., 28→26; 29..31→28; 32→27. Bytes e.g. `0x1453b2de0:
  00 00 00 00 01 00 00 00 ... 0a 00 00 00 0b 00 00 00 0c ...`. Slots base is `node+0x88`: prop **0x08** is
  slot 6 = `node+0xA0`, prop **0x09** = slot 7 = `+0xA4`, prop **0x0A** = slot 8 = `+0xA8`, prop **0x0B** =
  slot 9 = `+0xAC`, prop **0x0C** = slot 10 = `+0xB0`. `0x145036830`/`0x1450351c0` add bank props, curves and
  states into these slots; `0x145060810` folds parent/bus values into the same slots (`0x145060c94..`). **[Job 264, confirmed 2026-12-31: slot table 0x1453b2de0 33 int entries exact; props 0x08..0x0C→slots 6..10; accumulator 0x145036830; fold 0x145060810 copies resolved block into node+0x88 via 0x14505edd0 at 0x14506089f and adds slot4→slot11.]**
- **Shipped buses and refs (PROVEN files).** Init bank `1355168291.bnk` v0xac (172): 114 buses; `1355168291.json`
  `SoundBanksInfo.SoundBanks[0].Busses` has 33 buses with `AuxBusRefs`; the target aux buses are `FX_REV_EXT_PARK`
  535442016, `FX_REV_DEFAULT` 2042819627, `FX_REV_ENV_DISTANCE` 1288965709, `FX_UX_MENU_GENERIC`
  3010267631, `FX_REV_EXT_CITY`, `FX_REV_EXT_FOREST`, `FX_REV_EXT_MOUNTAIN`, `FX_REV_EXT_BlEED_FX`, etc.
  Examples: `BUILDINGS`→`FX_REV_DEFAULT`, `UNITS`/`env_weather_rain`/`env_weather_wind`/`sfx_incidents`→
  `FX_REV_EXT_PARK`, `env_loc_residence_*`→`FX_REV_ENV_DISTANCE`. All 10 buses with prop `0x08` name a bus in
  the 1st send, all 5 with `0x0A` in the 3rd (previous §127 check; confirms prop `0x08`/`0x0A` = send volumes
  of send slots 0 and 2 into the buses named by the AuxBusRefs list). **[Job 264, WRONG target list 2026-12-31: 33 Init-bus sends target only FX_REV_DEFAULT 12, FX_REV_ENV_DISTANCE 12, FX_REV_EXT_PARK 6, FX_REV_EXT_BlEED_FX 1, FX_UX_MENU_GENERIC 1, Meter 1; FX_REV_EXT_CITY/FOREST/MOUNTAIN are AuxBus objects with 0 Init-bus sends. Bus-level fields: 16-B block of 4 u32 aux-bus IDs in Bus HIRC type8, flag 0x1D&8; d0/d2 = send slots 0/2 (10 prop-0x08 buses d0, 5 prop-0x0A buses d2); level prop values dB; see Job 264.]**
- **What the echo is.** The auxiliary buses carry effect plug-ins named in `1355168291.xml` ObjectPaths:
  `FX_REV_DEFAULT` → plugin 841964842 "Have_U_Ever_Been_Outside (Custom)", LibName `Wwise RoomVerb`, LibId
  7733251; `FX_REV_EXT_CITY` → 786577970 same RoomVerb; `FX_REV_ENV_DISTANCE` → 186982722 "Hall_Conversation",
  RoomVerb; `FX_REV_EXT_MOUNTAIN` → 510123065 "AK_Hamburg_Harburger_See", `Wwise Convolution Reverb` (LibId
  8323075); `FX_REV_EXT_FOREST` → 425123487 `Wwise Parametric EQ` on slot 1 (plus reverb); `FX_UX_MENU_GENERIC`
  → 239669038 "Holy", RoomVerb. So the echo is a **send to an auxiliary reverb/delay bus: the dry bus's signal
  is copied at the send gain (dB in slot 6/8) into the aux bus, processed by RoomVerb / Convolution Reverb /
  EQ / Delay plug-ins and returned through the aux bus's parent chain to the master**; the wet level is the
  send gain plus the plug-in's own wet/dry/reverb settings (plug-in parameter blocks are not decoded here). **[Job 264, 2026-12-31: 117 Init bank v0xac has 18 AuxBus and 34 Fx objects; 13 buses carry a reverb (11 aux: 7 RoomVerb + 4 Convolution; 2 regular: UX_2D_ARTWORK_AMBIENCE Conv 161268980, InternalVoice Matrix 2662085913); 15 aux carry 18 effects, 13 regular buses 15 effects; block slots 6..10 handed to thunk 0x144fe7250→protected 0x156088900 and q[node+0x1d8].vt47 at 0x145060bc9; readable RoomVerb code vtable 0x1453ab9c0/create 0x144fafdb0/process 0x144fafa60 + helpers (wet/dry ramp 0x144fb9580), core/param parser protected 0x155f...; no 1800 formula reused.]**
- **Engine consumer of slots 6..26:** not found below the boundary; `0x145060a67` calls protected
  `0x156088900(s_80, node+0x88, &s_78)` passing the slot array, and the slot array is also passed to
  `node[0x1d8].vt47` at `0x145060bc9`; the code that turns slots 6..26 into extra aux-bus mixes lies in
  protected code or was not located (UNKNOWN). The viewer today has none of it. **[Job 264, confirmed 2026-12-31: call at 0x145060a67 via thunk 0x144fe7250→protected 0x156088900; vt47 at 0x145060bc9; no readable consumer of slots 6..10 → BLOCKED/UNKNOWN.]**

### Anno 1800 (installed Anno1800.exe)

#### 1. Panning state fields, who writes them (a)

- **State object and fields.** The 457 B function `0x144a2e890` reads the 3-D/pan state of a connection's
  source node: live `f[+0x100]` (x/pan X), `f[+0x104]` (y/pan Y), `f[+0x108]` (spread), byte `b[+0x10C]`
  (low 3 bits = mode, bit 3 = 3-D flag), and cached copies `f[+0x110]`, `f[+0x114]`, `f[+0x118]`,
  `b[+0x11C]` (compare at `0x144a2e8af..0x144a2e8f7`; cache copy `movups [r13+110h],xmm0` from
  `[r13+100h]` at `0x144a817b8..0x144a817c8` in `0x144a813f0`). The state pointer passed by `0x144a813f0`
  is `node+0x18` (so on the parameter node the same bytes are `+0x118/+0x11C/+0x120/+0x124`, cached
  `+0x128..+0x134`).
- **The writer is the live property handler `0x1449f4a30`** (613 B; called by `0x1449f5730` — itself called
  from `0x1449f8480`/`0x144a83460`, the virtual property dispatch `0x144a03f40` and `0x144a42e00`), with
  `arg3` = live property id:
  - `0x12` → `f[state+0x100] += value` (`0x1449f4a8f: F3 0F 11 B3 00 01 00 00` store; add at
    `0x1449f4a8b..`, code `f[arg1+0x100]=farg2+f[arg1+0x100]`),
  - `0x13` → `f[state+0x104] += value` (`0x1449f4aa4`),
  - `0x18` → `f[state+0x108] = value` (set, not add; `0x1449f4b26: F3 0F 11 B3 08 01 00 00`),
  - `0x17` → `f[state+0x120] = value`; `0x14/0x16/0x15` → add into `f[q[state+0x160]+4/+8/+0xC]` (three
    curves/values of the attenuation/positioning entry),
  - `0x40` → `b[state+0x10C] = (b&0xF8) | (int(value)&7)` (mode; `0x1449f4b33..0x1449f4b40`),
  - `0x45` → `b[state+0x10C]` bit 3 = `value>0` (3-D flag; `0x1449f4b4b..0x1449f4b62`),
  - `0x41` → `+0x134` bit 7; `0x2E` → `+0x134` bit 6; `0x46` → `0x1449f4e40(state)`.
  The earlier §35 note "storers 0x100..0x10C not found" is corrected: the writes are here (the search missed
  the `0x1449f...` handler). **Which bank node props feed live props 0x12/0x13/0x18 and the earlier
  §9 "props 0x0C/0x0D/0x47" are the same values is not proven** (UNKNOWN; the bank property table
  0x144f79ac0/0x144f79ed0 maps props 0x01,0x07..0x12 to 27 = dropped, so there must be a separate bridge;
  not traced).
- **Reader `0x144a2e890` / multi-listener `0x144a2ea60`:** `0x144a2e890` computes
  `v1=clamp(f[+0x100]*0.005+0.5,0..1)` and `v2=clamp(f[+0x104]*0.005+0.5,0..1)` (constants
  `0.00499999989` at `0x14550d494`, `0.5` `0x14550d700`, `1` `0x14550d868`; code `0x144a2e9b5..0x144a2e9de`:
  `mulss xmm6,[rsi+104h]` etc), spread `= clamp? f[+0x108]*0.01` (`0x144a2e9de: F3 0F 10 B6 08 01 00 00
  movss xmm6,[rsi+108h]`; constant `0.00999999978` at `0x14550d4bc`), mode `b[+0x10C]&7`; then calls
  `0x144a36fe0(v1, v2, spread, mode&7, arg2, i[q[conn+0x58]+0x88], q[conn+0x30], speakerCfg)` at
  `0x144a2ea2c` (`call 0x144a36fe0`). `0x144a2ea60` does the same for multiple emitters/listeners (uses entry
  attenuation values `e+0x30/+0x34/+0x38` selected by conn+0x16C 0/1/2, weights, matrix blend). The result
  matrix is `q[conn+0x30]`; `0x144a813f0` swaps `q[conn+0x30]`/`q[conn+0x38]` (`0x144a81625..0x144a81629`),
  and `0x144a7c050`/`0x144a86dc0` apply both as start/end matrices ramped per source→target channel pair
  (already §35; `idx = aligned(dst)*src+dst`, `start=f[matrixA+idx]*home_10`, `end=f[matrixB+idx]*home_14`).

#### 2. Matrix generator, values and the two-speaker formula (b)

- **`0x144a36fe0(x1, x2, spread, mode, inConfig, outConfig, matrix, speakerCfg)`** (810 B; matrix buffer
  arg7 = `q[conn+0x30]`; arg5 = **input** channel config, arg6 = **output** channel config, proven by the
  mono→stereo branch below). Clears `padded(inCh)*outCh` floats (`memset 0x1443d8b60` at `0x144a37044`).
  If type nibbles `(cfg>>8)&0xF` equal: type==1 standard → `call 0x144a37310` (`0x144a37084`); other type →
  `call 0x144a3a430` (`0x144a37095`, identity/mask copy using table `0x144f7cc38`). If types differ: input
  type 2 (ambisonic) & output not type 2 → `0x144a359f0` (`0x144a370c1`); input type 1 & output type 2 →
  harmonic upmix (`0x144a370ea..`); input type 0 & output type 1 (or reverse) → identity on min channels
  (`0x144a37297..0x144a372ce`); else nothing.
- **Mono→stereo formula (`0x144a37310`, 3572 B).** With `farg1 = panX01` already in 0..1 (normalized from
  `node+0x100*0.005+0.5`), `farg2 = panY01` (0..1), `farg3 = spread01` (0..1), `arg4 = mode`: **[Job 244, WRONG 2026-12-31: spread code is `s = f[state+0x108]*0.00999999978` with NO clamp and used unclamped; 0..1 only if raw 0..100. Stereo/7.1/3.0/LFE formulas confirmed today; 6.1/quad old equations below are WRONG (refute fix, see mark at 0x633/0x603); 5.1 old "2 rear" wording corrected to surround SL/SR; stereo old byte addresses off by one; exact equations in sound.md Job 244.]**
  - output stereo (standard type 1, mask 0x3, default branch `0x144a3775c`):
    `f[matrix+4] = sqrt(farg1)` (R), `f[matrix+0] = sqrt(1 - farg1)` (L). Bytes `0x144a3775c:
    f3 0f 10 05 04 61 ad 00` (load 1.0), `0x144a37763: 0f 57 c9` (xorps x1), `0x144a37766: f3 0f 5c c6`
    (subss x0,x6), `0x144a3776a: f3 0f 51 ce` (sqrtss x1,x6), `0x144a3776e: f3 0f 51 c0` (sqrtss x0,x0),
    `0x144a3777c: f3 0f 11 4d 04`, `0x144a37780: f3 0f 11 45 00`; then `call 0x144a3a700`
    (`0x144a37787`). **L=sqrt(1-p), R=sqrt(p) with p = clamp(x*0.005+0.5,0,1)** — equal power, identical
    law to 117 but p is already normalized from a -100..+100 x.
  - output 7.1 (mask 0x637, `0x144a3744d..0x144a3758e`): `if farg1>0.5: v1=1-farg1, v2=(farg1-1)*farg3+farg1
    else v1=farg1, v2=(1-farg3)*farg1`; `t2=(farg3+farg3)*v1`; `t3=max((farg2*4-1)/3,0)`;
    `f0=sqrt((1-v2-t2)*t3)`, `f4=sqrt(t3*v2)`, `f8=sqrt(t2*t3)`; `t4=max((3-farg2*4)/3,0)`;
    `f12=sqrt(t4*(1-farg1))`, `f16=sqrt(t4*farg1)`; `t5=1-(t4+t3)`; `f20=sqrt(t5*(1-farg1))`,
    `f24=sqrt(t5*farg1)`; then `0x144a3a700`.
  - 0x633 → `0x144a3c620(farg1,farg2,matrix,1587)` (`0x144a375b6`): `t1=max((farg2*4-1)/3,0)`,
    `f0=sqrt((1-farg1)*t1)`, `f4=sqrt(t1*farg1)`, `t2=max((3-farg2*4)/3,0)`, `f8=sqrt(t2*(1-farg1))`,
    `f12=sqrt(t2*farg1)`, `t3=1-(t2+t1)`, `f16=sqrt(t3*(1-farg1))`, `f20=sqrt(t3*farg1)` (plus LFE slot if
    arg4&4). 0x607 (5.0): `0x144a37654..0x144a37688` (3 front + 2 rear with y). **[Job 244, WRONG 2026-12-31 (refute fix): this 6.1 and the quad equations below have shifted slot offsets (real 6.1 masters [0],[4],[12],[16],[20],[24]; real quad [0],[4],[12],[16]) and `arg4&4` zeroes slot 2 (FC), it is NOT an LFE slot (LFE is `0x144a3a700`); Markdown 0x607 wording "3 front + 2 rear" corrected to 3 front + 2 surround SL/SR (`sqrt((1-p)*(1-q))`, `sqrt((1-q)*p)`). Exact equations in sound.md Job 244 §4/§5.]** 0x603 → `0x144a3c4b0`
    (`0x144a376b6`): `f8=sqrt((1-farg1)*farg2)`, `f12=sqrt(farg1*farg2)`, `f(2)=sqrt((1-farg2)*(1-farg1))`,
    `f(3)=sqrt((1-farg2)*farg1)`. 0x7000 (3.0): `0x144a376f2..0x144a3774c`.
  - `0x144a3a700` (101 B) only handles LFE: if input config bit `0x8000`, zero the last output row and if
    output also has LFE set its diagonal to 1.
  - **Mode 0** (`arg4==0` branches to `0x144a37fc2` at `0x144a373d6`): mono input & stereo output
    (`0x144a3803d`, not mask 0x7000) writes `f[matrix]=f[matrix+4]=0x3f3504f3 = 0.70710677f`
    (`0x144a38040 C7 06 F3 04 35 3F`, `0x144a38048 C7 46 04 F3 04 35 3F`), pan ignored; 3.0 output
    (`0x144a38021..0x144a38031`): L=R=`sqrt((1-farg3)*0.5)`, C=`sqrt(farg3)`; mono→mono =1
    (`0x144a3805c`). Non-mono input → `0x144a33f50` downmix (tables `0x144f7c470`, `0x144f7c500`, `0x144f7c410`
    and masks 0x7/4/3/0x63F; 1726 B). **Mode >0**: `0x144a37310` tests `arg4` only once (`test r9d,r9d` at
    `0x144a373d3`); values 1..7 all take the same panning formulas (no mode 2 branch in 1800).
  - Multi-channel input path `0x144a37791` (per-channel gain composition/low-pass mixing; not expanded line
    by line; uses table `0x145e5d...`/`0x144f...` and `0x144a3a700`).
- **2-D pan vtable method `0x144a7be60`** (346 B) normalizes `f[arg2]`, `f[arg2+4]` from -1..1 to 0..1 with
  `(x+1)*0.5` (`0x144a7bf26..0x144a7bf53`) and calls `0x144a36fe0(v5,v6,farg3, 1, inCfg, outCfg, matrix,
  speakerCfg)` — mode hard-coded 1, i.e. the same equal-power law. The axis values from the bank/node state
  are therefore already in -100..+100 before the `*0.005+0.5` in `0x144a2e890`.
- **Connection `+0x78/+0x7C` vs `+0x100/+0x108`:** in 1800 the matrices are `conn+0x30`/`conn+0x38` (pointers
  swapped at `0x144a81625`) and start/end scalar gains are `conn+0x10/+0x14` (current/target) and
  `conn+0x18/+0x1C` (ramp factors), not a `+0x100` pair; the 117 layout differs, do not carry offsets between
  games.

#### 3. Where the listener is and its axes (c)

- **Listener object (constructor `0x144a2e1d0`, 289 B):** fields `+0x60..+0x7F` two 16-byte vectors,
  `+0x80` dword, identity-ish rows `+0x3C..+0x5C` initialized at `0x144a2e2af..0x144a2e2e8`
  (`+0x3C=x, +0x40=-0.0078125?, +0x44=0, +0x48..+0x5C` from vectors); linked in global list
  `[0x1462b8118]`/`[0x1462b8110]`.
- **Transform setter `0x144a30f60`** (194 B, called by `0x144a30f00` from command `0x144a47570` and by
  protected `0x1599f138b`): takes a **9-float transform** at `arg2`: `forward[3]` at +0x0/+0x4/+0x8,
  `up[3]` at +0xC/+0x10/+0x14, `position[3]` at +0x18/+0x1C/+0x20. It copies
  `[arg1+0x60..0x6F] ← [arg2..+0xF]`, `[arg1+0x70..0x7F] ← [arg2+0x10..+0x1F]`, `[arg1+0x80] ← [arg2+0x20]`;
  rows: **forward row `+0x54/+0x58/+0x5C` = arg2[0,4,8]** (`0x144a30fd0/0x144a30fdb/0x144a30fee`),
  **up row `+0x48/+0x4C/+0x50` = arg2[0xC,0x10,0x14]** (`0x144a30fb5/0x144a30fbb/0x144a30fc5`), and
  **right row `+0x3C/+0x40/+0x44` = forward × up** [WRONG, 2026-12-28 (job 86): raw code computes right = up × forward (W × F) at `0x144a30fc1..0x144a31018`; see the job 86 Anno 1800 part at the end] (`0x144a31000`, `0x144a3100e`, `0x144a31018`, exact
  components: `r.x=t3*t5-t2*t6`, `r.y=t1*t6-t4*t3`, `r.z=t4*t2-t1*t5`); **position +0x78/+0x7C/+0x80 =
  arg2[0x18,0x1C,0x20]** (written by the `movups [rcx+70h],xmm1` at `0x144a30f79` and the dword at
  `0x144a30f7d..0x144a30f80`). So the listener position is the 3 floats arg2[0x18..0x20] and its axes are
  forward/up/right as above (matches `0x144a30500` azimuth/elevation reading listener `+0x78/+0x7C/+0x80` and
  rows `+0x3C/+0x48/+0x54`).
- **Where the transform comes from:** the game calls `rdse::CSoundEngine::SetListenerPosition` `0x144020390`
  (854 B; wrapper `0x14076aeb0` in vtable `0x1450d9678`). Its inputs: `arg2` = position (3 floats copied to
  command payload `s_d0..`), `arg3` = camera forward vector (3 floats, `s_e8..`), `arg4` = camera up vector;
  [WRONG, 2026-12-28 (job 86): `0x144020390` computes G = F×U then W = (G×F) normalized (the orthogonal up vector), not right; right = W×F is built later in `0x144a30f60`] it computes the normalized cross product `arg3 × arg4` at `0x14402047f..0x14402052a` (right) and queues the
  9 floats via `0x1449efb30` (`0x14402052a`). The camera/ear updater `0x140269540` computes the ear point with
  `0x14026a280` (SessionSoundConfig asset 9899004: height/angle interpolation, `ear.rs::Rule::ear`), then
  calls the sound-engine listener slot `(q[0x1462d5ba0]-8).vt50(..., &s_68, v3+0x28, v3+0x18)` at
  `0x140269776` (`&s_68` = ear position, `v3+0x28` = camera forward, `v3+0x18` = camera up). Command
  dispatcher `0x144a18fd0` case type 13 builds `s_308=[cmd+0xC]`, `s_2F8=[cmd+0x1C]`, `s_2E8=[cmd+0x2C]` and
  calls `0x144a47570` (`0x144a19c42`), which calls `0x144a30f00`→`0x144a30f60` (`0x144a47622`).
  [confirmed 2026-12-28 (job 86), extended: the ear formula is `0x14026a280` with w = part + (1-part)*by_angle*by_height, raycast base, 30 m clamp; right = up × forward, not forward × up] **Answer: listener = ear point on the camera line of sight (not the raw camera place, not the camera's
  look-at point; ear lowered per session rule), oriented as the camera looks (forward/up), right = forward×up.**
- Azimuth/elevation `0x144a30500`: `rel = emitter(rdx+0x18/0x1C/0x20) - listener(rcx+0x78/0x7C/0x80)`;
  `dA=rel·[+0x3C..+0x44]`, `dB=rel·[+0x48..+0x50]`, `dC=rel·[+0x54..+0x5C]`; azimuth fast atan2(dA,dC),
  elevation poly asin(dB/|rel|) (radians), same in both games (§4e).

#### 4. Mode numbers of a node (d)

- **Bank positioning reader `0x144a02530` (750 B, called from base node reader `0x144a02110` at
  `0x144a022f4`):** reads positioning byte `place` (t1): bit 0 = 3-D/positioning active (sets flags
  `node+0xB0 |= 0x20000FFE` at `0x144a0256c`; if 0 clears `0xDFFFF001`), bit 1 = override/position source
  present (`b[node+0xBD]` bit 1 at `0x144a02590`), **bits 5..6 = position mode stored in `node+0xB8 & 7`**
  (`0x144a025b4..0x144a025bc`: `b[+0xB8] = (b&0xF8)|((t1>>5)&3)`), and if bit 1 then reads byte t3 (+14)
  setting other flags and, **only when `(b[node+0xB8]&7)-1 <= 1` (modes 1 or 2)**, reads the 3-D automation
  block (counts/points at `0x144a02633..0x144a027d2`, stored through `node+0x80`); mode 0 (and bit0=0 "flat")
  has no automation block. This is the encoding behind the earlier count (545 mode 1/2, 24 mode 0, 28 flat).
  (The meaning of 0/1/2 for Anno 1800 is PROVEN since, in 57.5: at the object, beside it, beside the ear.) Older: the names remain **INFERRED** from
  public Wwise names; the encoding and the mode-1/2 branch are PROVEN. The engine consumes the mode at the
  node's runtime state `b[+0x10C]&7` (written by live property `0x40`), passed as the panning-type argument
  to the matrix builder.
- **Panning type behavior in `0x144a37310`:** 0 = direct assignment (pan ignored; mono→stereo 0.70710677f);
  1..7 = the equal-power/pan formulas above. There is no separate mode-2 code path in 1800 (unlike 117).

#### 5. Echo sends and what the echo is (1800)

- **Property → slot (PROVEN table).** 1800's 73-entry `node+0x88` slot table at `0x144f79ac0` (job §35) maps
  props `0x13..0x17` → slots 6..10; **[Job 244, WRONG 2026-12-31: the table maps to slots of the resolved state struct `arg2` (`0x1449ff490(node, state)`), slots 6..10 at `state+0x18..+0x28`; `q[conn+0x58]+0x88` is the channel-config DWORD passed to `0x144a36fe0` (low byte = channel count for early-out size), not a slot base (refute fix read width/name); consumer of slots 6..10 to aux sends still UNKNOWN.]** this is the 1800 equivalent of 117's aux-send volumes (117 uses
  `0x08..0x0C`; **values/offsets differ per game — do not transfer**). In the 216 Init-bank buses §35 counted
  prop `0x13` on 15 buses, `0x14` 1, `0x15` 1; e.g. `3d_music`/`Mid_Impact` carry `0x13`/`0x14`/`0x15`.
  Props `0x08`/`0x0A` in 1800 map to 27 = dropped (not sends; they are the 117 property numbers).
- **Shipped auxiliary buses and plug-ins (PROVEN files).** Init bank `1355168291.bnk` v0x87:
  `IncludedAuxBusses` (XML lines 15-22) = 6 aux buses: `FX_REV_EXT_PARK` 535442016, `FX_REV_EXT_WALD`
  573902860, `FX_MUSIC_REAR_REVERB` 1666979807, `MUSIC_Gramophone_Worldmap` 2005874238,
  `FX_mucho_reverbo` 2094656510, `FX_DELAY_EXT_CITY` 3197392747. `1355168291.txt` lines 1188-1215 list 27
  plug-ins including `Wwise RoomVerb` (48620415 Have_U_Ever_Been_Outside; 268538889 Combat_Distance_Comp),
  `Wwise Matrix Reverb` (2662085913 Large_Church1), `Wwise Convolution Reverb` (2348467270
  HamburgVolksdorferWald_Diffusion, 2592818001 DLC03_mummification_villa_basement, 4022399812
  HamburgStadtpark_Dense_Reflections), `Wwise Delay` (2180422931 One_Tap_Quarter_Second, 1997090256
  bink_movie8_square_delay), `Wwise Parametric EQ`, compressors/limiters/meters. So the 1800 echo is likewise
  **an aux-bus send+return with reverb (RoomVerb / Matrix Reverb / Convolution Reverb) or Delay plug-ins**;
  the bus sends named in §9 (sounds via their bus or own override to `FX_mucho_reverbo`, `FX_REV_EXT_PARK`,
  `FX_REV_EXT_WALD`, `FX_DELAY_EXT_CITY`, `FX_MUSIC_REAR_REVERB`) are these auxiliary buses. Plug-in
  settings are not decoded (UNKNOWN). **[Job 244, WRONG 2026-12-31: Init bank `1355168291` txt/HIRC has 26 Fx objects (10 FxShareSet + 16 FxCustom), not 27; no Convolution Reverb exists in the Init bank (2348467270/2592818001/4022399812 have 0 hits there); the 6 aux buses reference: FX_REV_EXT_PARK → PEQ 1759944409, FX_REV_EXT_WALD → PEQ 425123487, FX_MUSIC_REAR_REVERB & FX_mucho_reverbo → RoomVerb 48620415, MUSIC_Gramophone_Worldmap → PEQ 2689776683, FX_DELAY_EXT_CITY → Delay 2180422931; Matrix Reverb 2662085913/Compressor/Limiter/Meter are not on aux buses; 268538889 is Wwise Compressor (0x6C), not RoomVerb; raw parameter blobs in sound.md Job 244.]**
- **Aux-send block in the bank reader:** base node reader `0x144a02110` calls virtual method `0x144a01e00`
  (slot +0x200) which reads a flag byte and, when bit 3 is set, reads **four dwords** into an array at
  `node+0xA0` (`0x144a01ee2..0x144a01f48`) and sets flags in `node+0xB0/+0xBE` — consistent with a four-slot
  aux-send structure; the exact binding of those four dwords to the send gains and the mixer consumer of
  slots 6..10 were not followed (UNKNOWN). The viewer has no echo sends. **[Job 244, WRONG 2026-12-31: `node+0xA0` is a POINTER to a heap array allocated by `0x1449ba270` (4 dwords when flag bit3 set, else 4 zeros), and a 5th dword is always read into `node+0xB4`; flags: `i[node+0xB0]` bit 0x200000 = t1&1, `b[node+0xBD]&1 = (t1>>1)&1` (old `+0xBE` WRONG, refute fix), bits 0x83C00000=t1&4, 0x40000000=t1&0x10; binding of the 5 dwords to send gains still UNKNOWN.]** **[Job 264, updated 2026-12-31: first four dwords = aux-bus IDs in send-slot order (state+0x6c..0x78 / PBI+0xcc..0xd8), 5th unbound; consumer chain found 0x1449f3ad0→0x144a81860→0x144a424f0/0x144a74e00→0x144a81c20 (t7/gain/dB+level); live Init bank 1355168291 has 6 AuxBus: 2 RoomVerb (REAR_REVERB, mucho), 3 PEQ, 1 Delay; reverb buses 3 incl. regular InternalVoice Matrix Reverb 2662085913; no Convolution in live bank; DSP formula NOT FOUND beyond raw blob (no plugin DLL; Wwise statically in exe).]**

### Viewer status and gaps (source read, read-only)

- **117:** `rust/sound/src/mixer.rs` lines 114-118 add every frame to both channels with the same gain
  (`to[0] += f64::from(own[0]) * gain; to[1] += f64::from(own[1]) * gain`); `timeline.rs` has no pan fields;
  `bank_172.rs`/`bank_135.rs` do not read positioning/pan state (Rust `bank.rs::place` only reads the
  attenuation flag/extras); `ear.rs` computes distance/azimuth for curves only. So **side is missing in both
  games**: every sound is mono-centred; a workshop at the left edge plays in the middle. **Echo is missing**
  in both (no aux-bus sends, no reverb/delay bus processing). `rules_117.rs`/`rules_1800.rs` `GAIN = 6.0 dB`
  remains a viewer choice.
- **What to build for side (from this section):** read the node's panning/positioning values (117 live
  `+0x154/+0x158/+0x15C/+0x160/+0x180/+0x164` via props 0x25/0x26/0x27/0x2B/0x2C/0x40/0x45; 1800 live
  `+0x100/+0x104/+0x108/+0x10C` via props 0x12/0x13/0x18/0x40/0x45), normalize as each game does
  (`*0.01` 117; `x*0.005+0.5`, spread `*0.01` 1800), and for a mono source to stereo apply
  **equal-power L=sqrt(1-p), R=sqrt(p)** (117 p=(panX+1)/2; 1800 p=clamp(x*0.005+0.5)). 1800 mode 0
  (`+0x10C&7 == 0`) gives 0.70710677 to both. For stereo/multi-channel sources the 1800 path `0x144a37791`
  and the 117 3-D path remain to be implemented from `0x144a37310`/`0x145016410` (evidence addresses above).
- **Residual UNKNOWNs:** (117) protected connection creator and matrix-pointer allocation (`0x15625ee10`,
  `0x15625f930`), protected `0x15601e340` and `0x15619cee0` bodies, stereo formula of mode 2 `0x14501a2d0`,
  full 3-D equations of `0x145016410`/`0x144fd8a50` and the writer of `0x1450109e0`'s pan-struct fields,
  bank positioning-mode reader in 117, slot 6..26 aux-send mixer consumer. (1800) full multi-channel
  `0x144a33f50`/`0x144a359f0` equations line by line, bridge from bank props 0x0C/0x0D/0x47 to live props
  0x12/0x13/0x18, aux-send four-dword block binding and slot 6..10 consumer, plug-in parameter values of all
  reverb/delay buses. Enum display names (AkSpeakerPanningType, position mode semantics) are INFERRED from
  public Wwise; every address/branch/formula above is in the respective installed exe. **[Job 265, updated 2026-12-31: lines 1930-1933 outdated — `bank.rs::place` reads panning/by_place/around/path, `mixer.rs` consumes `Sides` for 1800, `side.rs` exists (1800 only, 2×2); still true for 117: no `sides` in `rules_117.rs`, falls back AS_IT_IS; output/mixer/frames still stereo-only (`clip.rs` drops >2 source channels). Lines 1937-1943 incomplete: 117 has types 0 direct (L=R=0.7071), 1 balance (mono `sqrt(1-p)`, `sqrt(p)`; 2ch→5.1/6.1/7.1 front pair with √2 norm), 2 steering (own path `0x14501a2d0`); lines 1944-1951 predate 60.5/Job 265; protected `0x15601e340`/`0x15619cee0`/`0x156198bc0`/`0x15619a040` bodies UNKNOWN; speaker angles placed path NOT FOUND both games (1800 `q[device+0x40]` writer `0x144a3e2f0` jmp protected `0x1598abac0`; 117 `0x156198bc0`); see Job 265.]**

## Anno 1800: when `ProjectileLaunch` and `ProjectileVolley` are heard (job 45, 2026-12-27, installed exe + shipped assets)

Installed `tools\Anno1800.exe`, read with `anno_research bytes/code/short/callers/refs`, plus the shipped
`assets.xml` (`data/config/export/main/asset/assets.xml`). This is Anno 1800 only.

### 45.1 Where the three lists live and how an event number picks one (PROVEN)

- **XML → template data:** the asset `<SoundEmitter>` parser `0x1420dc520` (table `0x1452c1ba8`) stores
  `ProjectileSounds` at template `+0x178`. For that child it calls `0x1420d5880(v59+0x178, parser, 0)` at
  `0x1420dd453`. `0x1420d5880` fills three `std::vector<int>` GUID lists at `+0x178` (ProjectileLaunch),
  `+0x190` (ProjectileImpact), `+0x1a8` (ProjectileVolley):
  - Launch tag parsed at `0x1420d58bc..5d60`; its `Item`/`Sound` IDs are appended to `[arg1+0..+0x10]` at
    `0x1420d5c73..d18`.
  - Impact tag parsed at `0x1420d6124`; appended to `[arg1+0x18..+0x28]` at `0x1420d6139..149`.
  - Volley tag parsed at `0x1420d6212`; appended to `[arg1+0x30..+0x40]` at `0x1420d6523..533`.
  - (The older single-`Sound` helper `0x1420d6690` calls the same `0x1420d5880`; shipped multi-shot assets use
    the `<Item><Sound>` form.)
- **Event numbers → lists:** a sound-emitter component (component number `665` on an entity, returned by the
  entity's `vt3(665, 1)`) resolves its SoundEmitter template pointer via `0x142023b90`. The dispatcher
  `0x140db97c0(outVector, soundIdOrAsset, soundEmitterTemplate, eventId, variant)` switches on the event number
  (`home_20 = arg4`). Relevant cases and exact bytes:
  - event **9** → template `+0x178..+0x180` (`0x140db9e88 4d 8b b7 80 01 00 00 49 8b b7 78 01` = **ProjectileLaunch**);
  - event **10** → template `+0x190..+0x198` (`0x140db9ed8 4d 8b b7 98 01 00 00 49 8b b7 90 01` = **ProjectileImpact**);
  - event **11** → template `+0x1a8..+0x1b0` (`0x140db9f28 4d 8b b7 b0 01 00 00 49 8b b7 a8 01` = **ProjectileVolley**);
  - other known event numbers select the other sound lists (0 ActiveSounds +0x10, 1 +0x70, 2 +0x88, 3 +0x58,
    4 +0xd0, 5 +0xe8, 6 +0x208, 7 +0x28, 8 +0x160, 12 +0x1c0, 13 +0x1d8, 14 +0x40, 15 +0x1f0, 16 +0x220,
    17 +0xa0, 18 +0xb8, 19 +0x250, 20 +0x268, 21 +0x280, 22 +0x2b0, 23 +0x2c8, 24 +0x298, 25 +0x148,
    26 +0x130, 27 +0x118; fallback +0x100 and the `0x140dba37b` special path).
    **confirmed 2026-12-27** (the whole table 0x140dba4cc read again). The special path at `0x140dba37b` is that of event 3:
    it adds the list +0x100, `BuildSuccessfulUnique`, when none of its kind stands yet. What each number means: below, "Built, upgraded, fallen".
- **Play / stop wrappers:**
  - `0x140db8630(component, eventId, variant=0xFFFFFFFF)` at `0x140db8695` resolves the vector and for each
    sound GUID calls `0x140db8770(component, id)` at `0x140db86e3`; `0x140db8770` calls
    `0x140c427f0(sessionSound, id, q[component+8], 0)` (PlaySoundEffect by sound asset at the owner entity).
  - `0x140db87e0(component, eventId)` at `0x140db8842` resolves the vector and calls
    `0x140c44310(sessionSound, id, q[component+8])` per GUID (`0x140db8896`); `0x140c44310` calls
    `0x14401f7c0` (`rdse::CSoundEngine::StopSound`, at `0x140c44438`/`0x140c4444e`) — it stops the list's sound.

### 45.2 `ProjectileLaunch`: once per projectile, at the projectile's own start (PROVEN)

- Spawn path: `0x1413b5200` (called from `CPropertyAttacker::TickLaunchAttacks` via
  `0x140cfbeb0` loop, and from other spawn paths) creates the projectile object (`0x14088ae60` at `0x1413b56a3`)
  and calls projectile setup `0x140d8dff0` at `0x1413b56de` (the function stores `world start` at
  `CPropertyProjectile+0xA0..+0xA8`, `0x140d8e03b..047`). Other setup callers: `0x1413c3dc0` at
  `0x1413c4088` and `0x140d133b0` at `0x140d137c9`.
- `0x140d8dff0` gets the projectile entity's component 665 (`q[rbx+8].vt3(665,1)` at `0x140d8e424..436`,
  result `rdi`), calls `0x140db9190(rdi, [r12+0xb54], [r12+0xb58 + i16(w[arg1+0x98])*4])` at `0x140d8e47f`
  (sets a Wwise switch through `0x140c448b0`/`0x14401fd90`; `arg1+0x98` is 4 or 5 from the height test at
  `0x140d8e3a0..a8`), then plays event 9:
  `0x140d8e484 ba 09 00 00 00; 44 8d 42 f6; 48 8b cf; e8 9b a1 02 00` =
  `0x140db8630(component, 9, 0xFFFFFFFF)` at `0x140d8e490`.
- Therefore **`ProjectileLaunch`** (event 9, the **projectile asset's** `<SoundEmitter><ProjectileSounds>
  <ProjectileLaunch>` list) is played **once for each projectile when it is spawned**, at the projectile's
  own sound emitter (its world start = muzzle/launch point).
- At `CPropertyProjectile::OnImpact` `0x140d8e4e0`, the same projectile component **stops event 9** first:
  `0x140d8e54d 8d 53 09; 48 8b c8; e8 88 a2 02 00` = `0x140db87e0(component, 9)` at `0x140d8e553`; later in
  the same function it plays event 10 (`0x140d8ebde ba 0a 00 00 00; 44 8d 42 f5; 48 8b c8; e8 41 9a 02 00` =
  `0x140db8630(component, 10, 0xFFFFFFFF)` at `0x140d8ebea`), i.e. `ProjectileImpact`.
- Shipped example: asset `101955 Big_Bertha_Shell` (`Template>Projectile`, assets.xml line 631985) has
  `<SoundEmitter><ProjectileSounds><ProjectileLaunch><Item><Sound>235849</Sound>` and `ProjectileImpact`
  `<Sound>235848</Sound>` (no volley).

### 45.3 `ProjectileVolley`: once per firing batch, at the attacker (PROVEN)

- `CPropertyAttacker::TickLaunchAttacks` `0x140cf9980` calls `0x140cfbeb0` (`ProjectileLaunchinformation`
  builder) at `0x140cfa0a1` (primary launch) and at `0x140cfa2b1` (each additional target taken from the
  target list `[s_278]` in the `v41` loop). Entry guard `0x140cfbf23..28`:
  `cmp dword [r13+34h],0; jg return` (`arg1+0x34 > 0` skips the whole launch/volley block).
- `0x140cfbeb0` resolves the projectile asset GUID `r16 = 0x140cfaa10(arg1)` at `0x140cfc391` (attacker data
  `+0x48`, overridden by component 846's variation list at `0x140cfaa52..9f`), resolves its template
  `s_590 = 0x142341d50(r16)` at `0x140cfc39b` (`0x142341d50` = asset lookup `0x1462da330.vt3` →
  `0x14200ff90`), builds launch offsets with `0x140cf9650` at `0x140cfc26b`, and runs the spawn loop
  `0x140cfcb70..0x140cfcea9` calling `0x1413b5200` at `0x140cfce79` for each projectile.
- **After the spawn loop** (both `s_580 <= 0` and `> 0` join at `0x140cfceb2`):
  - `0x140cfceb2..cec4` gets the **attacker's** component 665: `q[arg1+8].vt3(665,1)` → `r38`;
  - `0x140cfced2..ced4` gets the projectile asset's SoundEmitter template:
    `v108 = 0x142023b90(q[s_590+8])`;
  - if both are non-null (`0x140cfcee1/ceea`), it calls
    `0x140db97c0(&s_4e0, s_548, v108, 11, 0xFFFF)` at `0x140cfcf08` — event **11 = ProjectileVolley** from
    the **projectile asset's** list;
  - `0x140cfcf20..cf2e` loops the returned GUIDs and calls `0x140db8770(r38, i[v110])` at `0x140cfcf25`,
    i.e. PlaySoundEffect on **`r38`, the attacker's sound emitter component**. So the volley sound is heard
    **at the attacker** (shooter), not at the muzzle and not at the target; it is one sound for the batch,
    not one per projectile.
- **Condition between launch and volley:** the exe has **no branch on number of shots, weapon kind or
  "first shot"** selecting between the lists. Both are straightforward per firing: each projectile's setup
  plays event 9 (`Launch`) unconditionally if the projectile asset's Launch list is non-empty, and each
  `0x140cfbeb0` run plays event 11 (`Volley`) unconditionally if that projectile asset's Volley list is
  non-empty. The choice is in the shipped asset data: the 14 assets that name `ProjectileVolley` (102032
  Medium_Multi_Shot, 102034 Large_Multi_Shot, 102217 Puckle_Gun_Shot, 102285 Line_Ship_Multi_Shot_01, 102618
  Large_Multi_Shot_Ridiculous, 2037 Flak_Gun_Shot, 102340 LargeMultiHowitzer, 191508 RocketShipProjectile /
  RocketProjectile, 1047 Bombs Drop Projectile, 1048 Sea Mines Drop Projectile, 1049 Flyers Projectile, 1050
  Care Packages Projectile, 1051 Water Drop Projectile) put the single volley sound on the projectile
  template; e.g. 102034 (assets.xml line 631955, `Name Large_Multi_Shot`) has only `ProjectileImpact`
  `<Sound>235846</Sound>` and `ProjectileVolley` `<Sound>235847</Sound>` (no Launch), while 101955 has only
  Launch/Impact (no Volley). If an asset carried both lists, both would play (one launch per projectile at
  its start, one volley per firing batch at the attacker).
- **Byte checks:** `0x1420dc520` call at `0x1420dd453`; `0x1420d5880` vector writes at `0x1420d5c73`,
  `0x1420d6139`, `0x1420d6523`; event switch bytes at `0x140db9e88`, `0x140db9ed8`, `0x140db9f28`; spawn sound
  `0x140d8e484`/`0x140d8e490`; stop on impact `0x140d8e54d`/`0x140d8e553`; impact `0x140d8ebde`/`0x140d8ebea`;
  volley `0x140cfceb2`, `0x140cfced4`, `0x140cfcf01..08`, `0x140cfcf20..2e`; component lookup `0x142023b90`
  (665) at `0x142023bb2`; `0x140db8770` → `0x140c427f0`; `0x140db87e0` → `0x140c44310` → `0x14401f7c0`
  StopSound.

### 45.4 What the viewer does (read-only, 2026-12-27) and UNKNOWNs

- `rust/sound/src/happens.rs` `What` has `Launch`, `Impact`, `Ruined`, `Moves` only; there is **no Volley**.
  `rust/sound/src/rules_1800.rs:380..386` maps Launch/Impact to `projectilesounds/projectilelaunch` and
  `projectilesounds/projectileimpact`; `rust/app/src/show.rs:74..87` reports `What::Launch` for every shell,
  bomb and rock and `What::Impact` for every hit (at muzzle/from/end place). `rust/sound/src/index.rs:253`
  already indexes arbitrary sound-list paths and reads the SoundEmitter XML lists, but no caller asks for
  `projectilesounds/projectilevolley` and the attacker's place is not carried in `Moment` as the volley
  place. The engine's stop of the Launch list at impact (`0x140db87e0(component, 9)` at `0x140d8e553`) is
  also not represented in the viewer (events are played once at their moment).
- **UNKNOWN / not followed:** meaning of `CPropertyAttacker+0x34` beyond its entry gate `>0` (updated in
  `0x140cf8e40`, not decoded here); whether any of the 14 volley assets also carry a Launch list (not
  enumerated all); the exact selection rules for the additional-target loop at `0x140cfa0e0..2b1`; the
  meaning of `arg2 = s_548` inside `0x140db97c0` beyond passing the projectile GUID (only the event list and
  play/stop calls were followed).

## Anno 1800: sequence sound elements (TrackElement type 3) — where the Wwise event is posted and what hides it (plan line 36, 2026-12-27, installed exe)

**Exe.** Installed `Anno1800.exe` (Steam `Bin\Win64`, 430,808,600 B, 2026-11-26). Every address below was
checked with `anno_research.exe 1800 code/bytes/slots/short/refs`; no Anno 117 address or rule was used.
The older note "NOT FOUND (1800): the function that posts the Wwise event of a type 3 element" is
answered: the sound path is **not** in the sequence event loop `0x141dbc1d0` (it does nothing for type 3);
it is `0x141dbcb70` (activation) and `0x141dbc040` (per-tick) → `0x141dbca00` → the sound interface
`[0x1462d7748]+0xe8` (`CSoundInterfaceImpl`, vtable `0x145111888`) → queued command type 2 → drained by
`0x140c48f10`/`0x140c49780` → `0x140c427f0` → `0x140c439e0` → `0x144021a20` → `0x14401f530` (Wwise post).

### 1. Layout and the type-3 set (PROVEN)

- Type-3 vtable `0x1451fa5b0`; slot 1 `0x140401a60` = `B8 03 00 00 00 C3` (kind 3); slot 3 reader
  `0x141dbd170` (180 B): `lea r8,[rcx+8]` `0x141dbd17d` → `0x1400903e0` "StartTime" `0x1450df3b0`
  (`+0x08`, 0x141dbd191); `+0x0C` EndTime "EndTime" `0x14510ba68` (`0x141dbd1a7`); `+0x10` GUID "GUID"
  `0x1450580ec` (`0x141dbd1bd`); `+0x14` Looped via bool reader `0x140077d90` "Looped" `0x1451127e8`
  (`0x141dbd1d3`, 1 byte); `+0x18` ModelID (`0x141dbd1e9`), `+0x1C` SkeletonID (`0x141dbd1ff`), `+0x20`
  BoneID (`0x141dbd21f`, tail-jump `E9 BC 31 2D FE` to `0x1400903e0`).
- Sequence finalize `0x141cc9800` clears `config+0x40` map and `config+0x50` set, walks all tracks, inserts
  every element into the StartTime map, sets duration `max EndTime` (`config+0x1C`), and for every element
  with `vt1()==3` inserts the element pointer into the **set at `config+0x50`**:
  `0x141cc993a: ff 50 08 83 f8 03 0f 85 ab 00 00 00` (`call [rax+8]; cmp eax,3; jne`) → insert
  `0x140070e90(arg1+0x50, …)` at `0x141cc99ec` (node key `q[node+0x20]=element`, `0x141cc99c1`). This set is
  the runtime sound path's list (`0x141dbcb70` reads `config+0x50` at `0x141dbcc01: 48 8B 5B 50`).

### 2. Runtime trigger and Wwise post (PROVEN)

**(a) Activation / first tick — `0x141cc1b00` and `0x141dbcb70`.**
`0x141cc1b00(object)` (called at object placement `0x141e659f9` in `0x141e659b0`, and from the sequence
manager's activation check `0x141c60aa0` at `0x141c60af6`) walks the object's active sequence nodes
(`q[obj+0x28]` list) calling **`0x141dbcb70(node)`** at `0x141cc1b23`, recurses into child nodes with
`vt1()==1` and `+0x30` (`0x141cc1b6f`), then sets `b[obj+0x48] |= 4` at `0x141cc1b37`
(`80 4F 48 04`). The node clock `0x141dbb960` repeats the call on the first tick only while that bit is
set: `0x141dbb9ea: 41 F6 46 48 04; 74 08; call 0x141dbcb70` at `0x141dbb9f4` (`E8 77 11 00 00`).

`0x141dbcb70(node)`:
- Returns immediately if the sound interface is absent (`[0x1462d7748]+0xE8 == 0`, bytes
  `0x141dbcb9c: 4C 8B B8 E8 00 00 00; 4D 85 FF; je …`) or the set is empty.
- Walks the set `config+0x50` (`0x141dbcc01: 48 8B 5B 50; 48 8B 1B`), nodes keyed by element pointer.
- Keeps a vector of 24-byte **source records** at `node+0x58..+0x68`, sized to the set count. For each
  element it looks up a record by the triple (ModelID `elem+0x18`, SkeletonID `elem+0x1C`, BoneID
  `elem+0x20`): `0x141dbcc4e..69` (`mov r9d,[rdi+18h]; cmp [rcx-8],r9d; … mov eax,[rdi+20h]; cmp [rcx],eax;
  … mov eax,[rdi+1Ch]; cmp [rcx-4],eax`).
- New record: zeroed; model resolved only if `layer+8 != 0` and `ModelID != -1` via
  `0x141cbfb90(layer, 2, ModelID)` (`0x141dbccc5`); fields stored `record+0x00=model`,
  `+0x08=ModelID`, `+0x0C=SkeletonID`, `+0x10=BoneID` (`0x141dbcccce..CE1`); then registered through sound
  interface **slot 1** (`+0x08 = 0x140c49190`): `0x141dbcd0e: 41 FF D1` → enqueues command type 0 →
  `0x140269a50` inserts the record into the session map `session+0x98` (`0x140c8de90`).
- **Looped elements start here:** `0x141dbcd11: 80 7F 14 00 74 0B` (`cmp byte [rdi+14h],0; je skip`);
  if Looped ≠ 0: `mov rdx,rdi; mov rcx,rbp; call 0x141dbca00` at `0x141dbcd1d` (`E8 DE FC FF FF`).
  StartTime/EndTime are not tested for looped elements: **a looped type-3 sound starts at activation**
  (once per element in the set; later ticks do not start it again).

**(b) Per-tick one-shot — `0x141dbbd40` → `0x141dbc040`.**
The clip-window builder `0x141dbbd40` (called by the node clock at `0x141dbbaf5`) offers elements of the
StartTime map to `0x141dbc040(node, event)` at `0x141dbbe5c` (loop-wrap branch) and `0x141dbbf91`
(normal branch), using absolute times `StartTime + duration*loop` (so non-looped elements are offered once
in every loop pass). `0x141dbc040`: `vt1()==3` branch at `0x141dbc078`:
`mov rdx,[rbx+10h]` (`0x141dbc07e`); `0x141dbc082: 80 7A 14 00` (`cmp byte [rdx+14h],0`);
`0x141dbc086: 0F 85 31 01 00 00` (`jne 0x141dbc1bd`, looped: already handled, return true); else
`0x141dbc08C..09E: … E9 5D 09 00 00` tail-jumps to **`0x141dbca00`**. So a non-looped type-3 element is
fired when the clock window builder accepts its StartTime window.

**(c) `0x141dbca00(node, element)` — the sound trigger.**
- `arg2 == 0` → false (`0x141dbca14..17`). Sound interface pointer `r14 = q[q[0x1462d7748]+0xE8]`
  (`0x141dbca24: 4C 8B B0 E8 00 00 00`); if null → true without playing (`0x141dbca2e je 0x141dbcb4c`).
- Source record `r15 = 0x141dbd0c0(node, element)`: scans `node+0x58..0x60` by 24 bytes for
  `record+8 == elem+0x18`, `record+0x10 == elem+0x20`, `record+0xC == elem+0x1C`
  (`0x141dbd0f4..0x141dbd10c`); **if no record → return false, no play** (`0x141dbca3f je 0x141dbcb5d`).
  Every element of the set gets a record in (a) (even with ModelID=-1 / model 0) as long as the interface
  exists, so this normally succeeds.
- **100 ms late rule** (`0x141dbca45..58`): `ecx = cvttss2si(f[node+0x3C]) - i[element+8]` (sequence-local
  time ms minus StartTime); `js play` (negative → before start), `cmp ecx,64h; jbe play` (0..100 ms → play);
  else `cmp byte [element+0x14],0; je 0x141dbcb4c` → **one-shot more than 100 ms late is dropped (still
  returns true); looped is never late-dropped**.
- Optional position before play: if `layer = q[node+0x10]` and `q[layer+8]` non-null, walks its linked list
  for a node with `vt1()==11` (`0x141dbca87..9C`); if found, copies 3 floats from `[v3+0x78]` and calls
  interface **slot 6** (`+0x30 = 0x140c49590`, command type 5 = set source position) at
  `0x141dbcb0e: 41 FF D2` (`[rsp+20]=1`).
- **Play:** loads interface vtable, `r10 = q[rax+0x18]` (slot 3 = `0x140c492f0`), `edx = i[element+0x10]`
  (GUID), `r8 = r15` (record), `r9d = frame`, `[rsp+20] = 0`; call at `0x141dbcb44: 41 FF D2`.
  `0x140c492f0` pushes a 0x30-byte command into the interface's ring buffer (critical section
  `0x144ec95d0/d8/e0`): `0x140c49372: 41 C6 02 02` (type 2), `+4` frame (`0x140c49376`), `+8` record
  (`0x140c4937A`), `+0x10` GUID (`0x140c4937E: 41 89 52 10`), `+0x14` 0 (`0x140c49382`).

**(d) The sound interface and its command queue (PROVEN).**
Created in `0x140768310`: `0x14076835C: 48 8D 05 25 95 9A 04` (`lea rax, 0x145111888`) stored to object
(`0x140768364`), pointer stored to `[0x1462d7748]+0xE8` at `0x14076846A: 48 89 B0 E8 00 00 00`;
cleared in `0x140768960` at `0x1407689C8`. Vtable `0x145111888` slots 0..7:
`0x140c48cb0, 0x140c49190, 0x140c49240, 0x140c492f0, 0x140c493f0, 0x140c494e0, 0x140c49590, 0x140c49680`.
Each slot writes command byte 0,1,2,3,4,5,6 respectively (e.g. slot 2 `0x140c492A6: C6 02 01`, slot 3
`0x140c49372: 41 C6 02 02`, slot 6 `0x140c4961A: 41 C6 02 05`). Per-frame tick `0x14076aa80` calls
`0x140c48f10(interface)` at `0x14076ACA6`; it drains commands and calls `0x140c49780(interface, cmd)` at
`0x140c4909E` (also `0x140c48d60` at `0x140c48E74`). `0x140c49780` switches on `b[cmd]` 0..6:
- 0 → `0x140269a50` register source record in session map (vt1, at activation);
- 1 → `0x140269b90` → `0x140c41fa0(session, record)` remove source (vt2, on node reset);
- 2 → `0x140269ce0(session, edx=i[cmd+0x10] GUID, r8=q[cmd+8] record, r9d=i[cmd+0x14])` at
  `0x140c497F1: E8 EA 04 62 FF` (**play**, this is our post);
- 3 → `0x140269d20` → `0x140c44310` stop sound asset by GUID at source;
- 4 → `0x140269d60` stop source sounds (vt5, on sequence stop);
- 5 → `0x140269bd0` → `0x140c424a0` update source position (vt6);
- 6 → `0x140269f50` event id at cmd+0x18 at source.

**(e) Play path to Wwise (PROVEN).**
`0x140269ce0` (`0x140269d02..0D0C`) calls `0x140c427f0(q[session+0x80], GUID, record, 0)`.
`0x140c427f0`:
- Resolves the Audio asset by GUID: `0x140c42820..2A: 48 8B 0D 09 7B 69 05 48 8B 01 FF 50 18` = asset
  manager `0x1462da330.vt3(rdx=GUID)`; `0x142022f90(asset)` at `0x140c42839` returns the Audio template
  (reads asset `+0x10`, `+0x30`).
- Uses Audio template fields: `+0x14` byte at `0x140c428B0` (2D-vs-3D branch: non-zero → queues GUID keyed
  by asset entry at `0x140c428F8`; zero → source-position branch), `+0xD8` float checked against `-1` at
  `0x140c4284A..59`.
- Looks up the source record in session map `session+0x98` via `0x1409055c0` at `0x140c4286E` keyed by
  record pointer; the entry supplies the position (`+0x18..+0x24`) and per-entry started-event list.
- Calls `0x140c439e0(session, &pos, audioTemplate, GUID, arg4)` at `0x140c428EB` (r9d = GUID, `[rsp+20]` =
  0). `0x140c439e0`: checks `b[session+0x19A8]` (early release path at `0x140c43A0D`), checks
  `b[source]==0` (`0x140c43A5C..62`), distance² of source position against
  `(f[audio+0xD4] + f[audio+0xD8])²` from listener position `f[session+0x68/+0x6C/+0x70]`
  (`0x140c43AB4..0x140c43B05`); then Wwise id `eax = 0x142040c10(edx=GUID)` at `0x140c43BCB`
  (`0x142040c10`: asset vt3 → `0x142024490(asset)` → `i[+0x10]`; `0x140c43BC1..C8` loads source anchor
  `rdi = [q[r14]+8]`) and calls **`0x144021a20(q[0x1462fa080], &anchor, eax, rdi, r12d=GUID, [rsp+20])`**
  at `0x140c43BEC: E8 2F DE 3D 03` (bytes `0x140c43bc1..`). `0x144021a20` calls the Wwise play helper
  **`0x14401f530`** at `0x144021A73: E8 B8 DA FF FF` (`PlaySoundEffect`; same wrapper used by
  `0x14076b0f0`/SoundEmitter lists), with tracking helpers `0x1440233b0/0x1440234a0/0x144023540`.

**(f) Stop and source removal (PROVEN).**
- **Sequence stop / end limit:** node clock calls `0x141dbbba0(node,0)` at `0x141dbbb59` when
  `now >= node+0x24`; sequence stop/reset `0x141cc09f0` also calls it at `0x141cc0A8B`. `0x141dbbba0`
  first calls `0x141dbc550` for each `node+0x48` event (`0x141dbbbdb`; type 3 is a no-op there), then for
  each 24-byte record in `node+0x58..0x60` calls interface **slot 5** (`+0x28 = 0x140c494e0`, command
  type 4) with `(record, frame)` at `0x141dbbc5D: 41 FF D1` (`0x141dbbc30..68`, stride 0x18, count
  `(end-begin)/24`). Drainer case 4 → `0x140269d60(session, record)` at `0x140c4981C`: looks up the source
  entry; if it has started sounds calls `0x140c44de0(session, record, 0, list)` at `0x140269E0C` and
  `0x14401f9c0(q[0x1462fa080], record)` at `0x140269E41` (stops/reset Wwise voices of that source).
- **Node removal / reset:** `0x141dbcda0(node)` iterates `node+0x58` records calling interface **slot 2**
  (`+0x10 = 0x140c49240`, command type 1) at `0x141dbce2D: 41 FF D1`, then clears the vector
  (`0x141dbce48: [node+0x60]=[node+0x58]`). Drainer case 1 → `0x140269b90` → `0x140c41fa0(session, record)`
  removes the source from the map.
- **No EndTime stop for type 3:** the event loop `0x141dbc1d0` never calls `0x141dbc550` for type 3 (its
  `bit0` is never set), and nothing stops a type-3 sound at `element+0xC` EndTime. One-shots last as long as
  the Wwise event; looped sounds run until sequence stop/end limit (slot 5 → `0x140269d60`) or node
  removal (slot 2 → `0x140269b90`).

**(g) ModelID / SkeletonID / BoneID are the sound's source, not a second sound (PROVEN).**
They only select the 24-byte source record (a model pointer + three IDs) whose transform positions the one
Audio asset of `GUID+0x10`. Per frame `0x141dbce60(node, ctx)` walks the records: `q[t1]` is the model;
`i[t1+0xC]` SkeletonID, `i[t1+0x10]` BoneID; if both != -1 it calls
`0x141cac750(model, SkeletonID, BoneID, &out, 1)` at `0x141dbcf23` (bone pose), else
`0x141cadf70(model)` + `0x141cabde0` + `0x141caef40` at `0x141dbcf6A..0x141dbd024` (model pose); then
calls interface **slot 6** (`0x140c49590`, command type 5) at `0x141dbd05C: 41 FF D2` with
`(record, frame, &pos, 0)`. No separate audio asset or event exists for the IDs.

### 3. What gates the trigger: hidden worker / object (PROVEN gates; one render link INFERRED)

- **Only tick path.** The sequence player tick `0x141cbf5d0` (walks active nodes `player+0x28` calling node
  clock `0x141dbb960` at `0x141cbf621: E8 3A C3 0F 00`) has exactly one direct caller:
  **`0x141ca6010`** at `0x141ca60F5: E8 D6 94 01 00`. `0x141ca6010` is the update slot (slot 2, vtable
  `0x1451eec18`) of the object's draw part (`this = object+0x50`).
- **The shown test inside `0x141ca6010` (bytes):**
  - `0x141ca601f: F6 41 F8 01` (`test byte [rcx-8],1`, i.e. `object+0x48` bit 0); `0x141ca6028 je
    0x141ca61b4` → return 0 without ticking if the object is not active.
  - `0x141ca602E: 8B 41 4C; 25 00 00 00 FF` → alpha = `[object+0x9C] & 0xFF000000` (state+0x24 ARGB top
    byte).
  - `0x141ca6031: 8B 51 58; 0x141ca603E: F7 C2 A0 7F 1E 00` → flags = `[object+0xA8]` (state+0x30);
    if `flags & 0x1E7FA0` and `[object+0xA4] & 0xFF000000` (`0x141ca6046`) → `cl=1` else 0.
  - `0x141ca6055..5F` → `al = (alpha != 0) || cl`.
  - `0x141ca606E: C1 EA 06; F6 C2 01; 0x141ca6074: 0F 44 E8` (`cmove ebp,eax`, ebp was 0) → **if bit 6
    (`0x40`) of flags is set, shown=0, else shown=al**.
  - `0x141ca607C..8D` compares shown with old `b[this+0xC4]&1`, stores it, and on change calls object
    slot 14 (`FF 50 70` at `0x141ca608D`).
  - **`0x141ca60A6..AB: 0F 84 03 01 00 00` (`je 0x141ca61b4`) → if shown==0 the function returns before
    `0x141ca7550` (child update, `0x141ca60C4`) and before `0x141cbf5d0` (`0x141ca60F5`).**
  - Consequence: when the model's draw state says hidden (state+0x30 bit 6 set, or alpha 0 with no
    fade/condition exception), the **sequence clock is not ticked at all**: no type-3 trigger, no loop
    start, no clock advance. A one-shot whose StartTime fell inside the hidden stretch is >100 ms late on
    the next tick and is dropped by `0x141dbca4D..58`; an already-posted looped sound keeps playing because
    no stop is issued while the player is not ticked.
- **Feedback actors (workers): actor skip gate.** The feedback tick `0x140d55c80` loops actors at
  `0x140d55DF4..E3F`; opacity is `actor.vt13` = `0x140ed8170`: `f[actor+0x20] * (i[actor+0x24] *
  0.00392156886) * (i[actor+0x25] * 0.00392156886)` (script visibility × night × distance, `0x140ed81A3`);
  `0x140d55E05..0B`: `if !(f5 > 0) goto 0x140d55e3f` → **actor skipped entirely**, so actor slot 7
  `0x140ed7450` is not called: no pending sequence start (`0x140ed75d0`, slot 16 at `0x140ed74C5`), no
  waiting-sound start (`0x141c58e60` at `0x140ed74A9`), no sound-emitter activation
  (`0x140c54270` → `0x141c59700` at `0x140ed74F4`). Actor fade/visibility vt12 `0x140ed7530` writes
  `f[actor+0x20]`, calls vt13 and `0x140cb0e70(actor+0x78)`; `0x140ed4fb0` steps night/distance byte
  `[actor+0x24]` by ±15/255 per tick (`0x140ed5180..1BB`, calls vt12); `0x140ed7450` sends the actor's
  render properties to its spawned object via `0x140cb0f40`/`0x141c59370(seqManager, 7, objectId, …)`.
  **INFERRED:** that this render-property update sets the spawned object model's draw-state alpha
  (`state+0x24`) to 0 (hence `0x141ca6010` shown=0) was not followed into the property handler; PROVEN is
  the actor-skip gate (opacity 0 skips actor slot 7 and its sequence start/emitter activation).
- **Answer to the plan question:** the preview's silence for a hidden worker is **not a guess against the
  game**; the exe has both an actor-level opacity 0 skip (no actor tick, no pending sequence start /
  waiting sound / emitter switch) and a model-level shown=0 skip that freezes the sequence player before
  the type-3 trigger. What the game does *not* do is stop a sound that already runs (same "a sound that runs
  goes on" as §17); and in the current Rust viewer (below) `.fc` ShowObject hide (timeline opacity 0) is
  not even in the `who` gate, so only night-at-home and distance-thinning are actually suppressed today.

### 4. Interaction with clip-use counter / draw test / sequence event loop

- `0x141dbc1d0` (event loop) type-3 active branch: `0x141dbc245..24D: 83 E8 01 83 F8 01 0F 85 B0 00 00 00`
  (`sub eax,1; cmp eax,1; jne 0x141dbc303`) → type 3 is skipped without setting the started bit; type 2
  alone enters `0x141dbc3a0` at `0x141dbc25D`. End branch `0x141dbc355..361` calls `0x141dbc550` only when
  bit0 is set; type 3 never sets it, so no stop. 0x141dbc3a0's type-3 branch (`0x141dbc3d7 je 0x141dbc530`,
  `mov al,1; ret`) is never reached for type 3 from here.
- `0x141dbcb70`, `0x141dbc040`, `0x141dbca00`, `0x141dbd0c0`, `0x141dbcb70`'s records and `0x141dbce60` read
  only element fields `+0x08..+0x20`, node fields `+0x10/+0x3C/+0x50/+0x58..+0x68`, and record fields; none
  reads or writes a model clip-use counter or calls a draw test. 1800's MODEL draw test `0x141caa610` and
  clip counters are downstream of drawing and are not in the sound path. (The addresses `node+0x6E` and
  `0x1424b4110` named in the plan are Anno 117's and do not apply to Anno 1800.) The only shared gate is
  `0x141ca6010`'s shown test, which freezes the whole sequence player (clips, particles, conditions and
  type-3 sounds together).

### 5. Shipped counts / examples

Earlier census (not re-counted here; no CFG extraction in this job): 5,342 type-3 elements in 510 CFGs of
Anno 1800 (`docs/shared/fixes/sound.md` line 32; `ANNO1800-ANIMATION-MAP.md` line 70: Type 0 32,306;
Type 3 5,342; Type 2 4,266; Type 1 2,515; `anno_research both about TrackElement` today: 2,949 `.cfg`
files with 44,429 TrackElement in all). 1800 type-3 GUIDs are Audio asset GUIDs (e.g. `239298`/`239301` =
`wwe_sfx_fbd_ani_hammer_os`/`wwe_sfx_fbd_ani_axe_os`, `ANNO1800-ANIMATION-SELECTION.md` §3.4).

### 6. Viewer impact (read-only, lines as of 2026-12-27)

- `rust/files/src/sequence.rs`: `Sounded` lines 44-50 `{guid, start, is_looped}`; the `"3"` branch lines
  186-190 reads only GUID, StartTime and Looped, dropping EndTime, ModelID, SkeletonID, BoneID; duration =
  max EndTime (includes type-3 EndTime, matching finalize `0x141cc9800`).
- `rust/sound/src/cues.rs`: `Cue` 18-33; `of_sequence` 95-101 (`who=None`); `of_script` 103-151 (script
  cues get `end=run.end`, `who=Some(actor)`); `crossings` 81-93; `Schedule::between` 174-193 triggers
  `cue.start` crossings for both looped and one-shot cues; `Schedule::begin_again` 159-171;
  `CueFeed::start` 274-282 — the only suppression is line 276: `cue.who.is_some_and(|who|
  self.gone.contains(&who) || self.clock.is_unseen(who))`. Differences to the engine: looped type-3 cues
  start at `StartTime` instead of activation (`0x141dbcb70`) and looped sounds ignore StartTime in the
  engine; no 100 ms late drop (`0x141dbca4D..58`); no source-record dependency (`0x141dbd0c0`) or bone
  placement (`0x141dbce60` → slot 6); the engine freezes the whole sequence clock while the model is hidden
  (`0x141ca6010` shown=0), the viewer keeps ticking. Looped cues ending at run/sequence stop broadly
  matches slot 5 stop at sequence stop/end (`0x141dbbba0` → `0x140269d60`), not element EndTime.
- `rust/sound/src/rules_1800.rs`: no type-3 code; only asset sound lists (`ACTIVE/MOVING/DESTROYED` lines
  38-40, `happens` 380-386, `playing` 393-417). The type-3 work belongs in `sequence.rs`/`cues.rs`.
- `rust/app`: `heard.rs` `Heard` 22-33, `has_at_home` 124-126; `living.rs::tells_homes` 659-660 sends
  `[figure.homes(), figure.unseen()]`; `figure.rs::homes` 1207-1211 = night-at-home only,
  `unseen` 1215-1218 = `Role::is_too_far` (distance thinning `near.share() <= 0`, `is_too_far` 257-259),
  `is_there` 899-903 includes `timeline.opacity`; `desk/sounds.rs` 460-462 creates `CueFeed` with
  `Clock::default()`, 484-487 calls `clock.shows(seconds, pace, homes)` and `clock.hides(unseen)`.
  Current Rust therefore suppresses only at-home (night) and too-far actors; a `.fc` `ShowObject`-hidden
  actor (timeline opacity 0) is not in `gone`/`unseen`, and sequence-own cues (`who=None`) are never
  suppressed. To match the engine: keep the `who` silence for hidden actors (opacity 0, including `.fc`
  hidden), start looped type-3 cues at activation rather than StartTime, drop one-shots more than 100 ms
  late, stop loops at sequence stop/end (not EndTime), and do not play a type-3 cue when its source
  record/model is absent.

**Built 2026-12-27 (`begins` in `sound/src/cues.rs`), Anno 1800 only:** a looped sound of a sequence begins with the sequence and not at its
`StartTime`. Read again in the exe: at the start `0x141dbcd15` hands every element with `Looped` (`+0x14`) to `0x141dbca00`; the clock leaves
them out later (`0x141dbc086`), and the limit of 100 ms does not count for them (`0x141dbca58`). 98 of 5,342 have a later time, 27 of
them by more than 0.3 s: the coal tower 25.2 and 8.2 s, the crane site 19.8, 13.0 and 5.0 s, the dam 2.5 s. For Anno 117 (108 elements,
104 at 1 s) the place lies in protected code: UNKNOWN, its time still counts.
**Two corrections to part 6, read in our code the same day:** a person hidden by a script (`ShowObject`) is silent already, because
`Timeline::script` (`files/src/people/timeline.rs`) ends each run where they are out of sight; and no one-shot starts late, because the
picture's time is handed on without gaps and after a jump (`begin_again`) only looped ones begin.

### 7. UNKNOWN / not followed (1800)

- Exact render-property handler from `0x140cb0f40`/`0x141c59370(seqManager, 7, objectId, …)` to the spawned
  object's draw-state alpha (`state+0x24`) / `state+0x30` bit 6 — not followed (link INFERRED).
- Meaning of the `vt1()==11` sibling node used for the pre-play position at `0x141dbca87..C9` — class not
  identified.
- Slot 4 of the sound interface (`0x140c493f0`, command type 3 → `0x140269d20` → `0x140c44310` stop by
  GUID): no caller in the sequence path was found; who uses it is not traced.
- What exactly `0x140c44de0`/`0x14401f9c0` stop at Wwise level (all voices of a source vs per-GUID) and
  how `0x14401f530` handles looping (asset `IsLooping` vs event) — not decoded here.
- Full bit meaning of `object+0x48` (only bit 0 active check in `0x141ca6010`, bit 2 sound-init flag set by
  `0x141cc1b37`, and bit 0 checked in `0x141c60aa0` were seen).
- Exact Wwise event id derivation in `0x142040c10`/`0x142024490` (takes asset `+0x10`), and the full Audio
  template field semantics beyond `+0x14`, `+0xD4`, `+0xD8`.
- Shipped CFG type-3 counts/examples were not re-extracted/counted in this job (earlier census quoted).

## Anno 1800: a sound's side from its place (job 57, 2026-12-27, installed exe)

Anno 1800 only (installed `Anno1800.exe`; no 117 address or rule was used). Wanted items 1 to 4 are answered;
items 5 (cone) and 6 (echo aux send) are the second part and are not extended here (cone values are only named
where they touch `e+0x30`).

### 57.1 A mono sound from its place: `0x144a2ea60` and `0x144a38110`

- **Who takes the 3-D path (PROVEN).** `0x144a813f0` (called per voice) calls `0x144a2ea60(arg2=state,
  arg2+0x140, arg3=inputConfig, arg4=conn)` at `0x144a816cb` only if `(b[state+0x10c] & 8) != 0`
  (`0x144a816a7..b0`), `i[conn+0x16c] != 3` (`0x144a816b0..b9`) and `i[state+0x148] != 0` (`0x144a816b9..cb`);
  otherwise it calls the simple 2-D `0x144a2e890` at `0x144a816da`.
- **The entry array `state+0x140` (stride 0x68, count `state+0x148`, capacity +0x14c).** Each entry `e` is written
  by `0x1449f2d10` (called only from the per-render-pass voice update `0x144a40d00` via `0x144a449d0` at
  `0x144a44a6c` and `0x144a520d0` at `0x144a521ab`, both with `P = q[voice+8]`; guard `b[P+0x10c]&8`):
  - `e+0x00..0x23` (9 floats): source placement: direction vector at `+0..8`, second vector at `+0xc..0x14`,
    position at `+0x18/+0x1c/+0x20`; copied from emitter object `+0x60..0x83` (`0x1449f332b/3338/334c`) or
    from the placement record (`0x1449f31d3..3214`).
  - `e+0x24`: distance ratio `|e+0x18..20 - emitter+0x78..80| / (scale*f[emitter+0x84])`;
    `e+0x28`, `e+0x2c`: two fast angle polynomials (radians); `e+0x58 = scale*f[emitter+0x84]` — all four by
    `0x144a2e620` (`0x144a2e6b1..e857`, called at `0x1449f322f/3682/3796`).
  - **`e+0x30`, `e+0x34`, `e+0x38` are the three parallel attenuation curve values use0/use1/use2**, not emitter
    coordinates. `0x144a2db20(node, entries)` (only caller thunk `0x144a30770`, reached from `0x144a449d0` at
    `0x144a44a84` and `0x144a520d0` at `0x144a521be`, after `0x1449f2d10`) reads use bytes `record+0xd8/+0xd9/+0xda`,
    resolves each curve slot `record+0x30+use*0x18` and evaluates `0x1449c5540(slot, e+0x24)` into `e+0x30/+0x34/+0x38`
    (`0x144a2dcfd`, `0x144a2dd35`, `0x144a2dd6d`). If `record+0xdf & 1` (cone), it computes
    `e+0x5c = clamp((e+0x28 - record+0x18)/(record+0x1c - record+0x18), 0..1)` (`0x144a2dd98..dbb6`), converts
    `e+0x5c * f[node+0x128]` dB to linear by the same `db_to_linear` polynomial and multiplies **only `e+0x30`**
    (`0x144a2de20`). Global curves: `[0x1462b82d0]+0x50` evaluated at `e+0x3c` multiply all three
    (`0x144a2de34..de81`); `[0x1462b82d0]+8` evaluated at `e+0x40` multiplies only `e+0x30`
    (`0x144a2de90..dec3`). Defaults when the entry array grows (`0x1449f4f20`): `+0x30/+0x34/+0x38 = 1.0`,
    `+0x24/+0x28/+0x2c = 0`, `+0x4c = -1`, `+0x50 = 0`, `+0x58 = 1.0`, `+0x5c = 1.0`.
  - `e+0x3c`, `e+0x40`: two placement angles ×100 (`0x1449f335a/3364`, `0x1449f3203/31f6`), x of the global curves
    and RTPC params 6/5. `e+0x44` (spread default) and `e+0x48` (focus default) come from the placement record
    (`0x1449f3373/336e`, `0x1449f3214/320b`, `0x144a576f0`); `e+0x4c` mask (`-1` in mode 2, `0x1449f3353`),
    `e+0x50` game-object id (`q[obj+0x48]`), `e+0x5c` cone factor, `e+0x60/+0x64` distance-filter values (0..100,
    written by `0x144a2d620` at `0x144a2d94e/954`).
- **`0x144a2ea60` whole (PROVEN).**
  1. Normalises input config in `edi` (central `&0x637`, count, type 0x100 → `(mask<<12)|count|0x100`).
     Looks up listener object in global `[0x1462b8258]` keyed by `conn+0xd0`; if `listener+0x88 == 0` takes the
     fallback speaker-matrix branch `0x144a2f576..0x144a2f69b`; otherwise `s_150` = listener transform (right row
     `+0x3c..44`, up `+0x48..50`, forward `+0x54..5c`, position `+0x78..80`).
  2. Gathers matching entries `q[e+0x50] == q[conn+0xd0]` (`0x144a2ec50..ad`). Weight
     `w_i = selected(e+0x30/+0x34/+0x38 or 1.0) / conn+0x1c` if `conn+0x1c > [0x145e5d370]`, else without the
     division (`0x144a2ec1d..93`); selection by `conn+0x16c`: `0→+0x30`, `1→+0x34`, `2→+0x38`, else 1
     (`0x144a2ec61..93`). `conn+0x1c` is the per-connection maximum selected weight written by `0x144a81c20`
     (`0x144a8210d..115`, from `maxss` over entries at `0x144a81e3d/1fba/1ffa`), so `w_i` is the weight relative
     to that max. Connections are created with `conn+0x16c = 0` or `2` (`0x144a80fc0` callers; 1/3 are handled by
     consumers but no writer was found: **UNKNOWN** whether 1/3 occur).
  3. Resolves attenuation only if `state+0x134 & 0x40` (`0x144a2ed67..74`): `0x1449f44e0(state+0x120)` → record
     `v19`; use5/use6 slots as in 57.4.
  4. **2-D branch** when `(state+0x134 & 0x38) == 0` (`0x144a2edd4..dd7`): calls
     `0x144a36fe0(clamp(f[state+0x100]*0.005+0.5), clamp(f[state+0x104]*0.005+0.5),
     f[state+0x108]*0.01, b[state+0x10c]&7, inputCfg, outputCfg, matrix, speakerCfg)` at `0x144a2eee2`
     (constants 0.005/0.5/0.01 at `0x14550d494/700/4bc`) and copies that matrix to every entry slot
     (`0x144a2eee7..ef39`). **3-D branch** when `(state+0x134 & 0x38) != 0` (`0x144a2edd7 → 0x144a2ef48`):
     for each entry `e`, listener object `s_118 = 0x144a3dc90(q[conn+0x58]+0x70)`; distance ratio for curves 5/6
     is `sqrt((Δ·right)^2 + (Δ·forward)^2) / e+0x58` (`Δ = e+0x18..20 - listener+0x78..80`,
     `0x144a2efd7..f044`; elevation ignored); `xmm8 = e+0x44` / use5 curve value, `xmm9 = e+0x48` / use6 curve
     value; if `(state+0x134 & 0x38) == 8` the source struct's first 24 bytes are replaced by
     `listener+0x60..0x74` (`0x144a2f0ac..e1`); then calls
     **`0x144a38110(&source, inputCfg, e+0x4c, outputCfg, listenerPos, listenerAxes, s_118, matrixSlot)`** at
     `0x144a2f12d` with `xmm1 = f[state+0x108]*0.01` (loaded `0x144a2eb25..41`), `xmm2 = xmm8` (spread),
     `xmm3 = xmm9` (focus); argument slots are `[rsp+20]=matrixSlot`, `[rsp+28]=inputCfg`, `[rsp+30]=e+0x4c`,
     `[rsp+38]=outputCfg`, `[rsp+40]=listener+0x78`, `[rsp+48]=listener+0x3c`, `[rsp+50]=s_118`
     (`0x144a2f0e4..12d`).
  5. **3-D / 2-D mix (PROVEN).** Let `p = f[state+0x120] * 0.01` (`0x144a2ed30..38`; field written by live prop
     0x17 or bank prop 0x47, see 57.3). If `p < 1` (`0x144a2f151`), it builds the 2-D matrix
     `M2D = 0x144a36fe0(state+0x100*0.005+0.5, state+0x104*0.005+0.5, state+0x108*0.01, state+0x10c&7, ...)` at
     `0x144a2f20f`, then replaces every entry slot by `p * M3D + (1-p) * M2D`
     (`0x144a2f240..0x144a2f4ef`: multiply by `v23 = broadcast(p)`, add `(1-p)*M2D`). If `p >= 1`, the 3-D matrix
     stands alone.
  6. **Writing `conn+0x30`.** `s_168 == 0`: return. `s_168 == 1`: direct `memcpy(conn+0x30, slot, size)` at
     `0x144a2f966` (weight not applied). `s_168 > 1`: if `0x1449f48f0(state)` true (`0x144a2f9b3`), zero
     `conn+0x30` and **sum** `w_i * M_i` over entries (`0x144a2fa20..0x144a2fcc8`, `addps` at `0x144a2fbbe`);
     otherwise (`0x144a2fcd8`, `0x1449f57f0(state)`) scales each `w_i` by the low/high-pass filter-window ratios
     `PL(clamp(e+0x60,0,100))/PL(conn+0xe0)` and `PH(clamp(e+0x64,0,100))/PH(conn+0xe4)`
     (`PL(x)=((x*9.30272222e-7 - 0.000175465437)*x - 0.00115175906)*x + 0.984305203`;
     `PH(x)=min((0.00316785835 - x*1.31912758e-10*x)*x + 0.982247949, 1)`, `0x144a2fcfd..0x144a3011a`), then
     writes per matrix element the **max-magnitude** over `w_i*M_i` (`0x144a30330..0x144a30485`; speaker-config
     branch `0x144a3a7c0` for `(b[state+0x180]&0xF00)==0x200` at `0x144a30159`). `0x144a813f0` afterwards swaps
     `conn+0x30/0x38` and the mixer ramps `conn+0x10/0x14` (`0x144a7c050`/`0x144a86dc0`, job 35).
- **`0x144a38110` for a standard mono source and standard two-speaker output (PROVEN).** Stack arguments are
  `[rbp+140h]=matrix`, `+148h=inputCfg`, `+150h=e+0x4c mask`, `+158h=outputCfg`, `+160h=listenerPos ptr`,
  `+168h=listenerAxes ptr (right+up+forward = 9 floats at +0x3c..5c)`, `+170h=s_118`; `xmm1=farg2=node spread01`,
  `xmm2=farg3=spread from use5/e+0x44`, `xmm3=farg4=focus from use6/e+0x48`. Entry `0x144a38110..` normalises
  `outputCfg` into `ebx` (stereo = `0x3102`; channel count 2 at `[rbp+148h]`) and `inputCfg` channel count at
  `[rbp+150h]`; active input mask `r9d=(inputCfg>>12)&e+0x4c` (`0x144a381cb..f6`); `esi = popcount(activeMask)`
  if the mask is restricted, else `inputCfg low byte` (1 for mono) (`0x144a38f6d..99`).
  - For standard output type 1 with mask without LFE/extra bits (`(v1>>12)&0xff9c0 == 0`, 0x144a38fcc..fdf;
    stereo mask 3 qualifies): if `spread01 > 0` (`0x144a38ff2..f6`, constant `0x14550d4bc=0.01`; xmm6 =
    spread01 from `0x144a3829e..a7`) it takes the cache/spread path at `0x144a39052`, otherwise it calls
    `0x144a36920(esi, source, listenerAxes, listenerPos)` at `0x144a39048` (`K=1`; it fills vector `(0,0,1,1)`
    at `0x144a36980..9c` and `0x144a3b5c0` rotates it by the 9-float matrix from `0x144a33b60`).
  - **Direction matrix `0x144a33b60` (relative position in listener axes).** Inputs `arg1=source+0x18` (position),
    `arg2=listenerAxes` (9 floats), `arg3=listenerPos`, `arg4=out9`. It forms `rel = sourcePos - listenerPos`,
    `dA = rel·right` (`arg2+0..8`), `dB = rel·up` (`arg2+0xc..14`), `dC = rel·forward` (`arg2+0x18..0x20`)
    (`short 0x144a33b60: t5=dot rel,arg2[0..8]; t4=dot rel,arg2[c..14]; t7=dot rel,arg2[18..20]`), normalises
    `(t10,t9,t11) = (dA,dB,dC)/|rel|`, and writes a 9-float orthogonal matrix whose last row is `(t10,t9,t11)`
    (for `dA=0,dB=0,dC>0` it is identity; `0x144a33bbb..33d9b`). `0x144a33760` calls it with those three
    arguments (`0x144a337a7`) and builds a second 9-float matrix at `arg5` from the source's two 3-vectors
    `source+0x0..0x14` and the listener axes (cross product of the two vectors = third axis; dot products with
    right/up/forward; `0x144a337ac..33b46`). Both matrices together encode **azimuth and elevation without
    calling the atan2/asin routine `0x144a30500`**: azimuth/elevation are the components `(dA,dB,dC)` in the
    listener frame.
  - **Spread/focus basis for spread > 0 (`0x144a39052`).** `0x144a3a630(s_118, esi, 0)` returns cache record
    `r3` (created through `0x1598a9d80` → `0x144a35590`): `r14d = i[r3+8] = K`, `q[r3]` = K 16-byte vectors.
    `0x144a35590` computes `t1 = int(pi * f[s_118+0x4c] / esi + 1.01) & 3`; if zero it uses
    `v1 = int(...)`, else rounds up to the next multiple of 4 (`0x144a355fb..3560b`), and fills K vectors
    `(cos θ,0,sin θ)` with `θ` stepping by `-2*pi/(esi*K)` via `0x144993860` (`0x144a35662..35686`). For 1–2
    active input channels and `f[+0x4c]` 0..1, **K = 4** (e.g. mono angles 3π/4, π/4, −π/4, −3π/4).
    - **Focus (use6, farg4).** `c = 1 - farg4*0.01` (`0x144a3909f..ad`, second copy `0x144a39611..1f`);
      `c == 1` (focus 0) copies the K vectors unchanged (`0x144a390b1..bd`); `c > 0.5` (focus < 50) calls
      `0x144a32ae0`; `c <= 0.5` (focus >= 50) calls `0x144a32d00` with `(vectors, K, dst, c)`
      (`0x144a390c4..d7`). `0x144a32ae0`: per lane `t10 = ((0.719088018*z² - 0.357860)*z² + 1.08586502)*z*c +
      (1-c)*π/2`? (as `short`: `t10=((0.719088018*t9 - 0.357859999)*t9 + 1.08586502)*t9*farg4 +
      (1-farg4)*1.57079637`, `t13=t10*(1 + 0.0083321603*t10² - 0.166666552*t10²) = sin`, `t14=1-t13²`,
      output `(x,y)*t14*rsqrt(max(t14*(x²+y²),1e-4))`, `z=t13`; `0x144a32bf3..32ca4`). `0x144a32d00`:
      `t1 = c*pi*1.27323949 - |c*pi|*(c*pi*0.405284703)` (= sin(c*pi)), `t2=|t1|*t1 - t1`, `1/d` with
      `d=t2*0.225+t1+1e-4`, per lane `z' = max(z,-0.999) + 1/d`, then normalises `(x,y,z')` by
      `rsqrt(x²+y²+z'²)` (`0x144a32d00..32e5b`). Focus has no clamp.
    - **Per input channel orientation `0x144a349a0(inputChannels, K, vectors, dst)`** (`0x144a39114`): transforms
      the K vectors per channel with the 3-float row at `0x144f7cc74+(inputChannels-1)*84+12*channel`:
      1 channel reads `(0,0,1)` (`0x144f7cc70..78`), 2 channels read `(-1,0,0)` and `(1,0,0)`
      (`0x144f7ccc4..ccd8`) — the canonical channel direction vectors (left/right/centre).
    - **Spread rotation `0x144a3b9c0(vectors, K*inputChannels, source, listenerAxes, listenerPos, spread01, dst)`**
      (`0x144a3916c`, same at `3835c/396e4`): calls `0x144a33760` to get the source/listener matrices, then
      chooses `0x144a33260` if `spread01 <= 0.5`, else `0x144a32e60` (`0x144a3ba12..43`).
      - `0x144a33260` (`0x144a33260..335f1`): for each vector `(x,y,z)`, takes
        `(t8,t10,t12)` = the three dot products of `(x,y,z)` with the 9-float `arg4` matrix
        (`t8=y*arg4[c]+x*arg4[0]+z*arg4[18]`, `t10=y*arg4[10]+x*arg4[4]+z*arg4[1c]`,
        `t12=max(y*arg4[14]+x*arg4[8]+z*arg4[20], -0.999) + t4`), normalises them, then multiplies by
        `arg5` to output (`out[x] = t15*arg5[0]+t14*arg5[c]+t19*arg5[18]`, etc.);
        `t1 = spread*pi*1.27323949 - |spread*pi|*(spread*pi*0.405284703)` (= sin(spread*pi)),
        `t2 = |t1|*t1 - t1`, `t4 = 1/(t2*0.225 + t1 + 1e-4)` (`0x144a333e6..3340e`).
      - `0x144a32e60` (`→0x144a33220`): same first projection by `arg4`; sets
        `t2=(1-spread)*pi/2`, `t16=((0.719088018*z'²-0.35786)*z'²+1.08586502)*z'*spread + t2`,
        `t19=t16*(1+0.0083321603*t16²-0.166666552*t16²)` (=sin), `t20=1-t19²`, rescales x/y by
        `t20*rsqrt(max(t20*(x²+y²),1e-4))`, then multiplies by `arg5` to output
        (`0x144a32fcd..331ef`). Spread is not clamped above 100; negative spread takes the K=1 path.
    - **Final output accumulation (`0x144a39217..0x144a39516`).** For every active input channel (descriptor row
      `0x145e5cf70 + (inputCfgChannels-1)*32`, bit `u16(desc) & activeMask`; source channel index `desc>>16`) it
      writes one output row `matrix + align4(outChannels)*srcIndex`. For each of the K vectors `(x,y,z)`:
      - if `outMask == 3` and `i[s_118+0x54] == 1` (`0x144a392f1..302`): `t = 0.5*x + 0.707106769 -
        0.207106769*x*x` (`0x144a39304..1c`; constants `0x14550d700`, `0x14550d79c`, `0x144f7cec0`), `t2 = t*t`;
        adds `(t2 > 1 ? 0 : 1 - t2)` to output **L** (`f[rbx]`) and `t2` to output **R** (`f[rbx+4]`) for every
        vector (`0x144a39320..45`). So x negative gives L, x positive gives R (`x=-1 → t=0 → L=1,R=0`;
        `x=+1 → t=1 → L=0,R=1`; `x=0 → L=R=0.70710677`). x is the lateral coordinate of the vector in listener
        axes (right row of the listener is `+0x3c..44`); **INFERRED** sign direction (the axis order is imposed
        by `0x144a33b60`). No atan2/asin is used in this path.
      - otherwise `0x144a33670(layout, count, &(x,y,z), layoutDesc, row, weight)` (`0x144a3934c..ad`) projects the
        vector on the output layout record `0x144a36a20(s_118, outputCfg)` and splits the weight
        `weight*t7/(t7+t9)` / `weight*t9/(t7+t9)` to the two descriptor output channels
        (`0x144a33670: 0x144a336d8..3374d`, epsilon `1.1920929e-7`), using a second layout record (config with
        bit 4 stripped) blended by `xmm11 = f[state+0x108]*0.01` when `node spread < 1` (`0x144a391b8..213`,
        `0x144a3936f..3a7`).
      - After the loops every matrix row entry is multiplied by `1/(activeInputChannels*K)` (`xmm14` from
        `0x144a38fb6..fc2` and `0x144a39258`) and then `sqrt`'d (`0x144a393d0..0x144a39516`, `sqrtps` at
        `0x144a39513`). **Mono result:** `L = sqrt(mean_j(1 - t_j²))`, `R = sqrt(mean_j(t_j²))` over the K
        vectors (K=4 with spread > 0, K=1 with spread <= 0), so `L²+R² = 1` per input channel before the later
        12 dB-style curves? (No: `L²+R² = 1` exactly per vector after the average; t_j² may exceed 1 only for
        out-of-range x and then L gets 0). Matrix layout: rows=input channels, row stride `align4(outChannels)`
        floats; for mono→stereo offsets 0x00=L, 0x04=R (the same layout `0x144a36fe0` clears in 57.2).
  - The other caller of `0x144a38110` is `0x144a7ea10` at `0x144a7ebdf` (caller-supplied values), not the
    from-place path. Other output layouts/invalid masks go to `0x144a3955d`.

### 57.2 A file of two channels: path `0x144a37791` in `0x144a37310`

- **Dispatch (PROVEN).** `0x144a36fe0` clears `((u8(outCfg)+3)&~3)*u8(inCfg)` floats
  (`0x144a37027..44`) and calls `0x144a37310` only when both channel-config types `(cfg>>8)&0xF == 1` (standard,
  `0x144a37065..84`; stereo standard = `0x3102`, 2 channels, mask 3). `0x144a37310` gets
  `farg1=panX01`, `farg2=panY01`, `farg3=spread01`, `arg4=mode`, `arg5=inCfg`, `arg6=outCfg`, `arg7=matrix`
  (`0x144a37367/39f/399`). Entry normalisation clears bit15 (LFE) and subtracts 1 from the channel count when
  LFE is set (`0x144a37326..3cb`). Dispatch: mode 0 (`test r9d,r9d; je 0x144a37fc2` `0x144a373d3/6`), output mono
  (`cmp r13d,1; je 0x144a37fc2` `0x144a373dc/e0`), input mono (`cmp r12b,1; je` mono branch;
  `jne 0x144a37791` `0x144a373e6/ea`, bytes `0F 85 A1 03 00 00`) — **two-channel input always enters
  `0x144a37791`** for any mode > 0.
- **Stereo `0x3102` → stereo `0x3102` path (PROVEN, complete).**
  1. `0x144a37791 shr r12d,0Ch; and r12d,63Fh` (`0x144a37791..95`) → inputMask=3; normalisation
     `(bit9^bit4)=0` leaves 3 (`0x144a3779c..ad`); outputMask `eax=(ebx>>12)&0x63F` = 3
     (`0x144a377ba..bf`); non-zero → `0x144a37808`.
  2. `0x144a37808..11`: `r15d = unionMask = 3|3 = 3`; popcounts = 2; input cfg `esi = (3<<12)|2|0x100 = 0x3102`,
     union cfg `r15d = 0x3102`, unionChannels `[rbp+10h]=2`, inputChannels `[rbp+14h]=2`
     (`0x144a37815..72`); `s_a8=(2+3)>>2=1`.
  3. Allocates and zeroes M1 (`2 rows × 4 padded floats`, row stride 16 B; `0x144a37889..8b2`) and weight vector
     `r13` (4 floats; `0x144a378e4..902`). Mask switch (`0x144a37921..38`): input mask 3 → `0x144a37b3a`.
  4. `0x144a37b3a` sets `M1[0][0]=1.0` (`0x144a37b51 41 C7 04 24 00 00 80 3F`), `M1[1][1]=1.0`
     (`0x144a37b59 C7 42 04 00 00 80 3F`) and, since unionMask 3 is not 0x633/0x637/0x603/0x607
     (`0x144a37b60..73`), writes the weight vector at `0x144a37b75..92`:
     `r13[0] = sqrt(1 - panX)` (`0x144a37b80 subss xmm0,xmm6; 0x144a37b88 sqrtss`), `r13[1] = sqrt(panX)`
     (`0x144a37b84 sqrtss xmm1,xmm6; 0x144a37b8c movss [r13+4],xmm1`; constant 1.0 at `0x14550d868`).
  5. Row scaling `0x144a37dc3..f7b` multiplies `M1[row][j] *= r13[j]` for both rows: `row0=[sqrt(1-panX),0,0,0]`,
     `row1=[0,sqrt(panX),0,0]`.
  6. Calls `0x144a3ae00(inCfg=0x3102, unionCfg=0x3102, outCfg=0x3102, nOut=2, M1, matrixOut)` at
     `0x144a37fa4` (`E8 57 2E 00 00`); its mask dispatch `0x144a3ae1c..47` picks `t1=(outCfg>>12)&0x737=3` →
     branch `0x144a3afec..0x144a3b0b3`; table `0x144f7c470` = two identity rows `(1,0)` and `(0,1)`
     (`0x144f7c470`, `0x144f7c478`) maps union speaker 0→L, 1→R, giving the final matrix:
     ```
     matrixOut[0][0] = sqrt(1 - panX)   offset 0x00 (in L -> out L)
     matrixOut[0][1] = 0                offset 0x04 (in L -> out R)
     matrixOut[1][0] = 0                offset 0x10 (in R -> out L)
     matrixOut[1][1] = sqrt(panX)       offset 0x14 (in R -> out R)
     ```
     (rows = input channels, row stride `(2+3)&~3 = 4` floats = 16 B; padding floats `[2],[3],[6],[7]` stay 0).
     `0x144a3a700` at `0x144a37fb8` is a no-op for stereo (`test ecx,8000h` at `0x144a3a700..706`; LFE
     passthrough only if input LFE bit is set).
- **Answer for two channels:** a stereo file is **balanced**, not cross-mixed: its left sample gets gain
  `sqrt(1-panX)` to left and 0 to right, its right sample gets 0 to left and `sqrt(panX)` to right, with
  `panX = clamp(f[state+0x100]*0.005 + 0.5, 0..1)`; at centre both channels are −3 dB (`0.7071`), at the left
  edge only the left input survives; **panY and spread do not enter the stereo→stereo path** (they are used
  only by the other layout-mask branches 0x7/0x603/0x607/0x633/0x637, which fill the weight vector with
  `0x144a3c4b0`/`0x144a3c540`/`0x144a3c720`/`0x144a3c620` instead of `0x144a37b75`; `0x144a3ae00` tables
  0x144f7c410/500/600/720/890/ca40 with widths 1/3/4/5/6/7 map those union speakers to output channels;
  mask 0x600 has no branch and stays zero/silent).

### 57.3 A sound set by hand: bank props, live props and where they are read

- **Bank → node fields (PROVEN).** The bank node's extra property list is `q[node+0xa8]`, parsed by
  `0x144a2afc0` (`0x144a2afea..b040`): byte 0 = count, count ID bytes from `+1`, then count float values at
  `align4(count+4)`; lookup offset `align4(count+4)+4*index` (`0x1449fe4c9/509/61a` etc).
  `0x1449ff010(s_118?, node+0x10, node+0x100, node+0x120)` (called from `0x1449f3a10` at `0x1449f3a3e` and
  `0x1449f7410` at `0x1449f79ac`, also `0x144a83010` at `0x144a83290`) calls
  **`0x1449fe480(node, node+0x10, node+0x100)`** (`0x1449ff063`):
  - property ID **0x0C (12)** written to `node+0x100` (float bit copy `i[arg3]` at `0x1449fe4e8`; ID compare
    `42 80 3C 11 0C cmp byte [rcx+r10],0Ch` at `0x1449fe4c4`, branch `0x1449fe4c9`); default 0; RTPC/parameter
    bit18 (`bt rax,12h` `0x1449fe545`, `0x1449c8e40(manager,node+0x30,18,ctx)`) is added to `node+0x100`
    (`0x1449fe560..569`).
  - property ID **0x0D (13)** written to `node+0x104` (`0x1449fe531 f3 0f 11 47 04`; compare
    `0x1449fe504 42 80 3C 02 0D`); default 0; parameter bit19 add (`0x1449fe57c..5a1`).
  - property ID **0x0E (14)** written to `node+0x108` (`0x1449fe655 f3 0f 11 47 08`; compare
    `0x1449fe615 42 80 3C 02 0E`); default 0; if parameter bit24 (`0x1449fe5b1 bt rax,18h`) is set, its value
    replaces the property (`0x1449fe5aa..5cc`).
  - `0x1449fe669..681`: `node+0x10c` mode/3D byte = `(node+0xbd>>2)&7` and bit3 from `node+0xbd & 1` /
    `node+0xbd*4` (bank positioning reader `0x144a02530` wrote `node+0xbd` from the positioning byte at
    `0x144a025c5..5bc`).
  Then back in `0x1449ff010`: `0x1449ff068 0F B7 83 B8 00 00 00; 0x1449ff071 66 89 46 14` copies 2 bytes of
  `node+0xb8` to `node+0x134`; property **46 decimal = 0x2E** sets bit6 of `node+0x134` when >0
  (`0x1449fc420(node+0x18,46)` at `0x1449ff0d7`, store at `0x1449ff12a`); property **70 decimal = 0x46** is
  written to `node+0x124` (`0x1449ff176 89 46 04`; compare `0x1449ff153 42 80 3C 02 46`) = attenuation id read
  by `0x1449f44e0` from `node+0x120+4`; property **71 decimal = 0x47** is written to **`node+0x120`**
  (`0x1449ff214 89 06`; compare `0x1449ff1e3 42 80 3C 02 47`), **default 100.0f** (`0x1449ff1c8 C7 44 24 60 00
  00 C8 42`, `0x42C80000` on the stack passed to the lookup), with parameter bit23 override (`bt rax,17h`
  `0x1449ff184`, `0x1449ff1a0 movss [rsi],xmm0` returns before prop 0x47).
- **Correction to the premise:** in 1800, **bank 0x47 does not become spread at `+0x108`**. The fields are:
  **x at `+0x100` ← bank 0x0C; y at `+0x104` ← bank 0x0D; spread at `+0x108` ← bank 0x0E; 3-D/2-D mix at
  `+0x120` ← bank 0x47** (and attenuation id at `+0x124` ← bank 0x46). The live property IDs that write the same
  fields through `0x1449f4a30` (called from `0x1449f5730`, wrapper of vtable funcs `0x1449f8480`/`0x144a83460`,
  and dispatch `0x144a03f40`/`0x144a42e00`) are: **0x12 → `+0x100` (add), 0x13 → `+0x104` (add),
  0x18 → `+0x108` (set), 0x17 → `+0x120` (set)** (`0x1449f4a87/9c/b26/b6d`), plus 0x40/0x45 mode/3D flags in
  `+0x10c`, 0x41/0x2E bits in `+0x134`, 0x14/15/16 to `q[node+0x160]+4/8/0xc` (via `0x1449f5190`). `0x1449f5730`
  passes live IDs 18..22 and 23..28 to `0x1449f4a30` directly (`0x1449f5755..5781`), other IDs via tables
  `0x144f79ed0`→`0x144f79ac0` to `node+0x60` slots (`0x1449f5788..b4`). Default reset branch
  `0x1449f3a10` when `b[node+0x180]&0x40`: `+0x100=0.5f`, `+0x104=1.0f`, `+0x108=100.0f`, `+0x10c low nibble=0`
  (`0x1449f3a79..8a`).
- **Where `+0x120` is used:** `0x144a2ea60` reads `p = f[state+0x120]*0.01` and uses it as the weight of the
  3-D matrix against `(1-p)` of the 2-D pan matrix (step 5 of 57.1). Shipped prop 0x47 values 50..90 therefore
  mean 50..90 % place and 50..10 % hand-set side; the old §35 note saying "INFERRED" is confirmed.

### 57.4 Curves 5 and 6 of an attenuation (spread, focus): unit and entry point

- **Which curves and layout (PROVEN).** Runtime attenuation record resolved by
  `0x1449f44e0(node+0x120)` (checks `i[arg1+4] != 0`, returns cached `q[arg1+0x18]` or looks up
  `[0x1462b82f8]+0x180`, `0x1449f4500..567`). Its seven inline 0x18-byte curve slots are
  `record+0x30+i*0x18` (i=0..6); each slot: qword points pointer at +0, point count int at +8, scaling int at
  +0x0c, cached segment index at +0x10 (points: x at +0, y at +4, shape byte at +8; `0x1449c5540` reads cached
  index `[r8]`, points `[rcx]`, stride 12 B). Use bytes `record+0xd8..0xde` are use0..use6; **use5 at
  `record+0xdd`, use6 at `record+0xde`**, use0..2 at +d8..da, use3/4 at +db..dc, bit0 of `record+0xdf` = cone.
  Slot offset formula in `0x144a2ea60` at `0x144a2ed93..dd4`: `(use+2)*0x18` (use5 → `record+0xa8`, use6 →
  `record+0xc0`), non-null `q[slot]` checked. (Correction to §35: `0x1449f3830` reads use6 at `+0xde`
  (`0x1449f3856`), `0x1449f38d0` reads use5 at `+0xdd` (`0x1449f38f6`) — swapped in the old note.)
- **Unit (PROVEN).** Both values are **percent 0..100**. In `0x144a2ea60` each entry `e` gets defaults
  `xmm8 = e+0x44` (use5/spread, `0x144a2efab`) and `xmm9 = e+0x48` (use6/focus, `0x144a2efb1`); if use5/use6
  slots exist they are evaluated with `0x1449c5540(slot, v54, &slot+0x10)` at `0x144a2f05e`/`0x144a2f084`
  (`v54` = horizontal listener-plane distance ratio: if `e+0x24 > 0`, `v54 = sqrt((Δ·right)^2 +
  (Δ·forward)^2) / e+0x58`, `Δ=e+0x18..20 - listener+0x78..80`; `0x144a2efc5..f044`; both curves evaluated even
  at `v54=0` when slots exist; null slot keeps the default). They are passed to `0x144a38110` at `0x144a2f12d`
  in **xmm2 = xmm8 = spread (use5)** (`0x144a2f0f9`, bytes `41 0F 28 D0`) and **xmm3 = xmm9 = focus (use6)**
  (`0x144a2f0f1`, `41 0F 28 D9`). Inside `0x144a38110`: `xmm6 = spread` and `0x144a3829e..a7` multiplies by
  **0.01** (`0x14550d4bc` bytes `0a d7 23 3c`) to 0..1 spread; `xmm7 = focus` and `0x144a3909f..ad` (copy at
  `0x144a39611..1f`) computes focus factor **`c = 1 - focus*0.01`** (0..1). No upper/focus clamp exists; spread
  <0 takes the 0-spread path, focus has no clamp. Shipped sample (existing parsed bank object 64846912, 210 B,
  uses `[0,0,0,1,2,3,4]`): use5 curve #3 `sc=0 (0,50)(25,0)` and use6 curve #4 `sc=0 (0,0)(15,30)(25,30)` —
  both 0..100 raw y. `0x144a2e890` never calls these curves; it only uses `state+0x100/+0x104/+0x108` (2-D).
- **Where they enter 57.1 (PROVEN).** Spread (use5, 0..100 → 0..1):
  - `spread <= 0`: `0x144a38ff2..ff6` / `0x144a39561..565` takes K=1 path `0x144a36920`.
  - `spread > 0`: `0x144a38ff6` → `0x144a39052`; K=4 cache vectors from `0x144a3a630`; spread value is passed
    as `[rsp+28]` to `0x144a3b9c0` at `0x144a3915d` (`F3 0F 11 74 24 28`), where `spread01 > 0.5` calls
    `0x144a32e60`, else `0x144a33260` (`0x144a3ba12..43`); those add the spread term to the vector's third
    component / replace it by the spread sine (formulas in 57.1).
  Focus (use6, 0..100 → c=1-focus*0.01):
  - `c == 1` (focus 0) copies cache vectors (`0x144a390b1..bd`); `c > 0.5` (focus < 50) calls `0x144a32ae0`;
    `c <= 0.5` (focus >= 50) calls `0x144a32d00` (`0x144a390c4..d7`), then `0x144a349a0`/`0x144a3b9c0`
    as above. Focus is skipped on the K=1 spread≤0 path and when output config type is 0x200 (`0x144a382ac..b2`
    branches to the ambisonic path; at `0x144a3836a xmm7` is overwritten by `xmm6`).

### 57.5 Checked in the exe and built (archives chat, 2026-12-27)

Built for Anno 1800 in `rust/sound/src/side.rs` (the formulas), `bank.rs` (`Placing`, `Path`), `tree.rs` (`Set`), `ear.rs` (`Ears::hears`), `mixer.rs`. Every
number is read from the exe at run time. Anno 117 stays as it was: nothing of this was looked for there.

- **Where a sound plays (PROVEN), bits 5 and 6 of the first byte.** `0x1449f2d10` fills the places. 0 and 1 take the emitter of the object (part 0 of the registered object). 2 (`0x1449f2dd2`
  to `0x1449f3295`) goes over the list `0x144a57a80` of the object's listeners and takes from each its part 2 (`0x144a30780`, `0x144a307ce`), the listener itself, with its place and turn
  `+0x60..0x83`. 1 and 2 then add the path (`0x1449f33a9` on): beside the ear along the ear's axes (`0x1449f35b2`), beside the object along the object's (`0x1449f3692`). The older remark that 1 and 2 are
  "from its place" and 0 is not, was wrong.
- **Counted over the 469 sounds that objects of Anno 1800 have from the start:** 5,815 voices at the object, 364 beside it, none beside the ear. Those beside an object have one path of two equal
  points: the object itself, 0.12 or 18.5 above it (15 sounds, `agriculture_arctic`).
- **A path spreads by chance (PROVEN, corrected 16:25; "one point that stays" was wrong).** The start `0x144a58f80` calls `0x144a58c70`: to the first point it adds spread x (-1 to 1), drawn in the
  order right (`+0xc`), ahead (`+0x10`), up (`+0x14`), so 4 to 20 m for most of these sounds. When the two points are equal and there are no more, both get the same draw (`0x144a5903e`); at the end of the
  path `0x144a58b82` stops it unless bit 1 of the mode is set. So such a sound draws one place when it starts and keeps it, also while it loops. Built: `Timeline`, `Placed::beside`.
- **How the game turns its sounds (PROVEN).** All 16 callers place them through `0x1440206f0`, which says each time ahead = (0, 1, 0), so UP, and up = (0, 0, 1). An object that turns does not turn its sound.
- **Prop `0x0e` (`+0x108`) does not count for two speakers.** In `0x144a38110` it goes to `xmm11`, which only the tables for more speakers use; the width is `xmm2` (use 5), the focus `xmm3` (use 6).
- **Rays (mended above: they are (sin, 0, cos), not (cos, 0, sin)):** `0x144993860` gives the sine first (`0x14499388a`: x, 1 - x*x/2), so that an arc lies around ahead; `0x144a349a0` turns it to the
  left (-1, 0, 0) and right (1, 0, 0) for two channels.
- **Four rays: INFERRED. WRONG, 2026-12-31: eight for one channel, four for two (57.6).** `0x144a35590` rounds pi * f / channels + 1.01 up to a multiple of 4, which is four for every f up to 1.27 (one channel) or 2.54 (two). Who writes f (`+0x4c` of the device) lies in
  the protected code (`0x144a3e2f0` jumps there) and was not read. With eight rays one side would differ by 0.006 in the mean and 0.08 at the most.
- **For two speakers or for headphones: the rule we take is the one for headphones, by our own choice. Changed on 2026-12-31: now the rule for speakers (57.6) (found 2026-12-27, 17:20; this chat had built it without saying so).** The formula with the three numbers
  counts only when `i[device+0x54] == 1` (`0x144a392fe`). That field is the panning rule: `0x1449e9210` (GetPanningRule) returns it, `0x144a40890` writes it for the message that only `0x1449efad0`
  (SetPanningRule) sends, and nothing that can be read calls that. The start of the game writes 0 for it into the settings of its output (`0x14401e7b5`, `+0x28`; `+0x20` and `+0x2c` too) and then lets
  `0x1449e89c0` fill in the rest, whose end is protected (`0x144a44d00` to `0x144a406d0`). So the game most likely runs with 0, the rule for speakers: INFERRED.
  - That rule is `0x144a33670`: between two neighbouring speakers, with four numbers for each pair, `p = (x*m0 + z*m1)^2`, `q = (x*m2 + z*m3)^2`, shares `p/(p+q)` and `q/(p+q)`; mean and root as before. **[Job 265, confirmed + refined 2026-12-31: scans layout rows from i=0 with NO bound check, accepts first row with `L0=x*m0+z*m1>=0 && L1=x*m2+z*m3>=0`; `p=(L0+eps)^2`, `q=(L1+eps)^2`, eps 1.1920929e-7 (`0x14550d418`); writes `weight*p/(p+q)` to `u16[descRow+i*4+2]` and `weight*q/(p+q)` to `u16[descRow+(i+1)*4+2]`; arg2 count unused; weights `w_L0=nodeSpread01` and `w_L1=1-nodeSpread01` when FC present and spread<1 (two calls `0x144a39373`/`0x144a393ad`); then `1/(activeInputChannels*K)` and `sqrtps` (`0x144a39516`); K=4 for mono/spread>0 from `0x144a35590`/`f[device+0x4c]` (writer of `f[device+0x4c]` not found; K multiple of 4 from `int(pi*f/ch+1.01)`); headphone branch only if outputMask==3 and `i[device+0x54]==1` (`0x144a392f1..302`); angles: builder `0x144a34b30` readable reads 3 angle floats `q[device+0x40]` (+0x44/+0x48; centre `f[device+0x50]`) sin/cos `0x144993860`, builds 4 coeffs/entry; `0x144a36a20`→`0x1598a91d0`→`0x144a35570`; writer of `q[device+0x40]`/`f[device+0x50]`/`q[device+0x148]` NOT FOUND: `0x144a3e2f0` = `jmp 0x1598abac0` protected (called from `0x144a438d0`), `0x1449f00f0` 0 callers/refs, `0x1449efad0` 0 refs. See Job 265.]**
  - The four numbers come from the angles at which the speakers stand (`+0x40` of the device, as an arc; `0x144a3e120`). Protected code writes them, the game never sets them (`0x1449f00f0`, SetSpeakerAngles,
    has no caller), and no such list stands in the readable data of either exe: **NOT FOUND**, so this rule is not built. **WRONG for Anno 1800, 2026-12-31: `0x1598a3cb0` has them as numbers in its instructions, and the rule is built (57.6).** The table at `0x145e5d130` (30, 45, 90, 135, 150 degrees) is another one: `0x144a36fe0`
    reads it at `0x144a37167` to spread the channels of a surround sound. **[Job 265, WRONG/corrected 2026-12-31: `0x144a3e120` is a readable getter (rad→deg ×57.2957764 `0x144f7cef0`; pair count via constant 0x633→3), NOT the source of the four numbers; the four numbers are built by readable `0x144a34b30(config, q[device+0x40], slot)` (3 angle floats; sin/cos; mid `(a1+a2)/2`) for standard masks or `0x144a35280` (static object `0x145e5d378`, vt calls) for others; angle writer still NOT FOUND (`0x144a3e2f0` jmp protected `0x1598abac0`; `0x1449f00f0`/`0x1449efad0` 0 callers/refs). Table `0x145e5d130` is NOT degrees/not surround spread: signed radians ±π/2, ±π/4, ±3π/4, ±π/6, ±5π/6 used at `0x144a3714a` only for standard→ambisonic (type 2) harmonic upmix (`0x144a3ba60`). Only the angle list is missing, not the readable rule.]**
  - What one hears of it: from 30 degrees beside the middle ours is 6.6 dB louder on that side; with speakers that stand at 30 degrees the game has the sound on that side alone. Sides are never swapped.
  - Anno 117 is made the same way: `0x145017687` compares its rule with 1, and its start writes 0 (`0x1445a3341`). **[Job 265, 2026-12-31: this 117 sentence was INFERRED from 1800; now confirmed for 117's own path only as far as: placed builder `0x145016410` takes sector angles `(a0..a3)` from `0x145015770`; on a miss for a typed config it calls protected `0x156198bc0` (`0x1450157e4`, >=0x1478ed000 BLOCKED) → 117 speaker angles NOT FOUND; 1800 writer `0x144a3e2f0` jmp `0x1598abac0` protected, `0x1449f00f0` 0 callers/0 refs; do not carry 1800 constants to 117.]**
- **Written as the engine does it:** the sine as a parabola, the arc sine as a polynomial that ends 0.12 short of a right angle. Not so: `rsqrt` is a whole root here, and the place is the middle of the object.
- **Left out:** more than two speakers (built since, 57.6); a path that goes on to other points (no object of Anno 1800 has one; the test `where_the_sounds_of_objects_play` tells if one comes); the curves on props `0x0c`, `0x0d`, `0x0e`, `0x47` (none in the banks of these sounds); several objects that share one sound
  (`0x144a2fa20`); cone and echo (second part of job 57).
- A sound of one channel in the middle is 0.707 left and right (3 dB less than before), one of two channels about 0.93. Measured on 114 objects, old and new code, 20 seconds each: half of them are 2 dB quieter from
  12 m, the loudest too; none needs another volume. `GAIN` only picks the usual step of the volume in the window and stays 6 dB; 7 of 78 objects were cut off from 5 m before, see the test `how_loud_objects_are`.

### 57.6 Two to eight speakers as the engine has them, Anno 1800 (read and built 2026-12-31)

Built in `rust/sound/src/speakers.rs` (which speakers, and the ring), `side.rs` (how loud on each), `mixer.rs`, `output.rs` and `which_speakers.rs` (what Windows has set up). One hears a
sound from behind the camera from the speakers behind. Films and sounds for Blender stay at two channels.

- **The angles: 45, 90 and 135 degrees (PROVEN).** `0x1598a3cb0` writes them as the speaker angles of an output, with the height 54.7: `c702 00003442 c74204 0000b442 c74208 00000743 41c700 cdcc5a42 c3`.
  `0x1598a6930` makes arcs of them and gives the smallest gap between two neighbours, 45 degrees. Ours reads the three from those bytes. What finds it again: 45, 90, 135 as floats, one after another.
- **The ring (PROVEN), `0x144a34b30`.** A speaker at angle a stands in the direction (sin a, 0, cos a). In front at -45 and 45, the centre at 0. With speakers at the sides and behind: 90 and 135; with
  one pair only: half way between, 112.5. Two speakers alone count once more at 135, each on its own side, so that what is behind sounds as what is ahead. The table of channels
  `0x145e5cf70 + (channels - 1) * 32` has the same order. Of two neighbours (x, z) and (x', z') it keeps, with D = x z' - z x': m0 = z' / D, m1 = -x' / D, m2 = -z / D, m3 = x / D.
- **A direction (x, z) is shared by the two it goes between (PROVEN), `0x144a33670`:** L0 = x m0 + z m1 and L1 = x m2 + z m3, the first pair where both are 0 or more; p = (L0 + e)^2, q = (L1 + e)^2,
  e = 1.1920929e-7 (`0x14550d418`); p / (p + q) to the one, q / (p + q) to the other. Each speaker has the root of the mean over all rays (`0x144a39516`).
- **With a centre speaker** the share c of it (prop `0x0e`, percent) goes round the ring with the centre, and 1 - c round the ring without it (`0x144a39373`, `0x144a393ad`).
- **Rays (PROVEN), `0x144a35590`:** n = int(pi f / channels + 1.01), up to the next multiple of 4, with f = 1 / the smallest gap = 4 / pi: 8 for one channel, 4 for two.
- **The side set by hand, `0x144a37310`:** x = 0.005 across + 0.5 (prop `0x0c`), y = 0.005 along + 0.5 (prop `0x0d`, from behind to the front; `0x1449fe480` looks for 12, 13 and 14), both 0 to 1, and c as before.
  One channel, squares: right r = (1 - c) x up to the middle, (x - 1) c + x after it; centre t = 2 c min(x, 1 - x); left 1 - r - t; each times what the front has. At the sides and behind: x and 1 - x times
  what they have. Front y and sides 1 - y with one pair (`0x144a3c4b0`); with two pairs front max((4 y - 1) / 3, 0), behind max((3 - 4 y) / 3, 0), sides the rest (`0x144a3c620`). Two channels: the first
  only left, the second only right, no centre. Not set by hand: 0.707 on both in front, and only with exactly left, right and centre the centre has its c. The speaker for low tones gets nothing.
- **Two speakers sound different now:** until this day ours was the rule for headphones. A sound that is 45 degrees or more off ahead is on that side alone; before it had some of it on the other.
- **Ours, not the engine's:** Windows is asked for the speakers by its core audio (GetMixFormat); an arrangement that is not in this list plays on two. Speakers that are behind and none at the sides
  (Windows' older 5.1) count as those at the sides, as the engine has one pair at 112.5 degrees either way. A change of the speakers while something plays is taken over at the next sound that is opened.
- **Not built:** the curves on props `0x0c` to `0x0e`; Anno 117, whose angles were NOT FOUND.

### 57.6 The cone of an attenuation at position mode 0 (job 61, 2026-12-27, 1800 exe)

**Checked by the archives chat (2026-12-27, 16:40), PROVEN: (a) and (c) as written, (b) with one correction: `arg1` is the LISTENER in every case, never the object that makes the sound.** `0x144a30780`
gives part 2 of an object of the table `[0x1462b8258]`, and `0x144a30f60` is what writes its `+0x60` (ahead) and `+0x78` (place). For mode 0 the way is `0x144a577c3` to `0x144a579c3`; beside the ear
`0x1449f3425` to `0x1449f3682`, with the ear's own ahead (`0x1449f35a2`); beside the object `0x1449f3796` with the same `r11`. So in words: the angle lies between where the sound goes to (up, for all
sounds of this game) and the line from the sound to the ear. Seen from above a sound with a cone is loudest, from low beside it it is quieter. Where it is read: `0x144a5ee40`, the loader. A bit of the
flag byte becomes `record+0xdf` bit 0; the two angles stand in the file as whole degrees and become half angles in radians (times 0.00872664619, `0x14550d4ac`), then come the loudness, the low-pass and the
high-pass of outside (`+0x20`, `+0x24`, `+0x28`), the numbers of the curves (`+0xd8` to `+0xde`) and the curves from `+0x30`. Only the direct way counts (`e+0x30`): what a sound sends to an echo does not get quieter.
The filters of the cone (PROVEN): `0x144a2d620` takes for the high tones the larger of the share (`e+0x5c`, 0 to 1) times the cone's low-pass and what the curve by distance (use 3) says there (`0x144a2d830`), and the
same for the low tones with the high-pass and use 4; the result goes the way of the distance filters (`e+0x60`, `e+0x64`).
The angle was checked with the game's own function: `anno_research 1800 run 0x144a2e620` for an ear 10 m to the side and 1,000 m below to 1,000 m above; our formula differs by 0.000003 at the most.

- **(a) Reached at mode 0? Yes — the gate is the 3-D bit, not the positioning mode.** In both per-pass
  voice updates the call to `0x144a2db20(node, entries)` (via thunk `0x144a30770`) is guarded only by
  `(b[state+0x10c] & 8) != 0`: `0x144a44a60 F6 83 0C 01 00 00 08 test byte ptr [rbx+10Ch],8`;
  `0x144a44a67 74 20 je 0x144a44a89`; then `0x144a44a6c call 0x1449f2d10`; if nonzero
  `0x144a44a75 48 8D 93 40 01 00 00 lea rdx,[rbx+140h]; 0x144a44a7c mov rcx,rbx;
  0x144a44a84 E9 E7 BC FE FF jmp 0x144a30770` → `0x144a2db20`; identical in `0x144a520d0` at
  `0x144a521a6..be`. The positioning mode `b[state+0x134] & 7` (0 at object / 1 beside object / 2 beside
  ear; read in `0x1449f2d10` at `0x1449f2dd2`, `0x1449f33a9`, `0x1449f3455`) is never tested before
  the cone. The cone itself is applied only if the attenuation record exists (`0x144a2db89` when
  `b[state+0x134] & 0x40`) and `b[record+0xdf] & 1` (`0x144a2dc50..59`). The cone factor multiplies
  **only `e+0x30`** (`0x144a2de20 F3 0F 59 4B 30 mulss xmm1, [rbx+30h]`, store `0x144a2de25`), the use0
  curve value that `0x144a2ea60` selects as the entry weight when `conn+0x16c == 0` (57.1 step 2:
  0→`+0x30`, 1→`+0x34`, 2→`+0x38`, `0x144a2ec61..93`); with `conn+0x16c == 2` the weight comes from
  `+0x38`, which the cone does not touch. The factor itself is computed for every mode.
- **(b) Angle between the entry's ahead vector and the line to the holder position.** `e+0x28` is computed
  by `0x144a2e620(arg1, scaleFactor, e)` — called at `0x1449f322f` (listener entries) and `0x1449f3682`
  (beside-ear path) with `arg1` = listener object, at `0x1449f3796` (beside-object path) with the
  same listener object (`0x144a30780(...)`; "emitter object" stood here, see above), and in the placement-template builder `0x144a576f0` at
  `0x144a579c3` (entries later copied for mode 0/1). In `0x144a2e620` (`0x144a2e6b1..e79c`):
  `Δx = f[e+0x18] - f[arg1+0x78]` (`t3`), `Δy = f[e+0x1c] - f[arg1+0x7c]` (`t1`),
  `Δz = f[e+0x20] - f[arg1+0x80]` (`t4`), `|Δ| = sqrt(Δx²+Δy²+Δz²)` (`t7`, xmm12;
  `0x144a2e6b1..e6e0`). Dot product of `Δ` with the entry ahead vector `e+0..8`:
  `0x144a2e6f3 F3 41 0F 59 50 04 mulss xmm2, dword ptr [r8+4]` (Δy·e_y),
  `0x144a2e6fd F3 41 0F 59 00 mulss xmm0, dword ptr [r8]` (Δx·e_x),
  `0x144a2e702 F3 41 0F 59 48 08 mulss xmm1, dword ptr [r8+8]` (Δz·e_z),
  `0x144a2e708 addss xmm2,xmm0`, `0x144a2e70c addss xmm2,xmm1`,
  `0x144a2e710 F3 41 0F 5E D4 divss xmm2, xmm12` (÷|Δ|),
  `0x144a2e715 0F 57 15 ... xorps xmm2, [0x14550f8c0]` (sign flip: negates the cosine), clamp to
  [-1,1] (`0x144a2e71c..72d`), arccos polynomial (`0x144a2e737..e798`, constants 84.3146591,
  242.719955, 262.813049, 131.11235, 29.6615391, 1.45183837, 1.53795266, π at `0x144f7b958..`), store
  `f[e+0x28]` at `0x144a2e79c`. So the angle is
  `arccos( ((arg1.pos - e.pos)/|arg1.pos - e.pos|) · (e+0..8) )` — between the sound's ahead vector
  `e+0..8` (the entry direction; for sounds placed through `0x1440206f0` it is the constant ahead
  `(0,1,0)` with up `(0,0,1)`, so it does not turn with the object, 57.5) and the line from the placed
  point `e+0x18..20` to the holder position `arg1+0x78..80` (the listener object for modes 1
  and 2; mode 0 uses the entries copied from the placement templates built by `0x144a576f0`,
  whose angle was computed by the same `0x144a2e620` at `0x144a579c3`). If `|Δ| == 0` (`t7 <= 0`) the
  angle is 0 (`0x144a2e6e6..798`), i.e. inside the cone, no change. The second angle `e+0x2c` is
  computed against `arg1+0x60..68` (`0x144a2e7cc..e838`) and is not used by the cone.
- **(c) Fields of the attenuation.** Record = `0x1449f44e0(state+0x120)` (`0x144a2db89`):
  - inner angle: `f[record+0x18]` (`0x144a2dd96`);
  - outer angle: `f[record+0x1c]` (`0x144a2dda7`);
  - loudness outside: `f[record+0x20]` dB, copied once to `f[state+0x128]` by `0x1449f55f0`
    (`0x1449f5623 i[arg1+0x128] = i[arg2+0x20]`) and read there as `f[arg1+0x128]` in `0x144a2db20`
    (`0x144a2ddba t4 = f[arg1+0x128]`); a second copy `record+0x24 → state+0x12c` at `0x1449f562c`;
  - cone present: `b[record+0xdf] & 1` (`0x144a2dc59`); curve uses: `record+0xd8/+0xd9/+0xda`
    (57.1).
  - Evaluation (`0x144a2dd96..de25`): if `f[e+0x28] <= record+0x18` → `e+0x5c = 0`, factor 1; else if
    `f[e+0x28] >= record+0x1c` → `e+0x5c = 1` (1.0f), else `e+0x5c = (f[e+0x28] - record+0x18) /
    (record+0x1c - record+0x18)` (0..1; angles in radians, the same unit as `e+0x28`); then
    `t = e+0x5c * f[state+0x128] * 0.05` (`0x144a2ddcc..`; `0.0500000007` at `0x14550d530`); if
    `t < -37` factor 0, else dB-to-linear polynomial
    `t6 = int(t*27866352 + 1.06535322e9); t7 = t6 & 0xff800000; t8 = (t6 & 0x7fffff) + 0x3f800000;
    factor = ((t8*0.325189769 + 0.0208057724)*t8 + 0.653043449)*t7` (`0x144a2ddd4..de15`); multiplied
    into `f[e+0x30]` only (`0x144a2de20..25`). Global curves `[0x1462b82d0]+0x50` (all three uses) and
    `[0x1462b82d0]+8` (`+0x30` only) apply after the cone (`0x144a2de2a..dec8`, 57.1).
- **Built for Anno 1800 (archives chat, 2026-12-27, 17:25; handed in, not in a build yet):** `rust/sound/src/cone.rs`, loudness and both filters, numbers from the exe. 28 sounds with 1,939 voices have one: sleds,
  carriages and small ships 115 to 250 degrees and -12 dB, riots 90 to 245 and -6 dB. None of them has a filter outside, so only the loudness changes. From as high as one is away it takes nothing, from three times
  as far as high 2.3 dB. Anno 117: none of the 87,344 voices of its events has a cone.

## Sounds of the shows (both games, 2026-12-27)

- What is played is the game's, when is the show's (`rust/app/src/noises.rs`, `rust/sound/src/happens.rs`): the shell, bomb or rock is an asset with a `SoundEmitter`; its lists are named by
  the readers 0x1420d6690 (Anno1800.exe: `ProjectileLaunch`, `ProjectileImpact`, `ProjectileVolley`) and 0x14283d790 (Anno117.exe: `OBJ_ProjectileLaunch`, `OBJ_ProjectileImpact`).
- Anno 1800: `Big_Bertha_Shell` 101955 has 235845 `com_big_bertha_launch_os` and 235844 `com_big_bertha_impact_os`; the bomb 1047 has 200968 and 200967; the armed airship 1056 hums with
  200990 `veh_eots_airship_med_lp` (`MovementStart`); a building that falls has `BuildingRuined`.
- Anno 117: the stone of the onager 26295 has only an impact, 44498; the rock of the volcano 149382 has 151772 `evt_env_spot_rockfall_trail` in flight and 149828 `evt_env_spot_rockfall_impact`;
  a building has `OBJ_RuinedOwned`.
- Whose sounds a shell or rock takes: the asset that shows its file. The three files of the volcano's rocks (`smoke_volcano_rock_01`, `_03`, `_04`) belong to 149382; until v0.0.15 the show asked the rock's
  own number and stayed silent at most buildings. The onager has no launch sound in an asset: its sounds stand in the animation track of `onager.cfg`, 50222 `evt_uni_grn_com_onager_arm` 33 ms and 50223
  `evt_uni_grn_com_onager_launch` 1,267 ms after its sequence begins; its stone leaves at 1.600 s. The tracks of the `Big_Bertha` of Anno 1800 have none. (Read in the files 2026-12-27.)
- INFERRED: that the game plays `ProjectileVolley` once for several shots instead of a launch for each. The shows play each launch.
- Anno 1800, a ship that moves (PROVEN, 2026-12-27): `0x140db81c0` takes at each tick the speed of what can walk (`0x140db83bb`, call `0x140de1560`) and tells it
  to the sounds of that object as `0x9b6cf5f7` (`0x140db83cf`), which is 202442 `gp_cmd_ship_motion_speed`; and how far it turned as `0x8c13fb4` (`0x140db8431`), 215921
  `gp_cmd_ship_motion_delta_angle`. The event 200990 of the armed airship has a container 153615796 that plays nothing at `B_not_moving` (202444, group 202445
  `SW_cmd_ship_motion`). Mended in v0.0.14: `Rules::values` tells the airship's own `ForwardSpeed` (1056: 13), so it hums as one that flies.
- Left out: the burning arrows, the rumble of the mountain itself (`PhaseAudioState` 149704). **Confirmed 2026-12-27 (job 68):** the rumble proper is the CameraShake sound event 150066 `evt_cam_dlc_voclano_earthquake_start` (bank 1412296107), switched by group `st_volcano_phase` (state 149704 = `st_volcano_phase_02_Eruption`, media 570404686); the same state also switches the `evt_environment` 3283510066, music and murmur/ambience branches, and the state is set globally by `0x142d2fd70` → `0x142d35ab0` each volcano-manager update. See "Anno 117: the volcano's eruption (job 68)" at the end of this file.

### Built, upgraded, fallen: which list when (both games, read in today's exes 2026-12-27)

A building is told events by number; one function in each game turns the number into a list of its `SoundEmitter`. The lists of `SoundEmitter` in our notes of 45.1 (Anno 1800) are right: confirmed
2026-12-27 in the reader 0x1420dc520 and in the table 0x140dba4cc of 0x140db97c0. Anno 117: reader 0x1428445a0, table 0x14366375c of 0x143662160.

| What happens | Anno 1800: event, list, who tells it | Anno 117: event, list, who tells it |
|---|---|---|
| placed, a plan too | **[Job 208, confirmed 2026-12-30: event 3 at 0x1408c5323 unless flags bit0; BuildSuccessfulUnique only Dockland-Main 601470; see "Job 208".]** 3, `ConstructionSounds/BuildSuccessful` (+0x58), `BuildGameObject` 0x1408c3e30 at 0x1408c5323 unless bit 0 of its flags | **[Job 181, confirmed 2026-12-29 single-player/local variant; addition: other-player variant reads `+0x2e0` `MP_BuildSuccessful` (`0x1420de421`); see "Job 181".]** 3, `ConstructionSounds/BLD_Build` (+0x70), `BuildGameObject` 0x143150c30 at 0x143151c62 unless bit 0 of its flags |
| upgraded | **[Job 208, confirmed 2026-12-30: event 4 at 0x140c1b9c0/0x140c1bac4 confirmed; see "Job 208".]** 4, `ConstructionSounds/BuildUpgrade` (+0xd0), 0x140c1b9c0 at 0x140c1bac4 | **[Job 181, confirmed 2026-12-29; addition: monument stage completion also plays event 4 at `0x1410915be..cf` variant `0xffffffff`; see "Job 181".]** 4, `ConstructionSounds/BLD_Upgrade` (+0xe8), 0x143606ce0 at 0x143606df6, with the asset of the NEW building | **[Job 182, confirmed 2026-12-29: event 4 also at `0x143385284` in `0x143384ec0` (word 4 at [rbp-4Ah]); see "Job 182".]**
| nothing left of its health, and `HasRuinState` | 22, `BuildingRuined` (+0x2b0), `CPropertyAttackable::DeactivateToRuinState` 0x140cf0090 at 0x140cf075a **[Job 239 confirmed 2026-12-30: same; without HasRuinState `0x140cf02bc` → Destruct 0x140c164e0(obj,1,0x37ffc) at 0x140cf046d; see Job 239]** | `RuinStateHelper::EnterRuinState` 0x1437b09a0: 51 `OBJ_RuinedByCombat` (+0x590) when weapons did it, else 19 `OBJ_RuinedOwned` (+0x560), 63 `OBJ_RuinedNotOwned` for that of somebody else (0x1437b0de7 to 0x1437b0e17) |
| the same without `HasRuinState` | 7, `DestroySounds` (+0x28): 0x140cf02bc leads to 0x140c164e0, 0x140c14650 at 0x140c14892 | 0x14372eee9 leads to `DestructNextGameTick` 0x143381e60; INFERRED by its name that it tells 6, `OBJ_DestroyOrKill` (+0x28) **[Job 208, confirmed mapping/trigger still UNKNOWN 2026-12-30: 117 dispatcher event 6 -> +0x28 OBJ_DestroyOrKill (ordinal 6); event 50 -> +0x40 OBJ_SelfDestroy; batch command handler 0x14415a790 calls 0x143515ce0(3, 50, ...) at 0x14415aa4c; DestructNextGameTick 0x143381e60 queues protected 0x1511c24c0; plain caller for 6 not found; see "Job 208".]**: who tells 6 and 50 (`OBJ_SelfDestroy`) stands only in protected code, UNKNOWN | **[Job 217, corrected 2026-12-30: event 6 `OBJ_DestroyOrKill` -> +0x28 and ordinal 6 confirmed; "who tells 6 and 50 stands only in protected code" is WRONG for 50 — player demolish (context 2) reaches event 50 at `0x14337ff3d` via thunk `0x1433838a0` (body `0x14f1be8b0` at/above `0x1478ed000` UNKNOWN); event 6 is context 1 only; `OBJ_DestroyOrKill` 377 assets + 66 templates today; see "Job 217"]**
| its ruin is made whole again (read 2026-12-31) | 23, `BuildingRepaired` (+0x2c8, put there by the reader at 0x1420de318), `CPropertyAttackable::ActivateFromRuinState` 0x140cf0ed0 at 0x140cf1604, the only one that tells 23; the table takes the list at 0x140dba24f | 20, `OBJ_Repaired` (+0x5a8, put there by the reader at 0x142846862), `OnRuinStateEnded` 0x1437b1290 at 0x1437b17c0; the table takes the list at 0x1436625d5 |

- **Repaired, in our program (2026-12-31):** `What::Repaired` in `rust/sound`; `rust/app/src/show.rs` tells it where a building that a show wrecked stands again, instead of `Built`. OURS: a building without a ruin state is never
  repaired in the game; in a show it stands again with the list of one built. Not used: `OBJ_Repairing` of Anno 117 (event 29, a loop), as no show has a slow repair. What finds the places again after an update: the names
  `BuildingRepaired` and `OBJ_Repaired` in the readers, and from the table of the events who tells that number.
- **Exploding, burning, shaking (read 2026-12-27, 18:05):**
  - Anno 1800: an incident tells the building that it takes hold of a number by its kind (0x140ac1770: kind 0 -> 19 `IncidentSounds/InfectedFire` +0x250, 1 -> 21 `InfectedRiot` +0x280, 2 and 4 -> 20
    `InfectedIllness` +0x268, 3 -> none), told in `IIncident::AddBuilding` at 0x140aba9c6 and stopped in `RemoveBuilding` at 0x140abb9ed. An explosion tells 24 `ExplosionOneShots` (+0x298) once:
    `CIncidentExplosion::OnBuildingAdded` 0x140ac3af0 at 0x140ac3dfb. No earthquake exists there.
  - Anno 117: the infection's own setting `IncidentSoundEmitter` (+0x4a, reader 0x142969ad0) says the number; `TryStartInfection` begins it and `StopInfection` ends it (0x143734b82 and 0x14373521e, both
    through 0x143737f70 to 0x143783cc0). 0x1439fac80 gives every number its name (data set `SoundEmitterTypes`): 16 `BLDIncidentFire` (+0x4e8), 17 `BLDIncidentIllness`, 18 `BLDIncidentRiot`,
    64 `BLDIncidentTremor` (+0x530: `evt_sfx_inc_earthquake_lp_start` and a frightened crowd), 21 `BLDExplosionOneShot` (+0x548, which no asset fills), 50 `OBJSelfDestroy`, 63 `OBJRuinedNotOwned`,
    60 and 61 `OBJDamageStage01/02`. Read out of the same function: 19 `OBJRuinedOwned`, 20 `OBJRepaired`, 24 `BLDDowngrade`, 51 `OBJRuinedByCombat`, 52 `BLDBuildNewUnique`.
  - With it 0x143783cc0 sets the switch `ObjectInfectedSwitch` of `SessionSoundConfig` (+0xaac: group 156746, 156744 while it lasts, 156745 after it) on the building. It chooses among sounds, it is no loudness.
- **Counted in the installed games (2026-12-27, 18:00; test `what_shows_have_to_play`), building files that have a sound for it:**

  | what | Anno 1800, of 3,132 .cfg | Anno 117, of 2,062 .cfg |
  |---|---|---|
  | placed | 3,132 | 1,494 |
  | upgraded | 3,132 | 2,060 |
  | falls by itself | 2,089 (before this 124) | 1,476 |
  | falls by weapons | 2,089 | 1,474 |
  | explodes | 305 by `ExplosionOneShots` (counted again 19:06); the others take what most of these have (ours, next part) | none: no asset fills the game's own list; ours, next part |
  | burns | 433 | 1,266 |
  | the ground shakes | none: that game has no earthquake | 1,350 |

- `HasRuinState` stands in another class in each game: `Attackable` +0x50 in Anno 1800 (reader 0x142069260 at 0x1420694d6), `Health` +0x39 in Anno 117 (0x14295f310 at 0x14295f50e). Where no file says it,
  it is 0: 0x142068c82 and 0x14295e96d. In the files: 237 assets and 63 templates of Anno 1800, 46 and 47 of Anno 117.
- A plan makes the sound when it is placed and again when it becomes real. Anno 1800: in `BuildGameObject` the way of a plan (`BlueprintBuiltEvent`, 0x1408c4ce9) and that of a building
  (`ObjectBuiltEvent`) meet at 0x1408c5296, before event 3. The tool that makes it real is the one for upgrades: 0x140c1b1d0, 0x140c1b9c0 tells event 4 first (0x140c1bac4), then sees that it is a plan
  (bit 5 of +0x58, 0x140c1bad1) and lets it be built anew at its place (0x140870970, 0x140870f00: flags 0x40 or 0x20, and 0x80; bit 0 is not among them, so event 3 comes too **[Job 181, confirmed 2026-12-29: exact formula `(((u8(arg5)^1)+1)*32) | u16(arg6) | 0x80` (`0x140871043`), arg5=0 -> 0xC0 (+0x200 if `0x140c19a50` true), bit0 clear -> event 3; see "Job 181".]**). Anno 117: 0x14314ad40 does the
  same (flags at 0x14314aeff; bit 0 is what 0x14314a0c0 was given: 0 at 0x143d33a1a, what the command says at 0x143d3376e, the opposite of its sixth value at 0x143386c54). **[Job 182, confirmed 2026-12-29 in code: `0x14314a0c0` calls `0x14314ad40` at `0x14314a7bf` (arg4=0, arg5=home_20); flags formula `0x14314ae84..b0`; see "Job 182".]**
- How many buildings are placed at once goes to the sounds of Anno 1800 as 3118680173 (asset 200918 `gp_sfx_aui_place_count_bld`) **[Job 208, added detail 2026-12-30: 200918 = MultiActionBuildingCountRTPC; 1800 0x14076b630 sets RTPCs 200918/200919 on "MultiAction" and switch group 200783; old name not re-verified; see "Job 208".]**: with several a second voice joins. Who tells it was not looked for; a show places one.
- Other ways to `BuildSuccessful`: a district's first building (0x140b0b6f6), quests (0x140b442f7); Anno 117 0x1432e993a. They tell the same event 3.
- Left out, both of Anno 1800: `BuildSuccessfulUnique` comes on top for the first of its kind (0x140dba37b to 453), which only the asset 601470 has; what another player builds has `MultiplayerBuildingSounds`.
- Ours, said in the code: a building whose ruin has no sound is silent in the games; in a show the whole house falls, so it takes that of one that is destroyed.

### The shows that were silent: ours, with sounds of the same game (2026-12-27, 19:00)

No game takes a building apart or puts it together, so no list of an asset has a sound for a part that lands, for a storm around a building or for a hole that draws it in; Anno 1800 has no
earthquake, and in Anno 117 nothing explodes. What a show plays then is the **viewer's own choice** (`Rules::stands_in`, one table for each game in `rules_1800.rs` and `rules_117.rs`), no rule of a game:

- **What most objects of the game have for it** (`StandsIn::Usual`, counted in the game's own files when it is asked for the first time): placed, upgraded, ruined, shot, exploding (Anno 1800),
  burning, shaking (Anno 117). So a house without an explosion of its own has the one of the 293 houses and factories that have one.
- **A sound that was made for something else** (`StandsIn::These`), picked by its length, its tones and how loud it is, NOT by ear: `sound/src/shape.rs` tells the share of its power below 120, 500 and 2,000 hertz,
  when it is loudest and over, and draws its tones; test `what_sounds_are_called_so` with `ANNO_DRAWS`. The second number is how many decibels louder than in the game.

| in a show | Anno 1800 | Anno 117 |
|---|---|---|
| a heavy part lands or docks | 214786 `aui_bld_place_public`, +3: a deep thud and half a second of clatter | 149828 `evt_env_spot_rockfall_impact`, -3: a rock that hits |
| a light one | 214785 `aui_bld_place_ornamental`, +6: a short knock | 50105 `evt_ux_3d_construction_farm_module_self_destroy_tp_start` (until 2026-12-27 180585 `evt_ee_pro_object_impact`, which nobody hears from more than 30 to 60 m) |
| a storm, a whirlwind | 202355 `exp_storm`, +10 | 36677 `evt_env_loc_sea_start`, +3 (the open sea, broad and even), and of 151885 `evt_ux_2d_notification_banner_volcano_phase_p3_winter_start`, +7, only the recording 436686908 `WINDGust_GustHowl_007`: the other one of it is a gong. No event of this game is a storm by its name |
| a black hole | the same storm, +6, over 276957 `bld_mining_cable_pulley_lp`, -4 | 185343 `evt_ee_pro_portal_lp`, +8, with the sea, +2 |
| the ground shakes | 276957 (even, 86 % below 120 hertz) with 279014 `env_spot_storyisl_ruins_DebrisExterior_os`, +8: stones that trickle | its own, or the usual |
| an explosion | its own, or the usual | of 147816 `evt_env_spt_volcano_explosion`, +8, only the bang with which it begins, 987780395 `NATDVolc_VolcanoEruptionDirectStereo_v2` (its echo and a second bang come 5 and 8.2 seconds later, when the show is over), and with it what the building has for falling by weapons |
| an explosion that runs backwards | the one for an explosion, turned round (`Library::makes_backwards`): it swells while the pieces fly back and ends when all shuts | the same |

- Which landings are heard (`noises::thuds`): the hardest first, none within 0.11 s of another, heavy ones 0.3 s apart, each as loud as it is hard. A show that takes a building apart without
  anything that strikes it (lifted off, blown away) has a soft one, 0.3 of that, where a piece comes loose.
- What the game plays once and a show needs for longer comes again and again, and a second time half its length later (`sounding::lasting`).
- What is shot, dropped or thrown takes its sound along (`sounding::Flying`). **Anno 1800, PROVEN 2026-12-27:** `CGameObject::SetPositionAndDirection` 0x140c18f40 calls slot 13 of the object (`call [rax+68h]` at 0x140c19413,
  table 0x14510ddc0) = 0x140c10140, which tells its sound part 0x140db8460(part, 6) at 0x140c10251; that takes the place of `SoundEmitterDummy` or of the object and hands it on: 0x140269bd0 at
  0x140db8571, 0x140c424a0 at 0x140269c8b, 0x1440206f0 at 0x140c425e4. **Anno 117, half of it:** the sound part (table 0x14574d560, slot 1 = 0x1436614f0) does the same when it is told number 7: 0x142d0e7e0 at 0x14366160c.
  It is told so when an object begins (0x1433accb0 tells it to every part, 0x143663860 when its sounds start). That a MOVE tells it is INFERRED: 0x143384300, the same function of this game, goes on at 0x143384860 into
  protected code. In a show of ours it is a choice for both games.
- Slow motion (`sound/src/slowed.rs`, `app/src/slow_sounds.rs`; ours): below a pace of 0.7 that lasts longer than 0.3 s the sounds of the show are stretched and get dull with it, with a low rest below 25 hertz taken away; the
  short stops after a blow (under 0.13 s) and shows that run faster do not touch them. The sounds of the building itself are not slowed.
- A building in pieces does not work: its hammers and people fade out within 0.4 s once it breaks and come back when it is whole (`Show::works`; ours).
- The mixer: a sound that is stopped fades within 2,400 samples (0.05 s), the volume moves evenly over a block, and what would be cut off at the top is taken back before it (0.98 of the loudest that fits,
  `sound/src/limiter.rs`; ours: both games have a plug-in of Audiokinetic on their output, whose settings are not decoded).
- To hear nothing and still see it: `anno_asset_browser.exe --model <game folder> <cfg> --check <file.tga> --sounds ["<part of a show's name>"]` plays every show without a window through the window's own players
  and tells for each how many sounds came, how loud every second is, where it is silent, and draws its tones into `<file>/`.

## Anno 117: bank-node positioning modes 0, 1, 2 and left/right of one- and two-channel sounds (job 60, 2026-12-27, installed exe)

Anno 117 only (installed `Anno117.exe`, addresses below `0x1478ed000`; protected items marked UNKNOWN and not
read). **Two numbers are both called mode and are not mixed here:** **(i) speaker-panning type** live
`+0x164 & 7` (initialised from bank place bits 2..3, bank `+0xC5 & 7`; also live prop `0x40`); **(ii) bank
positioning mode** bank `+0xC0 & 7` = place bits 5..6 → live `+0x198 & 7`. Partly answered: (a) complete;
(b) dispatch and side chain proven, exact place selected by the sub-values `live+0x198` bits 3..5 UNKNOWN;
(c) speaker-panning types 0/1/2 for standard stereo output proven for mono and 2-channel input (mode 2
formula derived from the code; surround/3-D matrix formulas UNKNOWN, see 60.4).

### 60.1 (a) The 117 bank-positioning reader and where the mode lands (PROVEN)

- **Reader `0x14503a0c0`** (782 B) — the 117 twin of 1800's `0x144a02530` (same stream cursor `q[arg2]`,
  same bit tests, same 3-D automation block): `0x14503a0ca 48 8B 02 mov rax,[rdx]`;
  `0x14503a0d3 0F B6 10 movzx edx,byte ptr [rax]` = place byte `t1`; cursor `q[arg2]` incremented.
  - bit 0 → 64-bit property-presence mask `q[node+0x88]`: `|= 0x103FFE000000000` if set, else
    `&= 0xFEFC001FFFFFFFFF` (`0x14503a0dc..107`; 1800's 32-bit `+0xB0` mask `0x20000FFE`/`0xDFFFF001` at
    `0x144a0256c`); if bit0 = 0 (flat) return 1 (`0x14503a12d..130`).
  - bit 1 → bit 7 of byte **`node+0xC4`** (`0x14503a112..127`).
  - bits 2..3 → bits 0..1 of byte **`node+0xC5`** (`0x14503a136 80 A3 C5 00 00 00 F8 and [rbx+0C5h],0F8h`;
    `0x14503a147..14f shr al,2; and al,3; or [rbx+0C5h],al`).
  - **bits 5..6 → bits 0..2 of byte `node+0xC0` = POSITIONING MODE**:
    `0x14503a140 80 A3 C0 00 00 00 F8 and byte [rbx+0C0h],0F8h`;
    `0x14503a14a C0 EA 05 shr dl,5`; `0x14503a155 80 E2 03 and dl,3`;
    `0x14503a158 08 93 C0 00 00 00 or byte [rbx+0C0h],dl`.
  - if bit 1 = 1, a second place byte `t2` follows (`0x14503a16f movzx edi,[rax]`): node `+0xC0` bits 3..7
    are rewritten from `t2` (bits 3,4 = t2 bits 0,1; bit 6 = t2 bit 3; bit 7 = t2 bit 4;
    `0x14503a17c..1c9`), node `+0xC1` bits 0..1 = t2 bits 5,7 (`0x14503a1dd`).
  - **mode 1/2 gate:** `0x14503a1e3 41 80 F8 01 cmp r8b,1`; `0x14503a1e9 41 80 F8 02 cmp r8b,2` →
    `0x14503a200 call 0x145035130(node)`: parses the 3-D automation block into bank node `+0x58` (count
    `w[q[+0x58]+0x22] & 0x7FFF`, bit15 = t2 bit6 (`0x14503a24b`), byte `+4`, dword `+8`, points array
    `q[q[+0x58]+0x18]` of 0x18-byte entries with 3 floats at `+0xC/+0x10/+0x14`, `0x14503a33a..378`).
    **Mode 0 skips the automation block.** 1800's equivalent is `node+0x80` with `(mode-1)<=1` at
    `0x144a02625`.
- **Callers of `0x14503a0c0`:** common base-node reader `0x145039c20` at `0x145039fac` (called by
  `0x14500b290`, `0x145085e00`, `0x145086110`, `0x145088350`, `0x145089f00`, `0x1450a7520`,
  `0x1450c40c0`) and vtable method `0x144fe9380` at `0x144fe9436`.
- **Where the mode lands (live node):** bank word `+0xC0` is copied to **live node `+0x198`** by
  `0x1450360f0` at `0x145036178` (`movzx eax,word [rsi+0C0h]`; `66 41 89 46 18 mov word [r14+18h],ax`,
  `r14 = live+0x180`; caller `0x145043330` at `0x14504339f`). So **live `+0x198 & 7` = bank `+0xC0 & 7`
  = `(place>>5)&3` = positioning mode**. Bits 3..5 of `live+0x198` = second-byte `t2 & 3`; bit 6 is then
  overwritten from property `0x2D > 0` (`0x145036264`).
- **Place byte → node offsets, 1800 vs 117 (do not carry 1800 offsets):**

  | place bits | Anno 1800 (`0x144a02530`) | Anno 117 (`0x14503a0c0`) |
  |---|---|---|
  | 0 | `node+0xB0` 32-bit mask `0x20000FFE`/`0xDFFFF001` | `q[node+0x88]` 64-bit mask `0x103FFE000000000`/`0xFEFC001FFFFFFFFF` |
  | 1 | `node+0xBD` bit 1 | `node+0xC4` bit 7 |
  | 2..3 | `node+0xBD` bits 2..3 | `node+0xC5` bits 0..1 |
  | **5..6** | **`node+0xB8` bits 0..2** | **`node+0xC0` bits 0..2** |
  | 2nd byte (if bit1) | `+0xB8` bits 3..7, `+0xB9` bits 0..1 | `+0xC0` bits 3..7, `+0xC1` bits 0..1 |
  | automation block | `node+0x80` (modes 1/2) | `node+0x58` (modes 1/2, via `0x145035130`) |
  | mode 1/2 gate | `(b[node+0xB8]&7)-1 <= 1` (`0x144a02625`) | `==1` or `==2` (`0x14503a1e3/1e9`) |

- **The other mode (speaker-panning type) is separate:** `0x1450355d0` (called from `0x1450360f0` at
  `0x145036162`) at `0x14503593d..950` copies bank `+0xC5 & 7` → **live `+0x164 & 7`** and bank `+0xC4`
  bit 7 → **live `+0x164` bit 3** (3-D flag). Live prop `0x40` also writes `+0x164 & 7` (`0x145042fa0` at
  `0x1450430d4`); prop `0x45` sets bit 3 (`0x1450430fb`). Bank positioning mode (`+0xC0 & 7`) is **not**
  copied to `+0x164`.

### 60.2 (b) Per positioning mode: whose place, and which function works the side out (PROVEN dispatch, partly INFERRED)

- **Bank read:** mode 0 skips the 3-D automation block; modes 1 and 2 parse it into bank `+0x58`.
- **Per-voice 3-D update `0x145040fc0`** (2676 B; callers `0x144ff0df0` @`0x144ff0f4c`, `0x14502a080`
  @`0x14502a261`): first calls `0x145043330(arg1, arg2)` at `0x145041014` (state updater running
  `0x1450360f0`, hence the `+0xC0` → `+0x198` copy). Branches on `live+0x198 & 7`:
  - `0x14504104c 0F 84 39 05 00 00 je 0x14504158b`: **mode 2** top branch. `0x14504158b` calls
    protected `0x15628fae0(q[live+8])` and `0x1562ad440(live+0x1a8, i[r11+0x18])` then builds listener
    entries in a loop `0x1450415f0..777`: listener = `0x144fdaf40(q[v94])`; entry `+0x10 =
    listener+0x70`, `+0x20 = listener+0x80`, `+0x48/+0x4c = angle*100`, `+0x58/+0x5c`, `+0x68 = -1`,
    `+0x6c = index`, `+0x70 = listener`.
  - `0x145041054 78 2D js 0x145041083`: sign bit of `+0x198` set → separate path (56-byte entries at
    `live+0x1c0`, count `+0x1c8/+0x1cc`, protected `0x15629cfe0`, not expanded).
  - else (modes 0/1): `0x14504105a call 0x14503f4a0(q[arg1+8])`; `0x145041075 call 0x14509e030(r1,
    live+0x1a8, q[live+0x1e0])` (fills entries from the object).
  - Later `0x14504136a t11 = b[live+0x198] & 7; if t11 == 1 goto 0x145041374`;
    `0x14504136e 0F 85 4D 06 00 00 jne 0x1450419c1`: **modes 1 and 2** need `q[live+0x1d0]` (automation
    block) at `0x145041374`: `w[q[live+0x1d0]+0x22] >> 15` → `0x14507d6a0(q[q[live+0x140]], t12)` at
    `0x1450413a9` (protected `0x1562b3d10` possible at `0x1450413ca`); **mode 0** goes to `0x1450419c1`:
    `r16 = 0x144fdb100(v46, v44)` at `0x1450419c4`, then `v45.vt19(v45, r16, v47)` at `0x1450419e2`.
  - **Per-listener loop** over vector `live+0x1a8` (stride 0x88, count `live+0x1b0`): listener =
    `0x144fdaf40(q[entry+0x70])` at `0x145041404`; `0x14504143b 0F 85 4E 04 00 00 jne 0x14504188f`:
    `if (b[live+0x198] & 7) != 2 goto 0x14504188f`. **Mode 2** (`0x145041449`): if `b[live+0x199] & 1`
    and `q[entry+0x50]` present, takes the automation/path point: entries `q[q[entry+0x50]+0x88]` stride
    0x30 (`0x145041487..4c5`), `0x14507d0b0(v64, v63)`, then writes the entry transform from the
    listener object: `d[entry+0x00] = d[listener+0x60]`, `i[entry+8] = i[listener+0x68]`,
    `d[entry+0xc] = d[listener+0x6c]`, `i[entry+0x14] = i[listener+0x74]` (`0x1450417b0..7c7`, listener
    axes/place; the "beside the ear" branch). **Non-mode-2** (`0x14504188f`): rotates/offsets the entry
    by the live transform `live+0x148..0x150` (products of entry basis vectors with live transform at
    `0x14504192b..981`) and calls protected `0x15601c5d0(listener, q[q[live+8]+8], entry)` at
    `0x14504198e`.
- **Per mode as far as proven:** mode 0 = no automation block/path (skipped at bank read, at
  `0x14504136e`, runtime `0x1450419c1`); modes 1 and 2 = 3-D automation block parsed and used
  (`0x145041374`, `q[live+0x1d0]`); mode 2 = listener place: listener entries built from
  `listener+0x60..0x80` (`0x14504158b` loop, `0x1450417b0..7c7`); mode 1 = non-listener path
  `0x14504188f` with the live transform. **INFERRED by analogy with 1800 job 57.5:** 0 = at the object,
  1 = beside the object, 2 = beside the ear. The sub-value `live+0x198` bits 3..5 (= second place byte
  `t2 & 3`) is read by `0x14506ad50` at `0x14506ae71` (`s_54 = (b[live+0x198] >> 3) & 7`) when the 3-D
  flag is set and gates `0x14506a720`/`0x14506a1d0` at `0x14506af42` (`(b[live+0x198] & 0x38) == 0`
  skips; output type 0x300 → `0x14506a720`, else `0x14506a1d0`; `s_54` passed as `+0x14`) — the 117
  analogue of 1800's `state+0x134 & 0x38`; **which value 0..3 selects listener place / object place /
  own path is UNKNOWN** (`0x14506a1d0`/`0x14506a720` not expanded). **WRONG / answered, 2026-12-27
  (job 60 remainder, raw `code` 0x14506af44..6c and 0x14506ae60..78):** output type 0x300 goes to
  **`0x14506a1d0`** (`0x14506af67`), every other output type to **`0x14506a720`** (`0x14506af60`);
  `s_54 = (b[live+0x198] >> 3) & 7` at `0x14506ae71` is read only when panning flag `b[live+0x164] & 8`
  is set; the branch after `0x14506af0c..42` is taken only when `i[node+0x1c0] != 3`,
  `b[live+0x164]&8` and `b[live+0x198]&0x38 != 0`; both 0x14506a720 (`0x14506a9f2`) and 0x14506a1d0
  (`0x14506a5e8`) store `conn+0x6c = max(conn+0x6c, s_54)` (not one writer only). Per-mode place and
  `live+0x199` bit0: see "60.5" below.
- **Which function works the side out:** in 117 the side is the Wwise connection channel matrix in
  `q[conn+0x100]` (swapped with `+0x108` by `0x145069f70` at `0x14506a06d..71`, job 54 §1), filled by
  **`0x144fd91c0(flag, &inCfg, node, conn)`** (called from `0x145069f70` at `0x14506a11f`):
  - output type 0x300 → identity `0x145018690` at `0x144fd9234`;
  - `i[conn+0x6c] != 0` (`0x144fd9250`) → **3-D path**: `0x144fd9455 call 0x144fd8a50(conn+0x58,
    conn+0x28, 1, &in, &out, &home, 0, count, r5+0x118, q[conn+0x100])`, which per emitter (0x30-byte
    entries at `conn+0x28`) calls **`0x145016410`** at `0x144fd8ba8/8d2f/8dca` (3-D matrix builder,
    8.7 KB; ambisonic/harmonic basis `0x1450116d0`, spread/focus sqrt at `0x14501684b`/`0x1450168e0`);
    if `f[conn+0x58+0x10] < 1` it blends a 2-D pan matrix: `0x145015da0` at `0x144fd8e7a` scaled by
    `1 - f[conn+0x58+0x10]` at `0x144fd8ec8..f84`. Entry fields: direction `+0x18/+0x1c/+0x20`,
    spread `+0x24`, angle `+0x28`, focus `+0x2c` (`0x144fd8c38..dca`);
  - else if `flag == 0 && (node+0x1c4 bit1) == 0` (`0x144fd9259..65`) → copy previous matrix
    `0x1451e6510(q[conn+0x100], q[conn+0x108], t1*4)` at `0x144fd92b1`;
  - else → **2-D path**: protected wrapper `0x15601e340(conn+0x58, &in, &out, 0, r3+0x118,
    q[conn+0x100])` at `0x144fd932d` (body UNKNOWN; calls `GetSpeakerVolumes2DPan` at `0x15601e39a`);
  - the 2-D pan struct `conn+0x58..0x74` comes from live `+0x154/+0x158/+0x15c/+0x160/+0x180 × 0.01`
    and mode `+0x164 & 7` (`0x14506ad50`/`0x145069f70`, job 54 §2: `conn+0x58` gain, `+0x5C/+0x60/+0x64`
    pan x/y/z, `+0x68` focus, `+0x70` mode, `+0x74` mask). So **the side function is
    `GetSpeakerVolumes2DPan 0x145015da0` (2-D) and `0x144fd8a50`→`0x145016410` (3-D)**; no game-side
    side function like 1800's `0x144a38110` exists. Which positioning mode routes to 2-D vs 3-D
    (`conn+0x6c` writer) was not found → UNKNOWN. **Confirmed and answered 2026-12-27 (archives chat 17:15; re-read in `code`:** `conn+0x6c` is the second place byte `& 3` = `(live+0x198 >> 3) & 7` (`s_54` at `0x14506ae71`), written at **`0x14506a9f2 89 87 7C FF FF FF mov dword ptr [rdi-84h],eax`** (i.e. `conn+0x6c`) only when larger than the current value (`cmp eax,ebx; jle` at `0x14506a9ee..f0`); 0 = side set by panning type `live+0x164&7`, 1 = the place, 2 = place and turn; the whole struct `conn+0x58` is built by `0x14506ad50`, which jumps to `0x14506a720`/`0x14506a1d0` when `b[live+0x198] & 0x38 != 0` (`0x14506af42..67`).**

### 60.3 (c) One-channel and two-channel sound → left/right (speaker-panning type 0/1/2, standard stereo output)

`GetSpeakerVolumes2DPan 0x145015da0`: xmm0 = panX, xmm1 = panY, xmm2 = pan3, xmm3 = spread; stack arg5 =
mode (`live+0x164 & 7`), arg6 = &inCfg, arg7 = &outCfg, arg8 = flags, arg9 = float* volumes, arg10 =
speakerInfo. Channel config word: byte0 = channel count, bits 8..11 = type (0x100 standard, 0x200
ambisonic, 0x300 object), bits 12+ = speaker mask (0x3 stereo, 0x4 center/mono). Dispatch: mode 0 or
normalized out channels == 1 → `0x145015ef9` → `0x145018830`; mode 1 → `0x145019190` at `0x145015ea0`;
mode 2 → `0x14501a2d0` at `0x145015ed8`; after modes 1/2 calls `0x145018c90` → protected
`0x15619cee0(&in,&out,vol)` at `0x145015eef` (body UNKNOWN). Output type 0x300 → `0x145018690` at
`0x145015f64`. Volume matrix layout: rows = input channels, row stride `align8(outChannels)` floats
(`((b[outCfg]+7)&~7)`), columns = output speakers (L at row+0, R at row+4 for stereo).

- **Mode 0, direct assignment, `0x145018830`:**
  - mono input (`b[inCfg] == 1`): mono output → `vol[0] = 1.0` (`0x1450188d5 mov [rdi],3F800000h`);
    output mask 0x7000 (3.0) → `vol[8] = sqrt(spread)`, `vol[0] = vol[4] = sqrt((1-spread)*0.5)`
    (`0x1450188a9..b9`); else standard stereo → **`vol[0] = vol[4] = 0.707106769`**
    (`0x1450188c0..cc`, constant `0x146323ba8`). Pan ignored.
  - 2-channel input → `0x14500fdd0(&in,&out,outChannels,vol)` at `0x145018919`; stereo output (mask 3)
    branch `0x14500ff8d`: per active input speaker bit `i` writes row = table `0x1453af850 + 8*i`
    (`0x14500ffe2..1001a`). Table rows: bit0 L = (1,0), bit1 R = (0,1), bit2 C = (0.7071,0.7071),
    bit3 LFE = (0,0), bit4 Ls = (0.7071,0), bit5 Rs = (0,0.7071) → **stereo input → stereo output is
    identity: L_out = L_in, R_out = R_in** (rows [1,0] and [0,1]). LFE flag 0x8000 handling
    `0x14501892b..964`.
- **Mode 1, balance/fade, `0x145019190`:**
  - `v1 = clamp((panX+1)*0.5, 0..1)`, `v2 = clamp((panY+1)*0.5)`, `v3 = clamp((pan3+1)*0.5)`
    (`0x1450191cd..24d`; panX+1 at `0x1450191cd`, ×0.5 / clamp).
  - mono input → standard stereo output: **`R = sqrt(v1)`** (`0x1450195d8 sqrtss xmm1,xmm6`; store
    `[vol+4]` `0x1450195e0`), **`L = sqrt(1-v1)`** (`0x1450195dc`; store `[vol+0]` `0x1450195e5`).
    panX -1 → L=1,R=0; 0 → both 0.70710678; +1 → R=1. panY/pan3/spread do not enter stereo output.
  - 2-channel input → stereo output (mask 3 branch `0x1450199ef`): identity 2×2 matrix initialised
    `0x1450199fe [r13] = 1.0f`, `0x145019a09 [r13 + stride*4 + 4] = 1.0f`; gain array `s+0x30`:
    `0x145019a32 sqrtss xmm1,xmm6` → `[r15+4] = sqrt(v1)`, `0x145019a36 sqrtss xmm0,xmm7` (xmm7 = 1 −
    v1 at `0x145019a28`) → `[r15] = sqrt(1-v1)` (`0x145019a3a/40`); every matrix row entry is
    multiplied by the per-output-channel gain (`0x145019f90..0x14501a0f9`); finally all entries are
    multiplied by `sqrt(outChannels)` = `sqrt(2)` (out channel count stored to `[rbp+0x100]` at
    `0x14501970f`; `0x145019efc mov ebx,[rbp+100h]`; `cvtsi2ss`/`sqrtps` at `0x145019f11..f27`;
    broadcast multiply `0x14501a130..1a170`). **Result: L_out = L_in·sqrt(2·(1−v1)),
    R_out = R_in·sqrt(2·v1)** (center v1=0.5 → 1.0 each; panX ±1 → √2 on one side, 0 on the other). **[Job 265, WRONG label 2026-12-31: `[rbp+0x100]` is low byte of normalised INPUT config (`0x1450196ce..6df`, stored `0x14501970f`), so multiplier is sqrt(inputChannels), not sqrt(outChannels); stereo→stereo numeric stands; not generalised to 6/8 output; type-1 2ch→5.1/6.1/7.1 corrected by Job 265 refute (surround spread via helpers, not front pair only); see Job 265.]**
    Then protected `0x15619cee0` is called (`0x14501eef`).
- **Mode 2, steering, `0x14501a2d0`:**
  - Input vectors: input mask `r9d = (i[inCfg] >> 12) & 0xffff7` (`0x14501a31b..32d`); for each set
    bit `i` copies the 3-float vector from table `0x146ba9fe0 + 12*i` (`0x14501a385..394`), count =
    popcount of mask (`0x14501a36a..3a9`). Table (from the exe, speaker positions in the listener frame
    x lateral, y front, z up): 0 L = (−1,1,0); 1 R = (1,1,0); 2 C = (0,1,0); 3 = (0,0,0); 4 = (−1,−1,0);
    5 = (1,−1,0); ... (the standard mono config has mask bit 2 → vector (0,1,0); stereo mask 3 → vectors
    L and R).
  - `0x14501c2e0(panX, panY, panZ, count, srcVecs, dstVecs)` (`0x14501a3dc`): componentwise
    **`dst = clamp(src + (|src|+1)·pan, −1, 1)`** (short `0x14501c330..c617`; constants 1 at
    `0x146323cb0`, −1 at `0x14632489c`). For mono vector (0,1,0): `x' = clamp(panX)`, `y' =
    clamp(1+2·panY)`, `z' = panZ`; for stereo L (−1,1,0): `x_L' = clamp(−1+2·panX)`; R (1,1,0):
    `x_R' = clamp(1+2·panX)`.
  - Standard output type (`(outCfg & 0xf00) == 0x100`, `0x14501a3f4`) →
    `0x145010c50(count, dstVecs, &outCfg, vol)` at `0x14501a40d`; ambisonic output ((outCfg & 0xf00) ==
    0x200) → `0x14501a640(v2, dstVecs, &outCfg, vol)` at `0x14501a621` (26-term basis `0x1450116d0`,
    not expanded → UNKNOWN).
  - `0x145010c50` for standard stereo output mask 3 (simple branch `0x145010cf8..d78`): speaker vectors
    from table `0x146ba9fe0` indices 0,1 = L(−1,1,0), R(1,1,0); term count = 1 (only x component;
    `0x145010dd4..df4`: edx = 1 when mask has no 0x210/0xff9c0 bits); component flag = `(mask & 4) != 0`
    = 0 (`0x145010ce3..cf8`); calls `0x145011520(count, dstVecs, 2, spkVecs, 1, &flags, rowBuf)`
    (`0x145010e46`). With flag 0 the linear branch applies (`0x145011650..666`):
    `W[v][j] = 0.5·(1 + spk_j.x·x_v)` (row v = input channel, column j = output speaker).
  - Back in `0x14501a2d0`: if output mask has center bit 0x4 and L/R bits 0x3 and spread < 1, surround
    spread blend for the center column (`0x14501a489..5aa`: `L += C·(1−spread)·0.5`, `R += C·(1−spread)·0.5`,
    `C *= spread`; not for stereo mask 3); then **`sqrt` of every matrix entry** (`0x14501a5f6 sqrtss` in
    the loop `0x14501a5c0..626`).
  - **Stereo results (mask 3):**
    - 1 channel (mono vector (0,1,0)): **`L = sqrt(0.5·(1 − panX))`, `R = sqrt(0.5·(1 + panX))`**
      (panX clamped to [-1,1]; panX −1 → L=1,R=0; 0 → both 0.70710678; +1 → R=1).
    - 2 channels (L vector (−1,1,0), R vector (1,1,0)): with `x_L = clamp(−1+2·panX)`,
      `x_R = clamp(1+2·panX)`: **row L → `[sqrt(0.5·(1−x_L)), sqrt(0.5·(1+x_L))]`**,
      **row R → `[sqrt(0.5·(1−x_R)), sqrt(0.5·(1+x_R))]`** (columns L,R). panX 0 → identity
      [[1,0],[0,1]]; panX +1 → both rows (0,1); panX −1 → both rows (1,0).
  - Surround/layout masks in `0x145010c50` (nonlinear weight branch `0x1450115e0..629`: for component
    `t` and speaker `s`: if `t ≥ 0`: `s ≥ 0 ? (2s−1)(t−0.5)+0.5 : 0`; if `t < 0`: `s ≤ 0 ?
    (2s+1)(t+0.5)+0.5 : 0`; linear branch `(s·t+1)·0.5`; tables `0x1453b04a0/570/640/6e0`,
    `0x1453b0770/810/8e0/990/a60`, accumulator `0x145014b50`, basis `0x1450116d0`) — not expanded →
    UNKNOWN for more than stereo output. **[Job 265, 2026-12-31: 2ch→6/8 decoded for all three types: type 0 `0x14500fdd0` tables 5.1 `0x1453afae0`/6.1 `0x1453afc50`/7.1 `0x1453afe00` rows r0/r1 identity → L→FL=1, R→FR=1 rest 0; type 1 `0x145019190`/`0x14501c8d0` front pair with `sqrt(2)*sqrt(1-v1)`/`sqrt(2)*sqrt(v1)`; type 2 `0x14501a2d0`→`0x14501c2e0`→`0x145010c50`→`0x145011520` weights (linear `0.5(1+s*t)`, nonlinear piecewise), vectors `0x146ba9fe0`, centre fold `0x145014b50` table `0x1453b0458`; fold record list beyond first records UNKNOWN; protected `0x15619cee0` call after modes 1/2; see Job 265.]** **[Job 265 refute, WRONG front-pair claim 2026-12-31: type 1 stereo→5.1/6.1/7.1 NOT front-pair-only: union tests `0x1450199f3..a26` call `0x14501da00`/`0x14501db60` (FL/FR/FC/BL/BR/SL/SR get real energy; corrected formulas in Job 265 section); type 2 flags/append/fold closed: 6.1 flag[1]=1 and skips fold (no centre), 7.1 appends ONE zero vector (9 cols), fold arg4=outCh limit 9/6 gives 5.1 SL/SR += .5·RC, 7.1 BL/BR += .5·RC, SL/SR += 0; blend BEFORE sqrt; 6/7-channel helpers `0x14501da00`/`0x14501db60` are also used for stereo input; see Job 265.]**

### 60.4 UNKNOWN / protected (job 60)

- Protected (>= `0x1478ed000`, not read): `0x15628fae0`, `0x1562ad440`, `0x15629cfe0`, `0x1562b3d10`,
  `0x15619cee0`, `0x15601e340`, `0x15601c5d0`, `0x156a33ef0`.
- (b) Which sub-value of `live+0x198` bits 3..5 (`0x14506ad50` `s_54`) selects listener place, object
  place or own path in `0x14506a720`/`0x14506a1d0`; bodies of `0x145040fc0` branches `0x145041083`,
  `0x14504158b`, `0x14504188f`, `0x1450419c1` not expanded; which mode/field sets `conn+0x6c` (2-D vs
  3-D choice in `0x144fd91c0`) unknown. **Answered in 60.5 (2026-12-27, job 60 remainder; raw `code`
  0x14506ae60..78, 0x14506af44..6c, 0x14506a5e0..5e8):** `conn+0x6c = max(conn+0x6c, s_54)` written in
  both `0x14506a720` (`0x14506a9f2`) and `0x14506a1d0` (`0x14506a5e8`); `s_54` is only nonzero when the
  3-D flag is set; per-mode place table and `live+0x199` bit0 below.
- (c) 3-D matrix builder `0x145016410` per-speaker formula (8.7 KB; only entry points, basis `0x1450116d0`
  and spread/focus `sqrt(max(farg3,0)*0.5*max(farg3,0)+0.5)` at `0x14501684b/0x1450168e0` proven);
  surround/layout steering branches of `0x145010c50`; `0x14501a640` ambisonic formula; `live+0x199`
  bit0 writer unknown. **2026-12-27 (job 60 remainder):** `live+0x199` bit0 answered (60.5: written by
  the word copy `0x145036178` from bank `node+0xC1` bit0; bank `node+0xC1` bits 0..1 = second place
  byte `t2` bits 5,7 at `0x14503a1dd`); matrix/surround/ambisonic formulas: answered in 60.5 where
  proven (weight function `0x145011520` linear/nonlinear raw; steering `0x145010c50` tables/passes;
  ambisonic `0x14501a640`; 3-D builder `0x145016410` main flow short-only); remaining UNKNOWNs listed
  at the end of 60.5.
- **Answered by the archives chat, 2026-12-27, 17:15 (read in the exe; nothing of it is built):** **Re-read 2026-12-27 (job 60 remainder, `code`): `0x14506a9f2` confirmed, with corrections in 60.5 — `0x14506a1d0` also writes `conn+0x6c = max(..., s_54)` at `0x14506a5e8`, and output type 0x300 goes to `0x14506a1d0` (not `0x14506a720`); weight function `0x145011520` and the `0x145010c50`/`0x14501a640` maps in 60.5.**
  - What decides between 2-D and 3-D: `conn+0x6c` is the second place byte `& 3` (`(live+0x198 >> 3) & 7`), written at `0x14506a9f2`, only when it is larger than what stands there. 0: the side set by hand alone;
    1: the place; 2: place and turn. The whole struct at `conn+0x58` is made by `0x14506ad50`: `+0x5c/60/64` the set side (live `+0x154/158/15c` / 100), `+0x68` the share of the place (`+0x180` / 100), `+0x70` the
    kind of the set side (`+0x164 & 7`).
  - `0x144fd77f0` makes one entry for each place: right, up and ahead of the ear (axes at `+0x3c/48/54` of the listener), divided by the size of the sound (`+0x60`); its width is the smaller of the emitter's own and
    the curve at the WHOLE distance (Anno 1800 leaves the height out there), its focus the curve alone.
  - `0x144fd8a50`, two speakers: the width is at least `up^2 / distance^2`, so what lies right under the ear is on both sides. Then `0x145016410`, the rays, focus and width as in 57.1, with the numbers of this exe;
    mean, root, mixed with the set side by the share. How many rays a channel has comes from protected code (`0x15619a040`): UNKNOWN. **[Job 265, 2026-12-31: protected `0x15619a040` is called at `0x1450173e4`; call target only, BLOCKED; readable placed split `0x14500f670` and final scale `1/(inCh*K)`/sqrt confirmed; angles from protected `0x156198bc0` NOT FOUND.]**
  - The set side in words: kind 0 leaves it out (one channel 0.707 on both sides, two channels as they are), kind 1 shifts the balance, kind 2 steers.
  - Whether the rule for headphones or for speakers counts: 57.5, the same gap. **[Job 265, 2026-12-31: 117 `0x145015770`→protected `0x156198bc0` on typed-config miss is the layout-record creator; readable code gives no speaker angles → NOT FOUND; rule value 0 path (speakers) is INFERRED for 117.]**
- Anno 117, the sounds of its volcano, looked up in assets.xml and audio_generated.xml (2026-12-27; nothing of it is built): the volcano itself (144835) has an empty `SoundEmitter`.
  `PhaseAudioState` 149704 `st_volcano_phase_02_Eruption` is no sound but a state of the group 149708; which sounds follow it was not looked up. The lava that splashes out of the crater
  is 149397 `volcano_caldera_splashes` (`VisualEffectConfig`: `ActiveSound` 147880 `evt_env_spt_lava_spout`, `MaxAttenuation` 20, from 30 s of the eruption on, files
  `lava_explosion_huge_colliding_01` to `_03`); the scene that our show draws has `_05` to `_07`, which name no sound. 147816 `evt_env_spt_volcano_explosion` is named by no asset.
  **Confirmed 2026-12-27 (job 68):** 149704 is the StateChoice `st_volcano_phase_02_Eruption` (WwiseID 1775903111) of StateGroup 149708 `st_volcano_phase` (WwiseID 2752118871), not a sound; it switches Wwise SwitchContainer branches in several banks: event 150066 `evt_cam_dlc_voclano_earthquake_start` (BNK_NONPREPARED, media 570404686 `NATDVolc_eartquake_rumble_low_001.wav` for Eruption / 388890267 for other phases), `evt_environment` 3283510066 and environment/mood/debris events (BNK_PREPARED), `wwe_music` 2843276012 (BNK_MUS_MAIN), 18 murmur events (BNK_VO_MURMUR). 147816 `evt_env_spt_volcano_explosion` (WwiseID 845563409) is still named by no asset (it has media in BNK_PREPARED but no asset or code chain calls it): not played by the phase state. Details in "Anno 117: the volcano's eruption (job 68)" below.

### 60.5 Job 60 remainder: place per mode, depth value, and 3-D matrix (2026-12-27, raw `code` where bytes quoted; short-form map otherwise)

- **Depth value `s_54` and `conn+0x6c`:** raw `code` `0x14506ae60 74 7F je` tests `(b[live+0x164] & 8) == 0` (no 3-D flag); `0x14506ae62..71` loads `b[live+0x198]`, `>> 3`, `& 7` → `s_54` stored on stack. `0x14506af44..67`: if `b[live+0x198] & 0x38 != 0` and `i[node+0x1c0] != 3` (`0x14506af39`) and flag +0x164 bit3 set and node flags `(i[node+0x1c4]>>1)&1`/`&1` allow (`0x14506af0c..11`), `cmp ecx,300h` at `0x14506af4f`; **`je` → `0x14506a1d0` (output type 0x300)**, else **`0x14506a720`** (other output types). Both write `conn+0x6c = max(conn+0x6c, s_54)`: `0x14506a9f2` in `0x14506a720` and raw `0x14506a5e0..5e8 7E 03 / 89 47 10` in `0x14506a1d0` (old `conn+0x6c` is the comparison value). **Old statement "0x300 → 0x14506a720, else 0x14506a1d0" is WRONG** (reversed); old "only writer 0x14506a9f2" is incomplete. `0x14506aaf0` fills `conn+0x58/5c/60/64/68/70/74` from the stack struct (`+0x160/+0x154/+0x158/+0x15c/+0x180 ×0.01`, `live+0x164 & 7`, mask) and does not read `s_54`. Inside `0x144fd9670` (`0x144fd97a4`) `i[conn+0x6c] != 0` routes to `0x144fd8a50` (3-D builder), else the protected 2-D wrapper `0x15601e340` (`0x144fd983b`) or copy previous matrix (`0x1451e6510` at `0x144fd97f2`). **Semantics of `s_54` / `conn+0x6c` (raw `code`, job 60 remainder):** inside `0x144fd77f0` `arg4` (old `conn+0x6c`) is only a boolean zero/nonzero: `0x144fd7e26 39 B4 24 B8 01 00 00 cmp [rsp+1B8h],esi(0)` / `0x144fd7e2d je 0x144fd8088` — zero writes the entry orientation directly, nonzero composes with the previously copied entry floats at `[rbx+rax*8+0..14h]` (`0x144fd7e3a..8086`); no comparison to 1/2/3 exists there. `s_54` (arg5) has only two tests: `s_54 == 0` at `0x144fd78d0..d2` (never by these callers) uses constant basis `0x146ba9e80/90/a0`; `0x144fd7920 83 F9 02 cmp ecx,2` / `0x144fd7923 0F 85 32 02 00 00 jne 0x144fd7b5b` — **`s_54 == 2` = place plus the emitter object's turn matrix** (loads emitter pointer `0x144fd78d8`, `0x144fd7929 movss xmm11,[rbp+0Ch]`, `0x144fd792f movss xmm13,[rbp+14h]` with listener axes `arg6+0x3c..0x5c`), **`s_54` = 1 and 3..7 are code-identical = place only, no turn** (fixed basis constants `0x146ba9e80..9c`). Distance curves are not selected by `s_54`: the two curve evaluators come from node bytes `+0x276/+0x277 != 0xFF` indexing `[node+(idx+2)*24]` with `+0x288` bit1 (`0x14506ae87..aedc`), gated only non-null (`0x144fd7c4d..c55`), evaluated at distance `sqrt(dx²+dy²+dz²)*arg9` (`0x144fd7cb6..cba`) via `0x144fd2a80` (`0x144fd7ce5/d29`). Downstream `conn+0x6c` is read only as boolean nonzero (`0x144fd9250`, `0x144fd97a4`, `0x144fd9ab0`); so `max()` values >=1 all route to the same 3-D path, and only `s_54 == 2` adds emitter turn.
- **`live+0x199` bit0 writer (answering 60.4):** raw `code` `0x145036167 0F B7 86 C0 00 00 00 movzx eax,word [rsi+0C0h]`; `0x145036178 66 41 89 46 18 mov word [r14+18h],ax` copies both bytes bank `+0xC0/+0xC1` to live `+0x198/+0x199` (r14=live+0x180), so live `+0x199` bit0 = bank `+0xC1` bit0; raw `0x14503a1b3..1dd` (place parser `0x14503a0c0`) sets bank `+0xC1` bits 0..1 from the second place byte `t2` bits 5,7 (`new = (old & 0xFC) | ((t2>>5)&1) | (((t2>>6)&2))` = bits0..1 t2 bits 5,7; `0x14503a1dd 88 8B C1 00 00 00`). So bit0 of `live+0x199` is `t2` bit5, written by the copy `0x145036178` (prop `0x2D>0` only touches bit6 of `+0x198` at `0x145036264`).
- **Per-mode place (short map of `0x145040fc0`, corrections to 60.2; raw bytes only for quoted sites):**
  - **Mode 2** (`live+0x198 & 7 == 2`, `0x14504104c` → `0x14504158b`): entries are rebuilt from **listener objects** (`0x144fdaf40(q[v94])` at `0x1450415f6`; entry `+0/+0x10/+0x20 = listener+0x60/+0x70/+0x80`, `+0x6c = index`, `+0x70 = listener`; protected `0x15628fae0`/`0x1562ad440`). In the per-listener loop (`0x145041404..98e`) mode 2 (`0x14504143b`): if `b[live+0x199] & 1` (live+0x199 bit0 = `t2` bit5, above) and `q[live+0x140]`/`q[q[live+0x140]]` present, it takes the **own path/points** at `q[q[live+0x140]]+0x88` stride 0x30 (`0x145041487..4c5`, `0x14507d0b0`); otherwise (`0x1450417ab`) it copies **listener place** `listener+0x60/+0x68/+0x6c/+0x74` into entry; both call protected `0x15601c5d0` (`0x14504187f`). With no automation `q[live+0x1d0]` mode 2 goes to `0x1450419c1` (`0x14504136a..7e`).
  - **Mode 0 and 1, exact place (raw `code`/short; job 60 remainder):** both fill entries from the **object record list** via `0x14503f4a0(q[live+8])` and `0x14509e030(r1, live+0x1a8, q[live+0x1e0])` (`0x14504105a/075`): records `q[r1+0x20]`, stride 0x88, count `i[r1+0x28]`, filter byte `b[v5+q[r1+0x30]]`, scale `f[+0x54]`, returns min `f[+0x30]` (`0x14509e0b0..`). **Mode 0** (`0x14504104c..054` → non-sign-bit → `0x14504105a..075`; `0x14504136e jne 0x1450419c1`) **never runs the per-listener loop**: tail `0x1450419c1` (`mov rcx,r15` where `r15=live+0x180`) calls `0x144fdb100` (ref-counted registry handle lookup by `i[live+0x184]` → node, cached at `[live+0x1a0]`, raw `0x144fdb106..120/201`), then calls vtable slot `+0x98` of `q[live+0]` (`0x1450419ce..e2`: `this=live`, `arg2=node`, `xmm2=xmm14`=min distance, or 1e10 initial `0x145041019`). **Mode 1** uses the same object records, but only with automation `q[live+0x1d0] != 0` (`0x14504136a` eq 1 → `0x145041374`, raw `0x14504137e je 0x1450419c1`) it runs the per-listener loop `0x1450413d6..9bb`: listener handle `[entry+0x70]` → `0x144fdaf40` (`0x145041404`), non-mode-2 branch `0x14504143b jne 0x14504188f` composes entry axes/position with the **live transform** `f[live+0x148/+0x14C/+0x150]` (raw `0x1450418b9/c2/d1`, writes entry `+0x18/+0x20/+0x28` at `0x145041972..981`) and calls protected `0x15601c5d0(listener, q[q[live+8]+8], entry)` (`0x14504198e`), min distance into xmm14 (`0x145041993`). **Mode 1 with no automation is identical to mode 0** (same `0x1450419c1` tail). **Mode 0 = object list, single final virtual call; mode 1 = object list + per-listener live transform (with automation), else same as mode 0; mode 2 = listener entries / own path** (old analogy confirmed for 2 and object/live-transform for 0/1; "beside object" wording is the live-transform path).
  - Sign-bit path `0x145041083` (when `i8(b[live+0x198]) < 0`): raw starts `0x145041083 41 F6 86 10 02 00 00 08 test byte [r14+210h],8` / `0x145041096 jne 0x145041197`, `0x14504109f lea rbx,[r14+1C0h]`; it does **not** call `0x14509e030`; it builds/updates a separate **56-byte entry array at `live+0x1c0`** from `q[live+8]`, filtered by `w[q[q[live+8]+8]+0x38]` vs masks `0x146baaa20`/`0x1472e115c`, via protected helpers `0x15629cfe0`, `0x156299e30`, `0x15601c5d0`, then rejoins common dispatch at `0x145041354/35b`; exact meaning of bit7 and protected bodies UNKNOWN. `0x1450413a9` reads automation bit `w[q[live+0x1d0]+0x22] >> 15` and calls `0x14507d6a0`; slot `+0x98` target body UNKNOWN.

- **(c) weight function `0x145011520` (raw `code`):** fills row buffer with 1.0 (`0x1450115a6`), then per input channel row, per component k, per speaker j: **linear** (flag byte == 0, `0x145011650..666`): `W[v][j] *= 0.5*(1 + s*t)` where `s` = speaker vector component (`[0x146323cb0]=1`, `[0x146323af0]=0.5`); **nonlinear** (flag != 0, `0x1450115e0..636`): `t >= 0`: `s >= 0 ? (2s-1)(t-0.5)+0.5 : 0`; `t < 0`: `s <= 0 ? (2s+1)(t+0.5)+0.5 : 0`, times row value. This confirms the old surround weight formula in 60.3.
- **(c) steering `0x145010c50` for >stereo masks (short map + raw `0x145011520`/`0x145014b50`):** entry tests `(outCfg >> 12) & 0xff9c0`: zero → simple branch `0x145010cf8..0x145010d78` (masks bits 0..5,9,10; flags `flags[0]=(mask&4)!=0` at `0x145010cf8`, `flags[1]=((mask&0x210)==0x210)` at `0x145010cff`; speaker vectors table `0x146ba9fe0` 12 bytes per set bit of `(mask & 0xffff7)`, LFE bit 3 excluded; when center + `(outCfg & 0x210000)` set appends virtual speaker `(0,-1,0)` at `0x145010d8e..97`, and if `(mask&0x210)==0x210` also two `(0,0,0)` vectors, `0x145010da0..af`; calls `0x145011520` at `0x145010e46`; copies back columns `t4` at `0x145010ff2` or center-zero path `0x145010e6b..e76` using non-LFE channel count `t4` at `0x145010dd0`). Stereo mask 3 gives the linear weights existing in 60.3. Non-simple **full surround branch `0x145010db7`**: flags `{1,1,1}` (nonlinear 3-component, `0x145010dbc..dcc`), speaker vectors `0x146baa0c0` with **27 speakers**, `0x146baa0c0` table; `0x145011520` builds `count × 27` weights; then three accumulator passes through **`0x145014b50`** (raw: records `{inIdx, outIdx, weight}` 12 B, `dst[(row*arg2+inIdx+arg4)*4]` accumulated into dst arg9 at `outIdx+arg7` with `mulss`/`addss` `0x145014bd4..be5`): pass 1 (limit 9, table chosen by `popcount(mask_noLFE & 0x63f)`: 4→`0x1453b04a0`, 5→`0x1453b0570`, 6→`0x1453b0640`, 7→`0x1453b06e0`, else 0), pass 2 (0x14501124f: limit 27, base 18 → terms 18..26 into temp buffer count×align8(C)*32 B zeroed, then added into vol cols 0..C-1), pass 3 (0x1450114f8: terms 9..17, base 9 limit 18, high-bit table from `outCfg & 0x3f800000` at 0x14501143b..4c5: `0x05000000→0x1453b0770`, `0x02d000000→0x1453b0810`, `0x02d800000→0x1453b08e0`, `0x02f000000→0x1453b0990`, `0x02f800000→0x1453b0a60`, else `[rbp+8]` = popcount table or 0, raw `0x1450114c1`; written into **vol at column `C+outIdx`** because raw `0x1450114e3 mov [rsp+30h],r14d` passes arg7=C, stride align8(b[outCfg]) `0x1450114da..dd`; whether vol has columns >=C is UNKNOWN). Raw `0x145014b50` ABI: dst[row*align8(arg8)+outIdx+arg7] += src[row*arg2+inIdx+arg4]*w for records with inIdx+arg4 < limit (`0x145014bd4..be5`, `0x145014cf6`). Simple center path also calls `0x145014b50` at `0x145010fe8` (base t4=non-LFE count, limit 9 if t4==7 else 6, table `0x1453b0458`, dst vol). Tables raw: 4ch `0→0;1→1;2→0,1(.5);3→2;4→3;5→0,2(.5);6→1,3(.5);7→2,3(.5);8→0,1,2,3(.25)`; 5ch `0..4 identity;5→0,3(.5);6→1,4(.5);7→3,4(.5);8→0..4(.2)`; 6ch `0→0;1→1;2→0,1(.5);3→2;4→3;5→4;6→5;7→2,3(.5);8→4,5(.5)`; 7ch `0..6→0..6;7→3,4(.5);8→5,6(.5)`; high-bit tables span columns 0..5, not only 0/1: `0x770` rows `0→0,1(.5);1→0;2→0,1(.5);3→1;4→0;5→0,1(.5);6→1;7→0;8→1`; `0x810`: `0→0,1,2,3(.25);1→0;2→0,1(.5);3→1;4→2;5→2,3(.5);6→3;7→0,2(.5);8→1,3(.5)`; `0x8e0`: `0→0;1→1;2→1,2(.5);3→2;4→3;5→3,4(.5);6→4;7→1,3(.5);8→2,4(.5)`; `0x990`: `0→0..4(.2);1→0;2→1;3→2;4→3;5→3,4(.5);6→4;7→0,3(.5);8→2,4(.5)`; `0xa60`: `0→0;1→1;2→2;3→3;4→4;5→4,5(.5);6→5;7→1,4(.5);8→3,5(.5)`.
- **(c) ambisonic output `0x14501a640` (raw verified):** initializes 26 fixed 16-byte direction vectors (axes/diagonals/cube corners, constants `0x14501a661..a965`), stack word `0x101` flags all 3 nonlinear (`0x14501a9c2`), order byte `i8[b[outCfg] + 0x1453b03a0]` (channel-count table raw `ff 00 00 00 00 01 01 02 02 01 ff 02 …`); for each of 26 directions calls **`0x1450116d0`** (`0x14501a98f`) with `order+1`, stride 26 → `26×26` basis matrix `B[j][k] = basis_j(dir_k)`; per input channel 27 weights initialized (`0x14501aa00..aa43`, slot 26 = 1.0, slots 24/25 = 0.0078125018?), multiplied by the same linear/nonlinear weight function over 26 directions (short-only), then slot 26 multiplied by **`0x1453b0d50 = 0.0384615399` (1/26)** (`0x14501ab31..ab60`) and added to all 26 entries (`0x14501ab64..ad17`); finally **`0x145014d20(B, 26, b[outCfg], vol_row)`** at `0x14501ad3a` (dot products raw `0x145014dc0..e9c`) computes `out[r] = Σ_{j=0..25} B[r][j] * w[j]` per output channel row. Basis `0x1450116d0`: fills 1, -x, y, z (`0x14501170b..`); order 2/3 constants `0.866025388`, `1.73205078`, `0.612372458`, `0.790569425`, `1.93649173`; general recurrence `0x145011a14..ef6` with normalization table `0x1453b0320`; pole case `y²>=0.99` zeros + powers of y at `0x145011f23`.
- **(c) 3-D matrix builder `0x145016410` (short map only; 8.7 KB, not fully expanded):** output config normalization `0x1450164bd` (`0x100` standard → mask-without-LFE×0x1000 | popcount | 0x100 → `s_108`); ≤1 output channel `0x1450164f5..598`: if inCfg type 0x200 or 1 channel → `vol[0]=1.0` (`0x14501659f`), else mono downmix `vol[ch*stride] = rsqrt(sum(q[inCfg]))` (`0x14501654f..585`); >1 channels: identity when inCfg type 0 (`0x145018690`); inCfg type 0x200 ambisonic branch `0x14501660e`: order `i8[b[v13]+0x1453b03a0]`, `s_134=(order+2)^2`, `t6=[0x146ba9f28+4*order]` (`32,64`), `0x14501d750(arg4,t6,arg1,max(farg3,0))` `0x1450166ad`, `0x1450116d0` called `t6` times at `0x14501675c`, focus normalization `sqrt(max(farg3,0)*0.5*max(farg3,0)+0.5)/float(t6)` at `0x14501684b`/`0x1450168e0`, accumulations `0x145016970..9cb`. Standard inCfg branch `0x145016a11`: if out mask extra bits `0xff9c0`: per source row `0x145090bf0(s_120,z,y,x)` `0x145016abf`, sum coefficients, normalize by focus factor/v103 `0x145016bbe`, sqrt every coefficient `0x145016cb0`; else object type `0x3000` + speakerInfo `+0x30==1`: `f = 0.5+0.707106769-0.207106769*f²` `0x145016d62..`, `[max(1−f²,0), f²]` scaled and sqrt `0x145016dbf..ec0`; otherwise `0x14500f670(s_120,s_130,vec,focusFactor)` per `t6` entry `0x145016f51`, sqrt `0x145016f76`, layout table `0x146ba9f80`; second phase `0x145016fa7..0x145017210`: per input channel layout pointer table `0x146ba9eb0`, angular factor `π/2 / float(t6)` at `0x146323e10`, sum `(π/2/t6)·f·f` `0x14501714c/1a3`, identity scale 1 if focus <=0 (`0x14501d360` `0x14501734d`) else `0x14500ec40`/`0x14500ea10` spread/focus blend (`1−farg4 <=0.5` at `0x14501746f/476`), `0x14501d750` `0x1450174ee`; final phase `0x145017506`: removes center bit (`mask & 0xffffb`) when `farg2<1` and calls `0x145015770` `0x14501758f`; per input/output pair `0x14500f670` `0x14501770c/74a` or object `0x300` curve `0.5+0.707106769−0.207106769·f²` `0x1450176b1`; row scale `1/u8(v300)/float(v309)` `0x1450177ab..87e`, sqrt every entry `0x1450178b0`; ambisonic-output/standard branch `0x1450178f7..d30` (`0x1450116d0` `0x145017a52`, factor `sqrt(1/count)/s_134` `0x14501797a`); blend with center-removed matrix `0x145017d47..18570`; identity `0x1450185a3`→`0x145018690`. **UNKNOWN/not expanded:** exact mapping of `farg2/farg3/farg4` to angle/spread/focus, `0x145015b20`/`0x145012250`/`0x14501d360`/`0x14501d750` internals, protected `0x15619a040` ray count / `0x156198bc0` / `0x156195af0`. **Update 2026-12-27 (job 60 remainder, raw call mapping at `0x144fd8b47..ba8` + short of `0x14500f670`/`0x145016410`):** in `0x144fd8a50` the call passes `farg2 = f[entry+0]`, `farg3 = v3` (= `max(y²/(x²+y²+z²), f[entry+0x24])` from direction `entry+0x18/+0x1c/+0x20`, or polynomial elevation curve `0x1453ad410..3ec` in extra-bits branch, raw `f[entry+0x24]` in third), `farg4 = f[entry+0x28]` (spread), arg5/rdx = dst row, arg6=&inCfg, arg7=i[entry+0x2c], arg8=&outCfg, arg9/arg10 = listener/context; `0x14500f670(rcx=sector table 16B entries {a0,a1,a2,a3}, edx=count, r8=direction x,z, xmm3=weight, arg5 byte-index table, arg6 dst)` finds first entry with x*a0+z*a1>=0 and x*a2+z*a3>=0, p=x*a0+z*a1+eps, q=x*a2+z*a3+eps (eps `0x14632375c`=1.1920929e-7), `dst[b[i+idx]] += weight*p²/(p²+q²)`, `dst[b[i+1+idx]] += weight*q²/(p²+q²)` (raw `0x14500f6b8..760`). `0x145016410` standard stereo mask 3 (norm outCfg `0x3102`, C=2): if `farg3<=0` matrix all `[0,0,1,1]` per input channel (`0x145017322..342`) and ray count 1 (`0x14501d360` at `0x14501734d`); else rays from protected `0x15619a040` (`0x1450173e4`), `1−farg4 > 0.5` → `0x14500ea10` else `0x14500ec40` (raw `0x14501746d..476`), then `0x145012250` (`0x1450174ac`) and `0x14501d750` (`0x1450174ee`). Final phase `0x145017506`: stereo has no center bit; per input channel direction `[x,z]` calls `0x14500f670` twice for `farg2` and `1−farg2` with layout byte tables `0x146ba9f80` / `0x146ba9fb8` (raw `0x1450176d8..74a`; single call weight 1 if `r12==0`), special channel index 3 + speakerInfo `+0x30==1` adds `[1−f², f²]` with `f=0.5+0.707106769−0.207106769·x²` (`0x145017681..6ce`); row scale `1/u8(inCfg)/float(v309)` (`0x1450177ab..87e`) and sqrt every entry (`0x1450178b0`); caller blends with 2-D pan `vol = share*vol + (1−share)*pan` via `0x145015da0` when `f[entry+0x10]<1` (`0x144fd8de6..9036`).

**Left over (stereo output complete; not needed for two channels, as main said 20:08):** surround passes terms 9..17 / pass-C target room and high-mask table wiring, the closed per-speaker formula of 3-D builder `0x145016410` (`0x145015b20`/`0x145012250`/`0x14501d360`/`0x14501d750` internals), the ambisonic output path details, and protected `0x156…` calls remain UNKNOWN. **Job 60 is closed (`[x]`) with Wanted (a)(b)(c) standing for stereo output.** **[Job 265, 2026-12-31: Job 60's leftover items for >stereo are partly closed: 2ch→5.1/6.1/7.1 types 0/1/2 proven (see marks above), 117 placed sector split `0x14500f670` + formulas proven; still UNKNOWN: `0x1453b0458` full record list/columns for centre fold, exotic 3-D branches, protected `0x156198bc0`/`0x15619a040`/`0x15619cee0`; see Job 265.]**

## Anno 117: the volcano's eruption (job 68, 2026-12-27, installed exe and shipped files)

The eruption is **not** a sound asset on the volcano or the incident: it is a **Wwise State** set globally to the eruption's StateChoice, together with three global RTPCs; the audible sound is the **CameraShake sound** `evt_cam_dlc_voclano_earthquake_start` 150066, whose Wwise SwitchContainer on that state group picks the eruption recording.

### 68.1 (a) Where the shipped files name the sound

- **Volcano phase → audio state:** `assets.xml` `VolcanoPhase` **144837 "Phase 2 - Eruption"** carries **`<PhaseAudioState>149704</PhaseAudioState>`** (line 1555397; `PhaseSequence` Action Work / Info Attack / StartTime 8000; `StartCameraShakes`: 150132 "Volcano Eruption Ground Shake" Delay 1000, 152936 "Volcano Eruption Shockwave Shake" Delay 9000, lines 1555398..1555407). The other phases: 145352 Phase 0 Inactive → 149707, 144831 Phase 1 Prelude → 149703, 145212 Phase 3 Winter → 149705, 145213 Phase 4 Bloom → 149706 (`assets.xml` 1555187, 1555257, 1555606, 1555784).
- **State definitions (`audio_generated.xml`):** group **149708 `st_volcano_phase`** (WwiseID 2752118871), choices **149704 `st_volcano_phase_02_Eruption`** (WwiseID 1775903111), 149703 Prelude (58527393), 149705 Winter (3994807191), 149706 Bloom (2022473410), 149707 st_volcano_phase_none (4114372764), 152295 Transition (3225644483). `VolcanoEruptionBalancing` 144830 ConfigPerRegion Roman names `<PhaseAudioStateGroup>149708</PhaseAudioStateGroup>`, `<PhaseAudioStateDefault>149707</PhaseAudioStateDefault>`, `<PhaseProgressRTPC>149699</PhaseProgressRTPC>` (`gp_volcano_current_phase_progress`, WwiseID 443778201), `<VolcanoDistanceRTPC>149702</VolcanoDistanceRTPC>` (`gp_volcano_distance`, WwiseID 3688132559), `<AshLevelRTPC>149697</AshLevelRTPC>` (`gp_volcano_winter_ash_amount`, WwiseID 4224002231) (`assets.xml` 1556386..1556392; audio_generated.xml 652671..652697).
- **Which sounds follow the state (bank XML, new find):** the state group `st_volcano_phase` (WwiseID 2752118871) is used in **SwitchContainer State branches of many Wwise events** in four banks (`data/sound/generatedsoundbanks/windows/*.xml`):
  - **BNK_NONPREPARED `1412296107.xml`:** event **`evt_cam_dlc_voclano_earthquake_start`** (Id **150066** / WwiseID 1617975544, loop, stop event `evt_cam_dlc_voclano_earthquake_stop` 150069 / WwiseID 920312836) has one branch per state (lines 4408..4477): **state 1775903111 (Eruption) → MediaRef 570404686**, default/None 748895195 also 570404686; Prelude 58527393, Transition 3225644483, `st_volcano_phase_none` 4114372764, Winter 3994807191, Bloom 2022473410 → MediaRef 388890267; each branch also references motion plugin 998005937 (`motion_volcano_tremor_2D`). Both media are `NATDVolc_eartquake_rumble_low_001.wav` (WEM 570404686 / 388890267). This is the **CameraShake rumble** (68.1 "How the event is named", 68.2).
  - **BNK_PREPARED `3951764496.xml` (68 hits of group 2752118871):** `evt_environment` **3283510066** (`ENV_WORLD_MAP`): Eruption branch adds `NATDVolc_VolcanoEruptionFalloutAmbx.wav` + 29 thunder/rumble/lightning media (Winter: gale gust howls); `evt_env_loc_forest_start` 684756396 and `evt_env_loc_meadow_start` 2025558652 (Eruption/Winter: wind + agitated ocean rumble; normal: insects/birds); `evt_env_loc_production_start` 990947938, `evt_env_loc_residence_rom_cel_t1_t2_start` 3578810218, `evt_env_loc_residence_rom_cel_t3_t4_start` 3467249226 (Eruption: screaming/panic crowd walla; Prelude/Winter: concerned whisper; normal: normal crowd); `evt_env_moo_forest_start` 1293605587 (animal panic, 40 media); `evt_env_moo_meadow_start` 3380271635; `evt_env_moo_res_volcao_sequence` 2350791602 (Eruption: dog panic/whimper 106 media; Winter: coughs); `evt_env_mood_close_start` 2500839398; `evt_sfx_inc_tile_debris_lp_start` 3261507708 / `_cl_start` 436899868 (Eruption: 55 rock-debris tumbling media).
  - **BNK_MUS_MAIN `2558193660.xml` (242 hits):** `wwe_music` **2843276012** has `st_volcano_phase` branches over the volcano music tracks `MUS_volcano_phase_02_basic.wav`, `MUS_volcano_phase_01_*`, `_03_*`, `_04_*` (adaptive music).
  - **BNK_VO_MURMUR `4028561937.xml` (126 hits):** 18 `evt_murmur_npc_<name>_start` and `evt_murmur_residences_heartlands_<name>_start` events (e.g. `evt_murmur_npc_athr_start` 2987446170) switch in Eruption to fire murmur files (`VO_MurmurFire_01/03/04/09...`) or Sybil lines, in Winter to coughs.
  - Other direct (not state-switched) sources on the eruption phase: **lava spout** 147880 (below), ocean boiling 152745, flowing-lava 150495, wildfire 149834/149832, rockfall projectile 151772/149828, Tremor incident sounds 149422/149424/149918, Volcano Camera Sequence 2 (145558) `AdditionalAudio` **152909 `evt_cam_dlc_volcano_earthquake_special`** (WwiseID 2823124935).
- **How the event is named in the game:** `templates.xml` line 24184, template `CameraShakeConfig` (group CameraSequences) default **`<ShakeAudio>150066</ShakeAudio>`**; `audio_generated.xml` asset 150066 `evt_cam_dlc_voclano_earthquake_start` (Audio, IsLooping 1, StopEvent 150069, WwiseID 1617975544; no MaxAttenuation tag = 2-D/global). The same audio is named in the quest sequences 145610 "Tremor triggers", 145705 "Tremor interrupts", 145723 "Big tremor" (`ActionPlaySound/Sound 150066`) and the stop sound 150069 in 150078 / 150071 / 150074 (`assets.xml` 1503253, 1512756, 1513528, 1504105, 1514496, 1514553).
- **Warning before, lava/ash after:** Prelude 144831 sets `PhaseAudioState` 149703 = `st_volcano_phase_01_Prelude` (WwiseID 58527393) and has no `StartCameraShakes`; there is **no separate warning sound asset** in the phase chain (only the Prelude branches of the state-switched events above; UI notification banner events `evt_ux_2d_notification_banner_volcano_phase_p1_prelude_start` WwiseID 636808366 / p2_eruption_start 2992155656 exist in audio_generated.xml but belong to UI banners, not traced to the phase). **Transition:** 144837's `EnvironmentSettings/PhaseFadeInAmbient/FadeAudioState` = **152295** `st_volcano_phase_01_Transition` (WwiseID 3225644483; `assets.xml` line 1555309; reader `0x142bcb2f0` stores at `+0x18`, second reader for Season `0x1427f9320`; runtime caller not traced); its `Ambients` name `amb_roman_dlc01_eruption_pre_01` (blend 10000), `amb_roman_dlc01_eruption_01` (blend start 5000, duration 5000), `amb_roman_dlc01_volcanicwinter_01` (start 465000, fade out 1). **Eruption explosion 147816 `evt_env_spt_volcano_explosion`** (WwiseID 845563409) has media in BNK_PREPARED `3951764496.xml` line 140650 (`NATDVolc_VolcanoEruptionReflectionAmbx.wav`, `FIRETrch_BurnFlareWhoosh_003.wav`, `NATDVolc_explosion_close_001.wav`, `ROCKImpt_RubbleDustDebrisThrowPourImpact_001.wav`, `NATDVolc_VolcanoEruptionDirectStereo_v2.wav`; plugin 996194579; AuxBus `FX_REV_EXT_PARK`), and in BNK_NONPREPARED only the motion plugin ref; **no assets.xml element names it** (confirmed: 0 hits) and the `PhaseAudioState` chain does not call it: it is not played by the phase state. **Lava:** caldera splash VisualEffectConfig 149397 `volcano_caldera_splashes` (ActivePhases 144837 StartTime 30000, 3 CFG `_01.._03`, AverageEffectDuration 6000, FadeTime 4000) has `ActiveSound` 147880 `evt_env_spt_lava_spout` (WwiseID 2277152325, MaxAttenuation 20, one-shot 5624–8320 ms; bank media `NATDVolc_lava_spouts_001..006.wav`) — a separate 3-D effect emitter; our show draws `_05.._07` which name no sound. **Flowing lava:** `SessionSoundConfig` 9899004 `LavaSound` **150495 `evt_env_spt_lava_start`** (WwiseID 3430110330, loop, MaxAttenuation 35; stop 150496 `evt_env_spt_lava_stop`, WwiseID 2293209234, 1000 ms); **ocean boiling** effects 149363/150444/149370 → `ActiveSound` **152745 `env_spot_volcano_ocean_boiling_start`** (WwiseID 141132955, loop, MaxAttenuation 10; stop 152746, WwiseID 2446780793; media `GEOGeyser_bubbles_boiling_001.wav`); **wildfire** `GeneralIncidentConfiguration` 2001023 `WildfireAudio` **149834 `evt_env_spt_volcano_wildfire_start`** (WwiseID 4040408185, loop, MaxAttenuation 20, stop 149835, 500 ms; cluster 149832/149833, WwiseID 3132989923/817953761, MaxAttenuation 20). **Ash:** only RTPC `gp_volcano_winter_ash_amount` 149697 (set from volcano manager ash field `+0x224`), no separate ash sound asset in the chain; Winter 145212 switches to `PhaseAudioState` 149705 `st_volcano_phase_03_Winter` (WwiseID 3994807191; murmur events switch to coughs, wind/gale branches). **Tremors:** 144837 has `TriggerIncident` Offset 45000 `Tremors`; the Tremor `IncidentInfection` 144996 uses `IncidentSoundEmitter BLDIncidentTremor` (type 64), sounds 149422 `evt_sfx_inc_earthquake_crowd_panic_start` (WwiseID 695305436, MaxAtt 20), 149424 `evt_sfx_inc_earthquake_lp_start` (WwiseID 2389710823, MaxAtt 170), 149918 `..._cl_start` (WwiseID 3130262565, MaxAtt 170), `gp_incident_earthquake_intensity` 149426. **Not found:** AudioSpot 40034 `Spot_Volcano` names Sound 38122, which is absent from audio_generated.xml (dangling).

### 68.2 (b) The exe: tag readers, state applier, sound start, moments

All addresses from today's `Anno117.exe` (`code`; nothing at/above `0x1478ed000` inspected).
- **`PhaseAudioState` reader:** VolcanoPhase asset reader **`0x142bcf1b0`** at `0x142bd0d36` loads tag string `0x1456a50f8` (`"PhaseAudioState"`, len 0x0F), `0x142bd0d4b 4D 8D 85 24 02 00 00 lea r8,[r13+224h]`, calls `0x140402180` at `0x142bd0d5d`: stores the phase's asset GUID at **phase data `+0x224`** (144837 → 149704).
- **Balancing fields reader:** `0x142bc8310` reads `PhaseAudioStateGroup` (`0x1456a5900`) → `+0x68` at `0x142bc91b7`, `PhaseAudioStateDefault` (+0x6c, tag 0x1456a58b8), `PhaseProgressRTPC` (+0x70, 0x1456a58d0), `VolcanoDistanceRTPC` (+0x74, 0x1456a5968), `AshLevelRTPC` (+0x78, 0x1456a5980). `0x142d2df30` (at `0x142d2df45`) resolves 144830 via `[0x14746f648].vt3(…,144830)` and returns the Roman ConfigPerRegion record (stride 0xB0).
- **Per-update state + RTPC selection — `0x142d2fd70` (called from `0x142d0d510` at `0x142d0d7e5`, slot 4 of table `0x1456d1fc0`):** picks state: if `i[mgr+0xb8]` (OverwriteAudioState) not 0 use it; else default `i[rec+0x6c]` (149707), then looks up current phase asset `i[mgr+0xc0]` (set by `CVolcanoEruptionManager::StartPhase 0x142d304a0`), `0x142a2ce90` → if `i[phase+0x224]` (PhaseAudioState) != 0 use it (`0x142d2fe13`); progress `float(q[mgr+0xf0])/float(q[mgr+0xe0])`; distance `sqrt((f[obj+0x9c]-arg2.x)^2 + (f[obj+0xa4]-arg2.y)^2)` from volcano object (via handle `mgr+0x1c8` → `mgr+0x1d0`) to the listener point `arg2` (= caller context `arg1+0x48`); ash `f[mgr+0x224]`. Calls `0x142d35ab0` at `0x142d2ff18`.
- **Applier `0x142d35ab0`:** if group `i[rec+0x68] != 0` and cached `i[mgr+0xa8] != stateGuid`: calls **`0x142ff8200`** at `0x142d35b1b` → `0x14e1fd190` (resolves both GUIDs via registry vt3 → `+0x10` WwiseIDs) → tail-jumps to SetState target `0x15221af80`; caches `mgr+0xa8`. Then three global RTPCs via `0x142ff7280` at `0x142d35b57/8e/cd` → `0x14e1f1380` → `0x1445a5090` (`rdse::CSoundEngine::ChangeRTPCGlobal`) for progress 149699, distance 149702, ash 149697 (cached `mgr+0xac/+0xb0/+0xb4`, dead-band 1e-6). **Moment:** on each update of the volcano eruption manager (`0x142d0d510`, returns 400; the inactive path `0x14d608f40` calls the same applier with default 149707, 0, 0, 0 at `0x14d609146`), i.e. on the first update after `StartPhase` sets phase 144837 the state switches to 149704, not at sequence/animation time.
- **`ShakeAudio` reader:** CameraShakeConfig template reader **`0x142a86aa0`** at `0x142a86d2f` loads tag `0x14568f0d0` (`"ShakeAudio"`, len 0x0A), `0x142a86d3e 4C 8D 46 3C lea r8,[rsi+3Ch]`, calls `0x140402180` at `0x142a86d50`: stores **150066** at config `+0x3c`.
- **Who starts/stops the sound, and when:** camera manager update `0x143155e90` calls camera shake update **`0x1435370a0`** at `0x14315615b` every frame (shake object `[camera+0x6e0]`, active flag `+0x68`). In it at `0x1435374eb..0x1435375d9`: `r8 = 0x142a1ba50(config asset)`; if active `b[shake+0x68]`, `i[r8+0x3c]` (ShakeAudio) != 0 and != cached `i[shake+0x64]`: if an old id != 0, stops it via `0x1438e2680` → `0x15070e2d0("CameraShake", oldId)` at `0x14353754e`; then **starts** the new event via `0x142ff7450` → `0x14e1f4230` → `0x1521ffec0` (`rdse::CSoundEngine::PlaySoundEffect`) at `0x14353759e` (with audio asset 150066) and caches `i[shake+0x64] = 150066`. When shakes are cleared, **`0x143159030`** at `0x143159040..0x143159067` stops cached sound via `0x15070e2d0("CameraShake", t1)` and zeroes `+0x64`. **Moment:** the eruption phase's `StartCameraShakes` (150132 Ground Shake, Delay 1000; 152936 Shockwave Shake, Delay 9000) starts a shake 1 s and 9 s after the phase begins; the shake update plays `evt_cam_dlc_voclano_earthquake_start` (150066, loop) on the first frame the shake is active, and stops it when the shake is cleared; both shakes inherit ShakeAudio 150066 from the CameraShakeConfig template.

### 68.3 (c) Where it is heard from

**Two layers: global 2-D state layers plus local 3-D ActiveSounds; the eruption rumble is 2-D, distance-parameterized — not an emitter on the mountain.** Volcano asset 144835 has empty `<SoundEmitter />`. The phase audio state is a global Wwise State (`SetState` on engine `[0x1474702d8]`, no object/emitter argument) plus global RTPCs (`ChangeRTPCGlobal`); it switches the Wwise branches of 2-D events/layers: camera-shake rumble 150066 (`PlaySoundEffect` with no position, no `MaxAttenuation`; its eruption media 570404686), `evt_environment` 3283510066 (world-map 2-D environment, fallout/thunder media), `wwe_music` and murmur events. The only place term for these is RTPC **`gp_volcano_distance` (149702)**: horizontal distance from the listener/camera point passed to `0x142d0d510` (`arg1+0x48`) to the volcano object at `(obj+0x9c, obj+0xa4)` (`0x142d2feae..0x142d2fef4`), recomputed each manager update; Wwise content decides loudness/filter from that value, so the state layer is heard everywhere, scaled by distance to the mountain rather than positioned at it (plus `gp_volcano_current_phase_progress` 149699 and `gp_volcano_winter_ash_amount` 149697). **Separate local 3-D sources** have positions and `MaxAttenuation`: caldera lava spout 147880 (MaxAtt 20, from 30 s, at the caldera splash CFG), ocean boiling 152745 (MaxAtt 10), flowing lava 150495 (MaxAtt 35), wildfire 149834/149832 (MaxAtt 20), rockfall trail/impact 151772/149828 (MaxAtt 375), tremor incident 149424/149918 (MaxAtt 170 at the building/incident) — emitted at their objects, not everywhere. (Protected `0x156…` SetState/PlayEvent bodies and Wwise .bnk RTPC curves were not inspected: UNKNOWN there.)
- **Old leads marked:** `sound.md` 2721 ("the rumble of the mountain itself (`PhaseAudioState` 149704)") — **confirmed 2026-12-27**: the rumble proper is the CameraShake sound event 150066 state-switched by 149704 (and the state switches the ambience/music/murmur/debris layers listed in 68.1); no sound asset sits on the mountain. `sound.md` 3027–3030 — **confirmed** with the sound now identified (event 150066/570404686 plus the other state-switched bank events); `147816` confirmed named by no asset (has media in BNK_PREPARED but is not called by the phase state). `PhaseAudioState` reader `0x142bcf1b0` and fields `+0x68/+0x6c/+0x70/+0x74/+0x78` confirmed by `code` at `0x142bd0d36..5d` and `0x142bc91a7..e1`.

## The sounds of the shows (both games, 2026-12-27)

### What was read again for them

- **Eruption (Anno 117), confirmed 2026-12-27 in today's `Anno117.exe` with `code`** ("Anno 117: the volcano's eruption"): `PhaseAudioState` at `0x142bd0d36`, kept at
  `+224h` (`0x142bd0d4b`); `PhaseAudioStateGroup` at `+68h` (`0x142bc91a7`, `0x142bc91b7`), its default at `+6Ch`; which state it is
  (`0x142d2fdcf` to `0x142d2fe17`); the state is told at `0x142d35b1b` behind the guards `0x142d35b0e` and `0x142d35b16`, called from
  `0x142d0d7e5`; `ShakeAudio` at `0x142a86d2f`, kept at `+3Ch` (`0x142a86d3e`); the shake plays it in `0x1435370a0` (`0x143537508` its
  active flag, `0x143537512` the sound, `0x143537521` compared with the one that plays, `0x14353754e` stops that one) and it is cleared at
  `0x143159042` to `0x143159067`. Not read again: the call that starts it (named as `0x14353759e` above).
- **The same in the shipped files, confirmed 2026-12-27:** phase 144837 (`TriggerRockFall` 1, state 149704, shakes 150132 after 1 s for 8 s and
  152936 after 9 s for 4 s), group 149708, `ShakeAudio` 150066 in `templates.xml` line 24184. In the bank's XML the state of the
  eruption gives the recording 570404686, every other state but the usual one 388890267.
- **WRONG as a source of the eruption: 147816.** No asset names it.
- `rust/sound/src/eruption_117.rs` reads that at run time. NOT TOLD to the banks, as the viewer has none of it: how far the phase is, how far
  the volcano, how much ash. Anno 1800 has no volcano that erupts, so it has no such sound (`What::Erupts` is empty there).

### All shows measured without a window (2026-12-27, 23:00)

`--check <file> --sounds` tells for each show and each sound now also how loud it is alone at its place (`SILENT`: under -50 dB), and whether it
came late. 32 shows on four buildings, 128 runs: `residence_tier05_01` and `heavy_06` (Anno 1800), `residence_tier01_01` and `theatre_01`
(Anno 117). None is silent as a whole, none came late, the loudest moment of each is between -15 and -3 dB. Found and mended, all in Anno 117:

- **The knocks of light pieces** (180585) were silent in 19 of the 32 runs of the theatre: that sound ends between 30 and 60 m from the ear
  (test `how_far_a_show_is_heard`, which tells for every sound of a show how loud it is from 15 to 300 m). Now 50105, -10 dB at 15 and -17 at 300 m.
- **The explosion banged again** nine seconds later, when the show was over: 147816 is a whole eruption. Now its first bang alone.
- **"Only this recording" took nothing away** where all recordings lie in one layer (`Event::only`): so the storm had the gong of its
  event all the time. `Item::only` goes through layers and rows now.

Left as it is: a shot from far away. The onager that fires at the theatre is so far off that the game's own curve makes its launch silent; under fire in
bullet time nothing is heard for 14.9 s until it hits, and "Shelled from far away" has 11.4 s between two hits. The stones of the
volcano are silent where they start and heard as they come near. A stone of the onager has no launch sound of its own (its sound stands in the
track of the onager). Where two mixers add up, some samples are cut off: at most 4,802 (0.1 s in all) in the earthquake of the house of Anno 117.
NOT CHECKED: nobody has listened to it; other buildings; the window itself.

**A very large building, asked by `checks`:** Explodes falls from 2 dB at 130 m to silence at 200 m. Measured 2026-12-27 on the Hippodrome,
one show, "Blast after blast": heard from 0.5 s to 9.3 s, the loudest moment -5 dB, the explosion alone -6 dB, nothing cut off. The other shows
were not measured on it.

### What only shakes the gamepad

Eight sources of the building, rockfall and volcano events of Anno 117 were told as lost files (`998005937`, `981050801`, `996194579`,
`934879246`, `856192516`, `54430838`, `153005441`, `410534106`). None is lost: the XML files beside the banks call each "Motion Source"
(`LibId` 26804226 = `0x01990002`): it moves the gamepad and sounds nowhere. `493644620` is a "Wwise Silence" whose length its bank does not say.
Neither is looked for as a file any more (`Source::is_no_sound`), and the problem list says what each is.

### OPEN: what an event sets before it plays (Anno 117)

The building sounds (`evt_ux_3d_construction_*`) set a switch of their object before they play: the bank's XML has under `ActionSetSwitch`
the group `sw_building_size` (238758942): `small` (1846755610), `medium` (2849147824) or `large` (4284352190), and for water, marsh and mountain **[Job 195, confirmed 2026-12-29 and added: 4th choice small_wood 6 (54172, 981812310); sw_building_size counts small_wood 6, small 69, medium 14, large 12 in evt_ux_3d_construction_*; sw_material_type_environment_only 28 (env_eo_sea 6, sea_close 12, marsh 6, mountain 4); sw_street_type 22 and sw_ux_btn 3 also 0x1901; ActionSetState 0x1204 82 XML entries (st_construction_mode construction_inactive 32 etc); event variant chosen by object SoundEmitter/ConstructionSounds/BLD_Build list, not footprint; plain code also sets material/blueprint switches (0x143257830, 0x143515ce0, 0x142ff7870); no distance-class switch/state NOT FOUND; see animation-and-feedback.md "Job 195".]**
also `sw_material_type_environment_only`. We do not carry such an action out (type `0x1901`; `tree.rs::action` follows only what plays), so the
container takes its usual entry, `medium`: what one hears when a small or a large building is placed or torn down are the recordings of a **[Job 217B, confirmed 2026-12-30: the 31 self-destroy events also default `sw_building_size=medium` / `sw_material_type_environment_only=env_eo_meadow` / `sw_ui_building_blueprint=building`; 26 ActionSetSwitch entries among 21 of those events set the event's own size/material/street value, 0 ActionSetState; fortification events have no XML default on size; viewer drops 0x1901 actions (`tree.rs:315-318`), so mapping removal alone would play medium defaults; see "Job 217" 217B]**
medium one. INFERRED from the files only: in which order the game
carries the actions of an event out, and for how long the switch counts, was not read in the exe. Nothing is built on it before that. **[Job 195, 2026-12-29: bank Event action vector stores 0x1901 before its Play actions (event 205115182: 0x1901 sw_building_size=large, Play, 0x1204 st_construction_mode=construction_inactive, Play; event 736412712: 0x1901 small_wood, Play...), but Wwise dispatcher PlaySoundEffect 0x1521ffec0/SetSwitch 0x15221c0f0 is protected >=0x1478ed000, so execution order and switch lifetime remain UNKNOWN; see animation-and-feedback.md "Job 195".]**

### The ear, and how far a sound carries (F10, 2026-12-28)

**The ear was already where each game has it** (`rust/sound/src/ear.rs`, each game by its own numbers; job 86 found nothing else), so it is not
moved. Shows tell their sounds the place where the thing happens. NOT CHECKED: whether every building's sound stands on the building's own origin.

**What was missing, Anno 117 only:** a node can say that its curves by distance are longer (property 0x38). The game divides the distance by it.
Read in today's `Anno117.exe`: 1.0 where nothing is said (`0x145036342`), the property (`0x145036363`), kept at `+8` (`0x145036397`), taken only with
curves by distance (`0x144fd6b27`, `0x14506a98c`), `1/x` at `0x14506a9c0`. Built as `Prop::Stretch`; the usual value is read from the exe.
In the shipped banks a few nodes have it (1.2, 2, 2.5 and 10), and no curve or state of a loaded bank turns it. Of all sounds that assets name only two play
such a node: 155638 `evt_bld_rom_won_hippodrome_crowd_ambx` (2.5) and 149404 `evt_ee_pro_anm_deer_god` (1.2). Test: `which_sounds_are_heard_from_further_away`.
Anno 1800: NOT LOOKED FOR in its exe; its banks are read as before.

The crowd of the Hippodrome, loudest moment in dB (test `how_far_a_show_is_heard`; the draws differ from run to run by a few dB):

| metres from the camera to the sound | 15 | 30 | 60 | 90 | 130 and more |
|---|---|---|---|---|---|
| before | -12 | -18 | -24 | -36 | silent |
| after | -5 | -9 | -17 | -28 | silent: a curve by the height of the camera ends at 67 m |

**The two cases of F2 are the games' own curves, no fault of the ear.** Neither sound has the property:

| sound | what ends it |
|---|---|
| 147816, the bang of an explosion (Anno 117) | the height of the camera above the ground: full up to 50 m, nothing from 106 m on. By distance it would carry 10,000 m |
| 43748 / 51734, a building falls by weapons (Anno 117) | 30 m from the ear |
| 50223 / 93620, the onager's launch (Anno 117) | 20 m from the ear |

Measured again with the program (`--check <file> --sounds`), before (2026-12-27) and after:

| case | before | after |
|---|---|---|
| Hippodrome, "Blast after blast": the show | loudest -5 dB, heard until 9.3 s | loudest -6 dB, heard until 9.4 s |
| the explosion in it, alone | -6 dB | -6 dB |
| theatre, "Shelled from far away": arming and launch of the onager, alone | silent | silent |
| the stone that hits, alone | -7 dB | -7 dB |

What differs by a few dB is the chance in the sounds: neither case has the property.

**The onager at 3.5 s, explained (2026-12-28).** When all shows run one after another, "Shelled from far away" lets one hear something from 3.5 to 5 s
(-8 dB at most, before and after this change); when it runs alone, nothing is heard until 16 s. Measured, the camera at the launch (3.55 s): in the
long run it films the onager, 31 m from it; alone it stays at the theatre, 253 m from it. So one hears the shot when one sees it, as it should be.
Not looked for: why the film camera chose the onager one time and not the other (`shows`).

Nobody has listened to any of it.

## The voices of Anno 117 in the picked language, and sound files by name (2026-12-27)

**Voices.** The game takes the folder that its language list gives for the language that counts for speech, and asks
nothing more (`0x142ffa600`: the entry's `AudioLanguage`, `0x142ffa69b`; confirmed 2026-12-27). The game has a setting for
the speech beside the one for the texts. It takes the language that a script fixes (`0x142ffa675`, +0x46, when it is 0 to 11), else
the one for the speech (`0x142ffa67f`, +0x44), never the one for the texts (corrected 2026-12-27, `checks`; read again). A speech
that cannot be had is mended at the start (`0x142f798e1` to `0x142f79902`). A language picked in our program counts for the voices
too. Under "Like the game" they take the `AudioLanguage` of the player's file, beside `TextLanguage` (`0x142deb8bd`); a script is not
known here. The file names none, the folder is not there, or no language known: the first language that has a speech of its own which is there (`0x142deca60`).

| picked | voices | recordings that sounds name | not there |
|---|---|---|---|
| English | `en_us` | 14,585 | 0 |
| German | `de_de` | 14,578 | 0 |
| French | `fr_fr` | 14,550 | 0 |
| Simplified_Chinese | `zh_cn` | 14,548 | 0 |
| Spanish, Italian, Japanese, Korean, Polish, Brazilian, Russian, Traditional_Chinese | `en_us` | 14,585 each | 0 |

Test: `the_voices_of_every_language_are_there` (`rust/sound/src/library.rs`), all twelve, five recordings of each read.

**Names.** A sound file is a number in the archives; `soundbanksinfo.json` of each game has the name of the recording it was
made from (`rust/sound/src/names.rs`). What it does not name keeps its number, and the program says how many.

| folder below `data/sound/generatedsoundbanks/windows` | with a name | without |
|---|---|---|
| Anno 1800: no language | 166 | 20 |
| Anno 1800: de_de, en_us, fr_fr, ru_ru | 17,283, 17,283, 17,252, 17,242 | 441, 432, 438, 440 |
| Anno 117: `media` | 9,940 | 65 |
| Anno 117: `media/` de_de, en_us, fr_fr, zh_cn | 14,766, 14,773, 14,738, 14,736 | 8, 2, 8, 8 |

These are the live files of the archives. Test: `most_sound_files_have_a_name`, 20 names of each game against the file's own words.

## Anno 117: the language of speech (job 75, 2026-12-27, installed exe, raw `code`/`short`; addresses verified today)

- **(a) The setting for speech and the file it is saved in.** In memory it is the u16 field **`CLanguageManager+0x44` (`AudioLanguage`)** beside **`+0x42` (`TextLanguage`)** and **`+0x46` (fixed/first-choice language)**; base = `[0x14746eca0] - 8` (`0x142ffa62c mov rbx,[0x14746eca0]` / `add rbx,-8`). It is saved under the store key **`"AudioLanguage"`** (`0x145646f70`, hash `0xDDF815CF`, len `0x0D`) in **the same account file as the text language**: `<Documents>\Anno 117 - Pax Romana\accounts\<account-guid>\accountdata.a8s` (plain FileDB tag file, tags under `GameManager/LanguageManager`, attribute `"id"` at `0x145441c30` len 2; path builders `0x143214560`/`0x143214830`/`0x143113d00`, `"accountdata"` `0x14571b038` + `".a8s"` `0x1456ec168` joined in `0x14ecc93d0` at `0x14ecc9527`; see `docs/anno117/engine/data-loading-speed.md` §7a). The value written in the file is mapped through the 12-word list **`0x145657808` = 0, 5, 4, 1, 12, 9, 10, 2, 13, 3, 7, 8`** in `0x14d9d2110` (`0x14d9d2129 lea r14,[0x145657808]`; `0x14d9d21b0 cmp [r14+rax*2],dx`; `0x14d9d21c6 movzx ebx,ax`; `0x14d9d21e0 movzx eax,word [r14+rax*2]`), not the memory id: German id 1 -> file value 5, English 0 -> 0. No other key (`VoiceLanguage`/`SpeechLanguage` not found); all other refs to "AudioLanguage" are the balance parser `0x1427695d0`, LanguageConfig reader `0x142995c70`, slot 22 `0x142deb7e0`, scripts `0x14439c1c0`/`0x14442e410`. The slot-22 store callback **`0x142deb7e0`** transfers `+0x44` raw: `0x142deb8bd 4C 8D 43 44 lea r8,[rbx+44h]`, `0x142deb8c8 lea rax,[0x145646f70]`, `0x142deb8cf mov [rbp-40h],0DDF815CFh`, len `0Dh`, `0x142deb8ff E8 4C BD 06 00 call 0x142e57650`; when `b[store+0x40]!=0` and stored `SelectedFirstPartyLanguage` differs, it returns at `0x142deb86a`/`0x142deb904` before reading either language. Store helper `0x142e57650`: read mode checks `byte[arg1+0x40]`, map lookup `0x1404281e0`, `0x1403f9c40`, then `0x14d9d2110` at `0x142e576bf`; missing key -> `w[arg3]=0xFFFF` (`0x142e5780e`); legacy kinds `0,1,2` via `0x142deb3a0` (`"value"`, `"Language"` through `0x142deafe0`, `0x14d9d2110`).
  - **confirmed 2026-12-27 (checks, read again in today's exe):** `0x142deb8bd`..`8ff` (key, length, field), `0x142deb85c`..`86a` (left out when the platform has another language now), `0x14d9d2110` with the attribute `id` (`0x145441c30`), the twelve words at `0x145657808`. The value in the file is a place in that list turned round: 0 English, 5 German, 1 French, 7 Simplified Chinese are the four with a speech of their own. Not read again here: the path of the file (its own part, 7a).
- **(b) The reader and where speech wins over the text language.** **Sound engine init `0x142ffa600` chooses `+0x46` if `<= 11`, else `+0x44`, never `+0x42`:** `0x142ffa675 0F B7 4B 46 movzx ecx,word [rbx+46h]`, `0x142ffa679 66 83 F9 0B cmp cx,0Bh`, `0x142ffa67d 76 04 jbe 0x142ffa683`, `0x142ffa67f 0F B7 4B 44 movzx ecx,word [rbx+44h]`, entry address `base + id*0x50 + 0x28` (`0x142ffa687 lea rcx,[rax+rax*4]`, `0x142ffa68b shl rcx,4`, `0x142ffa68f add rdx,28h`, `0x142ffa693 add rdx,rcx`), copies the LanguageConfig entry's `AudioLanguage` folder string via `0x142ffa69b E8 C0 2A B6 FD call 0x140b5d160` and calls `rdse::CSoundEngine::Init 0x1445a3070` at `0x142ffa6fd` (folder for banks and `media/<lang>/` speech). By contrast text init **`0x143005a20`** reads `+0x46` if `<= 11` else **`+0x42`** (`0x143005b45`/`0x143005b49`/`0x143005b4d`/`0x143005b4f`), and the writers never cross: `SetTextLanguage 0x142deb920` writes only `+0x42` (`0x142deb9be 66 89 73 42`); **`SetAudioLanguage 0x142debd30`** validates through `0x142dec360` -> `0x14d9dac00`, compares `0x142debd5c 66 3B 7B 44`, writes only `+0x44` (`0x142debd66 66 89 7B 44`), fires `AudioLanguageChangedEvent` (`0x142debe84 call 0x1403906a0`); `+0x46` (`SetFixedLanguage 0x14439d1c0`, when `<= 11`) wins over both. Mapping id -> spoken folder: LanguageConfig asset 51206 entry `+0x28` (`0x142dec69a`); only ids 0 `en_us`, 1 `de_de`, 3 `fr_fr`, 10 `zh_cn` differ; ids 2,4,5,6,7,8,11 name `en_us`; 9 (`ru_ru`) fails picker/no archive. So speech differs from text exactly because sound uses `+0x44` (key `"AudioLanguage"`) while text uses `+0x42`.
  - **confirmed 2026-12-27 (checks):** `0x142ffa675`..`69b` (sound: `+0x46`, else `+0x44`), `0x143005b45`..`b4f` (texts: `+0x46`, else `+0x42`), `0x142deb9be`, `0x142debd66`. Files: `AudioLanguage` of the 12 languages is `en_us` eight times and `de_de`, `fr_fr`, `ru_ru`, `zh_cn` once each; `maindata` has `de_de0`, `en_us0`, `fr_fr0`, `zh_cn0` and no `ru_ru`.
- **(c) Value when the user never set it.** Missing key -> `0xFFFF`; validator `0x142dec360` -> `0x14d9dac00` rejects; repair block `0x142f79450` calls the audio picker **`0x142deca60`** (`0x142f798f9 call 0x142deca60`, caller visible in `short`), stores `+0x44` at `0x142f79902 66 44 89 66 44`, calls `SetAudioLanguage`. Picker `0x142deca60`: if `+0x46 <= 11` and loop reaches it (`0x142deca9a`/`0x142deca9f`/`0x142decaa3`/`0x142decaa5`) returns `+0x46`; else loops id 0..11 (`0x142deca90 66 83 FE 0B`; `0x142deccd1 jne 0x142deca90`) and takes the first id with (1) entry `AudioLanguageType == id` (`0x142decb15 66 39 74 CA 34 cmp word [rdx+rcx*8+34h],si` / `0x142decb1a jne`), (2) platform/`LanguagePack`/entitlement checks (`0x142decbb0..0x142decc6f`; `LanguagePack` at `0x142decc10`), (3) archive `maindata/<AudioLanguage>.rda` exists (`0x142deccbb call 0x142dec610`; `0x142dec6de lea rax,[0x1456ed590] "maindata/{}{}.rda"`, `0x142dec7dd call 0x1403deaa0`). If none passes returns 0 (`0x142deccd7`). **On the full shipped install default is id 0, English (`en_us`, `en_us0.rda` present)**; only 0, 1, 3, 10 qualify; 9 skipped. Fresh profile constructor **`0x14d9d43a0`** (plain, called from `0x142deb580`): `0x14d9d44d1 mov qword [rbx+40h],-1`, platform default `0x142decd00` (`0x14d9d44d9`), checks with `0x142dec510` (`0x14d9d44e7`), else text picker `0x142dec880` (`0x14d9d44f3`), writes the same id to all three: `0x14d9d44fb` `+0x40`, `0x14d9d44ff` `+0x42`, `0x14d9d4503` `+0x44`. So a fresh profile starts with speech equal to the platform/text default (English 0 here) and separates once `"AudioLanguage"` is stored/read or `SetAudioLanguage` runs. **Corrected 2026-12-27 (main): a player who never chose hears the platform's language where it has speech** (English, German, French, Simplified Chinese: the platform default `0x142decd00` compares the locale with the 12 languages at `0x142ded048`); only the other eight languages and an unknown locale fall back to English.
  - **confirmed 2026-12-27 (checks):** `0x142f798e1`..`990e`, the picker `0x142deca60`, the start `0x14d9d44d1`..`4503`. The validator `0x14d9dac00` is plain code and asks the same as the picker (`0x14d9dac73` its `AudioLanguageType` is itself, `0x14d9dada1` its archive is there), so what it refuses the picker does not give either.
  - **WRONG, 2026-12-27 (checks): "on the full shipped install default is id 0, English" and "(English 0 here)".** That is only what the picker gives when the language was refused. A fresh profile begins with the language of the platform for all three (`0x142decd00` compares its locale with the 12 languages, `0x142ded048`); where that one has a speech of its own (English, German, French, Simplified Chinese) the speech stays in it: a German Windows account hears German. Only the other eight, and a locale the game does not know, end with English.
- **UNKNOWN / not checked:** body of audio validator `0x14d9dac00` (protected) not re-read; actual accountdata.a8s on this PC held `00 00` for all three tags (optimizations chat, read-only).
  - **2026-12-27 (checks):** the validator is read now, see (c). Which locale Ubisoft Connect or Steam hands over (`q[0x14746f658]+0x38`, slot `0x14`) stays UNKNOWN: only the running game knows it.

## Anno 117: from where the game hears a sound (job 86, 2026-12-28, installed exe raw `code`/`short` + shipped files)

- **(a) The listener handed to Wwise.** Per-frame update is on the session sound manager (0x100 B; factory `0x142eae6c0` case 152 = `0x142eafb5c`, ctor `0x142d0b190`, vtable `0x1456d1e48`, stored `session+0x4F8`; getter `0x142c9cc10`). Its slot 14 (`+0x70`) is **`0x142d0d870`**, calling **`0x142d0e130(arg1)`** at `0x142d0d8a0` (frame-loop caller of slot `+0x70` is not in plain code; per-frame INFERRED from slot/function). `0x142d0e130` reads camera `0x140a9b720()`: transform `q[camera+0x6F8]+8` (pos `+0/+4/+8`, forward `+0x28/+0x2C/+0x30`, up `+0x18..+0x20`). In camera states `q[camera+0x708] == q[camera+0x6A0]` or `== q[camera+0x690]` (`0x142d0e195..1a5`) it uses raw camera position and skips the ear (`0x142d0e1c4`); else calls **`0x142d0efd0(arg1, &pos, rdi)`** at `0x142d0e1b1`.
  - **Ear formula (`0x142d0efd0`; raw re-read at `0x142d0f250..0x142d0f33b`):** camera `C=(Cx,Cy,Cz)`, normalized look `f=(fx,fy,fz)`; `a = [manager+0x70]` copied in ctor from `SessionSoundConfig+0x8CC` (`0x142d0b2e0 mov eax,[rax+8CCh]; 0x142d0b2e6 mov [rsi+70h],eax`) = **ListenerPositionInterpolationValue 0.2** shipped (default 0.45; `ListenerPositionInterpolationValue_WorldMap +0x8D0` not read in this path); `minAngle +0x8D8 = 10`, `maxAngle +0x8DC = 80`, `exponent +0x8D4 = 3`, `low +0x8E0 = 6`, `transition +0x8E4 = 24`, `maxHeight +0x8E8 = 30` (asset 9899004 lines 73924-73929 / defaults properties 5968-5975). `theta = acos(-fy) * 180/pi` (`0x142d0f15f..174`). Angle factor `A` (`0x142d0f17c..1b5`, stored `manager+0x74`): `A=1` if `theta > maxAngle` or `fy > 0`; `A=0` if `theta < minAngle`; else `A = ((theta-minAngle)/(maxAngle-minAngle)) ^ exponent`. `ground(x,z)` via `0x142d26880(world,&out,&(x,z),flags,0)` (`0x142d0f206`, `0x142d0f3b8`); `h = Cy - ground(Cx,Cz)`; height factor `H` (`0x142d0f232..25d`, stored `manager+0x78`): `H=1` if `h <= low`; `H=0` if `h >= transition`; else `H = 1 - (h-low)/(transition-low)`. Weight **`w = ((1-a)*A + a)*H + (1-H)*a = a + (1-a)*A*H`** (`0x142d0f25d..280`, raw `vsubss/vmulss/vaddss/vmulss/vaddss`, stored `manager+0x7C`). Terrain hit on camera ray: `0x142d1ee20(world, C, f, &hit, 0x1456d5578)` at `0x142d0f323` (`E8 F8 FA 00 00`); if hit (`al=1`) `Yhit = hit.y` else `Yhit = Cy`. **`Ey = Yhit + w*(Cy - Yhit)`** (`0x142d0f328 vmovss xmm3,[rdi+4]`; `0x142d0f32d test al,al`; `0x142d0f331 vsubss xmm0,xmm3,[rbp-4Dh]`; `0x142d0f336 vmulss xmm1,xmm0,xmm11`; `0x142d0f33b vaddss xmm3,xmm1,[rbp-4Dh]`; stored `[rbx+4]` at `0x142d0f340`). If `|Ey-Cy| < 0.1` then `Ey += fy` (`0x142d0f345..36e`, 0.1 at `0x1463238f4`). Ear x,z on the camera line (`0x142d0f470`): `t = (Cy-Ey)/fy`; `0x144f57844(t)`; if it returns 2 (`cmp ax,2` at `0x142d0f4b0`) `Ex=Cx, Ez=Cz`, else `Ex = Cx - t*fx`, `Ez = Cz - t*fz` (`0x142d0f4c6..4f0`). Clamp: `groundEar = ground(Ex,Ez)`; if `Ey - groundEar > maxHeight` (30) set `Ey = groundEar + maxHeight` and re-walk x,z (`0x142d0f38c..404`). So the ear is **not** the camera and **not** the look-at ground point: it lies on the camera line of sight at `terrainHitY + w*(cameraY - terrainHitY)`, `w = 0.2 + 0.8*A*H` shipped (high camera or steep down -> 0.2; low camera looking flat/up -> 1 at camera height; 30 m clamp above ground under ear).
  - **To Wwise (`CSoundManager` = `q[0x14746ED58]-8`; ctor `0x14e1e4f60` stores `[0x14746ED58]=this+8` at `0x14e1e4fee`, vtable `0x145707a70` at `0x14e1e5067`):** `0x142d0e130` calls **slot 52** (`+0x1A0` = `0x142ff7220`, SetCameraPosition) every call with camera pos/forward/up: `0x142d0e3d8 FF 90 A0 01 00 00 call [rax+1A0h]`; path `0x142ff7220 -> 0x1445a5580 -> 0x1445a56f3 call 0x144fc68d0(q[CSoundEngine+0x228], &payload, 3)`. It calls **slot 51** (`+0x198` = `0x142ff7130 -> 0x14e1efdd0`, SetListenerPosition) when ear changed (compare cached `manager+0x48/+0x4C/+0x50`, `0x142d0e3e3..406`; `0x142d0e42c FF 90 98 01 00 00 call [rax+198h]`) with `(&ear, forward, up)`: `0x14e1efdd0 -> 0x1445a5220` at `0x14e1efeb6 -> 0x15221d440` (plain code below 0x1478ed000), which normalizes forward, removes its component from up, converts pos float->doubles, forms the 48-byte struct `[fwd3 floats, orthoUp3 floats, pos3 doubles]`, and calls `0x15221d61a call 0x144fc68c0(q[CSoundEngine+0x220], &buf, 3)`. Both `0x144fc68c0/c8d0` jump to `0x155fabf10`, command queue slot 7 (`0x144fd0e40(7)`, table `0x146ba9760`, entry 7 `0x146ba9840`: size 0x3C, checker `0x144fce770`, executor `0x144fce880`); executor calls `0x15610c240(q[0x1472dfdf0], q[payload], &transform48, 1, 0, 3)` at `0x144fce8cf`. `CSoundEngine` is `[0x1474702D8]`; ctor `0x1521fc9a0` sets `+0x220/+0x228 = -1` (`0x1521fccc6/cd1`); `Init 0x1445a3070` sets each to its own address (`0x1445a3ba7/bb1`), registers/links via `0x144fc1750`, `0x144fc53c0`, `0x144fc53d0` (`0x1445a3bb7..bd7`). Listener transform uses `q[CSoundEngine+0x220]`, camera transform `q[CSoundEngine+0x228]` (that `+0x220` is the Wwise 3D listener is INFERRED from the public name; ID-to-Wwise-object link not expanded).
  - Also sends motion RTPCs `0x22354579` (3D move delta, `0x142d0e358`), `0xF8D8A8CC` (horizontal, `0x142d0e397`), `0x400DA102` (vertical, `0x142d0e3ac`) and six camera/ear RTPCs `0x22FDFB4E`, `0xD4B11D9C`, `0xE1C08858`, `0xDC6901A9`, `0x822758A5`, `0x713B5000` (`0x142d0e44f..5d0`).
- **(b) Is the distance to the listener scaled before Wwise? No zoom or camera-height multiplier is applied to the listener or emitter position.** PROVEN: `0x142d0efd0`/`0x142d0e130` read only camera, look vector, camera state and terrain; `0x15221d440`/`0x1445a5580` pass position as given (only float->double and forward/up orthonormalization). Camera height and look angle do move the ear through A,H,w (part a), changing distances, but no post-scale multiplier. **The 117 mixer normalizes distance by a per-sound property, not zoom/height:** in `0x144fd77f0` distance = `sqrt(dx²+dy²+dz²) * arg9` (`0x144fd7c81 sqrtss xmm6,xmm2`; `0x144fd7c85 mulss xmm6,[rsp+1E0h]`, raw verified; then curve `0x144fd2a80`); callers set `arg9 = 1.0 / f[live+0x188]` when `b[live+0x198] & 0x40` else 1.0 (`0x14506a556..56f` in `0x14506a1d0`; `0x14506a9c0 divss xmm0,xmm1` in `0x14506a720`; also `0x144fd6ae0` at `0x144fd6f0d..f12`); `live+0x188` is property 0x38 (default 1.0, `0x145036342/397/3e2`; live handler `0x145043115/312d`); flag set by property 0x2D > 0 (`0x145036264`). Vertical emitter offset: `SessionSoundConfig+0x8EC` (shipped 0, default 1) -> `CSoundManager+0xD0` (`0x14e1e51fd`) -> emitter manager `+0x19EC` (`0x14edd1fc0` at `0x142ff6ed8`, reset `0x142d0b887`) -> subtracted from emitter y in `0x143258410` (`0x143258487 vsubss xmm1,xmm0,[rbp+19ECh]`, raw verified). Wwise `SetScalingFactor` name/export exists (`0x1453abef8` / `0x15719f541`) but no plain caller (`text "rdse::CSoundEngine"` 19 methods, none named that); protected Wwise internals UNKNOWN.
- **(c) A sound's own place.** **Object SoundEmitter path PROVEN:** object sound part (table `0x14574d560`, slot 1 = `0x1436614f0`, `CPropertySoundEmitter`) is sent number 7 when sounds start (`0x143663860`: `0x14366392a b[arg1+0x10] |= 8`, `0x143663936 call 0x1436614f0(arg1,7)`; also `0x143bc6260` at `0x143bc6331`, `0x14f1a2610` at `0x14f1a2745`). For `arg2==7` (`(b[part+0x10]&8)!=0` and `&0x20==0`): **dummy `"SoundEmitterDummy"` first** (`0x14574af78`, len 17): `0x143661520 lea rax,[0x14574af78]`; `0x143661542 mov qword [r11-40h],11h`; `0x14366154f call 0x143387850(entity,&out,&name,0,0,0)` (raw verified); if found (`out+0x2c != 0`) copy dummy pos (+0x20/+0x24/+0x28) at `0x143661563..584`. Else component 403: if `q[entity].vt2(403,0)` exists (`0x1436615b1`) calls **`0x143761310(comp403,&pos)`** at `0x1436615c1`; else entity `+0x9C` (double x,y) and `+0xA4` (float z) at `0x1436615d6..5f2`. `0x143761310` returns entity position normally, but when `q[comp403+0x20]!=0 && (b[+0x2E]&8)` and `b[+0x28]&1` or `&8` it calls terrain query `0x142d26880(world,&h,&(obj.x,obj.z),tag,0)` at `0x1437613b5` and returns `(obj.x, groundY, obj.z)` (`0x1437613e7..3fe`). Update: `0x14366160c call 0x142d0e7e0(soundManager,entity,&pos)`; `0x142d0e7e0` looks up emitter record in map `q[soundManager+0xB8]+0x98` (`0x140b5d640` at `0x142d0e82c`) and calls **`0x143258410(emitterManager,record,&pos)`** at `0x142d0e88f`. To Wwise: `0x143258410` stores `emitter+0x70 = (x, y - SoundEmitterPositionOffset)`, `emitter+0x78 = z` (`0x14325847b..4a3`, raw verified), and if `b[emitter+0x7E]&2` and `CSoundEngine+8 != 0` sends command 3/queue 7 for Wwise id `q[emitter+0x68]` via `0x1432585eb call 0x144fc68c0`; orientation is **constant** `(0,1,0)` first vector, `(0,0,1)` second (`0x1432585b7`/`5c9..5d7`), not object yaw; position `(x, y-offset, z)` as doubles from `emitter+0x70/+0x78` (`0x14325859d..5b1`). Child/cluster emitters: if `i[emitter+0x60] > 0`, `0x1432585f0..625` calls `0x143251e00` per child (single child position or average/nearest of children, `0x143251eb0..fa5`) and sends the same fixed-orientation `(0,1,0)/(0,0,1)` transform via command 3/queue 7 (`0x1432527a5..7e5`). Other sound-bearing objects (feedback/audio spots/effects `0x142d46770`, `0x142d46b00`, `0x142d46f40`, `0x143c80250`, `0x143c896f0`) use the same component-403/entity `+0x9C/+0xA4` position, fixed orientation and command 3/queue 7 with their Wwise id. **Sequence type-3 sounds** (CFG TrackElement type 3 with optional ModelID/SkeletonID/BoneID) dispatcher `0x14aa34c70` is protected (job 128): model bone/dummy/origin UNKNOWN (shipped 9/9/30 of 2,977 elements have ModelID/SkeletonID/BoneID non-zero).
- **Old notes marked:** sound.md §"Where the listener is" (`0x142d0e130` computes ear via `0x142d0efd0`, calls vt51/vt52): **confirmed 2026-12-28** and extended above; old "body of `0x15221d440` protected / its only caller `0x14e1efdd0` protected" **WRONG, 2026-12-28** (both plain code below 0x1478ed000; chain read); old "ear lowered toward the ground by the session rule" is incomplete (exact `w = a + (1-a)*A*H` above; ear lies on camera line of sight); old distance-scaling lead **confirmed 2026-12-28** no zoom/height scale, only per-sound property 0x38 dividing distance in the mixer.
- **UNKNOWN / not checked (job 86 Anno 117):** exact frame-loop caller of sound manager slot +0x70 (INFERRED); whether Wwise internals call `SetScalingFactor`; ID-to-Wwise-listener-object link inside `0x15610c240`; sequence type-3 sound place (protected `0x14aa34c70`); `ListenerPositionInterpolationValue_WorldMap +0x8D0` use; whether a move sends SoundEmitter number 7; body of `0x144f57844(t)` (protected `0x155cdfff3`, camera-xz fallback selector).

## Anno 1800: from where the game hears a sound (job 86, 2026-12-28, installed exe raw `code`/`short` + shipped files)

- **(a) The listener handed to Wwise.** `SessionSoundManager` (created `0x140267170`, 0xa8 B, type 119 of `0x1402a4d80`, vtable `0x145076208`) has its camera/listener update in **slot 14 (+0x70) = `0x140268fd0`** (`slots 0x145076208`); direct caller of the slot is not in plain code (per-frame INFERRED from slot/work). `0x140268fd0` calls **`0x140269540`** at `0x140268fee` (only caller). `0x140269540`: `r1 = 0x1402b1f30()` -> `q[q[q:thread[88]]+0x1580]+0x3c0` (camera provider), camera `[r1+0x48]`, `rdi = [r1+0x48]+0x10` (pos `arg3+0`, `+4`, `+8`; up `+0x18..0x20`; forward `+0x28..0x30`); normally calls **`0x14026a280(arg1, &ear, rdi)`** at `0x14026959e`; special mode if `[r1+0x50] == [r1+0x98]` or `== [r1+0x58]` uses raw camera position `[rdi]` (`0x14026958b..5bc`, meaning of mode UNKNOWN; `ListenerPositionInterpolationValue_WorldMap` `+0xabc` has no plain reader in 0x142...). Compares ear `rsp+0x20..0x28` with cached `[arg1+0x38..0x40]`; only when changed (`0x14026972a..746`) calls listener setter: `rax=[0x1462d5ba0]-8` (SoundManager; `[0x1462d5ba0]` set to `arg1+8` in `0x140767e10` at `0x140767e37`; vtable `0x1450d94e8` at `0x140767e76`), **slot +0x190 (slot 50) = `0x14076aeb0`** at `0x140269776 FF 90 90 01 00 00 call [rax+190h]` (raw verified), args `&ear`, `rdi+0x28` (camera forward), `rdi+0x18` (camera up). `0x14076aeb0` (12 B): `0x14076aeb0 mov rcx,[0x1462FA080]; 0x14076aeb7 jmp 0x144020390` (raw verified); `0x1462fa080` = CSoundEngine. `0x140269540` also pushes ear to session-sound ear copy `0x140c46750(q[arg1+0x88], &ear, camera)` and sends camera/ear global RTPCs (`0x144020180` at `0x1402696bf..8ed`).
  - **Ear formula (`0x14026a280`, PROVEN; SessionSoundConfig asset 9899004, template record via `0x142023990`):** offsets confirmed with `about`: `+0xab8 ListenerPositionInterpolationValue` (part), `+0xac0 ListenerPositionExponent` (int), `+0xac4 ListenerMinCameraAngle`, `+0xac8 ListenerMaxCameraAngle`, `+0xacc ListenerCameraHeightLow`, `+0xad0 ListenerCameraTransitionHeight`, `+0xad4 ListenerMaxHeight` (f32 except exponent); part copied into `SessionSoundManager+0x60` by `0x140267206`. Camera `C=(Cx,Cy,Cz)`, forward `F=(Fx,Fy,Fz)` (not necessarily unit): `len=|F|`; `theta = acosf(-Fy/len) * 180/pi` (`0x14026a38b..3ab`; 0 straight down, 180 up); `by_angle = 1` if `theta > MaxAngle` or `Fy > 0`; `0` if `MinAngle > theta`; else `((theta-MinAngle)/(MaxAngle-MinAngle)) ^ Exponent` (`0x14026a3a7..3ec`, pow `0x1443fce20`). Ground `gC = terrain height at (Cx,Cz)` via `0x14116dda0` if `[sessionData+0x78]` exists and inside map else 0 (`0x14026a404..459`); `h = Cy - gC`; `by_height = 1` if `h < HeightLow`; `0` if `h >= TransitionHeight`; else `1 - (h-HeightLow)/(TransitionHeight-HeightLow)` (`0x14026a462..48a`). Share **`s = ((1-part)*by_angle + part)*by_height + (1-by_height)*part = part + (1-part)*by_angle*by_height`** (`0x14026a48e..4b6`, raw verified). Normalize `F`; raycast `0x140287d20(sessionData, rdi, &dir, &hit, 1)` at `0x14026a56f` (walks grid along camera forward, hit point written, y at `hit+4`); if hit `earY = hit.y + (Cy-hit.y)*s` else `earY = Cy*s` (ground treated 0) (`0x14026a574..598`, raw verified at `0x14026a574..598`). Point on line of sight: `t = (Cy-earY)/Fy`; if NaN `ear = C`, else `ear = (Cx - Fx*t, earY, Cz - Fz*t)` (`0x14026a613..66f`). Cap: `gE = terrain height at (ear.x, ear.z)` (0 if none); if `earY - gE > ListenerMaxHeight` set `earY = gE + ListenerMaxHeight` and re-solve x,z (`0x14026a674..73e`). Result 12 B f32 x,y,z. (Corrects our `ear.rs` details: terrain/raycast height base, height test above ground, cap ground+MaxHeight, special mode raw camera.)
  - **What is handed to the Wwise listener object:** `0x144020390(engine, P, F, U)` computes `G = F × U` (`0x1440203e3..438`) then **`W' = G × F = (F×U)×F`** (`0x14402043c..46d`), normalizes `W = W'/|W'|` (`0x144020490..4d2`, zero if length 0) — **not a cross product arg3×arg4**; builds 9 floats `[F(3), W(3), P(3)]` at `[rsp+0x50]` (`0x1440204d6..51e`); queues **command type 13** via `0x1449efb30(engine+0x1c8, &payload)` -> `0x1449efb50` validates finite P, `|F|²`,`|W|²` in (0.9,1.1), `(F·W)²<0.1` (`0x1449efbe1..c5e`), allocs 48 B via `0x144a1b060(q[0x1462b82c8], 13, 48)` (`BA 0D 00 00 00` at `0x1449efc6c`; object id +4, 9 floats +0xC..+0x2C); returns 31 on failure; failure logs `"Changing the Listeners Position using SetListenerPosition() failed!"` (`0x1440205a8..5d0`). Dispatcher `0x144a18fd0` case 13 (`0x144a19bf9..c42`) copies 4+4+1 floats + trailing dword `0x3FF3F` into 40-B point, calls **`0x144a47570(q[0x1462b8258], cmd+4, &point, 1, 0)`** at `0x144a19c42`; `0x144a47570` looks up record, part 0 `q[q[record+0x38]]`: if `[part0+0x40]>0` and first pointer non-null -> `0x144a58100(part0,&point,1,0)` at `0x144a475fa` (copies 1x40-B point into list at +0x20, count +0x38, low 3 bits of +0x3a=0, +0x54|=1); if >2 parts and `q[q[record+0x38]+0x10]` (part 2 = listener transform) non-null -> `0x144a30f00(part2,&point)` at `0x144a47622` -> `0x144a30f60`. **Transform setter `0x144a30f60`** (`0x144a30f64..0x144a31021`): payload `a0..a8` = `F.x,F.y,F.z, W.x,W.y,W.z, P.x,P.y,P.z`; `[+0x60..0x6F] <- a0..a3`, `[+0x70..0x7F] <- a4..a7`, `[+0x80] <- a8`; forward row `+0x54/+0x58/+0x5C = F` (`0x144a30fd0..fee`), up row `+0x48/+0x4C/+0x50 = W` (`0x144a30fb5..fc5`), **right row `+0x3C/+0x40/+0x44 = W × F`** (`0x144a30fc1..0x144a31018`; raw verified 0x144a30f60..: `mov [rcx+48h]` = W.x etc.), position `+0x78/+0x7C/+0x80 = P` (`0x144a30f79` movups + `0x144a30f7d`). Old note "right = forward × up" is **WRONG**: raw is **right = up × forward**. Consumers: azimuth/elevation `0x144a30500` (`rel = emitter - listener +0x78..0x80`; rows +0x3C right, +0x48 up, +0x54 forward); distance `0x144a2e620`.
- **(b) Distance scaling before the engine's distance curves.** Wwise receives transforms only. 3D evaluation computes curve input in **`0x144a2e620`** (611 B; called at `0x1449f322f`, `0x1449f3682`, `0x1449f3796`, `0x144a579c3`): `rel = emitterPos(entry+0x18/+0x1C/+0x20) - listenerPos(listener+0x78/+0x7C/+0x80)` (`0x144a2e624..68e`); `denom = scale * listenerObj[+0x84]` (`0x144a2e62a..632 mulss xmm3,[rcx+84h]`, stored `entry+0x58` at `0x144a2e6b1`); **`entry+0x24 = |rel| / denom`** (`0x144a2e6c7 sqrtss xmm12,xmm2`; `0x144a2e6d4 divss xmm5,xmm3`; store `0x144a2e6e0`, raw verified), plus two angle polynomials `entry+0x28/+0x2C`; attenuation curves 0/1/2 (`0x144a2db20`) and filters 3/4 (`0x144a2d620`) evaluated at `entry+0x24`; curves 5/6 also divide horizontal distance by `entry+0x58` (`0x144a2efc5..`). **Defaults = 1.0 so normally unscaled:** object record ctor `0x144a46b40` writes `mov dword [rdi+50h],1` at `0x144a46bdf` (bytes at `0x144a46bd7`); listener object ctor `0x144a2e1d0` writes `mov dword [rcx+84h],0x3F800000` at `0x144a2e23e` (bytes at `0x144a2e237`); per-call `scale` in `0x1449f2d10` is `f[first element of node+0x10 record array +0x50]` (`0x1449f321b..322f`, `0x1449f3663..3682`, `0x1449f3777..3796`), in `0x144a576f0` `f[template+0x50]` (`0x144a579c3`). **Setters of both scales:** wrapper **`0x1449f0080(rcx=objId, xmm1=scale)`**: if scale>0 alloc command type 37 (`BA 25 00 00 00` at `0x1449f00b5`) 16 B via `0x144a1b060(q[0x1462b82c8],37,16)` at `0x1449f00be`, `f[cmd+0xC]=scale`, `q[cmd+4]=objId`; dispatcher `0x144a18fd0` case 37 (`0x144a19dee..dff`) calls **`0x144a47290(q[0x1462b8258], objId, scale)`**; `0x144a47290` (`0x144a472d0..303`) sets part 0 `[part0+0x54]|=1` and `movss [part0+0x50],xmm2` (`0x144a472e1..e5`); if record has part 2 (listener) calls **`0x144a30f30(listenerObj,scale)`** -> `movss [rcx+84h],xmm1` at `0x144a30f38` (bytes at `0x144a30f34`), notifying `0x144a309b0`. Who calls `0x1449f0080`: **NOT FOUND** in plain code (`callers` 0, `refs` 0, not in any data table; `text "SetScalingFactor"` only finds Wwise symbol string at `0x159a4a724`; no script binding; only allocator of type 37 is `0x1449f0080`). INFERRED normal play never sets it (same pattern as `0x1449f00f0` SetSpeakerAngles), so divisor stays `1.0*1.0`; unseen/protected caller cannot be excluded. **No zoom or camera-height factor is applied to distance**; zoom/height only move the ear via `0x14026a280` and drive RTPC curves (`Camera_Height` etc. at `0x14026a540`). **Script vertical emitter offset (PROVEN):** Python Console property `"soundEmitterPositionOffset"` (`0x145181098`), setter `0x1415f99d0` bound in `0x1415ec380` (`lea rdx,[0x1415f99d0]` at `0x1415ede88`, name at `0x1415edf3b`, type `({float}) -> None`) stores `SoundManager+0xC0 = x` (`0x1415f99ee movss [rax+0C0h],xmm6`) and calls `0x140c42360(q[session+0x80], x)` (`0x1415f9a0f`); `0x140c42360` stores `sessionSound+0x19ac = x` (`0x140c4238f`) and re-sends every source position; `0x140c424a0` stores/uses `y = worldY - sessionSound+0x19ac` (`0x140c424f2 subss xmm0,[r13+19ACh]`) before sending Wwise emitter position; listener not offset; default 0 (`0x140c42360(session,0)` at session start `0x1402679ab`; ctor `0x140c3d0e0` zeroes `+0x19ac` at `0x140c3d253`).
- **(c) A sound's own place.** **Object sounds PROVEN:** each sounding object has a 24-byte-ish source record (`+8` Wwise game object id, `+0x10/+0x14/+0x18` position x,y,z, `+0/+1` flags) in map `sessionSound+0x98` (`0x140269a50` inserts at `0x140dba69b`/`0x140269c16`; lookup `0x1409055c0`). On first play `0x140c439e0` calls `0x140c44fc0` if `b[record+1]==0`; `0x140c44fc0` sends position via **`0x1440206f0(q[0x1462fa080], q[record+8], &record+0x10)`** at `0x140c4504d` and sets `record+1=1` (`0x140c43bb6`); `0x140c42360`/`0x140c424a0` keep it updated. Position choice **`0x140db8460(part,eventNo)`** (287 B; called for event 6 from `0x140c10140` at `0x140c10251` — object slot 13 of table `0x14510ddc0`, invoked by `CGameObject::SetPositionAndDirection 0x140c18f40` at `0x140c19413` — and from `0x140dba650` at `0x140dba700` when an emitter starts): only when `eventNo == 6` and `b[part+0x28] & 0x20` (3-D flag): if `b[part+0x28] & 1` set, **looks up dummy `"SoundEmitterDummy"`** (`0x1451295f0`, len 17) via `0x140c1c8c0(q[part+8], &pos, "SoundEmitterDummy", 0, 0)` at `0x140db84ba`; if found -> position = dummy's world position (bit 0 set). If not found: if object has component 338 (`vt3(338,0)`) -> **`0x14106c3d0(comp338, &pos)`** at `0x140db852d` (bounding-box centre/anchor); else **object world position** `d[obj+0x40]` (x,y) + `i[obj+0x48]` (z) (`0x140db853e..556`; object position fields +0x40/+0x44/+0x48 cf `0x140c18f40`), bit 0 cleared. Then if bit 0x20 still set: `0x140269bd0(q[0x140231840()], component, &pos)` at `0x140db8571` -> `0x140c424a0(sessionSound, &recordRef, &pos)`. **No ground projection:** place is dummy (if present), else box centre, else object origin (same choice in `0x140dba7d0` and `0x140db9210`/`0x140c12830`). `0x140c424a0` (`0x140c42510..51d`, `0x140c425cd..5e4`) stores `record+0x10=pos.x`, `+0x14=pos.y - sessionSound+0x19ac`, `+0x18=pos.z`; if `b[record+1]!=0` calls `0x1440206f0(engine, q[record+8], &record+0x10)`; also spatial cell bookkeeping and RTPC/switch work. **`0x1440206f0(engine, objectId, &pos)`** (`0x1440206f0..754`) builds payload `(0,1,0, 0,0,1, pos.x,pos.y,pos.z)` (constant `(0,1,0,0)` at `0x14550e3c0`, `[rsp+0x30]=0`, `[rsp+0x34]=1`), i.e. ahead=(0,1,0)=up, up=(0,0,1), queues **command type 13** via `0x1449efb30(objectId,&payload)` at `0x14402074b`: every object sound has fixed non-rotating orientation (does not turn with object). Command 13 -> `0x144a47570` -> `0x144a58100` replaces part 0 placement list with that single point (`0x144a475fa`; `0x144a58100` copies 1x40 bytes at `0x144a581a0..e2`; `+0x3a` low 3 bits 0, `+0x54|=1`). Play: `0x140db8770` -> `0x140c427f0(sessionSound, soundGuid, componentOwnerPtr, 0)` resolves Audio template, looks up source record in `sessionSound+0x98`, checks play distance gate `(f[audio+0xD4] + f[audio+0xD8])² >= |recordPos - sessionSound(+0x68/+0x6C/+0x70)|²` (`0x140c43a85..b05`); if too far skips and increments `+0x19B0`; sends position if needed (`0x140c44fc0` -> `0x1440206f0`), then `0x144021a20(engine,&anchor,wwiseEventId,record+8,GUID,0)` at `0x140c43bec` -> `0x14401f530` -> `0x1449ea860(...)` (`PlaySoundEffect`; position on game object `record+8`, `&anchor` only tracking/log).
  - **Sequence TrackElement type 3 sounds (`0x141dbce60`, PROVEN):** per sequence node tick `0x141dbb960` calls **`0x141dbce60(node,ctx)`** at `0x141dbbacf`; walks 24-B source records at `node+0x58` (built at activation by `0x141dbcb70`; fields `+0` model, `+0xC` SkeletonID, `+0x10` BoneID). Position (12 B at `rsp+0x39..`): if model != 0 and **SkeletonID != -1 and BoneID != -1** and `0x141cac750(model,skel,bone,&out,1)` succeeds (`0x141dbcf23`): position = bone pose out+0x10..0x18 (`0x141dbd03a..042`); else if `0x141cadf70(model)` returns a matrix (`0x141dbcf6a`): builds pose rows, `0x141cabde0(model,pose)`, `0x141caef40(model,&pose,&scale,&out)` at `0x141dbd024` (and copies `f[model+0x8C]`), position = model pose out+0x10..0x18 (`0x141dbd03a`); else fallback context point `d[arg2] + i[arg2+8]` (`0x141dbcf30..f3a`). Sends via interface slot 6 (`0x140c49590`, command type 5) at `0x141dbd05c` -> drainer `0x140c49780` case 5 -> `0x140269bd0` -> `0x140c424a0` -> `0x1440206f0` (same Wwise path and `soundEmitterPositionOffset` subtraction). So a sequence sound plays at its **bone** (if SkeletonID+BoneID) else at the **model pose**, not object origin/dummy.
- **Old notes marked:** sound.md §"Where the listener is" (`0x140269540` ear via `0x14026a280`, setter at `0x140269776`): **confirmed 2026-12-28** and extended with exact formula; **WRONG 2026-12-28:** "`0x144020390` computes normalized cross product arg3 × arg4 (right)" (it computes W=(F×U)×F normalized as orthogonal up, then right=W×F in `0x144a30f60`), and "right row = forward × up" (`0x144a30f60` raw is **right = up × forward**); old ear "lowered per session rule" incomplete (exact `s = part + (1-part)*by_angle*by_height` above).
- **UNKNOWN / not checked (job 86 Anno 1800):** plain-code caller of `SessionSoundManager` slot 14 (`0x140268fd0`) per frame (INFERRED); meaning of camera-provider mode fields `[r1+0x50]/[0x58]/[0x98]` bypassing `0x14026a280` (likely world map/special camera; `+0xabc` no plain reader found); who calls `0x1449f0080` SetScalingFactor wrapper (NOT FOUND; scale 1.0 normal play INFERRED); exact meaning of Audio template `+0xD4/+0xD8` play-distance gate; raycast `0x140287d20` internals partially read.

> **Read again by `checks` in today's exe, 2026-12-28.** Confirmed: the ear 0x14026a280 to its end (without a hit of the ray the height times the share,
> 0x14026a593), its part from `+0xab8` (0x140267200), the call 0x140269776, the right side as up x forward (0x144a30fc1 to 0x144a31018), the distance
> divided by both scales (0x144a2e620), nobody in plain code calls 0x1449f0080; the place of an object's sound 0x140db8460.
> **WRONG: "object record ctor 0x144a46b40 writes 1.0 at 0x144a46bdf".** That is the whole number 1 in another record. The scale of a source gets its
> 1.0 at 0x144a56f96 (its own constructor 0x144a56f20, called by 0x144a40900). So the end is right: the distance is not scaled.
> **WRONG: "bounding-box centre/anchor" for 0x14106c3d0.** It gives the place of the object (`+0x40`, `+0x48`), with the height of the ground when bit 0
> of `+0x24` is set, 0 when bit 3 is. So "no ground projection" is wrong too.
> Not read again: how a sound of a sequence finds its bone (0x141dbce60), the script's offset.

> **Read again by `checks` in today's exe, 2026-12-28.** Confirmed: the ear 0x142d0efd0 to its end (the share `a + (1-a)*A*H`, the hit of the ray,
> one step ahead when nearer than 0.1 to the camera's height, the cap) and 0x142d0f470; its part from `+0x8CC` (0x142d0b2e0); the calls 0x142d0e3d8 and
> 0x142d0e42c; the factor of the distance 0x144fd7c85 (that it is one number for each sound: not read); the offset 0x143258487; the place of an
> object's sound 0x1436614f0: the dummy "SoundEmitterDummy", else the place of the object (0x143761310: with the height of the ground when bit 0 or 3
> of `+0x28` is set). Not read again: the numbers told besides (RTPC), the ways into Wwise, the other sources of sound.

## The sounds of ten objects of each game, Python beside Rust (F18, 2026-12-28)

What each side says is played was written as lines and compared: which list, which sound, when it starts, loop or once, and the whole tree
of each sound with file, volume, pitch, repeats, pauses, weights and waits. Python: its own `SoundLibrary`, without a window; Rust: the
ignored test `what_objects_play_line_by_line` (`rust/sound/src/library.rs`; TAKEN OUT 2026-12-31: it only wrote the lists of this one
comparison and checked nothing). Neither side was told a region, a time of day or a camera.

| | Anno 1800 | Anno 117 |
|---|---|---|
| objects, with the sequences that were tried | 10, 17 | 10, 24 |
| lists, starts, loops and names: equal | 358 lines | 713 lines |
| containers: equal | 53 of 53 | 76 of 82 |
| voices with the same file, repeats, pitch and wait | 242 of 242 | 546 of 546 |
| of these the volume differs | 73, all by +1 dB | 546, all by +2 dB |
| voices that only Python has | 2 | 2 |

1800: heavy_06, heavy_02, strongman, harbor_14_01, stage_theatre, airship_agile_small, flak_cannon_tower_platform_moderate,
residence_colony_01_tier01_normal_m_02, residence_tier02_01, battle_cruiser_2070_01. 117: harbor_repair_crane, coliseum_naumachia, onager,
scorpion_large_01, volcano_main_performance_01, quadriga_front_01, marsh_drainage_pump, voada_ship_03, theatre_01, tavern_01.

**Each difference:**

1. **1800, +1 dB: ours follows the exe.** A container below the one with a bus of its own says -1 dB for "its way to the bus"
   (`OutputBusVolume`, property 0x18). Python adds that at every node. The exe takes it only from the node that has the bus: there it sets
   the sum to 0 first (`0x144a140ba`, `mov [rsi+2Ch],0`) and only then lets the three properties count (`0x144a140c2`, bits 0x7000000 =
   0x18 to 0x1a); a property without its bit is left out (`0x1449ff537`), and after each node the bits are gone again (`0x144a1412f`).
   0x18 is place 11, so +2Ch, by the table at `0x144f79ac0`. Confirmed 2026-12-28.
2. **117, pauses of six containers, 1 s against 5 s: ours follows the bank.** The pause has a curve of
   `gp_cluster_productive_building_count` (1773034598): +4 s at 0, nothing from 6 buildings on. The bank gives the value 0, and nothing in
   Anno117.exe names it. Python leaves a curve out when nobody told its value. That the engine takes the bank's value then was read only up
   to the call at `0x144fde368`; INFERRED from there on.
3. **Voices that only Python has: nothing to hear.** Three are the plugin that plays silence (0x650002) without a length, one is the
   plugin that shakes the gamepad (0x1990002, `volcano_main_performance_01`). Python finds no file for them.
4. **117, `voada_ship_03`: two lists more in "extras"** (`unt_shp_mp_drop`, `bld_mp_destroy`), which Python does not find: they come from
   the asset whose template is empty and that takes its base's.
5. **117, +2 dB: answered the same day, see WRONG at the end of this point.** It is the make-up gain (property 5) of the bus `INGAME` (984691642), under which all of these play; Python reads no
   bus of Anno 117. It is added into the bus's own values (`0x1450369b6`, confirmed 2026-12-28), but where the engine puts that value of a
   BUS onto the sound was NOT FOUND: the only reader found (`0x14502d8c6`) is for voices, and the bus itself is mixed with 1 there
   (`0x144fec75a`). If the engine leaves it out, everything in Anno 117 is 2 dB too loud, all by the same.
   **WRONG, 2026-12-28 (job 90):** the engine does put slot 5 of the bus onto the sound; `0x14502d8c6` is the one reader for
   the active-node/bus runtime object of list `0x1472e0730`, and the linear `10^(dB/20)` factor is multiplied into the
   per-connection gain in `0x14506b950` (see "Anno 117: does the make-up gain of a bus reach the sound?"). Anno 117 is 2 dB too quiet with the make-up gain left out
   in `VOLUMES_OF_BUS`.

**All sounds of both games by themselves** (29,000 voices in 1800, 103,000 in 117), told nothing: no other kind of difference. 8,518 and 16,489
voices are silent only for us. Nearly all follow the productivity, which is 0 when nobody tells it: an idle building is quiet. The buildings
tell 100 in both programs; the fisheries `coastal_02`, `coastal_03`, the ice factory, the calamari fishery and `production_colony02_02`, whose
sounds go by a switch of that value, were compared as objects too: same voices, 51 of 124 by the +1 dB above. The rest is muted
by the banks (-63 dB and less), or of whole squads of Anno 117 (`evt_uni_grn_mov_*`: how many soldiers, how they walk), which
none of the ten objects plays.

NOT compared: what the ear hears (Python has no distance and no direction), the drawing of lots, people with a script of their own.

## Anno 117: does the make-up gain of a bus reach the sound? (job 90, 2026-12-28, installed exe raw `code`/`short` + field scan)

**Read again by `files`, 2026-12-28, raw `code`:** `0x14502d8b0` whole (sum of `+0x264` and `+0x9C`, the limits, times the factor),
`0x144fec7f9..0x144fec856` (each entry of the list whose `+0x100` is 1, result into `0x14506b950`, `dl` = 1), its one caller, `0x14506ba63`,
`0x14506bf75`, `0x14506c11c`, `0x14506c12e`, `0x145029b58`, `0x145029de5..df0`, `0x1450369b0..b6`: `confirmed 2026-12-28`. NOT read again: how the
object of a BUS gets into that list and what its source holds (everything the answer cites above `0x1478ed000`). That a bus is among them
stays INFERRED until somebody who may read there has confirmed it. The program adds the make-up gain of the bus as before (`VOLUMES_OF_BUS`).

**Answer.** Yes. The make-up gain of a BUS (bank property 5, node slot 5 at `+0x9C`) is applied to the sound as a linear
gain factor on the active bus runtime object's output connection gain (the bus's own mix into its output bus/device), by
`0x14502d8b0` -> `0x14506b950`; with `INGAME` at +2 dB every sound under it is lifted by `10^(2/20) = 1.258925`.

**(a) Where slot 5 (+0x9C) of a BUS goes — the reader and its way into the mix PROVEN; that a BUS is in that list INFERRED (note above).**

- Slot 5: bank properties are summed into the node slot array at `node+0x88 + 4*slot` with table `0x1453b2de0`
  (prop 5 -> slot 5 = `node+0x9C`): `0x145036830` does `addss xmm6,[rsi+r8*4]` at `0x1450369b0` and
  `movss [rsi+r8*4],xmm6` at `0x1450369b6` (raw, 2026-12-28). The bank object's parameter block is filled through its
  vtable slot 47 (`+0x178`): for a Bus bank object (vtable `0x1453add50`, from `0x144fe5cb0`) slot 47 = `0x144fe6580`,
  which checks `b[block+0xA0]&1`, adds `max(f[bank+0x104]==-96.3, sum at q[bank+0x130])` to slot 0 and calls
  `0x145036830(bank, block, event)`; for a Sound bank object (vtable `0x1453b3ff0`, from `0x145085b90`) slot 47 =
  `0x145085ce0` -> `0x15644f830` -> `0x14507aea0` -> `0x145036830`. The block is copied into the node's slot array by
  the fold `0x145060810` (`0x14505edd0(node+0x88, block)` at `0x14506089f`; `movups` at `0x1450608a4/ab`, `mov` at
  `0x1450608b2/b8`, adds at `0x145060a85..0x145060cdc`); it folds slot 4 (`+0x98`, BusVolume) into slot 11 (`+0xB4`)
  at `0x145060a7d..0x145060a98`, and copies block `+0xC8/+0xCC/+0xD0/+0xD4` to node `+0x260/+0x264/+0x268/+0x26C` and
  block `+0xD8` to node `+0x270`.
- The ONLY float reader of node `+0x9C` in the Wwise code is `0x14502d8c6` (`addss xmm4,[rcx+9Ch]` inside
  `0x14502d8b0`; field scan `0x144e00000..0x147000000`: other `+0x9C` hits are bytes/ints of other structs, and
  `movss xmm8,[rdi+9Ch]` at `0x145070d40` is the list-720 object's own field, not a node). `0x14502d8b0` has ONE
  caller: `0x144fec82c` in the render loop `0x144fec5e0`, for every entry of global list `0x1472e0730` (count
  `[0x1472e0738]`, stride 8) whose `dword [obj+0x100] == 1` (`0x144fec820..83e`).
- Node of that object: `0x14502d8b0` reads `rcx = q[q[obj+0xe8]+0x18]` (`0x14502d8b0..8ba`). `obj` is the list-730
  runtime object created for an active parameter node by `0x1560cc150`: `0x145029970(obj, node, 1)` creates a source
  via `0x1564d7f40(type, ID, node)`; for the type-2 branch `0x1450c8da0` -> `0x156588e20` -> base `0x1564d6130`
  stores `mov [rcx+0x18], rdx` (rdx = node, raw `0x1564d614c`); `0x145029b30` stores `q[obj+0xE8] = source` at
  `0x145029de5`, `q[obj+8] = q[source+0x18] = node` at `0x145029df0`, and `q[node+0x288] = obj` at `0x145029b58`.
  So `q[q[obj+0xe8]+0x18] == q[obj+8] == node`, the active node's parameter node (for a bus, the bus node). The queue
  feeding `0x1560cc150` is `0x1472e0df8` (entries state 0/1 from `0x15637dc10` via `0x1450621d0`, called at
  `0x1450bf340` in `0x1450bf290` and `0x1450d5cc9` in `0x1450d59c0`), processed by `0x145058d20` at `0x144fe026b`.
- The old lead "slot 5 is read for voices only; the bus is mixed with 1 at `0x144fec75a`" is corrected: `0x144fec75a`
  is the FIRST `0x14506b950(obj, 0, 1.0)` call in the loop over the other list `0x1472e0720`; the MakeupGain reader
  runs on list `0x1472e0730` entries (active-node runtime objects, including the active bus node's object) and passes
  its result as `arg3` to the second `0x14506b950(obj, 1, f1)` at `0x144fec839` (raw `0x144fec82c..0x144fec839`,
  2026-12-28).

**(b) Stage and formula — PROVEN.**

- Stage: the bus's own mix / output connection target gain (`conn+4` of the 0x118-byte connection records at
  `q[obj+0x40]`), not the node slot-0 gain and not the output/device pass: `0x14502d8b0` returns `xmm0`, the caller
  moves it to `xmm2`, `dl=1`, and calls `0x14506b950` (`0x144fec834..839`). In `0x14506b950`: `xmm6 = arg3`;
  `xmm9 = f[obj+0x10]; mulss xmm9,xmm6` (`0x14506ba63`), stored `[rsp+168]` (`0x14506ba6e`); in the connection loop
  `xmm9 = [rsp+168]` (`0x14506bf75`), `mulss xmm7,xmm9` (`0x14506c11c`), `movss [conn+4],xmm7` (`0x14506c12e`), with
  `[conn]` = old target or 0 and `[conn+0xC]` per flags (`0x14506c119..12e`). `xmm7` already contains the slot 11
  factor `10^(f[node+0xB4]/20)` (`0x14506bafc..0x14506bba0`, cache `node+0x218/+0x214`), factor `[rsp+24h]` from
  `0x145044c30` or 1 (`0x14506bf7f`), and the per-listener 3D/distance gain (`0x145044a10` at `0x14506bc4b`). The mixer
  then multiplies `[conn+0]*[conn+8]` and `[conn+4]*[conn+0xC]` per side (`mulss xmm6,[rdx]` `0x14506e481`,
  `mulss xmm7,[rdx+4]` `0x14506e485` in `0x14506e380`).
- Formula: `dB = f[node+0x264] + f[node+0x9C]` (`0x14502d8be/c6`); if `|dB*0.05| > 37` (|dB| > 740) -> 0; if `dB == 0`
  -> 1; else `lin = 10^(dB/20)` via `2^(x*log2(10))`, `x = dB*0.05` (constants `0.05` `0x14632388c`, `27866352`
  `0x1453a1858`, `1.06535322e9` `0x1453a185c`, cubic `0.325189769`/`0.0208057724`/`0.653043449`
  `0x1453a1840..48`, limits `-37` `0x1453a1868` / `37` `0x1453a1854`, `0x14502d901..0x14502d986`). Then factor = 1
  unless `q[q[obj+0xe8]+0x10] != 0`: `factor = f[r+4]` (times `f[r+0]` if bit `0x20` of `node+0x13A`,
  `0x14502d8e7..fb`); result `lin * factor` is returned and stored `f[obj+0x170] = dB`, `f[obj+0x174] = lin*factor`
  (`0x14502d98a/992`). So it is a dB value added before the mix (linear factor): INGAME `+2 dB` -> `x1.258925`.
- `node+0x264` is the inherited offset copied from source block `+0xCC` by the fold (`0x1450608a4/ab`) and added ONLY
  here (`0x14502d8be/c6`); no plain-code writer of block `+0xCC` was found -> INFERRED 0 for INGAME (value used = its
  own slot 5 = +2 dB).

**UNKNOWN / not checked:** whether the non-type-2 source factory `0x144fca590` (table `0x1472e02c0`) also returns an
object whose `+0x18` is the node (proven only for type-2 path `0x156588e20`); exact per-frame condition that lets
`0x145058d20` process a bus node beyond the state 0/1 and `node+0x2ab` bit checks (`0x145058d60..e21`); meaning of the
two-float factor at `q[source+0x10]` used at `0x14502d8e7..fb`; writer of parameter block `+0xCC/+0xC8..` (none in
plain code).

**Old marks:** §2 MakeupGain paragraph (L818-822) confirmed 2026-12-28 and corrected: the object is the active-node
runtime object of list `0x1472e0730`, not "a voice only". Lines 833-836 / 980-984 ("gain record +0x1C/+0x20", "writer
not followed") WRONG 2026-12-28: `+0x1C/+0x20` at `0x1450657c0` are HPF biquad coefficients (`f[rec+0x1C]=b2`,
`f[rec+0x20]=a1`, `0x145068320..34b`), and MakeupGain is applied through `0x14502d8b0` -> `0x14506b950`. F18 item 5
(L3311-3314) WRONG 2026-12-28: the engine applies the bus make-up gain; `VOLUMES_OF_BUS` should keep MakeupGain.

## What the sound costs in memory (F16, 2026-12-28)

Until v0.0.15 the sound part opened the game a second time, with its own lists of all files (`Game::open` in `rust/sound/src/library.rs`).
Since 02081e0 it takes the game that is open already (`Game::shared`). Both programs ran the same tour (open the object, 20 s, Sound > Play
sounds, 40 s), v0.0.15 as installed and the program built from this state; private memory of the process in MB, one run each:

| | Anno 1800, `heavy_06`: v0.0.15 | now | Anno 117, `theatre_01`: v0.0.15 | now |
|---|---|---|---|---|
| object open, before the sound is turned on | 2,689 | 2,381 | 5,661 | 5,206 |
| 40 s after | 3,109 | 2,470 | 5,993 | 5,361 |
| **the sound alone** | **420** | **89** | **332** | **155** |
| most at one moment while it is read | +690 | +295 | +342 | +174 |

What is left are the banks and the sounds that play. The lower first line comes from other changes since v0.0.15, not from this one. Both
tours went through without a wrong step. NOT measured: more than one run, other objects, several objects with sound one after another.

## How many sounds may play at once (Anno 1800, 2026-12-31)

`rust/sound/src/limits.rs`, asked by `mixer.rs` for each block. Read again in today's Anno1800.exe (confirmed 2026-12-31); job 194 had
the parts, and not that it is decided anew all the time.

- **When.** 0x1449fa290 runs over and over: it takes "silent for now" (bit 0 of voice+0x199) from every voice, then hands each limited group
  to 0x144a03590. That goes through the voices of the group, sorted. A voice that is ending, or is not heard, is not counted. The first
  `most` stay; every one after them ends (0x1449f6ba0), or, if the group lets them wait (bit 1), goes as the sound says (0x1449f64a0): 1 ends, 2 is
  silent until the next time, 0 plays on; 3 is 2 for one that never ends and 1 for any other.
- **Order** (0x144a006a0): the higher rank first; of the same rank the newer one, with bit 0 of the flags the older one.
- **Rank** (0x1449ff220, 0x1449fa8d0): `clamp(P + min(d / R, 1) * A, 0, 100)` with P the property 7 (50 where no bank says it), A the
  property 8 (-10 where none says it) and only with bit 1 of the byte behind the parent, d the distance of the camera and R the last point
  of the curve for loudness by distance. All of it from the nearest node with bit 0 of that byte, else the topmost. The highest rank is
  read at 0x1449fa90a, the two usual ones from the table 0x145e5ccd0.
- **Groups** (0x144a14cc0): each node from the sound up that has a limit, up to one with bit 3, and from the nearest bus up to one with bit 2.
  A limit counts for each object, with bit 2 (node) or of a bus for all together. That a new sound is turned away by a bus does not count:
  0x144a29920 drops that answer; its voices are still judged as above.
- **In the bank**: six bytes before the states of a node: flags, how it goes on, two bytes with the limit (10 bits), the number for "goes as
  the sound says" (4 bits, its own with bit 4 of the flags), one more. Reader 0x144a15270; of a bus 0x144a2afc0.
- Found again by the table 0x144f70520, places 35 (the groups) and 67 (the reader), and by the only caller of 0x144a03590.
- Measured: 7,566 of the 20,896 sounds of all events have a limit. Every tenth such event, five times at once on one object (74 of 737, 3
  seconds each): 55 reached their limit, none went beyond.
- **Not built:** the limit of 512 for all sounds together; limits and ranks that follow a value or a state of the game; that a silent one can
  begin anew or wait where it was (its time goes on here). A container that starts copies of a sound that never ends keeps to one copy
  where no node has a limit.
- **Anno 117:** no limits. Its flags are at the same places, but which voice goes is not known (job 194).

## Job 208 — Anno 117: the sounds of the build mode (2026-12-30, installed `Anno117.exe` raw `about`/`short`/`callers`/`refs`/`bytes`/`code`/`pattern` below `0x1478ed000` + shipped `assets.xml`/`templates.xml`/`properties.xml`/`properties-meta.xml`/`datasets.xml`/`audio_generated.xml`; static only, nothing runtime-run) — PROVEN unless marked


> **Read again by `checks`, 2026-12-30, in today's `Anno117.exe` (the rest; for W38: which action plays which list).**
> - **Confirmed:** the event's number picks the list in the object's own record (`0x14366228b`, 64 cases): 1 `BLD_BuildFail`, 2 `BLD_MoveStart`,
>   3 `BLD_Build`, 4 `BLD_Upgrade`, 5 `BLD_UpgradeFailed`, 14 `BLD_MoveSuccess`, 15 `BLD_Cancel`, 22 / 23 `BLD_StreetWaypointCancel` / `Add`,
>   24 `BLD_Downgrade`, 30 `BLD_Rotate`, 31 `BLD_Copy`, 50 `OBJ_SelfDestroy`, 52 `BLD_BuildNewUnique`, 53 `OBJ_ConnectedToStreet`.
> - **`OBJ_ConnectedToStreet`, found:** `0x143661630` (reached through the table at `0x14574d570`) gets the building's state before and after a
>   change. It plays event 53 on the building when bit 2 of the state's second half was set before and is clear after, and only for the player's
>   own buildings (`0x1436616cb..f6`). So once at each moment the building stops lacking its street, whether the road or the building came last;
>   never again while it stays connected. INFERRED: that this bit means "no street" (from the sound's name; who sets the bit was not read). **[confirmed/refined 2026-12-30 (Job 233): `0x143661630` is `CPropertySoundEmitter` slot 2 of vtable `0x14574d560`; bit `(state+4)&4` goes 1→0; ownership compare `0x1433886e0(obj,0)==i[thread[88]+0x1a0]` is participant/owner id equality (`0x1433886e0` mode0 returns `i[obj+0xc]`), not cursor/tile; sender of event 9 and bit writer UNKNOWN; bit meaning "lacks street" stays INFERRED; see Job 233.]**
>   The same function plays event 0, `OBJ_Select`, when bit 0 of the change's word goes from clear to set (`0x14366168d..98`). **[WRONG (name only), 2026-12-30 (Job 233): event ordinal 0 selects template +0x10 = `OBJ_Active` (SoundEmitter XML reader `0x1428445a0`, tag `OBJ_Active` `0x14565fc78`); `OBJ_Select` is event ordinal 12 (`+0x58`) sent to global path `0x14e20a790` (not `0x14fc95b50`); see Job 233.]**
> - **`BLD_BuildNewUnique`, found:** nobody asks for it by its number. With event 3 **or 4** its list is added BEHIND the ordinary one when the
>   count of that asset's objects for the player (`0x14326ad80`) is 0 (`0x1436635f9..6e7`). INFERRED: that the count is of what stands already.
> - **`BLD_Upgrade`:** also whenever a building's asset is exchanged (`0x143384ec0`: the number is the constant 4, `0x143385064` `C7 45 B4 01 01 04 00`).
> - **Waypoints:** the street tools play 23 at a point set (`0x14354500f` and five more) and 22 when one is taken back (`0x143516120` leads to `0x14f98c5d5`).
> - **Still UNKNOWN:** who asks for 14 `BLD_MoveSuccess`, 24 `BLD_Downgrade`, 31 `BLD_Copy`: none of the readable callers passes them. **[confirmed 2026-12-30 (Job 233): all 36 refs of `0x143661740`, all 20 callers of `0x143515ce0` and dispatcher paths checked — no below-boundary caller passes 14/24/31; variable paths resolve to 4/other events; only 3 protected call sites remain `0x14d552610` (`0x14d5528a9`), `0x14f1be8b0` (`0x14f1be930`), `0x14ff80a70` (`0x14ff80c9c`); see Job 233.]** Playing them
>   at the action their name says is INFERRED and has to be labelled so in our code.
> - Not read again: the numbers of the sounds in the shipped files beyond the counts of `about`; the batch sound's counts.


> **Checks, confirmed 2026-12-30** in today's `Anno117.exe`, each call read: set down plays event 3 unless bit 0 of the flags is set (`0x143151c3e`,
> `0x143151c62`), refused 1 (`0x143505718`, `0x143506624`), turned 30 (`0x1434fd6e5`, `0x1435060a2`), move begun 2 (`0x142fda061`), cancelled 15
> (`0x143509a41`, `0x14315258d`). Not read again: which list stands at which offset, the numbers and names in the shipped files, the UNKNOWN ones.

**Short answer — Anno 117.**

Events are played either on the object's sound component (component 733) through `0x143661740(comp, assetGuid, event)` → dispatcher `0x143662160`, or on a global sound object through `0x143515ce0(kindOrdinal, event, assetGuid, pos, countBuild, countBlueprint, blueprintFlag)` → `0x1436620e0` → play wrapper `0x14e1f4230` (protected, above boundary). `0x143661740` requires `b[comp+0x10] & 8`; it resolves SessionSoundConfig via `[0x14746f648].vt3()` + `0x142a13e90`; plays GUIDs via `0x143661880` → `0x14fc95b50` (protected, ≥0x1478ed000, body UNREAD); event ordinal 12 (`OBJ_Select`) goes to `0x14e20a790(globalSound, guid)` instead. SoundEmitter XML field names use underscores (`ConstructionSounds/BLD_Build`, `BLD_BuildFail`, …), while `SoundEmitterTypes` item names have no underscore (`BLDBuild`, …); the XML reader `0x1428445a0` has sub-readers `0x14282e6f0` (ConstructionSounds start template `+0x70`) and `0x142831e90` (ConstructionStreetSounds start `+0x178`).

| Action | Sound (event ordinal, XML list, template offset) | Trigger (exe, below boundary) | Variants/examples |
|---|---|---|---|
| **Set down** building | event **3** `ConstructionSounds/BLD_Build` (`+0x70`) | `BuildGameObject 0x143150c30` at `0x143151c62` `0x143661740(comp733, assetGuid, 3)` unless flags bit0 (`0x143151c3e`); also `0x1432e9500` at `0x1432e993a` event 3; batch via `0x143515ce0(kind 2, 3, asset, pos, …)` in `0x1435163b0` (`0x1435164e9`; callers `0x144187e40`, `0x144188430`) and `0x14415a410` (`0x14415a6d4`, event 1 or 3) | per asset/template: 375 assets set BLD_Build (65 templates); e.g. Asset 93381 Small Bathhouse → 43690 `evt_ux_3d_construction_building_build_small_tp_start`; 3619 Public Roman Temple → 51717 `…_large_tp_start` (job 195); event sets `sw_building_size` (`0x1901`, 154 actions) — execution order protected UNKNOWN |
| **Refused** placement | event **1** `ConstructionSounds/BLD_BuildFail` (`+0x88`) | `0x143505080` at `0x143505718`: on preview comp 733 when validation mask `i[arg2+4] != 0` (`0x143505683`) and `b[arg3]==0`, after warning text `0x14f93bc00`; called from PlaceObjects `0x143501570` (`0x143501a4e`, `0x143501a6a`); `0x143502da0` → `0x143506260` at `0x143506624` event 1 on comp 733 in quota/link validation path (`0x1435045d5`); batch via `0x143515ce0(2, 1 or 3, asset, pos, …)` in `0x143516190` (`0x1435161fb`, caller `0x14417f290`) and `0x14415a410` (`0x14415a6d4`) | default 43975 `evt_ux_3d_construction_build_fail_start` (WwiseID 1584067163); properties.xml lines 5998-6002; 171 assets / 170 default |
| **Turned** in hand | event **30** `ConstructionSounds/BLD_Rotate` (`+0x148`) | `0x1434fd4d0` slot 28 at `0x1434fd6e5` (after `0x1435174d0` rotation decision, `0x14337e2d0` move, comp733 of preview); `0x143505b00` preview update at `0x1435060a2` when preview object's direction `f[v18+0xa8]` changed (`v33=1`), after `0x14337e2d0`, and `b[arg1+0xd1]==0`; `0x14351b640` finalization at `0x14351dad5` for one matched entry whose state byte `+0x58` differs (`v201>0`) | default 43979 `evt_ux_3d_construction_build_mode_rotate_start` (WwiseID 3325674386); 171 assets / 169 default |
| **Cancel / leave build mode** | event **15** `ConstructionSounds/BLD_Cancel` (`+0xd0`) on global object kind 2 (BuildModeConstruct) | `0x143515ce0(2, 15, assetGuid, pos, 1, 0, 0)`: slot 21 input handler `0x143509800` at `0x143509a41` (after `vt42` false → cancel, then `vt54` leaves mode); `0x143152530` at `0x14315258d` (callers `0x140b14360`, `0x14f9c9400`); polygon tool slot 21 `0x14350cce0` at `0x14350ce53`/`0x14350d04c` | default 43981 `evt_ux_3d_construction_cancel_start` (WwiseID 2385181166); 171 assets / 169 default; UISoundConfig/ConstructionModeEnd is NOT set in 117 shipped UISoundConfig |
| **Copy** (pipette, tool 7) | event ordinal **31** exists: `ConstructionSounds/BLD_Copy` (`+0x160`) | **UNKNOWN trigger**: pipette functions `0x14350be10` (preview `0x143501570(...,1)`, `CPipetteInfo::PlaceObjectsFinal 0x14351e8a0`) contain no sound call; no static caller of `0x143661740`/`0x143515ce0` passes 31 below boundary | default 43982 `evt_ux_3d_construction_copy_start` (WwiseID 2635645579); 171 assets / 169 default (data ready, trigger not found) |
| **Picked up / move start** (multi-object move, tool 14 path) | event **2** `ConstructionSounds/BLD_MoveStart` (`+0xa0`) | `0x142fd9a60` (vtable method, table `0x1456f6180`) at `0x142fda061`: loops objects in list `+0x48`, calls `0x143661740(comp733, assetGuid, 2)` for each, then starts build mode with asset 117653 MultiCopyDummy at `0x142fda07c` (`0x14314d520`) | default 43888 `evt_ux_3d_construction_move_tp_start` (WwiseID 3848772124); 171 assets / 170 default; single-object move pickup not found separately (UNKNOWN) |
| **Move success** | event ordinal **14** `ConstructionSounds/BLD_MoveSuccess` (`+0xb8`) | **UNKNOWN trigger**: no static caller of `0x143661740`/`0x143515ce0` passes 14 below boundary | no global default; per asset/template (367 assets, 69 templates; e.g. Template Multifactory/RecipeFarm Sound 43889); data ready, caller not found |
| **Taken away / demolished** | target mode executes destruction; the object list for event **6** `OBJ_DestroyOrKill` (`+0x28`) exists in dispatcher/reader; batch scripted destroy uses event **50** `OBJ_SelfDestroy` (`+0x40`) | `CTargetModeDemolish::ApplyDestructionRect 0x142fde810` calls no sound helper (queues destroy via `0x142fdfeb0`/`0x142ce4d40`/`0x143382050`/`0x143382190`, job 207); `DestructNextGameTick 0x143381e60` queues command via `0x1511c24c0` (above boundary, UNREAD). Plain callers of 0x143661740: none with 6 or 50; batch command handler `0x14415a790` at `0x14415aa4c` calls `0x143515ce0(3, 50, asset, pos, count, …)` (kind 3 = BuildModeDestruct); command dispatcher `0x143d1ded0` hashes `0x823ed637` (destroy kind 3/event 50) and `0x405a5e5` (build kind 2/event 1 or 3 in `0x14415a410`) | event 6 mapped to `+0x28` (reader tags `OBJ_DestroyOrKill`), trigger UNKNOWN likely in protected code; 50/OBJ_SelfDestroy trigger only batch handler found | **[Job 217, corrected 2026-12-30: single-object event 50 at `0x14337ff3d` via thunk `0x1433838a0` (protected body `0x14f1be8b0` UNKNOWN); multi-target loop-end protected batch call `0x142ff76c0` at `0x142fe05f6` with event 50, averaged position, N−B/B/0; MP event 50 `+0x650`; no DestroySounds; see "Job 217"]**
>
> **Job 213 (117), 2026-12-30:** 117 has no `DestroySounds`; the demolish click (context 2) plays event **50 `OBJ_SelfDestroy`** via `0x14337fdb0` bit5 → `0x14f1be8b0(obj, context==1?6:50, 0)` at `0x14337ff3d` (components 733, StateBits &0x21, session, counter<100), then `0x143661740` → dispatcher `0x143662160` (template `+0x40`) → protected `0x14fc95b50`; multi-object direct path clears bit5. See `ANNO117-OBJECT-CONDITION-BITS.md` "Job 213".
> **[Job 217A, corrected 2026-12-30 below boundary]** Single-object event 50 call is `0x14337ff3d` in `0x14337fdb0` (flags bit5, context 2) to thunk `0x1433838a0` (below boundary, `E9 0B B0 E3 0B` = `jmp 0x14f1be8b0`; body at/above `0x1478ed000` UNKNOWN, so components 733/StateBits &0x21/session counter are INFERRED, not proven). Multi-target direct objects (`n>1`, flags `0x37f90` clear bit5) still trigger a batch call at loop end `0x142fe05f6` → protected `0x142ff76c0` (`jmp 0x14e1f6180`) with event **50**, averaged position, countBuild `N−B`, countBlueprint `B`, flag 0. MP event 50 reads template `+0x650` = `MultiplayerBuildingSounds/BLD_MP_Destroy` (fallback `+0x40` if empty); event 6 is context 1 only; `OBJ_DestroyOrKill` 377 assets + 66 templates today; `BLD_MP_Destroy` 371+64; no `DestroySounds`. See `sound.md` "Job 217".
| **Street/graph waypoint** | event **23** `ConstructionStreetSounds/BLD_StreetWaypointAdd` (`+0x178`); event **22** `BLD_StreetWaypointCancel` (`+0x190`) | `0x143515ce0(kind 4 = BuildModeWaypoint, event 22/23, assetGuid, pos, count, …)`: graph tools `0x143544ee0` (`0x14354500f`), `0x14354cc60` (`0x14354cd7d`), `0x1435540b0` (`0x1435541df`), `0x14355b670` (`0x14355b78d`), `0x143562a90` (`0x143562bad`), `0x14356a1d0` (`0x14356a2ff`) pass 23; `0x14f98c570` at `0x14f98c5d5` passes `(arg5^1)+0x16` = 22/23 (caller `0x143516120`) | defaults 43811 `evt_ux_3d_construction_street_waypoint_add_start` (IsLooping 1; WwiseID 3143769519), 43812 `evt_ux_3d_construction_street_waypoint_remove_start` (WwiseID 1987385264); 168 assets / 167 & 105 default |
| **Upgrade / downgrade** | event **4** `BLD_Upgrade` (`+0xe8`), failed **5** `BLD_UpgradeFailed` (`+0x100`), **24** `BLD_Downgrade` (`+0x130`), **52** `BLD_BuildNewUnique` (`+0x118`) | event 4: `0x143606ce0` (`0x143606df6`), `0x143384ec0` (`0x143385284`, variable `s_92`); event 5: `0x14369fc00` (`0x1436a006c`); events 24 and 52: **no static caller found below boundary (UNKNOWN)** | defaults 43978 `evt_ux_3d_construction_upgrade_tp_start` (3800696127), 43977 `…upgrade_failed_start` (3290067500), 43976 `…downgrade_tp_start` (3302858604), 43980 `…build_new_unique_start` (797393619); 190/171/200/163 assets set the lists **[52 found, 2026-12-30: added behind event 3 or 4 for the first of its kind; 24 stays UNKNOWN; see "Read again"]** |
| **Row/area build** | event 3 per building via `BuildGameObject` plus batch event 3/1 via kind 2 | `0x143515ce0(2, 3 or 1, asset, avgPos, count, …)` in `0x1435163b0` (`0x1435164e9`, callers `0x144187e40`/`0x144188430`) and `0x143516190` (`0x1435161fb`, caller `0x14417f290`); `0x14415a410` (`0x14415a6d4`) event 1/3 by flag | same MultiAction RTPC/switch formula via 0x143515ce0 (job 195) |
| **UI config fields** | `UISoundConfig` 9899003 has `ConstructionModeEnd` `+0x2c`, `BuildModeRotateSound` `+0x38`, `PipettePick` `+0x3c` in reader `0x1428a6520` (properties-meta lines 45685-45705) | shipped UISoundConfig asset (lines 72964-73006) leaves all three unset; properties.xml says `(nothing)` for UISoundConfig; exe built-in defaults not read | data not set; 117 uses SoundEmitter `BLD_Rotate`/`BLD_Cancel` etc. instead of 1800's UISoundConfig fields |

**Variant choice (Anno 117):** same shape as 1800: per asset/template SoundEmitter list (defaults in `properties.xml` lines 5997-6055 give one default Audio for each BLD_* list), plus per-asset overrides (e.g. BLD_Build 43690 small / 51717 large; BLD_MoveSuccess 43889 in templates); batch/global play sets two MultiAction RTPCs (`+0x958`/`+0x95c`) and the blueprint switch via `0x143515ce0` (job 195 formula); the Wwise events themselves set `sw_building_size`, `sw_street_type`, material/environment switches and `st_construction_mode` state by `0x1901`/`0x1204` actions (job 195, data counts re-read today); execution order/lifetime of those actions remains protected UNKNOWN.


**Whole formulas (117).**

7. **117 event → SoundEmitter list** (`0x143662160(out, assetGuid, template, event u16, variant u16)`):
   - if `variant == 0xffff` or `variant == localPlayerId (0x142e0e370 u16)` → single-player switch; else if session invalid/0/8 or `event-2 > 48` → single-player switch; else MP switch (`event-2` cases: 0(event2)→+0x6a0? code target `0x1436623e3`; 1(3)→+0x5f0; 2(4)→+0x650; 12(14)→+0x638; 18(20)→+0x668; 22(24)→+0x6a0; 34(36)→+0x6b8; 48(50)→+0x6a0; other → single table) — exact offsets at 0x14366222b..42e; MP result checked before single table (`if out non-empty goto end` at 0x143662270). **[Job 217A, WRONG, 2026-12-30: dispatcher `0x143662160` has 4 args (out, assetGuid, template, event), no `variant` argument; the value is `w[q[q:thread[88]]+0x198]`; invalid session (0/8) with non-0xffff returns EMPTY, not single; MP offsets raw today: event 2→+0x608 (BLD_MP_MoveStart), 3→+0x5f0 (BLD_MP_Build), 4→+0x638 (BLD_MP_Upgrade), 14→+0x620 (BLD_MP_MoveSuccess), 20→+0x668 (BLD_MP_RuinRepaired), 24→+0x680 (BLD_MP_Downgrade), 50→+0x650 (BLD_MP_Destroy; +0x6a0 is OBJ_DamageStage_01); MP event 50 empty falls back to single +0x40; event 6 has no MP branch; see "Job 217"]**
   - single-player switch (`0x14366228b`, event 0..64; offsets from template base): build-relevant: `1→+0x88; 2→+0xa0; 3→+0x70; 4→+0xe8; 5→+0x100; 6→+0x28; 14→+0xb8; 15→+0xd0; 22→+0x190; 23→+0x178; 24→+0x130; 30→+0x148; 31→+0x160; 50→+0x40; 52→+0x118`; full table: `0 +0x10; 7 +0x1a8; 8 +0x470; 9 +0x488; 10 +0x4a0; 11 +0x4b8; 12 +0x58; 13 +0x4d0; 16 +0x4e8; 17 +0x500; 18 +0x518; 19 +0x560; 20 +0x5a8; 21 +0x548; 25 +0x2b0; 26 +0x238; 27 +0x298; 28 +0x250; 29 +0x5c0; 32 +0x1c0; 33 +0x220; 34 +0x268; 35 +0x280; 36 +0x2c8; 37 +0x2f8; 38 +0x310; 40 +0x340; 42 +0x358; 43 +0x388; 44 +0x1d8; 45 +0x1f0; 46 +0x208; 47 +0x328; 48 +0x3a0; 49 +0x370; 51 +0x590; 53 +0x5d8; 54 +0x3c0; 55 +0x3d8; 56 +0x3f8; 57 +0x410; 58 +0x428; 59 +0x440; 60 +0x6a0; 61 +0x6b8; 62 +0x458; 63 +0x578; 64 +0x530`; events 39, 41 and >64 fallback `0x1436635f9`.
8. **117 object play** (`0x143661740(comp, assetGuid, event)`): `if (b[comp+0x10] & 8) == 0 return`; `tmpl = 0x142a13e90([0x14746f648].vt3())`; `vec = dispatcher(assetGuid, tmpl, event, 0xffff)`; for each GUID `g`: if `event == 12` → `0x14e20a790(globalSound, g)` else `0x143661880(comp, g)` → `0x14fc95b50(comp, g)` (protected, above 0x1478ed000). **[Job 217A, corrected 2026-12-30: `0x143661740` calls `0x143662160(&out, assetGuid, template, event)` as 4 args (no `0xffff` variant arg); comp gate `b[comp+0x10]&8` confirmed; `0x143661880` thunk to protected `0x14fc95b50`; see "Job 217"]**
9. **117 global batch** (`0x143515ce0(kind k, event e, assetGuid a, pos p, countBuild cb, countBlueprint cbp, blueprintFlag bf)`): `obj = (k <= 17) ? q[0x145658be0 + 8*k] : defaultObj` (item ordinal table); RTPCs on `obj`: `WwiseID(SessionSoundConfig+0x958) += f32(cb)`, `WwiseID(+0x95c) += f32(cbp)` via `0x1445a4ee0`; blueprint switch `choice = bf != 0 ? BlueprintSwitchChoice : (cbp <= 0 ? BlueprintOffSwitchChoice : (cb <= 0 ? BlueprintSwitchChoice : BlueprintMixedSwitchChoice))` via `0x14e2024a0(engine, i[cfg+0x38], choice, obj)`; material switches `p0=0x1432603e0(session+0xd0, pos, 0)`, `p1=0x1432603e0(...,1)`, SetSwitch groups `+0x60` / `+0x5f8` choices `+0x64+28*p` / `+0x7c+28*p` on `obj`; event list `0x1436620e0(out, a, e)`; play each GUID by `0x14e1f4230` (protected, body not read). (job 195 confirmed/re-read; option lines read again today.)

**Address / byte table — Anno 117 (what code does · viewer today · finds again).** All addresses below `0x1478ed000`; protected bodies not read.

| Address · bytes / key | What code does in the engine | Viewer today | Finds again |
|---|---|---|---|
| `0x143662160` (switch `0x143662229` MP, `0x14366228b` single; 5888 B) | SoundEmitter dispatcher: (out, assetGuid, template, event u16, variant u16) → template list offsets by event item ordinal; MP lists first for some events | not used | switches in `0x143662160`; offsets in table above |
| `0x143661740` (`0x14366175d f6 41 10 08`; `0x143661794` call dispatcher; `0x1436617dd` event 12 → `0x142ff9240`→`0x14e20a790`; `0x1436617f9` `0x143661880`) | Play SoundEmitter event on component: requires `b[comp+0x10]&8`, resolves SessionSoundConfig `0x142a13e90([0x14746f648].vt3())`; event 12 on global sound, others to `0x143661880`→`0x14fc95b50` (protected) | not used | bit test `f6 41 10 08`; call dispatcher; call `0x143661880` |
| `0x143661880` → `0x14fc95b50` (protected ≥ boundary) | Thin forwarder to protected playback wrapper (body not read) | not used | call bytes `E8 82 00 00 00` at `0x1436617f9` |
| `0x143661ef0` (`0x143662160` at `0x143661f29`) | Returns first Audio GUID of an event for a component owner (used by target-mode/unit paths; events 25..35 map to UnitSounds/ShipUnitSounds in this exe — not build mode) | not used | call dispatcher; callers list |
| `0x1436620e0` (`0x14366212a` call) | Resolve event GUID list by asset GUID + event (global/batch path) | not used | caller `0x143515ce0` (`0x14351602c`), `0x142ff7870` |
| `0x1428445a0` (`ConstructionSounds` `v39+0x70`; `ConstructionStreetSounds` `v39+0x178`; sub-readers `0x14282e6f0`, `0x142831e90`) | SoundEmitter XML reader: ConstructionSounds (`+0x70..+0x178`): BLD_Build +0, BLD_BuildFail +0x18, BLD_MoveStart +0x30, BLD_MoveSuccess +0x48, BLD_Cancel +0x60, BLD_Upgrade +0x78, BLD_UpgradeFailed +0x90, BLD_BuildNewUnique +0xa8, BLD_Downgrade +0xc0, BLD_Rotate +0xd8, BLD_Copy +0xf0; Street (`+0x178`): BLD_StreetWaypointAdd +0, BLD_StreetWaypointCancel +0x18 | not used | tag strings `0x14565fc20`/`0x14565fbe0`; sub-reader call at `0x1428454f8`/`0x14284559b` |
| `0x1428a6520` (`ConstructionModeEnd +0x2c`, `BuildModeRotateSound +0x38`, `PipettePick +0x3c`; tags at `0x1428a66c3`/`0x1428a673e`/`0x1428a6767`) | UISoundConfig XML reader (asset 9899003); shipped asset leaves these three unset | not used | tag strings `0x145665820`/`0x145665808`/`0x1456657d0`; offsets |
| `0x143515ce0` (object table `0x145658be0` at `0x143515e22`; RTPCs `0x143515e6b`/`0x143515ea1`; switch `0x143515eee`; material switch `0x143515f48`/`0x143515f75`; events `0x14351602c`; call `0x14e1f4230` protected) | Global/batch pre-play: kind ordinal → global sound object, RTPCs `+0x958/+0x95c`, blueprint switch group `+0x38` (choices 200781/200782/200917), material switches, plays event list via `0x1436620e0` | not used | arg order `(kind, event, assetGuid, pos, countBuild, countBlueprint, blueprintFlag)`; job 195 + re-read options |
| `0x143150c30` (`0x143151c62` call event 3; `0x143151c3e` flags bit0 test) | BuildGameObject: places object, plays event 3 `BLD_Build` on comp 733 unless flags bit0 | not used (shows' planned.rs What::Built only) | immediate 3; call `0x143661740`; job 181/182 |
| `0x1432e9500` (`0x1432e993a` event 3) | Other `BuildSuccessful` path (district/quest) tells event 3 | not used | call event 3 |
| `0x143606ce0` (`0x143606df6` event 4) / `0x143384ec0` (`0x143385284` event s_92) / `0x14369fc00` (`0x1436a006c` event 5) | Upgrade / plan make-real plays event 4 `BLD_Upgrade`; upgrade rect plays event 5 `BLD_UpgradeFailed` | not used | immediates 4, 5; job 182 |
| `0x1434fd4d0` (slot 28, call `0x1434fd6e5` event 30) | Turn action: `0x1435174d0` rotation decision, `0x14337e2d0` move, then event 30 `BLD_Rotate` on preview comp 733 | not used (`plot.rs:606` turns own) | vtable slot 28 `0x145740910+0xe0`; immediate 30 at call |
| `0x143505b00` (`0x1435060a2` event 30; `0x14350608a` comp 733; `0x14350607a` `b[arg1+0xd1]`) | Preview object create/update: when direction `f[v18+0xa8]` changed (`v33=1`) and object moved, plays event 30 `BLD_Rotate` unless `b[tool+0xd1]` | not used | call event 30; condition lines `0x14350600f..0a2` |
| `0x14351b640` (`0x14351dad5` event 30; loop `0x14351da20`) | Placement finalization: loops ghost records; for a matched entry with state byte `+0x58` differing and comp 733 handle, plays event 30 `BLD_Rotate` | not used | call site; job 182 finalization |
| `0x143501570` (`0x143501a4e`/`0x143501a6a` call `0x143505080`; `0x143501a12` call `0x143502da0`) | `CBuildModeObject::PlaceObjects`: ghost record, owner, quota, validation; called from slot 11 tick (`0x1434fc110` `0x1434fc3fe`, arg3=1) and slot 21 input (`0x143509800` `0x143509904`, arg3=0) and pipette (`0x14350be10` `0x14350bedb`, arg3=1) | not used | call sites; job 167/172 |
| `0x143505080` (`0x143505718` event 1; `0x143505683` mask test; `0x14350569c` warning `0x14f93bc00`) | Placement validation path A: when mask `i[arg2+4]!=0` and `b[arg3]==0` plays event 1 `BLD_BuildFail` on preview comp 733 | not used | call event 1; mask test |
| `0x143506260` (`0x143506624` event 1; caller `0x143502da0` at `0x1435045d5`) | Placement validation path B (quota/link): plays event 1 `BLD_BuildFail` on comp 733 in fail branch | not used | call event 1; call from `0x143502da0` |
| `0x143509800` (`0x143509a41` `0x143515ce0(2,15,asset,pos,1,0,0)`; `0x143509a4c` `vt54`) | CBuildModeObject slot 21 input: on cancel/right action (after `vt42` false) plays `BLD_Cancel` on global kind 2, leaves build mode | not used | vtable slot 21 `0x145740910+0xa8`; immediate 15 at call |
| `0x143152530` (`0x14315258d` `0x143515ce0(2,15,asset,pos,1,0,0)`) / `0x14350cce0` (`0x14350ce53`, `0x14350d04c`) | Other cancel/end paths (tool end; polygon tool slot 21) play event 15 `BLD_Cancel` on kind 2 | not used | call sites; immediates 2,15 |
| `0x14350be10` (pipette preview `0x143501570(...,1)` at `0x14350bedb`; `0x14351e8a0` final at `0x14350bf0d`; `0x142d1be60(r3,14)` at `0x14350bf4b`) / `0x14351e8a0` | Copy tool 7 (pipette): preview + CPipetteInfo final; no sound helper call found | not used | job 171/207 |
| `0x142fd9a60` (table `0x1456f6180`; `0x142fda061` event 2; `0x142fda07c` starts build mode 117653) | Multi-object move/pick-up path: loops selected objects (`+0x48` list), plays event 2 `BLD_MoveStart` on each comp 733, starts build mode with 117653 MultiCopyDummy | not used | call event 2; `117653` stored at `0x142fda074`; `about 117653` |
| `0x142fde810` (no `0x143661740`/`0x143515ce0` call) / `0x143381e60` (calls protected `0x1511c24c0` at `0x143381f22`) | Target mode Demolish queues destruction; DestructNextGameTick queues command in protected code; no plain sound call for event 6 found | not used | job 207; call `0x1511c24c0` |
| `0x14415a790` (`0x14415aa4c` `0x143515ce0(3, 50, asset, pos, count, …)`; caller `0x143d1ded0` hash `0x823ed637`) / `0x14415a410` (`0x14415a6d4` `0x143515ce0(2, 1 or 3, …)`; hash `0x405a5e5`) | Command-handler batch sounds: kind 3 (BuildModeDestruct) event 50 `OBJ_SelfDestroy`; kind 2 event 1/3 build fail/build with MultiAction counts | not used | command hash `cmp eax, 823ED637h` / `405A5E5h` in `0x143d1ded0`; calls |
| `0x143516190` (`0x1435161fb` `0x143515ce0(2, arg6*2+1, asset, pos, …)`; caller `0x14417f290`) / `0x1435163b0` (`0x1435164e9` `0x143515ce0(2, 3, asset, avgPos, count, 0, 0)`; callers `0x144187e40`, `0x144188430`) | Batch build sound helpers (event 1/3 / event 3 with averaged position and MultiAction counts) | not used | imm `u8(arg6)*2+1`; calls |
| `0x14f98c570` (`0x14f98c5d5` `0x143515ce0(4, (arg5^1)+0x16, asset, pos, …)`; caller `0x143516120`) and graph tools `0x143544ee0` (`0x14354500f`), `0x14354cc60` (`0x14354cd7d`), `0x1435540b0` (`0x1435541df`), `0x14355b670` (`0x14355b78d`), `0x143562a90` (`0x143562bad`), `0x14356a1d0` (`0x14356a2ff`) | Street/graph waypoint sounds: kind 4 (BuildModeWaypoint), events 23 add (24? no: kind 4 event 23) and 22 cancel via `0x14f98c570` | not used | immediate 4 and 0x16/0x17; call sites |
| `0x143d1ded0` (cmp hashes `0x823ed637`, `0x405a5e5`) | Command dispatcher that calls `0x14415a790`/`0x14415a410`/`0x14415b5f0`/`0x14415ae60` | not used | hash comparisons in `0x143d1ded0` |
| `0x14e1f4230` (protected ≥ boundary) / `0x14fc95b50` (protected) | Playback wrappers for global/asset event and object component event; bodies not read | not used | call sites `0x14351602c` region / `0x143661880` |

**Shipped-data checks — Anno 117.**

- `properties.xml` SoundEmitter defaults (lines 5997-6055): `BLD_BuildFail` 43975 `evt_ux_3d_construction_build_fail_start` (WwiseID 1584067163); `BLD_MoveStart` 43888 `evt_ux_3d_construction_move_tp_start` (3848772124); `BLD_Cancel` 43981 `evt_ux_3d_construction_cancel_start` (2385181166); `BLD_Upgrade` 43978 `evt_ux_3d_construction_upgrade_tp_start` (3800696127); `BLD_UpgradeFailed` 43977 `evt_ux_3d_construction_upgrade_failed_start` (3290067500); `BLD_BuildNewUnique` 43980 `evt_ux_3d_construction_build_new_unique_start` (797393619); `BLD_Downgrade` 43976 `evt_ux_3d_construction_downgrade_tp_start` (3302858604); `BLD_Rotate` 43979 `evt_ux_3d_construction_build_mode_rotate_start` (3325674386); `BLD_Copy` 43982 `evt_ux_3d_construction_copy_start` (2635645579); `BLD_StreetWaypointAdd` 43811 `evt_ux_3d_construction_street_waypoint_add_start` (IsLooping 1, 3143769519); `BLD_StreetWaypointCancel` 43812 `evt_ux_3d_construction_street_waypoint_remove_start` (1987385264). `BLD_Build` and `BLD_MoveSuccess` have no global default (per asset/template).
- `assets.xml` element counts / examples: `BLD_Build` 375 assets (65 templates; 43690 in Production/Production Area, 51717 in Monument/PublicServiceBuilding; asset 93381 Small Bathhouse 43690; 3619 temple 51717; audio names in `audio_generated.xml` e.g. `evt_ux_3d_construction_building_build_large_tp_start` line 74662); `BLD_BuildFail` 171 (170 default 43975); `BLD_MoveStart` 171 (170 default 43888); `BLD_MoveSuccess` 367 assets (69 templates; e.g. Template Multifactory/RecipeFarm Sound 43889); `BLD_Cancel` 171 (169 default 43981); `BLD_Copy` 171 (169 default 43982); `BLD_Rotate` 171 (169 default 43979); `BLD_Downgrade` 200 (161 default 43976 + others e.g. 51785/83266/83267); `BLD_Upgrade` 190 (159 Sound 43978); `BLD_UpgradeFailed` 171 (169 default 43977); `BLD_BuildNewUnique` 163 (150 default 43980; others 81075-81081); `BLD_StreetWaypointAdd` 168 (167 default 43811); `BLD_StreetWaypointCancel` 168 (105 default 43812, 62 Sound 43811). `Datasets.xml` `SoundEmitterTypes` item list (lines 10248-10460) supplies the ordinals; `GlobalSoundGameObjects` (lines 9563-9641) item order gives 2 BuildModeConstruct, 3 BuildModeDestruct, 4 BuildModeWaypoint, 14 MultiAction (their `<Id>` are 2/15/16/12). **[Job 217B, confirmed/corrected 2026-12-30: `SoundEmitterTypes` items are lines 10250-10514 (65 items 0..64; 10248 is Name line; ordinal 50 `OBJSelfDestroy` at L10455 `<Id>` 57, ordinal 6 `OBJDestroyOrKill` at L10276 `<Id>` 6); `GlobalSoundGameObjects` lines 9567-9641; `OBJ_SelfDestroy` raw tags 397 assets (395 list + 2 self-closing; 393 non-empty, 404 Sound items, 31 distinct Audio) + 64 templates; `BLD_MP_Destroy` 371+64 (32 Audio); see "Job 217" 217B]**
- `UISoundConfig` asset 9899003 (117 assets.xml 72965-73006): only `UITransitions`, `MouseOverUI`, `SuppressDuringTransitions`, `Ui3DModel`, `InputDeviceGroup`, `InputDeviceConfig`; `ConstructionModeEnd`, `BuildModeRotateSound`, `PipettePick` are defined in `properties-meta.xml` 45685-45705 and read by `0x1428a6520` into `+0x2c/+0x38/+0x3c` but have no shipped value (default 0 in settings; built-in exe defaults not read). `SessionSoundConfig` 9899004 multi-action fields: job 195 confirmed `+0x958` 32807, `+0x95c` 32808 (117 offsets; names MultiActionBuildingCountRTPC / MultiActionBlueprintCountRTPC; assets 200918/200919 in 1800; same asset ids in 117 data per job195). **[Job 217B, WRONG for 117 asset ids, 2026-12-30: in 117 the values are GameParameter assets **32807** `gp_ui_place_count_bld` (WwiseID 184748290, audio_generated L652293) and **32808** `gp_ui_place_count_blueprint` (WwiseID 2955325537, L652306); 200918/200919 are 1800 only; added 117 `SessionSoundConfig/DestructRectFallback` 43975 (assets.xml L73951, properties-meta L44315, reader `0x142810a20` stores +0x928; consumer below boundary UNKNOWN); see "Job 217" 217B]**

**Old-doc marks (placed in old docs, 2026-12-30).**

- `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md:1020` (was 1019): “Its sounds: `BLDBuild`, `BLDBuildFail`, `BLDBuildModeRotate`, `BLDCancel`, `BLDCopy`, `BLDMoveStart`, `BLDMoveSuccess`, `BLDUpgrade`, `BLDDowngrade`, `BLDStreetWaypointAdd` and more” — **names confirmed, id rule corrected, 2026-12-30**: they are `SoundEmitterTypes` item names; the exe uses the 0-based item ordinal, not the `<Id>` (BLDCancel ordinal 15 vs Id 16; BLDBuildModeRotate 30 vs 34; BLDCopy 31 vs 35; BLDDowngrade 24 vs 28; BLDStreetWaypointAdd 23 vs 27; BLDMoveSuccess 14 vs 15); XML fields are `ConstructionSounds/BLD_Build`, `BLD_BuildFail`, `BLD_MoveStart`, `BLD_MoveSuccess`, `BLD_Cancel`, `BLD_Upgrade`, `BLD_UpgradeFailed`, `BLD_BuildNewUnique`, `BLD_Downgrade`, `BLD_Rotate`, `BLD_Copy`, `ConstructionStreetSounds/BLD_StreetWaypointAdd`, `BLD_StreetWaypointCancel` (no field named `BLDBuildModeRotate`; the field is `BLD_Rotate`). `BLD_MoveSuccess`, `BLD_Copy`, `BLD_Downgrade`, `BLD_BuildNewUnique` have defaults in data but no plain-code trigger below boundary found (UNKNOWN).
- `docs/shared/fixes/sound.md:2778`: “INFERRED by its name that it tells 6, `OBJ_DestroyOrKill` (+0x28): who tells 6 and 50 (`OBJ_SelfDestroy`) stands only in protected code, UNKNOWN” — **confirmed event mapping, trigger still UNKNOWN, 2026-12-30**: 117 dispatcher event 6 → template `+0x28`, reader tag `OBJ_DestroyOrKill` (ordinal 6); event 50 → `+0x40` `OBJ_SelfDestroy`; no plain caller of `0x143661740` with 6; batch command handler `0x14415a790` calls `0x143515ce0(3, 50, …)` at `0x14415aa4c`; `DestructNextGameTick 0x143381e60` queues into protected `0x1511c24c0`.
- `docs/shared/fixes/sound.md:2775-2776`: 1800 event 3 (`0x1408c5323`), event 4 (`0x140c1bac4`); 117 event 3 (`0x143151c62`), event 4 (`0x143606df6`, `0x143385284`) — **confirmed 2026-12-30**; additions: 117 `0x143151c62` gated by flags bit0 (`0x143151c3e`), 1800 event 3 extra `BuildSuccessfulUnique` only Dockland-Main 601470; 117 event 4 also from `0x143384ec0`.
- `docs/shared/fixes/animation-and-feedback.md:2547,2565` (job 195, `0x143515ce0` / global object table): **table order confirmed 2026-12-30** (`2=BuildModeConstruct, 3=BuildModeDestruct, 4=BuildModeWaypoint, …, 14=MultiAction`), with the addition that the table index is the **0-based item ordinal** of `GlobalSoundGameObjects` (the dataset `<Id>` of BuildModeDestruct is 15, BuildModeWaypoint 16, MultiAction 12 — not the index passed by callers); `0x143515ce0` argument order confirmed `(kindOrdinal, eventId, assetGuid, pos, countBuild, countBlueprint, blueprintFlag)` (`0x1436620e0(out, assetGuid, eventId)`).

**Viewer differences (read-only; not edited).**

- `rust/app/src/desk/plot.rs:58` (`HOW` text), `:565 takes_look`, `:606 turns`, `:627 lays`, `:707 takes`, `:716 does`: the build mode changes only plot state; no sound is asked for turn, place, refusal, copy, move, demolish or leave. No `anno_sound` import in `plot.rs`.
- `rust/sound/src/happens.rs:17-60` (`What` enum): only `Built`, `Upgraded`, `Ruined`, `Shot`, `Explodes`, `Burns`, `Shakes`, `Erupts`, `Moves`, `Plays`, … — no `BuildFailed`, `BuildMoveStart/Success/End`, `BuildDowngrade`, `Rotate`, `Cancel`, `Copy`.
- `rust/sound/src/rules_1800.rs:417-424`: `What::Built` → `constructionsounds/buildsuccessful`; `What::Upgraded` → `constructionsounds/buildupgrade`; `What::Ruined|Shot` → `buildingruined` / `destroysounds`; no `BuildFailed`/`BuildMove*`/`BuildDowngrade`/rotate/cancel/copy/waypoint. Comment line 8 says what is destroyed `0x140c14650` plays `DestroySounds` once (confirmed 2026-12-30).
- `rust/sound/src/rules_117.rs:477-483`: `What::Built` → `constructionsounds/bld_build`; `Upgraded` → `constructionsounds/bld_upgrade`; `Ruined|Shot` → ruin/destroy list `obj_destroyorkill` (comment line 10 references 0x14337e560); no BLD_BuildFail/BLD_Cancel/BLD_Rotate/BLD_Copy/BLD_Move*.
- `rust/app/src/planned.rs:97-100` and `:360 sounds()`: plays only `What::Built` / `What::Upgraded` for shows' plan stages. `rust/app/src/show.rs:78,829,904`: shows ask `What::Built`/`Lands`/`Knocks` etc.; nothing asks build-mode events. `rust/sound/src/library.rs:268-340`: `list_for`/`happens` only know those `What` values.
- `docs/shared/plans/work-lists.md:98`: S24 “setting a building down feels heavy” is still `[>]`; the game sounds of S24 are the ones above (`BuildSuccessful` event 3, `BuildMoveSuccess` 17, batch MultiAction).

**UNKNOWN / not read.**

- Anno 117: triggers for `BLD_MoveSuccess` (14), `BLD_Copy` (31), `BLD_Downgrade` (24), `BLD_BuildNewUnique` (52), `OBJ_DestroyOrKill` (6) below boundary NOT FOUND (likely in protected code ≥ `0x1478ed000` or dynamic handlers not reached); **[Job 233 2026-12-30 confirmed for 14/24/31: none below boundary; only protected callers `0x14d552610`, `0x14f1be8b0`, `0x14ff80a70` remain; 52 out of shrunk scope not re-read; see Job 233.]** protected bodies `0x14fc95b50`, `0x14e1f4230`, `0x1511c24c0`, `0x15221c0f0`, `0x1521ffec0` not read; UISoundConfig 9899003 `BuildModeRotateSound`/`PipettePick`/`ConstructionModeEnd` built-in exe defaults not read, data unset; `0x14350be10`/`0x14351e8a0` copy pick-up has no sound call (maybe protected caller `0x14fa5c380`/`0x14357e810`); single-object MoveBuilding pick-up not found (only multi-move `0x142fd9a60` event 2); `0x14351b640` event 30 trigger condition exact state byte semantics not decoded further; execution order/lifetime of `0x1901` switches and `0x1204` states in Wwise events protected UNKNOWN (job 195).
- Both: variants chosen by Wwise switch containers inside banks not decoded here; no sound played during our work; no picture.

## Job 208 — Anno 1800: the sounds of the build mode (2026-12-30, installed `Anno1800.exe` raw `about`/`short`/`callers`/`refs`/`bytes`/`code`/`pattern` + shipped `assets.xml`/`templates.xml`/`properties.xml`/`datasets.xml`; static only, nothing runtime-run) — PROVEN unless marked


> **Read again by `checks`, 2026-12-30, in today's `Anno1800.exe` (the rest; for W38: which action plays which list).**
> - **Confirmed:** the event's number picks the list (`0x140db9ac6`, all 28 cases and offsets as written below), the readers that fill them
>   (`0x1420dd2ce` at `+0x58`, `0x1420dd34d` at `+0x130`, each list 0x18 bytes on), another player's lists (`0x140db9883`).
> - **Leaving the build mode** (`0x140b42fd0`): `UISoundConfig/ConstructionModeEnd` (`+0x2bc`), only when something was in hand and nothing
>   follows, and not in the second way of playing (`[0x140401a70()+0x10] == 1`). **Turning:** `+0x33c` (`0x14211c43e`). Both on the interface, not in the world.
> - **Copying:** `SessionSoundConfig/PipettePick` (`+0x24`) after a building was picked (`0x140282670`), after an area was (`0x140283436`), and
>   when a stamp was made (`0x14028248f`).
> - **Street:** 26 `BuildAddWaypoint` at the press that begins the street and at each Shift click; 25 `BuildCancelWaypoint` at a right click
>   that takes a piece back or gives the street up (`0x140b4056a`), and none when that click leaves the tool. The shipped description says the
>   same ("once in the very beginning and then whenever the player adds a waypoint"). No shipped asset fills `BuildCancelWaypoint`: it is silent
>   in the game as shipped. `SessionSoundConfig/StreetIntermediateSuccess` and `...Cancel` (`+0x10`, `+0x14`) are empty in the shipped files too.
> - **`BuildSuccessfulUnique`:** its shipped description settles what was open: "Will be triggered at the same time as the BuildSuccessful sound
>   but only once per Savegame"; the exe adds the list behind the ordinary one when the count `0x140c57470` is 0 (`0x140dba380..408`). Only
>   asset 601470 (Dockland) has one.
> - **In the program since 2026-12-30 (`files`; read again before it was built, all as above):** `sound/src/happens.rs` has a name for each moment
>   (refused, move begun, moved, given back, turned, copied, left, way begun, way given up, selected). `rules_1800.rs` and `rules_117.rs` say
>   which list each plays; the three sounds of Anno 1800 that belong to no object (leaving, turning, copying) are read from the two assets
>   that are named here. A moment for which a game has no list is silent. In Anno 117 `BLD_MoveSuccess` and `BLD_Copy` are played by what their name
>   says (INFERRED: who asks for them was not found).
> - **Upgrade** 4 (`0x140c1bac4`), **failed** 5 (`0x140c1b2c3`, `0x140c1b39f`, `0x14027bf57`), **downgrade** 27 as a batch sound (`0x140c1c33c`): the calls are confirmed.
> - Not read again: which numbers the shipped files name beyond those here, the tree brush, the batch sound's counts and switch.


> **Checks, confirmed 2026-12-30** in today's `Anno1800.exe`, each call read: set down plays event 3 of the building's own list unless bit 0 of the
> flags is set (`0x1408c52fc`, `0x1408c5323`), refused 1 (`0x140b2f0d9`, `0x140b304dd`), move begun 2 (`0x140b2ae72`), given back 18 (`0x140b2a78b`), moved 17
> (`0x140c1793f`); turned: the one sound at `[+0x33c]` of asset 9899003 (`0x140b42b6d..9a`), with no other condition. Not read again: which list
> stands at which offset, the numbers and names in the shipped files, the row.

**Short answer — Anno 1800.**

All build-mode one-shot sounds come from `SoundEmitter` lists of the asset in hand / placed (read by `0x1420dc520`, sub-reader `0x1420d2070` for `ConstructionSounds`, `0x1420d4630` for `ConstructionStreetSounds`), selected by the event ordinal in dispatcher `0x140db97c0`, plus three global config fields (`UISoundConfig` 9899003 read by `0x14211bee0`, `SessionSoundConfig` 9899004 read by `0x1420baa60`). A list can hold several Audio GUIDs (played in order); the asset/template XML decides which list is non-empty (no size/kind/region branch in the exe trigger functions).

| Action | Sound (event ordinal, XML list, template offset) | Trigger (exe) | Variants/examples |
|---|---|---|---|
| Picked up for **copy** (pipette) | `SessionSoundConfig/PipettePick` = Audio **9818392** `wwe_sfx_aui_pipette` (WwiseID 872042374), not a SoundEmitter list | `0x140281d40` at `0x14028269a` (single pipette) and stamp create success at `0x14028248f`; `0x140282ae0` at `0x140283436` (multi-cell pipette); helper `0x14076eb50` → SessionSoundConfig, `i[+0x24]`; played via `0x14076b0f0(…,0,0,0)` on global sound object 0 (`GUISound`) | always the single global sound; no per-asset choice |
| **Turned** (quarter, street/rail rotate) | `UISoundConfig/BuildModeRotateSound` = Audio **214788** `wwe_sfx_aui_check` (WwiseID 661454347; same audio as `GeneralUiSounds/CheckboxCheck`) | `0x140b42b40()` reads asset 9899003 → `0x142024190` + `+0x33c`, plays on `GUISound` (index 0); called at entry (unconditionally) of `0x14f4e8160` (slot 18, `0x14f4e8179`), street rotate `0x140b37b90` (`0x140b37b9f`), rail/other rotate `0x140b3af70` (`0x140b3af7f`) | no condition on angle/steps; 2D |
| **Next look** | none found | slot 19 `0x140b2b050`: no sound call | — |
| **Set down** (single building/module/plan) | event **3** `SoundEmitter/ConstructionSounds/BuildSuccessful` (`+0x58`), default Audio **9818759** `wwe_sfx_aui_bld_place` (WwiseID 40107473; also `SimpleEventSounds/ObjectBuilt`) | `BuildGameObject 0x1408c3e30` at `0x1408c5323`: `0x140db8630(comp665, 3, variant)` unless flags bit 0 (`0x1408c531c` region; job 181 confirmed); other callers: `0x140b0b6f6`, `0x140b442f7` | per asset list: 567 assets and 34 templates set `BuildSuccessful`; event 3 special path (`0x140dba37b`) also appends `BuildSuccessfulUnique` (`+0x100`) when check `0x140c57470` returns 0 — only asset 601470 Dockland-Main has it: Audio 269580 `wwe_sfx_bld_palace_built_music_event` |
| **Refused** invalid placement | event **1** `ConstructionSounds/BuildFailed` (`+0x70`; no default in properties.xml) | `0x140b2e770` at `0x140b2f0d9` when refusal mask ≠ 0 (on preview/commit; also popup `0x1403d53b0`); `0x140b30390` at `0x140b304dd` when module quota `0x14108e400` returns 0; `0x140b44350` at `0x140b443d4` per module handle when arg2≠0 before destroy | 408 assets / 105 templates set it; played on the ghost/module object's comp 665 (its own asset list). Batch helper `0x140b42d50` computes event `2*u8(arg4)+1` (0→1 fail, 1→3 success) at averaged position on global object 2 (`BuildModeStreet`). |
| **Pulled as a row/area** | event **3** `BuildSuccessful` (.cfg of each cell via `0x140b30390` → `BuildGameObject`), plus one batch event **3** with MultiAction RTPCs/switch | ghost tick `0x140b2d460` at `0x140b2e3c8`: when ghost count > 1 posts `0x14076b270(tool, assetGuid, 3)` (command `0xff6f2815`/`0xb826350e`, handler `0x14152f710` → `0x14076b630`); play-button? every ghost also builds `0x140b30390` at `0x140b2e118` → event 3 per building | batch choice formula below: counts 200918/200919, blueprint switch group 200783 (choices 200781/200782/200917) on global object 12 `MultiAction`, position = ground point |
| **Move begun / ended** | event **2** `ConstructionSounds/BuildMoveStart` (`+0x88`), event **18** `ConstructionSounds/BuildMoveEnd` (`+0xb8`) | slot 24 `0x140b2a630` ("takes over a standing building"): old hand ghosts get event 18 at `0x140b2a78b`; after adding the new hand objects, event 2 at `0x140b2ae72` | 415 / 297 assets (102 templates each) | **[Job 223, confirmed 2026-12-30 as far as call sites: slot 24 0x140b2a630 events 18/2 at 0x140b2a78b/0x140b2ae72; pipette pick; see "Job 223".]**
| **Move success** | event **17** `ConstructionSounds/BuildMoveSuccess` (`+0xa0`) | `CGameObject::BuildMove 0x140c16d20` at `0x140c1793f`: if `(arg6>>1)&1 != 0` (callers pass 3), comp 665 present, after `0x140c18770(obj,1)`; callers `0x140b30840` (`0x140b30923`), `0x140c18180` (`0x140c18695`, `SetVariationAndDirection` footprint-centre shift), command handler `0x1414eda10` (`0x1414edc5f`) | 315 assets (104 templates); variant `u16(arg5)` |
| **Move set-down** | new building → event **3**; old removed → event **7**; group batch → event **17** if record+0x58≠0 else event **3** | `0x140b47cb0`: per building calls `0x140b30390` (`0x140b48389`), destroys old via `0x140c16b80(...,0x37ff0)` (`0x140b4806a`, `0x140b483d9`), posts batch `0x14076b270` (`0x140b48989`) when record has entries and anchor; streets call `0x140b431c0` (`0x140b48a11`) | record+0x58 = multi-copy flag (job 177) |
| **Taken away / demolished** | event **7** `DestroySounds` (`+0x28`) | `0x140c14650` at `0x140c14892`: if flags bit5 (`arg3>>5&1`) and state bits `b[obj+0x58]&0x21` ≠ 0 → `0x140db8630(comp665, 7, u16(arg5))`; chain demolish `0x14027e880` (`0x14027ef72` `0x140c16b80(obj, 0x37ff0/0x37fd0)`) → handler `0x1414ed750` → `CGameObject::Destruct 0x140c160f0` (`0x140c16487` call `0x140c14650`); module recursion inside `0x140c16b80`; module-list helper `0x140b44350` plays event 1 then destroys | batch rect demolish: `0x14027e880` posts `0x14076b270(soundMgr, 0x140280ed0(target), 7)` at `0x14027f0f6` when `q[rect+0xe8]>1`, count>0, anchor≠0; `0x140b42e80` event 7 at position for batch removes (`0x140b43050` arg5≠0; `0x1413ab3d0` at `0x1413ab5bb`). 2,089 cfg have DestroySounds (old count, not recounted) |
>
> **Job 213 (1800), 2026-12-30:** confirmed event 7 `DestroySounds` (`0x140c14650` at `0x140c14892`, single object only; multi rect `0x14027f0f6` uses MultiAction `0x14076b270`→`0x14076b630` RTPCs 200918/200919 switch 200783). **WRONG for normal demolish:** flags `0x37FF0`/`0x37FD0` clear bit3, so `0x140c156f0` death01 is NOT called; **[Job 249, confirmed 2026-12-31: player demolish flags in callers `0x14027e880` → `0x37ff0`/`0x37fd0`, no bit 3; death01 path only with flags bit 3; see particles-and-effects.md Job 249]** player demolish shows **type 5 GhostCollapse kind 11/12** via bit14/kind2 (`0x14106bba0`). death01 only for flags with bit3 (e.g. 0x37FFC, 0x33FFC). See `ANNO1800-OBJECT-STATE-MAP.md` "Job 213".
| **Leaving build mode** (tool asset cleared) | `UISoundConfig/ConstructionModeEnd` = Audio **214627** `wwe_sfx_aui_deselect` (WwiseID 3545732124) | `0x140b42fd0(arg1=tool, arg2=newAsset)` at `0x140b4303b`: plays only if `i[0x140401a70()+0x10] != 1`, old `i[tool+8] != 0`, `arg2 == 0`, sound manager valid; called before storing new asset from `0x140b29d40` (`0x140b29d6e`), `0x140b37fa0` (`0x140b37faf`), `0x14f4f28d0` (`0x14f4f28e9`) | 2D on GUISound; same Audio as GeneralUiSounds/Deselect |
| **Street/rail waypoint** | event **26** `ConstructionStreetSounds/BuildAddWaypoint` (`+0x130`) when arg3=0; event **25** `BuildCancelWaypoint` (`+0x148`) when arg3=1 | `0x140b42c40(tool, point, arg3)` at `0x140b42c9e`: event `((u8(arg3)^1)+0x19)` → arg3=0: 0x1a=26, arg3=1: 0x19=25; resolves GUIDs by `0x140db9730(&vec, assetGuid, event, 0xffff)` and plays each with `0x14076b0f0(soundMgr, guid, 2, 0, 0)` on object 2 `BuildModeStreet`; callers rail `0x140b39ce0` (`0x140b39d79`), street `0x140b40260` (`0x140b4056a`) | Rails 1010136 has `BuildAddWaypoint` 216000 `wwe_sfx_aui_bld_start_rails` (WwiseID 3053298646) and `BuildSuccessful` 214787 `wwe_sfx_aui_bld_place_rails` (WwiseID 4016721815); 46 assets set BuildAddWaypoint, 0 assets BuildCancelWaypoint |
| **Upgrade / make plan real** | event **4** `ConstructionSounds/BuildUpgrade` (`+0xd0`), default 9818760 `wwe_sfx_aui_bld_upgrade` (WwiseID 4011012820); failed: event **5** `BuildUpgradeFailed` (`+0xe8`) | job 181 confirmed: `0x140c1b9c0` at `0x140c1bac4` event 4; failure `0x140c1b1d0` at `0x140c1b2c3`/`0x140c1b39f` event 5; plan make-real plays 4 then 3 (`0x140870f00` flags bit0 clear) | 273 assets set BuildUpgrade; 17 assets + 1 template BuildUpgradeFailed |
| **Downgrade** | event **27** `ConstructionSounds/BuildDowngrade` (`+0x118`), default only in Template `ResidenceBuilding`: Audio **247104** `wwe_sfx_aui_bld_downgrade` | no direct static caller of event 27 found in `callers 0x140db8630`; `0x140c1c1e0` at `0x140c1c33c` (linked same-asset ChangeGUID from UI `0x142eb2c60`) posts batch event 27 via `0x14076b270`; `0x14027b9b0` at `0x14027caca` posts event 27 when `i[rect+0x15c]!=2 && home_10!=0` (4/23/27 target-mode batch, semantics partly UNKNOWN) | 0 assets set BuildDowngrade, 1 template (ResidenceBuilding) |
| **Tree brush** | `Tree.BuildSound` = 200140 `wwe_sfx_aui_bld_place_street` (WwiseID 3971692929) at rect centre | job 176 lead: `BuildTrees 0x140298f60`, `0x14076b930` — **not re-read today** (lead) | 15 Tree assets all 200140 |
| **Copy / move / demolish vibration** | **not sound** | `0x14224a530` = `GamepadConfig/VibrationConfig/VibrationEffects` reader: `BuildObject`, `BuildObjectBlueprint`, `UpgradeObject`, `BuildToolMoveStart`, `BuildToolMoveEnd`, `BuildToolCopyObject`, `BuildToolDemolishObject`, … are GamepadVibrationEffect asset references (e.g. 7005 `BuildToolCopyObject`), not Audio | old doc correction below |

**Variant choice (Anno 1800):** per asset/template `SoundEmitter` list (inherited through `properties.xml` SoundEmitter defaults: `BuildSuccessful` 9818759, `BuildUpgrade` 9818760, others empty). For batch sounds (`0x14076b630`): two counts go to SessionSoundConfig RTPCs (`+0xbf0` `MultiActionBuildingCountRTPC` asset 200918, `+0xbf4` `MultiActionBlueprintCountRTPC` asset 200919) as `ChangeRTPCValue` on global object `"MultiAction"`, and the blueprint switch group `+0xbdc` (`BlueprintSwitchGroup` 200783) is set to one of the three choices `+0xbe0`/`+0xbe8`/`+0xbec` by the literal formula below. No size/kind/region branch in the trigger functions; any size/kind choice inside an event is in the Wwise bank, not decoded here.


**Whole formulas (1800).**

1. **1800 event → SoundEmitter list** (`0x140db97c0(out, assetGuid, template, event u16, variant u16)`):
   - `event_num = u16(arg4)`. If `variant == 0xffff` → single-player table (`0x140db9aa3`). Else if `q[0x1462d5b98]` (session state word) `== 0 || == 8` → empty list (`0x140db9a84`). Else if `variant == u16(0x14f3abcd0())` (local player id) → single-player table. Else if `u16(event_num - 3) > 24` → single-player table; else choose multiplayer list by `event_num - 3`:
     `0 (event 3) → +0x2e0 (MP_BuildSuccessful); 14 (17) → +0x2f8; 1 (4) → +0x310 (MP_BuildUpgrade); 4 (7) → +0x328; 20 (23) → +0x340; 24 (27) → +0x358`; other events → single-player table.
   - Single-player table (`0x140db9ac6`, switch on `event_num` 0..27): `0 +0x10; 1 +0x70; 2 +0x88; 3 +0x58; 4 +0xd0; 5 +0xe8; 6 +0x208; 7 +0x28; 8 +0x160; 9 +0x178; 10 +0x190; 11 +0x1a8; 12 +0x1c0; 13 +0x1d8; 14 +0x40; 15 +0x1f0; 16 +0x220; 17 +0xa0; 18 +0xb8; 19 +0x250; 20 +0x268; 21 +0x280; 22 +0x2b0; 23 +0x2c8; 24 +0x298; 25 +0x148; 26 +0x130; 27 +0x118`; event > 27 → fallback `0x140dba37b` (same special check, then maybe `+0x100`). List = copied 4-byte Audio asset GUIDs. For event 3, special path (`0x140dba37b`..`455`) runs when list `+0x100` non-empty, session valid, `u16(arg5) <= 15` and `0x140c57470(...)` returns 0, then appends `+0x100` `BuildSuccessfulUnique` (condition meaning per old note: first of its kind; `0x140c57470` not decoded further).
2. **1800 rotate sound** (`0x140b42b40`): `asset = q[0x1462da330].vt3(asset 9899003)`; `rec = 0x142024190(asset)`; if `q[0x1462d5ba0]` sound manager valid and `i[rec+0x33c] != 0` → `0x14076b0f0(soundMgr-8, i[rec+0x33c], 0, 0, 0)`; Audio GUID `214788`, global object index 0 (`GUISound`), gain/pan args 0.
3. **1800 ConstructionModeEnd** (`0x140b42fd0(tool, newAsset)`): `if i[0x140401a70()+0x10] != 1 && i[tool+8] != 0 && newAsset == 0 && soundMgr != 0` → `0x14076b0f0(soundMgr-8, i[UISoundConfig_rec(9899003)+0x2bc], 0, 0, 0)` (Audio 214627).
4. **1800 pipette sound** (`0x140281d40`, `0x140282ae0`): `rec = 0x14076eb50()` (= template of SessionSoundConfig 9899004 via `0x142023990`); if soundMgr valid and `rec != 0` → `0x14076b0f0(soundMgr-8, i[rec+0x24], 0, 0, 0)` (Audio 9818392). Single pipette always at `0x14028269a`; multi at `0x140283436`; stamp-create success at `0x14028248f`.
5. **1800 batch fail/success helper** (`0x140b42d50(assetGuid, pos, variant, successByte)`): `event = u8(successByte)*2 + 1` (1 `BuildFailed` / 3 `BuildSuccessful`); check `0x14076b530(pos, pos)`; resolve GUID list `0x140db9730(&vec, assetGuid, event, u16(variant))`; for each GUID `0x14076b0f0(soundMgr-8, guid, 2, 0, 0)` (global object index 2 = BuildModeStreet).
6. **1800 MultiAction batch sound** (`0x14076b630(soundMgr, assetGuid, event, pos{x,z}, variant, countBuild f32 arg6, countBlueprint f32 arg7, blueprintFlag u8 arg8)`):
   - position: `x=arg4.x, z=arg4.y`; if within island rect `[0, w/2) × [0, h/2)` (`q[0x1402877a0()+0x78]`) → `y = max(0, 0x14116dda0(world+0x78, x, z))`; then `0x1407340b0(q[world+0x88], &pos, &pos)` (ground adjust).
   - `if 0x14076b530(&pos, arg2) == 0` → return.
   - RTPCs: `0x14401ff80(q[0x1462fa080], wwise(200918), arg6, "MultiAction")` and `… wwise(200919), arg7, "MultiAction"` (the two `0x142040c10()` calls return the RTPC WwiseIDs of 200918/200919; both applied to global Wwise object `"MultiAction"`).
   - blueprint switch: `choice = (arg8 != 0) ? i[cfgS+0xbe0] : (arg7 <= 0) ? i[cfgS+0xbec] : (arg6 <= 0) ? i[cfgS+0xbe0] : i[cfgS+0xbe8]`, where `cfgS` = SessionSoundConfig 9899004 template: `+0xbdc` BlueprintSwitchGroup 200783, `+0xbe0` BlueprintSwitchChoice 200782, `+0xbec` BlueprintOffSwitchChoice 200781, `+0xbe8` BlueprintMixedSwitchChoice 200917; applied `0x14076bda0(engine, i[cfgS+0xbdc], choice, "MultiAction")`.
   - event list `0x140db9730(&vec, assetGuid, event, u16(variant))`; for each GUID `0x14076b0f0(arg1, guid, 12, 0, 0)` (global object index 12 = MultiAction).
   - caller `0x14152f710` (handler of command `0xff6f2815`/`0xb826350e`) reads its packet and calls `0x14076b630(q[0x1462d5ba0]-8, assetGuid, event, pos, variant, countBuild, countBlueprint, blueprintFlag)` at `0x14152f97b`.

**Address / byte table — Anno 1800 (what code does · viewer today · finds again).**

| Address · bytes / key | What code does in the engine | Viewer today | Finds again |
|---|---|---|---|
| `0x140db97c0` (switch at `0x140db9883`/`0x140db9ac6`; 3452 B) | SoundEmitter dispatcher: (out vector, asset GUID, template, event u16, variant u16) → single/MP list offsets per event ordinal; event 3 extra `+0x100` | not used | event switch in `0x140db97c0`; MP cases `event-3` 0/14/1/4/20/24; constant `0xffff` |
| `0x140db8630` (`0x140db865c f6 41 28 20`) | Play SoundEmitter event on component: requires `b[comp+0x28]&0x20`, resolves template `0x142023b90`, dispatcher → GUIDs played `0x140db8770`→`0x140c427f0` | not used | bit test `f6 41 28 20`; call `0x140db97c0` at `0x140db8695` |
| `0x1420dc520` (tags `ConstructionSounds`/`ConstructionStreetSounds`/`DestroySounds`…); `0x1420d2070`; `0x1420d4630` | SoundEmitter XML reader; ConstructionSounds (`+0x58..+0x130`): BuildSuccessful +0, BuildFailed +0x18, BuildMoveStart +0x30, BuildMoveSuccess +0x48, BuildMoveEnd +0x60, BuildUpgrade +0x78, BuildUpgradeFailed +0x90, BuildSuccessfulUnique +0xa8, BuildDowngrade +0xc0; Street (`+0x130`): BuildAddWaypoint +0, BuildCancelWaypoint +0x18 | not used | tag strings (e.g. `0x1452b7960` BuildSuccessful, `0x1452b7a88`…); `0x1420dd2ce` call |
| `0x14211bee0` (tag `BuildModeRotateSound` -> `+0x33c` at `0x14211c43e`; `ConstructionModeEnd` -> `+0x2bc`; `ObjectBuilt`/`ObjectGUIDChanged` in `SimpleEventSounds` array `+0xa4`) | UISoundConfig XML reader (asset 9899003) | not used | tag strings `0x1452bb090`/`0x1452bb048`/`0x1452bae90`; offsets |
| `0x1420baa60` (`PipettePick -> +0x24`; `BlueprintSwitchGroup +0xbdc`, `BlueprintSwitchChoice +0xbe0`, `BlueprintOffSwitchChoice +0xbec`, `MultiActionBuildingCountRTPC +0xbf0`, `MultiActionBlueprintCountRTPC +0xbf4`; `BlueprintMixedSwitchChoice` `+0xbe8`) | SessionSoundConfig XML reader (asset 9899004) | not used | `about PipettePick`; tags `0x1420baa60` |
| `0x140b42b40` (`BA FB 0B 97 00` asset 9899003; `8B 90 3C 03 00 00` +0x33c; call `0x14076b0f0` at `0x140b42b9a`) | Rotate sound helper: reads UISoundConfig+0x33c, plays Audio GUID on GUISound object 0 | not used | asset imm `970BFBh`, offset `33Ch`, call `0x14076b0f0`, table refs `0x1451066d0`/`0x1451067d8` |
| `0x14f4e8160` (slot 18, call at `0x14f4e8179`) / `0x140b37b90` (`0x140b37b9f`) / `0x140b3af70` (`0x140b3af7f`) | Turn tool actions: each calls `0x140b42b40()` unconditionally before angle change / street path / direction update | not used | vtable slot 18 `0x145106aa8+0x90`→`0x140b2aee0`; street table `0x145106978` slot 18; table `0x145106a08` |
| `0x140b42fd0` (`0x140b4302a` `8B 90 BC 02 00 00`; call at `0x140b4303b`) | ConstructionModeEnd sound (Audio 214627 `wwe_sfx_aui_deselect`) when old asset !=0 and new asset==0 (leaving build tool) | not used | asset `970BFBh`, offset `2BCh`, callers `0x140b29d6e`, `0x140b37faf`, `0x14f4f28e9` |
| `0x140281d40` (`0x14028248f`, `0x14028269a`) / `0x140282ae0` (`0x140283436`) | Single/multi pipette (copy) and stamp create: play SessionSoundConfig+0x24 (`PipettePick`) via `0x14076eb50` + `0x14076b0f0` | not used | calls `0x14076b0f0`; `0x14076eb50` loads asset 9899004 |
| `0x14076eb50` (vt3 asset `0x970bfc`); `0x14076b0f0` (table `0x1450d98c0`, arg3 global object index) | SessionSoundConfig template fetch; play one Audio GUID on global sound object (0 GUISound, 2 BuildModeStreet, 12 MultiAction) | not used | asset imm `970BFCh`; table `0x1450d98c0`; `0x14401f530`/`0x144021a20` PlaySoundEffect |
| `0x1408c3e30` (`0x1408c5323` call event 3; `0x1408c531c` region) | BuildGameObject: places object, plays event 3 `BuildSuccessful` on comp 665 unless flags bit0 | not used (shows' planned.rs plays What::Built only) | immediate 3 at call; job 181; callers `0x1414fe738` |
| `0x140b2e770` (`0x140b2f0d9` call `0x140db8630(...,1,0xffffffff)`) | Place/module ghost: when refusal mask != 0 plays event 1 `BuildFailed` on ghost comp 665 | not used (plot.rs own colours/texts) | immediate 1 at call; `0x140b2f0b7` comp 665 lookup |
| `0x140b30390` (`0x140b304dd` call event 1; `0x140b304a1` quota call) | Build command: re-checks module quota `0x14108e400`; 0 → event 1 `BuildFailed`, ChangeState 14 blueprint | not used | bytes `0x140b304a1 e8 5a df 55 00`; event 1 call |
| `0x140b44350` (`0x140b443d4` call event 1; `0x140b443e8` `0x140c160f0`) | Module-list removal helper: for each handle when arg2!=0 plays event 1 `BuildFailed`, then destroys (`0x140c160f0`) | not used | event 1 call; callers `0x140b37b70`, `0x140b38010`, `0x140b38680`, `0x140b39ce0`, `0x140b3e160`, `0x140b453e0`, `0x14f4f28d0` |
| `0x140b42d50` / `0x140b43050` / `0x140b431c0` (`0x140b43204` call) | Batch fail/success helper: event = 2*arg4+1 at averaged pos; `0x140b431c0` arg3==0 → event 1, else queues command `0x140b753e0`/`0x140b75500` | not used | call `0x140b43193`; event formula `lea r8d,[r8*2+1]`; callers `0x141490180`, `0x141495460`, `0x141a65740`, `0x1407c2320`, `0x140b3e160`, `0x140b47cb0` |
| `0x14076b270` / `0x14152f710` / `0x14076b630` (`0x14076b3d5` header `0xff6f2815`/`0xb826350e`; switch 0x1402ad0e3) | Batch sound command: handler `0x14152f710` → `0x14076b630` sets MultiAction RTPCs 200918/200919, blueprint switch group 200783, plays SoundEmitter event via `0x140db9730` + `0x14076b0f0(...,12)` | not used | command hash comparison at `0x1402aa9b0` `0x1402ad0e3`/`0x1402ad0ec`; switch at `0x14076b7ff..82e` |
| `0x140b2d460` (`0x140b2e3c8` call `0x14076b270(...,3)`) | Area-drag ghost tick: row of >1 valid ghosts posts batch event 3 | not used | call site; `0x140b2e2d9..c8` |
| `0x140b47cb0` (`0x140b4806a`/`0x140b483d9` destroy; `0x140b48389`/`0x140b4860f` `0x140b30390`; `0x140b48989` batch event 17/3; `0x140b48a11` `0x140b431c0`) | Multi-copy/move set-down commit: builds new entries, destroys old originals, posts batch sound event (record+0x58 ? 17 : 3) | not used | call sites; job 177/207 | **[Job 223, confirmed 2026-12-30 as far as call sites: 0x140b48989 batch event 17 if record+0x58 != 0 else 3; see "Job 223".]**
| `0x140b2a630` (`0x140b2a78b` event 18; `0x140b2ae72` event 2) | CBuildModeObject slot 24: takes over a standing building / hand objects; old hand ghosts event 18 `BuildMoveEnd`, new hand objects event 2 `BuildMoveStart` | not used | vtable slot 24 (`0x145106aa8+0xc0`); immediates `0x12`, `0x2` | **[Job 223, confirmed 2026-12-30: slot 24 0x140b2a630 takes over old building, sets hover bit 4 on it and modules, copies direction, events 18/2; see "Job 223".]**
| `0x140c16d20` (`0x140c1793f` event 17; `0x140c17914` `0x140c18770(obj,1)`) | `CGameObject::BuildMove`: moves/builds object; after neighbour rule plays event 17 `BuildMoveSuccess` on comp 665 when `(arg6>>1)&1` | not used | string `"rdgs::CGameObject::BuildMove"` `0x14510d5a0`; call `0x140db8630` imm 17 |
| `0x140b30840` (`0x140b30923`) / `0x140c18180` (`0x140c18695`) / `0x1414eda10` (`0x1414edc5f`) | Callers of BuildMove with flag 3: module/owner build command; footprint-centre shift in SetVariationAndDirection; command handler `0x9FF09E6D`/`0x09AF9D07` | not used | call sites; command hash in `0x1402aa9b0` |
| `0x140c16b80` (flags `0x37ff0`; call `0x140b7aaf0` at `0x140c16d0f`) → `0x140c160f0` (`0x140c16487` call `0x140c14650`) → `0x140c14650` (`0x140c14892` event 7) | Destroy chain: `0x140c16b80` recurses module component 291, sends destroy command `0x9FF09E6D`/`0x84CB8F43`? → handler `0x1414ed750` → `Destruct 0x140c160f0` → `0x140c14650` plays event 7 `DestroySounds` if flags bit5 and state `b[obj+0x58]&0x21` | `rust/sound/src/rules_1800.rs` already claims DestroySounds (0x140c14650) once; no build-mode call | strings `0x14510d4b8`; immediate 7; chain call sites |
| `0x14027e880` (`0x14027ef72` call `0x140c16b80(...,0x37ff0/0x37fd0)`; `0x14027f0f6` `0x14076b270(...,7)`) | Demolish tool (Target mode 2001044): destroys rect/single objects; batch event 7 when `q[rect+0xe8]>1` | not used (plot.rs right-click removes module only) | call sites; job 207 |
| `0x140b42e80` (`0x140b42f13` `0x140db9730(..., 7, variant)`; call `0x140b42f43` `0x14076b0f0(...,2)`) | Batch destroy sound helper: event 7 at position on global object 2 | not used | immediate 7; callers `0x140b43050`, `0x1413ab3d0` (`0x1413ab5bb`) |
| `0x140b42c40` (`0x140b42c9e` call `0x140db9730`, event `(arg3^1)+0x19`; `0x140b42cd3` play) | Street/rail waypoint sound: arg3=0 → event 26 `BuildAddWaypoint`, arg3=1 → 25 `BuildCancelWaypoint`; on global object 2 | not used | immediates `19h`, `add r8w,19h`; callers `0x140b39ce0` (`0x140b39d79`), `0x140b40260` (`0x140b4056a`) |
| `0x140298f60` / `0x14076b930` | BuildTrees: plays `Tree.BuildSound` (200140) at rect centre when trees planted (job 176 lead, not re-read today) | not used | old job 176 |
| `0x14224a530` (tags `BuildObject`, `BuildObjectBlueprint`, `UpgradeObject`, `BuildToolMoveStart`, `BuildToolMoveEnd`, `BuildToolCopyObject`, `BuildToolDemolishObject`, `EnterWorldMap`, `ShipCommand*`) | GamepadConfig vibration effects reader (not sound) | not used | strings `0x1452df220/248/260/288`; 12 dwords at `arg1+0x0..0x30` |
| `0x14027b9b0` (`0x14027caca` batch event: `i[+0x15c]==2 ? 23 : (home_10!=0 ? 27 : 4)`) / `0x140c1c1e0` (`0x140c1c33c` event 27) | Batch/UI paths posting events 4/23/27 (upgrade/downgrade/repaired) on MultiAction; exact target-mode semantics partly UNKNOWN | not used | call sites `0x14027caca`, `0x140c1c33c` |


**Shipped-data checks — Anno 1800.**

- `UISoundConfig` asset 9899003 (assets.xml 2340524-2340733): `BuildModeRotateSound` 214788 (`wwe_sfx_aui_check`, WwiseID 661454347; same audio as `GeneralUiSounds/CheckboxCheck`), `ConstructionModeEnd` 214627 (`wwe_sfx_aui_deselect`, WwiseID 3545732124), `SimpleEventSounds/ObjectBuilt` 9818759, `ObjectGUIDChanged` 9818760; 1 element each in assets.xml.
- `SessionSoundConfig` asset 9899004 (assets.xml 2340734+): `PipettePick` 9818392 (`wwe_sfx_aui_pipette`, WwiseID 872042374); fields `BlueprintSwitchGroup` 200783 (`+0xbdc`), `BlueprintSwitchChoice` 200782 (`+0xbe0`), `BlueprintMixedSwitchChoice` 200917 (`+0xbe8` code offset), `BlueprintOffSwitchChoice` 200781 (`+0xbec`), `MultiActionBuildingCountRTPC` 200918 (`+0xbf0`), `MultiActionBlueprintCountRTPC` 200919 (`+0xbf4`) (assets.xml lines 2341672-1678; offsets from `about` / `0x1420baa60`).
- `properties.xml` SoundEmitter defaults (lines 9278-9294): `BuildSuccessful` = 9818759 `wwe_sfx_aui_bld_place` (WwiseID 40107473; 1,516-2,272 ms, MaxAttenuation 170), `BuildUpgrade` = 9818760 `wwe_sfx_aui_bld_upgrade` (WwiseID 4011012820; 2,638-2,721 ms, atten 170); `BuildFailed`, `BuildMoveStart`, `BuildMoveSuccess`, `BuildMoveEnd`, `BuildUpgradeFailed`, `BuildSuccessfulUnique`, `BuildDowngrade` empty by default.
- Element counts in `assets.xml` / templates: `BuildSuccessful` 567 / 34; `BuildFailed` 408 / 105; `BuildMoveStart` 415 / 102; `BuildMoveSuccess` 315 / 104; `BuildMoveEnd` 297 / 102; `BuildUpgrade` 273 / n.c.; `BuildUpgradeFailed` 17 / 1; `BuildSuccessfulUnique` 1 asset (601470 Dockland-Main, line 3939181, Sound 269580 `wwe_sfx_bld_palace_built_music_event`) / 0; `BuildDowngrade` 0 assets / 1 template (Template `ResidenceBuilding`, templates.xml 39117-39120, Sound 247104 `wwe_sfx_aui_bld_downgrade`); `BuildAddWaypoint` 46 assets (e.g. Rails 1010136 Sound 216000 `wwe_sfx_aui_bld_start_rails`, WwiseID 3053298646; BuildSuccessful 214787 `wwe_sfx_aui_bld_place_rails`, WwiseID 4016721815) / 0; `BuildCancelWaypoint` 0 / 0; `BuildSound` (Tree block) 15 assets, all 200140 `wwe_sfx_aui_bld_place_street` (WwiseID 3971692929); default BuildSuccessful also 9818759 (306 references: 304 Sound, 1 GUID, 1 SoundGuid).
- `BuildToolCopyObject`: assets.xml asset 467 GamepadConfig vibration list → GamepadVibrationEffect 7005 `BuildToolCopyObject` (not Audio).

**Old-doc marks (placed in old docs, 2026-12-30).**

- `docs/anno1800/engine/runtime/ANNO1800-OBJECT-STATE-MAP.md:667` (was 663 before other edits): “Its sounds: turn (`BuildModeRotateSound`), copy, demolish, move begun and ended (read at `0x14224a530`)” — **partly WRONG, 2026-12-30**. `0x14224a530` is the GamepadConfig/VibrationEffects reader (GamepadVibrationEffect asset refs `BuildObject`, `BuildObjectBlueprint`, `UpgradeObject`, `BuildToolMoveStart`, `BuildToolMoveEnd`, `BuildToolCopyObject`, `BuildToolDemolishObject`, …), not sounds. Confirmed 2026-12-30: turn is `UISoundConfig/BuildModeRotateSound` 214788 `wwe_sfx_aui_check` (`0x140b42b40`); copy/pickup is `SessionSoundConfig/PipettePick` 9818392 `wwe_sfx_aui_pipette` (`0x140281d40`/`0x140282ae0`); demolish is `SoundEmitter/DestroySounds` event 7 (`0x140c14650` at `0x140c14892`); move begun/ended/success are `BuildMoveStart` event 2, `BuildMoveEnd` event 18, `BuildMoveSuccess` event 17.
- `ANNO1800-OBJECT-STATE-MAP.md:659` (was 655): “Copy (texts `CopyWithoutModule`, `CopyWithModule`; sound `BuildToolCopyObject`)” — **WRONG (sound part), 2026-12-30**: `BuildToolCopyObject` (asset 7005) is a GamepadVibrationEffect, not Audio; real copy pickup sound is `SessionSoundConfig/PipettePick` 9818392 (`wwe_sfx_aui_pipette`).
- `docs/shared/fixes/sound.md:2775-2776`: 1800 event 3 (`0x1408c5323`), event 4 (`0x140c1bac4`); 117 event 3 (`0x143151c62`), event 4 (`0x143606df6`, `0x143385284`) — **confirmed 2026-12-30**; additions: 117 `0x143151c62` gated by flags bit0 (`0x143151c3e`), 1800 event 3 extra `BuildSuccessfulUnique` only Dockland-Main 601470; 117 event 4 also from `0x143384ec0`.
- `docs/shared/fixes/animation-and-feedback.md:2547,2565` (job 195, `0x143515ce0` / global object table): **table order confirmed 2026-12-30** (`2=BuildModeConstruct, 3=BuildModeDestruct, 4=BuildModeWaypoint, …, 14=MultiAction`), with the addition that the table index is the **0-based item ordinal** of `GlobalSoundGameObjects` (the dataset `<Id>` of BuildModeDestruct is 15, BuildModeWaypoint 16, MultiAction 12 — not the index passed by callers); `0x143515ce0` argument order confirmed `(kindOrdinal, eventId, assetGuid, pos, countBuild, countBlueprint, blueprintFlag)` (`0x1436620e0(out, assetGuid, eventId)`).
- `docs/shared/fixes/sound.md:2807`: “How many buildings are placed at once goes to the sounds of Anno 1800 as 3118680173 (asset 200918 `gp_sfx_aui_place_count_bld`)” — **not re-verified by name today** (asset 200918 is `MultiActionBuildingCountRTPC` in SessionSoundConfig 9899004 line 2341677; `about 200918` gave no asset because 200918 is a Wwise RTPC id/asset reference, not verified as Audio asset); 1800 `0x14076b630` sets RTPCs 200918/200919 on `"MultiAction"` and switch group 200783 (formula above). Marked as added detail, old name unconfirmed.

**Viewer differences (read-only; not edited).**

- `rust/app/src/desk/plot.rs:58` (`HOW` text), `:565 takes_look`, `:606 turns`, `:627 lays`, `:707 takes`, `:716 does`: the build mode changes only plot state; no sound is asked for turn, place, refusal, copy, move, demolish or leave. No `anno_sound` import in `plot.rs`.
- `rust/sound/src/happens.rs:17-60` (`What` enum): only `Built`, `Upgraded`, `Ruined`, `Shot`, `Explodes`, `Burns`, `Shakes`, `Erupts`, `Moves`, `Plays`, … — no `BuildFailed`, `BuildMoveStart/Success/End`, `BuildDowngrade`, `Rotate`, `Cancel`, `Copy`.
- `rust/sound/src/rules_1800.rs:417-424`: `What::Built` → `constructionsounds/buildsuccessful`; `What::Upgraded` → `constructionsounds/buildupgrade`; `What::Ruined|Shot` → `buildingruined` / `destroysounds`; no `BuildFailed`/`BuildMove*`/`BuildDowngrade`/rotate/cancel/copy/waypoint. Comment line 8 says what is destroyed `0x140c14650` plays `DestroySounds` once (confirmed 2026-12-30).
- `rust/sound/src/rules_117.rs:477-483`: `What::Built` → `constructionsounds/bld_build`; `Upgraded` → `constructionsounds/bld_upgrade`; `Ruined|Shot` → ruin/destroy list `obj_destroyorkill` (comment line 10 references 0x14337e560); no BLD_BuildFail/BLD_Cancel/BLD_Rotate/BLD_Copy/BLD_Move*.
- `rust/app/src/planned.rs:97-100` and `:360 sounds()`: plays only `What::Built` / `What::Upgraded` for shows' plan stages. `rust/app/src/show.rs:78,829,904`: shows ask `What::Built`/`Lands`/`Knocks` etc.; nothing asks build-mode events. `rust/sound/src/library.rs:268-340`: `list_for`/`happens` only know those `What` values.
- `docs/shared/plans/work-lists.md:98`: S24 “setting a building down feels heavy” is still `[>]`; the game sounds of S24 are the ones above (`BuildSuccessful` event 3, `BuildMoveSuccess` 17, batch MultiAction).

**UNKNOWN / not read.**

- Anno 1800: `0x140c57470` exact condition for `BuildSuccessfulUnique` (only code call and effect read; meaning “first of its kind” is old job 45 note, not re-proved); `0x140b431c0`/`0x140b753e0`/`0x140b75500` queued-command path after arg3≠0 (sound reached later not traced); `0x14027b9b0` and `0x140c1c1e0` target-mode/UI semantics for events 4/23/27; Wwise event internals / size-kind switches in 1800 banks; `BuildDowngrade` trigger in ordinary downgrade target mode (only data + linked/UI/batch paths seen); `BuildTrees` 200140 not re-read today (job 176 lead); tree/ornament brush other sounds; no live game / ear comparison. **[answered 2026-12-30: once per savegame, as the shipped description says; see "Read again"]**
- Both: variants chosen by Wwise switch containers inside banks not decoded here; no sound played during our work; no picture.
---

## Job 217 — Anno 117: what one hears when a building is taken away (2026-12-30; installed `Anno117.exe` build 390 below `0x1478ed000`, raw `about`/`short`/`code`/`bytes`/`callers`/`refs`/`text` + shipped `datasets.xml`/`properties.xml`/`properties-meta.xml`/`collapse_smoke.cfg`; subagents 217A exe path/sounds and 217B shipped sound data, parent own size/kind + timing; parent raw-verified address/bytes/formulas; nothing at or above `0x1478ed000` read; no game or viewer frame run)


**Read again by `checks`, 2026-12-30, in today's `Anno117.exe`: it holds** (parts 217A, 217B and "own piece").

- confirmed 2026-12-30, the event: `0x14337ff0b` to `0x14337ff3d` looks at bit 5 of the flags, makes 6 of context 1 and 50 of context 2, and calls `0x1433838a0`. The one that queues a demolished building gives context 2 (`0x143382342`), so it is 50,
  `OBJ_SelfDestroy`.
- confirmed 2026-12-30, one or several: `0x142fe0508` to `0x142fe0525` takes `0x37FB0` for one target and `0x37F90` for more (bit 5 is off, no sound of its own); then `0x142fe0597` to `0x142fe05f6` makes one call for all of them with event 50, the mean of
  their places and the numbers of buildings and of plans.
- confirmed 2026-12-30, the lists: `0x14366258e` reads `+0x40` (`OBJ_SelfDestroy`), `0x14366254e` reads `+0x28` (`OBJ_DestroyOrKill`), `0x14366230e` reads `+0x650` for other players and falls back to `+0x40`. The tag at `0x142844d55` fills `+0x40`.
- confirmed 2026-12-30, the time: the call for the sound comes before bit 14 (`0x14337ffb9`), which makes the look; that one waits `trunc(30 * d)` ms. The multiplication stands at `0x143760cc8`, not at `0x143760ce4`, which is the jump behind it.
- confirmed 2026-12-30, the shipped files: `OBJ_SelfDestroy` 397 times in `assets.xml` and 64 in `templates.xml`, `OBJ_DestroyOrKill` 377 and 66, `BLD_MP_Destroy` 371 and 64, none of them in `properties.xml`; `DestroySounds` nowhere.
- Not read again: the 31 sounds and their switches in the sound bank, and the 1,034 objects that inherit a list. INFERRED: that `0x1433838a0` plays the list of the building itself, for its body is protected.
- For our program: a building that is taken away in Anno 117 plays its own `SoundEmitter/OBJ_SelfDestroy`, with its template's as the fallback, at the click; no list, no sound. What several at once sound like is not known.
### Job 217A — Anno 117 exe side: the demolish code path and every sound event call (2026-12-30, installed `Anno117.exe` build 390 below `0x1478ed000` raw `about`/`short`/`code`/`callers`/`bytes` + shipped `datasets.xml`/`properties-meta.xml`/`properties.xml`/`collapse_smoke.cfg`; static only, no game frame, no sound heard) — PROVEN unless marked

**Short answer (a+b).** In the demolish click chain below `0x1478ed000` there are exactly **two sound-event call sites**, both carrying **event ordinal 50** for the demolish context:

1. **Single object / any object that reaches the destruct flag dispatcher:** the readable destruct `0x1433814e0` calls `0x14337fdb0(obj, context, flags, out)`. Its bit-5 block (`(flags >> 5) & 1`, tested at `0x14337ff0b..10`) picks `event = 6` when `u16(context) == 1` and `event = 50` (`0x32`) when `u16(context) == 2` (`0x14337ff12..25`), then calls the below-boundary thunk `0x1433838a0(obj, event, r8)` at `0x14337ff3d` (`E8 5E 39 00 00`); `0x1433838a0` is `E9 0B B0 E3 0B` (`jmp 0x14f1be8b0`, protected ≥ boundary, body UNKNOWN). Demolish always queues **context 2** (`0x143382190` passes `edx = 2` to `0x1511c24c0` via thunk `0x143dc4a50`), so the demolish event ordinal is **50 only**. The queue → `0x1433814e0` link is itself in the protected queue body (`0x1511c24c0`, UNKNOWN); `0x1433814e0` is the readable destruct that calls `0x14337fdb0`.
2. **Multi-object rect/row at the end of the demolish object loop `0x142fdfeb0`:** when the target count `q[arg6+0x10] > 1` (`0x142fe0597..9c`), the loop handled `N > 0` entries and the session pointer is valid, `0x142fdfeb0` calls thunk `0x142fd0730(target_mode)` (`E9 EB 50 14 0B` → protected `0x14e115820`, body UNKNOWN) and then at `0x142fe05f6` (`E8 C5 70 01 00`) calls thunk `0x142ff76c0` (`E9 BB EA 1F 0B` → protected `0x14e1f6180`, body UNKNOWN) with **event 50** (`r8d = 0x32`), averaged position `(Σx/N, Σz/N)` in `r9`, `countBuild = N − B` on stack `[rsp+20h]`, `countBlueprint = B` on `[rsp+28h]`, flag `0` on `[rsp+30h]`, first arg `[0x14746ed58] − 8`. This is a global-batch style call, **not** `0x143515ce0`: direct `0x143515ce0` is not called anywhere in the demolish chain.

Single vs multi flags at the object loop (`0x142fe0508..0525`): `flags = (q[arg6+0x10] <=u 1) ? 0x37fb0 : 0x37f90`. `0x37fb0` and `0x37f90` have bit 5 = `0x20` set vs clear: single objects reach `0x14337fdb0` bit 5 and therefore event 50; multi direct objects (`0x37f90`) skip bit 5, and the loop's end call carries the single batch event 50 with averaged position and counts. Modules and the building block path: `0x142ce4d40` ends with flags `0x3ffb0` (bit 15 + bit 5 set) at `0x143382050`; `0x143382190` recurses component 346 modules with `flags & 0xffff7fff` = `0x37fb0` (bit 5 kept) at `0x1433821db`, so each module and the main object are queued with context 2 and bit 5 set (each reaches the event-50 path below the protected helper); objects routed through `0x142ce4d40` jump to the loop end without incrementing the batch counters `N`/`B`, so when all targets take that path the batch call is skipped but the per-object/ per-module event-50 path still applies.

**Not proven below `0x1478ed000` / UNKNOWN:** the body of `0x14f1be8b0` (and therefore the old job 213 claims: "component 733", "`StateBits & 0x21`", "session + 0xfc < 100", "asset GUID from component record", "calls `0x143661740(comp, assetGuid, 50)`") lies in `.code` (`>= 0x1478ed000`), is **not** proven below the boundary, and the checks note at `ANNO117-OBJECT-CONDITION-BITS.md:4839` already marks it INFERRED. The below-boundary SoundEmitter event player `0x143661740` is read and described below, but the link from the protected helper to it, and its `assetGuid` argument in the event-50 path, stay **UNKNOWN/INFERRED**. The body of protected `0x14e1f6180` (what global sound object/list the multi batch call uses) is also **UNKNOWN**.

#### (a) Complete readable code path, from click to sound calls

1. **Click / target mode.** Tool 10 Demolish (`Target 2001044 Delete`) vtable `0x1456f57d8`; slot 13 `0x142fdc770` → `0x142fde810 CTargetModeDemolish::ApplyDestructionRect` (1421 B). It reads mode flags `+0x216..+0x220`: `+0x219` warning `0x142fdfdc0`; `+0x220` handle → `0x142ce4d40(arg1, q[arg1+0x220])` at `0x142fdeace`; `+0x216` → object loop `0x142fdfeb0(arg1, v9, b[arg1+0x214], &s_118, u8(v8), q[arg1+0x1b8]+0x40, areaWord)` at `0x142fdebc7`; `+0x217` `0x142fdeda0`; `+0x218` `0x142fdf5a0`. `0x142fde810` calls no sound helper, and its `0x143150510` label/refund helper calls no sound helper directly.
2. **Object loop `0x142fdfeb0`.** Resolves each object by handle (`0x143176430(...,64)`), skips component 381≠0, tests component 339 health (`0x14fe36770`, protected, nonzero → warning `0x142fdfdc0`), reads blueprint bit `(i[obj+0xb4] >> 5) & 1` at `0x142fe0080..8f`, and reads the asset Building block via `0x1429f5210`:
   - non-blueprint with building block byte `+0x88 != 0` and area/field object non-null → calls `0x142ce4d40(arg1, obj)` at `0x142fe0389`, then jumps to loop end (`0x142fe0572`), **not** incrementing the counters;
   - otherwise at `0x142fe0393` collects component 346 module handles (`0x143076160`) and calls field-polygon removal `0x143703830` per module, then at `0x142fe04ea` evaluates `r21 = 0x1434efb10(q[target+0x1c8], u16(areaWord), 9)` (`0x1434efb10`: cached target-mode entry query, refresh via `0x1434f0690`; mode 9 exact meaning not decoded). At `0x142fe04ff..052c`: if blueprint bit is 0 **and** `r21 == 0`, the direct `0x143382190` call is skipped (object still counted); otherwise (blueprint or `r21 != 0`) calls `0x143382190(obj, n <= 1 ? 0x37fb0 : 0x37f90)` at `0x142fe0525`, with `n = q[arg6+0x10]`. Then sums `f[obj+0x9c]`/`f[obj+0xa4]` (`0x142fe0534/053c`), increments `i[rsp+44h]` (`N`, `0x142fe0544`) and, if blueprint, `i[rsp+40h]` (`B`, `0x142fe054d`).
   - at loop end `0x142fe0597..05f6`: if `n > 1`, `N > 0`, `[0x14746ed58] != 0` and `[0x14746ed58] != 8`, performs the multi batch call described above (event 50, averaged position, `N−B`/`B`/`0`); otherwise nothing.
3. **Destroy by handle / object `0x143382050` → `0x143382190`.** `0x143382050(handle, flags)` resolves (`0x143176430(...,127)`), calls `0x143382190(obj, flags)` at `0x14338207f`, then clears hovered handle `+0x87c` via protected `0x14f8ffc70` (`0x1434fa2c0` protected thunk). `0x143382190` tests `bit 15` (`0x14338219f bt edx,0Fh; 0x1433821a3 jae`): if set, loops component 346 module handles (`obj.vt2(346,1)` at `0x1433821b0`) and calls `0x143382050(module, flags & 0xffff7fff)` (`0x1433821db`); then snap `0x14e865400`; for objects whose property-341 block (`0x14c4e7c80`) has exactly two entries both 6/7/8 and `0x143389390(obj)==0`, posts `0x9ff09e6d`/`0xe75ef2a0` through protected `0x148132bf0` and returns **without queueing**; otherwise queues via thunk `0x143dc4a50` (`E9 6B DA 3F 0D` → protected `0x1511c24c0`, body UNKNOWN) at `0x143382354` with `&ctx` (object pointer + context struct), `edx = 2` (context 2, `0x143382342`), `r8d = flags` (`0x14338234c`).
4. **`0x142ce4d40` context path (flags `0x3ffb0`).** Builds the DESTRUCT context (`0x14382ec30` DESTRUCT from `[0x14746ed10]`/`[0x14746edc0]`, `0x142e31540`), uses SelectionFeature 141600 (`0x14c5ae340`), components 366/367/858, scene lists; ends either with functor `{0x143382050, flags 0x3ffb0, handle}` queued by `0x142d6fa10` at `0x142ce51a9` (`0x142ce5181 lea rax,[0x143382050]`, `0x142ce518c mov dword [rbp+28h],0x3FFB0h`) or directly `0x143382050(q[obj+0x80], 0x3ffb0)` at `0x142ce530e` (`0x142ce5302 BA B0 FF 03 00`). Both preserve bit 5 (`0x20`) and bit 15 (`0x8000`).
5. **Readable destruct `0x1433814e0`.** Logs `rdgs::CGameObject::Destruct`, calls `0x14337fdb0(obj, u16(context), flags, &out)` at `0x143381569` (`E8 42 E8 FF FF`), then removes the object pointer from area vector `[area+0x1b0]` (binary search `0x1433816e5`), clears `b[obj+0x12] &~ 4`, calls renderer removal thunk `0x14e361a70` (`0x143381809`) and optionally `0x14306d080`; no direct sound helper call. `0x143381e60 DestructNextGameTick` also only queues via `0x143dc4a50` (`0x143381f22`) and logs `"Destruct next GT with context {} ({})"` at `0x14572fe90`; no direct sound helper call.
6. **Destruct flag dispatcher `0x14337fdb0`.** Bit 5 block as above: only `u16(context)==1 → event 6` and `u16(context)==2 → event 50`, then thunk `0x1433838a0` at `0x14337ff3d`; `r8` third arg is prepared from stack `[rsp+0C0h]` with byte +4 cleared (`0x14337ff2a..32`), consumed only in protected `0x14f1be8b0` (UNKNOWN). Other flag branches with no direct sound helper call below boundary: bit 4 `0x143380230` (events `ObjectDestroyedEvent`/`BlueprintStateChangedEvent`), bit 7 `0x14372f8a0` Health `OnDestruct` (`ParticipantMessageEvent`, yield), bit 8 `0x142d16300` area/neighbour refresh (may queue a related object `r12` through `0x143381e60` at `0x142d168bb` with same context/flags — possible indirect event 50 if `r12` exists and flags carry bit 5, UNKNOWN), bit 9 `0x14306ea50` (→ protected `0x14e366410`), bit 11 `0x142cde880` field grid, bit 12 `0x143703830` field polygon, bit 13 `0x1433810a0`, bit 14 `0x143759c40`/`0x14375fa70`/`0x143760880` deconstruction state, bit 16 `0x143801b90`, bit 17 `0x14340f9c0`. None calls `0x143661740`, `0x143515ce0`, `0x1433838a0`, `0x142ff76c0`, `0x143661880`, `0x14fc95b50` or `0x14e1f4230` directly.

#### (b) Every sound event call, its arguments and where the ordinal/name comes from

**Event 50 `OBJSelfDestroy` (dataset ordinal 50; XML tag `SoundEmitter/OBJ_SelfDestroy`)**

- **Shipped source of the ordinal:** `datasets.xml` `DataSet SoundEmitterTypes` (name line 10248, `Id 329`, 65 items, ordinals 0..64; item line 10252 onwards): item ordinal **50** is `<Name>OBJSelfDestroy</Name>` at line **10455** (`<Id>57</Id>` — the exe uses the 0-based item ordinal, not `<Id>`); the exe name reader is `0x1439fac80` (`both about OBJSelfDestroy`).
- **Shipped source of the list/tag:** `properties-meta.xml` line **44759** `<Name>OBJ_SelfDestroy</Name>` under `Property SoundEmitter` (line 44734), vector of `Asset Sound`; reader `0x1428445a0` reads the tag `"OBJ_SelfDestroy"` (`0x142844d55 lea rdi,[0x14565fc50]`) and fills template offset **+0x40** (clears `q[v16+0x48]=q[v16+0x40]` at `0x142844d85`, appends via `0x1427aa7e0(home_8+0x40, ...)` at `0x142845042`). `0x142843180` also reads the same tag (`0x1428432bb..322`).
- **Shipped multiplayer list/tag:** `properties-meta.xml` lines **45474** `MultiplayerBuildingSounds`, **45522** `BLD_MP_Destroy`; reader `0x1428445a0` calls `0x1428409f0(template+0x5f0, ...)` at `0x142847471`; `0x1428409f0` reads `"BLD_MP_Destroy"` (`0x142841b2a`) into base `+0x60` = template **+0x650** (`0x142841bad..baf`, append `0x1427aa7e0(arg1+0x60,...)` at `0x142841e7f`). Wait `template+0x5f0+0x60 = 0x650`.
- **Call site in demolition (single/object path):** `0x14337ff3d` `E8 5E 39 00 00` → `0x1433838a0` (`E9 0B B0 E3 0B` → protected `0x14f1be8b0`); `rcx = obj`, `edx = 0x32` (from `0x14337ff25 BA 32 00 00 00`), `r8 = qword [rsp+0C0h]` with byte +4 zeroed (`0x14337ff2a`). Gate below boundary: flags bit 5 (`0x14337ff0b..10`) and `u16(context)==2` (`0x14337ff1f..25`). **PROVEN:** event ordinal 50 at call, gate, thunk target; **UNKNOWN:** protected helper body and whether/how it calls `0x143661740`.
- **Call site in demolition (multi/rect/row):** `0x142fe05f6` `E8 C5 70 01 00` → `0x142ff76c0` (`E9 BB EA 1F 0B` → protected `0x14e1f6180`), called with `rcx = [0x14746ed58]−8`, `edx = eax` from `0x142fd0730(target_mode)` (`E9 EB 50 14 0B` → protected `0x14e115820`), `r8d = 0x32` (`0x142fe05d4 41 B8 32 00 00 00`), `r9 = packed (Σx/N, Σz/N)` (`0x142fe05c0..05ec`), `[rsp+20h] = N−B`, `[rsp+28h] = B`, `[rsp+30h] = 0` (`0x142fe05da..05e3`). Gate: `n > 1`, `N > 0`, `[0x14746ed58] != 0` and `!= 8` (`0x142fe0597..05b6`). **PROVEN:** call, event ordinal 50, position/count formula; **UNKNOWN:** protected callee body (which global object/list it plays, whether RTPCs/switches are set).
- **Object SoundEmitter player and dispatcher (below boundary, reached when the protected helper or any other caller calls it):** `0x143661740(comp, assetGuid, event u16)` tests `b[comp+0x10] & 8` (`0x14366175d F6 41 10 08`, `je` → return), resolves the SoundEmitter template via `0x142a13e90([0x14746f648].vt3())` (`0x14366177c`), calls dispatcher `0x143662160(&out, assetGuid, template, event)` at `0x143661794` (4 arguments, **not** 5; no `0xffff` argument), then for each non-zero 32-bit Audio GUID in the returned vector: event 12 → protected `0x14e20a790` (not demolish), else `0x143661880(comp, guid)` at `0x1436617f9` (`E8 82 00 00 00`); `0x143661880` is `E9 CB 42 63 0C jmp 0x14fc95b50` (protected UNKNOWN).
- **Dispatcher `0x143662160(out, assetGuid, template, event u16)`:** single-player switch event 50 → `0x14366258e`, reads template **+0x40/+0x48** (`0x14366258e mov rsi,[rbp+48h]`, `0x143662592 mov rdi,[rbp+40h]`, `cmp/je` empty); event 6 → `0x14366254e`, reads template **+0x28/+0x30**; multiplayer branch for event 50 (`event-2 = 48`) → `0x14366230e`, reads template **+0x650/+0x658** (`BLD_MP_Destroy`, `0x14366230e..31f`), and if that vector is empty falls through to single-player **+0x40** (`0x14366231f je 0x143662269` → single switch). `event 6` has no MP special case in the MP jump table (`event-2 = 4` → single branch 0x143662269) and uses **+0x28** only. Note old Job 208 formula saying event 50 MP is `+0x6a0` is WRONG: `+0x6a0` is `OBJ_DamageStage_01`; `+0x650` is `BLD_MP_Destroy`.

**Event 6 `OBJDestroyOrKill` (dataset ordinal 6; XML tag `SoundEmitter/OBJ_DestroyOrKill`)**

- Dataset `SoundEmitterTypes` item ordinal **6** at `datasets.xml` line **10276** `<Name>OBJDestroyOrKill</Name>` (`<Id>6</Id>`); XML tag `OBJ_DestroyOrKill` at `properties-meta.xml` line **44748**; reader `0x1428445a0` reads `"OBJ_DestroyOrKill"` at `0x1428449d9` (`0x14565fc38`) into template **+0x28** (`0x1428449d5 q[v1+0x30]=q[v1+0x28]`, append `0x1427aa7e0(home_8+0x28,...)` at `0x142844cb6`); dispatcher event 6 reads **+0x28/+0x30** at `0x14366254e` (`0x143662556 cmp rdi,rsi`).
- Trigger below boundary: only `0x14337fdb0` bit 5 with **context 1** (`0x14337ff12..18 mov edx,6`); the one literal context-1 caller of `0x1433814e0` below boundary is `0x1438abb50` (`0x1438abbb1`, `0x1433814e0(obj, 1, 0x37fb0)`), not in the demolish chain. Demolish queues context 2, so **event 6 is not started by demolish**.

**Event 7 / `DestroySounds`**

- **NOT PRESENT in Anno 117:** `both about DestroySounds` (2026-12-30): 117 "not in the settings files; in all others: in no text file; exe: no DestroySounds". `SoundEmitter` 117 field list (`about SoundEmitter`) has 20 fields and none is `DestroySounds`; `properties-meta.xml` SoundEmitter block and `properties.xml` default block (lines 5991–6108) have no `DestroySounds`; reader `0x1428445a0` reads no such string. Dataset ordinal 7 at `datasets.xml` line **10280** is `UNTMoveStart` (`Id 7`), not a destroy list. No demolish path calls event 7; no 117 DestroySounds event exists to call.

**Other sound questions**

- **Size / kind:** no branch in the demolition sound chain chooses an event ordinal by building size or kind. The ordinal is fixed 50 for context 2; `0x143662160` chooses a template's SoundEmitter list by ordinal and asset/template (`assetGuid`) only; building size/kind can only change which asset/template (and therefore which `OBJ_SelfDestroy`/`BLD_MP_Destroy` Audio GUIDs) is listed in shipped `assets.xml`/`templates.xml` (shipped data side; not decoded as a formula here). In the multi batch call, the second argument is a 32-bit value from protected `0x14e115820(target_mode)` (not a building asset), so what sound list that protected call resolves is UNKNOWN.
- **Single / multi / row:** single target (`n <= 1`) → per-object flags `0x37fb0` (bit 5 set), batch call skipped (`0x142fe0597 jbe`). Multi target (`n > 1`) → direct objects get `0x37f90` (bit 5 clear, no per-object event 50) and one protected batch call with event 50 at averaged position and counts; objects on `0x142ce4d40` path get `0x3ffb0` (per-object event 50 + per-module via `0x37fb0`) and are not counted in the batch. `0x142fde810` `+0x220` path calls `0x142ce4d40` directly (flags `0x3ffb0`, event 50 per object/module; no batch call). Blueprint objects (`StateBits bit 5`) always take direct path; blueprint flag increments `B` (used for batch counts), not a sound choice.
- **Extra sounds in the removal chain:** none found as direct calls below boundary. `0x142fde810` and its `0x142fdeda0`/`0x142fdf5a0`/`0x142fdfdc0` modifier/warning helpers make no sound-helper calls (warning goes to protected `0x14da5fe20` show; whether that UI path plays a sound is UNKNOWN). Cursor/hover helpers `0x142fdc6c0`, `0x142fcfc00`, `0x142fcf250`, `0x142df57c0` have no sound calls. `collapse_smoke.cfg` (`0x1424d2030` state 5/6 spawn via `0x14255bd70`) contains one PARTICLE `dust_construction_small_01` and SEQUENCE tracks Type 2 (0..7166) and Type 1 (1167..7167) only, **no sound tracks**; no sound call in `0x1424d2030`/`0x143760880` below boundary. Health `OnDestruct` `0x14372f8a0` (bit 7, called with component 386 for objects with health config) has no direct sound-helper call in its readable body/call list (posts `ParticipantMessageEvent`, yield calc `0x143733ca0`; protected callees not read). `0x143380230` (bit 4 `ObjectDestroyedEvent`/`BlueprintStateChangedEvent`) has no direct sound-helper call. `0x142d16300` bit 8 may queue a related object `r12` via `0x143381e60` at `0x142d168bb` with the same context/flags; subsequent sound is in the protected helper/queue UNKNOWN (possible indirect event 50 only for `r12` if flags bit 5 set; not confirmed). Bit 2/3 dying-object path `0x143380820` is not reached by demolish flags (`0x37fb0`/`0x37f90`/`0x3ffb0` have bits 2,3 clear).
- **`0x143515ce0` global batch path:** not called by `0x142fde810`/`0x142fdfeb0`/`0x142ce4d40`/`0x143382050`/`0x143382190`/`0x1433814e0`/`0x14337fdb0`; its 20 direct callers are build-mode tools (event 15 cancel, 23/22 waypoint, event 3/1 build helpers, etc.) plus command handlers `0x14415a410` (`0x14415a6d4`) and `0x14415a790` (`0x14415aa4c`: `0x143515ce0(3, 50, asset, pos, count, ...)`, hash `0x823ed637` in `0x143d1ded0`, not the demolish target mode). So the scripted/network batch handler is a separate path from the demolish click; the clicked-tool multi path uses protected `0x14e1f6180` via `0x142ff76c0`, not `0x143515ce0`.

#### Formulas written out whole (units, sources, order, range)

- **F1. Demolish flags by target count (`0x142fe0508..0525`).** `n = q[arg6 + 0x10]` (u64 count of targets in the selection/rect record; `arg6 = q[target_mode + 0x1b8] + 0x40`); range 0..∞. `flags = (n <=u 1) ? 0x37FB0 : 0x37F90` (`cmp qword [r14+0x10],1`, `mov edx,0x37F90`, `mov eax,0x37FB0`, `cmovbe edx,eax`). Bit 5 (`flags & 0x20`) = sound path; bit 15 (`flags & 0x8000`) = component-346 module recursion; bits 4,7,8,9,10,11,12,13,14,16,17 are set in both; bit 6 and bits 0..3 clear.
- **F2. Context → event ordinal and helper call (`0x14337fdb0` bit 5, `0x14337ff0b..3d`).** Inputs: `u16(context)` (`arg2`), `u32(flags)` (`arg3`), object `obj`. If `((flags >> 5) & 1) == 0` → no sound call. Else:
  - `context == 1` → `event = 6` (`mov edx,6`);
  - `context == 2` → `event = 50` (`mov edx,0x32`);
  - any other context → no call.
  Then `r8 = qword [rsp+0C0h]` with byte at +4 set to 0 (`0x14337ff2a..32`), `rcx = obj`, call `0x1433838a0(obj, event, r8)` (thunk `jmp 0x14f1be8b0`, protected). Range of `event` in demolish: always 50 because `0x143382190` queues context `2` (`0x143382342 mov edx,2`).
- **F3. Module recursion and flags (`0x143382190` + `0x143382050`).** If `(flags & 0x8000) != 0` and component 346 exists, for each module handle `m` in `vt2(346,1)` vector: call `0x143382050(module_handle, flags & 0xFFFF7FFF)`. For `flags = 0x3FFB0` → modules get `0x37FB0` (bit 5 set, bit 15 cleared) and the main object keeps `0x3FFB0` (bit 5 + bit 15); both queue context 2 flags through `0x1511c24c0`. For direct demolish flags `0x37FB0`/`0x37F90` bit 15 is 0, so no module recursion in `0x143382190`.
- **F4. Multi-target batch call (`0x142fe0597..05f6`).** Let `n = q[arg6+0x10]`; `N = i[rsp+44h]` (count of loop entries reaching `0x142fe0534`, including entries whose direct `0x143382190` call was skipped by `r21==0`; objects routed through `0x142ce4d40` jump to `0x142fe0572` and are not counted); `B = i[rsp+40h]` (count among them with blueprint bit `(i[obj+0xb4] >> 5) & 1 != 0`); `Sx = Σ f[obj+0x9c]`, `Sz = Σ f[obj+0xa4]` over the same entries (`xmm7 += [rbp+0x9c]`, `xmm8 += [rbp+0xa4]` at `0x142fe0534/053c`, floats in tiles). If `n > 1` and `N > 0` and `[0x14746ed58] != 0` and `!= 8`:
  `id = 0x14e115820(target_mode)` (32-bit eax via thunk `0x142fd0730`; protected UNKNOWN);
  `pos = ( Sx / float(N), Sz / float(N) )` (`vcvtsi2ss` N, `vdivss xmm2,xmm7,Nf`, `vdivss xmm1,xmm8,Nf`, packed low x/high z into r9 via `vunpcklps`/`vmovq`; unit: tiles/object position units);
  `countBuild = N − B` (`sub r12d,esi`; int32 ≥ 0), `countBlueprint = B` (int32 ≥ 0), `blueprintFlag = 0`;
  call `0x14e1f6180([0x14746ed58]−8, id, 50, pos, N−B, B, 0)` (protected; body UNKNOWN). If any condition fails → no call.
- **F5. SoundEmitter dispatcher selection (`0x143662160(out, assetGuid, template, event u16)`).** `out` vector cleared at entry; `variant = i16(w[q[q:gs:[0x58]] + 0x198])`; `event = i16(arg4)`; if `template == 0` return empty. Selection:
  1. if `variant == 0xFFFF` → single-player switch (step 3);
  2. else if `q[0x14746ec98] == 0 || == 8` → **return empty** (`0x143662473 → 0x1436636e9`);
  3. else if `variant == u16(0x142e0e370())` (local player) → single-player switch;
  4. else if `(event − 2) >u 0x30` (i.e. event < 2 or event > 50) → single-player switch;
  5. else switch `event − 2` over MP cases: event 3 → +0x5F0 (`MultiplayerBuildingSounds/BLD_MP_Build`), event 2 → +0x608 (`BLD_MP_MoveStart`), event 4 → +0x638 (`BLD_MP_Upgrade`), event 14 → +0x620 (`BLD_MP_MoveSuccess`), **event 50 → +0x650 (`BLD_MP_Destroy`)**, event 20 → +0x668 (`BLD_MP_RuinRepaired`), event 24 → +0x680 (`BLD_MP_Downgrade`); every other event-2 → single-player switch. Copy the chosen vector's u32 GUIDs to `out`; if `out` is non-empty → return `out`.
  6. single-player switch: if `event >u 64` → return empty; switch `event`: **event 50 → template +0x40/+0x48 (`OBJ_SelfDestroy`)**; **event 6 → template +0x28/+0x30 (`OBJ_DestroyOrKill`)**; other events per Job 208 table; copy non-empty vector to out; if empty → empty result.
  For own single-player demolish (variant 0xffff/local player): event 50 reads `template+0x40`, event 6 reads `template+0x28`; for another player's MP action and non-empty list, event 50 reads `template+0x650`, else falls back to `+0x40`.
- **F6. SoundEmitter object player (`0x143661740(comp, assetGuid u32, event u16)`).** If `(b[comp+0x10] & 8) == 0` → return. `template = 0x142a13e90([0x14746f648].vt3())`; `out = 0x143662160(assetGuid, template, event)` (4 args). For each 32-bit `guid` in `out` with `guid != 0`: if `event == 12` → `0x14e20a790(session, guid)` (protected, events 12 only); else `0x143661880(comp, guid)` (`jmp 0x14fc95b50`, protected; comp + guid 32-bit audio event GUID). `0x1436620e0(out, assetGuid, event)` is the 3-arg global wrapper that calls the same dispatcher `0x143662160(out, assetGuid, template, event)`; it is used by `0x143515ce0`, not by the demolish target mode.
- **F7. Global batch `0x143515ce0(kind 0..17, event, assetGuid, pos, countBuild, countBlueprint, blueprintFlag)` (readable, NOT demolish).** `obj = (kind <= 17) ? q[0x145658be0 + 8*kind] : 0x145658c70`; `ChangeRTPCValue(WwiseID(SessionSoundConfig+0x958), float(countBuild), obj)`, `ChangeRTPCValue(WwiseID(+0x95c), float(countBlueprint), obj)`; `choice = blueprintFlag != 0 ? BlueprintSwitchChoice : (countBlueprint <= 0 ? BlueprintOffSwitchChoice : (countBuild <= 0 ? BlueprintSwitchChoice : BlueprintMixedSwitchChoice))`; `SetSwitch(group +0x38, choice, obj)`; material switches from `0x1432603e0(session+0xd0, pos, 0/1)`; `out = 0x1436620e0(assetGuid, event)`; for each `guid` call protected `0x14e1f4230(session, &params, guid, u16(kind), 0, 0)`. Caller `0x14415a790` passes `(3, 50, ...)`, separate scripted/network destroy path, not the demolish click.

#### Address / byte table (what code does in engine · viewer today read-only `rust/sound/src/rules_117.rs`/`rust/app/src/picture/` · finds again)

| Address · bytes / key | What code does in the engine | Viewer today (read-only) | Finds again |
|---|---|---|---|
| `0x1456f57d8` slots 13 `0x142fdc770`→`0x142fde810`, 12 `0x142fdc6c0` | Demolish target-mode vtable (tool 10; Target 2001044 Delete): slot 12 stores cursor object handle in rect record `+0x34`, slot 13 applies destruction rect | not used (`desk/plot.rs:61,888` right-click own removal; no sound) | vtable `0x1456f57d8`; factory `0x142fcead0` case 10 |
| `0x142fdc6c0` | Slot 12 cursor candidate: resolves object under cursor, comp 416 check, stores handle `q[rect+0x34]`; no sound call | not used | vtable slot 12; `q[rect+0x34]` |
| `0x142fde810` (1421 B; `0x142fdebc7 call 0x142fdfeb0`, `0x142fdeace call 0x142ce4d40`, `0x142fdec41 0x142fdeda0`, `0x142fdec52 0x142fdf5a0`, `0x142fdeaa5 0x142fdfdc0`) | `CTargetModeDemolish::ApplyDestructionRect`: selects warning/handle/object-loop/modifier paths by `+0x216..+0x220`; calls no sound helper itself | not used (`desk/plot.rs:888 takes()` removes laid/drawn only; `picture/mouse.rs:117 plot.takes()`) | string `0x1456f8130`; call site `0x142fdc770`; calls above |
| `0x142fdfeb0` (2104 B; `0x142fe0389 call 0x142ce4d40`, `0x142fe04fa call 0x1434efb10`, `0x142fe0508..0525`, `0x142fe05bb call 0x142fd0730`, `0x142fe05f6 call 0x142ff76c0`) | Demolish object loop: resolves handles, skips comp381/health warning, building-block `+0x88` → `0x142ce4d40`, else direct `0x143382190(obj, n<=1?0x37fb0:0x37f90)`, aggregates `N`/`B`/x/z, multi-target batch sound call event 50 | not used; `picture/mouse.rs`/`desk/plot.rs` have no loop or sound | calls at `0x142fe0389`, `0x142fe0525`, `0x142fe05f6`; immediates `0x37F90`/`0x37FB0`/`0x32` |
| `0x142fe0389` (`E8 B2 49 D0 FF`) | Call to `0x142ce4d40(target_mode, obj)` for non-blueprint building-block `+0x88` objects; jumps to loop end without batch counters | not used | call bytes; `0x1429f5210` block `+0x88` |
| `0x142fe04fa` (`E8 11 F6 50 00` call `0x1434efb10`, `0x1434efb10` tests `q[target+0x1c8]`, `areaWord`, mode 9) | Cached target-mode entry query decides whether direct `0x143382190` runs for non-blueprint objects; 0 skips destroy call (object still counted), exact mode 9 semantics not decoded | not used | call site; `0x1434f0690` refresh; `0x1434efb3a..b9d` |
| `0x142fe0508` `BA 90 7F 03 00`; `0x142fe0515` `49 83 7E 10 01`; `0x142fe051a` `B8 B0 7F 03 00`; `0x142fe051f` `0F 46 D0`; `0x142fe0525` `E8 66 1C 3A 00` | Flags choice `n<=1 ? 0x37FB0 : 0x37F90` and call `0x143382190(obj, flags)` | not used | exact bytes/immediates; `q[arg6+0x10]` count |
| `0x142fe0534` `vaddss xmm7,[rbp+9Ch]`; `0x142fe053c` `vaddss xmm8,[rbp+0A4h]`; `0x142fe0544` `FF 44 24 44`; `0x142fe054d` `FF 44 24 40` | Sums object x/z and increments `N` (all counted entries) and `B` (blueprint entries) | not used | bytes/offsets; terms of F4 |
| `0x142fe0597` `49 83 7E 10 01`; `0x142fe059c` `76 5D`; `0x142fe059e` `45 85 E4`; `0x142fe05a1` `7E 58`; `0x142fe05a3` `48 8B 05 AE E7 48 04`; `0x142fe05af` `48 8D 58 F8`; `0x142fe05b8` `49 8B CF`; `0x142fe05bb` `E8 70 01 FF FF`; `0x142fe05d4` `41 B8 32 00 00 00`; `0x142fe05da` `C6 44 24 30 00`; `0x142fe05df` `89 74 24 28`; `0x142fe05e3` `44 89 64 24 20`; `0x142fe05ec` `C4 C1 F9 7E C1`; `0x142fe05f1` `8B D0`; `0x142fe05f3` `48 8B CB`; `0x142fe05f6` `E8 C5 70 01 00` | Multi-target batch sound call: guards `n>1`, `N>0`, session valid; builds `id` from protected `0x14e115820(target_mode)`, `event=50`, averaged `(x,z)`, `countBuild=N-B`, `countBlueprint=B`, flag 0; calls protected `0x14e1f6180` | not used; no sound in viewer removal | bytes at call site; F4; thunks below |
| `0x142fd0730` `E9 EB 50 14 0B` | 5-byte thunk `jmp 0x14e115820` (protected ≥ boundary; body UNKNOWN); receives `target_mode` and returns 32-bit `id` | not used | bytes; callers `0x142fd5010`, `0x142fdfeb0`, `0x142fe12c0`, `0x14369fc00` |
| `0x142ff76c0` `E9 BB EA 1F 0B` | 5-byte thunk `jmp 0x14e1f6180` (protected; body UNKNOWN); global batch play called with 7 args; same thunk also used by move click `0x142fe1cb3` event 2, placement `0x14351ef73` event 3/14, upgrade `0x1436a0112` event 5 / `0x1436a06d4` event 4/24 | not used | bytes; call sites; `callers 0x142ff76c0` |
| `0x142ce4d40` (1599 B; `0x142ce5181 lea rax,[0x143382050]`; `0x142ce518c mov dword [rbp+28h],0x3FFB0h`; `0x142ce51a9 call 0x142d6fa10`; `0x142ce5302 BA B0 FF 03 00`; `0x142ce530e call 0x143382050`) | Destruction context for one object/building; ends in `0x143382050(handle, 0x3FFB0)` either as queued functor via `0x142d6fa10` or direct call; flags bit 5 + bit 15 set; no direct sound call | not used | callers `0x142fde810`, `0x142fdfeb0`, `0x142ce0080`; immediate `0x3FFB0`; call site |
| `0x143382050` (109 B; `0x143382070 call 0x143176430(...,127)`, `0x14338207f call 0x143382190`) | Resolves handle, calls `0x143382190(obj, flags)`, clears hovered handle `+0x87c` via protected `0x14f8ffc70` | not used | call at `0x14338207f`; `callers 0x143382050` |
| `0x143382190` (466 B; `0x14338219f 0F BA E2 0F`, `0x1433821a3 73 4E`, `0x1433821b0 FF 50 10`, `0x1433821db E8 70 FE FF FF`, `0x1433822bf..333` property 341 path, `0x143382342 BA 02 00 00 00`, `0x143382354 E8 F7 26 A4 00`) | Destroys object: bit 15 recurses component 346 modules with `flags & 0xffff7fff` = `0x37FB0`; snap `0x14e865400`; property-341 special path posts events and returns; else queues ctx+`context=2`+flags via thunk `0x143dc4a50` | not used | bytes/immediates; component `346` (`0x15a`); queue site `0x143382354` |
| `0x143dc4a50` `E9 6B DA 3F 0D` | Thunk `jmp 0x1511c24c0` (protected ≥ boundary; queue body UNKNOWN); called from `0x143382190` (`0x143382354`) and `0x143381e60` (`0x143381f22`) | not used | bytes; both call sites; `0x1511c24c0` UNKNOWN |
| `0x1433814e0` (966 B; `0x143381569 call 0x14337fdb0`; `0x1433816e5` area binary search; `0x143381809 call 0x14e361a70`; `0x14338182f call 0x14306d080`) | Readable destruct: logs context, calls `0x14337fdb0(obj, context, flags, out)`, removes pointer from area list/bit, renderer removal; no direct sound helper call | not used | string `0x1457300e0`; call at `0x143381569`; callers list (28) |
| `0x143381e60` (316 B; strings `0x14572fe68`/`0x14572fe90`, `0x143381f22 call 0x143dc4a50`) | `CGameObject::DestructNextGameTick`: logs `"Destruct next GT with context {} ({})"`, queues destruction record via protected `0x1511c24c0`; no direct sound call | not used | log strings; call site; `0x142d16300` at `0x142d168bb` |
| `0x14337fdb0` (1151 B; `0x14337ff0b C1 E8 05`; `0x14337ff0e A8 01`; `0x14337ff10 74 30`; `0x14337ff12 66 83 FD 01`; `0x14337ff18 BA 06 00 00 00`; `0x14337ff1f 66 83 FD 02`; `0x14337ff25 BA 32 00 00 00`; `0x14337ff2a 44 88 A4 24 C4 00 00 00`; `0x14337ff32 4C 8B 84 24 C0 00 00 00`; `0x14337ff3d E8 5E 39 00 00`) | Destruct flag dispatcher: bit 5 (flags bit 5) picks event 6 for context 1 or event 50 for context 2 and calls `0x1433838a0(obj, event, r8)`; other context no call; other bits handle events/health/area/field/collapse; no direct sound helper calls | not used | bit tests/immediates `6`/`0x32`; call site `0x14337ff3d`; `callers 0x14337fdb0` (`0x1433814e0` only) |
| `0x1433838a0` `E9 0B B0 E3 0B` | 5-byte thunk `jmp 0x14f1be8b0` (protected ≥ boundary; body UNKNOWN); callers `0x14337ff3d` (bit 5), `0x143382d74`, `0x14338648d`, `0x14338656c`, `0x143386d37`, `0x14338734a` | not used | bytes; `callers 0x1433838a0` |
| `0x14f1be8b0` (protected ≥ `0x1478ed000`, in `.code`) | Thunk target of `0x1433838a0`; body **UNKNOWN/not read**; job 213/checks say component 733, StateBits `&0x21`, session counter `<100`, fallback asset GUID, call `0x143661740` — those are INFERRED, not proven below boundary | not used | thunk at `0x1433838a0`; `.code` section starts `0x1478ed000` |
| `0x143661740` (308 B; `0x14366175d F6 41 10 08`; `0x143661761 0F 84 DF 00 00 00`; `0x14366177c E8 0F 27 3B FF`; `0x143661794 E8 C7 09 00 00`; `0x1436617bd 66 83 FD 0C`; `0x1436617f9 E8 82 00 00 00`) | SoundEmitter event player on component: requires `b[comp+0x10]&8`, resolves template `0x142a13e90([0x14746f648].vt3())`, calls dispatcher `0x143662160(&out, assetGuid, template, event)`; loops Audio GUIDs: event 12 → protected `0x14e20a790`, else `0x143661880(comp,guid)` | not used; `rust/sound/src/rules_117.rs` has no event player by component/call | bit test `F6 41 10 08`; call dispatcher `0x143661794`; call `0x1436617f9`; `callers 0x143661740` |
| `0x142a13e90` (314 B) | Resolves SoundEmitter template from `[0x14746f648].vt3()` (Session/config object); no playback itself | not used | call at `0x14366177c` and `0x143662114` |
| `0x143662160` (5888 B; `0x1436621bf 45 0F BF 3C 17`; `0x1436621cb 66 41 83 FF FF`; `0x1436621d0 0F 84 93 00 00 00`; `0x1436621e1` loads `[0x14746ec98]`; `0x1436621eb/1f5` empty return `0x143662473`; `0x1436621ff call 0x142e0e370`; `0x14366220a 41 8D 46 FE`; `0x14366220e 83 F8 30`; `0x143662229 FF E1`; `0x14366230e 48 8B B5 58 06 00 00`/`0x143662315 48 8B BD 50 06 00 00`; `0x14366254e` reads `[rbp+30h]`/`[rbp+28h]`; `0x14366258e` reads `[rbp+48h]`/`[rbp+40h]`) | SoundEmitter dispatcher `(out, assetGuid, template, event u16)`; 4 args; variant from `w[session+0x198]`; MP event 50 reads +0x650 (`BLD_MP_Destroy`) then fallback single +0x40 (`OBJ_SelfDestroy`); event 6 reads +0x28 (`OBJ_DestroyOrKill`); single switch table base `0x14366375c` (`0x143662280`); invalid session with non-0xffff variant returns empty | not used; `rules_117.rs:465` comment references table `0x14366375c` | switch table `0x14366375c`; MP jump `0x143662229`; single jump `0x14366228b`; reads above |
| `0x143661880` `E9 CB 42 63 0C` | 5-byte thunk `jmp 0x14fc95b50` (protected ≥ boundary; playback body UNKNOWN); called from `0x1436617f9` | not used | bytes; `callers 0x143661880` |
| `0x1436620e0` (116 B; `0x14366212a call 0x143662160`) | Global event resolver `(out, assetGuid, event)` → template `0x142a13e90` → dispatcher `0x143662160(out, assetGuid, template, event)`; used by `0x143515ce0`/`0x142ff7870`, not demolish | not used | calls; `callers 0x1436620e0` |
| `0x143515ce0` (1079 B; `0x143515d24` asset 43597 cfg, `0x143515da4` CSoundManager vt48, `0x143515deb..e22` RTPCs/table `0x145658be0`, `0x143515eee` blueprint switch, `0x143515f48/5f75` material switch, `0x14351602c call 0x1436620e0`, `0x14351605a call 0x14e1f4230`) | Global/batch pre-play formula F7; **not called by demolish**; callers are 20 build-mode tools/command handlers; `0x14415a790` at `0x14415aa4c` calls `(3,50,...)` (separate scripted/network destroy path via dispatcher `0x143d1ded0` hash `0x823ed637`) | not used | arg order `(kind,event,assetGuid,pos,countBuild,countBlueprint,flag)`; `callers 0x143515ce0`; table `0x145658be0`/default `0x145658c70` |
| `0x1428445a0` (15006 B; `0x1428449d9` tag `OBJ_DestroyOrKill`@0x14565fc38; `0x142844cb6 call 0x1427aa7e0` to `home_8+0x28`; `0x142844d55 lea rdi,[0x14565fc50]`; `0x142845042 call 0x1427aa7e0` to `home_8+0x40`; `0x14284743b` tag `MultiplayerBuildingSounds`@0x145660d10; `0x14284746a lea rcx,[rsi+5F0h]`; `0x142847471 call 0x1428409f0`) | SoundEmitter XML reader: fills template `+0x28` = `OBJ_DestroyOrKill`, `+0x40` = `OBJ_SelfDestroy`, `+0x5f0` = `MultiplayerBuildingSounds`; reads no `DestroySounds` tag | `rust/sound/src/index.rs:98-152` generic SoundEmitter parser; `rules_117.rs` lists only active/moving/destroyed | tag strings `0x14565fc38/0x14565fc50/0x145660d10`; offsets `+0x28/+0x40/+0x5f0`; call site `0x142847471` |
| `0x1428409f0` (8195 B; `0x142841b2a s_1b8="BLD_MP_Destroy"@0x14565fb38`; `0x142841bad/baf` clears `q[arg1+0x68]=q[arg1+0x60]`; `0x142841e7f call 0x1427aa7e0(arg1+0x60,...)`) | Sub-reader for `MultiplayerBuildingSounds` (base template+0x5f0): fields +0x00 BLD_MP_Build, +0x18 MoveStart, +0x30 MoveSuccess, +0x48 Upgrade, +0x60 BLD_MP_Destroy (=template+0x650), +0x78 RuinRepaired, +0x90 Downgrade | not used | tag strings `0x14565fb88/fb98/fb60/fb78/fb38/fb48/fc60`; offsets; call `0x142847471` |
| `0x142843180` (2932 B; `0x142843242` tag `OBJ_DestroyOrKill`; `0x1428432cd` tag `OBJ_SelfDestroy`) | Secondary SoundEmitter XML list reader also recognises `OBJ_DestroyOrKill`/`OBJ_SelfDestroy`/`OBJ_Active`/`OBJ_Select` etc.; template offset layout above proven in `0x1428445a0` | not used | tag strings `0x14565fc38/0x14565fc50`; caller `0x1429d7894` |
| `0x1434efb10` (150 B; `0x1434efb19 cmp [rcx+30h],dx`; `0x1434efb31 call 0x1434f0690`; `0x1434efb3a..b9d` result) + `0x1434f0690` (263 B; calls `0x1434f0330`, `0x142a1e390`) | Cached target-mode entry query (refresh via `0x1434f0690`); at `0x142fe04fa` mode 9 returns 0 → direct `0x143382190` skipped for non-blueprint (object still counted); exact meaning of mode 9 not decoded | not used | offsets `+0x2c/+0x30/+0xb/+0x28`; call `0x142fe04fa` |
| `0x14372f8a0` (1379 B; string `rdgs::CPropertyHealth::OnDestruct` 0x145754110; `0x14372fbc0 ParticipantMessageEvent`; `0x143733ca0`) | Health `OnDestruct` (flag bit 7): participant message/yield; called from `0x14337fdb0` bit 7 when health comp 386/config present; no direct sound-helper call in readable body/call list | not used | string; call `0x14337ff75`; callers `0x14337fdb0`, `0x1437b09a0` |
| `0x143380230` (1510 B; strings `BlueprintStateChangedEvent` 0x14572f768, `rdgs::events::ObjectDestroyedEvent` 0x145730148) | Destruct helper (flag bit 4): fires blueprint/object-destroyed events; no direct sound-helper call | not used | strings; call `0x14337ff04` |
| `0x143703830` / `0x1433810a0` / `0x142cde880` / `0x142d16300` / `0x14340f9c0` / `0x143801b90` / `0x14306ea50` (bit 12/13/11/8/17/16/9 callees) | Field polygon removal / selection cleanup / field grid / area-neighbour refresh / session removal / context-1 extra / dying-object path; readable call lists contain no sound-helper calls. `0x142d16300` can call `0x143381e60(r12, context, flags)` at `0x142d168bb` for a related object `r12` (queued destruction; subsequent sound UNKNOWN) | not used | call sites in `0x14337fdb0` (`0x14337ffb2`, `0x14338016f`, `0x1433800e3`, `0x14338011e`, `0x1433801a8`, `0x14338013b`); `0x142d168bb` |
| `0x1424d2030` (2584 B; `0x1424d27e2` state 5/6; `0x1424d28bd call 0x14255bd70`) | Visual-state record spawner; state 5/6 spawns `collapse_smoke.cfg` scaled by MeshRadius; no sound track, no sound-helper call | `rust/app/src/dusty.rs:78-89` uses `collapse_smoke.cfg` as `OF_117.burst` show burst only | bytes `41 80 EC 05 41 80 FC 01`; strings `0x14558ab10`; cfg extracted |
| `0x143150510` (899 B; strings `-{0}`/`+{0}`) | Build-mode cost/refund label/preview helper called from `0x142fde810` at `0x142fdeced`; no sound-helper call | not used | call site; strings `0x14570bd40/0x14570bd50` |
| `0x1438abb50` (207 B; `0x1438abbb1 call 0x1433814e0(r2,1,0x37FB0)`) | Outside demolish: context-1 destruct caller that triggers event 6 `OBJ_DestroyOrKill`; not reachable from demolish target mode | not used | call site; caller list |
| **Protected ≥ `0x1478ed000` (bodies NOT read; UNKNOWN)** `0x14f1be8b0`, `0x1511c24c0`, `0x14fc95b50`, `0x14e1f6180`, `0x14e115820`, `0x14e1f4230`, `0x14e20a790`, `0x148132bf0`, `0x14f8ffc70`, `0x14fe36770`, `0x14a27b610` | Destruct helper / deferred queue / playback / global batch / target-mode id getter / global play / property-341 event / hover clear / health permission / state spawner; bodies UNKNOWN, not cited | not used | thunk/call sites above; `.code` starts `0x1478ed000` (`117 sections`) |

#### Shipped checks (all read today from installed 117 files)

- **`DestroySounds`:** `both about DestroySounds` → 117 "not in the settings files; in all others: in no text file; exe: no DestroySounds". `SoundEmitter` 117 property (`about SoundEmitter`, `properties-meta.xml` 44734–459xx) lists `OBJ_Active`, `OBJ_DestroyOrKill`, `OBJ_SelfDestroy`, `OBJ_Select`, `ConstructionSounds`, `ConstructionStreetSounds`, `UnitSounds`, `ShipUnitSounds`, `LandUnitSounds`, `ProjectileSounds`, `WeaponSounds`, `OBJ_Spawn`, `IncidentSounds`, `OBJ_RuinedOwned` + 10 more — **no `DestroySounds`**.
- **Dataset `SoundEmitterTypes`:** extracted `data/base/config/game/datasets.xml` 25,301 lines; `Name SoundEmitterTypes` line **10248**, `Id 329`; 65 items, ordinals 0..64; item ordinal **6** `<Name>OBJDestroyOrKill</Name>` line **10276** (`Id 6`); item ordinal **7** `<Name>UNTMoveStart</Name>` line **10280** (`Id 7`); item ordinal **50** `<Name>OBJSelfDestroy</Name>` line **10455** (`Id 57` — ordinal ≠ Id). Ordinals 0..5: OBJActive, BLDBuildFail, BLDMoveStart, BLDBuild, BLDUpgrade, BLDUpgradeFailed; names lack the underscores used in XML tags.
- **`properties-meta.xml`** (extracted 70,390 lines): `Property SoundEmitter` line **44734**; `OBJ_DestroyOrKill` line **44748**; `OBJ_SelfDestroy` line **44759**; `MultiplayerBuildingSounds` line **45474**; `BLD_MP_Destroy` line **45522**; `DefaultValues` MultiplayerBuildingSounds block line **46070**.
- **`properties.xml`** (extracted 433,102 bytes): `DefaultValues > SoundEmitter` lines **5991–6108** has `OBJ_Select` 43751, ConstructionSounds defaults, ConstructionStreetSounds defaults, LandUnitSounds cooldowns, `OBJ_RuinedOwned` 43750, `OBJ_RuinedNotOwned` 131550, `OBJ_Repaired` 43749, `OBJ_Repairing` 43877, `OBJ_ConnectedToStreet` 50302, `MultiplayerBuildingSounds` block lines **6085–6106** (only `BLD_MP_MoveStart` 129579, `BLD_MP_Upgrade` 51771, `BLD_MP_RuinRepaired` 51733, `BLD_MP_Downgrade` 51770), `MaterialType NONE`. **No `OBJ_SelfDestroy`, `OBJ_DestroyOrKill`, `BLD_MP_Destroy` default** (missing list → empty list / no sound; no `SessionSoundConfig` fallback).
- **Assets/templates counts and examples (`both about` today):** `OBJ_SelfDestroy` 397 elements in assets.xml + 64 in templates.xml (examples: asset 23996 "Street Roman Paved Road" line 14887 `Sound 51750`; template Monument line 5089 `Sound 51725`; Production line 5232 `51729`; Production Area line 5373 `51731`; most frequent 51727×72, 141283×50, 141299×42, 54858×20). `BLD_MP_Destroy` 371 assets + 64 templates (asset 153389 line 7940 `68988`; template Monument line 5128 `50031`; Production line 5296 `51728`). `OBJ_DestroyOrKill` **377** assets + 66 templates today (old job 213 says 375; see corrections; asset 153389 line 7881 `68987`; template Monument line 5084 `43748`). Audio asset GUIDs are resolved to Wwise events by the shipped audio data (not re-decoded here).
- **`collapse_smoke.cfg`** (extracted 2,909 B): one PARTICLE `dust_construction_small_01` (`data/base/graphics/library/effects/air/rdp/dust_construction_small_01.rdp`), TimeScale 1.2, Scale 0.3, Alpha 0.25, SoftParticlesEnabled 1; SEQUENCE TrackID 4 Type 2 0..7166, TrackID 5 Type 1 1167..7167; **no sound track / no Type 3 / no Wwise reference**.

#### Old-doc corrections (cards read again today; old docs NOT edited here)

- **Job 208, sound.md 3478 / 3502–3506 formula 7+8 — partly WRONG/refined, 2026-12-30:** `0x143661740` calls `0x143662160(out, assetGuid, template, event)` with **4 arguments**; there is no 5th `0xffff`/variant argument. The variant comes from `w[q[q:gs:[0x58]] + 0x198]` (`0x1436621bf`), compared with `0x142e0e370()`; `0x1436620e0` also calls with 3+dispatcher 4 args. MP event 50 reads **template +0x650 = `MultiplayerBuildingSounds/BLD_MP_Destroy`** (`0x14366230e`), not `+0x6a0` (which is `OBJ_DamageStage_01`); event 6 has no MP branch → single **+0x28**; event 50 single **+0x40**; if MP list empty event 50 falls back to +0x40. Also invalid session (`[0x14746ec98]` 0/8) with a non-0xffff variant **returns empty** (`0x143662473 → 0x1436636e9`), not single-player fallback. Confirmed today: `0x143661740` component gate `b[comp+0x10]&8`, template `0x142a13e90`, dispatcher calls, `0x143661880` → protected `0x14fc95b50`.
- **Job 208, sound.md 3489 / 3533 and 2778 — answered/refined, 2026-12-30:** event 50 is not only in the batch command handler. Below boundary `0x14337fdb0` bit 5 prepares event 50 (context 2; event 6 for context 1) and calls thunk `0x1433838a0` → protected `0x14f1be8b0`; and the multi-target demolish object loop calls thunk `0x142ff76c0` → protected `0x14e1f6180` with event 50, averaged position, `countBuild=N−B`, `countBlueprint=B`, flag 0 at `0x142fe05f6`. The final playback/component gating inside protected `0x14f1be8b0`/`0x14e1f6180` remains UNKNOWN. Direct `0x143515ce0` is not called by demolish; its `(3,50,...)` caller `0x14415a790` at `0x14415aa4c` is the separate command handler (hash `0x823ed637` in `0x143d1ded0`).
- **Job 213, `ANNO117-OBJECT-CONDITION-BITS.md` 4832 / 4855 / 4918–4919 — partly WRONG/not below boundary, 2026-12-30:** `0x14f1be8b0` is at `0x14f1be8b0` = 5,622,196,400 `>= 0x1478ed000` = 5,495,508,992 (`.code`); its body (`test b[arg1+0xb4],0x21`, call `0x143661740` at `0x14f1be930`, comp 733, StateBits &0x21, session+0xfc<100, asset GUID fallback) lies above the boundary and is **not cited/proven below boundary**; the checks note at line 4839 already marks it INFERRED. Below boundary today: `0x14337ff3d` calls thunk `0x1433838a0` (`jmp 0x14f1be8b0`) with `edx=0x32`/`6`. **Confirmed:** single/multi flags `0x37FB0`/`0x37F90` (`0x142fe0508..051f`), multi direct path bit 5 clear, `0x3FFB0` path bit 5 + bit 15 set, modules via `0x1433821db` with `& 0xffff7fff`, `OBJ_SelfDestroy` tag `+0x40` (`0x14366258e`), no `DestroySounds` in 117. **Correction:** event 6 `OBJ_DestroyOrKill` is context 1 only; `OBJ_DestroyOrKill` count today is **377 assets / 66 templates** (old line 4912 said 375/66); add `BLD_MP_Destroy` 371 assets / 64 templates. **Addition:** job 213's "no `0x143515ce0` MultiAction global path is called" is true for direct `0x143515ce0`, but the multi-object demolish loop does call protected global-batch thunk `0x142ff76c0` (`jmp 0x14e1f6180`) at `0x142fe05f6` with event 50 and counts/avg position (body UNKNOWN). `0x142fde810` / `0x1433814e0` no direct sound call confirmed.
- **Job 213, line 4912 — count correction, 2026-12-30:** `OBJ_SelfDestroy` 397 assets + 64 templates confirmed; `OBJ_DestroyOrKill` **377** assets + 66 templates today (was 375); `BLD_MP_Destroy` 371 assets + 64 templates noted.
- **Job 208, sound.md 3558 and `rust/sound/src/rules_117.rs:10` comment — WRONG address, 2026-12-30:** `0x14337e560` in 117 lies inside the function starting `0x14337e2d0` (`CGameObject::Move`), not a destroy function; there is no below-boundary `0x14337e560` destroy entry. The readable destruction path is `0x1433814e0` → `0x14337fdb0`; event 6 is context-1 only, event 50 context-2 demolish (thunk to protected helper). `rules_117.rs` mapping `What::Ruined|Shot` to `obj_destroyorkill` is a viewer lead, not the demolish event 50.
- **Job 208, sound.md 3478/3491/3512 — confirmed 2026-12-30:** `0x143661740` comp gate `b[comp+0x10]&8`, `0x142a13e90([0x14746f648].vt3())`, dispatcher event 50 template `+0x40`/`+0x28` mapping, `0x143661880` → protected `0x14fc95b50`, `0x143515ce0` arg order/global table/formula, `0x14415a790` `(3,50,...)`. `0x143661740` calls `0x143661880` at `0x1436617f9`; event 12 `0x14e20a790` only.

#### Viewer gaps (read-only `rust/sound/src/rules_117.rs`, `rust/app/src/picture/`, `rust/sound/src/library.rs`, `rust/app/src/desk/plot.rs`)

- `rust/sound/src/rules_117.rs:45` `DESTROYED = "obj_destroyorkill"`; `:471-493 happens()` only maps `Built`→`constructionsounds/bld_build`, `Upgraded`→`constructionsounds/bld_upgrade`, `Ruined|Shot`→ruin lists/`obj_destroyorkill`; no `What` for taken-away/demolished and no `obj_selfdestroy`/`bld_mp_destroy` mapping. `:524-526 lists()` returns only `obj_active`, `unitsounds/unt_movestart`, `obj_destroyorkill`; `rust/sound/src/library.rs:518` filters loaded lists with `rules.lists()` (others only appear as `extras` UI), so `OBJ_SelfDestroy`/`BLD_MP_Destroy` are not played by the viewer.
- `rust/sound/src/happens.rs:17-51` `What` enum has no demolish/removal variant (only Ruined/Shot/Implodes/Lands/Knocks/Blows/Pulls etc.).
- `rust/app/src/picture/`: no demolish path; `picture/mouse.rs:112-119 lays()` right button calls `plot.takes()`; `desk/plot.rs:888-909 takes()` removes the laid building or drawn field from `laid`/`drawn` only, no sound call; `desk/plot.rs:61` HOW text is ours; `picture/feels.rs:8,23,41,138-139` only sends `What::Pulls`/`Blows`/`Erupts`/`Shakes` for show wind/hole/volcano and camera thud, not building removal; `dusty.rs:78-89 OF_117.burst` uses `collapse_smoke.cfg` as a show burst only.
- Gap: `rust/app/src/picture/`/`rust/sound` plays nothing for removal in Anno 117. To follow the game's own sound, the viewer needs a demolish event on the single-object path mapped to the object's `SoundEmitter/OBJ_SelfDestroy` (event ordinal 50) or, if the protected helper's actual list turns out different, whatever `0x14f1be8b0` resolves (UNKNOWN); list source is the asset/template `OBJ_SelfDestroy` (397 assets/64 templates, no default), not `obj_destroyorkill`; MP/other-player uses `BLD_MP_Destroy` if present; multi-target path would use batch event 50 at average position/counts (protected semantics UNKNOWN); timing of playback relative to state-5 collapse belongs to parent job 217(d).

#### UNKNOWN / not read

- Protected ≥ `0x1478ed000` (`.code`): `0x14f1be8b0` (thunk target of `0x1433838a0`; comp733/StateBits `&0x21`/session counter/asset GUID/plays event 50 on comp733 — inferred from job 213, not proven below boundary), `0x1511c24c0` queue body (whether/when it calls `0x1433814e0(obj, 2, flags)`), `0x14fc95b50` playback wrapper, `0x14e1f6180` multi-batch callee (which global sound object/list, RTPCs/switches), `0x14e115820` target-mode id getter, `0x14e1f4230`, `0x14e20a790`, `0x148132bf0`, `0x14f8ffc70`, `0x14fe36770`, `0x14a27b610`, `0x14da5fe20` warning show (whether UI sound).
- Below boundary not decoded/uncertain: `0x1434efb10` mode 9 meaning; `0x142d16300` related object `r12` identity/conditions and sound consequence of its queued destruct; exact branches/timing of `0x142ce4d40` early returns; `0x142fdeda0`/`0x142fdf5a0` modifier UI effects; property-341 special path semantics beyond entries 6/7/8; net effect/asset-GUID source of multi batch protected call; whether `0x14372f8a0`/protected callees play any incidental sound; final Wwise event selection per asset/template and size/kind inside audio data; exact moment the queued destruct runs relative to state 5 (parent job 217d). No game frame or sound observed; static exe/data only.

**Ran 2026-12-30:** `both about`/`117 about` (`0x142fde810`, `0x142fdfeb0`, `0x142ce4d40`, `0x143382050`, `0x143382190`, `0x1433814e0`, `0x14337fdb0`, `0x14f1be8b0`, `0x143661740`, `0x143662160`, `0x1436620e0`, `0x143661880`, `0x143515ce0`, `0x1434efb10`, `0x1428445a0`, `0x14372f8a0`, `0x143380230`, `0x143381e60`, `0x1438abb50`, `0x142ff76c0`, `0x142fd0730`, `0x143382370`, `0x14415a790`, `0x142fde360`, `0x143150510`, `0x1434f0690`, `0x1434ef100`, `0x1434eefb0`, `0x142fd2f90`, `DestroySounds`, `OBJ_SelfDestroy`, `OBJ_DestroyOrKill`, `BLD_MP_Destroy`, `SoundEmitterTypes`, `GlobalSoundGameObjects`, `OBJ_DamageStage_01/02`, `SoundEmitter`, `2001044`, `2001042`); `117 short`/`code`/`callers` on the functions above; `117 files` extracted `datasets.xml`, `properties.xml`, `properties-meta.xml`, `collapse_smoke.cfg` into scratch (`job217a/data`, deleted after checks). Static only; no viewer, game, Binary Ninja or runtime run.

---

### Job 217B — Anno 117: shipped sound data for taking a building away, size/kind selection and viewer (2026-12-30, installed `Anno117.exe` build 390 below `0x1478ed000` + shipped 117 `maindata`; PROVEN unless marked)

> **Target:** paste under `## Job 217` in `docs/shared/fixes/sound.md`. Scope of this piece: shipped `assets.xml`, `templates.xml`, `properties.xml`, `properties-meta.xml`, `datasets.xml`, `audio_generated.xml`, bank metadata `1412296107.{xml,txt,json}` + `soundbanksinfo.xml`, plus the exe facts needed to check `SoundEmitterTypes` / template offsets and the read-only viewer. Exe click path and sound start timing belong to the other Job 217 subagents; timing is only quoted here as bank attributes. Every exe read today is below `0x1478ed000`; protected bodies `>= 0x1478ed000` are **UNKNOWN**, not read. Static only, no game/viewer run.

#### Short answer

- Anno 117 has **no `DestroySounds`** (not in 117 files, not in 117 exe; `about DestroySounds` gives only Anno 1800; `DestroySounds` absent also from `properties-meta.xml`). The single-player player-demolish click (context 2; `0x14337fdb0` bit 5 at `0x14337ff3d` calls thunk `0x1433838a0` with event 50, context 1 → 6; protected body `0x14f1be8b0` is at/above `0x1478ed000` UNKNOWN) starts **SoundEmitter event ordinal 50 = `OBJSelfDestroy` (dataset `<Id>` 57)**, which reads the asset's `SoundEmitter/OBJ_SelfDestroy` list at template offset **`+0x40`** (`0x14366258e` reads `q[arg3+0x40..0x48]`). Context 1 in the caller's context branch uses **ordinal 6 = `OBJDestroyOrKill` (dataset `<Id>` 6)**, offset **`+0x28`** (`0x14366254e` reads `q[arg3+0x28..0x30]`).
- The sound is stored per **asset or template** in `assets.xml` / `templates.xml`: `<Values><SoundEmitter><OBJ_SelfDestroy><Item><Sound>GUID</Sound></Item>...`. There is **no global default** in `properties.xml` (its `DefaultValues/SoundEmitter` lines 5991-6108 set no `OBJ_SelfDestroy`, no `OBJ_DestroyOrKill`, no `OBJ_RuinedByCombat`, no `BLD_MP_Destroy`). Missing (or explicitly emptied) list = **silence**.
- Counts (`OBJ_SelfDestroy`, extracted today): **397** `<OBJ_SelfDestroy>` tags in `assets.xml` = **395** list elements + **2** self-closing `<OBJ_SelfDestroy />`; of the 395, **393** have Sound items (**404** Sound items because 11 ships list two in order) and **2** hold an empty `<Item />`; **64** template elements in `templates.xml`; **31 distinct Audio assets** are referenced (29 from asset entries, 12 from templates, 2 template-only: 50108 and 43752). By the viewer's inheritance rule (`rust/sound/src/index.rs`: own → base-asset chain → template → `properties.xml`) **1,034 of 42,424 assets** have a non-empty effective `OBJ_SelfDestroy` (4 explicit empties block inherited sounds: assets 44028, 121343 with `<Item />` and 160583, 185909 with `<OBJ_SelfDestroy />`); 41,390 have none.
- **What chooses another sound:** in shipped data it is **not a numeric size formula and not random/weights**; each asset/template stores the Audio GUID explicitly. Templates give the kind default; assets override per asset. The chosen event *name* carries size/material/family (`building_small/medium/large/small_wood`, `building_water_small/medium/large/small_wood`, `fortification_stone_wall/wood_wall/wood_tower/wood_gate`, `ornament_stone/foliage/marble/wood`, `street_dirt/stone/wood/marble`, `field`, `farm_module`, land/ship units). Inside the Wwise event the media is a **SwitchContainer** on `sw_building_size`, `sw_material_type_environment_only`, `sw_ui_building_blueprint` (or `sw_street_type` for streets); each event carries `ActionSetSwitch` (`0x1901`) entries setting its own size/material/street value. No region tag/field selects the list or appears in these events' switch containers; ground material (`env_eo_*`) varies the media via the material switch (set by plain code, job 195 lead).
- **Multiplayer / other player's building:** the same event ordinal 50 in the dispatcher's MP branch reads template **`+0x650` = `MultiplayerBuildingSounds/BLD_MP_Destroy`** (`0x14366230e` reads `q[arg3+0x650..0x658]`), a separate list: **371 assets + 64 templates, 32 distinct Audio assets** (26 `_ntp_start` + 6 `_tp_start` reused; MaxAttenuation 30 vs 170, OneShot). No `SoundEmitterTypes` ordinal exists for it. For single-player (`variant==0xffff` or local player) the dispatcher skips the MP branch and uses `OBJ_SelfDestroy`.
- **Multi-object / rect:** shipped data has no separate rect/one-building list. Same per-asset `OBJ_SelfDestroy` via event 50; direct multi-object objects (flags `0x37f90` bit 5 clear) get no per-object event 50 but the loop end `0x142fe05f6` makes a protected batch call with event 50, averaged position and counts (Job 217A proved; see 217A), modules recurse, batch scripted destroy uses the global pre-play `0x143515ce0(kind 3 = BuildModeDestruct, event 50, …)` which sets two MultiAction RTPCs and blueprint/material switches (job 195/208 formula, parts re-read today; see F4). A separate global setting exists for an **empty destruction rect**: `SessionSoundConfig/DestructRectFallback` = **43975** (`evt_ux_3d_construction_build_fail_start`, WwiseID 1584067163; assets.xml line 73951, properties-meta line 44315, reader `0x142810a20` stores at record `+0x928`); its 117 consumer below the boundary was not found by me (**UNKNOWN**; other subagent/parent).
- **Viewer (read-only; not edited):** nothing maps building removal to `obj_selfdestroy`; `What` has no removal variant; `rules_117.rs` only maps `Ruined/Shot` to `obj_ruinedowned`/`obj_ruinedbycombat`/`obj_destroyorkill`; right-click in `plot.rs`/`picture/mouse.rs` removes the building immediately with no sound. `tree.rs:315-318` drops all non-Play actions (`0x1901` `ActionSetSwitch` and `0x1204` `ActionSetState`), so even if a rule asked for the list, building self-destroy events would play the default branch (`sw_building_size=medium`, `sw_material_type_environment_only=env_eo_meadow`, `sw_ui_building_blueprint=building`) — small/large buildings would sound medium.

#### 1. `SoundEmitterTypes` ordinal/name mapping and `SoundEmitter` template offsets (shipped `datasets.xml` + `properties-meta.xml`; checked against exe today)

`datasets.xml` `SoundEmitterTypes` (DataSet line 10248, Items lines 10250-10514, **65 items = 0-based ordinals 0..64**). The `<Id>` values are **not** the ordinals and are out of order (ordinal 5 `BLDUpgradeFailed` Id 24; 50 `OBJSelfDestroy` Id 57; etc.). Destroy/removal-related entries:

| Ordinal | `SoundEmitterTypes` item (dataset `<Id>`) | XML list name (`properties-meta.xml` line) | Template offset | Event/Action meaning in this job | Raw entries assets / templates |
|---:|---|---|---:|---|---|
| **50** | `OBJSelfDestroy` (Id 57) | `OBJ_SelfDestroy` (44759) | **+0x40** | single-player own-building removal (demolish click context 2; batch event 50) | 397 tags (393 non-empty lists, 4 empty) / 64 |
| **6** | `OBJDestroyOrKill` (Id 6) | `OBJ_DestroyOrKill` (44748) | **+0x28** | context 1 in the same helper; not the player demolish click; other trigger UNKNOWN | 377 tags (375 lists, 2 self-closing) / 66 |
| — (MP branch of 50) | none | `MultiplayerBuildingSounds/BLD_MP_Destroy` (45522) | **+0x650** | event 50 for non-local variant (other player's building) | 371 / 64 |
| 19 | `OBJRuinedOwned` (Id 21) | `OBJ_RuinedOwned` | +0x560 | ruin state owned (not demolish click; Job 213) | 255 / 5 |
| 51 | `OBJRuinedByCombat` (Id 58) | `OBJ_RuinedByCombat` | +0x590 | ruin state by combat (not demolish click) | 368 / 63 |
| 63 | `OBJRuinedNotOwned` (Id 70) | `OBJ_RuinedNotOwned` | +0x578 | ruin state somebody else's | 224 / 3 |
| 20 | `OBJRepaired` (Id 23) | `OBJ_Repaired` | +0x5a8 | repaired | 168 / 19 |
| 29 | `OBJRepairing` (Id 33) | `OBJ_Repairing` | +0x5c0 | repairing loop | 168 / 1 |
| 60 | `OBJDamageStage01` (Id 67) | `OBJ_DamageStage_01` | +0x6a0 | damaged stage 1 | 32 / 0 |
| 61 | `OBJDamageStage02` (Id 68) | `OBJ_DamageStage_02` | +0x6b8 | damaged stage 2 | 32 / 0 |
| 16 | `BLDIncidentFire` (Id 17) | `IncidentSounds/BLD_IncidentFire` | +0x4e8 | fire incident loop | 75 raw tags / 28 (63 assets with sound) |
| 17 | `BLDIncidentIllness` (Id 18) | `IncidentSounds/BLD_IncidentIllness` | +0x500 | illness incident | 36 raw tags / 22 (36 assets) |
| 18 | `BLDIncidentRiot` (Id 19) | `IncidentSounds/BLD_IncidentRiot` | +0x518 | riot incident | 0 / 0 (no asset fills it) |
| 64 | `BLDIncidentTremor` (Id 71) | `IncidentSounds/BLD_IncidentTremor` | +0x530 | tremor/earthquake loop | 44 raw tags / 33 (44 assets) |
| 21 | `BLDExplosionOneShot` (Id 25) | `IncidentSounds/BLD_ExplosionOneShot` | +0x548 | none filled in 117 | 0 / 0 |

Offsets were checked today from `properties-meta.xml` field order (Vector lists are `0x18` bytes; `MultiplayerBuildingSounds` 7 vectors at `+0x5f0..+0x680`; `OBJ_DamageStage_01/02` after 8-byte `MaterialType` choice at `+0x6a0/+0x6b8`) and against today's `117 short`: `0x1428445a0` stores `OBJ_DestroyOrKill` at `q[v1+0x28..0x30]` (`0x1428449d3`) and `OBJ_SelfDestroy` at `q[v16+0x40..0x48]` (`0x142844d83`), tags `OBJ_DestroyOrKill@0x14565fc38`, `OBJ_SelfDestroy@0x14565fc50`; dispatcher `0x143662160`: single event 6 → `0x14366254e` reads `+0x28`, single event 50 → `0x14366258e` reads `+0x40`, MP event 50 → `0x14366230e` reads `+0x650`; MP offsets for other events: event 2 → `+0x608` (`0x1436623e3`), 3 → `+0x5f0` (`0x14366222b`), 4 → `+0x638` (`0x1436622cb`), 14 → `+0x620` (`0x14366228d`), 20 → `+0x668` (`0x143662353`), 24 → `+0x680` (`0x14366239e`), 36 → `+0x2e0` (`0x14366242e`), 50 → `+0x650` (`0x14366230e`). (These correct the MP offsets in Job 208's formula line 3503, which were shifted by one field / read `+0x6a0` for event 50.)

`properties.xml` defaults (`DefaultValues/SoundEmitter`, lines 5991-6108; `DefaultContainerValues/SoundEmitter` line 5913 is empty): defaults exist only for `OBJ_Select` 43751; `ConstructionSounds` 9 BLD_* (lines 6000-6053); `ConstructionStreetSounds` 2; `OBJ_RuinedOwned` 43750 (6060), `OBJ_RuinedNotOwned` 131550 (6065), `OBJ_Repaired` 43749 (6070), `OBJ_Repairing` 43877 (6075), `OBJ_ConnectedToStreet` 50302; `MultiplayerBuildingSounds` MoveStart 129579 / Upgrade 51771 / RuinRepaired 51733 / Downgrade 51770 (6086-6101); `MaterialType NONE` (6107). **No default for `OBJ_SelfDestroy`, `OBJ_DestroyOrKill`, `OBJ_RuinedByCombat` or `BLD_MP_Destroy`.**

#### 2. What a building removal plays: `OBJ_SelfDestroy` shipped data (extracted fresh today)

The 31 distinct Audio assets reachable through `SoundEmitter/OBJ_SelfDestroy` (all Wwise events are present in bank `1412296107`: 31/31 in `1412296107.txt/.xml`; 29 came from asset entries, 50108 and 43752 only from templates; effective counts use the viewer's inheritance rule and are **INFERRED** for the exe inheritance itself):

| Audio GUID | WwiseID | Audio asset name = Wwise event | own assets (items) | templates | effective assets |
|---:|---:|---|---:|---:|---:|
| 51727 | 2216182541 | `evt_ux_3d_construction_building_medium_self_destroy_tp_start` | 90 (90) | 10 | 121 |
| 51729 | 3014912125 | `evt_ux_3d_construction_building_small_self_destroy_tp_start` | 23 (23) | 15 | 246 |
| 51725 | 1288254021 | `evt_ux_3d_construction_building_large_self_destroy_tp_start` | 15 (15) | 6 | 47 |
| 51731 | 1726486595 | `evt_ux_3d_construction_building_small_wood_self_destroy_tp_start` | 22 (22) | 7 | 71 |
| 51738 | 408032829 | `evt_ux_3d_construction_building_water_medium_self_destroy_tp_start` | 10 (10) | 3 | 33 |
| 51743 | 279191373 | `evt_ux_3d_construction_building_water_small_self_destroy_tp_start` | 8 (8) | 1 | 11 |
| 51736 | 3746772053 | `evt_ux_3d_construction_building_water_large_self_destroy_tp_start` | 4 (4) | 0 | 4 |
| 51746 | 1341828147 | `evt_ux_3d_construction_building_water_small_wood_self_destroy_tp_start` | 2 (2) | 0 | 2 |
| 43752 | 492662956 | `evt_ux_3d_construction_building_water_large_destroy_or_kill_start` | 0 | 1 | 2 |
| 54858 | 4190303303 | `evt_ux_3d_construction_fortification_stone_wall_self_destroy_tp_start` | 21 (21) | 9 | 50 |
| 68989 | 1749730853 | `evt_ux_3d_construction_fortification_wood_wall_self_destroy_tp_start` | 12 (12) | 0 | 15 |
| 68984 | 4116770828 | `evt_ux_3d_construction_fortification_wood_tower_self_destroy_tp_start` | 8 (8) | 0 | 11 |
| 68977 | 1073963952 | `evt_ux_3d_construction_fortification_wood_gate_self_destroy_tp_start` | 1 (1) | 0 | 4 |
| 141299 | 990701910 | `evt_ux_3d_construction_ornament_stone_destroy_tp_start` | 48 (48) | 3 | 134 |
| 141283 | 2836737020 | `evt_ux_3d_construction_ornament_foliage_destroy_tp_start` | 53 (53) | 0 | 53 |
| 141291 | 1543601298 | `evt_ux_3d_construction_ornament_marble_destroy_tp_start` | 3 (3) | 0 | 3 |
| 141340 | 3244140518 | `evt_ux_3d_construction_ornament_wood_destroy_tp_start` | 1 (1) | 0 | 1 |
| 50108 | 1659382528 | `evt_ux_3d_construction_street_dirt_self_destroy_tp_start` | 0 | 4 | 7 |
| 51750 | 2778458506 | `evt_ux_3d_construction_street_stone_self_destroy_tp_start` | 8 (8) | 0 | 8 |
| 51751 | 405587864 | `evt_ux_3d_construction_street_wood_self_destroy_tp_start` | 7 (7) | 0 | 8 |
| 107358 | 3068308496 | `evt_ux_3d_construction_street_marble_self_destroy_tp_start` | 9 (9) | 0 | 9 |
| 50107 | 3089116283 | `evt_ux_3d_construction_field_self_destroy_tp_start` | 8 (8) | 3 | 53 |
| 50105 | 3345493940 | `evt_ux_3d_construction_farm_module_self_destroy_tp_start` | 5 (5) | 2 | 11 |
| 62115 | 1904490161 | `evt_uni_shp_des_large_start` | 18 (18) | 0 | 58 |
| 62116 | 206865331 | `evt_uni_shp_des_medium_start` | 4 (4) | 0 | 14 |
| 50111 | 522556160 | `evt_ux_3d_unit_ship_self_destroy_tp_start` | 11 (11) | 0 | 53 |
| 43772 | 418136656 | `evt_ux_3d_unit_land_melee_self_destroy_tp_start` | 5 (5) | 0 | 25 |
| 43767 | 651628211 | `evt_ux_3d_unit_land_horse_self_destroy_tp_start` | 3 (3) | 0 | 11 |
| 43777 | 820739553 | `evt_ux_3d_unit_land_ranged_self_destroy_tp_start` | 2 (2) | 0 | 13 |
| 50110 | 559310797 | `evt_ux_3d_unit_land_siege_self_destroy_tp_start` | 2 (2) | 0 | 7 |
| 160335 | 3608838074 | `evt_ux_3d_unit_land_camel_self_destroy_tp_start` | 1 (1) | 0 | 2 |

Notes:
- **Multiple sounds in one list**: only 11 ships have 2 items, in XML order `[62115,50111]` (8 ships: 150440 Egyptian Flagship, 150441 Egyptian ModularShip Penteconter, 156851 QuestShip Valeria Pleasure Barge, 37222 Roman ModularShip Penteconter, 37224 Roman ModularShip Quinquireme, 39572 Celtic ModularShip Penteconter, 39573 Albion Flagship, 5473 Latium Flagship) or `[62116,50111]` (3 ships: 150442 Egyptian ModularShip Trireme, 37223 Roman ModularShip Trireme, 39571 Celtic ModularShip Trireme); effective 53 assets have 2 sounds (40 `[62115,50111]`, 13 `[62116,50111]`). Order in list: 62115/62116 first, 50111 second.
- **Empty overrides**: assets 44028 `Trader Celtic Trireme Captured (more cargo)` (assets.xml line 390516) and 121343 `Trader Celtic Trireme (more cargo)` (line 390991) have `<OBJ_SelfDestroy><Item /></OBJ_SelfDestroy>` and base 39571; assets 160583 `camseq03_blockadeships` (line 1734371) and 185909 `egypt deco ships` (line 1735367, both VisualObject) have `<OBJ_SelfDestroy />`. They block inherited/base/template lists.
- **InheritedIndex**: 263 of the 404 own Sound items carry `<VectorElement><InheritedIndex>0</InheritedIndex></VectorElement>` (override of template item 0, usually with a new Sound); 141 are plain `<Item><Sound>…`; no template item has `InheritedIndex`.
- **Examples with file lines**: assets.xml line 7889 asset 153389 `Military Greco Roman Wall Wood Canal Crossing` (MilitaryWall) → 68989 wood wall (InheritedIndex 0); line 8406 asset 157051 `Egyptian RiverShip Dahabiya Military` (NavalUnit) → 62115; line 14887 asset 23996 `Street Roman Paved Road` (Street) → 51750 stone; line 263764 asset 88307 `HoF Ornament Celtic 4x4 Barrow` (OrnamentalBuilding) → 51727 medium (override of template stone); line 288735 asset 2999 `Production Chemical Roman Tyrian Purple` (Production) → 51727 medium (override of template small); line 296657 asset 80710 `Public Roman Shrine Mars` (MiniInstitutionBuilding) → 54858 fortification stone wall (own line 296723-296785); line 1686053 asset 151170 `Egyptian Monument Phase 0` (SimpleBuilding) → 51725 large; templates.xml line 5089 Monument → 51725, line 5232 Production → 51729, line 5373 Production Area → 51731, line 4952 Multifactory/line 5013 RecipeFarm `BLD_MoveSuccess` 43889.
- **Templates and kinds**: 64 templates carry `OBJ_SelfDestroy`; defaults and overrides (own assets, effective counts) include: `Production` template default 51729 small (67 of 137 assets inherit it; 70 assets set own: 54 medium 51727, 7 water_medium 51738, 6 small_wood 51731, 2 water_small_wood 51746, 1 water_small 51743); `PublicServiceBuilding` default 51725 large (20 large inherited + 10 own medium 51727 e.g. Market/Tavern); `SimpleBuilding` no template default but 10 own 51725 large (Egyptian Monument phases + 1 silent CoastlinePreviewBuilding); `ResidenceBuilding` default 51731 small_wood (5 inherit; 5 own small 51729, 4 own medium 51727); `MiniInstitutionBuilding` default 51729 small (9 inherit + 20 own 54858 shrines); `OrnamentalBuilding` default 141299 stone (86 stone + 33 own foliage 141283 + 10 own building small 51729 + 6 own field 50107 + 4 own medium 51727 + 3 marble 141291 + 1 wood 141340 + 1 large 51725); `Street` default 50108 dirt (3 of 19 inherit; 6 own stone 51750, 6 own wood 51751, 4 own marble 107358); `Production Area/Field/Marsh Area/Pasture/EmbankmentArea/ModuleOwner` default 51731 small_wood; `Warehouse/Warehouse_Marsh/WarehouseEmbankment/Villa/VillaUrban/GuestHouse/CityInstitutionBuilding*/RecruitmentBuilding/ModuleVilla` default 51727 medium; `HarborWarehouse/TradeBuilding/HarborDepot` default 51738 water_medium; `RepairCrane` 51743 water_small; `HarborWarehouseSlot7` 43752 water_large_destroy_or_kill; `Aqueduct*/MilitaryWall/SewerHub/SewerSeaConnector` 54858 stone_wall; `MilitaryGate` 54858 (assets override 68977 wood gate); `Hedge/ModulePolygonField/ModuleMarshField` 50107 field; `ModuleField/ModuleIrrigatedPasture` 50105 farm_module; `Canal/Canal-Copy/Sewer` 50108 dirt; `NavalUnit` own assets 62115/62116 + 50111; `LandUnit` own assets 43772/43767/43777/50110; `VisualObject` 51729 template.
- **Silent world-ish templates** (no template/asset list): `PirateBuildingAttackable` 13 assets, `VisualBuilding_NoLogic` 6, `HarborPropObject` 2, `HarborNPCBuilding` 2, `ShipModule` 18, `WorldMapShip` 2, `CoastlinePreviewBuilding` 1 (SimpleBuilding); most of the 41,390 silent assets are non-world assets (Sequence, Function, Decision, TextPool, …). In Anno 117 a building with no `OBJ_SelfDestroy` anywhere is silent on demolish (no global fallback).

#### 3. Sound choice by size / kind / family / material and by Wwise event (formulas whole)

**F1 — Effective XML list of an asset** (viewer rule in `rust/sound/src/index.rs:3-5, 88-96, 237-271`; engine inheritance reader `0x14283d2a0` is only named in that comment, **not re-read by me** → INFERRED for engine; shipped item forms PROVEN):
- `lineage(guid) = [guid, BaseAssetGUID, BaseAssetGUID of that, …]` until missing/cycle (own first).
- `levels = [usual = properties.xml DefaultValues/SoundEmitter, template = SoundEmitter of first non-empty <Template> along lineage, levels of lineage reversed from oldest base to own]`.
- For each level from usual upward: if the level has `SoundEmitter/<list>` (even empty), replace the vector:
  `found' = map(item): <Sound>g</Sound> → g (even when VectorElement/InheritedIndex is also present); else <VectorElement><InheritedIndex>i</InheritedIndex></VectorElement> → found[i] if i < len(found) else null; else null`.
- `sounds(guid, list) = [x for x in found if x and x != 0]`. Range: length 0..N (max observed for `OBJ_SelfDestroy`: 2, ships). For `OBJ_SelfDestroy`, `usual` is empty, so 1,034 assets get a non-empty list and 41,390 get empty.

**F2 — Dispatcher list choice** (`0x143662160(out, assetGuid, template, event u16)` — **four** args; parent/217A correction 2026-12-30; single/MP branches and offsets re-read today; the variant is read from `w[q[q:thread[88]]+0x198]`, compared with `u16(0x142e0e370())`, not passed as a 5th argument):
- If `w[thread+0x198] == 0xffff`: go to the single-player switch.
- Else if `q[0x14746ec98]` (session) `== 0` or `== 8`: return empty at `0x143662473` (no sound; **not** single-player fallback).
- Else if `u16(w[thread+0x198]) == u16(0x142e0e370())` (local player): go to the single-player switch.
- Else if `event - 2 >u 48`: go to single-player switch.
- Else (MP branch, `event-2` cases): event 50 → `+0x650` (`MultiplayerBuildingSounds/BLD_MP_Destroy`); event 6 has no MP branch → single switch `+0x28`; other MP branches: 2→`+0x608`, 3→`+0x5f0`, 4→`+0x638`, 14→`+0x620`, 20→`+0x668`, 24→`+0x680`, 36→`+0x2e0`. If the MP vector is non-empty (`out != out+8` at `0x143662270`), return; else fall through to the single-player switch.
- Single-player switch (`0x14366228b`..`0x1436635f9`, event 0..64): event 6 → `+0x28` `OBJ_DestroyOrKill`; event 50 → `+0x40` `OBJ_SelfDestroy`; other event offsets as in the table of section 1; event >64 or empty result → empty (silence unless caller ignores).
- Result = vector of Audio asset GUIDs in list order; each GUID → Audio asset → `WwiseStandard/WwiseID` (e.g. 51727 → 2216182541); playback wrapper `0x143661880` → `0x14fc95b50` (protected ≥ `0x1478ed000`, **UNREAD**).

**F3 — Media choice inside a self-destroy Wwise event** (shipped `1412296107.xml`; Wwise SoundBanksInfo; switch defaults and ActionSetSwitch values read today):
- Event groups and values: `sw_building_size` (238758942) ∈ {`small_wood` 981812310, `small` 1846755610, `medium` 2849147824, `large` 4284352190}; `sw_material_type_environment_only` (2849519059) 27 values (`env_eo_meadow` 3816003743 is XML default for all building/fortification events; `env_eo_sea_close` 1062910944; `env_eo_forest` 1495916023; `env_eo_harbor` 748876186; `env_eo_sea` 895013577; `env_eo_marsh` 21136661; `env_eo_mountain` 2586301277; etc.); `sw_ui_building_blueprint` (415922631) ∈ {`building` 3339761385 default, `blueprint` 1751426142, `mixed` 3133553498}; `sw_street_type` (1083423726) ∈ {`street_type_dirt` 2020266417 default, `street_type_stone` 1047379185, `street_type_wood` 4006317805, `street_type_marble` 446535709, `street_type_bridge_stone` 204485167, `street_type_bridge_marble` 214182691, `street_type_bridge_wood` 3660330959}.
- `ActionSetSwitch` entries per event (all 154 in bank 1412296107 counted fresh today: `sw_building_size` 69 small + 14 medium + 12 large + 6 small_wood = 101; `sw_material_type_environment_only` 12 sea_close + 6 sea + 6 marsh + 4 mountain = 28; `sw_street_type` 22 (dirt 5, stone 7, wood 5, marble 5); `sw_ux_btn` 3; `ActionSetState` 82 total). In the 31 self-destroy events: **26 ActionSetSwitch entries among 21 events, 0 ActionSetState**: building events set `sw_building_size` to their named class (`small_wood`/`small`/`medium`/`large`); water building events also set `sw_material_type_environment_only = env_eo_sea_close`; fortification events set `sw_building_size = small`; ornament events set `sw_building_size = small`; street events set `sw_street_type` to their named type; field/farm and unit events carry no actions; 43752 sets `env_eo_sea_close` + `large`.
- Media formula: `media(event) = leaf of the nested SwitchContainer tree where sw_ui_building_blueprint = current blueprint switch (XML default building), sw_material_type_environment_only = current ground material (XML default env_eo_meadow), sw_building_size = value set by the event's ActionSetSwitch (XML default medium for the 4 building sizes and water events; no XML default on size for fortification events), sw_street_type = value set by ActionSetSwitch (XML default dirt)`. Execution order/lifetime of `0x1901` actions is protected **UNKNOWN** (Wwise dispatcher `0x14e1f4230`/`→0x15221c0f0`, `0x1521ffec0` above boundary, job 195).
- Leaf media counts: building/water events 771 MediaRefs each (18 PluginRefs; e.g. 51727 default leaf `sw_building_size=medium, env_eo_meadow, building` has 3 MediaRefs: 435832493 `UIMisc_BuildingDestructLandMedium_v2_003.wav`, 597003203 `_v2_001.wav`, 611371700 `_v2_002.wav`; small branch 3 media `UIMisc_BuildingDestructLandSmall_v2_001..003.wav`; large branch `UIMisc_BuildingDestructLandLarge_v2_001..003.wav`; sea branch has 6); fortification events 195 MediaRefs (18 PluginRefs; default material=env_eo_meadow, blueprint=building, **no Default on sw_building_size**); ornament events 12 MediaRefs (1 PluginRef; only blueprint switch, default building; ActionSetSwitch small has no matching size container); field/farm 9 MediaRefs (1 PluginRef; only blueprint switch, default building); street events 45 MediaRefs (1 PluginRef; street switch default dirt + blueprint default building); ship `evt_uni_shp_des_*` 0 MediaRefs, 1 PluginRef (317979821), no switches; unit land/ship self-destroy events 1–2 MediaRefs, no switches, `DurationType="OneShot"`, durations e.g. 43772 0.99820834 s, 43777 0.99820834 s, 43767 1.1676667 s, 50110 1.0209583 s, 50111 2.9915626 s, 160335 0.8656458 s, MaxAttenuation 170. Building `_tp_start` events: MaxAttenuation 170, DurationType Unknown (switch containers), e.g. 51727, 51725, 51729, 51731, 51736/51738/51743/51746, 54858/68977/68984/68989, 141283/141291/141299/141340, 50105/50107, 50108/107358/51750/51751. Selection among the 3 MediaRefs of a leaf (order/weights/random) is not stated in SoundBanksInfo XML → **UNKNOWN** here (bank HIRC not parsed in this piece).
- **No region selection**: none of the 31 events has a StateContainer or `ActionSetState`; the only switches are the 1–4 above. `st_region` exists in the bank's state-group table for other systems, not in these events. Ground material (`env_eo_*`) is terrain/material, not region.

**F4 — Global/batch pre-play `0x143515ce0` (kind ordinal, event, assetGuid, pos, countBuild, countBlueprint, blueprintFlag)** — job 195/208 formula; today `117 short 0x143515ce0` re-read the descriptor lookups `43597` SoundEmitterConfig (0x14c6e6240), `9899004` SessionSoundConfig (0x142a13c10), session checks, RTPC IDs `i[r4+0x958]`/`i[r4+0x95c]`; remaining offsets are INFERRED from job 195/208 unless noted:
- `globalObject = (kind <= 17) ? q[0x145658be0 + 8*kind] : 0x145658c70`; kind 3 = `BuildModeDestruct` (shipped `datasets.xml` `GlobalSoundGameObjects` lines 9567-9641: item ordinal 3, `<Id>` 15; kind 2 BuildModeConstruct Id 2, kind 4 BuildModeWaypoint Id 16, kind 14 MultiAction Id 12).
- `ChangeRTPCValue(WwiseID(cfgS+0x958) = 184748290 /* GameParameter asset 32807 gp_ui_place_count_bld, audio_generated.xml 652293 */, f32(countBuild), globalObject)`
- `ChangeRTPCValue(WwiseID(cfgS+0x95c) = 2955325537 /* GameParameter asset 32808 gp_ui_place_count_blueprint, audio_generated.xml 652306 */, f32(countBlueprint), globalObject)`
- `group = WwiseID(SoundEmitterConfig 43597 +0x38 = asset 200783 sw_ui_building_blueprint, audio_generated.xml 656131 = 415922631)`; `choice = blueprintFlag != 0 ? 200782 (blueprint, 1751426142) : (countBlueprint <= 0 ? 200781 (building, 3339761385) : (countBuild <= 0 ? 200782 : 200917 (mixed, 3133553498)))`; `SetSwitch(engine, group, WwiseID(choice), globalObject)`.
- Material switches: `p0 = 0x1432603e0(session+0xd0, pos, 0); p1 = 0x1432603e0(session+0xd0, pos, 1)`; `SetSwitch(engine, WwiseID(cfg+0x60), WwiseID(cfg+0x64+28*p0), globalObject)`; `SetSwitch(engine, WwiseID(cfg+0x5f8), WwiseID(cfg+0x7c+28*p1), globalObject)` (`cfg` = SoundEmitterConfig 43597 record; offsets +0x60/+0x5f8 job 195 lead, not re-read today).
- `list = 0x1436620e0(assetGuid, event)` (calls dispatcher `0x143662160` at `0x14366212a`); each GUID → `0x14e1f4230` (protected, **UNREAD**). For demolition batch, caller `0x14415a790` passes `(3, 50, asset, pos, count, …)` (job 208 lead at `0x143515ce0` call `0x14415aa4c`, not re-read by me); the latest 117 `SessionSoundConfig` does not bind those RTPCs to any event visible in `1412296107.xml` (search for 184748290/2955325537: only init bank metadata `1355168291.xml` and `soundbanksinfo.xml`, no event XML) → whether any played event uses them is **UNKNOWN** here.

#### 4. `MultiplayerBuildingSounds/BLD_MP_Destroy` shipped data (other player's building, MP branch of event 50)

- **371** asset elements (all non-empty, 371 distinct assets, 371 items; 371 of the 393 own `OBJ_SelfDestroy` assets also have this; 22 do not) + **64** templates (same 64 as `OBJ_SelfDestroy` except `HarborWarehouseSlot7` has no MP list and `NavalUnit` has a template MP list). No default in `properties.xml`.
- **32 distinct Audio assets**: 26 `_ntp_start` variants (`141266`, `141286`, `141297`, `141310`, `50031`, `50109`, `51726`, `51728`, `51730`, `51737`, `51742`, `51745`, `51747`, `51749`, `51775`, `51776`, `51777`, `51778`, `51781`, `51783`, `54857`, `68960`, `68976`, `68983`, `68988`, `107357`) + 6 reused `_tp_start` (`50105`, `51725`, `51727`, `51736`, `51738`, `51743`). All 32 Wwise events exist in `1412296107`.
- Template mapping differs only by tp/ntp (e.g. Production single 51729 → MP 51728 ntp; Production Area 51731 → 51730 ntp; Monument 51725 → 50031 ntp; CityInstitution/GuestHouse/Villa/Warehouse 51727 → 51726 ntp; OrnamentalBuilding 141299 → 141297 ntp; Street 50108 → 51747 ntp; Aqueduct/MilitaryWall 54858 → 54857 ntp; MilitaryGate 54858 → 68960 ntp; HarborWarehouse 51738 → 51737 ntp; RepairCrane 51743 → 51742 ntp; Hedge 50107 → 51775 ntp; NavalUnit 51783 ntp). Exceptions kept as tp in both: `HippodromeBuilding`, `PublicServiceBuilding*`, `MonumentEventBuilding` (51725), `HarborDepot` (51738), `ModuleField`/`ModuleIrrigatedPasture` (50105).
- `_ntp_start` events (e.g. `evt_ux_3d_construction_building_medium_self_destroy_ntp_start`, WwiseID 3008412679, guard XML line 86048): `MaxAttenuation="30"`, `DurationType="OneShot"`, building min 1 s / max 3.8163126 s (street dirt ntp 0.77339584..1.2737083 s), same 771 MediaRefs/switch groups and same `ActionSetSwitch` values (medium) as the tp twin, **0 PluginRefs** (tp twin has 18 PluginRefs and MaxAttenuation 170, DurationType Unknown). `evt_ux_3d_construction_building_water_large_destroy_or_kill_start` 43752 (template-only in `OBJ_SelfDestroy`): MaxAttenuation 30, OneShot 1..3.8163126 s, 771 MediaRefs, 0 PluginRefs, ActionSetSwitch sea_close + large.

#### 5. Exe address / byte table — what the code does · viewer today · what finds it again (all below `0x1478ed000`)

| Address · bytes/key | What code there does in the engine | Viewer today | Finds again |
|---|---|---|---|
| `0x1428445a0` (tag stores `0x1428449d3 q[v1+0x30]=q[v1+0x28]`, `0x142844d83 q[v16+0x48]=q[v16+0x40]`) | SoundEmitter XML reader: reads `OBJ_DestroyOrKill` into list `+0x28` and `OBJ_SelfDestroy` into `+0x40`; `OBJ_Active` `+0x10`; other fields in `properties-meta.xml` order | not used (viewer reads XML directly via `anno_files`/`index.rs`) | tags `OBJ_DestroyOrKill@0x14565fc38`, `OBJ_SelfDestroy@0x14565fc50`, `OBJ_Active@0x14565fc78`; offsets `+0x28/+0x40` |
| `0x143662160` (5888 B; single switch `0x14366228b`; MP switch `0x143662229`; single event 50 `0x14366258e` reads `+0x40`; event 6 `0x14366254e` reads `+0x28`; MP event 50 `0x14366230e` reads `+0x650`; early return `0x143662270`; empty-session return `0x143662473`) | SoundEmitter dispatcher: maps (assetGuid, template, event, variant) to the template's Audio GUID vector; single event 50 → `OBJ_SelfDestroy` (+0x40), event 6 → `OBJ_DestroyOrKill` (+0x28); MP event 50 → `BLD_MP_Destroy` (+0x650); empty/invalid session returns empty at `0x143662473` | not used; `rules_117.rs` uses fixed lowercase list names, no dispatcher call | event switches `0x14366228b`/`0x143662229`, reads of `+0x40/+0x28/+0x650`; dataset `SoundEmitterTypes` ordinal |
| `0x143661740` (308 B; comp bit test `b[arg1+0x10]&8` at `0x143661761`; dispatcher call `0x143661794`; play forward `0x143661880`) | Play a SoundEmitter event on the object's sound component passed by caller (733 INFERRED): gate `b[comp+0x10]&8`; resolves template `0x142a13e90([0x14746f648].vt3())`; calls dispatcher; event 12 (`OBJ_Select`) goes to global sound `0x14e20a790`, others call `0x143661880` → protected `0x14fc95b50` (UNREAD) | not used | bit test `f6 41 10 08` at `0x143661761`, dispatcher call `0x143661794`, `0x143661880` call |
| `0x14f1be8b0` (**at/above `0x1478ed000`, protected `.code`, body UNREAD/UNKNOWN**) | Thunk target of `0x1433838a0`; old claims of component 733 / `(b[obj+0xb4] & 0x21)` / session counter `<100` / call `0x143661740` are **not proven below boundary** (INFERRED; parent/217A correction 2026-12-30). Below boundary only: `0x14337ff3d` calls thunk `0x1433838a0` with event 50 (context 2) or 6 (context 1) | not used | thunk `0x1433838a0` `e9 0b b0 e3 0b`; `.code` starts `0x1478ed000` |
| `0x1433838a0` (5-byte thunk `e9 0b b0 e3 0b`) | Thin jump to protected `0x14f1be8b0` (used by destruct dispatcher at `0x14337ff3d` and other call sites) | not used | bytes; call `0x14337ff3d`; thunk target protected UNKNOWN |
| `0x14337fdb0` (1151 B; bit 5 test `0x14337ff0b`; call `0x14337ff3d`) | Destruct flag dispatcher: on bit 5 calls thunk `0x1433838a0` with event 6 (context 1) or 50 (context 2; demolish click); protected body UNKNOWN | not used | bit test and call `0x14337ff3d`; Job 217A |
| `0x143515ce0` (1079 B; object table `0x145658be0` at `0x143515e22`; asset 43597 at `0x143515d24`; asset 9899004 at `0x143515d57`; RTPC ids at `0x143515dbc`; event resolve `0x14351602c` → `0x1436620e0`; play `0x14e1f4230` protected) | Global/batch pre-play: kind ordinal → global sound object; sets two GameParameter RTPCs from `SessionSoundConfig` record `+0x958/+0x95c` (assets 32807/32808), blueprint switch group from `SoundEmitterConfig` `+0x38` (200783), material switches from grid, resolves event list via `0x1436620e0`, plays protected | not used | calls/offsets above; asset ids 43597/9899004; job 195 + re-read today |
| `0x1436620e0` (116 B; dispatcher call `0x14366212a`) | Global/batch event list resolver: `(out, assetGuid, event)` → calls dispatcher `0x143662160(out, assetGuid, template, u16(event))` | not used | call `0x14366212a`; caller `0x143515ce0` |
| `0x142810a20` (12501 B; store via `0x140402180`) | `SessionSoundConfig` 9899004 reader: stores `DestructRectFallback` at record `+0x928` (also MultiAction RTPCs `+0x958/+0x95c`, daytime fields, material mapping) | not used | tag string `DestructRectFallback` (properties-meta 44315; assets 9899004 line 73951); tag `0x142810a20`; `+0x928` |
| `0x142a13c10` (314 B) | Resolves record of `SessionSoundConfig` asset 9899004 for the sound settings (callers include `0x143515ce0` at `0x143515d71`, `0x142ff7870`, `0x143257830`) | not used | call sites; asset `0x970BFC` = 9899004 |
| `0x145658be0` (qword table) | Global sound object name pointer table used by `0x143515ce0`: index = 0-based item ordinal of `GlobalSoundGameObjects` (0 GUISound, 1 ConsoleDebug, 2 BuildModeConstruct, 3 BuildModeDestruct, 4 BuildModeWaypoint, …, 14 MultiAction, 17 CameraShake); default `0x145658c70` | not used | dataset `GlobalSoundGameObjects` lines 9567-9641; table at `0x145658be0` |
| **Protected ≥ `0x1478ed000`, UNREAD / UNKNOWN** `0x14fc95b50`, `0x14e1f4230`, `0x1511c24c0`, `0x14a27b610`, `0x14e2024a0`, `0x15221c0f0`, `0x1521ffec0` | Playback wrappers, destruction queue, timed visual-state spawner, blueprint switch setter, Wwise SetSwitch/PlaySoundEffect | not used | call sites in rows above; bodies not read |

#### 6. Old-doc marks (read again today; **old docs NOT edited**)

- `docs/shared/fixes/sound.md:2778` — **partly confirmed / partly WRONG**: event 6 → `+0x28` `OBJ_DestroyOrKill` confirmed (dataset ordinal 6 = `OBJDestroyOrKill` `<Id>` 6; XML field `OBJ_DestroyOrKill` properties-meta 44748; `0x1428445a0` store `+0x28`; dispatcher `0x14366254e`); "who tells 6 and 50 stands only in protected code, UNKNOWN" is **WRONG for 50**: player demolish uses event 50 (`0x14337fdb0` bit5 at `0x14337ff3d` → thunk `0x1433838a0`, event 50 for context 2, event 6 for context 1; protected body `0x14f1be8b0` at/above boundary UNKNOWN), confirmed today via short/callers; plain trigger for 6 remains NOT FOUND/UNKNOWN.
- `docs/shared/fixes/sound.md:3489` — **WRONG (trigger part)**: "Plain callers of 0x143661740: none with 6 or 50" and "50/OBJ_SelfDestroy trigger only batch handler found": confirmed today `0x14337ff3d` calls the thunk `0x1433838a0` with event 50 (context 2) / 6 (context 1); the protected body `0x14f1be8b0` at/above boundary is UNKNOWN, so its link to `0x143661740` is INFERRED (see 217A). `0x14415a790` batch handler (`0x14415aa4c`) was not re-read by me (lead).
- `docs/shared/fixes/sound.md:3491` — **confirmed today** (117 no `DestroySounds` in files/exe via `about`; demolish click context 2 → event 50 `OBJ_SelfDestroy`; below boundary `0x14337ff3d` calls thunk `0x1433838a0` with event 50; protected body `0x14f1be8b0` (comp733/StateBits/session-counter claims) is at/above `0x1478ed000` UNKNOWN; dispatcher `0x143662160` event 50 → +0x40 → protected `0x14fc95b50`). Multi-object direct path clearing bit5 (`0x142fe051a`) not re-read by me (lead Job 207/213).
- `docs/shared/fixes/sound.md:3482, 3497, 3190-3194` — **confirmed today**: 154 `ActionSetSwitch` entries and 82 `ActionSetState` entries in `1412296107.xml` with the counts listed in Job 195 (building_size 69 small, 14 medium, 12 large, 6 small_wood; material 12 sea_close, 6 sea, 6 marsh, 4 mountain; street 22; ux_btn 3); line 3192 "torn down ... recordings of a medium one" is confirmed for self-destroy **building** events too: 51725/51727/51729/51731 and the 4 water events all have XML Default `sw_building_size=medium`, `sw_material_type_environment_only=env_eo_meadow`, `sw_ui_building_blueprint=building`, so without carrying out `0x1901` actions the viewer's default branch is medium recordings. Added: in the 31 self-destroy events the subset is **26 ActionSetSwitch / 0 ActionSetState**; fortification events have **no XML Default** on `sw_building_size` (action sets small); street default dirt; ornament/field only blueprint switch (default building).
- `docs/shared/fixes/sound.md:3543` — **confirmed/corrected**: `SoundEmitterTypes` Items are lines **10250-10514** (65 items 0..64), not 10248-10460; `GlobalSoundGameObjects` lines **9567-9641** with ordinals 2/3/4/14 and `<Id>` 2/15/16/12 confirmed. Raw `OBJ_SelfDestroy` tags in assets.xml = **397** = 395 open list elements + 2 self-closing; 393 non-empty lists (404 Sound items due 11 double-sound ships); 64 template elements; 31 distinct Audio (2 template-only).
- `docs/shared/fixes/sound.md:3544` — **WRONG for 117 asset ids**: says "`SessionSoundConfig` 9899004 multi-action fields ... assets 200918/200919 in 1800; same asset ids in 117 data per job195". In 117 assets.xml lines **73960/73961** the values are **32807** and **32808**, which in 117 `audio_generated.xml` are GameParameter assets **32807 `gp_ui_place_count_bld` (WwiseID 184748290)** (line 652293) and **32808 `gp_ui_place_count_blueprint` (WwiseID 2955325537)** (line 652306); 200918/200919 are 1800 only. `BlueprintSwitchGroup` 200783 is in `SoundEmitterConfig` 43597 (assets.xml line 74737; `sw_ui_building_blueprint`, audio_generated line 656131, WwiseID 415922631; choices 200781 `building`→3339761385, 200782 `blueprint`→1751426142, 200917 `mixed`→3133553498 at audio_generated 654304/654318/654332). Added 117 `SessionSoundConfig/DestructRectFallback` 43975 (assets.xml 73951, properties-meta 44315); `DestructRectFallback` description exists only in 1800 properties-toolone ("UI sound when player draws a destruction rect without selecting a building or street; rect empty or vegetation"); 117 meta has no description.
- `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md` Job 213 lines 4832/4912/4918 — **confirmed raw counts, clarified partial shape counts**: "397 asset elements + 64 template elements" confirmed as raw tags; examples Monument 51725, Production 51729, Production Area 51731, Street Roman 51750, NavalUnit 62115 confirmed; "most frequent 51727×72, 141283×50, 141299×42, 54858×20, 51729×19" are only the `<Item,VectorElement,InheritedIndex 0,...>` shape from `about`; full own-asset counts are 51727 **90**, 141283 **53**, 141299 **48**, 54858 **21**, 51729 **23** (templates separately 10/15/3/9/7). "`OBJ_DestroyOrKill` 375 assets / 66 templates" → raw tag matches 377 in assets (375 list elements + 2 self-closing), 66 templates. `OBJ_SelfDestroy` reader `0x1428445a0` confirmed; `0x142843180` not re-read by me. New: `BLD_MP_Destroy` list and MP offsets not in Job 208/213.
- `docs/shared/fixes/animation-and-feedback.md` Job 195 / `sound.md` Job 208 MP formula (`0x143662160`) — **corrected** for MP offsets: event 2→`+0x608`, 3→`+0x5f0`, 4→`+0x638`, 14→`+0x620`, 20→`+0x668`, 24→`+0x680`, 36→`+0x2e0`, **50→`+0x650` (`BLD_MP_Destroy`)** (Job 208 line 3503 had 50→`+0x6a0`, 4→`+0x650`, 14→`+0x638`, 24→`+0x6a0`, etc.); and session `q[0x14746ec98]==0/8` returns empty at `0x143662473` (not single-player switch).

#### 7. Viewer gaps (read-only; not edited)

- `rust/sound/src/happens.rs:17-60`: `What` has `Built/Upgraded/Ruined/Shot/Explodes/Burns/Shakes/Erupts/Moves/Plays/…` — **no removal/demolish variant**; `Ruined` comment says "nothing is left of its health".
- `rust/sound/src/rules_117.rs:45`: `DESTROYED = "obj_destroyorkill"`; `:471-493` `happens()`: `What::Ruined|Shot` → `["obj_ruinedowned"/"obj_ruinedbycombat", "obj_destroyorkill"]` if `has_ruin`, else `["obj_destroyorkill"]`; **no `obj_selfdestroy`**, **no `multiplayerbuildingsounds/bld_mp_destroy`**; `:503` uses Audio **50105** `evt_ux_3d_construction_farm_module_self_destroy_tp_start` (one of the `OBJ_SelfDestroy` events) as the viewer's own KNOCKS stand-in; `:524-526` `lists()` only `obj_active`, `unitsounds/unt_movestart`, `obj_destroyorkill`; `:528-544` `playing()` uses only those.
- `rust/sound/src/index.rs:3-5, 88-96, 237-271`: generic `SoundEmitter` inheritance/vector resolution as F1; it would resolve `obj_selfdestroy` (and `multiplayerbuildingsounds/bld_mp_destroy`) if asked; no list is requested for removal today. `:219-228` spells list names from shipped files.
- `rust/sound/src/bank_172.rs:108-112` stores `What::Action { kind, target, props }`; `rust/sound/src/tree.rs:25` `PLAYS=0x0400`, `:315-318` rejects every action whose `kind & 0xff00 != PLAYS` (notes "action type 0x%04x not played"), so `0x1901` `ActionSetSwitch` and `0x1204` `ActionSetState` are dropped; `tree.rs:270-286, 372-382` resolves switch containers by told state/follows, falling back to `usual`; no viewer code tells `sw_building_size`, `sw_material_type_environment_only`, `sw_ui_building_blueprint`, or `sw_street_type` (no grep hit in `rust/` for these names). Therefore mapping removal to `obj_selfdestroy` alone would play the default medium branch for small/large buildings (and dirt for streets; fortification size has no XML default).
- `rust/app/src/picture/mouse.rs:112-121` (`lays`): right-click on the plot calls `plot.takes()` only; `rust/app/src/desk/plot.rs:888-909` (`takes`): removes the laid building/drawn field immediately (`self.laid.remove(own)` / `self.drawn.remove(own)`), no state-5 collapse, no `collapse_smoke.cfg`, no sound; `plot.rs:61` HOW text "Right-click takes away". `rust/app/src/picture/feels.rs:8, 138` uses `What::Erupts/What::Shakes` for camera only; `rust/app/src/picture/set_down.rs:6-18, 64` has the `What::Built` sound only (no removal); `rust/app/src/planned.rs:103-112` and `rust/app/src/show.rs:75-134, 819-835, 900-904` use `Built/Explodes/Ruined/Shot/Implodes/Lands/Knocks` but no player demolish.

#### 8. UNKNOWN / not read / ran today

- **UNKNOWN:** bodies at/above `0x1478ed000` (`0x14fc95b50`, `0x14e1f4230`, `0x1511c24c0`, `0x14a27b610`, `0x14e2024a0`, `0x15221c0f0`, `0x1521ffec0`); execution order/lifetime of `0x1901`/`0x1204` actions (Job 195); consumer of `DestructRectFallback +0x928` below boundary (not found by me in `0x142fde810`/`0x142fdfeb0` short); trigger of event 6 `OBJ_DestroyOrKill` below boundary; selection among the 3 MediaRefs of a leaf branch (not in SoundBanksInfo XML); whether the per-object click event receives emitter material switch `0x143257830` (so material branch = ground or default `env_eo_meadow`); Wwise HIRC RTPC binding of 32807/32808; why some MP entries reuse `_tp_start`; exact engine inheritance rule `0x14283d2a0` (only viewer `index.rs` rule applied for effective counts).
- **Not re-read today (leads from jobs 195/208/213):** `0x142843180`, `0x14415a790` batch handler, `0x143381e60` `DestructNextGameTick`, `0x142fe051a` `cmov` clearing bit 5, `0x143257830` emitter material switch, `0x1432603e0` material grid, `0x14e20a790`, exact +0x60/+0x5f8 material switch offsets of SoundEmitterConfig.
- **Ran 2026-12-30:** `both/117 about` on `OBJ_SelfDestroy`, `OBJ_DestroyOrKill`, `DestroySounds`, `SoundEmitterTypes`, `SoundEmitter`, `43975`, `51727`, `51750`, `80710`, `151170`, `88307`, `DestructRectFallback`, `MultiActionBuildingCountRTPC`, `BlueprintSwitchGroup`, `9899004`, `200783`, `200782`, `3133553498`; `117 files` extract of 117 `assets.xml`, `templates.xml`, `properties.xml`, `properties-meta.xml`, `datasets.xml`, `audio_generated.xml`, `1412296107.{bnk,xml,txt,json}`, `2558193660.*`, `1355168291.*`, `soundbanksinfo.xml`, en_us bank metadata, `plugininfo.xml`; `117 short` on `0x1428445a0`, `0x143662160`, `0x143661740`, `0x14f1be8b0`, `0x1433838a0`, `0x14337fdb0`, `0x143515ce0`, `0x1436620e0`, `0x142a13c10`, `0x142fde810`; `117 callers 0x14f1be8b0`; `117 field 0x928`; `117 about 0x142810a20`, `0x14337ff3d`, `0x142fdfeb0`. Scratch data deleted; this answer kept.

> **Parent raw check / boundary correction 2026-12-30:** shipped counts confirmed (`both about OBJ_SelfDestroy` 397 assets/64 templates, `BLD_MP_Destroy` 371/64, `OBJ_DestroyOrKill` 377/66, `DestructRectFallback` 117 assets.xml L73951 + properties-meta L44315, reader `0x142810a20` stores +0x928 `0x14281160d`); `0x14f1be8b0` is at/above `0x1478ed000`, so its body is UNKNOWN (not proven); F2 corrected to 4 args/branch order per 217A; direct multi-object loop clears per-object bit 5 and makes protected batch call event 50 at `0x142fe05f6` (217A).

---

### Job 217 — parent own piece: does size or kind of the building choose another sound, and when it starts against the Job 213 look (2026-12-30; installed `Anno117.exe` below `0x1478ed000`, raw `short`/`bytes` today, no game frame observed)

**Short answer (c + d).**

- **(c) Size or kind in code: no branch.** The demolish sound path has **no size, extent, class or asset-value test**. `0x14337fdb0` tests bit 5 of the flags dword (`8b c6 c1 e8 05 a8 01 74 30` at `0x14337ff0b`) and then only the context `u16(arg2)`: `66 83 fd 01` → event **6** (`OBJ_DestroyOrKill`), else `66 83 fd 02`/context 2 → event **50** (`OBJ_SelfDestroy`) at call `0x14337ff3d e8 5e 39 00 00` → thunk `0x1433838a0` (`e9 0b b0 e3 0b` = `jmp 0x14f1be8b0`, **body at/above `0x1478ed000`, UNKNOWN**). No object asset/size field is read before that choice. **Kind chooses a different sound only through the building's own asset/template data** (each building asset/template carries its own `<OBJ_SelfDestroy>` Audio GUID list); **size does not choose a sound in code**. A building asset/template without a list plays nothing. (Job 217A's complete exe table has the full path and flags; Job 217B has the shipped lists/counts.)
- **Whole formula — event ordinal (context):** `event = (u16(context) == 1) ? 6 : (u16(context) == 2 ? 50 : <no sound call>)`; demolish queues context **2** (`0x143382342`), so **50**. Only reachable when flags bit 5 is set. Flags: `n = q[targetRecord+0x10]`; `flags = (n <= 1) ? 0x37fb0 : 0x37f90` (`0x142fe0508..0525`: `count<=1` sets bit 5, count>1 clears bit 5); context path `0x142ce4d40` uses `0x3ffb0` (bit 5 + bit 15), modules recurse via `0x143382190` with `flags & 0xffff7fff` = `0x37fb0`.
- **Whole formula — which list plays (`0x143662160(out, assetGuid, template, event)` — four args, called by `0x143661740` at `0x143661794` with r9 = event, raw `code` today; dispatcher body below boundary):** `variant = i16(w[q[q:thread[88]] + 0x198])`, `r1 = 0x142e0e370()`, `event = i16(arg4)`:
  1. `variant == 0xffff` → single-player switch (`0x14366228b`);
  2. else if session `[0x14746ec98]` is 0 or 8 → **empty result** (`0x143662473` → end; not single-player fallback);
  3. else if `variant == u16(r1)` → single-player switch;
  4. else if `event − 2 >u 0x30` (event < 2 or > 50) → single-player switch;
  5. else MP switch (`0x143662229`, key `event − 2`): event 3 → `+0x5f0` (`BLD_MP_Build`), event 2 → `+0x608` (`BLD_MP_MoveStart`), event 4 → `+0x638` (`BLD_MP_Upgrade`), event 14 → `+0x620` (`BLD_MP_MoveSuccess`), **event 50 → `+0x650` (`BLD_MP_Destroy`)**, event 20 → `+0x668` (`BLD_MP_RuinRepaired`), event 24 → `+0x680` (`BLD_MP_Downgrade`); every other event-2 → single-player switch. Copy chosen vector's u32 Audio GUIDs to out; if non-empty return.
  6. single-player switch (`0x14366228b`, event 0..64; event > 64 empty): **event 50 → `+0x40`/`+0x48` = `OBJ_SelfDestroy`**; **event 6 → `+0x28`/`+0x30` = `OBJ_DestroyOrKill`**; other events per Job 208 table; empty result if list empty.
  - For own single-player demolish event 50 reads `+0x40`; for an MP action (event 50) it reads `+0x650` and, if that vector is empty, falls through `0x143662269` to the single-player switch `+0x40`. The 7 MP vectors start at `+0x5f0` (stride 0x18, reader `0x1428409f0`; tags as above; raw `short 0x1428409f0`/`0x143662160` today).
- **Multi-object / rectangle click (corrected with 217A):** direct object loop `0x142fdfeb0` at `0x142fe0508..0525` gives single targets flags `0x37fb0` (bit 5 set), count `n > 1` **clears bit 5** (`0x37f90`), so direct multi-object objects play **no per-object** event 50. But at the loop end `0x142fe0597..05f6`, when `n > 1`, `N > 0` and session valid, it calls protected batch thunk `0x142ff76c0` (`e9 bb ea 1f 0b` → `0x14e1f6180`, body UNKNOWN) at `0x142fe05f6` with **event 50** (`r8d = 0x32` at `0x142fe05d4`), averaged position `(Σx/N, Σz/N)` in r9, `countBuild = N − B` on stack `[rsp+20h]`, `countBlueprint = B` on `[rsp+28h]`, flag `0` on `[rsp+30h]`; `id` from protected thunk `0x142fd0730` (`jmp 0x14e115820`). Objects routed through `0x142ce4d40` jump to loop end without incrementing `N`/`B`, so when all take that path the batch call is skipped, but each gets flags `0x3ffb0` and modules `0x37fb0` → per-object/per-module event 50 at `t_exec`. `0x142fde810` `+0x220` path calls `0x142ce4d40` directly. **Extra direct sound helpers:** none in `0x142fde810`/`0x142fdfeb0`/`0x142ce4d40`/`0x143382190`/`0x1433814e0` below boundary; `0x142d16300` (bit 8) may queue a related object `r12` via `0x143381e60` with same context/flags (possible indirect event 50 UNKNOWN); `0x143515ce0` is not called by demolish (its `(3,50,...)` caller `0x14415a790` is a separate command path).
- **(d) When it starts against the Job 213 look.** The click queues destruction through protected thunk `0x143dc4a50` (`e9 6b da 3f 0d` → `0x1511c24c0`, body UNKNOWN); the readable destruct `0x1433814e0` runs on the **next game tick** (`0x143381e60` logs `rdgs::CGameObject::DestructNextGameTick`). Call `t_exec` = that tick (≥ `t_click`).
  - **Single-object path sound:** inside `0x14337fdb0` the bit-5 sound call `0x14337ff3d` executes **before** bit 14 (`0x14337ffb9`, state record creation at `0x143380023`) in program order. Therefore event 50 is posted at **`t_exec + 0 ms`** (no delay; same tick as the state record is created). The actual sample start inside protected playback `0x14fc95b50` is UNKNOWN.
  - **Multi-target direct batch sound:** the call at `0x142fe05f6` sits in the click-time object loop `0x142fdfeb0` (before the queued next-tick destruct), so the batch event 50 is posted at **click handling (`t_click` tick)**; the protected callee's sample start is UNKNOWN. Objects through `0x142ce4d40` follow the single-object next-tick path above.
  - **Look (Job 213):** for state 5 collapse (or state 3 fade) the record gets `start = clock_ms + delay`, with **`delay = int(f[comp403+0x48] * 30)`** at `0x143760ce4` (constant `30.0f` at `0x1463243f0` bytes `00 00 f0 41`, confirmed today). The distance `f[comp403+0x48]` is computed in `0x143759c40` (327 B) as `d = sqrt((x_obj − x_ref)² + (z_obj − z_ref)²)` in tiles, where the reference point is the current build-mode reference (`q[r1+0xb0]` at `+0x14/+0x18`, or the hash-lookup record for handle `w[t3+0x198]`); handle `0xffff` or no reference → `d = 0` (raw short today). Delay is **0** for the health-run-state path (`0x14372edd0` true → `v11 = 0` at `0x143760cf5`), otherwise `trunc(30·d)`; blueprint (StateBits bit 5) takes the same delay. So:
    - `t_sound = t_exec` (same tick, single-object path);
    - `t_look = t_exec + trunc(30·d) / 1000` s (`trunc(30·d)` ms), i.e. the sound leads the visual collapse by `trunc(30·d)` ms; at `d = 0` they start together; at `d = 10` tiles the sound leads by 300 ms;
    - duration `D = Mesh[+0x30] DeconstructionEffectDuration` (default **3000 ms**, `0x14375fa70` → `0x14375fab6` → `0x143760880`; 0 on assets 154600/159107 and HarborPropObject → no effect record); collapse `len = D`, fade `len = D >> 1` (`arg2/2` at `0x143760d2b`), default 1500 ms.
  - **Worked example (default D = 3000 ms, d = 5 tiles):** sound at `t_exec` (single-object path); visual start `t_exec + 150 ms`; collapse alpha starts fading at `t_exec + 150 + 2100 = t_exec + 2250 ms` (last 30 %); alpha reaches 0 at `t_exec + 150 + 3000 = t_exec + 3150 ms`; smoke cfg (`collapse_smoke.cfg`, 0..7166/7167 ms; no sound tracks, 217A) is spawned from inside `0x1424d2030` at `0x1424d28bd` (`0x14255bd70(..., 25, ...)`) during record creation; whether protected `0x14a27b610` calls it immediately at `t_exec` or only at `clock >= start` is UNKNOWN. With the fade exception (`len = 1500 ms`): alpha fades from `start + 1050` to `start + 1500` ms.

**Addresses and bytes (what the code does · viewer today · finds again).**

| Address · bytes | What the code does in the engine | Viewer today (read-only) | Finds again |
|---|---|---|---|
| `0x14337fdb0` (1151 B); `0x14337ff0b c1 e8 05 a8 01 74 30 66 83 fd 01 75 07 ba 06`, `0x14337ff1f 66 83 fd 02 75 1d ba 32 00 00 00`; call `0x14337ff3d e8 5e 39 00 00`; bit 14 test `0x14337ffb9` | Destruct-flag handler on queued object destruction: bit 5 picks event 6 (context 1) or 50 (context 2) and calls thunk `0x1433838a0`; bit 14 creates the deconstruction visual state record (`0x14375fa70`/`0x143760880`) | not used (`rust/sound/src/rules_117.rs` has no demolish/event-50 route) | byte pattern at `0x14337ff0b`; `anno_research 117 short 0x14337fdb0` |
| `0x1433838a0` `e9 0b b0 e3 0b` (`jmp 0x14f1be8b0`), **body `0x14f1be8b0` at/above `0x1478ed000` UNKNOWN** | Below-boundary thunk called with `(obj, event, r8)` at `0x14337ff3d`; target body is protected/above boundary, so component gating, asset-GUID source and the link to `0x143661740` are **UNKNOWN** (old Job 213 claims comp733/StateBits `&0x21`/session counter are INFERRED, not proven below boundary) | not used | thunk bytes; `0x14337ff3d`; `.code` starts `0x1478ed000` |
| `0x143661740` (308 B; `0x143661794 call 0x143662160`); `0x143662160` (5888 B), single branch `50 → 0x14366258e` reading `[arg3+0x40..0x48]`, branch `6 → 0x14366254e` reading `[arg3+0x28..0x30]`, MP branch case 48 → `0x14366230e` reading `[arg3+0x650..0x658]` | SoundEmitter play on component: resolves template and copies the event's Audio GUID list; single-player event 50 uses template `+0x40` `OBJ_SelfDestroy`, event 6 uses `+0x28` `OBJ_DestroyOrKill`; MP event 50 reads `+0x650` `MultiplayerBuildingSounds/BLD_MP_Destroy`, falling back to `+0x40` if empty; invalid session with non-0xffff variant returns empty | `rules_117.rs`: `What::Ruined | What::Shot` maps to `obj_destroyorkill` / `obj_ruinedowned` / `obj_ruinedbycombat` (lines 43, 481-483, 525, 536); no `obj_selfdestroy` event-50 route; `happens.rs` has no removal variant | byte call at `0x143661794`; dispatch switch `short 0x143662160`; reader `0x1428409f0` |
| `0x142fdfeb0`; bytes `0x142fe0508..0x142fe0525` (`ba 90 7f 03 00`, `49 83 7e 10 01`, `b8 b0 7f 03 00`, `0f 46 d0`, `e8 66 1c 3a 00`) | Demolish object loop: count `<= 1` → flags `0x37fb0` (bit 5 set → per-object event 50), count `> 1` → `0x37f90` (bit 5 clear → no per-object event 50); calls `0x143382190` | not used | bytes at `0x142fe0508`; `short 0x142fdfeb0` |
| `0x142fe0597..05f6`; `0x142fe05d4 41 b8 32 00 00 00`; `0x142fe05f6 e8 c5 70 01 00`; thunks `0x142ff76c0 e9 bb ea 1f 0b` (`jmp 0x14e1f6180`), `0x142fd0730 e9 eb 50 14 0b` (`jmp 0x14e115820`), bodies protected UNKNOWN | Multi-target batch sound at loop end: guards `n>1`, `N>0`, session valid; sets event **50**, averaged position `(Σx/N, Σz/N)`, `countBuild=N−B`, `countBlueprint=B`, flag 0; calls thunk `0x142ff76c0`; protected callee's list/RTPCs UNKNOWN | not used | bytes at `0x142fe0597..05f6`; `short 0x142fdfeb0` |
| `0x143759c40` (327 B); `0x143759d51` `t6 = f[arg1+0x14] − f[t5+0x14]`, `t7 = f[arg1+0x18] − f[t5+0x18]`, `sqrt(t8)`; `0x143759d62 f[arg1+0x48] = v1` | Computes distance `d = sqrt(dx² + dz²)` in tiles from the object to the build-mode reference point (0 if handle `0xffff` / no reference) and stores it at `+0x48` | not used | `short 0x143759c40`; call at `0x14337ffeb` |
| `0x143760880` (1563 B); `0x143760ce4 t9 = int(f[arg1+0x48] * 30)`; `0x1463243f0` bytes `00 00 f0 41` (= 30.0f) | Deconstruction state record update: delay `trunc(30·d)` ms, overridden to 0 for health flag (`0x14372edd0`), blueprint keeps it; duration `D` or `D >> 1` for fade | not used | `short 0x143760880`; float constant at `0x1463243f0` |
| `0x14375fa70` (75 B); `0x14375fab6` calls `0x143760880` | Picks Mesh duration: `arg2 == 0 → +0x30 DeconstructionEffectDuration` (default 3000 ms), else `+0x38 MoveEffectDuration`; calls `0x143760880(arg1, v1, arg2+1)` | not used | `short 0x14375fa70` |
| `0x1424d2030` (2584 B); `0x1424d20bc start = clock + arg3`; smoke spawn `0x1424d28bd` (`0x14255bd70(..., 25, ...)`) | Creates the type-0 visual-state record (`+0x18` state, `+0x1c` start, `+0x2c` len) and spawns the collapse smoke particle record (root only, scale × MeshRadius if > 0); `collapse_smoke.cfg` has no sound tracks | not used | `short 0x1424d2030`; call at `0x1424d28bd` |

**Viewer gaps (read-only, no code changed).** `rust/sound/src/rules_117.rs` handles `What::Ruined`/`What::Shot` through `obj_destroyorkill`/`obj_ruinedowned`/`obj_ruinedbycombat` only (lines 43, 481-483, 525, 536) and installs `KNOCKS` 50105 (`evt_ux_3d_construction_farm_module_self_destroy_tp_start`, line 503); it has no `obj_selfdestroy` event-50 route for the player's target-mode demolish. `rust/sound/src/happens.rs:17-51` has no demolish/removal `What` variant. `rust/sound/src/library.rs:518` filters loaded lists with `rules.lists()` (only `obj_active`, `unitsounds/unt_movestart`, `obj_destroyorkill`), so `OBJ_SelfDestroy`/`BLD_MP_Destroy` are not played. `rust/app/src/picture/` has no removal sound call; `picture/mouse.rs:112-119` / `desk/plot.rs:888-909` `takes()` only removes the laid/drawn object. No viewer code applies the `trunc(30·d)` visual delay (Job 213 viewer gaps).

**Old-doc / existing-section checks (read again today; old text untouched).**

- `docs/shared/fixes/sound.md` Job 208 row "Taken away / demolished" (line 3489) and the Job 213 mark (line 3491): **confirmed 2026-12-30** — event 50 via `0x14337fdb0` bit 5 at `0x14337ff3d` → thunk `0x1433838a0`; `6` uses `+0x28`; multi-object direct path clears bit 5 per-object (verified `0x142fe0508..0x142fe0525`). **Addition:** MP sessions event 50 reads template `+0x650` = `MultiplayerBuildingSounds/BLD_MP_Destroy` (7 MP vectors at `+0x5f0..+0x680`, reader `0x1428409f0`), not `+0x40`; multi-target loop end calls protected batch thunk `0x142ff76c0` with event 50, averaged position and counts. **WRONG:** the details of `0x14f1be8b0` body (component 733, StateBits `&0x21`, counter < 100, fallback asset GUID, calls `0x143661740`) are at/above `0x1478ed000` and not proven below boundary.
- `docs/shared/fixes/sound.md` Job 208 formula 7 (line 3502-3503) — **WRONG, 2026-12-30:** (1) dispatcher takes **4** args `(out, assetGuid, template, event)`, no `variant u16`; `t2 = i16(w[q[q:thread[88]]+0x198])` is a local-player id compared with `u16(0x142e0e370())`, not a variant argument (`0x1436621d0..208`, call `0x143661794` code today). (2) invalid session (`[0x14746ec98]` 0 or 8) with non-0xffff variant returns **empty** (`0x143662473`), not single-player fallback. (3) The MP offset table is wrong: raw today `case 0(event 2) → +0x608` (BLD_MP_MoveStart), `case 1(event 3) → +0x5f0` (BLD_MP_Build), `case 2(event 4) → +0x638` (BLD_MP_Upgrade), `case 12(event 14) → +0x620` (BLD_MP_MoveSuccess), `case 18(event 20) → +0x668` (BLD_MP_RuinRepaired), `case 22(event 24) → +0x680` (BLD_MP_Downgrade), `case 48(event 50) → +0x650` (BLD_MP_Destroy) — not `+0x6a0`/`+0x650` as written there; single-player table lines remain valid (event 50 → `+0x40`, event 6 → `+0x28`).
- `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md` Job 213 §2 (line 4852), §3 (line 4855): **confirmed 2026-12-30** — flags bit-5 sound call before bit-14 state record; no size/kind branch; delay formula `trunc(30·d)` at `0x143760ce4` with `30.0f` at `0x1463243f0`, `d` from `0x143759c40` (`sqrt(dx²+dz²)`), health flag zeroes delay; sound at `t_exec`, visual at `t_exec + trunc(30·d)` ms. **WRONG/not below boundary:** `0x14f1be8b0` is above `0x1478ed000`; its body claims (comp733, StateBits `&0x21`, session+0xfc<100, asset GUID fallback, call `0x143661740` at `0x14f1be930`) are INFERRED/UNKNOWN, not proven; below boundary today: `0x14337ff3d` calls thunk `0x1433838a0` with event 50/6.
- Job 208 sound.md "Open issues" line 41 ("what an event sets before it plays … a small and a large building sound like a medium one when they are placed or torn down"): the demolish code path itself does not read size (confirmed 2026-12-30); any small/large difference comes from the asset/template XML Audio lists + Wwise switch action (Job 195 / 217B), not from a size branch in `0x14337fdb0`.

**UNKNOWN (parent piece).** Protected code at/above `0x1478ed000` (`0x1511c24c0` queue body, `0x14f1be8b0` destruct helper body, `0x14fc95b50` sample start, `0x14e1f6180` batch callee, `0x14e115820` target-mode id getter, `0x14a27b610` spawner body): exact tick length `t_click → t_exec`, sample start within the tick, and whether smoke spawn waits for the visual `start` are UNKNOWN. No game frame was observed. Whether the shipped asset/template lists have size variants is Job 217B (data side).

## Job 233 — Anno 117: who asks for `BLD_MoveSuccess` (14), `BLD_Copy` (31), `BLD_Downgrade` (24), and the state bit behind `OBJ_ConnectedToStreet` (53) (shrunk scope; 2026-12-30; installed Anno117.exe build 390 below 0x1478ed000; subagent 233)

**Read again by checks, 2026-12-30.** For window's W38:
- **confirmed 2026-12-30:** all 36 calls of `0x143661740` were counted again and the number read at each (33 below the boundary, 3 protected): constants 0, 1, 2, 3, 4, 5, 7, 8, 9, 13, 20, 29, 30, 33, 36, 42, 47, 49, 53, 59, 62, chosen ones 44/45/46 (`0x140a96ff0`) and 51/19/63 (`0x1437b09a0`), and four that come from data (`0x143384ec0`, `0x143783cc0`, `0x1437f8e40`, `0x143d34ea0`: read as a word, where it comes from not read again). The calls of `0x143515ce0` hand over 15, 23, 3, 50, `x * 2 + 1` and `(x ^ 1) + 22`. None is 14 (`BLD_MoveSuccess`), 24 (`BLD_Downgrade`) or 31 (`BLD_Copy`).
- **What that means for the program:** that the game plays these three when one moves, copies or downgrades is INFERRED from their names; no code that can be read says so. If they are played there, the comment beside it must say so.
- **confirmed 2026-12-30:** `OBJ_ConnectedToStreet` (53) is played when bit 4 of the second word was set before and is not after, and the building belongs to the one who plays (`0x1433886e0(obj, 0)` gives `i[obj+0xc]`). That the bit means "has no street" stays INFERRED. Not read again: the table of offsets in `0x143662160`, the name of number 0.

**Front summary (answer first).**
- **14 `BLD_MoveSuccess`, 24 `BLD_Downgrade`, 31 `BLD_Copy`: no below-boundary caller asks for them.** All 36 refs of `0x143661740` read (33 calls in 32 below-boundary functions + 3 protected calls); all 20 callers of `0x143515ce0` and dispatcher paths checked. Constants used below are 0,1,2,3,4,5,7,8,9,13,20,29,30,33,36,42,47,49,53,59,62; variable paths resolve to 44/45/46, 4, incident data word (`0x143783cc0`), 51/19/63 (`0x1437b09a0`), 59/42, 7, 49, 62, 8, 9, 4-from-command (`0x143d34ea0` reads record +0x46; only sender `0x143384ec0` always writes **4** there, `dword 0x00040101` at `[rbp-4Ch]`), or unit queued events (`0x1437f8e40` `CPropertyUnit` +0x228/+0x240; writer not located). **Only 3 protected call sites remain**: `0x14d552610` (`0x14d5528a9`), `0x14f1be8b0` (`0x14f1be930`), `0x14ff80a70` (`0x14ff80c9c`); bodies NOT read/UNKNOWN. Names nothing below boundary asks for: **14, 24, 31**.
- **`OBJ_ConnectedToStreet` (53):** `0x143661630` is **vtable slot 2 (+0x10) of `CPropertySoundEmitter` interface table `0x14574d560`**; signature `(comp, u16 event, oldState*, newState*)`. Event 9 branch: requires old `b[old+4] & 4 != 0` and new `i[new+4] & 4 == 0` (**bit 2 of second word goes 1→0**) **and** ownership compare `0x1433886e0(q[comp+8],0) == i[thread[88]+0x1a0]` → plays 53 once per 1→0 transition; does not fire while clear or on 0→1. **Ownership compare = participant/owner id equality** (`0x1433886e0(obj,0)` returns `i[obj+0xc]`; same predicate chooses 19 `OBJ_RuinedOwned` vs 63 `OBJ_RuinedNotOwned` in `0x1437b09a0`) — not cursor/tile (older notes WRONG).
- **Does bit `(state+4)&4` mean "lacks its street"?** **INFERRED, not proven:** 1 before → 0 after plays "ConnectedToStreet" sound, so 1 = not connected/lacks street, 0 = connected. Sender of component event 9, struct type of old/new state, and writer/clearer of bit 2 are UNKNOWN (no below-boundary direct caller/ref of slot 2; dynamic virtual call).
- **Event 0 name WRONG in sound.md checks:** the function plays event **0 `OBJ_Active`** (template +0x10), not `OBJ_Select`; `OBJ_Select` is event **12** (+0x58) and goes to global path `0x14e20a790` (not `0x14fc95b50`). Switch offsets for 14/24/31/52/53 confirmed (`0x14366228b`..: 14 +0xb8, 24 +0x130, 31 +0x160, 52 +0x118, 53 +0x5d8, 0 +0x10, 12 +0x58).
- **Counts:** PROVEN 30, INFERRED 3, UNKNOWN ~9 listed in §3 (3 protected callers + open questions: event 9 sender, state struct type, bit writer, unit vector writer, incident event numbers); 3 wrong old-note marks (sound.md 3480 OBJ_Select name; OCB 3129 / ground-water 1394 cursor-tile wording) + one old address mapping inside `0x143d34ea0` corrected (record +0x46).


### Job 233 — Anno 117 build 390: BLD_MoveSuccess/BLD_Copy/BLD_Downgrade triggers and OBJ_ConnectedToStreet state bit (subagent 233)

Static only, installed `Anno117.exe` build 390 below `0x1478ed000`, `anno_research 117 about/short/code/bytes/callers/refs/slots/pattern` + read-only docs/rust/game data. Nothing run, no repo file edited. Scratch:
`C:\Users\vadim\AppData\Local\Temp\opencode\ds\data\job233\` (`143d34ea0.txt`, `143384ec0.txt`, `143d1ded0.txt`, `143d22730.txt`, this file).

## 1. Short answer

1. **Events 14 (`BLD_MoveSuccess`), 24 (`BLD_Downgrade`), 31 (`BLD_Copy`): no readable (below-boundary) caller asks for any of them.**
   - All 36 references to the object play function `0x143661740` were read (**33 calls in 32 below-boundary functions + 3 calls in protected bodies** = 35 calling functions total). Below boundary: every constant is one of 0,1,2,3,4,5,7,8,9,13,20,29,30,33,36,42,47,49,53,59,62; every variable was followed and resolves to a small closed set (below: 44/45/46, 4, incident data field, 51/19/63, 59/42, 7, 49, 62, 8, 9, 4-from-command, unit sound queue). **None can be 14, 24 or 31** except the two dynamic data/queue paths and the 3 protected callers:
     - `0x143783cc0` plays `w[arg1+2]`, a u16 sound-emitter number from an incident record (data-driven; shipped incident sounds are incident numbers; not a build event). Its callers are `0x143737f70`, `0x1437873c0`, `0x143787460`.
     - `0x1437f8e40` (`CPropertyUnit` tick) plays u16 numbers from the unit's own queued vectors `+0x228..+0x230` (and +0x240 via protected `0x14fc968e0`); no building/build-mode path; writer of the +0x228 vector not located (UNKNOWN). Unit component, not property 733 of a building.
     - `0x143d34ea0` (command handler, hash pair `0xCAE18AF1:0x7D66BAED`, called from `0x143d1ded0` at `0x143d2169c`) plays an optional u16 event from command record offset **+0x46** if it is not `0xFFFF` (`0x143d3522c..447`). The **only** sender of that command found by byte pattern (`edba667d` / `f18ae1ca`) is `0x143384ec0` at `0x1433850a5..b7`; it always writes **4** there (`dword 0x00040101` at `[rbp-4Ch]` -> bytes at record +0x46..+0x47 = `04 00`; direct path also uses constant 4 `s_92`, `0x143385273/284`). So this variable is always 4 (`BLD_Upgrade`), not 14/24/31.
   - All 20 direct callers of the global/batch play `0x143515ce0` pass only constants: 15, 3, 23, `arg6*2+1` (refute: arg6=1 → 3), 50, 22/23 (refute: `(arg5^1)+0x16` with arg5=1 → 22), effectively constants today. None passes 14/24/31.
   - The dispatcher `0x143662160` is called from `0x143661740`, `0x143661ef0` (GUID getter only; its 8 callers pass 25,26,27,28,34,35 — unit/other events), `0x1436620e0` (batch), and protected `0x14fc968e0`. Nothing else.
   - **Therefore 14 / 24 / 31 can only come from the 3 protected call sites** (or protected bodies not readable): `0x14d552610` at `0x14d5528a9`, `0x14f1be8b0` at `0x14f1be930`, `0x14ff80a70` at `0x14ff80c9c`. Bodies at/above `0x1478ed000`: **NOT read, UNKNOWN**. Note `0x14f1be8b0` is the thunk target `0x1433838a0` called by `0x14337fdb0` with event 6/50 (destruct), so it is in the destruct sound path; whether it passes 14/24/31 to `0x143661740` in any branch is UNKNOWN.
   - **Names nothing below boundary asks for: 14 `BLD_MoveSuccess`, 24 `BLD_Downgrade`, 31 `BLD_Copy`** (and, from job 208, 6/50 only through thunks; 52 was out of shrunk scope and not re-read here).

2. **`OBJ_ConnectedToStreet` (53), `0x143661630`**
   - It is **vtable slot 2 (+0x10)** of the `CPropertySoundEmitter` interface table **`0x14574d560`** (slots: 0 dtor `0x1433d0450`, 1 `0x1436614f0` handles arg2==7, 2 `0x143661630`, 3 `0x1436614a0` accept predicate: true for arg2 ∈ {0,1,4,7,8,9}). Signature: `(comp, u16 event, oldState*, newState*)`.
   - Event 9 branch (`0x14366169f..6fb`): save `b[thread[88]+0x190]`, clear it; require **old** `b[old+4] & 4 != 0` and **new** `i[new+4] & 4 == 0` (bit 2 of the second word goes **1 -> 0**); then require `0x1433886e0(q[comp+8],0) == i[thread[88]+0x1a0]`; if all hold call `0x143661740(comp, i[q[comp+8]+8], 53)`; restore the TLS byte. That is once per 1->0 transition of the bit; event 53 does not fire while the bit stays clear or on 0->1.
   - **The ownership compare (verified, corrects older wording):** `0x1433886e0(obj, 0)` returns `i[obj+0xc]` (mode 0 branch in `0x1433886e0`: `test dl,dl; je -> mov eax,[rbx+0Ch]`). It is the participant/owner id: `0x143384ec0` stores it as `s_c4` of the create record; `0x1437b09a0` (`RuinStateHelper::EnterRuinState`) uses `0x1433886e0(obj,0)==i[thread[0x1a0]]` to choose **19 `OBJ_RuinedOwned`** vs **63 `OBJ_RuinedNotOwned`** (51 for combat). `thread[88]+0x1a0` is the current-context participant; command handlers `0x143d34ea0`/`0x143d34aa0`/`0x144140c20` and `0x1437b09a0` save/set/restore it. So the condition is **"building belongs to the current/local participant (own building)"**, not a cursor/tile test.
   - **Kind 8** (`0x143661689..698`): old `b[old]&1 == 0`, new `b[new]&1 != 0` -> `0x143662040(comp)`. `0x143662040` requires `b[obj+0xb4]&1`, comp flags `+0x10` bit1 set, bit2 clear, bit4 clear, health not ruined, then plays **event 0** via `0x143661740` and sets comp flag `+0x10 |= 0x10`.
   - **Does bit `(state+4) & 4` mean "lacks its street"?** **INFERRED, not proven.** Direction fits: the bit is 1 before and 0 after, and the sound is named "connected to street", so 1 = "not connected / lacks street", 0 = connected. But the sender of component event 9 (which supplies old/new pointers), the struct type of `arg3/arg4`, and the writer/clearer of bit 2 at +4 were **not found below boundary**. Nothing below `0x1478ed000` calls slot 2 directly (indirect call; no ref/table to the slot; all 79 sibling property tables have the same interface). The event ids 8/9 are shared component-event kinds (e.g. `CPropertyUnit` vtable `0x145728a58` slot 2 `0x1437f7f10` switches on arg2 0..8; slot 3 `0x1436225b0` accepts 0..8; `CPropertySoundEmitter` slot 3 accepts 0,1,4,7,8,9). So the bit itself and who sets it stay **UNKNOWN**; the "lacks street" reading stays INFERRED from the sound's name and 1->0 direction only.

3. **Checks marks in `sound.md` Job 208 (117 lines 3472-3487) — confirmed / corrected**
   - **Confirmed today:** event switch `0x14366228b` in `0x143662160`: single offsets `14 -> +0xb8`, `24 -> +0x130`, `31 -> +0x160`, `52 -> +0x118`, `53 -> +0x5d8`, `0 -> +0x10`, `12 -> +0x58`, `3 -> +0x70`, `4 -> +0xe8`, `5 -> +0x100`, `6 -> +0x28`, `50 -> +0x40`; `0x143661630` bit condition old set -> new clear, own-building compare; `0x143661740` gate `b[comp+0x10]&8`, dispatcher call, event 12 special path to `0x14e20a790`, others to `0x14fc95b50`; `0x143385064 C7 45 B4 01 01 04 00` constant **4** (`BLD_Upgrade`) also queued in the build/replace command (record +0x46 = 0x0004); `0x143661630` branch for event 0 -> `0x143662040`.
   - **WRONG (name only, sound.md line 3480):** "plays event 0, `OBJ_Select`". Event ordinal **0** selects template `+0x10` = **`OBJ_Active`** (XML reader `0x1428445a0`: `"OBJ_Active"@0x14565fc78` clears list `+0x10..+0x18`; `OBJ_Select` clears `+0x58..+0x60`; `OBJ_ConnectedToStreet` clears `+0x5d8..+0x5e0`). `OBJ_Select` is ordinal **12** (`+0x58`), which `0x143661740` sends to the global-sound path `0x14e20a790` (not to `0x14fc95b50`). The checks line 3496 "event ordinal 12 (OBJ_Select) goes to 0x14e20a790" is right.
   - **Still UNKNOWN (confirmed):** who asks for 14, 24, 31 below boundary — nobody; only the 3 protected call sites remain. `BLD_BuildNewUnique` (52) was not re-read in this shrunk job (out of scope).
   - **Old doc marks found on the way (WRONG, place where they stand):**
     - `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md:3129` and `docs/shared/fixes/ground-water-and-placement.md:1394` say `0x1433886e0(v3,0)` = "cursor tile equal object's tile". **WRONG, 2026-12-30:** mode 0 returns `i[obj+0xc]`, owner/participant id; both `0x1434f9460` (compares with `i[q[0x14746ec60]-8+0x74]`, the local player's participant id) and `0x143661630` / `0x1437b09a0` compare owner ids, not tiles. (The rest of the 0x1434f9460 hint description stands.)
     - `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md:1036` and `docs/shared/fixes/sound.md:3583` "triggers for BLD_MoveSuccess/Copy/Downgrade NOT FOUND" stands as NOT FOUND below boundary / protected UNKNOWN.

## 2. Address / byte table (Anno 117 build 390)

| Address · bytes / key | What the code does in the engine | Viewer today (read-only) | Finds again |
|---|---|---|---|
| `0x143661740` (308 B; `0x143661761 f6 41 10 08`; `0x143661794 call 0x143662160`; `0x1436617c1 event==12`; `0x1436617dd call 0x14e20a790`; `0x1436617f9 call 0x14fc95b50`) | Plays a SoundEmitter event on the object's sound component: gate `b[comp+0x10]&8`, template via `0x142a13e90`, dispatcher `0x143662160(out, assetGuid, tmpl, event)`; every GUID: event **12** (`OBJ_Select`) -> global `0x14e20a790(q[0x14746ed58]-8, guid)`, all other events -> protected `0x14fc95b50(comp, guid)` (body UNREAD). | not used; `rust/sound/src/rules_117.rs` only maps `Built->constructionsounds/bld_build`, `Upgraded->bld_upgrade`, `Ruins/Shot->obj_destroyorkill`, `OBJ_Active` loop, units; no 14/24/31/53. | bit test `f6 41 10 08`; call dispatcher; test `arg3==12`; call `0x14e20a790` / `0x14fc95b50`. |
| `0x143662160` (5888 B; MP switch `0x143662229`; single switch `0x14366228b`) | SoundEmitter dispatcher (4 args `out, assetGuid, template, event`): MP table first when local player/variant+session valid and event 2..50 (event 14 MP `+0x620`, 24 `+0x680`, 3 `+0x5f0`, 4 `+0x638`, 50 `+0x650`); else single table: `14 +0xb8`, `24 +0x130`, `31 +0x160`, `52 +0x118`, `53 +0x5d8`, `0 +0x10`, `12 +0x58`, `3 +0x70`, `4 +0xe8`, `5 +0x100`, `6 +0x28`, `50 +0x40`; unknown/39/41/>64 fallback `0x1436635f9`. | not used | switches `0x143662229`/`0x14366228b`; offsets. |
| `0x143661630` (272 B; jump table at `0x143661655`; event 8 `0x143661689`; event 9 `0x14366169f`; call `0x1436616f6`) | `CPropertySoundEmitter` slot 2. Event 4/7 -> `0x143661fa0` (object/health notification helper), event 4 also `0x143663860(comp,0)` (start active sound); event 8: selected bit old 0 -> new 1 -> `0x143662040`; event 9: old `b[old+4]&4` set, new `i[new+4]&4` clear, owner `0x1433886e0(obj,0)==i[thread[0x1a0]]`, then `0x143661740(comp,asset,53)`; saves/clears/restores TLS `thread[0x190]`; events 2/3/5/6 nothing. | not used | immediate 53 at `0x1436616f6`; `cmp dx,9`; bit tests at `0x1436616bf..6cf`; owner compare `0x1436616d7..6e4`. |
| `0x14574d560` (vtable, slots at `0x14574d560..`) | Interface table of `CPropertySoundEmitter`: slot0 `0x1433d0450`, slot1 `0x1436614f0` (event 7 = update sound emitter position), slot2 `0x143661630`, slot3 `0x1436614a0` (accepts 0,1,4,7,8,9), slot5 `0x143661ad0` (start sounds / `0x143663860`), slot8 `0x143661b20 -> 0x14fc9be80` protected, ... 16 slots shown; 27 functions in table `slots 0x14574d560`. Named by pool fns `0x1433ca830`, `0x1433ca8c0`, `0x1433d0450`, `0x1433e1fb0`. | not used | table bytes; `slots 0x14574d560`. |
| `0x1436614a0` (77 B) | Slot 3 predicate: arg2 ∈ {0,1,4,7,8,9} -> true, {2,3,5,6} -> false, >9 -> false. | not used | jump table in function. |
| `0x143662040` (151 B; event 0 call `0x1436620c1`) | Arms `OBJ_Active` (event 0) on a sound component when `b[obj+0xb4]&1`, comp flags `+0x10` bit1 set, bit2 clear, bit4 clear, health comp 386 not ruined (`0x14372edd0`), then `0x143661740(comp,asset,0)` and sets `+0x10 |= 0x10`. | not used | event immediate 0 at `0x1436620c1`; flags test. |
| `0x1433886e0` (175 B; mode0 `0x143388786 mov eax,[rbx+0Ch]`) | Returns an object's owner/participant id `i[obj+0xc]` for mode 0 (other modes return comp 380 field `+0x10`, or property-based values; mode 7 special). Used as identity in create record `0x143384ec0` (`s_c4`) and own/other ruin sound `0x1437b09a0`. | not used | `mov eax,[rbx+0Ch]`; `test dl,dl`; callers `0x143384ec0`, `0x1437b09a0`, `0x143661630`, 800+ others. |
| `0x1437b09a0` (`RuinStateHelper::EnterRuinState`; `0x1437b0a05` sets `thread[0x1a0]`; sound select `0x1437b0ddc..e2a`) | Saves `i[thread[0x1a0]]`, sets it from `0x1433886e0(obj,0)`, then on ruin plays event **51** `OBJ_RuinedByCombat` if combat else **19** `OBJ_RuinedOwned` if `0x1433886e0(compOwner,0)==i[thread[0x1a0]]` else **63** `OBJ_RuinedNotOwned`; restores. Proves the `0x1433886e0(obj,0)==thread[0x1a0]` predicate = own object. | not used | immediates 51/19/63; TLS save/restore. |
| `0x143783cc0` (217 B; call `0x143783d33` event `w[arg1+2]`) | Incident sound on a building/unit: resolves owner ref via `0x1437c4a40`, gets comp 733, plays `w[arg1+2]` (normal path) or `0x14fc968e0(comp, w[arg1+2])` when `b[arg1]==0`; sets `ObjectInfectedSwitch` from SessionSoundConfig `+0xaac` on the comp. Callers `0x143737f70`, `0x1437873c0`, `0x143787460`. Record +2 comes from incident data (u16 sound id). | not used | call `0x143661740` at `0x143783d33`; word `[arg1+2]`. |
| `0x1437f8e40` (772 B; `0x1437f8ebe` call event `w[v1]`; `0x1437f8ee6` protected stop; vectors `+0x228..0x230`, `+0x240..0x248`) | `CPropertyUnit` tick (vtable `0x145728a58` slot `+0x48`? / table `0x145728b20`): plays queued u16 events in `+0x228` on comp 733 via `0x143661740`, stops queued events in `+0x240` via protected `0x14fc968e0`, processes position updates, clears both vectors, runs unit/feedback tick. Writer of the event vectors not found below boundary (UNKNOWN). | not used | call `0x143661740` at `0x1437f8ebe`; vectors `+0x228/+0x240`. |
| `0x143d34ea0` (1321 B; call `0x143d2169c`; `0x143d351e2` BuildGameObject; `0x143d3522c..447` optional sound; `0x143d35247` call) | Command handler (dispatcher `0x143d1ded0` hash `0xCAE18AF1:0x7D66BAED`): reads 16-byte object handle + 0x4C-byte build record; resolves old object (`0x143176430(...,33)`), destructs it (`0x1433814e0`), builds new object `0x143150c30`; if record word `+0x46` (stack `[rbp-3Ah]`) != `0xFFFF` and comp 733 present, calls `0x143661740(comp, asset, word)`. It also sets TLS `thread[0x1a0]`/`[0x198]` from optional payload fields. | not used | hash pair at `0x1433850a5..b7` / `0x143d21654`; `movzx r8d,word [rbp-3Ah]` at `0x143d3522c`. |
| `0x143384ec0` (1186 B; `0x1433850a5 mov r8d,7D66BAEDh`; `0x1433850b2 mov edx,0CAE18AF1h`; `0x143385064 C7 45 B4 01 01 04 00`; `0x143385273/284`) | Build/replace object (places a new object from an old one; used by upgrade/plan paths): fills 0x4C-byte build record; writes dword `0x00040101` at `[rbp-4Ch]`, so record +0x44=1, +0x45=1, **+0x46 word = 0x0004**; when `arg4!=0` queues command `0xCAE18AF1:0x7D66BAED` (16-byte header + 76-byte record) and returns; when `arg4==0` calls `0x143150c30` directly and if comp 733 and `s_92!=0xFFFF` plays event `s_92` (=4) at `0x143385284`. Callers: `0x14306b7e0`, `0x143386ae0`, `0x1433872e0`, `0x1434bcc60`, `0x143606ce0`, `0x143cbe9c0`, `0x14404cd50`, `0x144104ce0`, `0x144104fe0`, `0x1441052c0`. | not used | constant bytes `C7 45 B4 01 01 04 00`; hash pair; calls `0x143661740` at `0x143385284`. |
| `0x1428445a0` (SoundEmitter XML reader; tags `OBJ_Active` 0x14565fc78 -> clears `+0x10..+0x18`; `OBJ_DestroyOrKill` 0x14565fc38 -> `+0x28`; `OBJ_SelfDestroy` 0x14565fc50 -> `+0x40`; `OBJ_Select` 0x14565fc10 -> clears `+0x58..+0x60`; `OBJ_ConnectedToStreet` 0x145660d58 -> clears `+0x5d8..+0x5e0`) | Parses the SoundEmitter property into template lists; confirms event ordinal -> list identity: 0 OBJ_Active, 12 OBJ_Select, 53 OBJ_ConnectedToStreet. | `rust/sound/src/index.rs` reads XML by tag string directly, not this exe map. | tag strings and list offsets. |
| `0x143661ef0` (173 B; call dispatcher `0x143661f29`) | Returns first Audio GUID of an event for a component's owner (no playback); 8 callers pass 25,26,27,28,34,35. Not a trigger for 14/24/31. | not used | call dispatcher; callers list. |

## 3. UNKNOWN / INFERRED / protected

- **UNKNOWN / protected bodies NOT read (at/above `0x1478ed000`, listed as protected body NOT read):**
  - `0x14d552610` (call site `0x14d5528a9` calls `0x143661740`; argument unknown)
  - `0x14f1be8b0` (call site `0x14f1be930` calls `0x143661740`; thunk target of `0x1433838a0`, called with event 6/50 from `0x14337fdb0`; full body unknown)
  - `0x14ff80a70` (call site `0x14ff80c9c` calls `0x143661740`; argument unknown)
  - playback wrappers `0x14fc95b50`, `0x14e20a790`, `0x14e1f4230`, `0x14fc968e0`, `0x14fc9be80` (bodies NOT read; call sites only).
  These 3 protected callers are the only remaining possible static sources of 14/24/31 below the boundary rule.
- **UNKNOWN:** sender/dispatcher of component event 9 (slot 2 of property interface `0x14574d560`) and of event 8; the type/layout of the old/new state structs `arg3/arg4`; who sets/clears bit `(state+4)&4`. No direct caller/ref of slot 2 exists; dynamic virtual call.
- **INFERRED:** bit `(state+4)&4` = "lacks its street / not connected to street" (1 before -> 0 after plays `OBJ_ConnectedToStreet` 53; only the name and direction support it). Not proven by a writer.
- **INFERRED/UNKNOWN:** writer of `CPropertyUnit+0x228/+0x240` queued sound-event vectors (not traced); shipped incident event numbers for `0x143783cc0` not re-listed here.
- **Confirmed facts:** no below-boundary constant or resolved variable equals 14, 24, 31 in any call to `0x143661740`, `0x143515ce0`, `0x143662160`, or `0x1436620e0`; event 0 = OBJ_Active (+0x10), event 12 = OBJ_Select (+0x58, global path), event 53 = OBJ_ConnectedToStreet (+0x5d8); ownership predicate is participant ID equality.
- **Counts:** PROVEN 30, INFERRED 3, UNKNOWN ~9 listed in §3 (3 protected callers + open questions: event 9 sender, state struct type, bit writer, unit vector writer, incident event numbers), WRONG old-note marks 3 (sound.md 3480 OBJ_Select name; OCB 3129 / ground-water 1394 cursor-tile wording) plus 1 old-doc address inside 0x143d34ea0 mapping corrected (record +0x46 not stack dword only).


- **Marks from job 309 (2027-01-01, deepseek (DeepSeek V4.1 Flash, Max)):** **confirmed/proven:** sender of component event 9 is notifier slot 2 `0x1433e25f0` driven by `0x1433acfd0` from `CPropertyPausable::SetPaused 0x143623c10`; old/new state struct is `{u32 StateBits (obj+0xB4), u32 PauseReasons (CPropertyPausable 410 +0x10)}`; bit `(state+4)&4` = pause reason index 2, proven `MissingStreet` by `IsPausedByMissingStreet 0x144556040` (not merely INFERRED); writers are only `0x143623c10(comp410,2,on)` at `0x14305dcfa`, `0x14305dff8`, `0x1430a98cf`; event 9 comes from street-connection job `0x14305d820` via dirty slot48 update `0x14305a410`/dispatchers `0x143060c90`/`0x14309d160`; see Job 309 below.

## Job 237 — Both games, each in its own exe and banks: the sound actions our reader skips (Seek/`0x1E03`, `0x1204`, `0x1303`, SetState/SetSwitch) (2026-12-30; 237 original + 237b replacement bank pass + parent own 1800 checks; Anno 117 below 0x1478ed000 only, protected body NOT read/UNKNOWN; static only)


**Read again by `checks`, 2026-12-31: confirmed, and one UNKNOWN answered: where a Seek (0x1E03) goes to.** Both games read the same way (Anno 1800 0x144a923a0, Anno 117 0x1450a3450): a byte (+0x54), then
A (+0x48), B (+0x4c), C (+0x50), then a byte (+0x55). Anno 1800 works out the place at 0x15998fc30 (called at 0x159992414): **place = A + B + U * (C - B)**, U drawn evenly from 0 up to 1; when B and
C are the same nothing is drawn. So A is the base and B to C what is drawn on top: (0, 0, 0.8) begins anywhere in the first 0.8, (0.2, -0.15, 0.15) between 0.05 and 0.35, (0.8, 0, 0) always at 0.8. The first
byte is 1 in all shipped records (count of job 237): then the number is handed on as it is, else as a whole number (0x159992434). That it is a share of the length of the sound (0 to 1), and not seconds, is INFERRED from that byte and
from the shipped numbers. The negative numbers are no contradiction: they are B. In Anno 117 the call lies in the protected part; same record, same numbers: INFERRED.
Confirmed too: 0x1204 is group and state, four bytes each (0x144a91700, 0x1450a0eb0), and sets that state (0x144a916d0); 0x1303 leads to the setter of a parameter (0x144a9cc59 to 0x144a9cc88). Not
counted again: the records in the banks. What one hears of it: a sound that loops (wind, sea, crowd) begins somewhere else each time; ours always begins at its start. **[Job 257, confirmed/refined 2026-12-31: 117 parser `0x1450a3450` reads u8 +0x54, raw dword A +0x48, f32 B +0x4c, f32 C +0x50, u8 +0x55, list `0x1450ca030`; executor `0x1450a3250` = jmp protected `0x15651d370` NOT read. Formula `value=A+B+U*(C-B)` with LCG at `[0x1472dfe60]`, `U=(state>>33)*c` with `c=0x3E00000000200000=4.656612875245797e-10=2^-31·(1+2^-31)` (nearest double to 1/(2^31−1); `U` can reach 1.0 at state>>33=0x7fffffff, p=2^-31), only when C!=B is PROVEN in 117's own siblings `0x1450a0be0`/`0x1450a0c60` and `0x1450a1260`/`0x1450a1370`; for `0x1E00` executor still INFERRED. "Share of length (0..1)" still INFERRED; no 117 sample-position conversion/clamp found below boundary; see Job 257.]**

**The share is PROVEN for Anno 1800 and built (`files`, read in today's exe on 2026-12-31); what stands as INFERRED before this holds for Anno 117 only.** The way from the action to the sample:

- 0x1599922d0 carries the action out: it draws the number once and hands it to the node that the action names, with bit 0 of the record's `+0x3c` = the first byte of the shipped record.
- 0x144a69d60 (slot 18 of a switch container, table 0x144f7ef10) hands it on to those of its children that are playing. So one that starts later is not touched.
- 0x144a60810 (a sound, table 0x144f7e3c0) asks for that bit: `share = min(max(number, 0), 1)`, and calls slot 7 of each playing copy (table 0x144f79be8, made by 0x1449f5840); without the bit slot 6, which takes milliseconds.
- 0x1449f7a20 (slot 7) keeps the share at `+0x29c` of the playing copy and sets bit 7 of `+0x2a5`; 0x1449f7a50 (slot 6) keeps `samples in a second * ms / 1000` there.
- 0x144a54070 makes the place of it when the recording is opened: **`sample = int(ms * share * rate * 0.001)`**, rate in samples a second. `ms` is `samples * 1000 / rate` of one round when the sound
  goes round for ever (`w[+0x2a0]` = 0), else the length of all its rounds (0x15998c430). 0x144a90220 then finds the round: `round = (sample - first) / long`, `place = (sample - first) % long + first`, and that many rounds are left out.
- 0x144a98cf0 and 0x159998830 do the same with that field for other kinds of recordings.

*What we use it for:* `rust/sound/src/bank.rs` (`Jump`, the record), `tree.rs` (`Item::Jumps`), `timeline.rs` (`VoiceTrack::from`): a loop begins somewhere else each time that it starts. An action works on what the
actions before it in the same event have started. *What finds it again:* the functions that read the field with the constant 0.001 (`anno_research 1800 readers 0x29c`).

*Anno 117: not built.* Its records are the same, but the function that makes the sample was not found in the readable part of its exe (45 functions with fields from 0x200 to 0x2e0 looked through, 2026-12-31). Its sounds begin
at their start, and the note says that the action is not played. Not built in either game: such an action with a delay of its own, and a time in milliseconds; no shipped record of job 237 has the second.

**Front summary (answer first).**
- **Encoding (both games):** HIRC type 3 Action = `u32 id`, `u16 kind`, `u32 target`, `u8 0` + Props/ranges + type-specific tail; factories mask `kind & 0xff00` to choose the class (`0x0400` Play, `0x1200` SetState, `0x1300` SetGameParameter, `0x1900` SetSwitch, `0x1E00` Seek), low byte is variant/flags (`0x0403`, `0x1204`, `0x1303`, `0x1E03`); **refute fix: class execute methods compare the exact 16-bit kind** (e.g. 1800 `0x1599922f5/308` 0x1E02/0x1E03; 117 `0x1450cb37d/40a` 0x1302/0x1303 exact), no mask. Viewer `bank_135.rs:99-104` / `bank_172.rs:108-113` skip tails; `tree.rs:25,315-318` only plays `kind & 0xff00 == 0x0400` and drops/logs the rest.
- **All live shipped `.bnk` counts (237b extracted 59 1800 + 19 117 banks; old sound.md counts 31/3/1 and 119 are WRONG as all-live-bank counts):** Anno 1800 `0x1E03` Seek **74** records (11 banks), `0x1204` SetState **107**, `0x1303` SetGameParameter **2**, `0x1901` SetSwitch 2 (old note omitted 1800 1901), `0x0403` Play 81,061. Anno 117 `0x1E03` **1,328 raw = 332 unique × 4 language copies** (`de_de/en_us/fr_fr/zh_cn` of bank 3951764496, 332 each), `0x1204` **264** (1412296107 has 83, en_us 3951764496 14), `0x1303` **58** (1412296107 42), `0x1901` 154, `0x0403` 62,097.
- **Exact record tails (from shipped banks):** `0x1204`/`0x1901`: after Props `u32 group; u32 state` (8 B; state == target in every checked record; 1800 too, extends Job 195). `0x1303`: 16 B `u16 4; u8 scope/flag (1 in 57/58 117 (2 in 1/58); 2/2 = 1 in 1800 (refute fix)); f32 value at +3; 9 zero bytes`; target is **Wwise GameParameter id** in Init bank STMG (117 target 502511203 default 100.0; 1800 targets 3227762254 default 0.0 action 813811521 value 40.0; 4253913680 action 48973846 value 80.0). `0x1E03`: 15 B `u8 1; f32 A +1; f32 B +5; f32 C +9; u16 0` (all records; no props/byte+10=0); target is a HIRC **node id inside the played tree** (Sound kind 2, Blend kind 9, Switch kind 6). Distinct triples: 117 `(0,0,1.0)` 788, `(0,0,0.8)` 496, `(0.8,0,0)` 16, `(0,0,0.9)` 16, `(0,0,0)` 12; 1800 `(0,0,0.8)` 44, `(0,0,0.9)` 15, `(0,0,0.5)` 6, `(0.2,0,0)` 2, `(0,0,1.0)` 2, `(0.6,-0.8,0.2)` 1, `(0.2,-0.15,0.15)` 1, `(0,0,0)` 1, `(0.95,0,0)` 1, `(0,0,0.7)` 1 (refute fix: last two triples corrected) — which float is the seek position/unit is **UNKNOWN** (negative values rule out position-fraction-only). **[Job 257, confirmed bytes/refined structure 2026-12-31: parser reads u8→+0x54, raw dword A→+0x48, f32 B→+0x4c, f32 C→+0x50, u8→+0x55, then varint count via `0x1450ca030`; all 332 shipped en_us `0x1E03` have +0x55=0,count=0; triples counted; see Job 257.]**
- **1800 exe below boundary (237 + parent own):** factory `0x144a5f5a0` on `kind & 0xff00` (`0x1E00`→`0x1599920e0`, `0x1200`→`0x144a91650`, `0x1300/0x1400`→`0x159991180`, `0x1900`→`0x144a91770`, `0x0400`→`0x144a90630`); `0x1E00` class size 0x58 vtable `0x144f81100`, parser `0x144a923a0` (u8 flagA → +0x54; 12 B f32/quirk +0x48/+0x4c/+0x50; u8 flagB → +0x55; list parser `0x144a92d30`, `{u32,u8}` at +0x38), executor `0x1599922d0` vtable slot 7 (thunk `0x144a921d0`): kind `0x1E02/0x1E03` resolves target `0x144a5f760`→`0x144a07130(q[0x1462b82f8], i[+0x30], (b[+0x36]>>6)&1)`, evaluates value by `0x15998fc30(action+0x48)` (three floats + RNG `[0x1462b82a0]`; sibling formula `value = f48 + f4c + U·(f50−f4c)` with `state=state·0x5851F42D4C957F2D+1`, `U=(state>>33)·2^-31` — **INFERRED** same as 117 because instruction order inside `0x15998fc30` not line-read), builds record type 4 with float value if b[+0x54] else `cvttss2si` int, flag from +0x55, calls target vt18 (+0x90), releases; kinds `0x1E04/0x1E05` listener path `0x144a287f0`. **Parent own checks:** `0x1204` parse `0x144a91700` reads `u32 group +0x38`, `u32 state +0x3c`; execute `0x144a916d0` calls `0x144a08860(q[0x1462b82d8], i[arg1+0x38], i[arg1+0x3c], 0, 0)`. `0x1303` parse `0x144a931d0` reads flags byte low5 into +0x36, calls vt9 type parser (`0x144a91b80`→`0x1599919f0`) then list parser `0x144a92d30`; execute `0x144a9c9f0` handles `w[+0x34]` 4866/4867 (0x1302/0x1303) at `0x144a9cc5e..0x144a9cc7f` calling `arg1.vt13(arg1,0,q[arg2+0x40])` (slot +0x68 `0x144a91ad0`).
- **117 exe below boundary (237):** action factory `0x1450577a0`; common parser `0x145058170` (delay property `0x3A` scaled by `i[0x146baa484]/1000`; refute fix); `0x1E00` ctor `0x1450a31f0` size 0x58 vtable `0x1453b7de8`, parser `0x1450a3450` (same layout as 1800), list parser `0x1450ca030` (7-bit varint count + N×`{u32,u8}` stored 8 B), executor `0x1450a3250` = `jmp 0x15651d370` **protected ≥0x1478ed000, NOT read/UNKNOWN**; `0x1204` ctor `0x1450a0e20` vtable `0x1453b7ba8`, parser `0x1450a0eb0` `u32 group +0x38; u32 state +0x3c`, execute `0x1450a0e80` = `jmp 0x156510140` **protected, NOT read (UNKNOWN)**; `0x1300` ctor `0x1450a1090` vtable `0x1453b7c58`, parse vt9 `0x14509d850`/`0x1450a1490`: flags byte low5 XOR +0x36, bool +0x58, f32 value +0x48/min +0x4c/max +0x50, u8 mode +0x54, list at +0x38; helpers `0x1450a1370/0x1450a1260` compute `v = f48 + f4c + U·(f50−f4c)`, `U=((state>>33)&0x7fffffff)·2^-31`, state=state·0x5851F42D4C957F2D+1 at `[0x1472DFE60]`, send via `0x144fdf4e0`; execute `0x1450cb1c0` switches `w[+0x34]&0xff00` (0x1302 branch not read to end). **[Job 257, confirmed 2026-12-31: 117 `0x1E00` ctor `0x1450a31f0` size 0x58 vtable `0x1453b7de8`, parser `0x1450a3450`, list `0x1450ca030`, executor `0x1450a3250`=jmp protected `0x15651d370` NOT read; vtable slots 8/9/10 = 0x1450a3250/0x1450a3450/0x1403d4d80 from 0x1453b7e28 (slot 8 e28, slot 9 e30, slot 10 e38); formula proven in 117 siblings with double `0x1453aedf8=0x3E00000000200000=4.656612875245797e-10` (old "2^-31" WRONG at endpoint: product with 0x7fffffff is exactly 1.0, so U∈[0,1] inclusive); share still INFERRED; see Job 257.]**
- **What viewer should do:** parse whole tails (keep `What::Action {kind,target,props,tail}`), stop dropping non-Play for state/switch/parameter/seek; 0x1204/0x1901 set State/Switch group→state before/with Play; 0x1303 set GameParameter id (target) to f32 value; 0x1E03 seek/jump target node voice using A/B/C per the Wwise action (which field/unit UNKNOWN). 117 execution order/lifetime protected UNKNOWN; 1800 0x1204/0x1303 exact effect handlers in `0x144a08860`/`0x144a91ad0` not read to end.
- **Counts:** bank rows 59+19, action kinds 7+7; 237 original 21 address rows; 237b layouts 4; UNKNOWN list: which of A/B/C is seek position/formula/units/when, 0x1303 +7..15 fields/+2 scope/timing, 0x1204/0x1901 order/lifetime, 117 protected executors, 1800 handler internals; INFERRED: 0x1E03 is Wwise Seek, 0x1303 is Wwise SetGameParameter, 1800 Seek value formula same as 117; PROVEN: bank layouts/counts/examples/targets, factories/classes/parsers/formulas/1800 Seek executor/117 0x1204 parser/viewer lines.


### Job 237 — sound actions our reader skips, original pass (subagent 237)

Time-boxed partial answer (2026-12-30). Read-only: docs, `rust/sound`, `tools/Anno1800.exe` / `Anno117.exe` via `anno_research.exe` (`about/short/code/class/callers/bytes`). No repo file edited. **No Anno 117 code at/above `0x1478ed000` was read**; protected targets are named and left **UNKNOWN**. No shipped `.bnk` was re-extracted in this time-box, so the use counts (1800 Seek 31, 0x1204 3, 0x1303 1; 117 0x1E03 119) are quoted from docs (`sound.md:44`, `game-data-scan.md:488/490`) and **not re-counted here**.

## 1. Summary (what stands)

- **How an action type is encoded in both Wwise banks**: HIRC type 3 Action record = `u32 id`, `u16 kind`, `u32 target`, `u8 0`, properties blob, ranges blob, then type-specific tail. Every factory in both exes masks **`kind & 0xff00`** to choose the class (`0x0400` Play, `0x1200` SetState, `0x1300` SetGameParameter, `0x1900` SetSwitch, `0x1E00` Seek); **refute fix: the class execute methods compare the exact 16-bit kind** (1800 `0x1599922f5/308`; 117 `0x1450cb37d/40a`). The low byte is a variant/flags byte and must be kept when the action is stored/compared (`0x0403`, `0x1204`, `0x1303`, `0x1E03` are distinct encoded values of the same high type). This matches `bank_172.rs:108-113` / `bank_135.rs:92-97` (read `kind: u16`, `target: u32`, skip 1 byte, props) and the viewer's `tree.rs:322` test `kind & 0xff00 != PLAYS` (`PLAYS=0x0400`, `tree.rs:25`).
- **Anno 1800 Seek (encoded `0x1E03`, 31 uses) and Anno 117 `0x1E03` (119 uses) are the same Wwise action class** (same constructor size `0x58`, same tail layout, same parser code shape):
  - belongs to factory family `kind & 0xff00 == 0x1E00`;
  - tail after common fields: `u8 flagA` -> action`+0x54` (bool = byte != 0); 12 bytes: **`f32 value` at `+0x48`, `f32 rangeMin` at `+0x4c`, `f32 rangeMax` at `+0x50`** (loaded by `mov eax,[r9]`/`movss`, treated as float by the evaluator `0x15998fc30`/`0x1450a1370` pattern); `u8 flagB` -> action`+0x55` (bool = byte != 0); then a varint-counted list of `{u32, u8}` entries (each 5 bytes on disk, stored as 8-byte `{u32, u8 bool}` records) in a vector at action`+0x38` (ptr), `+0x40` (count), `+0x44` (capacity).
  - **Anno 1800 execution IS readable**: vtable slot 7 (`+0x38`) thunk `0x144a921d0` -> `0x1599922d0` (510 B). It branches on the full 16-bit kind at `w[action+0x34]`: `<0x1E02` returns 1 (no-op error path); **`0x1E02`/`0x1E03`** calls target lookup `0x144a5f760(action)` -> `0x144a07130(q[0x1462b82f8], i[action+0x30], (b[action+0x36]>>6)&1)`; builds a 0x48-byte record `{type=4; f/int value; flags}` and calls **target vtable slot 18 (`+0x90`) with `(target, &record, target)`**, then releases the target; `0x1E04`/`0x1E05` takes the listener path: evaluates value and calls `0x144a287f0(&record)` (iterates listener array `[0x1462b8628]`/`[0x1462b8630]`, calls `vt+0x20` and releases). Value comes from `0x15998fc30(action+0x48)` (3 floats + RNG `[0x1462b82a0]`, see §3); bool `+0x54` selects float vs truncated int in the record (`cvttss2si` when 0); `+0x55` sets the record's bit 1 (`((b[+0x55]*2) ^ t1) & 2`).
  - **Anno 117 execution is protected and was NOT read**: vtable slot 8 (`+0x40`) = `0x1450a3250` = `jmp 0x15651d370` (>= `0x1478ed000`). Only the record parser (`0x1450a3450`) is below the boundary. Effect/formula for 117 = **UNKNOWN (protected)**.
- **`0x1204` (SetState family `0x1200`)**:
  - **Anno 117** (from Job 195 re-confirmed structurally here by parser): tail is `u32 group` at `+0x38`, `u32 state` at `+0x3c` (`0x1450a0eb0`: two `mov r8d,[rax]` reads of 4 B). Shipped example (Job 195): action id `1023051143`, bytes `87 85 FA 3C 04 12 CE 14 FF 16 00 00 00 7A FE 49 69 CE 14 FF 16` -> kind `0x1204`, target `385815758`, group `1766456954`, state `385815758`. 117 execution (`0x1450a0e80` = `jmp 0x156510140`) is **protected, NOT read (UNKNOWN)**.
  - **Anno 1800** (3 uses): factory `0x144a5f5a0` maps `0x1200` -> constructor `0x144a91650` (114 B), vtable `0x144f80ec0`, size `0x40`, parse slot 8 (`+0x40`) = `0x144a91700`, execute slot 7 (`+0x38`) = `0x144a916d0`. **Neither parse nor execute was read line by line in this time-box** -> fields/effect for 1800 `0x1204` are **UNKNOWN here** (do not carry 117's layout into 1800 without reading `0x144a91700`; both were listed only).
- **`0x1303` (SetGameParameter family `0x1300`)**:
  - **Anno 1800** (1 use): factory maps `0x1300`/`0x1400` -> constructor `0x159991180` (125 B), vtable `0x144f80f60`, size `0x60`, fields zeroed `+0x48 qword`, `+0x50 dword`, `+0x54 dword=2`, `+0x58 byte`; parse slot 8 = `0x144a931d0`, execute slot 7 = `0x144a9c9f0` (not read here -> **UNKNOWN for 1800**).
  - **Anno 117 sibling class `0x1300`** (not listed as used in 117, but read as comparison; below boundary): constructor `0x1450a1090`, vtable `0x1453b7c58`. Parse vt9 `0x14509d850`: one flags byte (low 5 bits XOR into `action+0x36`), calls `0x1450a1490` which reads `u8 bool` -> `+0x58`, then `f32 value` (`+0x48`), `f32 rangeMin` (`+0x4c`), `f32 rangeMax` (`+0x50`), `u8 mode` -> `+0x54` (stored as u32), then same list parser `0x1450ca030` (varint N × `{u32,u8}` at `+0x38`). Helpers: `0x1450a1370`/`0x1450a1260` compute **`v = f[+0x48] + f[+0x4c] + U·(f[+0x50] − f[+0x4c])`**, where `U = ((state >> 33) & 0x7fffffff) · 2^-31` from LCG state `state = state·0x5851F42D4C957F2D + 1` at `[0x1472DFE60]` (only drawn when `f[+0x50] != f[+0x4c]`), then call `0x144fdf4e0`; `0x1450a11b0`/`0x1450a1100` send without value; `0x1450a1260`/`0x1450a1370` include the value. Execute slot 8 = `0x1450cb1c0` (1271 B, switches on `w[+0x34]&0xff00`, includes `0x1302` at branch `0x1450cb45d`; end of that branch not read).

## 2. Shipped examples

| Game | Action | Shipped evidence | Numbers |
|---|---|---|---|
| 117 | `0x1204` SetState | `1412296107.bnk` action `1023051143`, bytes `87 85 FA 3C 04 12 CE 14 FF 16 00 00 00 7A FE 49 69 CE 14 FF 16` (Job 195, re-cited; parser `0x1450a0eb0` confirms `u32 group; u32 state` tail) | kind `0x1204`, target `385815758`, group `1766456954`, state `385815758`; 82 `<ActionSetStateEntry>` in `1412296107.xml`, 83 `0x1204` actions in that bank |
| 117 | `0x1E03` Seek | 119 actions in shipped banks (count from `sound.md:44`, `game-data-scan.md:490`; **no bank instance extracted in this job**) | 119 uses; tail shape as §1 (`u8`, 3×f32, `u8`, varint N×`{u32,u8}`) |
| 1800 | Seek `0x1E03` | 31 actions (count from `sound.md:44`, `game-data-scan.md:488`; docs call it “Seek”; **no bank instance extracted in this job**); class proven at factory `0x144a5f5a0` case `0x1E00` -> `0x1599920e0` vtable `0x144f81100`, parser `0x144a923a0`, executor `0x1599922d0` which explicitly tests kind `0x1E02/0x1E03` | 31 uses |
| 1800 | `0x1204` | 3 actions (docs count; not re-counted) | 3 uses |
| 1800 | `0x1303` | 1 action (docs count; not re-counted) | 1 use |
| 117 | `0x1901` SetSwitch (old Job 195) | event `205115182` order: `0x1901 sw_building_size=large`, Play `73095527`, `0x1204 st_construction_mode=construction_inactive`, Play `398980293` | 154 `0x1901` records match 154 XML entries |

(Config/asset lines for Seek/0x1303 cannot be given truthfully without extracting the banks; omitted rather than guessed.)

## 3. Formulas (whole)

- **Action common tail scaling after type-specific parse** (both games): properties/ranges in the parsed blobs whose id is the delay property (`0x0F` in 1800, `0x3A` in 117) are multiplied by the sample-rate constant and divided by 1000:
  - Anno 1800 (`0x144a5fec0`): `delay_ms = trunc(raw_i32 * i[0x145e5cdf8] / 1000)`; same for both range entries (`+0` and `+4`). `i[0x145e5cdf8]` is the engine's sample rate (INFERRED name; 44200/48000 class constant, not printed here).
  - Anno 117 (`0x145058170`): `delay_ms = trunc(raw_i32 * i[0x146baa484] / 1000)`; same both range entries. This is the same delay property `0x3A` that `bank_172.rs` maps to `Prop::Delay`.
- **Seek value evaluation (Anno 1800 `0x15998fc30(action+0x48)`, called at `0x159992360` and `0x159992414`)**:
  - Proven: reads three floats at `action+0x48, +0x4c, +0x50` and RNG state `[0x1462b82a0]` (same generator family as `0x159817350` in `0x144a5f780` and the 117 helper below). Exact instruction order inside `0x15998fc30` was not line-read (`short` shows 1007 instructions, numbers `2^-31`) -> exact formula **INFERRED** to be the sibling's.
  - Proven sibling (`117 0x1450a1370`, same field offsets): `range = f[+0x50] − f[+0x4c]`; if `range ≠ 0`: `state = state·0x5851F42D4C957F2D + 1`; `U = float(state >> 33) · 4.656612875245797e-10` (i.e. `/2^31`); `offset = U·range`; else `offset = 0`; `value = f[+0x48] + f[+0x4c] + offset`.
  - Record built by 1800 Seek for kind `0x1E03` (`0x1599923b8`..`0x159992474`): `s_48 = 4` (u32 type tag), `s_38 = i[arg2+0x38]`, `s_40 = q[arg2+0x40]` (context fields), `s_30 = 4`, `s_10 = (flag54 ? float value : int(value))`, `s_c`/`s_18=0` (no exception list in this branch); then `target->vt18(target, &record, target)`. For `0x1E04/0x1E05`: `s_18 = &action+0x38` (the `{u32,u8}` list is passed), `s_30 = b[action+0x36]&0x1f`, listener call `0x144a287f0(&record)`; `s_c = ((b[+0x55]<<1) ^ t1) & 2 ^ t1` with `t1 = ((b[+0x54]^s_c)&1)^s_c`.
- **SetGameParameter value (117 `0x1450a1370`/`0x1450a1260`)**: as above; mode byte `+0x54` is stored and forwarded as u32 in the send record; bool `+0x58` forwarded; `flags5 = b[+0x36]&0x1f` XORed from the leading flags byte at parse (`0x14509d850`).
- **Action for our player (what to do)**:
  - Parse each action's whole record in `bank_135.rs` / `bank_172.rs` by `kind & 0xff00` (never drop the tail), keep `What::Action { kind, target, props, tail }`; `tree.rs::action` must stop rejecting non-`0x0400` and carry actions in event order.
  - `0x1E03` Seek: read `value` (`+0x48` f32), `rangeMin` (`+0x4c`), `rangeMax` (`+0x50`), flags (`+0x54` float-vs-int, `+0x55`), and list `{u32,u8}` (`+0x38`); on an event, for each playing target (or the named playing instance target), set its playback position to the computed value (ms; float vs int per flag), skipping target ids in the list if the list's bool says exclude. **UNKNOWN (117)**: exact meaning of the list bool and flag bits, and whether 117's protected dispatcher interprets value as ms/seconds/percent — only the record is proven; 1800 proves value reaches target slot 18 (action apply record type 4) as float-or-int.
  - `0x1204` SetState (117 proven): set state group `group` to state `state` on the event's object before following Play actions; store `(group,state)` tail (currently unread in `bank_172.rs:109-112`). 1800 `0x1204` needs reading `0x144a91700`/`0x144a916d0` before building.
  - `0x1303` SetGameParameter: read `value`/`min`/`max`/`mode`/`bool` + list; compute `value` by the formula above and apply as game parameter to the event's object; 1800 parse/execute still to read (`0x144a931d0`, `0x144a9c9f0`).

## 4. Address / byte table (what code does · viewer today (read-only rust) · finds again)

| Game | Address / bytes | What the code does | Viewer today (read-only) | Finds again |
|---|---|---|---|---|
| 117 | `0x1450577a0` (`if (arg1 & 0xff00) ...`; 449 B) | Wwise Action factory: switches on `kind & 0xff00`. `0x1E00` -> `0x1450a31f0`; `0x1200` -> `0x1450a0e20`; `0x1300/0x1400` -> `0x1450a1090`; `0x0400` -> `0x14509fe40`; `0x1900` -> `0x1450a0f60`; `0x1B00` -> `0x1450a30d0` (refute fix) | not used; `bank_172.rs:108-113` stores only kind/target/props; `tree.rs:322` drops everything but `0x0400` | `cmp ax, 1E00h` / 0xFF00 mask chain in factory; constructor refs |
| 117 | `0x145058170` (764 B) | Common Action parser: kind word check `w[+4]`, target u32 `+6` via vt5, 1 byte `+0xa`, props blob (`+0x20`), range blob (`+0x28`), calls type parser vt9, scales property `0x3A` delay by `i[0x146baa484]/1000` | reads only kind/target/props for 117 (`bank_172.rs:108-112`) | `vt + 0x48` call from `0x145005510`; delay loop compares property byte `0x3A` (58) |
| 117 | `0x1450a31f0` (93 B; bytes `48 8B 5C 24 08 57 48 83 EC 20 8B F9 BA 58 00 00 00 ... lea rax,[0x1453b7de8]`) | Constructs Action `0x1E00` object (size `0x58`), vtable `0x1453b7de8`; zeroes `+0x48 qword`, `+0x50 dword`, `+0x54 word` | not read | vtable `0x1453b7de8` named by `0x1450a31b0`/`0x1450a31f0`; size `0x58` |
| 117 | `0x1450a3450` (92 B; `48 8B 02 4C 8B D1 44 0F B6 08 48 FF C0 ...`) | Type parser vt9 for `0x1E00`: `u8`->bool `+0x54`; 12 B: raw dword `+0x48`, f32 `+0x4c`, f32 `+0x50`; `u8`->bool `+0x55`; `jmp 0x1450ca030` for `{u32,u8}` list | nothing read | bytes start `48 8B 02 4C 8B D1`; stores `[rcx+54h]`, `[rcx+4Ch]`, `[rcx+50h]`, `[r10+55h]`; tail `E9 ..` to `0x1450ca030` | **[Job 257, confirmed 2026-12-31: `+0x48` raw dword, `+0x4c` f32, `+0x50` f32; `+0x55`; jmp `0x1450ca030`; see Job 257.]**
| 117 | `0x1450ca030` (277 B) | Shared list parser: variable-length count (7-bit varint), then N × `{u32, u8}` (5 bytes read, stored 8-byte pair `{u32, u8 bool}`) in vector at object`+0x38` (`+0x40` count, `+0x44` capacity) | not used | `48 8B 02 ... 83 E7 7F` varint; stores `qword [r8]` of `{u32, byte!=0}` |
| 117 | `0x1450a0e20` (88 B) / `0x1450a0eb0` (40 B) / `0x1450a0e80` (`E9 BB F2 46 11` -> `0x156510140`) | Action `0x1200` ctor (size `0x40`, vtable `0x1453b7ba8`), parser reads `u32 group` `+0x38` and `u32 state` `+0x3c`; execute slot8 jumps to **protected `0x156510140` >= `0x1478ed000` (NOT read, UNKNOWN)** | not used | vtable `0x1453b7ba8`; tail thunk bytes `E9 BB F2 46 11` |
| 117 | `0x1450a1090` (99 B) / `0x14509d850` (90 B) / `0x1450a1490` (75 B) / `0x1450a1370` (282 B) / `0x1450cb1c0` (1271 B) | Action `0x1300` ctor (size `0x60`, vtable `0x1453b7c58`); vt9: flags byte XOR low5 into `+0x36`, reads bool `+0x58`, f32 `+0x48`/`+0x4c`/`+0x50`, u8 mode `+0x54`, then `0x1450ca030`; helpers compute `f48+f4c+U(f50-f4c)` and send via `0x144fdf4e0`; execute `0x1450cb1c0` exact-kind switch (`0x1302`/`0x1303` at `0x1450cb37d`/`0x1450cb40a` → `0x1450cb45d`; branch end unread; refute fix: exact 16-bit kind, no &0xff00) | not used | vtable `0x1453b7c58`; RNG constant `0x5851F42D4C957F2D` at `0x1450a13d8`; constant `4.656612875245797e-10` at `0x1453aedf8` |
| 117 | `0x1450a3250` (`E9 1B A1 47 11` -> `0x15651d370`) | Execute slot8 of Action `0x1E00`: **jmp protected `0x15651d370` >= `0x1478ed000`; NOT read** | not used | thunk bytes `E9 1B A1 47 11`; vtable `0x1453b7de8` slot 8 |
| 1800 | `0x144a5f5a0` (433 B) | Action factory on `kind & 0xff00`: `0x1E00`->`0x1599920e0`; `0x1200`->`0x144a91650`; `0x1300`/`0x1400`->`0x159991180`; `0x1900`->`0x144a91770`; `0x0400`->`0x144a90630` | not used | compare chain `(arg1 & 0xff00) == ...`; called from `0x144a0f6e9` |
| 1800 | `0x144a5fec0` (726 B) | Common Action parser: `w[+4]` kind check, target u32 `+6` via vt4, byte `+0xa`, props blob `+0x20`, ranges blob `+0x28`, calls vt8 type parser, scales delay property `0x0F` (15) by `i[0x145e5cdf8]/1000` | `bank_135.rs:92-99` reads kind/target/skip1/props then skips rest | property byte compare `== 0x0F` in both loops; call at `0x144a0f732/0x144a0f753` |
| 1800 | `0x1599920e0` (119 B; `48 89 5C 24 08 ... BA 58 00 00 00 ... lea rax,[0x144f81100]`) | Action `0x1E00` ctor (size `0x58`), vtable `0x144f81100`; zeroes `+0x48 qword`, `+0x50 dword`, `+0x54 word` | not read | vtable `0x144f81100`; size `0x58`; followed by `call 0x144a92b00` |
| 1800 | `0x144a923a0` (92 B; `48 8B 02 4C 8B D1 44 0F B6 08 ...`) | Type parser vt8 for `0x1E00`: identical layout to 117 `0x1450a3450`; `jmp 0x144a92d30` (list parser) | nothing read | bytes `48 8B 02 4C 8B D1`; stores `[rcx+54h]`, `[rcx+48h]`, `[rcx+4Ch]`, `[rcx+50h]`, `[r10+55h]`; tail `E9 34 09 00 00` |
| 1800 | `0x144a921d0` (`E9 FB 00 F0 14`) -> `0x1599922d0` (510 B) | Execute slot7 of Action `0x1E00` (Seek). Reads `w[arg1+0x34]`; `<0x1E02` no-op; `0x1E02/0x1E03` resolves target `0x144a5f760` (`0x144a07130(q[0x1462b82f8], i[arg1+0x30], (b[arg1+0x36]>>6)&1)`) and calls target `vt+0x90` with record type `4` containing `0x15998fc30(arg1+0x48)` (float if `b[+0x54]!=0`, else `cvttss2si` int), flag `+0x55` bit1, then releases; `0x1E04/0x1E05` builds same record with exception list `&arg1+0x38` and notifies listeners via `0x144a287f0` (`[0x1462b8628]`/`[0x1462b8630]`) | nothing mapped; `tree.rs:322` drops `0x1E03` with note `action type 0x1e03 not played` | thunk bytes `E9 FB 00 F0 14`; `cmp ax,1E02h` / `1E03h` / `1E05h` at `0x1599922ed..0x159992316`; calls `0x144a287f0` at `0x15999239d`; `vt18` at `0x159992467` |
| 1800 | `0x15998fc30` (1007 B) / `0x144a911e0` (98 B) | `0x15998fc30(ptr to f32 value/min/max)`: evaluates the range with RNG `[0x1462b82a0]`; `0x144a911e0` thin wrapper returning xmm0. Exact order not line-read in time-box: **INFERRED** same as 117 `0x1450a1370` (`f48 + f4c + U*(f50-f4c)`, `U = (state>>33)*2^-31`, state = state*0x5851F42D4C957F2D+1) | not used | read offsets `arg1+{0f 4f 8f}`; RNG `[0x1462b82a0]`; constant `4.656612875245797e-10`; callers `0x159992360`, `0x159992414` |
| 1800 | `0x144a91650` (114 B) / vtable `0x144f80ec0` / `0x144a91700` / `0x144a916d0` | Action `0x1200` ctor (size `0x40`); parse slot8 `0x144a91700`, execute slot7 `0x144a916d0` — **not read** | not used | vtable `0x144f80ec0` (10 slots); factory caller `0x144a5f6c7` |
| 1800 | `0x159991180` (125 B) / vtable `0x144f80f60` / `0x144a931d0` / `0x144a9c9f0` | Action `0x1300`/`0x1400` ctor (size `0x60`, `+0x54=2`); parse slot8 `0x144a931d0`, execute slot7 `0x144a9c9f0` — **not read** | not used | vtable `0x144f80f60` (19 slots); factory caller `0x144a5f6c2` |
| both | viewer `rust/sound/src/bank_135.rs:92-99`, `bank_172.rs:108-113`, `tree.rs:25,322-324` | `bank_135` Action: kind u16, target u32, skip 1, props, `skips_rest()`; `bank_172` Action: same + props (no tail); `tree.rs` only plays `kind & 0xff00 == 0x0400`, others logged `action type {kind:#06x} not played` | exactly this; no field of `0x1E03`/`0x1204`/`0x1303` is parsed or applied; `rules_117.rs`/`rules_1800.rs` do not touch actions | `tree.rs` constants `PLAYS=0x0400`; `What::Action { kind, target }` in `bank.rs:226` |

## 5. Old notes: confirmed / WRONG / UNKNOWN

- `sound.md:43-44`, `56-57`, `game-data-scan.md:488/490`: **confirmed by code** that only `kind & 0xff00 == 0x0400` is followed (`tree.rs:322`), that the others are dropped/noted, and that the 1800 bank reader skips action tails (`bank_135.rs:98 from.skips_rest()`). The counts 31/3/1 and 119/7/10 switches were **not re-counted** in this job.
- `ANIM Job 195` (`animation-and-feedback.md:2594-2611`): `0x1204` = `ActionSetState` for 117 **confirmed structurally** here (`0x1450a0eb0` reads `u32 group`, `u32 state`; bank example bytes parse to target/group/state as listed). Its execution stays **UNKNOWN (protected `0x156510140`)**. No older note claimed 1800 `0x1204`; that remains **UNKNOWN** (parser `0x144a91700` not yet read).
- **WRONG (if read as general)**: the job text and docs imply `Seek` is only named, not numbered, for 1800. In fact the 1800 factory has the same `0x1E00` family, same `0x58` layout, same parser shape and an explicit `0x1E02/0x1E03` branch in its executor — so 1800 Seek is `0x1E03` (**PROVEN class/executor; the 31 instances are not re-extracted/counted here**).
- **UNKNOWN / not read in this time-box**:
  - 117 `0x1E03` execution body `0x15651d370` (protected, >= `0x1478ed000`; stop).
  - 117 `0x1204` execution `0x156510140` (protected); 117 `0x1303` execute tail branch `0x1450cb45d` (below boundary, not read).
  - 1800 `0x1204` parse `0x144a91700` and execute `0x144a916d0`; 1800 `0x1303` parse `0x144a931d0` and execute `0x144a9c9f0`.
  - Exact line-level formula inside `0x15998fc30` (1800) and exact semantics of the `{u32,u8}` list and flags `+0x54/+0x55` (1800/117) — only layout and the 117 sibling helper formula are proven.
  - Shipped bank instances of Seek / `0x1303` (no bank extraction performed; no asset/config lines invented).

## 6. Counts of this answer

- Addresses in table: 21 rows covering 1800 and 117 separately.
- PROVEN: action encoding `kind & 0xff00`, common record layout in both games, `0x1E00` factory/class/parser layout in both games, 1800 `0x1E03` executor branch/target/record flow, 117 `0x1204` tail `group/state` and `0x1204` bank example, 117 `0x1300` class layout and value formula, viewer gaps.
- INFERRED: 1800 Seek evaluation formula inside `0x15998fc30` (same as 117 `0x1450a1370`), sample-rate names for `i[0x145e5cdf8]`/`i[0x146baa484]`, meaning of the list as exclusion list.
- UNKNOWN: 2 protected 117 bodies, 4 unread 1800 methods (0x1204/0x1303), exact flag/list semantics, shipped Seek/0x1303 examples.


### Job 237b — all shipped banks pass (subagent 237b)

Static only. Scratch: `C:\Users\vadim\AppData\Local\Temp\opencode\ds\data\job237b\` (extracted `.bnk`/`.xml` remain there for the parent). No repo, docs, tool, game data or Binary Ninja edit. Anno 117 exe was only asked `about`/`short` below `0x1478ed000`; no protected body read or cited.

## 1. What the shipped banks say (PROVEN, read today)

All 59 live `.bnk` of Anno 1800 and all 19 live `.bnk` of Anno 117 were extracted with `anno_research 1800|117 files <maindata> .bnk --out ...`; every HIRC object kind 3 (`Action`) was walked and its bytes printed. HIRC Action body starts after `u32 id`, `u8 object type = 3`, `u32 body size`. The common head, as already read by `bank_135.rs:99-104` / `bank_172.rs:108-113`, is:

```
u32 id; u16 action_kind; u32 target; u8 byte+10 (=0 in all records below);
Props (bank_135: u8 prop_count, prop ids, u32 values, then u8 range_count, ids, ranges;
       bank_172: same shape)
```

`bank_135.rs:103` skips the rest (`from.skips_rest()`); `bank_172.rs:111-113` leaves the rest unread. The rest is the kind-specific trailing record below. All numbers little-endian; floats are `f32` at unaligned offsets (HIRC packed stream).

### 1.1 Action kinds found (all live banks, counts are records, language copies included)

| Game | kind | records all banks | where | old note (`sound.md`) |
|---|---|---:|---|---|
| 1800 | `0x0403` Play | 81,061 | all sound banks | PLAYS = 0x0400 in `tree.rs:25`; played |
| 1800 | `0x1E03` = Seek (see §2) | **74** | 11 banks: 2949497804 46, 1420252963 8, 1667115064 4, 626315635 4, 2651458742 2, 2678341623 2, 3095918452 2, 3315413841 2, 461860370 2, 2779986608 1, 3462419540 1 | old "31 Seek" — not reproduced on all live banks; old count was a smaller followed set |
| 1800 | `0x1204` SetState | **107** | 2558193660 84, 900779387 19, 2949497804 4 | old "3" — not reproduced |
| 1800 | `0x1303` SetGameParameter | **2** | 1667115064 1, 900779387 1 | old "1" — not reproduced |
| 1800 | `0x1901` SetSwitch (also present; old note omitted it for 1800) | 2 | 900779387 2 | — |
| 117 | `0x0403` Play | 62,097 | all sound banks | played |
| 117 | `0x1E03` = Seek | **1,328** raw = **332 unique action records × 4 language copies** (`de_de`, `en_us`, `fr_fr`, `zh_cn` of bank 3951764496, 332 each; same bank objects copied per language) | old "119" — not reproduced; `en_us` alone already has 332 |
| 117 | `0x1204` SetState | **264** | 1412296107 has 83 (confirmed Job 195); `en_us/3951764496` has 14; remainder across other banks | old note: 117 0x1204 already answered by Job 195; confirmed |
| 117 | `0x1303` SetGameParameter | **58** | 1412296107 42; `en_us/3951764496` 4; remainder other banks | not in old note |
| 117 | `0x1901` SetSwitch | 154 | 1412296107 | Job 195 confirmed |

Other action kinds exist too (e.g. 1800 `0x0102/0x0103/0x0A02/0x0A03/0x0B03/0x0C02/0x0D02/0x2103`, 117 `0x0102/0x0103/0x0203/0x0303/0x0A03/0x0B03/0x0E03/0x1A03/0x2103`); they are outside this job.

### 1.2 Exact record layouts and examples

#### `0x1204` — Wwise ActionSetState (both games)

After `Props`:
```
u32 group; u32 state    (8 bytes; target == state in every checked record)
```
This confirms and extends Job 195 (117) to Anno 1800.

- 117 example (Job 195 re-read today): action `1023051143`, size 21, target `385815758`, trailers bytes
  `7a fe 49 69 | ce 14 ff 16` = group `1766456954` (`0x6949fe7a`), state `385815758` (`0x16ff14ce` = target).
- 117 3951764496 `en_us` example: action `458452539`, target `4141435976` (`0xf6d94c48`), trailer
  `16 2d 47 c8 | 48 4c d9 f6` = group `3360107798`, state `4141435976` (XML
  `evt_bld_rom_won_colosseum_lp_start`: `st_colosseum_event_size_c_large`; matches
  `ActionSetStateEntry GroupId="3360107798" Id="4141435976"`).
- 1800 example: action `833702293` (bank 2558193660, target `2339192387`, and its target is even an Event object id 4 in that bank), trailer `3c e5 10 58 | 43 3e 6d 8b` = group `0x5810e53c`, state `0x8b6d3e43` = target.
- 1800 example with props: action `200285138`, props `0x0F=10000` (DelayTime 10,000 ms), target `2273299434`, trailer group `0x85441f13`, state `0x877fcbea` = target.
- 117 example with props: action `524371098`, props `0x3A=600000` (DelayTime 600,000 ms), target `4075990554`, trailer group `0x41267466`, state `0xf2f2ae1a` = target; action `378664336`, prop `0x3A=10000` + range `0x3A 0..10000`, group `0xb409bbb9`.
- In 1800, 102/107 records have no props; 3 have `0x0F=10000/500/2000`, 1 has another; in 117 some have `0x3A` (DelayTime) and one range.
- Counts of distinct group/state pairs: 1800 trailers have 60 distinct 8-byte tails among 107; 117 67 distinct among 264.

#### `0x1303` — Wwise ActionSetGameParameter (both games)

After `Props`, always **16 bytes**:
```
+0  u16 4                 (in every record; constant; likely fade/curve selector, UNKNOWN name)
+2  u8  scope/flag        1 in 57/58 117 records (2 in 1/58); 2/2 = 1 in 1800 records (refute fix)
+3  f32 value             (unaligned float; bytes +3..+6)
+7  9 bytes 00            (all records; field split UNKNOWN — possibly two more f32/u8 or padding)
```
The `target` is **not a HIRC object id**: it is a Wwise GameParameter id found in the Init bank STMG `values` table (parsed with the layout of `bank.rs::Settings::read`):
- 117 `target = 502511203` in all 58 records? (all 42 in 1412296107 and 4 in 3951764496 en_us checked target 502511203); `1355168291.bnk` (init, v0xAC) STMG has value `502511203` default **100.0**.
- 1800 bank 1667115064 action `813811521`, target `3227762254`, trailer
  `04 00 01 00 | 00 20 42 | 00 00 00 00 00 00 00 00 00` → value `f32 @+3 = 40.0`; init bank 1355168291 STMG values has `3227762254` default 0.0.
- 1800 bank 900779387 action `48973846`, target `4253913680`, trailer
  `04 00 01 00 | 00 a0 42 | ...` → value `80.0`; init STMG has `4253913680` default 0.0 (ramp kind 1, up/down 50).
- 117 bank 1412296107 examples target `502511203`: action `797451238` props `0x3B=50`, trailer value **100.0**; action `384084079` props `0x3A=50, 0x3B=1000`, trailer value **0.0**; action `376495006` props `0x3B=50`, value 100.0. In bank 3951764496: values 0.0, 2.0, 1.0, 5.0 (e.g. action `322930619` value 0.0, `49618069` value 2.0, `484458510` value 1.0, `532507656` value 5.0). 117 distinct trailer floats: 0.0 (25+...), 100.0 (20), 2.0 (4), 1.0 (4), 3.0 (4), 5.0 (1). 1800 distinct: 40.0, 80.0.
- Value set formula: the action's value is the `f32` at trailer `+3`. Whether `+2 = 2` means game-object scope and `+0` is the fade curve, and what the nine zero bytes are, are **UNKNOWN** (Wwise action object reader/dispatcher not reached below boundary).

#### `0x1E03` — Wwise Seek (both games; old note named it Seek for 1800, same layout in 117)

After `Props`, always **15 bytes**:
```
+0   u8   1                 (ALL 74 records in 1800 and ALL 1,328 raw records in 117)
+1   f32  A                 (unaligned)
+5   f32  B                 (unaligned)
+9   f32  C                 (unaligned)
+13  u16  0                 (all records both games)
```
`target` is a HIRC **node id inside the played container tree** (Sound kind 2, Blend kind 9, Switch kind 6), not an event and not a GameParameter:
- 117 `en_us/3951764496`: of 332 actions, 265 target Sound (kind 2), 45 Blend (kind 9), 1 Switch (kind 6), 21 target an object not in this bank. Example event `1337780` `evt_bld_rom_won_colosseum_phase00_lp_start`: Play action `588227230` targets Blend `406315858` (kind 9), and Seek action `1036255894` targets Sound `858829722` (kind 2) with trailer
  `01 00 00 00 00 00 00 00 00 00 00 80 3f 00 00` → A=0, B=0, C=1.0. Same event has Seek `1057665880` etc.
- 117 distinct float triples (raw 1,328): `(0,0,1.0)` 788, `(0,0,0.8)` 496, `(0.8,0,0)` 16, `(0,0,0.9)` 16, `(0,0,0)` 12. Note `1.0/0.8/0.9` look like fractional positions; `0.8,0,0` shows field order/meaning cannot be assumed.
- 1800 bank 2949497804 example: event `34743413`, Play action `509628235` targets Random/Switch `988356443` (kind 5), Seek action `968388846` targets Sound `102565270` (kind 2), trailer
  `01 00 00 00 00 00 00 00 00 00 00 00 3f 00 00` → A=0, B=0, C=0.5. Event `184341445`: Play `498583518` → Blend `941317500`, Seek `1033374498` → Sound `184218988`, trailer A=0,B=0,C=0.8. Event `625929472`: Play `774326148` targets Sound `205731872` itself, Seek `210935869` targets the same Sound `205731872`, trailer A=0,B=0,C=0.8.
- 1800 distinct triples (74): `(0,0,0.8)` 44, `(0,0,0.9)` 15, `(0,0,0.5)` 6, `(0.2,0,0)` 2, `(0,0,1.0)` 2, `(0.6,-0.8,0.2)` 1, `(0.2,-0.15,0.15)` 1, `(0,0,0)` 1, `(0.95,0,0)` 1, `(0,0,0.7)` 1 (refute fix: last two triples corrected). Negative values make "position fraction only" impossible for one of A/B/C; which float is the seek position (and whether A/B/C are a position/range/randomisation or time in seconds) is **UNKNOWN** until the action-class reader/formula is read.
- 1800 bank 1667115064 event `2401490564`: Play `755963337` target Blend `310704196`; seek actions `910345309`→Blend `107127465` and `638232939`→Blend `405299994`, both C=0.8. Another event `4145413538`: `1032248903`→`454586793`, `339723445`→`1043813075`, C=0.8.
- 1800 timing/condition props: none of the 74 Seek actions had props (`Props` counts 0); all `byte+10=0`, last u16 0. 117: none of 332 had props. So no InitialDelay/Probability/Delay in shipped Seek records.

#### `0x1901` — Wwise ActionSetSwitch (confirms Job 195)
After `Props`: `u32 group; u32 state` (target == state). 117: 154 records in 1412296107, 14 distinct pairs (e.g. action `704519930`, target `1846755610`, trailer `1e 2c 3b 0e | 1a 41 13 6e` = group `238758942` `sw_building_size`, state `1846755610` `small`). 1800: 2 records in 900779387 (action `680029492` target `819901457`, group `0xdfc46f1c`, state `0x30deb411`; action `574653969` target `675894177`). Same trailing layout confirmed in both.

## 2. What old notes say (marks)

- `sound.md:42` (Job 195, 117 0x1901 ActionSetSwitch; 0x1204 ActionSetState): **confirmed** for 117 (bank/XML counts and bank_172/tree drop lines still true). Added today: 1800 also has 0x1901 (2 actions in 900779387) and 0x1204 (107 live-bank records, not 3).
- `sound.md:43-44` ("1800 has 31 Seek, 3 of 0x1204, 1 of 0x1303; 117 has 119 of 0x1E03"): **WRONG as all-shipped-bank counts**. Today on all live `.bnk`: 1800 Seek `0x1E03` 74, `0x1204` 107, `0x1303` 2; 117 `0x1E03` 1,328 raw / 332 unique per language copy of 3951764496. The old numbers must have counted only a subset of events/banks; do not reuse them. The type `0x1E03` being the "Seek" kind is consistent (old note called 1800's Seek a jump in a sound; record targets sound/blend nodes), but the exe action-class name was not read below boundary — treat `Seek` as the Wwise action name/old-tool name, PROVEN only as "action 0x1E03 targeting a node".
- `sound.md:56` and `:57` (Seek 31/0x1204 3/0x1303 1; 119 0x1E03 not played): counts **WRONG** as above; behaviour gaps **confirmed**: `tree.rs:315-318` only accepts `kind & 0xff00 == 0x0400`, so all these actions are dropped with note `action type {kind:#06x} not played`.
- `animation-and-feedback.md:2594-2631` (Job 195): **confirmed** for 117 0x1901/0x1204 record layout and bank/XML count; **added**: identical 8-byte trailing `{u32 group; u32 state}` in Anno 1800 0x1204/0x1901; 0x1303 and 0x1E03 layouts/counts are new.

## 3. What our player must do (fields to carry; no code edited here)

Current viewer (source lines):
- `rust/sound/src/bank_135.rs:99-104` (1800) and `bank_172.rs:108-113` (117): read only `kind, target, Props`, skip/ignore trailing bytes.
- `rust/sound/src/bank.rs:224-230`: `What::Action { kind, target }` has no room for action params.
- `rust/sound/src/tree.rs:25` `PLAYS = 0x0400`; `tree.rs:315-318` `action()` drops every action whose `kind & 0xff00 != PLAYS`; `tree.rs:247-265` `playback()` walks event actions in stored order but only collects Play items.
- No switch/state map is passed through `Tree`; `turned(By::Object(group))` (`tree.rs:276-295`) reads only STMG `follows`, `stated()` (`tree.rs:299-314`) reads only bank state chunks; `What::Switch` falls back to `usual` (`tree.rs:379-391`).

Needed fields per action record:
1. **`0x1204`**: keep `group u32`, `state u32` (= target), plus existing `Props` (Delay `0x0F`/`0x3A`). Effect: set State group→state (global Wwise state) before/with the event's Play actions, as Job 195 notes; execution order/lifetime still UNKNOWN in protected Wwise for 117 (and not decoded in 1800 yet).
2. **`0x1901`**: keep `group u32`, `state u32` (= target). Effect: set Switch group→state on event's object/media (job 195).
3. **`0x1303`**: keep `GameParameter id` (= target), `value f32` (trailer +3), `scope/flag u8` (+2), constant +0; delay prop. Effect: set game parameter to value (value itself PROVEN; scope/curve/timing formula of Wwise action UNKNOWN).
4. **`0x1E03`**: keep `target node id`, `flag=1`, three `f32` A/B/C (+1,+5,+9), `u16` (+13). Effect: seek/jump in the voice of that node when the event runs. Which float is the seek position and the formula (fraction vs seconds, clamp, whether it applies at play start or to an already-playing voice) is **UNKNOWN**; viewer should at least parse and log it without guessing, or wait for exe decode of Wwise action 0x1E03.

## 4. Exe reader/dispatcher addresses (what is proven today, below boundary)

- **Anno 1800, Play action only (PROVEN today, `short`/`callers`/`bytes`):**
  - `0x144a5f780` (186 B): reads the DelayTime property (id 15 = `0x0F`) out of a Props blob `q[arg1+0x20]` (values) and `q[arg1+0x28]` (ranges) and returns the delay (dword/float at the props record, range max via `0x159817350`). Caller `0x144a16f10` at `0x144a16f4a`. It is used by Play-action start paths, not a kind dispatcher.
  - `0x144a16f10` (421 B): start/schedule path for a Play action object (`arg2`): calls `0x144a5f780(q[arg2+8])`, schedules into the audio clock at `arg2+0x10/+0x14` using `w[0x145e5ce04]` (frames per block), checks `w[q[arg2+8]+0x34] == 0x0403 (1027)` / `== 0x0503 (1283)` as kind-specific continue behaviour, then calls voice vtable slots. Callers: `0x144a13390` at `0x144a13488`, `0x144a170c0` at `0x144a171e6`, `0x144a18fd0` at `0x144a1923a`, `0x144a27ff0` at `0x144a28102`, `0x144a85360` at `0x144a85500`, `0x144a85600` at `0x144a857e6`, `0x144a85890` at `0x144a85b46`.
  - `0x144a13390` / `0x144a170c0`: create/start Play-action commands; they allocate via `0x1449ba270`, fill an action object (`+8` Props pointer, `+0x30` fade time, `+0x34` kind from source action `arg2+0x34` / `arg2+0x10`, +0x24 pointer, +0x1c refcount), and call `0x144a16f10`. This shows kind is stored at action object `+0x34`, but the bank-file action parser and the 0x1E03/0x1204/0x1303 handler switch were **NOT FOUND** in the time box.
  - Bank parser for 1800 action kind-specific trailing bytes: **NOT FOUND** today below boundary (only viewer parser read).
  - Anno 1800 Wwise engine is in the main exe (no boundary); `Seek`/`SetState`/`SetGameParameter` handlers: **NOT FOUND** in this pass; no addresses to cite.
- **Anno 117, below `0x1478ed000`:**
  - `0x145088740` (599 B) is switch-container first-play (not an Action dispatcher): reads the switch-container node, switches, starts selected children via `0x145087da0`; `about` shows only caller `0x145087c50` at `0x145087ca2`. This is the same function already cited in `tree.rs:7`.
  - Wwise action dispatcher/readers for `0x1E03`, `0x1204`, `0x1303` below `0x1478ed000`: **NOT FOUND** (Job 195 already reported the event dispatcher not found below boundary; `0x15221ffec0` PlaySoundEffect, `0x15221c0f0` SetSwitch, `0x15221af80` SetState and related wrappers are **above `0x1478ed000` protected/UNKNOWN and were not read**). Stop there for 117.
  - `about 0x1e03` in 117 found only `exe: stored at 0x1402b1d4c in 0x1402b1b00` (not inspected; likely unrelated immediate/constant, cannot be cited as an action reader).

## 5. UNKNOWN / INFERRED summary

- **PROVEN:** all bank layouts, counts, examples, targets (GameParameter STMG ids for 0x1303; sound/blend/switch node ids for 0x1E03; group/state for 0x1204/0x1901), 1800 Play-action kind storage at action object +0x34 and delay reader `0x144a5f780`; viewer drop lines.
- **INFERRED:** 0x1E03 is Wwise "Seek" (old tool name for 1800 + target shape + float fields); 0x1303 is Wwise SetGameParameter (target equals STMG GameParameter id, value f32); +0 of 0x1303 = fade curve linear (value 4 common in engine fade records); scope/flag meanings; 0x1E03 floats as position/randomisation.
- **UNKNOWN:** which of A/B/C in 0x1E03 is the seek position and its formula/clamp/units, when it applies (start vs running voice), which nodes/layers it affects; 0x1303's +7..+15 fields, +2 scope/flag, exact timing/curve; 0x1204/0x1901 execution order and lifetime (protected Wwise in 117, not found in 1800 today); 1800 action-file reader and handler switch addresses; 117 action readers/dispatcher below boundary NOT FOUND, above boundary not read.
- **Counts caveat:** old `sound.md` counts (31/3/1 and 119) are not all-live-bank counts; today's all-live counts are 74/107/2 (1800) and 1,328 raw = 332 unique per language copy (117), with 117 0x1303 = 58 and 0x1204 = 264.

## 6. Checks run

`anno_research 1800|117 about` on `0x1204`, `0x1303`, `0x1E03`, `0x1901`, `seek`, `0x145088740`, `0x144a6aa10`, `0x144a5f780`, `0x144a16f10`; `1800 short/callers` on `0x144a5f780`, `0x144a16f10`, `0x144a13390`, `0x144a170c0`; `files` extracted all live `.bnk` (59 1800, 19 117) + relevant `.xml`; scratch scripts in this folder parsed all HIRC actions, event action vectors, STMG values, XML ActionSet* entries. No live game run, no audio listen, no repo/docs edit.


### Parent own supplemental checks (2026-12-30, installed Anno1800.exe below boundary, `short` only)
- `0x144a91700` (40 B, Action `0x1200` parse): `t1=i[q[arg2]]` (advance 4 B) stored `i[arg1+0x38]` (group); `t2=i[q[arg2]]` (advance 4 B) stored `i[arg1+0x3c]` (state); return 1. `0x144a916d0` (41 B, execute): `0x144a08860(q[0x1462b82d8], i[arg1+0x38], i[arg1+0x3c], 0, 0)`; return 1. So 1800 `0x1204` tail is exactly `u32 group; u32 state` as in 117/1800 banks.
- `0x144a931d0` (90 B, vtable 0x144f80f60 slot 8 parse): reads one flags byte, masks `b[arg1+0x36]&0xe0 | (t1&0x1f)`, calls `arg1.vt9(...)` type parser (vtable slot 9 thunk `0x144a91b80` -> `0x1599919f0`; its body not decoded in this quick check), then `0x144a92d30(arg1,arg2)` list parser if vt9 returns 1. Execute `0x144a9c9f0` (898 B, vtable slot 7): for `w[arg1+0x34]` 4866/4867 (0x1302/0x1303) branch `0x144a9cc53..cc7f` calls `arg1.vt13(arg1, 0, q[arg2+0x40])` (vtable slot 13 +0x68 = `0x144a91ad0`); branch >3074 enters `0x144a9cb35`; exact game-parameter semantics inside vt13 not read to end (UNKNOWN, but parse/tail layout matches bank record `u16 4; u8 scope; f32 value; 9 zero bytes` via vt9 type parser not fully read; mark UNKNOWN).
- Bank count warning (verified by 237b): all live banks have 1800 Seek `0x1E03` 74, `0x1204` 107, `0x1303` 2; 117 `0x1E03` 1,328 raw (332 unique x 4 language copies), `0x1204` 264, `0x1303` 58; old doc counts 31/3/1 and 119 must not be reused.

## Job 244 — Anno 1800: 5.1/7.1 panning equations and echo send slots 6..10 + Init bank plug-in parameters (subagent 244; merged 2026-12-31)


**Read again by checks, 2026-12-31, in today's Anno1800.exe:**
- **confirmed 2026-12-31:** the inputs of `0x144a2e890` (x and y times 0.005 plus 0.5, kept in 0 to 1; spread times 0.01, not kept in
  a range) and the equations of `0x144a37310` for one channel in: stereo, 3.0, 5.1 and 7.1, term by term. In the viewer: how loud a
  sound is in each speaker (stereo is `sqrt(1 − p)` left and `sqrt(p)` right).
- **confirmed 2026-12-31:** `0x144a01e00`: four numbers go into a list of their own at +0xA0, made only when one of them is not 0, and a
  fifth to +0xB4.
- Not read again: the helpers for 6.1 and quad (`0x144a3c620`, `0x144a3c4b0`), mode 0, the slots 6 to 10, the Init bank and its
  effects.

Date: 2026-12-31. Scope: Anno 1800 only (installed Anno1800.exe, shipped Init bank `1355168291.bnk`/`.xml`/`.txt`/`.json`,
`plugininfo.xml` extracted into scratch `job244/bank/`). Anno 117 was not read at all in this job.

## (a) Anno 1800: how a sound is spread over stereo, 3.0, quad, 5.1, 6.1, 7.1 speakers

All formulas are PROVEN today in the installed Anno 1800 exe by `short` and `code` on the cited functions
(2026-12-31), and were read from shipped data first (slot table, bank files). The panning is a matrix
`outCh × inCh` (rows padded to 4 floats, row per input channel; for a mono input only row 0 is used: `matrix[outCh]`).

### Inputs and normalisation (`0x144a2e890`, 457 B; `short` re-read 2026-12-31)

`0x144a2e890(node_state, inCfg, conn, ...)` reads the live 3-D positioning state stored on the parameter node's
source-state (`state = node + 0x18` as passed by `0x144a813f0`):
- `x_raw = f[state+0x100]` (pan X, units: -100..+100; written by live prop `0x12`, add)
- `y_raw = f[state+0x104]` (pan Y, units: -100..+100; live prop `0x13`, add)
- `s_raw = f[state+0x108]` (spread, units: hundredths -> 0..100 for 0..1; live prop `0x18`, set)
- `mode = b[state+0x10C] & 7` (speaker-panning type; live prop `0x40` low 3 bits); `b[+0x10C] & 8` = 3-D flag (prop `0x45`).
- Early-out: if x,y,spread,mode,3D flag equal the cached copies at `+0x110..+0x11C` and `(i[conn+0x170]>>1)&1 == 0`,
  the old matrix is copied `q[conn+0x30] ← q[conn+0x38]` (`0x1443d82b0` at `0x144a2e943`) and the function returns.

Otherwise:
1. `p = clamp(x_raw * 0.00499999989 + 0.5, 0, 1)`  (constants `0.00499999989` at `0x14550d494`, `0.5` `0x14550d700`, `1` `0x14550d868`; code `0x144a2e9b5..0x144a2e9c2`).
2. `q = clamp(y_raw * 0.00499999989 + 0.5, 0, 1)`  (code `0x144a2e9c2..0x144a2e9de`; range 0 = full rear, 1 = full front).
3. `s = s_raw * 0.00999999978` (constant `0x14550d4bc`; code `0x144a2e9de`). **No clamp here and none inside `0x144a37310`**; s is 0..1 only when the raw value is 0..100.
4. Calls `0x144a36fe0(p, q, s, mode, inCfg, outCfg, matrix = q[conn+0x30], speakerCfg = 0x144a3dc90(...))` at `0x144a2ea2c`.

`0x144a36fe0` (810 B, `short` 2026-12-31): clears `padded(outCh) * inCh` floats (`memset 0x1443d8b60` at `0x144a37044`,
`t1 = (u8(outCfg)+3)&~3`, `t2 = t1 * u8(inCfg)`), then:
- same type nibble `(cfg>>8)&0xF`: if type 1 (standard) -> `0x144a37310` (at `0x144a37084`); other types -> `0x144a3a430` (at `0x144a37095`);
- type 2 (ambisonic) input -> `0x144a359f0`; type 1→2 harmonic upmix; type 0↔1 identity on min channels; else zeros.
- **Mode 0**: mono input and standard output type 1 -> `0x144a37310` jumps to `0x144a37fc2`; pan is ignored.

### The mono-input panning law (`0x144a37310`, 3572 B; `short`/`code` 2026-12-31)

Branch conditions (bytes): `test r9d,r9d; je 0x144a37fc2` at `0x144a373d3/0x144a373d6` (mode 0 -> direct);
**refute fix:** `0x144a373dc cmp r13d,1; 0x144a373e0 0f 84 dc 0b 00 00 je 0x144a37fc2` tests normalised OUTPUT config == 1 (mono output -> direct path `0x144a37fc2`); `0x144a373e6 cmp r12b,1; 0x144a373ea 0f 85 a1 03 00 00 jne 0x144a37791` tests normalised INPUT config != 1 (non-mono -> multi-channel path); output mask `t1 = (outCfg & 0x63F000)` (LFE bit 0x8000 excluded).

**Common to modes > 0 (all modes 1..7 take this same path; there is no separate mode-2 code in 1800):**
With `p = farg1` (pan X 0..1), `q = farg2` (pan Y 0..1), `s = farg3` (spread 0..1):
```
if p > 0.5:  v1 = 1 - p                      ; "own side share"
             v2 = (p - 1)*s + p              ; "own side pans to centre with spread"
else:        v1 = p
             v2 = (1 - s)*p
t2 = (s + s) * v1                            ; side pair share = 2*s*own-share
```
(These are the shared front/side block; for 7.1/5.1/3.0 the same v1,v2,t2 derivation is inlined with the same constants.)

#### 1. Stereo output (standard mask 0x3 = FL,FR; default branch `0x144a3775c..0x144a37787`)
```
L = sqrt(1 - p)     ; matrix[0]  (FL)
R = sqrt(p)         ; matrix[4]  (FR)
```
Equal power; p=-100 -> L=1,R=0; p=0 -> L=R=0.70710678; p=+100 -> L=0,R=1. `q` and `s` do not enter.
Bytes at `0x144a3775c` load 1.0, `0x144a3776b` sqrtss (refute fix; `...76a` is tail of subss), stores `0x144a3777c [arg7+4]`, `0x144a37781 [arg7]` (refute fix; not `...780`); then `call 0x144a3a700` (LFE).

#### 2. 7.1 output (standard mask 0x637 = bits 0,1,2,4,5,9,10 -> FL,FR,FC,BL,BR,SL,SR; `0x144a3744d..0x144a3758e`)
```
t3 = max((q*4 - 1) * 0.333333343, 0)         ; front share           (0..1 as q goes 0.25->1)
FL = sqrt((1 - v2 - t2) * t3)                ; matrix[0]  = f[arg7]
FR = sqrt(t3 * v2)                           ; matrix[4]  = f[arg7+4]
FC = sqrt(t2 * t3)                           ; matrix[8]  = f[arg7+8]
t4 = max((3 - q*4) * 0.333333343, 0)         ; rear share            (1..0 as q goes 0->0.75)
BL = sqrt(t4 * (1 - p))                      ; matrix[12] = f[arg7+0xc]
BR = sqrt(t4 * p)                            ; matrix[16] = f[arg7+0x10]
t5 = 1 - (t4 + t3)                           ; side share
SL = sqrt(t5 * (1 - p))                      ; matrix[20] = f[arg7+0x14]
SR = sqrt(t5 * p)                            ; matrix[24] = f[arg7+0x18]
```
Then `call 0x144a3a700` (LFE). Exact bytes: `0x144a3751c sqrtss xmm0,xmm9; 0x144a37521 movss [r13],xmm0` etc through `0x144a37588`.
Properties: sqrt energy sums = 1 (front + rear + side = t3 + t4 + t5 = 1); p balances each pair L/R; q moves energy rear→front.

#### 3. 5.1 output (standard mask 0x607 = bits 0,1,2,9,10 -> FL,FR,FC,SL,SR; `0x144a375ca..0x144a3768e`)
Bytes: `0x144a375cc and eax,63F000h; 0x144a375d1 cmp eax,607000h; jne ...; 0x144a375dc comiss xmm6,[0x14550d700] (0.5)`.
Uses the same v1,v2 as above (inlined at `0x144a375f9..0x144a3761d`); no rear pair (`t4=0`, no BL/BR):
```
v1 = (p > 0.5) ? (1 - p) : p
v2 = (p > 0.5) ? ((p - 1)*s + p) : ((1 - s)*p)
t6 = (s + s) * v1
FL = sqrt((1 - v2 - t6) * q)                 ; matrix[0]  = f[arg7]
FR = sqrt(v2 * q)                            ; matrix[4]  = f[arg7+4]
FC = sqrt(t6 * q)                            ; matrix[8]  = f[arg7+8]
SL = sqrt((1 - p) * (1 - q))                 ; matrix[12] = f[arg7+0xc]
SR = sqrt((1 - q) * p)                       ; matrix[16] = f[arg7+0x10]
```
Then `call 0x144a3a700` (LFE). Sanity: q=1 (front) -> FL+FR+FC energy = 1, SL=SR=0; q=0 (rear) -> SL+SR = 1, front 0;
q between uses complementary crossfade between front three and surround two (energies sum to 1).

#### 4. 6.1 output (standard mask 0x633 = bits 0,1,4,5,9,10 -> FL,FR,BL,BR,SL,SR; `0x144a375a4/0x144a375b6 -> 0x144a3c620(p, q, matrix, 1587)`)
`0x144a3c620` (246 B; `short` 2026-12-31; arg4=1587 decimal = 0x633, bit 2 (4) of arg4 is set so slot 2 is zeroed):
```
t1 = max((q*4 - 1) * 0.333333343, 0)
matrix[0]  = sqrt((1 - p) * t1)              ; FL
matrix[4]  = sqrt(t1 * p)                    ; FR
if (arg4 & 4) != 0: matrix[8] = 0 (v1=1)     ; (always true for 0x633)
t2 = max((3 - q*4) * 0.333333343, 0)
matrix[(v1+2)*4] = sqrt(t2 * (1 - p))        ; with v1=1 -> [12] BL = sqrt(t2*(1-p))
matrix[(v1+3)*4] = sqrt(t2 * p)              ; [16] BR
t3 = 1 - (t2 + t1)
matrix[(v1+4)*4] = sqrt(t3 * (1 - p))        ; [20] SL
matrix[(v1+5)*4] = sqrt(t3 * p)              ; [24] SR
```
Then `0x144a3a700` (`0x144a375c0`; note short shows the second argument omitted in display, same function).

#### 5. Quad output (standard mask 0x603 = bits 0,1,9,10 -> FL,FR,SL,SR; `0x144a376a4/0x144a376b6 -> 0x144a3c4b0(p, q, matrix, 1539)`)
`0x144a3c4b0` (135 B; `short` 2026-12-31; arg4=0x603, bit 2 set):
```
matrix[0] = sqrt((1 - p) * q)                ; FL
matrix[4] = sqrt(p * q)                      ; FR
if (arg4 & 4) != 0: matrix[8] = 0 (v1=1)
matrix[(v1+2)*4] = sqrt((1 - q) * (1 - p))   ; [12] SL
matrix[(v1+3)*4] = sqrt((1 - q) * p)         ; [16] SR
```

#### 6. 3.0 output (standard mask 0x7 -> t1 = 0x7000; `0x144a376ca..0x144a37752`)
```
v5 = (p > 0.5) ? ((p - 1)*s + p) : ((1 - s)*p)
v6 = (p > 0.5) ? (1 - p)          : p
FR = sqrt(v5)                                ; matrix[4] = f[arg7+4]
t7 = (s + s) * v6
FL = sqrt(1 - v5 - t7)                       ; matrix[0] = f[arg7]
FC = sqrt(t7)                                ; matrix[8] = f[arg7+8]
```
Then `call 0x144a3a700` (LFE) at `0x144a37752`.

#### 7. Mode 0 (direct assignment, `p` ignored; `0x144a373d6 -> 0x144a37fc2`)
- mono -> stereo (`0x144a3803d`, mask not 0x7000): `L = R = 0.70710677f` (0x3f3504f3, bytes `0x144a38040 C7 06 F3 04 35 3F`, `0x144a38048 C7 46 04 F3 04 35 3F` — old note bytes, re-read via `short` path today).
- mono -> 3.0 (`0x144a38021..0x144a38031`): `L = R = sqrt((1 - s)*0.5)`, `C = sqrt(s)`.
- mono -> mono: 1.0 (`0x144a3805c`).
- non-mono input: downmix `0x144a33f50` (1726 B; NOT expanded line-by-line today, UNKNOWN). **[Job 265, 2026-12-31: `0x144a33f50` is the mode-0/mono-output downmix called only at `0x144a38079` in branch `0x144a37fc2`; NOT the 2ch→5.1/7.1 upmix (that is `0x144a37791`→`0x144a3c4b0`/`0x144a3c620`→`0x144a3ae00` identity tables `0x144f7c720`/`0x144f7ca40`); its equations still UNKNOWN.]**

#### 8. LFE handling (`0x144a3a700`, 101 B; `short` 2026-12-31)
Called after every mono-output formula. If input config has LFE bit `0x8000`:
zero the last input row of the matrix (`memset(arg3 + padded(outCh)*(u8(inCfg)-1)*4, 0, u8(outCfg)*4)`);
if output config also has LFE bit `0x8000`, set the diagonal `matrix[padded(outCh)*(inCh-1) + (outCh-1)] = 1.0f`.
So a 5.1/7.1 output with LFE (mask 0x607|0x8000 etc) gets the input LFE channel copied at unity, untouched by panning.

#### 9. Multi-channel input path (`0x144a37791`, inside `0x144a37310`)
When the input is not mono but standard type 1: computes normalised input/output speaker masks, unions them (adds 0x600 if
the 0x63 mask parity demands), builds a mapping matrix and switches on the mask (`v7 > 1543 ... ==1543 || ...`): ease
`0x603`=1539 via `0x144a3c4b0`, presumably 0x607/0x637 via same helpers (`0x144a37bfe`, `0x144a37ca1` branches). Its
per-speaker equations were **not expanded line by line** (UNKNOWN, old note same). Downmix `0x144a33f50` and ambisonic
upmix `0x144a359f0` not expanded (UNKNOWN). **[Job 265, 2026-12-31: decoded — 2ch input (mask 3) → `0x144a37791` for mode>0 and >1 outputs: union `U=3|outMask`, M1 ones L→FL+rear/surround of L, R→FR+rear/surround of R, weights `0x144a3c4b0` (5.1/quad: `sqrt((1-x)y)`, `sqrt(xy)`, 0, `sqrt((1-y)(1-x))`, `sqrt((1-y)x)`) and `0x144a3c620` (6.1/7.1: `t1=max((4y-1)/3,0)`, `t2=max((3-4y)/3,0)`, `t3=1-t1-t2`; `L→FL/BL/SL=sqrt((1-x)t1/t2/t3)`, `R→FR/BR/SR=sqrt(x·t1/t2/t3)`, FC=0), then `0x144a3ae00` identity tables `0x144f7c720` (5.1) / `0x144f7ca40` (7.1). WRONG lead: `0x144a33f50` is called only at `0x144a38079` in mode-0/mono-output branch `0x144a37fc2`, not 2ch→6/8; `0x144a359f0` ambisonic separate path still UNKNOWN.]**

Enum names (DirectAssignment/BalanceFade/Steering etc.) are INFERRED from public Wwise; branches/arithmetic are PROVEN.

## (b) Anno 1800 echo sends: slots 6..10, props 0x13..0x17, and Init bank 1355168291 plug-ins

### Slots 6..10 (PROVEN today, corrects old note)
- Property→slot table at `0x144f79ac0` (73 int32 entries, `0x1449ff490` at `0x1449ff548` reads `i[b[v6]*4+0x144f79ac0]`):
  prop `0x00` Volume→0, `0x02` Pitch→1, `0x03` LPF→2, `0x04` HPF→3, `0x05` BusVolume→4, `0x06` MakeupGain→5,
  **`0x13`→6, `0x14`→7, `0x15`→8, `0x16`→9, `0x17`→10**, `0x18` OutputBusVolume→11, `0x19`→12, `0x1A`→13, ...
  sentinel 27 = dropped.
- `0x1449ff490(node, resolved_state, ...)` (678 B, `short` 2026-12-31): adds own property values (`f[resolved + slot*4] += own f32`,
  **refute fix:** `addss 0x1449ff550` / store `0x1449ff555` (`movss [rbp+rcx*4],xmm0`); slot-table read `0x1449ff53d`; curves `addss 0x1449ff5e8` / store `0x1449ff5ee`), then
  states, all into the same slot array. **Slot 6..10 are `resolved_state + 0x18/+0x1c/+0x20/+0x24/+0x28`** — not offsets of
  the node. Caller shown: `0x144a13dc0` ("node play-state resolve/update", 1655 B) calls it at `0x144a14119` with
  `rdx = rsi` (its resolved state object). `0x144a71000` (940 B) called at `0x144a14406` writes slots 0..5 of that same
  state (`+0x00..+0x14`). The resolved state is then passed to node virtual calls (`[rax+0x150]` at `0x144a143c9`/`0x144a14378`).
- **Consumer of slots 6..10 as aux-send gains**: not found within the time-box (UNKNOWN); old note's consumer UNKNOWN stands. **[Job 264, 2026-12-31: consumer found: 0x1449f3ad0 builds 32-B send records from PBI slots 6..10 + aux IDs; 0x144a81860 resolves 0x144a07130 and creates connection 0x144a424f0/0x144a74e00; 0x144a81c20 computes t7=sumGain*voiceGain*listenerFactor and level dB+busLevel; see Job 264.]**
  The fields are computed and stored, but the function that copies them into aux-bus mixes was not located. (Name
  "aux send" for slots 6..10 is INFERRED from Wwise slot order/props; the shipped data has 6 aux buses.)
- Shipped Init bank `1355168291.bnk` v0x87 HIRC (423 objects): 170 State(1), 216 Bus(8), 1 Attenuation(14), **10 FxShareSet(16),
  16 FxCustom(17)**, 6 AuxBus(18), 2 type19, 2 type21. Bus property counts: prop 0x13 on 15 buses, 0x14 on 1, 0x15 on 1
  (e.g. 3d_music, Mid_Impact).

### Aux-send block in the bank node reader `0x144a01e00` (384 B, virtual slot +0x200; `short` re-read 2026-12-31)
Reads 1 flag byte `t1`; sets node flags `i[node+0xB0]` bit 0x200000 = t1&1 (`0x144a01e4c`), `b[node+0xBD]&1 = (t1>>1)&1`
(`0x144a01e71`), `i[node+0xB0]` bits 0x83C00000 = t1&4, bit 0x40000000 = t1&0x10. Then if t1&8: loops 4 dwords,
storing into a **heap array whose pointer is `q[node+0xA0]`** (allocated by `0x1449ba270(q[node+0xA0] + 2)` at
`0x144a01f0b` when null and first value non-zero; array filled at offsets 0,4,8,12 at `0x144a01f2c`). If t1&8 == 0 all
four dwords are 0. After the loop it always reads one more dword into `i[node+0xB4]` (`0x144a01f68`). Returns 1 on success,
52 on allocation failure. **Correction to old note:** it is not a 4-dword inline array at node+0xA0; node+0xA0 is a pointer
to an allocated array, and a 5th dword goes to node+0xB4. Binding of these 5 dwords to the send gains/slots is UNKNOWN. **[Job 264, 2026-12-31: first four dwords = aux-bus IDs in send-slot order, copied to state+0x6c..0x78/PBI+0xcc..0xd8; 5th dword still unbound; allocation 0x1449ba270 rcx=2 when null rdx=16, 16 bytes zeroed.]**

### Init bank 1355168291 (v0x87) aux buses and their plug-ins (PROVEN from bank bytes + txt names)
HIRC type 16/17 layout observed (26/26 objects parse cleanly): `u32 id`, `u16 3`, `u16 pluginCode`, `u32 paramLen`, `param blob`,
tail (RTPC/range/other data). Plugin codes match `plugininfo.xml`: 0x69 Parametric EQ (ID 6881283), 0x6A Delay (6946819),
0x6C Compressor (7077891), 0x6E Peak Limiter (7208963), 0x73 Matrix Reverb (7536643), 0x76 RoomVerb (7733251), 0x81 Meter (8454147).

The 6 AuxBus objects (HIRC type 18) reference these Fx IDs:
| AuxBus | ID | Fx object (HIRC type) | Plugin | plen |
|---|---|---|---|---|
| FX_REV_EXT_PARK | 535442016 | 1759944409 `Cut_3dB_100Hz` (16) | Wwise Parametric EQ | 56 |
| FX_REV_EXT_WALD | 573902860 | 425123487 `Wwise Parametric EQ (Custom)` (17) | Wwise Parametric EQ | 56 |
| FX_MUSIC_REAR_REVERB | 1666979807 | 48620415 `Have_U_Ever_Been_Outside` (16) | Wwise RoomVerb | 186 |
| MUSIC_Gramophone_Worldmap | 2005874238 | 2689776683 `New_Wwise_Parametric_EQ_03` (16) | Wwise Parametric EQ | 56 |
| FX_mucho_reverbo | 2094656510 | 48620415 `Have_U_Ever_Been_Outside` (16) | Wwise RoomVerb | 186 |
| FX_DELAY_EXT_CITY | 3197392747 | 2180422931 `One_Tap_Quarter_Second` (16) | Wwise Delay | 18 |

No other effect is attached to these 6 aux buses in the Init bank. **Correction to old note:** the Init bank txt lists
**26** effect plug-ins (not 27); the HIRC has exactly 26 Fx objects (10 share sets + 16 custom). **No Convolution Reverb effect
exists in the Init bank** (`2348467270`, `2592818001`, `4022399812` have 0 hits in `1355168291.txt/.xml/.json`; old note's
Convolution Reverb names come from other banks/soundbanksinfo.xml). Matrix Reverb `Large_Church1` 2662085913 (code 0x73,
plen 29) and Compressor/Limiter/Meter share sets exist in the bank's effect table but are **not** referenced by any AuxBus. **[Job 264, 2026-12-31: live Init bank reverb buses = 3 (2 AuxBus RoomVerb + regular InternalVoice Matrix Reverb 2662085913); 18 regular buses carry 21 Fx refs; 28 unique buses/29 aux-ID refs.]**
(268538889 `Combat_Distance_Comp` is a Wwise Compressor 0x6C, plen 22, not RoomVerb; old note grouped it under RoomVerb.)

### Raw plug-in parameter blobs read from the bank (PROVEN bytes; semantics inside Ak*Effect DLL, not in exe) **[Job 271, 2026-12-31: WRONG DLL wording: no plugin DLL in Bin/Win64; Wwise statically linked in Anno1800.exe; 1800 Delay/PEQ/RoomVerb code readable in .text (plugin table 0x145e5c848, Delay 0x1449a9550/0x1449a95d0, PEQ 0x1449d70d0/0x1449d7150/0x1449ab170, RoomVerb 0x1449db4b0/0x1449db620/0x1449db920), not external DLL; see Job 271.]**
The bank stores the plug-in parameter records as an opaque blob (no field names in any shipped text file). Hex of each
blob (after `u32 id, u16 3, u16 pluginCode, u32 plen`; exact file offsets in HIRC payload):

- **RoomVerb 48620415 `Have_U_Ever_Been_Outside`** (object at 46508, plen 186): **[Job 271, 2026-12-31: offsets refined: HIRC entry header at 46508 (5 B), body 46513, blob 46525..46710, tail 46711..46785; old Job 244 Fx offsets (48502/47504/48824/48628) are HIRC entry headers; actual live Init bodies/blobs: 1759944409 body 48507/blob 48519; 425123487 body 47509/blob 47521; 2689776683 body 48829/blob 48841; 2180422931 body 48633/blob 48645; 48620415 body 46513/blob 46525; see Job 271.]**
  `00 00 40 40 9a 99 a1 40 00 00 c8 42 00 00 b4 42 00 00 c0 3f 00 00 52 43 00 00 80 3f 00 00 f0 c0 00 70 d5 45 66 66 26 3f 00 00 80 c0 00 e0 03 46 00 00 80 3f 00 00 00 00 00 00 00 00 00 00 00 00 9a 99 c0 c2 00 00 00 00 00 00 00 00 00 00 14 c2 01 1d 00 00 00 00 00 11 43 00 00 96 42 00 00 48 42 00 00 48 42 00 00 c8 42 0c 00 00 00 00 03 00 00 00 00 00 00 00 03 00 00 00 01 00 00 00 03 00 00 00 02 00 00 00 00 00 00 00 9a 99 c0 c2 00 00 00 41 00 00 48 42 00 00 00 40 cd cc cc 3d cd cc 4c 3f 00 00 84 42 00 00 70 41 00 00 a0 40 00 00 20 42 00 00 c8 42 00 00 48 42`
  First 20 aligned f32 (offset 0..76): 3.0, 5.05, 100.0, 90.0, 1.5, 210.0, 1.0, -7.5, 6830.0, 0.65, -4.0, 8440.0, 1.0, 0.0, 0.0, 0.0, -96.3, 0.0, 0.0, -37.0. (Public-Wwise reading INFERRED, not proven in exe: RoomVerb general parameters such as quality/decay/HF ratio/size/levels; the viewer needs the raw values, the engine forwards them to the plug-in.)
- **PEQ 1759944409 `Cut_3dB_100Hz`** (off 48502, plen 56):
  `04 00 00 00 00 00 00 c0 00 00 fa 43 00 00 80 3f 01 06 00 00 00 00 00 00 00 00 00 7a 44 00 00 80 3f 00 05 00 00 00 00 00 00 00 00 80 3b 46 00 00 80 3f 00 00 00 00 00 01`
  (visible: u32 4; -2.0, 500.0, 1.0; ...; 1000.0 ...; 12000.0 ...)
- **PEQ 425123487 `Wwise Parametric EQ (Custom)`** (off 47504, plen 56):
  `01 00 00 00 00 00 00 00 00 00 48 42 00 00 80 3f 01 06 00 00 00 00 00 80 c0 00 00 48 44 00 00 f0 41 01 05 00 00 00 00 00 00 00 00 00 fa 45 00 00 80 3f 01 00 00 00 00 01`
  (visible: u32 1; 0.0, 50.0, 1.0; ...; -4.0, 800.0, 30.0; ...; 8000.0 ...)
- **PEQ 2689776683 `New_Wwise_Parametric_EQ_03`** (off 48824, plen 56):
  `01 00 00 00 00 00 00 00 00 00 2f 44 00 00 80 3f 01 04 00 00 00 00 00 10 41 00 80 bb 44 00 00 80 3f 01 00 00 00 00 00 00 00 00 00 80 89 44 00 00 80 3f 01 00 00 00 00 01`
  (visible: u32 1; 0.0, 700.0, 1.0; ...; 10.0, 1500.0, 1.0; ...; 1100.0 ...)
- **Delay 2180422931 `One_Tap_Quarter_Second`** (off 48628, plen 18):
  `9a 99 99 3e 00 00 a0 41 00 00 c8 42 00 00 00 00 01 01` -> f32 0.3, 20.0, 100.0, 0.0 followed by bytes `01 01`
  (public Wwise Delay meaning INFERRED: 0.3 s delay time, 20 % feedback, 100 % / 0 % dry/wet or output levels).
- **Matrix Reverb 2662085913 `Large_Church1`** (off 48771, plen 29, not on any aux bus):
  `00 00 80 40 00 00 a0 40 0c 00 00 00 00 00 00 00 00 00 18 c2 cd cc cc 3d 01 00 00 00 00`
  -> f32 4.0, 5.0, then u32 12, f32 0.0, 0.0, -38.0, 0.1, byte 01, 0.
- Other Fx bodies parsed to their exact end 26/26 (e.g. Compressor 22 B, Limiter 22 B, Meter 27 B).

#### The fields of these blobs by name (from the web, 2026-12-31: a LEAD, checked against the bytes only)

Who made the bank reader `wwiser` wrote down the order of the fields
([wparser_plg.py](https://raw.githubusercontent.com/bnnm/wwiser/master/wwiser/parser/wparser_plg.py)). **Checked here:** the lengths fit to the byte (RoomVerb 20*4 + 62 + 11*4 = 186, equaliser 3*17 + 5 = 56,
Delay 18), and so read each value of the blobs is a sensible one. **Not checked:** the meaning, the units and the ranges; nothing of it was read in the exe, and no formula of the effects was found. f = float of 4 bytes, u = whole number of 4, b = 1 byte.

- **Delay `0x6A`:** delay time f, feedback f, wet/dry mix f, output level f, feedback on b, low tones too b. `One_Tap_Quarter_Second`: 0.3, 20, 100, 0, on, on.
- **Parametric EQ `0x69`** (banks up to version 168): three bands of kind u, gain f, frequency f, Q f, on b; then output level f, low tones too b. `Cut_3dB_100Hz`: only band 1 is on (kind 4, -2, 500, 1).
- **RoomVerb `0x76`,** three parts:
  1. f each: decay time, damping of high tones, diffusion, stereo width, then gain, frequency and Q of filters 1, 2 and 3, then the levels front, rear, centre, low tones, dry, early reflections, reverb.
     `48620415`: 3, 5.05, 100, 90; 1.5, 210, 1; -7.5, 6830, 0.65; -4, 8440, 1; 0, 0, 0, -96.3; dry 0, early 0, reverb -37.
  2. Early reflections on b, their pattern u, reverb delay f, room size f, delay of the reflections from front to back f, density f, room shape f, number of reverb units u, tone controls on b, place and curve of
     the three filters u each, level in of the centre f and of the low tones f. `48620415`: on, 29; 145, 75, 50, 50, 100; 12; tone controls OFF, so its three filters would not count; 3 0, 3 1, 3 2; 0, -96.3.
  3. f each: density delay least, most and share by chance, room shape least and most, diffusion delay scale, most and share by chance, cut of the filter against a constant, delay into the reverb units and its
     share by chance. `48620415`: 8, 50, 2, 0.1, 0.8, 66, 15, 5, 40, 100, 50. So these numbers need not be looked for in the exe: each bank ships them.
- **Peak Limiter `0x6E`:** threshold f, ratio f, look ahead f, release f, output level f, low tones too b, channels together b (22 bytes, as the blob has). Compressor and Mastering Suite: wwiser has no fields for them.
- **Props of a sound, banks 128 and later** ([wdefs.py](https://raw.githubusercontent.com/bnnm/wwiser/master/wwiser/parser/wdefs.py)): `0x0c` left to right, `0x0d` front to rear, `0x0e` centre, `0x13` to `0x16` sends of its own 0 to 3, `0x17` send of the game. The first three are
  PROVEN in the exe (57.6). Banks 150 and later (Anno 117) number them anew: `0x0c` send of the game, `0x0d` volume of the output bus, `0x0e` and `0x0f` its two filters, `0x10` to `0x17` the filters of the own sends.
- **NOT FOUND on the web:** the formulas and ranges of the effects and the angles of the speakers by the maker: Audiokinetic's help pages refuse programs (403), a person with a browser can read them. An article of theirs
  only says that placed sounds are shared by VBAP (two neighbours of a ring, as 57.6 has it in the exe). The angles of Anno 117 stay NOT FOUND.

**Answer for the viewer:** side.rs should read node pan state and apply the formulas in (a) per output config; for echo,
the 6 aux buses and their effect IDs/parameters above are the whole shipped aux chain in the Init bank. The link from
voice slots 6..10 (props 0x13..0x17) to aux-bus send stays **UNKNOWN** (engine side not found), and plug-in DSP is external **[Job 264, WRONG DLL claim 2026-12-31: no plugin DLL in Bin/Win64; Wwise statically in Anno1800.exe (RegisterPlugin 0x159a49321, AkMixer symbols); no RoomVerb/Delay strings/routines located -> formula NOT FOUND; raw blob only; 117 has readable RoomVerb parts, not 1800.]** **[Job 271, 2026-12-31: WRONG "routines not located": plugin code located statically and readable (vtable/function addresses above); 1800 RoomVerb/Delay/PEQ wrappers, parameters, coefficients/partial DSP read; no external DLL; see Job 271.]**
(AkRoomVerb/AkDelay DLL), so the viewer must read the raw bank blobs per Fx ID. **[Job 271, 2026-12-31: WRONG DLL wording: no AkRoomVerb/AkDelay DLL; code is static in Anno1800.exe; see Job 271.]**

## Evidence table (all re-read today, 2026-12-31)
| Address | Byte/instruction sample | What it does (caller, inputs, decision) | Viewer use | Find again after update |
|---|---|---|---|---|
| `0x144a2e890` | `0x144a2e9de` loads f[+0x108]*0.01; call 0x144a36fe0 at `0x144a2ea2c` | Reads node live pan x/y/spread/mode (cached compare), normalizes p,q = clamp(0.005x+0.5), calls matrix builder per connection | side.rs pan inputs/normalisation | constants `0x14550d494` (0.005), `0x14550d4bc` (0.01), call to `0x144a36fe0` |
| `0x144a36fe0` | `0x144a37044` memset; `0x144a37084` call 0x144a37310; `0x144a370c1` call 0x144a359f0 | Clears matrix, dispatches by in/out channel config types to standard-pan or up/downmix | side.rs (not yet built) | call to `0x144a37310` and type tests `(arg>>8)&0xf` |
| `0x144a37310` | `0x144a373d6 je 0x144a37fc2`; `0x144a3751c sqrtss`; `0x144a375cc and eax,63F000h; cmp 607000h`; `0x144a3758e call 0x144a3a700` | Mono-input speaker spreading: mode 0 direct; mode>0 stereo/7.1/6.1/5.1/quad/3.0 formulas; LFE call | side.rs all channels | output-mask compares `0x637000/0x633000/0x607000/0x603000/0x7000`, call 0x144a3c620/0x144a3c4b0 |
| `0x144a3c620` | call site `0x144a375b6`; `0x144a3c691` t1=... | 6.1 mono-pan formula (mask 0x633, arg4=1587) | side.rs 6.1 | call from 0x144a37310 + 0.333333343 constant |
| `0x144a3c4b0` | call site `0x144a376b6`, `0x144a379bb` | Quad mono-pan formula (mask 0x603, arg4=1539) | side.rs quad | call from 0x144a37310 |
| `0x144a3a700` | called after each branch (`0x144a3758e` etc.) | LFE row: zero/unity diagonal if in/out config bit 0x8000 | side.rs LFE | call sites after each pan branch, test `arg1 & 0x8000` |
| `0x144f79ac0` | 73 int32 table read at `0x1449ff548` | Property→slot map (0x13..0x17→6..10; 27=dropped) | bank/slot mapping | table bytes + constant `0x144f79ac0` |
| `0x1449ff490` | refute fix: `0x1449ff550 addss`/`0x1449ff555` store; curve `0x1449ff5e8 addss`/`0x1449ff5ee` store; table read `0x1449ff53d` | Accumulates own props + curves + states into resolved slot array arg2 (slot k at arg2+4k) | resolved bus/node values | callers `0x144a13dc0`/`0x144a28bb0`, table refs |
| `0x144a13dc0` | call `0x1449ff490` at `0x144a14119`; call `0x144a71000` at `0x144a14406` | Node play-state resolve; fills resolved state (slots) and runs virtual updates | bus slot values | calls at 0x144a14119 / 0x144a14406 |
| `0x144a01e00` | `0x144a01ee2..f48` loop; `0x144a01f68` | Bank node aux-send block reader: flag byte, allocates pointer at node+0xA0 (4 dwords), dword to node+0xB4 | aux send metadata (binding UNKNOWN) | alloc call `0x1449ba270`, stores `[node+0xB4]` |
| Init bank 1355168291 | HIRC 10×type16, 16×type17, 6×type18; AuxBus IDs and Fx IDs table above | Shipped echo chain: 6 aux buses → PEQ/RoomVerb/Delay + raw parameter blobs | echo.rs reads bus Fx IDs + blobs | ShortName "Init" in soundbanksinfo; bank ID 1355168291 | **[Job 271, 2026-12-31: WRONG/not built: echo.rs does not exist in rust/sound; viewer reads no bus Fx IDs/blobs and has no effect processing; see Job 271.]**

## Old-note marks (docs/shared/fixes/sound.md, job 54 section)
- **confirmed 2026-12-31** (re-read in short/code; refute fix: drop 6.1/quad from plain confirmed list — old equations at lines 1825-1830 are WRONG, exact offsets in Job 244 §4/§5): 1800 `0x144a2e890` normalisation and call; `0x144a36fe0` dispatch; stereo `0x144a3775c` L=sqrt(1-p),R=sqrt(p); 7.1 `0x144a3744d..0x144a3758e`; 6.1 `0x144a3c620` (real slots 0,4,12,16,20,24; arg4&4 zeroes slot 2); quad `0x144a3c4b0` (real slots 0,4,12,16); 3.0 `0x144a376f2..0x144a3774c`; `0x144a3a700` LFE; mode 0 `0x144a37fc2`/`0x144a3803d`; 73-entry table `0x144f79ac0` props 0x13..0x17→slots 6..10; slot accumulator `0x1449ff490` with addss; aux block `0x144a01e00` flag bits/flags.
- **confirmed + expanded:** 5.1/5.0 branch (mask 0x607): old "3 front + 2 rear with y" is now the exact equations above.
- **WRONG (2026-12-31):** old note "spread01 (0..1)" for 1800 `0x144a2e890`/`0x144a37310`: code computes `spread = f[+0x108]*0.00999999978` with **no clamp**, and `0x144a37310` uses farg3 unclamped; 0..1 holds only if the raw state value is 0..100.
- **WRONG (2026-12-31):** old note "1800's 73-entry `node+0x88` slot table": the table maps to slots in the resolved state struct `arg2` (`0x1449ff490(arg1=node, arg2=state)`), slot 6..10 at `state+0x18..+0x28`; `node+0x88` in `0x144a2e890` is the node's channel-count byte (`b[q[conn+0x58]+0x88]`), not a slot base.
- **WRONG (2026-12-31):** old note "reads four dwords into an array at node+0xA0": `node+0xA0` is a pointer to a heap array allocated by `0x1449ba270` (4 dwords when flag bit 3 set, else zeros); a 5th dword is always read into `node+0xB4`.
- **WRONG (2026-12-31):** old note "`1355168291.txt` lines 1188-1215 list 27 plug-ins including ... Convolution Reverb ...": Init bank txt lists 26 effects, HIRC has 26 Fx objects (10 type16 + 16 type17); the three Convolution Reverb IDs are absent from Init bank files (0 hits); only 6 aux buses exist, and their referenced effects are the table above (PEQ/RoomVerb/Delay), not Matrix Reverb or Convolution Reverb. `268538889 Combat_Distance_Comp` is Wwise Compressor (0x6c), not RoomVerb.

## Counts
- PROVEN: 22 (normalisation + all listed pan formulas/branches + LFE + slot table/accumulator/caller + aux-bus reader layout + bank aux→Fx mapping and raw parameter blobs).
- INFERRED: 4 (Wwise enum/plugin-parameter display names; "aux send" meaning of slots 6..10; spread raw range 0..100; public-Wwise PEQ/Delay/RoomVerb field names).
- UNKNOWN: 5 (consumer of slots 6..10 as aux-bus sends; binding of the 5 dwords at node+0xA0/+0xB4; multi-channel input path `0x144a37791` and downmix `0x144a33f50` / upmix `0x144a359f0` equations; plug-in DSP semantics beyond bank bytes). **[Job 264, 2026-12-31: binding first four dwords now PROVEN aux-bus IDs; consumer slots 6..10 now PROVEN chain 0x1449f3ad0..0x144a81c20; external DLL claim WRONG; DSP semantics remain NOT FOUND/UNKNOWN; counts updated Job 264.]**

## Job 257 — Anno 117: where the share of a Seek action (`0x1E03`) becomes a sample position (subagent 257; merged 2026-12-31)

**Read again by `checks`, confirmed 2026-12-31:** 0x1450a3450 reads the record as written here; the table 0x1453b7de8 names 0x1450a3250 for carrying it out, and that is only a jump to 0x15651d370 in the protected part. It ends there: what becomes of the value stays UNKNOWN.

Scope: Anno 117 only, installed `Anno117.exe` below `0x1478ed000` + shipped `3951764496.bnk` (en_us parsed; 4 language copies listed; 6,407,524 B each) and `docs/shared/fixes/sound.md` Job 237. Protected targets named as call targets only; bodies NOT read/cited. No repo code edited; no game/viewer run.

### Front summary

- **The 117 reader of the action IS found below the boundary** (corrects job *Known* "Anno 117's own reader of the action is not found"): action factory `0x1450577a0` case `0x1E00` (test `0x145057898 81 FA 00 1E 00 00 cmp edx,1E00h`; `0x1450578a0 74 34 je 0x1450578d6`; handler `0x1450578d6 E9 15 B9 04 00 jmp 0x1450a31f0`) constructs class `0x1450a31f0` (size `0x58`, vtable `0x1453b7de8`); type parser vtable slot 9 (`+0x48`) = **`0x1450a3450`**, then shared list parser `0x1450ca030`.
- **Record read by 117 parser `0x1450a3450`:** `u8 → bool +0x54`; 12 bytes: raw dword `A → +0x48`, `f32 B → +0x4c`, `f32 C → +0x50`; `u8 → bool +0x55`; then `0x1450ca030` reads 7-bit varint count + `N × {u32,u8}` into vector `+0x38/+0x40/+0x44`. All 332 shipped en_us `0x1E03` records have `+0x54=1`, `+0x55=0`, `N=0`.
- **Executor is protected (BLOCKED, per main note 2026-12-31):** slot 8 (`+0x40`) = `0x1450a3250`, bytes `E9 1B A1 47 11` = `jmp 0x15651d370` (>= `0x1478ed000`; body NOT read; stop at this last address read / no protected body). The 117 code converting the evaluated value to a sample position, multiplying by sound length, clamping or handling a sound shorter than the position was **not found below the boundary → UNKNOWN (protected, BLOCKED)**.
- **Value formula proven in 117's own below-boundary sibling helpers** `0x1450a0c60`/`0x1450a0be0` (vtable `0x1453b7b20`, slots 11/12; factory cases `0x0800/0x0900` arg1, `0x0A00/0x0B00` arg0, `0x0C00/0x0D00` arg4, `0x0E00/0x0F00` arg2, `0x3000` arg3) and `0x1450a1260`/`0x1450a1370` (class `0x1300`, vtable `0x1453b7c58`, slots 11/12; same value fields `+0x48/+0x4c/+0x50`, mode `+0x54`; 0x1300 also reads bool `+0x58`; `+0x55` is 0x0800-family): `diff=fl32(C−B)`; if `diff != 0`: `s'=s*0x5851F42D4C957F2D+1 mod 2^64` at `[0x1472dfe60]`, `U=(double)(s'>>33)*c` where `c` is the double at `0x1453aedf8` = `0x3E00000000200000` = `4.656612875245797e-10` = `2^-31·(1+2^-31)` (nearest double to `1/(2^31−1)`), `off=fl32(U*(double)diff)`; else `off=0` no draw; `value=fl32(fl32(off+B)+A)`. At `r=s'>>33=0x7fffffff`, `double(r)*c` rounds to exactly `1.0` (p=2^-31 per draw), so `U∈[0,1]` inclusive; if `C>B`: `value ∈ [A+B, A+C]`; if `C<B`: `value ∈ [A+C, A+B]`; if `B==C`: `A+B` (endpoints after f32 rounding).
- **Why "share of length" (0..1) is INFERRED for 117 `0x1E03`, not proven:** all 332 shipped records have `+0x54=1` and triples in `[0,1]`; layout matches sibling actions and 1800 Seek; but 117 conversion to sample position is in protected code. Whether value is fraction of length or time is **INFERRED (fraction/share)**.
- **Shorter sound than position: UNKNOWN / NOT FOUND below boundary.** Numeric note: under share reading every shipped 117 triple yields `0 <= value <= 1` (`value=1.0` is reachable at `r=0x7fffffff`, p=2^-31, for C=1; fixed 0.8 for `(0.8,0,0)`), so no shipped 117 Seek exceeds full length (`value=1.0` is full length, not shorter); the case can only arise if value is time or other triples; no clamp code found below boundary.

### Shipped-file proof (today 2026-12-31)

- Extracted `3951764496.bnk` four language copies (6,407,524 B each); parsed **en_us** HIRC (84,918 objects): kind 3 Action records: `0x0102` 41, `0x0103` 887, `0x0403` 1,468, `0x0a03` 1, `0x0b03` 1, `0x1204` 14, `0x1303` 4, **`0x1e03` 332**, `0x2103` 12.
- All 332 `0x1E03` (tail at body+size−15): byte +0 (`+0x54`)=1 (332/332); bytes +13 (`+0x55`)=0 and +14 varint list count=0 (332/332); `u16` at +13 = 0. Triples `(A,B,C)`: `(0,0,1.0)` ×197, `(0,0,0.8)` ×124, `(0.8,0,0)` ×4, `(0,0,0.9)` ×4, `(0,0,0)` ×3; sum 332; ×4 language copies = 1,328 raw, matching Job 237b.
- Example en_us: event `1337780`, action `1036255894` target `858829722` Sound, 15-byte tail `01 00 00 00 00 00 00 00 00 00 00 00 80 3f 00 00` (10 zero bytes between `01` and `80 3f`) → `+0x54=1, A=0, B=0, C=1.0, +0x55=0`, list count 0.
- Numeric check under share: `(0,0,1)`→`value=U∈[0,1]` (59.3%; 1.0 reachable at r=0x7fffffff p=2^-31); `(0,0,0.8)`→`[0,0.8]` (37.3%); `(0.8,0,0)`→0.8 fixed no draw (1.2%); `(0,0,0.9)`→`[0,0.9]` (1.2%); `(0,0,0)`→0 no draw (0.9%). All in `[0,1]`, consistent with fraction/random start but not proof of units.

### Exe evidence table (address · bytes | what code does | viewer use / finder)

| Address · bytes | What code does | Viewer use / finder |
|---|---|---|
| `0x1450577a0` (factory; `0x145057898 81 FA 00 1E 00 00 cmp edx,1E00h`; `0x1450578a0 74 34 je 0x1450578d6`; `0x1450578d6 E9 15 B9 04 00 jmp 0x1450a31f0`) | Action factory chooses class by `kind & 0xff00`; `0x1E00` tail-jumps to `0x1450a31f0` | Not used; `bank_172.rs:108-113` stores only kind/target/props, leaves tail unread; `tree.rs:25,318-324` keeps only `kind & 0xff00 == 0x0400` and logs not played; finder `cmp edx,1E00h`, `je`, `jmp 0x1450a31f0` |
| `0x1450a31f0` (93 B; bytes start `48 89 5C 24 08 57 48 83 EC 20 8B F9 BA 58 00 00 00 …`, stores vtable `0x1453b7de8` at `[rbx]`) | Constructor of `0x1E00` action class: size `0x58`, vtable `0x1453b7de8`; zeroes `+0x48` qword, `+0x50` dword, `+0x54` word (`+0x48..+0x55`; `+0x56/+0x57` padding not written); 11 slots 0..10 | Not used; finder vtable `0x1453b7de8` named by `0x1450a31b0`/`0x1450a31f0`, size immediate `0x58` |
| `0x1453b7de8` slots (vtable data) | slot 8 `+0x40`=`0x1450a3250` execute; slot 9 `+0x48`=`0x1450a3450` type parser; slot 10 `+0x50`=`0x1403d4d80` stub; other 8 common action base methods (`0x1450a31b0`, `0x1404c2a80`, `0x1405053e0`, `0x144ff79c0->0x156129f20`, `0x14503b720`, `0x145058150`, `0x145057f10`, `0x145058030`) | Not used; finder table `0x1453b7de8`, bytes `0x1453b7e28`: `50 32 0a 45 01 00 00 00`, `50 34 0a 45 01 00 00 00` |
| `0x1450a3250` (`E9 1B A1 47 11` = `jmp 0x15651d370`, 5 B) | Execute slot of action `0x1E00`: unconditional jump into **protected** region (`0x15651d370` >= boundary); body NOT read. Only 117 `0x1E03` executor entry found; value→sample position/units/clamp/shorter rule live here or callees → UNKNOWN | Not used; `rules_117.rs` no `0x1E03`/Seek/`jumps` code; finder thunk bytes, vtable slot `+0x40` at `0x1453b7e28` |
| `0x1450a3450` (92 B; bytes `48 8B 02 4C 8B D1 44 0F B6 08 48 FF C0 48 89 02 45 84 C9 0F 95 C0 88 41 54 …`) | Type parser slot 9: reads u8 setne → `b[action+0x54]` (`0x1450a3460..66`); reads 12 bytes: raw dword → `+0x48` (`0x1450a347f/82`), f32 → `+0x4c` (`0x1450a3485`), f32 → `+0x50` (`0x1450a348a`); cursor+=12; reads u8 → `b[+0x55]` (`0x1450a3492..a3`); `jmp 0x1450ca030` at `0x1450a34a7` | Not used; `bank_172.rs:110-112` skips tail, never reads `+0x48..+0x55`/list; finder bytes first 10, stores `[rcx+54h]`, `[rcx+48h]`, `[rcx+4Ch]`, `[rcx+50h]`, tail `E9 84 6B 02 00` |
| `0x1450a34a7`→`0x1450ca030` (277 B) | Shared action list parser: 7-bit varint count (`0x1450ca04c..7a`), grows vector at action+0x38 (count +0x40, cap +0x44), per entry reads u32 id (`0x1450ca0ca`) and u8 bool (`0x1450ca0dd`), cursor+=5, stores 8-B `{u32,u8}` at `q[arg1+0x38]+index*8` (`0x1450ca120..27`) | Not used; finder call sites `0x1450a34a7`, `0x14509d895`, `0x1450a3047`, `0x1450a4252`; varint mask `83 E7 7F`; grow check |
| `0x145058170` (764 B; `cmp byte [rdx+r8],3Ah` at `0x145058393`; `cmp byte [rcx+rdx],3Ah` at `0x1450583ea`; `mov eax,dword ptr [0x146baa484]` at `0x1450583b6`, `mov ecx,dword ptr [0x146baa484]` at `0x14505840e`/`439`) | Common action parser before type parser: reads Props/ranges and scales property `0x3A` (58) as `trunc((int64)raw * (int64)i[0x146baa484] / 1000)` via 64-bit signed multiply and magic divide (`imul`, `imul rcx`, `sar rdx,7`, sign correction), stores low dword, in both loops (both fields +0/+4 in range loop); calls type parser vt9 at `0x14505835e`. Shipped `0x1E03` have no props/ranges (bytes 11-12 zero) | `bank_172.rs:111` reads Props (maps 0x3a→Delay); no Seek props exist; finder `cmp` bytes/`0x146baa484` loads |
| `0x1450a0c60` (115 B) / `0x1450a0be0` (118 B) — vtable `0x1453b7b20` slots 11/12 (`0x1453b7b78`/`b80`) | Value evaluators of sibling numbered action class (`0x1450a0980` builds for cases `0x0800/0x0900` arg1, `0x0A00/0x0B00` arg0, `0x0C00/0x0D00` arg4, `0x0E00/0x0F00` arg2, `0x3000` arg3; execute `0x1450cb1c0`; class mode `b[+0x54]=2`, `b[+0x55]=arg2`): `diff=C−B` (`0x1450a0c64..6c`/`be4..ec`); if nonzero LCG `state=state*0x5851F42D4C957F2D+1` at `0x1472dfe60`, `U=(double)(state>>33)*[0x1453aedf8]` (`shr rax,21h`, cvtdq2pd, mulsd, cvtpd2ps), `off=fl32(U*(double)diff)`, `value=fl32(fl32(off+B)+A)`; pass value/mode `b[+0x54]`/`b[+0x55]`/`b[+0x36]&0x1f` to `0x1450a0ce0` | Not used for 117 `0x1E03`; finder `mov rax,[1472DFE60h]`, `mov r8/r9,5851F42D4C957F2Dh`, `mulsd mmword [0x1453aedf8]`, `addss [rcx+4Ch]` then `[rcx+48h]` |
| `0x1450a0ce0` (125 B) | Dispatcher used by those helpers: gets target callback `q[q[arg2]+0x190]` (`0x1450a0d09`) and calls it via thunk `0x145057bd0` (`0x1450a0d10`, protected target named only, body UNKNOWN) with `(arg2, b[action+0x55], arg3, b[action+0x54], value_f32, b[action+0x36]&0x1f, protected lookup result)` at `0x1450a0d40`; the extra lookup target is protected and NOT read/UNKNOWN | Not used; finder call rdi with `[rax+190h]`, movzx edx `[rbx+55h]`, r9d from `[rcx+54h]` |
| `0x1450a1370` (282 B) / `0x1450a1260` (270 B) — vtable `0x1453b7c58` slots 11/12 (`0x1453b7cb0`/`cb8`) | Same formula for `0x1300` class (`0x1450a1090` vtable `0x1453b7c58`, parser `0x1450a1490`: bool `+0x58`, 13 bytes mode u8 `+0x54` (dword store zeroes `+0x55..+0x57`), raw dword A `+0x48`, f32 B `+0x4c`, C `+0x50`): `0x1450a1394..1430` `subss`, LCG `imul 5851F42D4C957F2Dh+1`, `shr 21h`, cvtdq2pd, mulsd `[0x1453aedf8]`, mulsd xmm0, cvtpd2ps, `addss [rdi+4Ch]` at `0x1450a140f`, `xor eax,eax` at `0x1450a1414`, `addss [rdi+48h]` at `0x1450a1430`; calls thunk `0x145057bd0` at `0x1450a138f` (`0x1450a1277` in `0x1260`, protected target `0x15631b110` named only, body not read); extra stack struct `{b[+0x58], 1}` (`0x1450a13b8..13c6`); calls `0x144fdf4e0(q[0x1472dfdd0], target_id, record, value, extra, i[action+0x54], 0)`; `0x144fdf4e0` (266 B) looks up target id in engine hash map +0xf0 (`0x144fdf521..548`), falls back `0x156045e30` (protected, named only), calls `0x145056340(target,record,value_ptr,…)` (`0x1450563a6`) | Not used; finder `0x1450a13d1` load state, `0x1450a13d8` LCG constant, `0x1450a13ff` mulsd, call `0x145057bd0`, call `0x144fdf4e0` at `0x1450a1470`/`0x1450a1358` |
| `0x1472dfe60` (qword state; init `0x144fbb3b0`/`0x144fc0877`), double constant `0x1453aedf8` | Global 64-bit LCG state used by sibling random-range evaluators AND by event-picker draw inside `0x14500ab60` (`0x14500ad3b` loads state, `0x14500ad42` factor `0x5851F42D4C957F2D`, `0x14500ad4c` imul, `0x14500ad52` inc, `0x14500ad55` stores same state, `0x14500ad60` shr 33); `0x1472df1d0` (old note/rules_117.rs comment) is NOT PRESENT in today's exe (0 refs). Double constant at `0x1453aedf8` = bytes `00 00 20 00 00 00 00 3e` = `0x3E00000000200000` = `4.656612875245797e-10` = `2^-31·(1+2^-31)` (nearest double to `1/(2^31−1)`), not exact `2^-31` | `rules_117.rs::numbers()` reads the SAME LCG sequence at `0x14500AD42` (state `[0x1472dfe60]`, shift 33, loads `0x1453aedf8` at `0x14500BD36` via `mulsd xmm1, mmword [rip+0x3a30ba]`); our viewer's `chance.rs` seeds its own state and has no action code reading `[0x1472dfe60]`; finder instructions above |
| viewer lines: `rust/sound/src/bank_172.rs:108-113`, `tree.rs:25,318-324`, `rules_117.rs` | Bank reader reads `u16 kind`,`u32 target`,`skip(1)`,Props, wraps `What::Action{kind,target}`; all bytes after Props discarded; tree accepts only `kind&0xff00==0x0400` and notes others not played | Exactly this; `rules_117.rs` has no `jumps`/`0x1E03`/Seek code (its `numbers()` draw at `0x14500AD42` uses the same `[0x1472dfe60]` LCG); finder `What::Action` in `bank.rs:226`, `const PLAYS:u16=0x0400` in `tree.rs:25` |

### Formulas whole

1. **Seek value evaluation (117 sibling classes, PROVEN as code; applied to fields `+0x48/+0x4c/+0x50/+0x54/+0x55` of `0x1E00`; `0x1300` uses `+0x54` as mode and bool `+0x58` as extra, not `+0x55`):**
   - Terms: `A=f[action+0x48]` (base value, f32 bits read as float); `B=f[action+0x4c]` (range start/offset min); `C=f[action+0x50]` (range end/offset max); both floats from bank record bytes +1/+5/+9 after leading u8. `s=q[0x1472dfe60]` (64-bit LCG state, unitless); `U` unitless double in [0,1].
   - Order in `0x1450a1370` (`0x1450a1394..1430`), identical in `0x1450a0c60`/`0x1450a0be0`: (1) `diff=fl32(C−B)` (`subss`). (2) If `diff==0` (`ucomiss`, je): `off=0`, **no RNG draw**. (3) Else `s'=(s*0x5851F42D4C957F2D+1) mod 2^64` (`imul rax,rdx; inc rax`); store `q[0x1472dfe60]=s'`; `r=s'>>33` (31-bit unsigned 0..2^31−1); `U=(double)r * c` where `c` is the double at `0x1453aedf8` = `0x3E00000000200000` = `4.656612875245797e-10` = `2^-31·(1+2^-31)` (nearest double to `1/(2^31−1)`, NOT exact `2^-31`); at `r=0x7fffffff`, `double(r)*c` rounds to exactly `1.0` (p=2^-31 per draw), hence `U∈[0,1]` inclusive; `off=fl32(U*(double)diff)` (`cvtps2pd`, `mulsd`, `cvtpd2ps`). (4) `value=fl32(fl32(off+B)+A)` (`addss` B then A, left to right).
   - Range: `U∈[0,1]`; if `C>B`, value in `[A+B, A+C]`; if `C<B`, value in `[A+C, A+B]` (at U=0 value `A+B`, at U=1 value `A+C`); if `B==C`, value `A+B` deterministic (endpoints after f32 rounding).
   - Applied to `0x1E00` itself is **INFERRED** (executor protected; same fields/engine/region via shared parser shape, not proven for its protected executor). Shipped en_us 332 `0x1E03`: `(0,0,1)`→U [0,1]; `(0,0,0.8)`→[0,0.8]; `(0,0,0.9)`→[0,0.9]; `(0.8,0,0)`→0.8; `(0,0,0)`→0 (no draw); value=1.0 reachable at r=0x7fffffff for C=1 (p=2^-31).
2. **Conversion value→sample position (117 `0x1E03`):** **NOT FOUND/UNKNOWN** below boundary. Executor `0x1450a3250` jumps to protected `0x15651d370`; no below-boundary function reads `0x1E00` value/list fields except parser writing them, nor multiplies value by sound length/clamps position to duration. Units (share vs ms/s) and shorter-than-position rule INFERRED/UNKNOWN; must not be cited as proven 117 engine behavior.
3. **Shipped numeric consequence (PROVEN bytes):** all 332 records `+0x54=1`, `+0x55=0`, list count 0, five triples only. Under share reading no shipped 117 Seek produces `value>1` (`value=1.0` is possible at r=0x7fffffff, p=2^-31, and is full length, not shorter; no shorter-than-position case); whether engine clamps/wraps outside [0,1] UNKNOWN (not exercised by shipped 117 triples; 1800 negative/smaller triples are not 117 rules).

### Old-note marks placed (2026-12-31)

- `docs/shared/fixes/sound.md:4199-4205` (checks read-again): **confirmed 2026-12-31** for 117 parser `0x1450a3450` (`+0x54`, A/B/C 12 B, `+0x55`, list `0x1450ca030`), 15-B shipped tail shape, protected call (`0x1450a3250` jmp protected not read). **Refined:** formula `value=A+B+U*(C−B)` with LCG at `[0x1472dfe60]`, `U=(state>>33)*c` where `c=0x3E00000000200000=4.656612875245797e-10=2^-31·(1+2^-31)` (old `2^-31` WRONG at endpoint: `U` reaches 1.0 at state>>33=0x7fffffff, p=2^-31), only when C!=B is now **PROVEN in 117's own below-boundary siblings** `0x1450a0be0`/`0x1450a0c60` and `0x1450a1260`/`0x1450a1370`; for `0x1E00` executor itself still INFERRED. "Share of length (0..1), not seconds" still INFERRED; no 117 conversion to samples below boundary.
- `sound.md:4210` (15-B tail u8/f32×3/u16): **confirmed bytes/refined structure 2026-12-31:** parser reads u8→+0x54, raw dword A→+0x48, f32 B→+0x4c, f32 C→+0x50, u8→+0x55, then varint list count `0x1450ca030`; shipped all +0x55=0 count=0; en_us bank 332 `0x1E03`, triples listed.
- `sound.md:4212` (117 ctor/parser/executor): **confirmed 2026-12-31** (bytes/slots re-read); add vtable slots 8/9/10 = `0x1450a3250`/`0x1450a3450`/`0x1403d4d80` from `0x1453b7e28` (slot 8 e28, slot 9 e30, slot 10 e38); formula constant at `0x1453aedf8=0x3E00000000200000=4.656612875245797e-10` (U reaches 1.0; old `2^-31` rounded).
- `sound.md:4272`: **confirmed 2026-12-31** (`+0x48` raw dword, `+0x4c` f32, `+0x50` f32, `+0x55`, jmp `0x1450ca030`).
- `docs/shared/plans/engine-work-plan.md:1394` (job 257 *Known* "Anno 117's own reader of the action is not found"): **WRONG, 2026-12-31:** reader/parser exists below boundary: factory case test `0x145057898 cmp edx,1E00h` / `0x1450578a0 je 0x1450578d6` → `0x1450578d6 jmp 0x1450a31f0` → ctor `0x1450a31f0` (vtable `0x1453b7de8`) → type parser `0x1450a3450` + list parser `0x1450ca030`; only executor is protected. 332 looping sounds confirmed (332 en_us, ×4=1,328 raw).
- `sound.md:44,56` got Job 257 marks; `sound.md:57` already marked **WRONG** by Job 237/237b (1,328 raw = 332×4); all three old counts 119 remain **WRONG** as all-live-bank counts; en_us bank `3951764496` confirmed 332×4=1,328 raw.
- `rust/sound/src/rules_117.rs`: job says waits (`jumps`); **NOT PRESENT** today (no jumps/0x1E03/Seek; grep 0); drop points `bank_172.rs:108-113` and `tree.rs:318-324`.

### Counts

- **PROVEN:** 10 groups (factory case `0x1E00` test/jmp→`0x1450a31f0`; class size 0x58/vtable `0x1453b7de8`; parser `0x1450a3450` layout; list parser `0x1450ca030`; executor slot8 `0x1450a3250`=jmp protected; common parser property 0x3A scaling `0x145058170`; value formula + constant in 117 siblings `0x1450a0c60`/`0x1450a0be0`/`0x1450a1260`/`0x1450a1370` and shared LCG at `0x14500AD42`/`0x14500BD36`; shipped bank 84,918 objects/332 records/flags/triples/example; viewer drop lines; numeric range [0,1] under share reading, upper endpoint p=2^-31).
- **INFERRED:** 3 (same formula applies to protected `0x1E00` executor; value is share/fraction 0..1 and +0x54=1 float/fraction mode; `0x1450a0ce0` target slot +0x190 / `0x144fdf4e0` are value-delivery paths analogous to 1800 target vt18, not proven for Seek).
- **UNKNOWN:** 4 (body protected executor and callees; where/how value becomes sample position/units; shorter-than-position clamp/stop/wrap; meaning of +0x54/+0x55/list semantics and low-byte kind difference 0x1E02 vs 0x1E03).
- **NOT FOUND (below boundary):** 3 (any 117 function converting Seek value to sample position or reading duration for Seek; any 117 clamp/duration check; `jumps` in rules_117.rs).
- **NOT READ:** protected region >=0x1478ed000 (executor/callees); other 3 language copies (listed/size only); 0x1E04/0x1E05 listener branch; adjacent table 0x1453b7e40; 1800 code not used as 117 proof.

## Job 264 — Echo: node sends 6..10 to aux buses, and the reverb on them, both games (subagents 1800/117 ship, exe, docs, refute + parent own; merged 2026-12-31)

**Read again by `checks` in today's exes, 2026-12-31: confirmed 2026-12-31, Anno 1800, all that (a) needs:** the table 0x144f79ac0
(places 0x13 to 0x17 of the bank are slots 6 to 10: read as bytes), the reader of the four buses (0x144a01e00: they are there only with bit 8 of the
first byte; a fifth number follows always), their copies to state +0x6c to +0x78 (0x144a13fe5 to 0x144a1400c), the builder of the sends (0x1449f3ad0:
quieter than -96.3 dB or without a bus = no send; level to a factor as in formula 1, at most 4.0) and the sum (0x144a8202c: sends to the same bus are
added, then times the loudness of the voice, and times the factor of the distance only if bit 8 of +0x10c is set). **So the dry sound keeps its loudness: the echo is added to
it, nothing is taken away.** Anno 117: confirmed 2026-12-31 the table 0x1453b2de0 (0x08 to 0x0C are slots 6 to 10) and the adding in 0x145036830 (0x1450369b6).
NOT read again: the counts of buses and effects in the banks, the blobs, the RoomVerb of Anno 117. The formula of the echo itself is open in both games.

Scope: each game in its own exe and banks. Anno 117 read below `0x1478ed000` only; protected targets named as call targets/UNKNOWN (bodies not read). No game/viewer run. Source reports `job264_{1800,117}_{ship,exe,docs,refute}`; parent own bank parse `job264_own/findings.md`.

### Anno 1800

#### Short answer

- **(a) Where sends go — PROVEN end to end (fills Job 244's UNKNOWN).** Bank property IDs **`0x13, 0x14, 0x15, 0x16, 0x17`** (19..23) map through the 73-int table `0x144f79ac0` to **slots 6..10**; `0x1449ff490(window, state, ctx)` adds the node's own value, RTPC/state curves and states into resolved state `state + slot*4` = **`state+0x18..+0x28`** (dB, f32). Bank node aux block reader **`0x144a01e00`** reads flag byte `t1`; when `t1&8` it reads **four u32 aux-bus IDs** into heap array `q[node+0xA0][0..3]` (allocator `0x1449ba270`, rcx=2 when null, rdx=16, 16 bytes zeroed) and always one more u32 into `node+0xB4`. State resolve **`0x144a13dc0`** (vtable slot 42 of class `0x144f70520`) copies the four IDs to `state+0x6c..+0x78`, fifth to `state+0x7c` (state base of a playing voice = `PBI+0x60`; slots 6..10 = `PBI+0x78..+0x88`, aux IDs `PBI+0xcc..+0xd8`, fifth `PBI+0xdc`). Send builder **`0x1449f3ad0(PBI, list)`** (only caller `0x144a81860` at `0x144a818bf`) builds 32-byte send records `{target q+0, auxBusID u32+8, gain f32+0xc, type u32+0x10 (1=game-defined, 2=user/node send), extra1 +0x14, extra2 +0x18}`: slot 10 (`PBI+0x88`, prop 0x17) is game-defined send (only if `b[PBI+0xee]&1` = `state+0x8e bit0` = bank `t1>>1 &1` → `node+0xBD bit0`) via `0x144a55d40` over 24-byte entries `{target q, auxBusID u32+8, control f32+0x10}` (target `-1` → one record per listener); slots 6..9 (`PBI+0x78..+0x84`, props 0x13..0x16) are user sends with aux IDs `PBI+0xcc+4v` (only if `dB > -96.3000031` and ID !=0). Voice-mixer update **`0x144a81860`** fills its send list at `+0x38` via `0x1449f3ad0`, resolves each `auxBusID` via **`0x144a07130(manager, id, 1)`** and creates/updates a connection via **`0x144a424f0` → `0x144a80fc0` → `0x144a74e00`** (connection vtable `0x144f7fc00`, send type at **`conn+0x16c`**). Per render pass **`0x144a81c20`** walks aux connections (`conn+0x16c != 0`), matches send-list records by aux-bus ID (`0x144a80d50` of `q[conn+0x58]+0x70`) and target listener, sums send gains/extras, computes **`t7 = sumGain · voiceGain · listenerFactor`** (voiceGain = `db2lin(PBI+0x60 slot0 dB) · f[PBI+0xc8]`; listenerFactor 1 unless 3-D), converts to dB + bus node own level `f[q[conn+0x58]+0x14]`, stores `conn+0x160` linear sumGain, `conn+0x164` level dB, `conn+0x170 bit0` mute if `<= -96.3 dB`. Binding of the 5 bank dwords is resolved for the first four (aux-bus IDs in send-slot order; index 0..3 ↔ props 0x13..0x16); 5th dword (`node+0xB4`→`state+0x7c`→`PBI+0xdc`) has no consumer on traced send path (UNKNOWN). *Conflict:* refute 1800 had not traced `0x1449f3ad0`/`0x144a81860`/`0x144a81c20` and called the mixer consumer UNKNOWN; parent re-read `callers 0x1449f3ad0` → only `0x144a81860`@`0x144a818bf` and code reading `PBI+0x88`, `PBI+0xcc`, `conn+0x16c` — the consumer chain is real.
- **(b) Reverb effect on those buses — bank side PROVEN, DSP formula NOT FOUND beyond raw blob.** Live Init bank **`1355168291.bnk`** (v0x87, 49,100 B, SoundBanksInfo ShortName Init; 423 HIRC = 170 State, 216 Bus type8, 1 Attenuation, 10 FxShareSet type16, 16 FxCustom type17, 6 AuxBus type18, 2 type19, 2 type21): **`FX_MUSIC_REAR_REVERB` 1666979807 and `FX_mucho_reverbo` 2094656510 → Wwise RoomVerb `48620415`** (type16, code `0x76`, LibId 7733251, blob **186 B**); `FX_REV_EXT_PARK` 535442016 → PEQ `1759944409` (0x69, 56 B); `FX_REV_EXT_WALD` 573902860 → PEQ `425123487` (0x69, 56 B); `MUSIC_Gramophone_Worldmap` 2005874238 → PEQ `2689776683` (0x69, 56 B); `FX_DELAY_EXT_CITY` 3197392747 → **Wwise Delay `2180422931`** (0x6A, LibId 6946819, **18 B**). RoomVerb blob fields (raw bytes PROVEN, names INFERRED): first 20 f32 offsets 0..76 = `3.0, 5.05, 100.0, 90.0, 1.5, 210.0, 1.0, -7.5, 6830.0, 0.65, -4.0, 8440.0, 1.0, 0, 0, 0, -96.3, 0, 0, -37.0`; bytes 80.. `01 1d 00 00` + 145.0, 75.0, 50.0, 50.0, 100.0 + ints 12,3,0,3,1,3,2,0 + tail floats -96.3, 8, 50, 2, 0.1, 0.8, 66, 15, 5, 40, 100, 50. Delay blob `9a 99 99 3e 00 00 a0 41 00 00 c8 42 00 00 00 00 01 01` → 0.3, 20.0, 100.0, 0.0 + `01 01`. Extra loose `init.bnk`/`init.xml` (v0x84/v132, not live Init bank) lists two **Convolution Reverb** objects `4022399812`/`2348467270` on PARK/WALD plus PEQ; do not build from it. **Formula (delay lines, feedback, damping, mix) NOT FOUND in `Anno1800.exe`**: no `RoomVerb`/`Reverb`/`AkDelay` strings, no plugin DLL in `Bin/Win64`; Wwise SoundEngine/AkMixer symbols are statically in exe (`RegisterPlugin` `0x159a49321`, `ApplyGain@AkMixer` `0x159a46ab2`), so old Job 244 "plug-in DSP is external DLL" is WRONG; DSP routines not located, stop at raw bank blobs. **[Job 271, 2026-12-31: WRONG/outdated "DSP routines not located": plugin code found via built-in table 0x145e5c848; Delay/PEQ/RoomVerb wrappers+parts readable; full formulas partly open (see Job 271).]**
- **(c) Buses with a reverb, counted from live 1800 Init bank `1355168291.bnk`:** **3 buses** — 2 AuxBus RoomVerb (`FX_MUSIC_REAR_REVERB`, `FX_mucho_reverbo`, ShareSet 48620415) + 1 regular Bus **`InternalVoice` (4029668744)** with **Matrix Reverb `2662085913` `Large_Church1`** (0x73, 29 B, not AuxBus). Other effects: AuxBus PEQ only ×3 (PARK, WALD, Gramophone_Worldmap), AuxBus Delay ×1 (DELAY_EXT_CITY); 18 regular buses carry 21 Fx refs (Meter 8, Compressor 7, PEQ 3, Peak Limiter 2, Matrix Reverb 1) → 24 buses with any effect (6 AuxBus + 18 regular). Bus-body aux-ID refs: 28 unique buses/29 refs (PARK 10, WALD 10, mucho 6, DELAY 2, REAR 1, Gramophone 0); bus props 0x13 15 buses, 0x14 1, 0x15 1, 0x16 0, 0x17 0. (Archive `init.bnk` variant adds 2 Convolution Reverb aux buses if counted; not live.)

#### Anno 1800 evidence rows (address · what code does · viewer use / finder)

| Address / bytes | What code does | Viewer use / finder |
|---|---|---|
| `0x144f79ac0` (292 B, 73 int32) | Prop→slot table: 0/2/3/4/5/6→0..5, 0x13..0x17→6..10, 0x18→11, 0x19→12, 0x1a→13, 0x21→14, 0x3c..3f→15..18, 0x40..43→19..22, 0x44→23, 0x45→24, 0x48→25, 27=dropped | slot map; finder table bytes + read `0x1449ff53d` |
| `0x1449ff490` (678 B; `0x1449ff550 addss`/`0x1449ff555 movss`; curve `0x1449ff5e8/5ee`) | Accumulates bank own props, curves and states into resolved state `arg2+slot*4`; skips slots whose enable bit in `arg2+0x80` is clear | resolved send dB; finder callers `0x144a13dc0@0x144a14119`, `0x144a28bb0@0x144a28c14`, `0x144a28eb0@0x144a28eda` |
| `0x144a01e00` (384 B; flag `0x144a01e27`; bits `0x144a01e4c/71/96/c7`; loop `0x144a01ee2..f48`; alloc `0x1449ba270` at `0x144a01f0b`; 5th `0x144a01f68`) | Bank node aux block: flag `t1`, 4 u32 aux-bus IDs into heap `q[node+0xA0]` when `t1&8`, 5th u32 into `node+0xB4`; sets node flags `+0xB0` bits (t1&1, t1&4, t1&0x10), `+0xBD bit0`=(t1>>1)&1 | parse aux block in `bank_135.rs`/`echo.rs`; finder bytes/call |
| `0x144a13dc0` (1655 B; copies `0x144a13fe5/ff2/fff/1400c`, fifth `0x144a14103/0d`; call `0x1449ff490` at `0x144a14119`; `0x144a14086`) | Node play-state resolve (vtable slot 42): copies 4 aux IDs `q[node+0xA0][0..3]`→`state+0x6c..0x78`, fifth→`state+0x7c`, sets state flags `+0x80/+0x88/+0x8e`; state base voice PBI+0x60 | layout of resolved state/PBI offsets; finder calls/constants |
| `0x1449f7410` (`0x1449f76b3 call [rax+150h]` with `arg1+0x60`) / `0x1449c0b00` (`0x1449c0b09`) | Voice play setup: copies bank params into `PBI+0x60`, calls vt42 with state=PBI+0x60; wrapper `0x1449c0b00` calls it then pitch/LPF adjust | state base `PBI+0x60`; finder call/table `0x144f70398` |
| `0x1449f3ad0` (1287 B; slot10 `0x1449f3b9f`; cap `0x1449f3c14`; call `0x144a55d40` at `0x1449f3cf8`; user loop `0x1449f3d60..f56`) | Builds 32-byte send records: slot10 game-defined send (PBI+0x88, only if PBI+0xee bit0) via 24-B list through `0x144a55d40` (target/auxID/control; target -1 → per listener); slots 6..9 user sends (PBI+0x78..84, aux IDs PBI+0xcc+4v) emitted if dB > -96.3000031 and auxID !=0; dB→linear approx capped 4.0; extras slots 15+v/19+v into +0x14/+0x18, type 1/2 at +0x10 | build echo sends per voice; finder call `0x144a818bf`, constants `0x145e5d370/374`, `0x144f6f114` |
| `0x144a55d40` (522 B; `0x144a55dd0 t1=g*control`; `+0x14` store `0x144a55e66`) | Iterates game-object aux-send list (24-B entries `{q target, u32 auxBusID+8, f32 control+0x10}`), multiplies base gain, appends type-1 records; target -1 → one per listener; emits only if gain > 3.81469727e-6 | game-defined aux sends; finder call `0x1449f3cf8` |
| `0x144a81860` (303 B; `0x144a81898 call 0x1449f4760`; `0x144a818bf call 0x1449f3ad0`; `0x144a8192c call 0x144a07130`; `0x144a8194e call 0x144a424f0`) | Voice-mixer update: tests any send via `0x1449f4760` (`PBI+0xee bit0` or aux IDs), fills send list `+0x38/+0x40`, resolves aux ID via `0x144a07130(manager,id,1)`, skips muted (`0x144a29a20`), creates connection `0x144a424f0` | connection per aux send; finder call from `0x144a520d0@0x144a521d0` |
| `0x144a07130` (198 B) / `0x144a424f0` (210 B) / `0x144a80fc0` (577 B) / `0x144a74e00` (432 B; `0x144a74f0f mov [r1+16Ch],arg5`) | Resolve aux ID to bus object; create bus-listener pair; `0x144a80fc0` sets flags and calls `0x144a74e00` alloc connection vtable `0x144f7fc00`, stores send type (1/2) at `conn+0x16c`, links list | connection layout/type; finder calls |
| `0x144a81c20` (1814 B; `0x144a81ec4` aux branch; `0x144a81ef7 call 0x144a80d50`; match `0x144a81eff/f08`; `0x144a8201c..2c` t7; dB `0x144a82032..d2`; stores `0x144a820f5/ff`; mute `0x144a820da..f2`) | Per-pass bus connection level: for `conn+0x16c != 0` matches send records by aux ID and target listener, sums gain/extras, `t7=sumGain*voiceGain*listenerFactor`, converts to dB + bus node level `f[q[conn+0x58]+0x14]`, stores `conn+0x160` linear, `conn+0x164` dB, `conn+0x170` mute flag `<= -96.3 dB` | aux bus gain/level per voice; finder calls from `0x144a40d00@0x144a40e50/f3e` |
| `0x144a40d00` (1079 B) / `0x144a520d0` (345 B; `0x144a52130..9a`) / `0x144a449d0` (191 B) | Per-pass voice update: voiceGain `db2lin(slot0 dB)*f[PBI+0xc8]`, runs connection updates `0x144a81c20` | base voice gain in t7; finder call sites |
| `0x144a28bb0` (509 B; `0x144a28c14 call 0x1449ff490`) / `0x144a28eb0` (453 B; `0x144a28eda call`) | Bus play-state resolve: own values + `0x1449ff490` slots (buses can send too) + linked record slots 11..13 + recurse vt42 | bus level/sends; finder calls |
| `0x1449f4760` (142 B; `PBI+0xee bit0`, `PBI+0xcc+4v`) | Gate: voice has any aux send if game-aux flag or any of four aux IDs nonzero | send-list gate; finder call `0x144a81898` |
| `0x145e5d370` (`00 00 80 37` = 3.81469727e-6; `0x145e5d374` `9a 99 c0 c2` = -96.3000031) / `0x144f6f114` (-37.0) | Thresholds: amplitude gate `0x144a55d40`, dB gate `0x1449f3ad0`/`0x144a81c20`, underflow guard dB→linear | thresholds; finder constants |

#### Anno 1800 formulas whole

1. **dB→linear (send gain; `0x1449f3ad0`, same `0x144a520d0`/`0x144a449d0`):** `t1 = dB * 0.0500000007`; if `t1 < -37.0` → 0; else `t2 = trunc_to_int32(t1 * 27866352.0 + 1065353216.0)` (f32; 1065353216=0x3F800000, 27866352=2^23·log2(10)); `m = (t2 & 0x7fffff) + 0x3f800000` (float [1,2)); `e = t2 & 0xff800000` (float 2^floor exponent); `linear = ((m·0.325189769 + 0.0208057724)·m + 0.653043449)·e`; aux-send builder caps at **4.0** (`+12.041 dB`), drops below `-96.3000031 dB`. Numeric: 0 dB→0.9990, -6→0.5007, -12→0.2509, -60→0.0010, -96.3→1.53e-5, +6→1.991, +12→3.973, +12.1→4.0.
2. **Send gain/level (`0x144a81c20`):** `t7 = (Σ matching records f[entry+0xc]) · voiceGain · listenerFactor`; `voiceGain = db2lin(slot0 dB, PBI+0x60) · f[PBI+0xc8]`; `listenerFactor = 1` unless 3-D flag `b[PBI+0x10c]&8`. dB from float bits: `m = (bits & 0x7fffff)+0x3f800000`, `e = (bits>>23)-127`, `level = ((m³-1)·1.15811861/(m+1)³)·20 + e·6.02060032 + busLevel(f[q[conn+0x58]+0x14])`; `conn+0x160 = Σgain`, `conn+0x164 = level`; mute if `level <= -96.3000031` and arg2!=0.
3. **Bank aux-bus ref mapping (`0x144a01e00`, state `0x144a13dc0`):** send slot `v` (0..3) uses aux ID `i[q[node+0xA0]+4v]` → `state+0x6c+4v` = `PBI+0xcc+4v`; level is own prop `0x13+v` dB added into `state+0x18+4v`; 5th dword `i[node+0xB4]` → `state+0x7c`/`PBI+0xdc` (unused on traced send path). Shipped examples: `Moods` prop 0x13=+8.0 dB, d0=535442016 PARK; `Animals` prop 0x15=-13.0, d2=2094656510 mucho; `pavilion_music_3d` prop 0x13=-13.0, prop 0x14=-16.0, d0=1666979807 REAR, d1=3197392747 DELAY; `building_and_events` prop 0x13=-16.0, d0=3197392747 DELAY.
4. **Reverb bank blobs (1800):** RoomVerb 48620415 186-B fields in Short answer (raw bytes PROVEN, names INFERRED; DSP formula NOT FOUND); Delay 2180422931 18 B = `0.3, 20.0, 100.0, 0.0` + `01 01` (public-Wwise meaning INFERRED: 0.3 s delay, 20 % feedback, wet/dry 100/0).

### Anno 117

#### Short answer

- **(a) Where sends go.** Node/bus parameter block: **28 float slots at `node+0x88`** (slot k at `+0x88+4k`). Table **`0x1453b2de0`** (33 int32): 0..5→0..5, 6,7→28 (sentinel dropped), 8..28→6..26, 29..31→28, 32→27; sends are **prop 0x08→slot6=`node+0xA0`, 0x09→+0xA4, 0x0A→+0xA8, 0x0B→+0xAC, 0x0C→+0xB0**. Accumulator **`0x145036830`** loops property-id list `[arg1+0x80]`, skips slot 28/missing presence bit, adds value via table at `0x1450369b6`, curves `0x1450351c0` at `0x1450369ea`, states `0x145036b30`; delta path **`0x145033a50`** maps same table and adds (`0x145033be3`); max-list **`0x145060700`**; fold **`0x145060810`** (node vtable `0x1453b2ee0` slot 12; caller `0x1450d6140`@`0x1450d6159`) copies resolved block into `node+0x88` via **`0x14505edd0`** at `0x14506089f`, adds slot4→slot11 at `0x145060a8c/a98`, adds bases `+0x260..` into slots 0..3 at `0x145060c94..cdc`; hands `node+0x88` to **thunk `0x144fe7250`→protected `0x156088900(r9,node+0x88,&s_78)`** at `0x145060a67` and **`q[node+0x1d8].vt47`** at `0x145060bc9`; **consumer of slots 6..10 to aux mixes is NOT readable below `0x1478ed000` (BLOCKED/UNKNOWN)**. **Bank fields naming bus and level (PROVEN bytes):** level is bus prop **0x08 (10 Init buses) / 0x0A (5 buses) in dB**; destination is a **16-byte block of 4 u32 aux-bus IDs** in Bus HIRC type8 body after properties, flag `0x1D` (`&8`): 33/114 buses, matching 33 `AuxBusRefs`; dword index = send slot (10 prop-0x08 buses use d0, 5 prop-0x0A use d2; d1/d3 zero in all 114). Targets = 6 aux buses: DEFAULT 12, ENV_DISTANCE 12, PARK 6, BlEED 1, MENU_GENERIC 1, Meter 1. Examples: `env_mood_close` 0x08=-10 dB → d0 `2042819627`; `BUILDINGS` 0x0A=-20 → d2 `2042819627`; `UNITS` 0x0A=-12 → d2 PARK; `SFX_incidents` 0x0A=-16 → PARK; 18 buses have aux target but no written send level. **CITY/FOREST/MOUNTAIN are AuxBus objects but not send targets of any Init-bus (0 refs) — old sound.md:1740-1742 WRONG.** Props 0x09/0x0B/0x0C unused in Init buses (other banks UNKNOWN).
- **(b) Reverb on those buses.** 117 Init bank `1355168291.bnk` **v0xac (172)**, 21,859 B, HIRC 170 objects: **114 Bus type8, 18 AuxBus type18, 11 FxShareSet type16, 23 FxCustom type17** (one Custom = device Mastering Suite), 1 Attenuation, 3 Device. Plugin codes in HIRC 16/17: **0x76 RoomVerb (LibId 7733251; 7 objects, 186 B)**, **0x7F Convolution Reverb (5 objects, 57 B)**, 0x69 PEQ (61 B), 0x6A Delay (18 B), 0x73 Matrix Reverb (29 B), 0x6C Compressor (31 B), 0x6E Peak Limiter (22 B), 0x81 Meter (32 B), 0xBA Mastering Suite (304 B). **15/18 AuxBus carry effects (18 refs), 13/114 regular buses carry effects (15 refs) = 28 buses/33 refs.** Aux chains: `FX_REV_DEFAULT`→RoomVerb 841964842; `FX_REV_EXT_CITY`→RoomVerb 786577970; `FX_REV_ENV_DISTANCE`→RoomVerb 186982722; `FX_REV_EXT_BlEED_FX`→RoomVerb 48620415 (ShareSet); `FX_UX_MENU_RELIGION`→RoomVerb 3164629247; `FX_UX_MENU_GENERIC`→RoomVerb 239669038; `movie_08_senate`→RoomVerb 2724044846; `FX_REV_EXT_FOREST`→PEQ 425123487 + Convolution Reverb 2348467270; `FX_REV_EXT_MOUNTAIN`→Convolution 510123065; `FX_REV_EXT_PARK`→PEQ 1759944409 + Convolution 4022399812; `DLC03_mummification_sequence`→Convolution 2592818001; `movie_08_square`→Delay 1997090256 (blob f32 0.3,20,100,-15 + `00 00`); Meter/WWISE_MOTION_AUX/UX_2D_SC_METER→Meter/PeakLimiter; DLC03_movie_theater/Non_Dualsense_Aux/env_loc_close_amb none. Regular reverb buses: `UX_2D_ARTWORK_AMBIENCE`→Convolution 161268980 `Large_Warehouse (Custom)`; `InternalVoice`→Matrix Reverb 2662085913 `Large_Church1`. **Readable RoomVerb code stops before core:** vtable `0x1453ab9c0` (slot0 create `0x144fafdb0`, slot1 process `0x144fafa60`, slot2 destroy `0x140c3c090`); init reads params (20 floats), computes six coefficients `c = 1 − f[arg4+0xBC]·6.28318548/fs` (`0x144fafed6..0x144faff68`), delay buffer `t4 = pow(2,f[arg4+0x64]·0.01)·min(f[0x1453ab180+idx·40],f[0x1453ab170+idx·40])`, `n=int(t4·fs·0.001)` (`0x144faffc6..0x144fb000d`, idx `i[arg4+0x5c]`), extra buffers `int(f[arg4+0x68]·0.001·fs)`, 4 filter setup, delay samples `i[inst+0x120]=int((f[arg4+0x60]·0.001+f[arg4+0x08])·fs)`; process dispatcher by output channel config (`i[arg2+8]&0xf00`: 0x100 → six layout wrappers `0x144fb0d80/1820/29c0/3210/3dd0/48e0`, block ≤256); readable helpers: ring delay `0x144fb7d30/7df0`, input remix `0x144fb9300` (`g=sqrt(1/v6)`, min(spread/focus,1) factors), **wet/dry `0x144fb9580`: `dst[i]=gD·dst[i]+gA·A[i]+gB·B[i]`, each gain linearly ramped `(end−start)/n`**, multi-tap/matrix/decorrelation helpers `0x144fb7590`/`0x144fae790`/`0x144fb8800` partly expanded. **Core reverb/ER/filter functions and parameter-blob parser (`AkRoomVerbFX.cpp`/`AkRoomVerbFXParams.cpp`/`ERUnitDual.cpp`) are protected `0x155f...` (BLOCKED/UNKNOWN)**; Convolution Reverb (0x7F) and Matrix Reverb (0x73) DSP not readable. Stop; no 1800 formula reused.
- **(c) Buses with a reverb, counted from 117 Init bank:** **13 buses** — **11 AuxBus** (7 RoomVerb: `FX_REV_DEFAULT`, `FX_REV_EXT_CITY`, `FX_REV_ENV_DISTANCE`, `FX_REV_EXT_BlEED_FX`, `FX_UX_MENU_RELIGION`, `FX_UX_MENU_GENERIC`, `movie_08_senate`; 4 Convolution: `FX_REV_EXT_FOREST`, `FX_REV_EXT_MOUNTAIN`, `FX_REV_EXT_PARK`, `DLC03_mummification_sequence`) + **2 regular buses** (`UX_2D_ARTWORK_AMBIENCE` Convolution 161268980; `InternalVoice` Matrix Reverb 2662085913). One aux Delay (`movie_08_square`), 6 aux without reverb; plugin totals RoomVerb ×7, Convolution ×5, Matrix ×1, Delay ×1. 117 RoomVerb 20-float preset table for 7 effects is in `job264_117_exe/answer.md`; blobs raw bytes PROVEN, field names INFERRED.

#### Anno 117 evidence rows (address/bytes · what code does · viewer use/finder)

| Address / bytes | What code does | Viewer use / finder |
|---|---|---|
| `0x1453b2de0` (33 int32) | Prop→slot table: 0..5→0..5, 6/7→28, 8..28→6..26, 29..31→28, 32→27; read at `0x145036916`, `0x145033b55`, `0x145060c34`, `0x14506076e` | send slot map; finder table bytes + sentinel 0x1C |
| `0x145036830` (834 B) / `0x145033a50` (733 B) / `0x145060700` (265 B) | Add bank props/curves/states into 28-slot block via table (skip slot 28/missing bit); delta path adds + special prop 7 record; max-list `max(entry+8, slot)` | resolved send levels; finder table refs/`addss` |
| `0x145060810` (1560 B) / `0x14505edd0` (787 B) / `0x1450d6140` | Fold resolved block into `node+0x88` via `0x14505edd0` (`0x14506089f`); slot4→slot11 (`0x145060a8c/a98`), bases slots 0..3; calls protected `0x156088900` via thunk `0x144fe7250` at `0x145060a67` and `q[node+0x1d8].vt47` at `0x145060bc9`; protected `0x15621b580` `0x156239600` `0x1561d55f0` | handoff to unknown send consumer; finder calls/bytes |
| Bank Bus HIRC type8 (`flag 0x1D & 8`; 16-B block) | 4 u32 aux-bus IDs after place/props in Bus body; 33/114 buses; d0/d2 used as send places 0/2; level props 0x08 ×10, 0x0A ×5 (dB); XML/JSON `AuxBusRefs` 33 buses | `bank_172.rs` must parse the skipped 16-B block; finder flag/refs |
| `0x1453ab9c0` vtable; `0x144fafdb0` (1558 B), `0x144fafa60` (841 B), `0x140c3c090` | RoomVerb create/process/destroy: init copies 20 floats, six coeff `1−f[arg4+0xBC]·2π/fs`, buffer sizes via protected `0x155f55450`/`0x155f4c0d0`, 4 filter setup; process dispatcher by channel config | `echo.rs` RoomVerb entry/params; finder vtable/strings |
| `0x144fb0d80`/`0x144fb1820`/`0x144fb29c0`/`0x144fb3210`/`0x144fb3dd0`/`0x144fb48e0` | Six per-layout RoomVerb block processors: alloc temp buffers, copy/remix input, filters/delay/matrix, wet/dry mix; block ≤256 | RoomVerb pipeline per layout; finder dispatch masks |
| `0x144fb7d30`/`0x144fb7df0` (ring), `0x144fb9300` (input remix), `0x144fb9580` (wet/dry ramp), `0x144fb7590`/`0x144fae790`/`0x144fb8800` (partial) | Ring delay write/read (wrap at size); input remix `g=sqrt(1/v6)`; wet/dry `dst=gD*dst+gA*A+gB*B` linear ramps; multi-tap/matrix/decorrelation partial | delay lines/mix formula; finder calls/constants |
| `0x144fad8e0` (526 B) / `0x144f89ff0` (295 B) | Delay line alloc `int(ms·0.001·fs)` samples aligned 4; Delay param copy/normalize | Delay buffer sizing; finder strings |
| Protected `0x156088900`, `0x15621b580`, `0x156239600`, `0x1561d55f0`, `0x155f...` | Bodies not read (>=`0x1478ed000`): send consumer, RoomVerb core/params parser, Convolution/Matrix DSP | BLOCKED / UNKNOWN |

#### Anno 117 formulas whole

1. **RoomVerb init (`0x144fafdb0`):** six feedback coefficients `c_k = 1 − f[arg4+0xBC]·6.28318548 / float(fs)` for `inst+0x78/84/90/9c/a8/b4`; buffer `t4 = pow(2,f[arg4+0x64]·0.01)·min(f[0x1453ab180+idx·40], f[0x1453ab170+idx·40])`; `n = int(t4·fs·0.001)`; extra output buffers `n2 = int(f[arg4+0x68]·0.001·fs)`; delay samples `i[inst+0x120] = int((f[arg4+0x60]·0.001 + f[arg4+0x08])·fs)`.
2. **RoomVerb wet/dry mix (`0x144fb9580`):** equal gains: `dst[i]=gD0·dst[i]+gA0·A[i]+gB0·B[i]`; else `r=1/float(n)`, `dD=(gD1−gD0)·r`, `dA=(gA1−gA0)·r`, `dB=(gB1−gB0)·r`; loop `dst[i]=gD·dst[i]+gA·A[i]+gB·B[i]; gD+=dD; gA+=dA; gB+=dB`; gains linear amplitude. Input remix `0x144fb9300`: `v6` active-channel count/sum; `g=sqrt(1/v6)`; `acc[i] += g·(min(arg5,1) if bit)·(min(arg6,1) if bit)·src_k[i]`.
3. **Delay (`0x144fad8e0`):** sample count `n = int(ms·0.001·fs)` aligned `(n+3)&~3`; alloc `arg4·8` and `arg4·24` bytes. Blob 1997090256 18 B: `0.3, 20.0, 100.0, −15.0`, bytes `00 00`.
4. **117 bank references:** send level prop 0x08/0x0A in dB added into slots 6/8; aux bus = dword 0/dword 2 of 16-B block; 33 sends target 6 aux buses (DEFAULT 12, ENV_DISTANCE 12, PARK 6, BlEED 1, MENU_GENERIC 1, Meter 1); reverb buses 13 (11 aux + 2 regular), plugin totals as above.

### Old-note marks placed (2026-12-31)

- `sound.md` Job 54 1800 L1904-1908/1909-1920/1922-1926: Job 244 marks stand; add Job 264: slot table/aux block confirmed; consumer found `0x1449f3ad0`→`0x144a81860`→`0x144a424f0`→`0x144a81c20`; bank aux block + 5th dword; reverb buses 3 incl. regular `InternalVoice` Matrix Reverb; `1355168291.bnk` RoomVerb/Delay/PEQ, no Convolution; DSP formula NOT FOUND (not external DLL; statically in exe).
- `sound.md` Job 35 L1539-1551/1551-1553: bus-level counts corrected (28 buses/29 refs; 5 aux targets + Gramophone 0; reverb buses 3; Matrix Reverb not on aux; PEQ-only PARK/WALD/Worldmap/Delay city); sound-level counts 35,342 not re-checked (UNSUPPORTED).
- `sound.md` Job 244 L4631-4735: binding of 5 dwords now first four = aux-bus IDs in send-slot order (PROVEN), 5th unbound; consumer slots 6..10 found (PROVEN chain 0x1449f3ad0..0x144a81c20); "external DLL" WRONG; Matrix Reverb regular bus note; raw blobs confirmed; DSP formula NOT FOUND; allocation wording `0x1449ba270` fixed (rcx=2 when null, rdx=16).
- `sound.md` Job 54 117 L1733-1738/1739-1746/1747-1755/1756-1759: slot table/fold/accumulator confirmed; **L1740-1742 WRONG**: CITY/FOREST/MOUNTAIN are not send targets (33 sends target only DEFAULT 12, ENV_DISTANCE 12, PARK 6, BlEED 1, MENU_GENERIC 1, Meter 1); add aux bus names/ids (18 AuxBus, 11 reverb aux); "PROVEN by files" 0x08/0x0A → first/third send corrected by bank block proof: d0/d2 match; fold copies resolved block (not parent values directly), `0x145060a67` via thunk `0x144fe7250`→protected `0x156088900`; 117 bank has 34 Fx objects/18 AuxBus, 5 Convolution Reverb plugins; readable RoomVerb code partly read, core protected.
- `sound.md` Job 127 L978-979/994-999 and 117 bank stats L708-714/776-891: level table rows confirmed but incomplete (list additions in Short answer (a)); bank props histogram and 114 Bus confirmed.

### Counts

- **PROVEN:** 1800: bank aux block/reader, slot table+accumulator+state layout+send builder+both send kinds+gain formula+thresholds+cap, consumer chain and level formulas, bank aux→Fx mapping, raw blobs, owns bank counts; 117: slot table, accumulator/curves/max/fold, bank Bus 16-B aux block + prop/index alignment, 33 send-target counts, 13 reverb buses/28 effect buses/effect IDs and chains, RoomVerb vtable/init/process dispatch, readable helpers/formulas, raw blobs (1800 4 sections + 117 ~28 groups).
- **INFERRED:** 1800 semantic names of aux-send extras and RoomVerb/Delay/PEQ field names, `PBI+0x10` target/listener owner, 5th send slot (0x17) from 5th dword (no non-zero shipped pair); 117 blob offset field order names, public-Wwise names, 4-channel decorrelation/wet-dry roles, send index 2↔0x0A from Wwise order (two shipped buses match).
- **UNKNOWN / BLOCKED:** 1800: RoomVerb/Delay/PEQ/Convolution DSP formula; 5th dword `node+0xB4`/`PBI+0xdc` consumer; `0x1449fd4e0` body, `0x144a80d50` body, `0x144a16430` internals, `0x144a2db20`, `0x144a28eb0` details, `0x144a813f0` matrix path; sound-level echo counts over 51 banks; which bank 1800 loads (`1355168291` vs loose stale `init.bnk`). 117: protected bodies `0x156088900`, `0x15621b580`, `0x156239600`, `0x1561d55f0`, `0x155f...` RoomVerb/Delay core; vt47 target; Convolution/Matrix Reverb DSP; 0x09/0x0B/0x0C usage in other 117 banks; full 4-buffer/matrix formulas partial. **[Job 271, 2026-12-31: refined: wrappers/parameters/buffer formulas readable; Delay core 2 per-sample lines + delay length/feedback update; PEQ coeff internal types3/4 + type map; RoomVerb Init/dispatch read; full RoomVerb core, PEQ types 5/6/shelves, Delay gain-role/index mapping remain UNKNOWN; see Job 271.]**
- **NOT FOUND:** 1800: plug-in DSP routines/formula (no RoomVerb/Delay strings/DLL; statically in exe not located); no Convolution Reverb in live `1355168291.bnk`. 117: below-boundary consumer of slots 6..10 to aux mix (protected); Convolution Reverb/Matrix Reverb readable DSP.
- **Not read:** 117 ≥`0x1478ed000`; no game/viewer run; 1800 loose stale `init.bnk` counted only as variant; other banks' buses not parsed in parent own (ship reports in source files).

### Anno 117 shipped-banks addendum (ship report `job264_117_ship`, read 2026-12-31)

- **Files:** 19 `.bnk` parsed (v0xAC): Init `1355168291.bnk` 21,859 B HIRC 170 (114 Bus + 18 AuxBus + 11 FxShareSet + 23 FxCustom + 1 Attenuation + 3 Device); `BNK_NONPREPARED` `1412296107.bnk` 21,912,545 B 7,556 objects (109 Bus + 18 AuxBus + 11+102 Fx); 15 language-copy banks (`de_de/en_us/fr_fr/zh_cn` × 4 IDs + root `2558193660.bnk` `BNK_MUS_MAIN`) have **0 Bus / 0 AuxBus**; `BNK_PREPARED 3951764496` (×4) has 209 Fx (codes 0x69/0x65/0xC8/0x199, none reverb); `BNK_VO_MAIN 1648518890` (×4) has RoomVerb `1287042847` on **Actor-Mixer node** `861503773` (type 7), not a bus; `BNK_VO_MURMUR 4028561937` (×4) 64 FxCustom no reverb.
- **Send field layout (PROVEN bytes):** level props `0x08..0x0C` f32 dB; in all 19 banks only `0x08` and `0x0A` occur for buses **and nodes** (`0x09/0x0B/0x0C`: 0 occurrences anywhere in the 19 banks; prop 0x0C has no bank bus-ref dword). Bus-name block = 16-byte AuxBusRefs table inside the node/bus placement block: placement byte (`&3==3` → `how` byte + path), second byte `b`; if `b&8`, next 16 bytes = 4 u32 aux-bus IDs, then 10 bytes skipped (meaning UNKNOWN); `b` is `0x1D` on the example `BUILDINGS` (body@5568, block@5589). Matches `1355168291.xml` `AuxBusRefs` **114/114** buses (Init) and 109/109 (NONPREPARED), 0 mismatches; slot0↔prop 0x08, slot1↔0x09, slot2↔0x0A, slot3↔0x0B (slot 1/3 unused).
- **Node-level sends (new, beyond bus counts):** `BNK_NONPREPARED` **20** nodes with non-zero AuxBusRefs (21 refs: FX_UX_MENU_RELIGION 9, FX_UX_MENU_GENERIC 6, UX_2D_SC_METER 5, DLC03_mummification 1), 1 node with own prop 0x08=+12.0, **10** nodes with send prop but no AuxBusRefs; `BNK_VO_MAIN` (per language ×4) **22** nodes (22 refs: movie_08_square 10 Delay, movie_08_senate 10 RoomVerb, DLC03_mummification 2 Conv), 1 node prop 0x08=-6.0, 0 no-aux; `BNK_PREPARED` (per language ×4) **559** nodes (560 refs: EXT_PARK 162, EXT_FOREST 139, DEFAULT 119, EXT_MOUNTAIN 107, RELIGION 23, EXT_CITY 5, env_loc_close_amb 5), **157** nodes with own send prop (155×0x08, 2×0x0A; values −20..+12 dB), **6** nodes with send prop but no AuxBusRefs; one node `899740838` has two targets (slots 0 and 2); `BNK_NONPREPARED` node `3706399` same target slots 0 and 1. RTPC curves on 13 buses driven property 8 and 2 driven property 10 (curve ids `0xE1C08858`, points in ship answer), bus `UX_2D_MAIN` state adds prop 8 = −108.0 dB. Full offsets in `job264_117_ship/answer.md`, `node_sends_117.txt`, `evidence_117.txt`.
- **Reverb Fx blobs (116/117 details):** Convolution Reverb 5 media IDs in blob tail `+2..+5` u32: 161268980 → 4702318 `AK Hamburg Fabrik SCOUT.wav`; 510123065 → 962207261 `AK Hamburg Harburger See.wav`; 2348467270 → 13000250 `AK Hamburg Volksdorfer Wald.wav`; 2592818001 → 917307653 `AK Blue Noise Room 02.wav`; 4022399812 → 1051291759 `AK Hamburg Stadtpark 01.wav`. Matrix Reverb 2662085913 blob: f32 4.0, 5.0, u32 12, f32 0.0, −38.0, 0.1, u8 1 + zeros. RoomVerb 7 instances values per table in ship answer (e.g. 841964842 `FX_REV_DEFAULT`: 0.6,10,60,180,0,210,1,0,6830,0.65,0,8440,1,0,0,0,−96.3,−96,−8,−6 + u8 1, u32 15, f32 60, 4 f32 100,18,100,20, u32 12, u8 1, 7 u32 3,0,3,1,3,2,0; tail 69 B with RTPC id). Bus `InternalVoice` 4029668744 and `UX_2D_ARTWORK_AMBIENCE` 916678929 are the 2 regular reverb buses; 15 further regular buses carry non-reverb effects (EQ/compressor/limiter/meter). All 13 reverb Fx are byte-identical duplicates in `BNK_NONPREPARED`. Full tables in `job264_117_ship/answer.md` and `reverb_params_117.txt`; field names still INFERRED, DSP formula UNKNOWN.

### Anno 1800 shipped-banks addendum (ship report `job264_1800_ship`, read 2026-12-31)

- **Files parsed (PROVEN):** 58 `.bnk` = 50 top-level + 8 language copies (4 langs × 1648518890 `BNK_VO_main`, 4028561937 `BNK_VO_murmur`); 3 empty 32-B stubs (1037333703, 1757759854, 1797269816); **55 non-empty** extracted (541.9 MB). **52 are v0x87 (SoundbankVersion 135)** — 44 top-level numeric + 8 language copies; all **236,366 HIRC objects** parsed to exact last byte, 0 errors (81,780 Event; 144,450 nodes 111,812 Sound/23,519 Random/454 Switch/3,789 Mixer/4,876 Blend; 8,449 Attenuation; 1,212 State; 226 FxCustom; 19 FxShareSet; 220 Bus; 10 AuxBus). 3 stale files not in `soundbanksinfo.json`: `init.bnk` v0x84 42,534 B 381 HIRC (190 Bus, 10 type16, 16 type17, 6 AuxBus, 2 type19, 2 AudioDevice) counted only; `1394120207.bnk` v0x84; `2687330899.bnk` v0x86.
- **Node aux sends (PROVEN bank bytes):** flags byte on nodes only 0x00 (138,713), 0x04 (202), 0x08 (5,379), 0x0c (156); 4 × u32 ID block on 5,535 nodes (flag 0x08/0x0c), slot usage 0: 1,189, 1: 2, 2: 4,379, 3: 0 (5,570 non-zero refs; 35 nodes two buses); **t4 = 0 in all 144,450 nodes and 230 bus objects**. Send level props: 0x13 on 1,307 nodes (−27..+15 dB; 12.0 ×678, −7.0 ×190, −6.0 ×145, −25.0 ×121), 0x14 on 2 nodes (both +5.0 dB), 0x15 on 4,081 nodes (−96..+12 dB; 12.0 ×1,433, −19.0 ×843, 6.0 ×536, −10.0 ×382, −12.0 ×308, −5.0 ×202, −6.0 ×137, −96.0 ×101), **0x16/0x17 = 0 occurrences**, no range bundles. ID slot k ↔ prop 0x13+k in 3,456 nodes; **18 disagree** (10 ID slot 0 + only prop 0x15 mucho −19/−96; 1 Mixer ID slot 2 WALD + only prop 0x13=3.0; 7 ID slot 2 + both props 0x13/0x15); 2,061 nodes IDs-only, 1,707 props-only (ancestor inheritance). **7,242 nodes in 40 bank files carry send data** (largest 3315413841 `BNK_SFX_feedback_ani` 1,360; 2949497804 `BNK_SFX_main` 1,165). AuxBus usage by nodes slot0/1/2: PARK 202/2/1,766; WALD 139/0/1,410; REAR_REVERB 2/0/36; Gramophone_Worldmap 0/0/0; mucho_reverbo 778/0/1,167; DELAY_EXT_CITY 68/0/0.
- **Reverb objects (PROVEN bytes; DSP semantics UNKNOWN/NOT FOUND in shipped files):** plugin histogram over 245 Fx: Silence 138, PEQ 59, Compressor 21, Meter 12, Guitar Distortion 4, RoomVerb 3, Peak Limiter 3, Audio Input 3, Delay 1, Matrix Reverb 1; **no Convolution Reverb plug-in in plugininfo.xml or any v0x87 bank**. RoomVerb FxShareSet **48620415** `Have_U_Ever_Been_Outside` (plugin 7733251 `0x760003`): Init body offset **46513** (Job 244 offset 46508 was 5 B early), blob 46525..46711 186 B, tail **75 B** (RTPC-like floats 24.1975, 41.7284, 200.0, −37.0; names UNKNOWN); duplicate byte-identical in `2949497804.bnk` body 117716593. RoomVerb **2995775460** `Room_Small` in `3315413841.bnk` body 47650655 (186 B blob) referenced only by inline effect of Random node 789544729, **not on any bus**. Matrix Reverb ShareSet **2662085913** `Large_Church1` (plugin 7536643 `0x730003`) Init body 48776, blob 48788 29 B, tail 7 zeros; attached to regular Bus **4029668744 InternalVoice** (Job 244 "not referenced by any AuxBus" true, but it is on this regular bus). Init 216 Bus + 6 AuxBus: 18 Bus with effects (21 entries: Meter 8, Compressor 7, PEQ 3, Peak Limiter 2, Matrix Reverb 1; Master/Moods/VO have 2 entries each) + all 6 AuxBus (PEQ 3, RoomVerb 2, Delay 1) → **3 buses carry reverb** (2 AuxBus RoomVerb + Bus InternalVoice Matrix Reverb). `2949497804.bnk` has byte-identical duplicates of 4 Bus + 4 AuxBus incl. both RoomVerb buses; all other 44 v0x87 banks **0 Bus / 0 AuxBus** (node effects only). `soundbanksinfo.json` `IncludedAuxBusses`: Init 6, BNK_SFX_main 4, BNK_UI_main 900779387 5 (metadata only, no AuxBus objects). Stale `init.bnk` v0x84 txt is where the 2 Convolution Reverb names (2348467270, 4022399812) come from; they exist in no v0x87 bank.
- **Not read by ship:** legacy v0x84/v0x86 HIRC field-by-field; Action/Music/type19/21 bodies; RTPC curves/states on nodes for send props; inline node effects beyond resolving reverb refs.

## Job 265 — More than two speakers: placed sounds and two channels to 5.1/6.1/7.1, both games (subagents 1800/117 exe, ship, docs, refute + parent own; merged 2026-12-31)

**Read again by `checks` in today's exes, 2026-12-31: confirmed 2026-12-31.** Anno 1800: the share between two neighbours (0x144a33670), the angles
45, 90, 135 and 54.7 degrees (0x1598a3cb0, read as bytes), two channels to quad and 5.1 (0x144a3c4b0) and to 6.1 and 7.1 (0x144a3c620). Anno 117: the
share (0x14500f670), the two weights (0x14501da00, 0x14501db60) and the root of the number of channels that comes in on top (0x145019f11 to 0x145019f21, used at
0x14501a13c); this last factor is not in the two formulas of Anno 1800 above.
**What the answer left open in Anno 1800, "which numbers stand in a row" (0x144a34b30, read 2026-12-31):** the row for the neighbours i and i+1 is the
inverse of their two directions. With (x, z) of speaker i, (x', z') of the next one and D = x z' - z x': m0 = z'/D, m1 = -x'/D, m2 = -z/D, m3 = x/D
(0x144a3502d to 0x144a3505d). So L0 is 1 and L1 is 0 for a sound that stands exactly at speaker i, and the other way round at the next one: it is then in that
speaker alone. NOT read again: in which order the speakers stand in the rows, and the third way of panning of Anno 117 (type 2).

Scope: each game in its own exe and shipped files. Anno 117 read below `0x1478ed000` only; protected targets named only as call targets with last readable address, bodies NOT read/UNKNOWN. No game/viewer run. Source reports `job265_{1800,117}_{exe,ship,docs,refute}`; parent re-reads in `job265_own/`. 1800 refute overruled the 1800 exe report on speaker angles: parent re-read `bytes 0x1598a3cb0`, `short 0x1598ac680/0x1598a8220/0x1598abac0/0x1598b27d0` — default angles ARE readable in 1800. For 117, protected calls at `0x156198bc0`/`0x15619a040`/`0x15619cee0` stop the answer at the call site.

### Anno 1800

#### Short answer

- **(a) Placed sound among more than two speakers — whole formula PROVEN; default speaker angles PROVEN readable.** `0x144a38110` (called from `0x144a2ea60` at `0x144a2f12d`) makes K listener-frame rays per active input channel, then for standard output layouts:
  - headphone formula only if normalized output mask == 3 and `i[device+0x54] == 1` (`0x144a392f1..302`): `t=0.5x+0.707106769-0.207106769x²`, `L+=max(1-t²,0)`, `R+=t²`;
  - otherwise **`0x144a33670`** (237 B): scan layout rows i=0,1,... (no bound check, arg2 unused) until `L0=x*m0+z*m1 >= 0 && L1=x*m2+z*m3 >= 0`; `p=(L0+1.1920929e-7)²`, `q=(L1+1.1920929e-7)²`; `out[descRow_i] += weight·p/(p+q)`, `out[descRow_{i+1}] += weight·q/(p+q)` (`descRow` = `u16[descRow+i*4+2]`, output channel). Layout coefficient rows `(m0,m1,m2,m3)` come from `0x144a36a20(device, cfg)` → cache `device+0x78` → miss `0x1598a91d0` → `0x144a35570` → `0x144a34b30` (standard masks; 1865 B; reads three angle floats at `q[device+0x40/+0x44/+0x48]` radians, sin/cos `0x144993860` incl. mid `(a1+a2)/2`, builds 4 coeffs/entry) or `0x144a35280` (other masks, static `0x145e5d378`). When output mask has FC (bit 4) and node spread01 < 1: two calls, layout1 weight `spread01`, layout2 from config with mask bit value 4 cleared, weight `1-spread01`; else one call weight 1.0. After all rays: `M[c][s] = sqrt(acc[c][s] / (activeInputChannels·K))`.
  - **Angles — WRONG old note "protected code writes them / NOT FOUND":** readable init `0x1598abac0` (called from `0x144a438d0`←`0x144a45900`←`0x1449f9740`) constructs device via `0x1598a8220(dev,&s_18,0,1,1)` with `s_18=0` at `0x1598abbc1` → `i[device+0x54]=0` = panning rule 0 (speakers) PROVEN; calls `0x1598ac680` at `0x1598abc50`: count const 0x633→popcount(6)>>1=3; thunk `0x144a36a00`→**`0x1598a3cb0`** immediate defaults `[45.0, 90.0, 135.0]` deg and front `54.7` (`0x34 42`, `0xb4 42`, `0x07 43`, `0x5a 42`; verified bytes `c7 02 00 00 34 42 ... 41 c7 00 cd cc 5a 42 c3`); then `0x1598b27d0` (702 B) validates/copies via `0x1598a6930` (deg→rad ×0.0174532942 `0x144f7cebc`; gaps>0,<pi; first<pi/2; aperture=min gaps incl. 2pi−2last = pi/4; `f[device+0x4c]=1/aperture=4/pi=1.2732395`), stores `q[device+0x40]` radians, `i[device+0x48]` count, `f[device+0x50]=front rad`; rebuilds cached layouts. `0x144a3e120` is only a getter (rad→deg ×57.2957764 `0x144f7cef0`; pair count via constant 0x633→3; returns 2 if `q[device+0x148]==0`), NOT the writer. `0x1449f00f0` (SetSpeakerAngles) 0 direct callers/refs (message 0x2F routes through dispatcher `0x144a18fd0`→`0x144a3f170`→`0x1598b27d0`), `0x1449efad0` 0 refs. **`0x144a34b30` unrolled middle (which 2×2 block per speaker) not expanded line by line; table counts 3 groups/11 cols not needed here.**
  - **Rays K (`0x144a35590` / `0x144a3a630`):** `x = pi·f[device+0x4c]/channels`; `t1=int(x+1.01)&3`; `t1==0 ? int(x+1.01) : int(x+1.01)-t1+4`. Default `f[+0x4c]=4/pi`: **1 channel → x=4.0 → int(5.01)=5 → K=8; 2 channels → x=2.0 → int(3.01)=3 → K=4** (old "four rays for every f up to 1.27 mono" WRONG at default). Spread<=0 → K=1; focus/spread transforms (`0x144a32ae0`/`0x144a32d00`, `0x144a3b9c0`) as before; orientation rows `0x144f7cc74 + (ch-1)*84 + 12*ch` (1 ch `(0,0,1)`, 2 ch `(-1,0,0)`/`(1,0,0)`); y unused.
  - Descriptor rows: `0x145e5cf70+(outCount-1)*32` (layout projection) and `0x145e5cf70+(inCh-1)*32` (active input descriptors); entries `{u16 speaker mask bit, u16 source/output channel}`; layout2 row `0x145e5d050+(outCount-2)*32`.
- **(b) Two channels to six or eight — whole formula PROVEN (5.1 and 7.1; 6.1/quad/3.0 only partly).** `0x144a36fe0` dispatches standard+standard to `0x144a37310`; mode 0 or 1-channel output → `0x144a37fc2`; input normalized channels != 1 (i.e. mask 3, 2 channels) and mode>0, out>1 → **`0x144a37791`**. There `v7 = input mask` (3) → branch `0x144a37b3a`: union `U = inMask | outMask`; `M1[0][0]=1`, `M1[1][1]=1`; `U∈{0x633,0x637}` → cols 3,5 (L) and 4,6 (R) via `c=(U>>2)&1=1` → `0x144a3c620(panX, panY, weightVec, U)`; `U∈{0x603,0x607}` → col 3 (L), col 4 (R) → `0x144a3c4b0(panX, panY, weightVec, U)`; then every `M1[r][j] *= weightVec[j]`; then `0x144a3ae00` maps union columns to output channels using **identity** tables `0x144f7c720` (5 floats/row, 5.1) and `0x144f7ca40` (7 floats/row, 7.1) — row = mask bit position, column = output set-bit order; `0x144a3a700` LFE cleanup. Weight formulas:
  - 5.1/quad `0x144a3c4b0`: `w0=sqrt((1−x)·y)`, `w1=sqrt(x·y)`, if `U&4`: `w2=0` and `v1=1` else `v1=0`; `w[v1+2]=sqrt((1−y)(1−x))`, `w[v1+3]=sqrt((1−y)·x)` (x=panX, y=panY).
  - 6.1/7.1 `0x144a3c620`: `t1=max((4y−1)/3,0)`, `t2=max((3−4y)/3,0)`, `t3=1−t1−t2`, `U&4` → slot 2 zero, `v1=1`; `w0=sqrt((1−x)t1)`, `w1=sqrt(x t1)`, `w[v1+2]=sqrt(t2(1−x))`, `w[v1+3]=sqrt(t2 x)`, `w[v1+4]=sqrt(t3(1−x))`, `w[v1+5]=sqrt(t3 x)`.
  - **Stereo input → 5.1 (U=0x607, cols FL,FR,FC,SL,SR):** `L→FL=sqrt((1−x)y)`, `L→SL=sqrt((1−x)(1−y))`, `R→FR=sqrt(xy)`, `R→SR=sqrt(x(1−y))`, `L→FR=FC=SR=0`, `R→FL=FC=SL=0`, LFE col 0. Numeric x=y=0.5: four gains 0.5, FC 0.
  - **Stereo input → 7.1 (U=0x637, cols FL,FR,FC,BL,BR,SL,SR):** `t1=max((4y−1)/3,0)`, `t2=max((3−4y)/3,0)`, `t3=1−t1−t2`; `L→FL/BL/SL=sqrt((1−x)·t1/t2/t3)`, `R→FR/BR/SR=sqrt(x·t1/t2/t3)`, cross terms 0, FC=0. Numeric x=y=0.5: six gains `sqrt(0.5/3)=0.4082483`; y=0 only BL/BR `sqrt(1−x)`, `sqrt(x)`; y=1 only FL/FR.
  - **6.1 (U=0x633):** same `0x144a3c620` weights with `U&4` set (t1/t2/t3 formula; 6 floats), table `0x144f7c890` (6 floats/row identity) in `0x144a3ae00`; declared partly read (not line-by-line in exe report). Quad `0x144a3c4b0` (4 floats, table `0x144f7c600`), 3.0 `0x1598a7860`/`0x144a3c720` only partly (UNKNOWN).
  - **WRONG lead in Job 265 text:** `0x144a33f50` is NOT the 2ch→6/8 upmix; it is called only at `0x144a38079` in mode-0/mono-output branch `0x144a37fc2`; it copies per-output-mask table rows (`0x144f7ca40` 7, `0x144f7c890` 6, `0x144f7c720` 5, `0x144f7c600` 4, `0x144f7c500` 3, `0x144f7c470` 2, `0x144f7c410` 1; rows by input-mask bit position, columns output set-bit order; stereo mode-0 rows identity FL→FL, FR→FR). `0x144a359f0` is the separate type-2 ambisonic up/downmix path (UNKNOWN equations).
- **(c) Shipped 1800 files:** no speaker angles/positions/layout and no 2→6/8 mix table in shipped data (`soundbanksinfo.json/.xml`, `plugininfo.*`, Init bank `.bnk/.txt/.json/.xml`, stale `init.*`, media headers; the Wwise project is on a `D:\` path, not shipped). AudioDevice objects in Init `No_Output` 2317455096 and `System` 3859886410 have empty bodies (15 B after id: plugin id + zeros); 216 Bus, 2 root buses to System; no channel-config field on buses. Media channel configs (u32 at WEM `fmt ` payload+20 / data24 +12): **0x4101** mono (front centre INFERRED), **0x3102** stereo (FL+FR), **0x8101** LFE-tagged mono. Standalone WEMs: 70,993 parsed (70,757 mono + 236 stereo; 0 >2 ch); in-bank DIDX/DATA: 13,678 (10,677 mono incl. one 0x8101 media 1012130317 in bank 2216599767 `BNK_SFX_combat`; 3,001 stereo; 0 >2 ch). soundbanksinfo: 57 banks (49 IDs), 101,428 event rows, 67,634 StreamedFiles, 4,303 MediaFilesNotInAnyBank, 62 bank-level IncludedMemoryFiles, 1,064 event AuxBusSends to 5/6 aux buses (no levels/layout); plugininfo 12 plugins, no SoundSeed.

#### Anno 1800 evidence rows (address/bytes · what code does · viewer use/finder)

| Address / bytes | What code does | Viewer use / finder |
|---|---|---|
| `0x144a38110` (8930 B; callers `0x144a2ea60@0x144a2f12d`, `0x144a7ea10@0x144a7ebdf`; `0x144a33670` calls `0x144a39373`/`0x144a393ad`; headphone test `0x144a392f1..302`; `sqrtps` `0x144a39513..16`) | Placed 3-D matrix builder: K rays/channel, focus/spread/channel orientation, headphone branch or `0x144a33670` projection; normalizes `1/(activeInputChannels·K)` then sqrt | viewer has only 2×2 stereo `side.rs`; finder constants/order `0x144a392f1 41 83 FA 03`, `0x144a392fe 83 78 54 01`, call sites |
| `0x144a33670` (237 B; `comiss`/`jb` loop; eps `0x14550d418` = 1.1920929e-7) | Scans 16-B layout rows from i=0, first with `L0>=0 && L1>=0`; `p=(L0+eps)²`, `q=(L1+eps)²`; adds `weight·p/(p+q)` to channel `u16[desc+i*4+2]`, `weight·q/(p+q)` to `u16[desc+(i+1)*4+2]`; arg2 unused | >2-speaker sharing rule; finder bytes + eps |
| `0x1598a3cb0` (bytes `c7 02 00 00 34 42 c7 42 04 00 00 b4 42 c7 42 08 00 00 07 43 41 c7 00 cd cc 5a 42 c3`) / `0x1598ac680` (152 B; calls thunk `0x144a36a00` at `0x1598ac6ef`, `0x144a3f170` at `0x1598ac702`) | Writes default angles `[45,90,135]°` and front `54.7°`; `0x1598ac680` computes pair count from const 0x633 (3) and calls `0x1598b27d0` | speaker-angle source; finder immediates/call |
| `0x1598b27d0` (702 B; stores `0x1598b295c..2971`; calls `0x1598a6930` at `0x1598b2933`) | Validates angles (0.0174532942 rad/deg `0x144f7cebc`; gaps; aperture pi/4), stores `q[device+0x40]` rad array, `i[+0x48]` count, `f[+0x4c]=1/aperture=4/pi`, `f[+0x50]=front rad`; rebuilds cached layouts via `0x144a35570` | default device layout/panning; finder calls/stores |
| `0x1598a8220` (372 B) / `0x1598abac0` (calls ctor `0x1598abbf5`, `0x1598ac680` `0x1598abc50`; `s_18=0` `0x1598abbc1`) | Device ctor writes `i[device+0x54]=arg2[+8]=0` → panning rule 0 (speakers) PROVEN; init path creates device and loads default angles | viewer currently chooses headphone rule (own choice); finder bytes/calls |
| `0x144a36a20` (173 B) / `0x1598a91d0` (442 B; call `0x144a35570` `0x1598a92c4`) / `0x144a35570` (21 B) / `0x144a34b30` (1865 B) / `0x144a35280` (746 B) | Layout record cache + builder: standard masks → `0x144a34b30` reads 3 angle floats, sin/cos `0x144993860` at `0x144a34bd7/bf5/c23/c3a` (mid `(a1+a2)/2`), 4 coeffs/entry; else `0x144a35280` with static `0x145e5d378` | feeds `0x144a33670`; finder calls/constants |
| `0x144a3e120` (158 B; `0x144a3e17e call 0x144a34840`; `0x144a3e195`) | Getter: if `q[device+0x148]==0` return 2; pair count from constant 0x633→3; copies angles ×57.2957764 (rad→deg `0x144f7cef0`); `f[arg4]=f[device+0x50]×57.2957764` | not the writer (old note corrected); finder constants/callers |
| `0x1449f00f0` (SetSpeakerAngles; message 0x2F `0x1449f015b`) / `0x1449efad0` (SetPanningRule) | API wrappers; 0 direct callers/refs; message handlers route to `0x144a18fd0`→`0x144a3f170`→`0x1598b27d0`; `0x144a40890` writes `device+0x54` | not built; finder callers/refs |
| `0x144a35590` (1108 B; `0x144a355fb..3560b`; thunk `0x1598a9d80`) / `0x144a3a630` | Ray-count/vector cache: `x=pi·f[device+0x4c]/ch`, `t1=int(x+1.01)&3`, `K = t1==0 ? int(x+1.01) : int(x+1.01)-t1+4`; default f=4/pi → K=8 mono, K=4 stereo; angles start `(K-1)pi/(ch·K)` step `-2pi/(ch·K)` | K in normalization; finder constants pi/1.01/4, call |
| `0x144a36fe0` (2-D pan entry; dispatch `0x144a37084`) / `0x144a37310` (calls `0x144a3c4b0` `0x144a37bc1`, `0x144a3c620` `0x144a37dbe`, `0x144a3ae00` `0x144a37fa4`, `0x144a3a700` LFE; mode-0 branch `0x144a37fc2` calls `0x144a33f50` at `0x144a38079`) | Panning matrix: standard → `0x144a37310`; 2-ch input mode>0 → `0x144a37791` union M1 + weights + `0x144a3ae00` identity remap; mode 0/mono output → `0x144a37fc2`; `0x33f50` is mode-0 downmix only | 2ch→6/8 not built; finder call sites |
| `0x144a3c4b0` (135 B) / `0x144a3c620` (246 B) / `0x144a3c720` (62 instr; 7-output weights for non-stereo branches) | Weight vectors for 5.1/quad and 6.1/7.1 (formulas in (b)); `0x144a3c720` different formula (`t1=max(q·1.14285719−0.142857149,0)`, ...) used for other input layouts, not stereo input | stereo→5.1/7.1 weights; finder calls/constants 0.333333343 `0x14550d654` |
| `0x144a3ae00` (1979 B; calls/tables `0x144f7c720` `0x144a3b516`, `0x144f7ca40` `0x144a3b279`, `0x144f7c890` `0x144a3b3d9`, `0x144f7c600` `0x144a3b152`; dispatch `(outCfg>>12)&0x737`) | Maps union-speaker matrix columns to output channels via identity tables: 5 floats/row 5.1 `0x144f7c720`, 7 floats/row 7.1 `0x144f7ca40`, 6 row 6.1 `0x144f7c890`, 4 row quad `0x144f7c600`, etc. | output remap; finder tables/bytes |
| `0x144a33f50` (1726 B; called only `0x144a38079`) / `0x144a359f0` (2754 B; called `0x144a370c1`) | `0x144a33f50` mode-0/mono-output downmix table copy; `0x144a359f0` type-2 ambisonic path | lead corrected; equations of 359f0 UNKNOWN |
| `0x144a32ae0`/`0x144a32d00` (focus), `0x144a3b9c0`/`0x144a33760`/`0x144a33b60` (direction), `0x144a349a0` (orientation), `0x144a36920` (spread<=0 rays) | Ray/focus/spread helpers (existing sound.md 57.1; re-cited) | placed path; finder call sites |
| `0x145e5cf70` (rows 8 dwords = 32 B per channel count−1) / `0x145e5d050` | Descriptor rows `{u16 mask bit, u16 source/output channel}` | layout channel map; finder bytes |
| `0x145e5d130` (bytes) | Table of signed radians (±π/2, ±π/4, ±3π/4, ±π/6, ±5π/6), used at `0x144a3714a` for standard→ambisonic (type 2) harmonic upmix `0x144a3ba60`, NOT speaker angles, NOT surround spread, NOT degrees | old note WRONG; finder bytes/use |

#### Anno 1800 formulas whole

1. **Placed >2-speaker matrix (`0x144a38110` + `0x144a33670`):** for each active input channel c (descriptor row `0x145e5cf70+(inCh−1)*32`, entries with low16 mask bit set in activeMask; source channel = high16) and each ray r=1..K `(x_r, y_r, z_r)` in listener frame after focus/spread/orientation: find first layout row i with `L0=x_r·m0+z_r·m1 >= 0` and `L1=x_r·m2+z_r·m3 >= 0`; `p=(L0+1.1920929e-7)²`, `q=(L1+1.1920929e-7)²`; for layout(s) L with weight `w_L` (single call weight 1; or L0 weight nodeSpread01 and L1 config with bit value 4 (FC) cleared weight `1−nodeSpread01` when FC present and spread<1): `acc[c][desc_L(i)] += w_L·weight·p/(p+q)` and `acc[c][desc_L(i+1)] += w_L·weight·q/(p+q)` where `weight = 1` (spread<=0 K=1) or focus/spread transform factor; after all rays and channels: **`M[c][s] = sqrt(acc[c][s] / (activeInputChannels·K))`**. Ranges: shares sum to weight; M >= 0. Numeric: default K mono 8 / stereo 4; single ray hitting one speaker exactly (K=1, one channel) M=1.
2. **Ray count (`0x144a35590`):** `x = pi·f[device+0x4c] / channels`; `n = int(x + 1.01)` (trunc); `t = n & 3`; `K = n` if t==0 else `n − t + 4`; vectors `(sin θ, 0, cos θ)`, θ starts `(K−1)·pi/(channels·K)` stepping `−2pi/(channels·K)`. Default f=4/pi (`1.2732395`): 1 ch x=4.0, n=5, t=1 → K=8; 2 ch x=2.0, n=3, t=3 → K=4; spread<=0 → K=1.
3. **Angles/layout (`0x1598ac680`→`0x1598b27d0`):** defaults `{45.0°, 90.0°, 135.0°}` (rad: `{π/4, π/2, 3π/4}`) and front `54.7°`; conversion deg→rad ×0.0174532942; aperture = min consecutive gaps incl. wrap `2π−2·last` = π/4; `f[device+0x4c] = 1/aperture = 4/π`; getter multiplies rad→deg ×57.2957764. Layout rows `(m0..m3)` per speaker built from the 3 angles via sin/cos in `0x144a34b30` (exact block-to-speaker pairing not expanded).
4. **Two channels → 5.1/7.1 (`0x144a37791`→`0x144a3c4b0`/`0x144a3c620`→`0x144a3ae00`):** x=panX∈[0,1], y=panY∈[0,1] (caller `0x144a2ea60`: `panX=clamp(f[state+0x100]·0.005+0.5)`, `panY=clamp(f[state+0x104]·0.005+0.5)`, spread `f[+0x108]·0.01`, mode `b[+0x10c]&7`). 5.1 weights: `sqrt((1−x)y)`, `sqrt(xy)`, 0, `sqrt((1−y)(1−x))`, `sqrt((1−y)x)` mapped L→FL,SL; R→FR,SR. 7.1 weights: `t1=max((4y−1)/3,0)`, `t2=max((3−4y)/3,0)`, `t3=1−t1−t2`; L→FL/BL/SL `sqrt((1−x)·t1/t2/t3)`, R→FR/BR/SR `sqrt(x·t1/t2/t3)`, FC=0. Sum squares per input: `Σ_s M[L][s]² = 1−x`, `Σ_s M[R][s]² = x`; x=y=0.5 both 5.1 gains 0.5 and 7.1 gains 0.4082483; LFE col 0.
5. **Mode-0 table copy (`0x144a33f50`):** output mask `(outCfg>>12)&0x737` selects table `0x144f7ca40` (7), `0x144f7c890` (6), `0x144f7c720` (5), `0x144f7c600` (4), `0x144f7c500` (3), `0x144f7c470` (2), `0x144f7c410` (1); rows by input mask bit position, columns output set-bit order; stereo input rows 0,1 = identity; trailing extra-mask diagonal 1.0 if both input/output extra bits.

### Anno 117

#### Short answer

- **(a) Placed sound among more than two speakers — readable split formula PROVEN; speaker angles NOT FOUND (written only by protected code at/above `0x1478ed000`).** Chain: `0x144fd91c0` fills `q[conn+0x100]`; if `i[conn+0x6c] != 0` (`0x144fd9250`) → `0x144fd8a50` at `0x144fd9455`, else 2-D wrapper protected `0x15601e340` at `0x144fd932d` or copy previous at `0x144fd92b1`. `0x144fd8a50` loops 0x30-B entries `conn+0x28`, calls **`0x145016410`** (8746 B) at `0x144fd8ba8/8d2f/8dca`; when `f[arg1+0x10] < 1` blends `0x145015da0` at `0x144fd8e7a`: `M = share·M3D + (1−share)·M2D` (`0x144fd8ef0..144fd9155`). In `0x145016410`: layout record `r2=0x145015770(arg10,&cfg,arg9)` at `0x1450165d2`; per output channel sector split `0x14500f670` (calls `0x145016f51`, `0x14501770c`, `0x14501774a`; also from `0x145010720`/`0x145013c00`); **stereo/headphone branch `0x145016d62` only if output mask == 3 and `i[arg10+0x30] == 1` (rule 1 = headphones), not "channel index 3"**: `f=0.5x+0.707106769−0.207106769x²`, `L+=max(1−f²,0)`, `R+=f²`; with default rule 0 (speakers) even stereo placed output takes the sector/ray path (ties to protected angles); weight factor `max(farg3,0)·0.5·max(farg3,0)+0.5` (`0x14501684b/0x1450168e0`); final entries scaled `1/u8(v300)/float(s_134)` (`0x1450177ab..87e`) and `sqrt`'d (`0x1450178b6`); **`K = s_134 = i[rayTable+8]` returned from protected `0x15619a040` (or cache) when `farg3 > 0` at `0x1450172bf..405` (call `0x1450173e4`), and `s_134 = 1` only in the `farg3 <= 0` branch `0x1450172d1`** — "stereo K=1" is not general. **Angles:** sector record `{a0,a1,a2,a3}` cached by `0x145015770` (16-B entries `{config word, key, record ptr}`, compares `i[v1]==arg2 && i[v1+4]==arg3`); on a miss for a typed config (`(cfg&0xf00)!=0`) it calls protected **`0x156198bc0`** at `0x1450157e4` (last readable address `0x1450157e4`, >= `0x1478ed000` BLOCKED) → **speaker angles NOT FOUND**, stop. Protected call targets (bodies NOT read): **`0x15619a040`** at `0x1450173e4` (ray table), **`0x156195af0`** from `0x14501d750` at `0x14501d7ab` (inside 3-D builder 2-D blend helper when `farg4<=0.5`), **`0x15619cee0`** at `0x145015eef` after modes 1/2. Tables `0x146ba9f80`/`0x146ba9fb8`/`0x146ba9eb0` (layout byte tables, sector pair → output channel pair) and `0x146ba9fe0` (static 2-D speaker vectors) read by `0x145016410`/`0x145010c50`. Listener azimuth/elevation **`0x144fda660`** (readable): `rel = emitter doubles [arg2+0x18,0x20,0x28] − listener [arg1+0x78,0x80,0x88]`; listener rows at `+0x3c..44` right, `+0x48..50` up, `+0x54..5c` forward; `dA=rel·right`, `dB=rel·up`, `dC=rel·forward`, `|rel|=sqrt(dA²+dB²+dC²)`; azimuth `atan2(dA,dC)` approx: `dC==0` → ±pi/2; `t=dA/dC`; `|t|<1` → `t/(0.28t²+1)` + ±pi quadrant correction; `|t|>=1` → `±pi/2 − t/(t²+0.28)` + correction; elevation `u=clamp(dB/|rel|,−1,1)`, `e = sign(u)·((((((84.3146591|u|−242.719955)|u|+262.813049)|u|−131.11235)|u|+29.6615391)|u|−1.45183837)|u|+0.0328437015)` (engine degree-6 polynomial; at u=1 returns 1.53795 rad, not pi/2; keep as is); `0x14509e5f0` at `0x14509e6e6` multiplies by 57.2957764 and sends params 2/3 when `[rbx+0x48]` bits 2/4 set.
- **(b) Two channels to six or eight — PROVEN for all three Anno 117 panning types (`live+0x164 & 7`).** Dispatcher **`0x145015da0`** (`GetSpeakerVolumes2DPan`, 1636 B): channel config word low byte = channel count, bits 8..11 type (`0x100` standard, `0x200` ambisonic, `0x300` object), bits 12+ mask (`0x3` stereo, `0x7` 3.0, `0x603` quad, `0x607` 5.1, `0x633` 6.1, `0x637` 7.1, `0x8000` LFE); strips LFE bit (`0x145015e26..`); parity fix `if (((mask>>9)^(mask>>4))&1){mask=(mask&~0x30)|0x600}` is NOT in the dispatcher: it sits in type 1 `0x14501961f..62f`, type 2 `0x14501a308..316`, steering `0x145010c85..ca2`; mode 0 or normalized **output** channels == 1 (mono output; old docs line 1636 said input — WRONG, job 60 line 2985 right) → **`0x145018830`** (`0x145015f48`); mode 1 → **`0x145019190`** (`0x145015ea0`); mode 2 → **`0x14501a2d0`** (`0x145015ed8`); after modes 1/2 protected `0x15619cee0` at `0x145015eef` (effect on >2 outputs UNKNOWN); graph output type 0x300 → identity. Direct path `0x145018830`: mono input + output 3.0 (`outMask&0x7000==0x7000`) → `FL=FR=√((1−s)·0.5)`, `FC=√s`; any other output >1 with mono input (incl. 5.1/6.1/7.1) → `FL=FR=0.707106769`, all other columns 0; stereo input (non-mono) → `0x14500fdd0` table rows. Matrix rows = input channels, row stride `align8(outChannels)` floats; columns = output speakers without LFE (5.1: FL,FR,FC,SL,SR; 6.1: FL,FR,BL,BR,SL,SR; 7.1: FL,FR,FC,BL,BR,SL,SR). Output remap tables shared by types 0/1: `0x1453af850` stereo, `0x1453af800` centre, `0x1453af8e0` 3.0, `0x1453af9c0` quad, `0x1453afae0` 5.1, `0x1453afc50` 6.1, `0x1453afe00` 7.1.
  - **Type 0 direct (`0x145018830` → `0x14500fdd0`):** non-mono input copies table rows per raw input speaker bit into output columns; two channels (bits 0,1) → **FL=L_in, FR=R_in, all other outputs 0** for 5.1/6.1/7.1 (rows r0=(1,0..), r1=(0,1,..)); no pan/spread, unity.
  - **Type 1 balance/fade (`0x145019190`, non-mono branch `0x1450195ee`):** `v1=p=clamp((panX+1)·0.5,0,1)`, `v2=q=clamp((panY+1)·0.5,0,1)`, `v3=clamp((panZ+1)·0.5,0,1)`; branch chosen by **input** layout mask (`[rbp+0E0h]` = normalised input mask after parity fix; parity fix is at `0x14501961f..62f` in type 1, not in dispatcher); **WRONG in 117 exe report:** the reason given `ebx` at `0x1450192aa` is normalised **outCfg**, not inCfg; `r10d` is input mask. Matrix rows = input channels, columns = union speakers (in|out), then `M[row][col] *= gain[col]`, all entries `*= sqrt(inputChannels)` (`sqrtps` `0x145019f11..f21`/`0x14501a130`, label fixed from old note "sqrt(outChannels)"), then union→output remap `0x14501c8d0` by output mask `(outCfg>>12)&0x737`. For **stereo input (mask 3), corrected whole formulas (refute 2026-12-31; primary's "front pair only" WRONG — union-mask branch tests at `0x1450199f3..a26` pick helper by union `U=3|outMask`, not by input mask):**
    - output stereo `0x3` (U=3; default `0x145019a28..a45`): `M=diag(sqrt(1−p),sqrt(p))`, ×√2 → `L_out=√(2(1−p))·L_in`, `R_out=√(2p)·R_in`; panX=0 both 1.0, panX=−1 FL=√2.
    - output quad `0x603` (branch `0x145019a4a`): helper `0x14501da00(p,q,g,0x603)` → `g0=√((1−p)q)`, `g1=√(pq)`, `g2=√((1−q)(1−p))`, `g3=√((1−q)p)`; ×√2; output columns FL,FR,SL,SR: `FL=L√(2(1−p)q)`, `FR=R√(2pq)`, `SL=L√(2(1−q)(1−p))`, `SR=R√(2(1−q)p)`.
    - output 5.0/5.1 `0x607` (branch `0x145019a4a`): helper `0x14501da00(p,q,g,0x607)` (bit2 set → `g2=0`) → `FL=L√(2(1−p)q)`, `FR=R√(2pq)`, `FC=0`, `SL=L√(2(1−q)(1−p))`, `SR=R√(2(1−q)p)` (columns FL,FR,FC,SL,SR; surrounds get real energy).
    - output 6.1 `0x633` (branch `0x145019a7e`): helper `0x14501db60(p,q,g,0x633)` (bit2 clear): `t1=max((4q−1)/3,0)`, `t2=max((3−4q)/3,0)`, `t3=1−t1−t2`; `g0=√((1−p)t1)`, `g1=√(p t1)`, `g2=√((1−p)t2)`, `g3=√(p t2)`, `g4=√((1−p)t3)`, `g5=√(p t3)`; ×√2; columns FL,FR,BL,BR,SL,SR: `FL=L√(2(1−p)t1)`, `FR=R√(2p t1)`, `BL=L√(2(1−p)t2)`, `BR=R√(2p t2)`, `SL=L√(2(1−p)t3)`, `SR=R√(2p t3)`.
    - output 7.1 `0x637` (branch `0x145019a7e`): helper `0x14501db60(p,q,g,0x637)` (bit2 set → `g2=0`): `t1,t2,t3` as above; `g0=√((1−p)t1)`, `g1=√(p t1)`, `g3=√((1−p)t2)`, `g4=√(p t2)`, `g5=√((1−p)t3)`, `g6=√(p t3)`; ×√2; columns FL,FR,FC,BL,BR,SL,SR: `FL=L√(2(1−p)t1)`, `FR=R√(2p t1)`, `FC=0`, `BL=L√(2(1−p)t2)`, `BR=R√(2p t2)`, `SL=L√(2(1−p)t3)`, `SR=R√(2p t3)`.
    - General multi-channel type 1 (input >1 ch, e.g. 5.1/6.1/7.1 input): `0x1450195ee` union matrix branch by input mask, helpers `0x14501da90` (5.1 input: `v2>=0.5 ? lo=v2·0.8, hi=0.8 : lo=v2·1.2, hi=1`; `t1=1−(hi−lo)`; `g0=√((2−2v1)/3·t1)`, `g1=√(2v1/3·t1)`, `g2=√(t1/3)`, `g3=√((1−v1)(hi−lo))`, `g4=√((hi−lo)v1)`), `0x14501dc60` (7.1 input: `t1=max(v2·1.14285719−0.142857149,0)`, `t2=0.666666687(1−v1)`, `g0=√(t1·t2)`, `g1=√(max(0.666666627−t2,0)·t1)`, `g2=√(t1/3)`, `t3=max(1−v2·1.42857146,0)`, `g3=√(t3(1−v1))`, `g4=√(t3·v1)`, `t4=1−(t3+t1)`, `g5=√(t4(1−v1))`, `g6=√(t4·v1)`), and `0x14501da00`/`0x14501db60` for 4/6/5/7 union widths; gain per column, ×√inputChannels, then `0x14501c8d0` remaps union bits to output columns using the same type-0 tables.
  - **Type 2 steering (`0x14501a2d0` → `0x14501c2e0` → `0x145010c50` → `0x145011520` → `0x145014b50`):** input vectors from static table `0x146ba9fe0` (12 B = 3 floats/bit): bit0 L=(-1,1,0), bit1 R=(1,1,0), bit2 C=(0,1,0), bit3 LFE=(0,0,0), bit4 Ls=(-1,-1,0), bit5 Rs=(1,-1,0), bit6/7 (0,0,0), bit8 (0,-1,0), bit9 SL=(-1,0,0), bit10 SR=(1,0,0) (bits 11..17 also in table as ±1 cube directions); shift `dst[c]=clamp(src[c]+(|src[c]|+1)·pan[c],−1,1)` (`0x14501c2e0`); for stereo input at panX: `L'=(clamp(−1+2·panX), clamp(1+2·panY), clamp(panZ))`, `R'=(clamp(1+2·panX), ...)`. `0x145010c50` (2249 B; `0x145010e46 call 0x145011520`; `0x145010fe8 call 0x145014b50` table `0x1453b0458`): standard branch `(outMask&0xff9c0)==0`; builds output speaker vectors from `0x146ba9fe0` for set bits of `outMask&0xffff7`; **flags corrected by refute:** `flag[0]=(outMask&4)!=0`, `flag[1]=(outMask&0x210)==0x210` → stereo [0], 3.0 [1], quad [0,0], 5.1 [1,0], **6.1 [0,1]** (0x633&0x210=0x210), 7.1 [1,1]; appends `(0,-1,0)` (RC) one column if `flag[0] && (outMask&0x210)!=0`, and **one** `(0,0,0)` zero vector if `flag[1]` (12 bytes, not two) → columns: stereo 2, 3.0 3, quad 4, 5.1 6, 6.1 6, 7.1 **9** (not 10); `nComp = outCh<=1 ? 0 : 1 + ((outMask&0x210)!=0) + ((outMask&0xff9c0)!=0)` (2 for 5.1/6.1/7.1, x then y); weight matrix `0x145011520` (418 B): fills `W[row][j]=1`, per component multiplies `weight(flag[k], t=vec[row][k], s=spkVec[j][k])`: flag 0 linear `w=0.5·(1+s·t)`; flag 1 nonlinear: `t>=0`: `w=(s>=0)?(2s−1)(t−0.5)+0.5:0`; `t<0`: `w=(s<=0)?(2s+1)(t+0.5)+0.5:0`; **fold only for layouts with centre bit 2 and `(outMask&0x210)!=0` → 5.1 (0x607) and 7.1 (0x637); 6.1 (0x633) has no centre bit and skips fold to direct copy** (`0x145010e65` test raw 0x4000; `0x145010e76 je 0x145010ff2`); fold call `0x145014b50(nIn,nVec,W,arg4=outCh,limit=outCh==7?9:6,table=0x1453b0458,0,rawOutCh,vol)` processes records while next `inIdx+outCh < limit`: true source column = `outCh+inIdx` (appended virtual columns). Records first 8: `(0→3,.5) (0→4,.5) (1→5,.5) (1→6,.5) (2→0,0) (0→0,0) (0→0,1) (1→1,1)` → **5.1 (arg4=5): records 0,1 → `SL+=0.5·W[RC]`, `SR+=0.5·W[RC]`; 7.1 (arg4=7): records 0..3 → `BL+=0.5·W[RC]`, `BR+=0.5·W[RC]`, `SL+=0.5·W[zero]=0`, `SR+=0.5·W[zero]=0`** (fold proven, not UNKNOWN); **centre-spread blend BEFORE sqrt** (`0x14501a41a..5aa`): if `(outMask&4)!=0 && (outMask&3)!=0 && spread<1`: per row `FL+=FC·(1−spread)·0.5`, `FR+=FC·(1−spread)·0.5`, `FC*=spread`; then `sqrt` every entry of the first count rows (`0x14501a5b4..626`). Deterministic stereo→5.0 (0x607, pan 0, spread 1): L row `W=[1,0,0,0.5,0,0]`, R row `[0,1,0,0,0.5,0]`, RC=0 fold adds 0 → after sqrt `FL=L, FR=R, SL=0.7071L, SR=0.7071R, FC=0`; stereo→7.1 pan 0, spread 1: L row `[1,0,0,0,0,0,0,0,0]` → `FL=L` only, R row → `FR=R` only. Extra-bit branch `(outMask&0xff9c0)!=0` (`0x145010fb7`): 27-vector cube table `0x146baa0c0` = all {-1,0,1}³ directions incl `(0,0,0)`, 3 passes via `0x145014b50` with tables `0x1453b04a0/570/640/6e0` and `0x1453b0770/810/8e0/990/a60`, not expanded (UNKNOWN). Stereo input→stereo output verified pan 0 identity; panX=+1 both rows `(0,1)`.
- **(c) Shipped 117 files:** no speaker angles/positions, no speaker-layout/mask table and no 2→6/8 mix table in shipped data (`soundbanksinfo.json/.xml`, per-bank metadata, `platforminfo.*`, `plugininfo.*`, Init bank `.bnk/.json/.xml/.txt`, `audio_generated.xml`, `templates.xml`, `properties*.xml`, `enginesettings/*.xml`; 87 JSON keys, keyword scans 0 `ChannelConfig`/`SpeakerAngle`/`MainMix`/`MixConfiguration`); audio sources are 1-, 2- and 4-channel only (loose 69,043 audio + embedded 44,060 audio = 113,103 payloads; 6/8-channel 0); 4-channel files are Ambisonic-looking ambience/thunder beds (157 files, `...Ambx.wav`, container `env_wea_thun_ambix`, bus `BUILDINGS_AMBX` 4130299179) but no explicit mask/order field in files (INFERRED first-order AmbiX); events `wwe_surround`/`wwe_stereo` are empty (0 actions). Details in addendum below.

#### Anno 117 evidence rows (address/bytes below `0x1478ed000` · what code does · viewer use/finder)

| Address / bytes | What code does | Viewer use / finder |
|---|---|---|
| `0x144fd91c0` / `0x144fd8a50` (442 instr; calls `0x145016410` `0x144fd8ba8/8d2f/8dca`, `0x145015da0` `0x144fd8e7a`) | Per-connection matrix fill: `conn+0x6c != 0` → 3-D builder, else 2-D wrapper; when `f[conn+0x68]<1` blends `0x145015da0` result by share | placed vs 2-D choice; finder calls/test |
| `0x145016410` (8746 B; `0x1450165d2 call 0x145015770`; `0x145016f51/0x14501770c/0x14501774a call 0x14500f670`; `0x145016d62` output-mask-3 & rule==1 branch; `0x1450177ab..87e` scale `1/inCh/s_134`; `0x1450178b6 sqrt`; `0x1450173e4 call 0x15619a040`; `0x14501d7ab call 0x156195af0`) | 3-D matrix builder: sector split per output channel, rule==1 stereo branch, weight, `1/(inCh·K)`, sqrt; K from protected ray table when farg3>0 | placed >2 speakers (not built); finder calls/constants |
| `0x14500f670` (241 B; `0x14500f6d8` products; `0x14500f726` eps 1.1920929e-7 `0x14632375c`; stores `0x14500f741/751/760`) | Two-neighbour sector split: first sector of `arg1` (arg2 entries 16 B `{a0,a1,a2,a3}`) with `x·a0+z·a1>=0` and `x·a2+z·a3>=0`; `p=x·a0+z·a1+eps`, `q=x·a2+z·a3+eps`; adds `w·p²/(p²+q²)` to output channel `b[v1+arg5]`, `w·q²/(p²+q²)` to `b[v1+1+arg5]` | placed split formula; finder eps/calls |
| `0x145015770` (163 B; compare `0x1450157b3/7b8`; `0x1450157e4 call 0x156198bc0`) | Layout-record cache lookup on speaker-info (`arg1+8` count, `q[arg1]` 16-B entries `{config word, key, record ptr}`); miss for typed config calls protected `0x156198bc0` | angles source BLOCKED/NOT FOUND; finder call |
| `0x156198bc0` (call target `0x1450157e4`, ≥ `0x1478ed000`) / `0x15619a040` (call target `0x1450173e4`) / `0x156195af0` (call target `0x14501d7ab`) / `0x15619cee0` (call target `0x145015eef`) | Bodies NOT read (protected ≥ `0x1478ed000`): layout-record creator (speaker angles/sectors), ray table/K, 2-D blend helper call, post-modes-1/2 call | BLOCKED / UNKNOWN / NOT FOUND; last readable address is the call site named |
| `0x145015da0` (1636 B; calls `0x145018830` `0x145015f48`, `0x145019190` `0x145015ea0`, `0x14501a2d0` `0x145015ed8`, `0x15619cee0` `0x145015eef`) | `GetSpeakerVolumes2DPan` dispatcher: strips LFE bit, parity fix, selects type 0/1/2 or 1-channel input → type 0, output type 0x300 identity; matrix normalization | >2-speaker 2-D panning; finder masks/calls |
| `0x145018830` (90 instr) / `0x14500fdd0` (1762 B; tables `0x1453af850` `0x14500ffec`, `0x1453afe00` `0x145010186`, `0x1453af9c0`, `0x1453af8e0`, `0x1453af800`) | Type 0 direct: mono constants; non-mono speaker-bit → output table rows; LFE passthrough | type 0; finder table refs |
| `0x145019190` (1023 instr; `0x1450192af` input-type check; `0x1450195ee` non-mono; `0x145019a3a/40`; `0x145019f21`/`0x14501a130` sqrtps; `0x14501a274 call 0x14501c8d0`) | Type 1 balance/fade: mono branch and non-mono branch (union mask matrix, input-layout gains, `×sqrt(nIn)`, union→output remap by output mask) | type 1; finder calls/constants |
| `0x14501c8d0` (2701 B; tables `0x1453afae0`/`c50`/`e00`/...) | Union-speaker → output-speaker remap matrix multiply | type 1 remap; finder table refs |
| `0x14501da90` (5.1 input gain) / `0x14501dc60` (7.1 input gain) / `0x14501da00` (quad) / `0x14501db60` (6.1) | Input-layout gain vectors for type 1 (formulas; quad/6.1 not expanded) | type 1 multi-channel input; finder constants |
| `0x14501a2d0` (231 instr; `0x14501a385` table `0x146ba9fe0`; `0x14501a3dc call 0x14501c2e0`; `0x14501a40d call 0x145010c50`; `0x14501a41a..5aa` blend BEFORE sqrt; `0x14501a5b4..626` sqrt) | Type 2 steering: input vectors, shift, output weight matrix, centre spread blend before sqrt | type 2; finder calls/table |
| `0x144fda660` (readable; caller `0x14509e5f0` at `0x14509e6e6`) | Listener azimuth/elevation: relative position in listener right/up/forward rows, fast atan2 + degree-6 elevation polynomial (formula in (a)) | placed direction; finder call/coefficients |
| `0x14501c2e0` (213 instr; numbers 1, −1) | Vector shift `clamp(src+(|src|+1)·pan,−1,1)` | type 2 vectors; finder constants |
| `0x145010c50` (2249 B; `0x145010cda cmp 0xff9c0`; flags `0x145010ce3..cff`; `0x145010d8c..daf` append RC + one zero vector; `0x145010e65` centre-bit test; `0x145010e46 call 0x145011520`; `0x145010fe8 call 0x145014b50` arg4=outCh limit 9/6 table `0x1453b0458`; tables `0x146ba9fe0`/`0x146baa0c0`) | Steering weight matrix: speaker vectors, flags, append virtual columns, simple/extra branch, centre fold only for 5.1/7.1 (6.1 direct copy) via record accumulator | type 2 weights; finder calls/tables |
| `0x145011520` (418 B; `0x1450115d0..66a`) | Weight function: `W=1` then per component × linear `0.5(1+s·t)` or nonlinear piecewise formula | type 2 weights; finder constants 0.5/1 |
| `0x145014b50` (123 instr) | Record-driven matrix accumulator `dst[out]+=src[in]·weight`; records 12 B `{inIdx,outIdx,weight}` from `0x1453b0458`; with arg4=outCh loop stop next inIdx+outCh<limit gives 5.1 SL/SR += .5·RC, 7.1 BL/BR += .5·RC | centre fold proven; finder call sites |
| `0x146ba9fe0` (static, 12 B/bit) / `0x146ba9f80` / `0x146ba9eb0` (layout byte tables) | 2-D speaker vectors (L,R,C,LFE,Ls,Rs,SL,SR,...); sector pair → output channel pair | type 2/placed tables; finder addresses |
| `0x14632375c` (1.1920929e-7), `0x146323af0` (0.5), `0x146323cb0` (1), `0x146323ba8` (0.707106769), `0x146323be0` (0.8), `0x146323d38` (1.2), `0x1453b0d58..d6c` (1/7-family), `0x146323a28` (0.333333343) | Constants for formulas above | finder constants |

#### Anno 117 formulas whole

1. **Placed sector split (`0x14500f670`):** for output channel c, input direction `(x,z)` (listener frame), sector list of `n` entries `{a0,a1,a2,a3}` (16 B each), weight `w`: find first entry with `x·a0+z·a1 >= 0` and `x·a2+z·a3 >= 0`; `p=x·a0+z·a1+1.1920929e-7`, `q=x·a2+z·a3+1.1920929e-7`; `shareA=w·p²/(p²+q²)`, `shareB=w·q²/(p²+q²)`; `dst[chA]+=shareA`, `dst[chB]+=shareB`, `chA=b[v1+arg5]`, `chB=b[v1+1+arg5]` (layout byte table). Shares sum to w. Angles `(a0..a3)` from `0x145015770` cache → protected `0x156198bc0` → NOT FOUND.
2. **Placed 3-D final (`0x145016410`):** per channel weighted by `max(farg3,0)·0.5·max(farg3,0)+0.5` (spread/focus); stereo branch `0x145016d62` ONLY if output mask == 3 and `i[arg10+0x30] == 1` (rule 1 = headphones): `f=0.5x+0.707106769−0.207106769x²`, L+=max(1−f²,0), R+=f²; with rule 0 speakers stereo goes through sector/ray path (angles protected/NOT FOUND); `K = s_134 = i[rayTable+8]` from protected `0x15619a040`/cache when `farg3>0` (`0x1450173e4`), `s_134=1` only when `farg3<=0`; after loops each entry `M[c][s] = sqrt(acc[c][s]/(inChannels·K))` (`1/u8(v300)/float(s_134)` `0x1450177ab..87e`, sqrt `0x1450178b6`); caller blends `share·M3D+(1−share)·M2D` with `share=f[conn+0x68]` (`0x144fd8ef0..144fd9155`).
3. **Type 0 (`0x14500fdd0`):** table rows by raw input speaker bit (bit 3 LFE zero) into output set-bit columns; stereo input (bits 0,1) → FL=1, FR=1 (unit vectors rows `(1,0..)`, `(0,1,..)`), all other outputs 0. Mono input + >1 outputs: 3.0 mask `0x7000` → `FL=FR=√((1−s)·0.5)`, `FC=√s`; other output >1 → `FL=FR=0.707106769`, rest 0.
4. **Type 1 stereo→outputs (`0x145019190`, corrected by refute; `p=v1=clamp((panX+1)/2,0,1)`, `q=v2=clamp((panY+1)/2,0,1)`; `×√2 = √inputChannels`):**
   - stereo out `0x3`: `L_out=√(2(1−p))·L_in`, `R_out=√(2p)·R_in`; panX=0 both 1.0, panX=−1 FL=√2, FR=0.
   - quad `0x603`: `FL=L√(2(1−p)q)`, `FR=R√(2pq)`, `SL=L√(2(1−q)(1−p))`, `SR=R√(2(1−q)p)`.
   - 5.1 `0x607`: `FL=L√(2(1−p)q)`, `FR=R√(2pq)`, `FC=0`, `SL=L√(2(1−q)(1−p))`, `SR=R√(2(1−q)p)` (helper `0x14501da00(p,q,g,0x607)`).
   - 6.1 `0x633`: `t1=max((4q−1)/3,0)`, `t2=max((3−4q)/3,0)`, `t3=1−t1−t2`; `FL=L√(2(1−p)t1)`, `FR=R√(2p t1)`, `BL=L√(2(1−p)t2)`, `BR=R√(2p t2)`, `SL=L√(2(1−p)t3)`, `SR=R√(2p t3)` (helper `0x14501db60(...,0x633)`).
   - 7.1 `0x637`: same `t1,t2,t3`; `FL=L√(2(1−p)t1)`, `FR=R√(2p t1)`, `FC=0`, `BL=L√(2(1−p)t2)`, `BR=R√(2p t2)`, `SL=L√(2(1−p)t3)`, `SR=R√(2p t3)` (helper `0x14501db60(...,0x637)`).
   - Truth: primary's "only front pair" WRONG; surrounds get real energy unless `q` makes a `t`/factor 0 (e.g. panY centered q=0.5 gives 5.1 SL/SR with √(2·0.5·0.5)=0.7071). Input 5.1/7.1 helper formulas as in (b).
5. **Type 2 (`0x14501a2d0`→`0x145010c50`/`0x145011520`→`0x145014b50`):** vectors from `0x146ba9fe0`; shift `clamp(s+(|s|+1)·pan,−1,1)`; weight per component: flag 0 `0.5(1+s·t)`; flag 1 nonlinear piecewise (above); product over components; flags/appended columns as in (b): 5.1 (6 cols) and 7.1 (9 cols) centre fold through `0x145014b50` table `0x1453b0458` with `arg4=outCh`, limit 6/9, source column `outCh+inIdx`: 5.1 `SL/SR += 0.5·W[RC]`; 7.1 `BL/BR += 0.5·W[RC]`, `SL/SR += 0.5·W[zero]=0`; 6.1 (no centre) direct copy; **centre-spread blend BEFORE sqrt**: if `(outMask&4)!=0 && (outMask&3)!=0 && spread<1`: `FL+=FC(1−spread)·0.5`, `FR+=FC(1−spread)·0.5`, `FC*=spread`; then `sqrt` of first count rows (`0x14501a5b4..626`). Deterministic stereo→5.0 pan(0,0), spread 1: L row `[1,0,0,0.5,0,0]`, R row `[0,1,0,0,0.5,0]`, after sqrt `FL=L, FR=R, SL=0.7071L, SR=0.7071R, FC=0`; stereo→7.1 pan 0: `FL=L` only / `FR=R` only.
6. **Channel masks:** stereo `0x3`, 3.0 `0x7`, quad `0x603`, 5.1 `0x607`, 6.1 `0x633`, 7.1 `0x637`; LFE `0x8000` stripped in `0x145015da0` (`0x145015e26..`), direct path condition = mode 0 or normalized **output** count 1 (not input); parity fix `((mask>>9)^(mask>>4))&1 → (mask&~0x30)|0x600` sits in type 1 `0x14501961f..62f`, type 2 `0x14501a308..316`, steering `0x145010c85..ca2`.

#### Anno 117 shipped-files addendum (ship report `job265_117_ship`, read 2026-12-31)

- **Metadata (PROVEN):** `soundbanksinfo.json` SchemaVersion 16, SoundBankVersion 172, Wwise Generator `2025.1.11.9262`, project `Tools/WwiseSoundSolution/A8`; 18 `<SoundBank>` entries (Init 1355168291, BNK_NONPREPARED 1412296107, 4 banks × 4 languages); union 87 JSON keys, none channel/speaker/layout/mix (`ChannelConfig`, `SpeakerAngle`, `MainMix`, `MixConfiguration` = 0 everywhere in metadata/XML/audio_generated/templates/properties/assets/enginesettings; `Speaker`/`Surround`/`Quad`/`Binaural` hits only event/media names e.g. `Speaker__scribe__Subtitle`, `wwe_surround`, `quadriga_*`). Init `1355168291.bnk` (21,859 B, v0xac) chunks BKHD/INIT/STMG/HIRC/ENVS/PLAT, no DIDX/DATA; HIRC 170 = 114 Bus, 18 AuxBus, 11 FxShareSet, 23 FxCustom, 3 AudioDevice (`1156359885` Wwise_Motion, `2317455096` No_Output, `3859886410` System 39 B incl. id, raw 35-B payload `07 00 ae 00 0c 00 00 00 01 0c f1 63 2d 00 00 00 00 01 20 00 00 00 00 00 00 00 00 01 00 00 11 1c ca 08 00`, XML only `<PluginRef Id="147463185"/>` Mastering Suite; whether bytes encode Main Mix Configuration UNKNOWN), 1 Attenuation; no Sound/Event/Container; bus `BUILDINGS_AMBX` 4130299179 only AMBX-named bus, no AuxBusRefs/channel field; 33 AuxBusRefs (already Job 264).
- **Banks/media (PROVEN):** 19 current banks all v0xac: `1412296107` 7,556 HIRC + 970/21,425,891 DIDX/DATA = 965 RIFF Vorbis (339 mono, 626 stereo) + 5 PLUG IRs (4702318, 13000250, 917307653, 962207261, 1051291759); `2558193660` windows 23 stereo; 4 language copies of `1648518890` 10,193 mono each (40,772); 4 langs `2558193660` 23 stereo each (92); 4 langs `4028561937` 552 mono each (2,208); 4 langs `3951764496` no media; Init none. Embedded totals: **mono 43,319, stereo 741, 4-ch 0, 6-ch 0, 8-ch 0** (+5 PLUG IRs). Loose current WEMs 69,044: 69,043 RIFF/WAVE Vorbis 0xFFFF + 1 PLUG IR `media/4702318.wem` (469,136 B); channels **68,065 mono, 821 stereo, 157 four-channel, 0 six/eight** (by dir windows/media 10,004; de_de 14,774; en_us 14,775; fr_fr 14,746; zh_cn 14,744). All 157 four-channel WEMs in `windows/media` SFX 48 kHz: names THUN 51, AMB 49, WATR 16, CRWD 13, RAIN 9, ANML 4, explicit `Ambx` 2 (`154578173` `NATDVolc_VolcanoEruptionReflectionAmbx.wav`, `755553717` `NATDVolc_VolcanoEruptionFalloutAmbx.wav`), WIND 2, MUSCPerc 1, 10 unknown/orphan IDs (`1052274504, 134851055, 176377146, 264833084, 340882881, 377458022, 413189697, 656629147, 68443104, 870913319`); 13 THUN entries under container `...\env_wea_thun_ambix\...`; `BUILDINGS_AMBX` bus. INFERRED first-order AmbiX ambisonic (ACN/SN3D), no channel-mask/order/ambisonic flag stored in WEM header or metadata (UNKNOWN from shipped files; exe interprets). Total audio payloads 113,103 = 69,043 loose audio + 44,060 embedded audio, channels only 1/2/4.
- **`wwe_stereo` / `wwe_surround` (PROVEN):** audio assets `36711 wwe_stereo` (WwiseID 1428209327) and `36712 wwe_surround` (WwiseID 954016553) in `audio_generated.xml`; in `1412296107.bnk` both events HIRC type 0x04 size 12 payload `00×8` = **0 actions, no media**; 0 references in assets/templates/properties. `wwe_voice_chat_01` event 3531482906 (1 Play action target sound 299204015, Audio Input plugin 13107202, media 826186470) and `wwe_music` event 2843276012 (music bank) are separate.
- **Limits:** old/superseded archive versions not scanned; localized per-bank metadata not line-scanned; plugin blobs/STMG/System raw body not decoded; WEM payloads header-scanned only; exe side above.

### Viewer gaps (from docs subagents, read-only)

- Both games stereo-only end to end: `rust/sound/src/clip.rs` `Frame=[i16;2]` and `Clip::of` keeps first two channels of >2; `mixer.rs` `mix=vec![[0.0;2];count]`; `output.rs` `Format{channels:2}` no channel mask/extensible format; `side.rs` `Sides=[[f64;2];2]` with 1800-only constants (headphone rule chosen, rays 4 INFERRED) and no speaker-layout config.
- Anno 117: `rules_117.rs` has no `sides`/`cones`, falls back `AS_IT_IS` centre; `bank_172.rs`/shared `bank.rs::place` reads flags (`panning`, `by_place`, `around`, `path`) but 117 live node fields (pan x/y/z spread focus mode) and bank-props→live bridge not read; `ear.rs` `is_panned` bool cannot carry 117 three panning types; `library.rs` test `the_sides_are_in_the_exe` expects sides only for 1800.
- Needed for >2: N-channel Frame/Sides/mix/output (waveOut extensible + channel mask), engine panning matrix per layout (1800 `0x144a37310`/`0x144a37791` weights + tables; 117 `0x145015da0` types 0/1/2), placed path per-speaker matrix (1800 readable with default angles; 117 split readable but sector angles protected NOT FOUND), clip/channel handling per source config (0x4101/0x3102/0x8101 in 1800), own effects/choice rules labelled.

### Old-note marks placed (2026-12-31)

- `sound.md` L47 (>2 speakers not made) → confirmed viewer; engine has rules both games; see Job 265.
- `sound.md` L1533 (Side built 1800, missing 117) → confirmed; counts mix 1800/117.
- `sound.md` L1662 (`0x1450195ee` not expanded) → confirmed + expanded (input-mask branch, union matrix, √2=√inputChannels; Job 265 refute corrected stereo→5.1/6.1/7.1: surrounds spread via helpers `0x14501da00`/`0x14501db60`, NOT front-pair-only; branch reason register attribution corrected).
- `sound.md` L1685-1693 (3-D equations UNKNOWN) → readable placed parts decoded (sector split formula, stereo special, scale, sqrt; angles protected `0x156198bc0` NOT FOUND; protected targets named only as call sites).
- `sound.md` L1727-1729 (117 bank reader not located) → **WRONG**: `0x14503a0c0` found Job 60; bit gates confirmed today.
- `sound.md` L1930-1951 (viewer status / what to build / residual UNKNOWNs) → updated: `bank.rs::place`/`mixer.rs`/`side.rs` state, 117 no side, stereo-only output, three panning types, protected targets, angles status.
- `sound.md` L2662-2671 (Job 57.5 speaker rule/angles) → **WRONG/corrected**: `0x144a33670` first-sector, eps before squaring, arg2 unused, FC bit value 4; `0x144a3e120` is degree getter not source; angles built readably by `0x144a34b30` from default radians `{45,90,135}°`+`54.7°` (`0x1598a3cb0`/`0x1598ac680`/`0x1598b27d0`); `0x145e5d130` is signed radians for ambisonic upmix, not degrees/surround spread; 117 angle record from protected `0x156198bc0`.
- `sound.md` L2671 (117 "made the same way") → marked INFERRED→117 own path confirmed as far as readable; angles NOT FOUND (protected `0x156198bc0`).
- `sound.md` L3017/L3055 (mode 1 / >stereo UNKNOWN) → expanded: type 1 √2 norm confirmed and 2ch→6/8 corrected by refute (helpers spread to surrounds); types 0/1/2 decoded; type 2 flags/append (7.1 9 cols)/fold proven (5.1 SL/SR += .5·RC, 7.1 BL/BR += .5·RC; 6.1 skips fold), blend before sqrt; protected `0x15619cee0` call; 27-vector extra-bit passes UNKNOWN.
- `sound.md` L3084/L3086 (ray count/rule gap) → protected `0x15619a040` call at `0x1450173e4`; `0x156198bc0` angle record; 117 rule 0 INFERRED.
- `sound.md` L3107 (Job 60 leftovers) → partly closed (types 0/1/2 2ch→5.1/6.1/7.1, sector split formulas); fold rest/exotic branches/protected UNKNOWN.
- `sound.md` L1636 dispatcher word (input vs output mono) → corrected; L3013-3016 sqrt(outChannels) label → corrected to sqrt(inputChannels) (numeric stereo stands); L1662/L3055 front-pair claim → corrected by Job 265 refute (type 1 stereo→surround spreads through helpers `0x14501da00`/`0x14501db60`).
- `sound.md` L4612/L4625 (Job 244 `0x144a33f50`/`0x144a37791` UNKNOWN) → decoded 2ch→5.1/7.1 path; `0x144a33f50` only mode-0/mono-output downmix at `0x144a38079` (WRONG lead as 2ch→6/8); `0x144a359f0` ambisonic path still UNKNOWN.

### Counts

- **PROVEN (updated after 117 refute):** 117 type 1 stereo→5.1/6.1/7.1 corrected (surround spread through `0x14501da00`/`0x14501db60`, not front-pair-only), parity fix located per type, dispatch mode 0 or output mono, type 2 flags/append (7.1 9 cols)/fold closed (5.1 SL/SR += .5·RC, 7.1 BL/BR += .5·RC)/blend before sqrt/sqrt(inputChannels), row scale `1/u8(v300)/s_134` with K from protected `0x15619a040` when farg3>0 (s_134=1 only farg3<=0), listener azimuth/elevation `0x144fda660` formula, protected call `0x156195af0` at `0x14501d7ab`. 1800: `0x144a38110` composition, `0x144a33670` formula (eps before squaring, first sector, descriptors), default angles readable `0x1598a3cb0`/`0x1598ac680`/`0x1598b27d0`/`0x1598a6930` and rule 0 via ctor `0x1598a8220`, layout builder chain `0x144a36a20`→`0x1598a91d0`→`0x144a35570`→`0x144a34b30`/`0x144a35280`, `0x144a3e120` getter, K formula default K=8 mono/K=4 stereo, 2ch→5.1/7.1 weights/tables `0x144a3c4b0`/`0x144a3c620`/`0x144a3ae00`/`0x144a3c720`/`0x144a33f50` mode-0 role, descriptor/tables, shipped media channel configs and counts, no shipped angles/upmix table. 117: placed chain `0x144fd91c0`→`0x144fd8a50`→`0x145016410`, sector split `0x14500f670` formula, cache `0x145015770`→protected call at `0x1450157e4`, rule==1 stereo branch only, scale `1/inCh/s_134` and sqrt, dispatcher `0x145015da0` masks (mode 0 or output mono), types 0/1/2 2ch→5.1/6.1/7.1 corrected formulas and helpers `0x14501da00`/`0x14501db60`/`0x14501da90`/`0x14501dc60`, weight function `0x145011520`, fold accumulator `0x145014b50` with arg4=outCh (5.1/7.1 proven; 6.1 direct), blend before sqrt, listener azimuth/elevation `0x144fda660`.
- **INFERRED:** 1800 `0x144a34b30` block-to-speaker pairing not expanded; 1800 6.1/quad/3.0 2ch branches partly (tables known, 5-output weight `0x1598a7860` not expanded); Wwise enum names; 117 rule 0 path; 117 `0x156198bc0` record same shape as 1800 arcs (consumer shape only).
- **UNKNOWN/BLOCKED:** 1800 `0x144a359f0` ambisonic equations, `0x144a3955d` other output layouts, `0x144a34b30` unrolled middle, 6.1/quad/3.0 2ch branch details, `0x144a3c720` used only other-input branches; 117 protected bodies at/above `0x1478ed000` named as call targets only (`0x156198bc0` at `0x1450157e4` angles → NOT FOUND; `0x15619a040` ray table call `0x1450173e4`; `0x156195af0` call `0x14501d7ab`; `0x15619cee0` call `0x145015eef`), exotic 3-D branches (ambisonic input 0x14501660e, extra-bit masks 0xff9c0, object 0x300), `0x145015b20`/`0x145012250`/`0x14501d360` internals, full `0x14501a640` ambisonic formula, `conn+0x58..0x70` semantic names (offsets proven), 27-vector extra-bit passes (`0x146baa0c0` cube directions; tables `0x1453b04a0/570/640/6e0`/`0x1453b0770/810/8e0/990/a60`), heights beyond 7.1 (`0x2d637`).
- **NOT FOUND:** 117 placed-sound speaker angles below `0x1478ed000` (only protected `0x156198bc0` produces the layout record; stop there); 1800 shipped speaker-angle list / surround mix table (none shipped; angles are exe immediates); 117 shipped speaker angles/positions or upmix table (none in shipped data; sources only 1/2/4 channel, no 6/8-channel media; `wwe_surround`/`wwe_stereo` empty events).
- **Not read:** any Anno 117 byte at/above `0x1478ed000` (protected bodies not read; only call targets/last readable addresses cited); no game/viewer run; 1800 refute overruled exe on angles (parent re-read bytes/short); 1800 exe report stopped at 0x1598abac0 as "protected" — 1800 has no such read boundary and refute/own read the default-angle code there.



## Job 271 — Anno 1800: Delay 0x6A, Parametric EQ 0x69, RoomVerb 0x76 — what they calculate (subagents ship/exe/docs/refute + parent own; merged 2026-12-31)

Scope: Anno 1800 only, installed `Anno1800.exe` (`about`/`short`/`code`/`bytes`/`callers`/`refs`/`slots`/`pattern`), shipped sound banks/metadata via `files` and `job271_ship`; viewer `rust/sound` read-only. No game/viewer run. **Anno 117 boundary:** addresses at or above `0x1478ed000` are NOT READ — nobody reads there, no subagent either, not with code, short, callers or any byte search; where a trail leads there write NOT FOUND and stop. In particular Anno 117's RoomVerb lies where nobody reads (NOT USED); 1800's plugin code is in plain `.text`/`.xtext` below the 117 line. Source reports `job271_{ship,exe,docs,refute}` and parent own.

**Read again by parent today (2026-12-31) with `slots`/`bytes`:** plugin table entry `0x6A` at `0x145e5c8b8` is `{type=3, id=0x6A, create=0x1449a9550, params=0x1449a95a0}` (bytes `03 00… 6a 00… 50 95 9a 44 01 00 00 00 a0 95 9a 44 01 00 00 00`), `0x1449a9550` jmps `0x1597767b0`; plugin vtables and embedded subobject vtables read via `slots`: Delay `0x144f6fb30` (9 slots: 0 dtor `0x1449a9500→0x1597757f0`, 1 Term `0x1449a9750→0x15977a690`, 2 Reset `0x1449a9730→0x15977a5a0`, 3 `0x14499f160`, 4 `0x1400783c0`, 5 `0x140068c00`, 6 Init `0x1449a9680→0x15977a2f0`, 7 Process `0x1449a95d0`, 8 destroy `0x1409dbe00`), embedded subobject vtable `0x144f6fb60` (slots 0 `0x1449a9680`, 1 `0x1449a95d0`, 2 `0x1409dbe00`), param vtable `0x144f6fb78` (slot1 SetParam `0x1449a9840`, 2 clone `0x1449a97b0→0x15977cbd0`, 3 defaults `0x1449a9800`, 5 raw-copy `0x1449a99a0→0x15977cca0`); PEQ plugin `0x144f72530` (9 slots: 0 `0x1449d6c70`, 1 `0x1449d7bc0`, 2 `0x1449d7b70`, 3 `0x14499f160`, 4 `0x1400783c0`, 5 `0x140068c00`, 6 Init `0x1449d79d0`, 7 Process `0x1449d7150`, 8 `0x1409dbe00`), subobject `0x144f72560`, param `0x144f72578` (SetParam `0x1449d7db0`, clone `0x1449d7c80`, defaults `0x1449d7d30`, raw `0x1449d7f20→0x1597e0590`); RoomVerb plugin `0x144f79538` (9 slots: 0 `0x1449d9d60→0x1597e0a30`, 1 `0x1449e30d0→0x1597e50d0`, 2 Reset `0x1449e2520`, 3/4/5 stubs, 6 Init `0x1449db920`, 7 Process `0x1449db620`, 8 `0x1409dbe00`), subobject `0x144f79568`, param `0x144f795a0` (SetParam `0x1449e38f0`, clone `0x1449e3680→0x1597e9740`, defaults `0x1449e3790`, raw `0x1449e40b0→0x1597e9dd0`). **Refute correction:** refute's "vtable 0x144f72560/0x144f79568/0x144f6fb60 = Audio Input/unassigned/Delay missing" saw only the embedded subobject vtables; the real plugin vtables are `+0..+0x40` before them and the built-in table entries bind Delay 0x6A/PEQ 0x69/RoomVerb 0x76 cleanly. `0x144f6fb60` is **Delay's** subobject, not Audio Input. `RegisterPlugin 0x159a49321` and `ApplyGain@AkMixer 0x159a46ab2` are mangled ASCII **symbol-name strings in `.impdata`**, not code bodies (refute confirmed); `g_pAKPluginList` name string `0x159a4b8be`/`0x144f7d350`, used by game helper `0x144a45f20`, not the plugin registry. No `RoomVerb`/`ParametricEQ`/`AkDelay` source strings exist in 1800 exe, but `RoomVerb` preset names exist in `.xtext` (`0x144f79220…`); code is statically linked.

### 1. Built-in plugin table (PROVEN bytes at `0x145e5c848`, stride 0x70; field layout `u64 type=3, u64 pluginCode, create+0x10, createParams+0x18`)

| Entry | id | create | createParams |
|---|---:|---|---|
| `0x145e5c848` | `0x7F` Convolution Reverb | `0x1449a01c0` | `0x1449a38e0` |
| `0x145e5c8b8` | **`0x6A` Delay** | **`0x1449a9550`** (jmp `0x1597767b0`) | **`0x1449a95a0`** (→`0x14d5fcdc8` unread) |
| `0x145e5c928` | `0x7E` (other) | `0x1449aa110` | `0x1449aaaf0` |
| `0x145e5c998` | `0x73` Matrix Reverb | `0x1449ae380` | `0x1449b9b20` |
| `0x145e5ca18` | `0x81` Meter | `0x1449b9d70` | `0x1449bdd90` |
| `0x145e5ca88` | **`0x69` Parametric EQ** | **`0x1449d70d0`** (117 B, alloc 160 B, vtable `0x144f72530`) | **`0x1449d7cf0`** (→`0x1597df5f0`, 80 B, vtable `0x144f72578`) |
| `0x145e5caf8` | `0x6E` Peak Limiter | `0x1449d7ff0` | `0x1449d9b20` |
| `0x145e5cb68` | **`0x76` RoomVerb** | **`0x1449db4b0`** (360 B, alloc 512 B, vtable `0x144f79538`) | **`0x1449e3760`** (→`0x1597e9880`, alloc 0xC8=200 B, vtable `0x144f795a0`) |

Other plugin vtables found (neighbours): `0x144f6f0d8` Compressor-like dynamics (RMS/peak, exponential attack/release `exp(-2.2/(max(t,0.001)*fs))`, threshold/makeup; name inferred); `0x144f6f188` Convolution Reverb (strings "Plug-in media unavailable" at `0x144f6f1a0…`); `0x144f6fbd8` Guitar Distortion-like (`(100-f)*0.01` wet/dry; inferred); `0x144f70170` unassigned 3-slot effect (4×4 matrix/Hadamard-like mixing, 16 layout processors; likely Matrix Reverb or other — identity UNKNOWN); `0x144f701f0` Meter (per-channel peak dB `20log10`, RMS dB, 8-slot history); `0x144f725d8` Peak Limiter (lookahead `int(fs*f[+0x1c])`, smoothing `exp(-4.4/(fs*t))`, gain reduction). These are adjacent only, not target DSP.

### 2. DELAY — effect `0x6A` (bank plugin code 0x6A / id 6946819)

**Bank block (PROVEN shipped; layout 18 B = 4 f32 + 2 u8; field names/units INFERRED public Wwise but exe reads same offsets):**
- Shipped only object: `2180422931` `One_Tap_Quarter_Second`, FxShareSet in Init `1355168291.bnk`, on AuxBus `3197392747 FX_DELAY_EXT_CITY`, blob `9a99993e 0000a041 0000c842 00000000 01 01` = f32 `0.3, 20.0, 100.0, 0.0` + u8 `1,1`, tail 7 zero bytes. Stale init v0x84 same object/blob.
- Runtime param struct 32 B (pointer at +0, fields from +8), set by SetParam `0x1449a9840` (340 B, prop id i16 arg2, value ptr arg3):
  - prop 0 → `f[param+0x18] = f[arg3]` raw bits (no clamp; sets dirty `b[+0x1d]=1`); default `0.5` (`0x3f000000` at `0x1449a9808`); unit **seconds** (ship blob 0.3 s; range not in shipped files).
  - prop 1 → `v=clamp(f[arg3],0,100)` (`0x1449a988e..98a3`); `f[+0x08]=v*0.00999999978`; dirty `b[+0x15]=1`; default 0; unit 0..100 % → 0..1 (feedback).
  - prop 2 → `v=clamp(f[arg3],0,100)`; `f[+0x0c]=v*0.01`; dirty `b[+0x15]=1`; default 0.5; unit 0..100 % → 0..1 (wet/dry mix; 100 = full wet).
  - prop 3 → `v=clamp(f[arg3],-96.3000031,0)` (`0x1449a98f7..9903`); `f[+0x10]=powf(10, v*0.0500000007)` (`0x1449a9913`, call `0x1443fe4c0`); default 1.0 (`0x3f800000`); dB → linear (range 1.53e-5..1; constants `-96.3000031@0x144f6f0a0`, `0.00999999978@0x14550d4bc`, `0.0500000007@0x14550d530`, `10@0x14550dc94`, `100@0x14550dde8`).
  - prop 4 → `b[+0x14]=(f[arg3]!=0)`, always sets dirty `b[+0x15]=1`; default 0; bool (feedback enabled per public Wwise; label INFERRED).
  - prop 5 → `b[+0x1c]=b[arg3]; b[+0x1d]=1`; default 1; bool (ProcessLFE).
  - prop >5 → return 31 (invalid). Clone `0x15977cbd0` copies +8..+0x17 and q[+0x18], sets dirty flags 1. Raw-copy from bank blob `0x15977cca0` (1788 B) is **obfuscated/unread**; blob→field mapping above is INFERRED from Wwise layout and 117 readable twin `0x144f89ec0` (below 0x1478ed000): raw struct offsets 0,4,8,0xc,0x10,0x11 → runtime +0x18, +8*0.01, +0xc*0.01, powf(10,+0x10*0.05), bool +0x14, bool +0x1c.
- **DSP (readable; PARTLY PROVEN):**
  - Process wrapper `0x1449a95d0` (172 B): if `b[param+0x1d]` call `0x15977fb90(state=obj+8, allocator=q[obj+0x58], param+8, format.i[arg2+8])`; if ok call `0x159780810(state)` (clear all delay lines via memset `0x1443d8b60`, set `i[state+0xc]=0`); clear flag. If `b[param+0x15]` call `0x15977eb60(state, b[param+0x14], f[param+8])`; clear flag. Call **`0x1449a9be0(state, akAudioBuffer*, param+8)`** at `0x1449a9662`; return code (45 = buffer error).
  - **Delay-line allocation `0x15977fb90` (273 B, Init):** `0x1597814d0(state, allocator)`; `b[state+0x44]=b[param+0x14]`; `i[+0x38]=u8(format arg4)`; if `(arg4 & 0x8000)` (LFE) and `b[param+0x14]==0` then `i[+0x38]=u8(arg4)-1`; if channels==0 return 2; **`n = int(float(i[+0x3c]) * f[param+0x18])`** (`0x15977fc0f`: fs Hz × DelayTime s, trunc toward zero), per-state `q[+0]` array of channel pointers; per channel allocate `((n+3)&~3)*4` bytes (int samples rounded up to multiple of 4), zero; store `i[+8]=((n+3)&~3)` (line length samples), `i[+0xc]=0` (write pos), `i[+0x10]=channels`. Numeric check: 48 kHz × 0.3 s = 14400 samples → 14400; 44.1 kHz × 0.3 = 13230.
  - **Feedback distance update `0x15977eb60` (109 B):** if `b[param+0x14]!=0 && x=f[param+8]!=0`: `f1=0x144998d30(x)`; `v1 = (20·f1 < −0.6 ? −60/(20·f1) : 100)`; `i[state+0x40] = int(fs · v1)` else `i[+0x40]=fs`. (`−0.600000024@0x14550e150`, `−60@0x14550e294`, `20@0x14550dce0`, `100@0x14550dde8`; exact role of `i[+0x40]` in read index not fully expanded → PARTLY PROVEN/UNKNOWN.)
  - **Core process `0x1449a9be0` (973 B, 3 parts, clean; process of Delay):** Inputs: arg1 state, arg2 AkAudioBuffer (`q[arg2]` data, `w[+0x10]` maxSamples, `w[+0x12]` validSamples, `i[+0xc]` channel config (17 channels), `b[+8]` interleaved?), arg3 param+8 (f[arg3]=next gain A, f[+4]=next gain B, f[+8]=next gain C, b[+0xc]=flag param+0x14, f[+0x10]=time param+0x18). State: `i[+8]` line samples, `i[+0xc]` write pos, `i[+0x18]/i[+0x1c]/i[+0x40]` sample counter logic (`i[+0x18]=−1` when config!=17 or wrap), `i[+0x38]` channels, `q[+0]` per-channel delay lines, current gains `f[+0x20], f[+0x24], f[+0x28]`, double accumulator `h[+0x30]`. Per block: smoothing step `t2 = 1 / float(validSamples)` (`0x1449a9eef/ef7`); per-sample increments `(target − current)·t2`; channel loop `v11=0..channels-1`; sample loops in blocks of 4 (`t8 = min(remaining, validSamples−pos) >> 2`). **Per-sample core (from 117 readable twin `0x144f8a120` at `0x144f8a490`, identical instruction pattern to 1800 `0x1449a9be0`):** `tmp = delayRead · gA_inc + input · gB_inc` → output sample; `delayWrite = (delayWrite · gC_inc + delayRead · gD_inc) · gE_inc`; gains ramp linearly `g += (target−current)/n`; after channels store `i[+0xc]=writePos`, `f[+0x20]=f[arg3]`, `d[+0x30]=d[arg3+0x10]`. **NOT expanded / UNKNOWN:** exact mapping of gA..gE to wet/dry/feedback/output/time smoothing, exact read/write indices in the delay line, role of `i[+0x40]`, and whether the 117 twin's indices are identical (1800 body read as skeleton). Do not assert a complete sample formula beyond these two proven instruction lines.

### 3. PARAMETRIC EQ — effect `0x69` (bank id 6881283)

**Bank block (PROVEN shipped; 56 B = 3 × 17 B bands + f32 OutputLevel + u8 ProcessLFE):** layout: band k at offset 17k: `u32 filterType`, `f32 gain_dB`, `f32 frequency_Hz`, `f32 Q`, `u8 onOff`; offset 51 f32 OutputLevel dB (always 0.0 in all 17 unique blobs); offset 55 u8 ProcessLFE (always 1). Values observed: filterType 0..6; gain −24..+24 dB; freq 20..20000 Hz; Q 0.5..68.6 observed. 59 objects (55 FxCustom, 4 FxShareSet), 46 unique ids, 17 unique blobs B1..B17, 31 tails. Most common B10 (11 objects): b1 LowShelf 0 dB 350 Hz Q1 on; b2 Peaking 24 dB 3368 Hz Q1 off; b3 HighShelf −24 dB 12000 Hz Q1 off; B11 (11 objects): LowShelf 0 dB 250 Q1 on; Peaking 0 dB 1000 Q1 on; HighShelf 0 dB 12000 Q1 on; B8 `1759944409 Cut_3dB_100Hz`: LowShelf −2 dB 500 Q1 on (type4); Peaking 0 1000 Q1 off; HighShelf 0 12000 off; B5 `425123487`: HighPass 0 50 Q1 on; Peaking −4 dB 800 Q30 on; HighShelf 0 8000 on. Field enum names inferred public Wwise: 0 LowPass, 1 HighPass, 2 BandPass, 3 Notch, 4 LowShelf, 5 HighShelf, 6 PeakingEQ. Exact 17 blobs/bytes in ship report table B1-B17. Shipped metadata names no parameter/units/ranges (NOT FOUND).

**Runtime param 80 B:** 3 band records 20 B at +8, +0x1c, +0x30: `+0x00 i32 type`, `+0x04 f32 gain_dB`, `+0x08 f32 frequency_Hz`, `+0x0c f32 Q`, `+0x10 u8 enable`; globals: `+0x44 f32 OutputLevel_dB`, `+0x48 bool` (LFE/process flag), `+0x4c/+0x4d/+0x4e u8` dirty bytes.
- `0x1449d7db0` (365 B, SetParam): `arg3==0` → return 31; id>16 → 31; id 0..16: `band=id/5`, `id%5`: 0 type `i[+8+band·20]=int(f[arg3])`; 1 gain `clamp(f[arg3],−24,24)` → `f[+0x0c+band·20]`; 2 freq raw bits `i[+0x10+band·20]=i[arg3]`; 3 Q raw bits `i[+0x14+band·20]=i[arg3]`; 4 enable `b[+0x18+band·20]=(f[arg3]!=0)`; all set dirty `b[arg1+0x4c+band]=1`, return 1; id 15: `f[+0x44]=clamp(f[arg3],−24,24)` (OutputLevel dB; constants `−24@0x144f6f150`, `24@0x14550dcf8`); id 16: `b[+0x48]=b[arg3]`; return 1. Defaults `0x1449d7d30` (123 B): band0 type 4, gain 0, freq 120 Hz, Q 5, enable 1; band1 type 6, gain 0, freq 2000 Hz, Q 5, enable 1; band2 type 5, gain 0, freq 5000 Hz, Q 5, enable 1; `b[+0x44]`? output 0; `b[+0x48]=1`, `w[+0x4c]=257` (dirty bytes 1,1), `b[+0x4e]=1`.
- **Init `0x1449d79d0` (404 B):** reads sample rate `i[arg5]`, channel config `i[arg5+4]` (minus LFE if `&0x8000 && !b[param+0x48]`); sets `b[param+0x4c/4d/4e]=1`; `f[inst+0x98]=pow(10, f[param+0x44]·0.05)` (OutputLevel dB → linear); allocates 3 buffers per channel `(inst+0x10)+v·0x28` with sizes from channel count/flags.
- **Process `0x1449d7150` (2169 B, 3 parts):** per band `v2=0..2`: if dirty `b[param+v2+0x4c]` calls **`0x1449d6ca0(inst, v2, param + ((v2·5+2)·4))`** (band record at +8+20·v2) and clears dirty; if `b[band+0x10]` (enable) runs biquad per channel: coefficients at `inst+band·40+0x18…`, loop `0x1449d7360..74b5` 4-wide SSE biquad (`t8=x0·v66+x1·v67+x2·v68+x3·v69+…`), circular delay state at `v[v45]+0x10/+0x20/+0x30/+0`; final `0x14499ecd0(arg2, inst+0x98, …)` applies OutputLevel gain/fade.
- **Coefficient calculator `0x1449d6ca0` (1068 B) → `0x1449ab170` (2287 B):** maps band `i[arg3]` 0..6 to internal type `v1 = 3,4,5,6,0,2,1` (type map PROVEN; enum labels inferred), calls `0x1449ab170(out5, v1, sampleRate, freq, gainDb, Q)` (argument order inferred from uses: arg7 sampleRate, arg8 freq Hz, arg9 gain dB, arg10 Q). `0x1449ab170` builds 5 normalized biquad coefficients `b0,b1,b2,a1,a2` (stored at end `f[arg1]=v4/v6, f[arg2]=v2/v6, f[arg3]=v5/v6, f[arg4]=v1/v6, f[arg5]=v3/v6`):
  - **internal type 3 (Butterworth LP/HP form):** `w = tan(min(0.45·fs, f)·π/fs)`; `t1=(1/w)^2; t2=t1+1; t3=(1/w)·sqrt2; t4=1/(t2+t3); t5=2·t4; v1=(1−t1)·t5; v2=t5; v3=(t2−t3)·t4; v4=t4; v5=t4; v6=1`.
  - **internal type 4:** `w=tan(...)`; `t6=w^2+1; t7=1/(t6+w·sqrt2); t8=−2·t7; v1=(1−w^2)·t8; v2=t8; v3=(t6−w·sqrt2)·t7; v4=t7; v5=t7; v6=1`.
  - **internal types 5/6:** `s=sin(2π·min(0.45·fs, f)/fs)`; `t9=s·(0.5/Q)` → coefficients `(1±t9, s·−2, 1, 1, t9)` variants (exact assignment of variants to types 5/6 not expanded).
  - **internal types 0/7/2/1/8 (shelves/peaking with gain):** gain dB→linear via Wwise approximation (`g·0.025` then constants `27866352`, `0.325189769`, `0.0208057724`, `0.653043449`, `−37`), `cos/sin(2πf/fs)`, `sqrt(g)`, Q → 5 coefficients (not expanded line-by-line).
  - **Not read/UNKNOWN:** complete per-type formulas for types 5/6 and 0/1/2/7/8 (only skeleton/partials), exact per-sample state update recurrence, raw blob→80-B param parser (0x1597e0590 not read), RTPC parameter-id mapping (tails drive plugin params 1,2,6; correlation with band gains INFERRED only). **The coefficient types 3/4 formulas and the type map are proven; full PEQ sample formula stops here.** **[confirmed 2027-01-01 by files (Opus 5.6, Medium): all seven kinds are written out in `rust/sound/src/echo.rs` (`Band::factors`) and agree with what `0x1449ab170` calculates itself (`anno_research 1800 run`): within 0.000003, when ours gets the gain that the game makes of -4 dB with its short formula for powers of ten (0.79614; the exact power, which ours uses, is 0.79433: 0.02 dB). Order of the arguments: five places for b0, b1, b2, a1, a2, then kind, samples a second, hertz, decibels, Q.]**

### 4. ROOMVERB — effect `0x76` (bank id 7733251)

**Bank block (PROVEN shipped; 186 B):** 2 unique blobs / 3 objects: `48620415 Have_U_Ever_Been_Outside` (FxShareSet, Init `1355168291.bnk` and byte-identical copy `2949497804.bnk`, on AuxBus `1666979807 FX_MUSIC_REAR_REVERB` and `2094656510 FX_mucho_reverbo`), `2995775460 Room_Small` (`3315413841.bnk`, inline effect on Random/SeqContainer node `789544729` only, not on bus). Layout (field names public Wwise INFERRED; raw bytes proven): 20 f32 RTPC fields offsets 0..79, invariant block 80..141, 11 f32 algo tunings 142..185; all 186 bytes consumed. B19 (Have_U_Ever_Been_Outside) values: DecayTime 3.0, HFDamping 5.05, Diffusion 100, StereoWidth 90, Filter1Gain 1.5/Filter1Freq 210/Filter1Q 1, Filter2Gain −7.5/Filter2Freq 6830/Filter2Q 0.65, Filter3Gain −4/Filter3Freq 8440/Filter3Q 1, Front/Rear/Center/Dry/ERLevel 0, LFELevel −96.3, ReverbLevel −37; invariant ER=1, ERPattern=29, ReverbDelay=145, RoomSize=75, ERFrontBackDelay=50, Density=50, RoomShape=100, NumReverbUnits=12, bEnableToneControls=0, FilterPos/Curve 3/0,3/1,3/2, InputCenterLevel=0, InputLFELevel=−96.3; algo tunings 8,50,2,0.1,0.8,66,15,5,40,100,50. B20 (Room_Small): DecayTime 0.7, HFDamping 2.7, Diffusion 46, StereoWidth 90, Filter1 0/590/1, Filter2 0/1000/1, Filter3 −4.5/8440/1, levels Front/Rear/Center/Dry 0, LFE −96.3, ER −23, Reverb −22; ERPattern 22, ReverbDelay 12, RoomSize 15, ERFrontBackDelay 0, Density 44, RoomShape 55, NumReverbUnits 8; same FilterPos/Curve and algo tunings. Metadata names no parameters/ranges (NOT FOUND).

**Runtime param 200 B, SetParam `0x1449e38f0` (1975 B), defaults `0x1449e3790` (342 B):** `arg3==0` return 31; id>110 return 31; switch cases seen: 10,11,15,16,23,24,25,28,29,30,33,34,35,50,51,52,53,60,… (bodies not expanded; remaining case list up to 110 not decoded). Defaults proven start: `f[+0x08]=1.2`, `f[+0x0c]=2.25`, copies `v[0x145e5cbd8]` (floats at `0x145e5cbd8`: `0,0,0,0x41200000?…`; bytes `00 00 00 00 00 00 41 00 00 48 42 00 00 00 40 cd cc cc 3d cd cc 4c 3f 00 00 84 42 00 00 70 41 00 00 a0 40 00 00 20 42`) into `+0x9c`, `f[+0x10]=100.0`, `f[+0x14]=0x43340000=180.0`, `d[+0xbc]=d[0x145e5cbf8]` etc.; full defaults mapping not expanded. Raw blob→runtime mapping UNKNOWN (parser not located; same Wwise offsets likely but not proven).
- **Init `0x1449db920` (1325 B, 7 parts):** `i[inst+0x130]=i[arg5]` (sample rate), `q[inst+0x158]=arg4` (param), `q[inst+0x160]=arg2` allocator, `i[inst+0x128]=i[param+0x74]`, copies 5×16-B blocks from `param+8/+0x18/+0x28/+0x38/+0x48` to `inst+0x168/+0x178/+0x188/+0x198/+0x1a8`, `i[param+0x58]→inst+0x1b8`; flag `b[param+0x99]`: `b[inst+0x138] = (b[param+0x99]!=0 ? −1 : 0) & 2`, cleared if `(i[arg5+4] & 0xfffff000)==0x8000` (LFE config); **six coefficients** `f[inst+0x78/0x84/0x90/0x9c/0xa8/0xb4] = 1 − f[param+0xbc]·6.28318548 / float(sampleRate)`; buffer size if `b[inst+0x138]!=0`: `t4 = pow(2, f[param+0x64]·0.01) · min(f[0x144f78d30 + idx·40], f[0x144f78d40 + idx·40])`, `idx=i[param+0x5c]`; `n=int(t4·sampleRate·0.001)`; if n!=0 call `0x1449e4d50(inst+0xb8, mem, n)` (buffer); extra buffers if `int(f[param+0x68]·0.001·sampleRate)!=0` and standard channel config (`(cfg&0xf00)==0x100` with mask or `0x200`): allocate `0x1449e4d50(inst+0xe8,…)` and `(inst+0x100,…)`; ER/filter setup: `0x1449d9db0(4, param+0x9c, &s_68)`; `0x1449da290(&s_68, sampleRate, 4, &s_58)`; loop v=0..3: `v8=max(f[param+0x10]·0.0247211996 − float(3−v)·0.618030012, 0)`, clamped min `0.618030012`; call `0x1449e4ae0(inst+(v·3+1)·8, mem, i[v6], v8)`; **delay samples** `i[inst+0x120] = int((f[param+0x60]·0.001 + f[param+0x8]) · float(sampleRate))`; reserve flag `b[param+0x98]` if set and any i[param+0x80/+0x88/+0x90] nonzero requires inst+0x148…; `i[inst+0x12c] = b[arg5+4] − 6` and call `0x1449e2a10` for some multichannel configs (mask 0x200, channels>4, global `i[0x145e5cbd0]==2`). Update `0x1449dbe50` (2196 B) reallocates buffers on changed params, copies `i[param+0x74]` at `0x1449dbec5`.
- **Process `0x1449db620` (709 B, 3 parts):** dispatches by output channel config `i[arg2+8]`: when `i[arg2+8]&0xf00 == 0x100`, mask `(>>12)&0x63f` selects per-layout functions `0x1449de960`, `0x1449df530`, `0x1449e03d0`, `0x1449e1200` (per masks ~3/4/7/8/11/12, 1543/15?, 0x60b/0x60f, 0x637/0x63b etc); if `b[arg4+0x58]!=0` calls `0x1449e22f0` at `0x1449db662`; when `b[arg4+0x9a]!=0` calls update `0x1449dbe50`. **Per-layout core functions NOT expanded** (heads only; actual reverb network/wet-dry mixing inside them UNKNOWN). **RoomVerb whole formula stops here:** Init coefficients/delay/buffer setup and dispatcher proven; core reverb math not decoded; parameter meaning from SetParam switch and blob fields mostly INFERRED/UNKNOWN.

### 5. Shipped tails and metadata (PROVEN shipped; relevant to DSP inputs)

- Tails after parameter blob parse byte-exact as Wwise `CAkFxBase` (32 unique tails): media list count 0; RTPC count/records mapping game parameters/Modulator LFO curves onto plugin ParamIds **1,2,6 for PEQ and 62 for RoomVerb** (drivers: `3787491416 Camera_Height_to_terrain`, `1849066423 gp_cluster_count`, `3571975397 gp_voice_vol`, `1240670792 Distance`, `3568377244 Camera_Height_01`, `1773034598 gp_cluster_productive_building_count`, `587070286 Camera_Height`, `666373910 New Modulator LFO_01`, `933034490 New Modulator LFO_02`); state chunk empty; plugin property initial values e.g. RoomVerb `(62,2,−37.0)`, PEQ `(6,2,0.0)`/`(1,2,0.0)`. Meaning of PEQ/RoomVerb ParamIds not in shipped metadata; inferred: PEQ param6 curves dB-like −0.28..−0.90 matching Peaking band2 gain (blob0 dB, RTPC overrides by height/voice/terrain), param1 similar band1 gain, param2 unknown; RoomVerb param62 initial −37 matches blob ReverbLevel −37, curve To 0.7488 dB scaling.
- Live Init 1355168291 v0x87 26 Fx (10 type16 +16 type17) + 6 AuxBus, 245 Fx in 52 banks; stale init.bnk v0x84 has extra 2 Convolution 0x7F on PARK/WALD, PEQ 156938479 blob differs band2 gain −4 dB stale vs 0 live, tails accum1 no props; live Init lacks Convolution and Matrix Reverb is on regular Bus 4029668744 InternalVoice.
- Viewer today (`rust/sound`): bank.rs skips HIRC 16/17/18 (`read_objects` unknown kinds skipped silently), bank_135 node()/bus() skip inline effects (`skip(1+7*effects)`), send props 0x13..0x17 dropped, place() drops 16-B aux IDs; mixer sums dry to stereo (no bus buffers/effects/sends); filter.rs is per-voice LP/HP (exe `0x144a8d700` low/`0x144a8d280` high, not PEQ); limiter ours; no `echo.rs` exists. Needed: parse Fx/AuxBus, keep bus/node effects + sends, bus accumulation, implement Delay/PEQ/RoomVerb from bank blobs/formulas above (and adjacent effects if wanted).

### 6. Old-note marks placed (2026-12-31; line numbers current)

- `docs/shared/fixes/sound.md` **L1065** ("27 effect plug-ins"): WRONG/count old: live Init bank has 26 Fx objects (10 FxShareSet +16 FxCustom, 6 AuxBus); across 52 live v0x87 banks 245 Fx, target Delay 1, PEQ 59, RoomVerb 3; old 27/27-plugins list mixes 117/stale init; mark.
- **L4712** heading "(PROVEN bytes; semantics inside Ak*Effect DLL, not in exe)": WRONG DLL wording: no plugin DLL in `Bin/Win64`; Wwise statically linked in `Anno1800.exe`; 1800 Delay/PEQ/RoomVerb code is readable in `.text` (vtables above), not in an external DLL; mark.
- **L4716** ("object at 46508, plen 186"): refined: HIRC entry header at 46508 (5 B), body 46513, blob 46525..46710, tail 46711..46785; old Job 244 Fx offsets (48502/47504/48824/48628) are HIRC entry headers (5 B before body; blob = +17 from old): actual bodies/blobs in live Init: 1759944409 body 48507/blob 48519; 425123487 body 47509/blob 47521; 2689776683 body 48829/blob 48841; 2180422931 body 48633/blob 48645; 48620415 body 46513/blob 46525; mark.
- **L4738/L4739** ("no RoomVerb/Delay strings/routines located -> formula NOT FOUND", "(AkRoomVerb/AkDelay DLL)"): WRONG: code located statically: built-in plugin table `0x145e5c848`; Delay create `0x1449a9550`/param `0x1449a95a0`/process `0x1449a95d0`→`0x1449a9be0`; PEQ create `0x1449d70d0`/process `0x1449d7150`/coeff `0x1449ab170`; RoomVerb create `0x1449db4b0`/process `0x1449db620`/init `0x1449db920`; no external DLL; marks.
- **L4754** table row "echo.rs reads bus Fx IDs + blobs": WRONG/not built: `echo.rs` does not exist in `rust/sound`; viewer reads no bus Fx IDs/blobs and no effects; mark.
- **L4853** ("DSP routines not located, stop at raw bank blobs"): WRONG/outdated: plugin code located (vtable/function addresses above); formulas partly decoded; mark.
- **L4923** UNKNOWN/BLOCKED "1800 RoomVerb/Delay/PEQ DSP formula": refined: wrappers/parameters/buffer formulas readable; Delay core 2 per-sample lines + delay length/feedback update, PEQ coeff types3/4 + type map, RoomVerb Init/dispatch read; full RoomVerb core, per-type PEQ polynomials 5/6/shelves, Delay gain-role/index mapping remain UNKNOWN; mark.
- `docs/shared/plans/engine-work-plan.md` **L943** (Job 54 "no side/pan or echo"): side was built for 1800 (`side.rs`, Job 265); echo remains missing; mark side part outdated.
- `docs/anno1800/engine/ANNO1800-ENGINE-MAP.md` **L626** "`g_pAKPluginList 0x1462b8488`": WRONG address/non-code: `g_pAKPluginList` is import/export name string at `0x159a4b8be` (name text `0x144f7d350`), used by game helper `0x144a45f20`; no exe address `0x1462b8488`; mark.
- `docs/anno1800/engine/resources/ANNO1800-SOUND-MAP.md` **L9** "HIRC/INIT/STMG/ENVS/PLAT contents NOT FOUND": outdated lead: HIRC parsed (423 objects Init, 245 Fx etc), STMG parsed, chunk counts known (Job 35/244/264/271); mark.
- `docs/anno1800/engine/resources/ANNO1800-OBJECT-STATE-MAP.md`? not touched; `sound.md` old Job 264 notes say "DSP NOT FOUND" — our marks L4738/4853/4923 cover; keep old text.

### 7. Counts / what was NOT read

- **PROVEN:** plugin table entries/bytes; vtables/slots and wrappers for Delay/PEQ/RoomVerb (parent `slots` today); `RegisterPlugin`/`ApplyGain` strings not code; `g_pAKPluginList` name string/helper; Delay param struct fields/clamps/defaults/SetParam, clone; Delay line allocation formula `n=int(fs·DelayTime)`, rounded-to-4 samples, feedback update formula/skeleton, process wrapper + core skeleton/two per-sample equations; PEQ param struct 80 B/SetParam ids0..16 clamps/defaults, type map 0..6→3,4,5,6,0,2,1, init gain powf(10,dB·0.05), coefficient formulas internal types3/4 (and partial 5/6, gain approx), process loop structure; RoomVerb 186-B blob layout B19/B20 values, runtime 200 B, SetParam id range0..110/header cases, defaults start, Init copies/coeff formula `1−f[param+0xbc]·2π/fs`/buffer sizes/pow2/min table/index/ER delays/delay samples, Process dispatch masks/targets/update calls; shipped 52 banks/245 Fx/63 target/20 unique blobs/32 tails parse/RTPC ids/plugin property values/stale init differences; metadata no parameter names/ranges (NOT FOUND); viewer gaps.
- **INFERRED:** blob field names/units/ranges/labels from public Wwise (no shipped metadata names); Delay blob→runtime mapping via 117 clean twin (1800 raw-copy obfuscated); Delay per-sample gain roles/117 twin identity; PEQ filter enum names; RTPC ParamId correlation with PEQ band gains/RoomVerb ReverbLevel; RoomVerb blob fields names; viewer limiter ours.
- **UNKNOWN / NOT FOUND:** full Delay sample read/write index and gA..gE role mapping, `i[+0x40]` role; PEQ full formulas for internal types 5/6/0/1/2/7/8, per-sample state recurrence, raw blob parser `0x1597e0590`, exact band field order gain/freq/Q in 0x1449ab170 args; RoomVerb SetParam full switch 0..110 meanings, Process per-layout core (0x1449de960/df530/e03d0/e1200) reverb math and wet/dry mixing, raw blob→runtime mapping, full defaults mapping, param names/units/ranges; Convolution/MatrixReverb identity of `0x144f70170`; no `RoomVerb`/`Delay` strings.
- **Not read:** any Anno 117 byte ≥`0x1478ed000` (117 not touched except old lead ratios below line); game/viewer run; full assets.xml; obfuscated raw-copy 0x15977cca0; PEQ per-sample loops line-by-line; RoomVerb per-layout bodies; plugin metadata beyond keyword scan; audio output.


## Job 279 — Both games separately: environment sound of a place and murmur of people (what picks kind, fades, murmur start, clusters) (subagents exe/ship/refute + parent 2026-12-31)

**[confirmed 2026-12-31 by files (Opus 5.6, Medium), Anno 1800 only: the percentages of the four squares (`0x140c46750`) and when people murmur and which (`0x140c4a0b0`, `0x140c4adc0`).
WRONG, 2026-12-31: `0x140c4e320` does not fill the grid of the surroundings; see "What people murmur at a place". Anno 117's part was not read again.]**

Scope: Anno 1800 and Anno 117 each own installed exe (`anno_research 1800|117 about/short/code/callers/refs`), shipped settings confirmed with `about`/streaming (no whole assets.xml); 117 protected addresses marked **(protected part)**; no game/viewer run. Job 285 keeps clustering answers (cross-ref).

### Short answers

- **Shipped:** `MetaSoundConfig/EnvironmentEvent` assets: 1800 337 assets.xml + 24 templates = **361**; 117 218 + 21 = **239**; murmur sets 1800 342 (335+7), 117 551 (546+5). 1800 EnvironmentEvent→`atmo_environment` (asset 9818358 / WwiseID 1540778756); 117→`evt_environment` (37988 / WwiseID 3283510066). No fade/volume/distance tags in these XMLs (`EnvironmentEvent` holds event refs). `EnvironmentType` dataset kinds: 1800 23, 117 38; `MurmurType`: 1800 122, 117 97; `AmbientMoodProvider` field distributions; `SessionSoundConfig` mappings/defaults; 117 `EnvironmentMoodTheme`/`EnvironmentLocationTheme` assets and `EnvironmentMoodConfig`; `ProductivityDependentMurmur` definition only unused in shipped 1800 assets; `about` sees extra 1800 installed asset 2020579237 "1003" override not in settings copy.
- **Anno 1800 exe:** environment grid sampling **`0x140c46750`/`0x140c46f70`** 4-sector: per EnvironmentType RTPC = `count*100/sector_total` via `EnvironmentTypeMapping.AssociatedGameParameterSector1..4` (per-sector counts → Wwise RTPC percentages). Murmur trigger **`0x140c4a0b0`**: active window from `end + DelayBetweenMurmur` to `start + DelayBetweenMurmur + 15000 ms`; picker **`0x140c4adc0`**: chooses cell/building with weight = cell count × `WeightFactor`, RNG `rand/32767`, emits cell-centre RTPC/event (event once per chosen cell). Cluster **`0x140c439e0`/`0x140c43dd0`** uses `GlobalSoundEventConfig` asset 9899009 `ClusteringDetails` distances and member counter (see Job 285). **Fade:** nothing in exe (RTPC set has no ramp; Wwise bank handles it) → NOT FOUND in exe.
- **Anno 117 exe:** material→EnvironmentType **`0x1432603e0`** (`MatchedMaterialType +0x550`); listener evaluator **`0x14325c8c0`** 4×37 percentages of 64 (4 sectors × 37 types; `b[..]` counts/sector total *100/64?) + location configs **`0x14325e740`**; murmur trigger **`0x1432609e0`** (`DelayBetweenMurmur 40000 + 15000 ms` window) and selector/player **`0x143261880`/`0x143262a60`/`0x143262750`**; cluster **`0x1432597e0`/`0x143259b20`** (Job 285). Protected addresses marked in answer (`0x14325c8c0` etc. — check mark in job279_exe answer; all reported as protected where ≥0x1478ed000). **Fade:** nothing in exe; bank NOT FOUND.
- **Gaps:** 117 percentages→Wwise RTPC consumer (likely protected), grid builders/DynamicEnvironmentType writer, 1800 ambient mood layer, ClusterEvent firing side, `vt13` radius, 117 RTPC value meaning; Wwise `.bnk` not inspected; `refute` pending in this section (not appended yet).
- **Viewer:** `rust/sound/src/rules_1800.rs` / rules; no env/murmur formula implemented; viewer gap noted.

## Job 285 — Both games separately: equal buildings close together sound as one cluster (rule, position, bank counts, ClusterEvent, stop) (subagents exe/ship/refute + parent 2026-12-31)

**[confirmed 2026-12-31 by files (Opus 5.6, Medium), Anno 1800 only: the same sound of the same asset, the middle of the members, `gp_cluster_count` = n, and the count from
`ClusterCount` on (`0x140c3b8a8`). WRONG, 2026-12-31: the join condition of Anno 1800 stands the wrong way round in part (a); the rule with its formulas is in "Many that are
alike sound as one". Anno 117's part was not read again.]**

Scope: Anno 1800 and Anno 117 each own installed exe (`anno_research 1800|117 about/short/code/callers`), shipped `GlobalSoundEventConfig` 9899009 and Audio templates confirmed with `about`/streaming; **all addresses below plain code (<`0x1478ed000`) in both games; no protected address read**; no game/viewer run. Job 279 keeps environment sound and murmur.

### Short answers

- **Shipped:** `GlobalSoundEventConfig/ClusteringDetails` one asset **9899009** in each game, reader keeps 13 float slots at record `+0x10` indexed by `SoundEventType` enum. 1800: Default 7, SmallFeedbackSound 2, SmallBuildingSound 7, MiddleBuildingSound 7, SmallHerd 1, MiddleHerd 2, LargeHerd 4, CL_rfx_close 9, CL_rfx_mid 9, CL_rfx_far 25 (8 more named classes present in template but not written). 117: Default 0, SmallFeedbackSound 2, SmallBuildingSound 0, MiddleBuildingSound 5, SmallHerd 1, MiddleHerd 2, LargeHerd 4, CL_rfx_close 9, CL_rfx_mid 9, CL_rfx_far 25. Omitted classes (MiddleFeedbackSound/LargeFeedbackSound/LargeBuildingSound) container default 8 (settings copy). Audio template defaults `ClusterRange 5`, `ClusterCount 4`; Audio `Cluster` bool `+0xc8` required 1. Shipped counts: Cluster/ClusterRange/ClusterCount/ClusterEvent/SoundEventType/OneShotCluster*/ClusterSmoothPositioning distributions in job285_ship; cluster events 1800 **332 links to 329 existing targets** (self-links odd cases in answer), 117 **304 links to 302 targets** (297 existing, 5 dangling); SoundBanks use only `gp_cluster_count` (WwiseID **1849066423** = 0x6E3683B7) and `gp_cluster_productive_building_count` (WwiseID **1773034598**) both games; bank XML lists/examples (`BNK_SFX_incidents`, `BNK_SFX_moderate_pro_factory`, 117 Init bank). Refute: 1800 `about` "19,995 Audio assets" is an `about` cap artifact; true 22,613 elements.
- **(a) What makes two sounds one cluster (both games same algorithm):** **same looped Audio event id**, not just same class: 1800 cluster record `+4` = Audio asset id (`0x140c3b640 mov dword [rdi+4],esi`); candidate merged only if its event id equals (`0x140c43391/394/396`); Audio template `Cluster == 1` (`+0xc8`, `0x140c3b637 40 38 A8 C8 00 00 00 cmp byte [rax+0C8h],bpl`). `SoundEventType` (`+0xe0` u16 enum index) does NOT make the cluster: only selects one float from GlobalSoundEventConfig 9899009 (`+0x10+4*type`) stored cluster `+0x14` (`0x140c3b684/688`). A member is one queued looping sound occurrence of an object: 16-B key = (entity/record handle 8 B, index dword +8 into entity's pending sound vector), fetched `0x140c45de0`; position = record world pos `+0x10/+0x14/+0x18` floats (engine world units, same coords as listener/camera ear; no conversion). **Join/stay conditions (all three):** (1) listener distance `dxL²+dyL²+dzL² <= ClusteringDistance²` where `ClusteringDistance = ClusteringDetails[SoundEventType]` in `+0x14`, listener = manager `+0x68/+0x6c/+0x70` (`0x140c43445`, `0x140c4324c..58`; 117 same rule); farther members pruned. (2) cluster radius = Audio `ClusterRange` (`+0x10` float default 5): precheck candidate within `2*ClusterRange` of old mean (`0x140c43495`), then recompute mean **including candidate** and require `dist²(candidate,newMean) <= ClusterRange²` and for every existing member `dist²(member,newMean) <= ClusterRange²` (`0x140c43566`, `0x140c435ac`). (3) a cluster is valid/active only while `member_count >= ClusterCount` (`0x140c3b89d..b8a8`, `0x140c3b880 cmp qword [rcx+0xA8],rax; jb return 0`). **Meaning of 0:** comparisons squared against `D²`; distance 0 only exactly coincident point passes (`dist²<=0`); positive distance never joins a radius-0 cluster; ClusteringDistance 0 excludes every sound not exactly at listener position.
- **(b) Where the one sound stands:** one cluster record per active Audio event (0xd8 bytes, ctor `0x140c3b560`). **Mean position** `+0x80/+0x84/+0x88` in `0x140c3bc70`: `(Σ member.x/n, Σ member.y/n, Σ member.z/n)` (`0x140c3be5c..74`). **Smoothed/used position** `+0x8c/+0x90/+0x94`: on first start copied from mean (`0x140c4385f/867/86f..75`); every recompute (if engine active and not 662 path) queues transform for cluster record: position = `+0x8c/+0x90/+0x94`, orientation `(0,1,0)`, scale/flag 1.0 via `0x1449efb30(cluster,&payload)` at `0x140c3c774` (payload `(0,1,0,0)` @ `0x14550e3c0`, flag 1.0). **Outlier trim in `0x140c3bc70`:** while `max_i dist²(member_i,mean) > ClusterRange²`, remove member at max distance and recompute mean; same test in `0x140c3b880`. Refute: `+0x78` is the **productivity counter** (not median/mean); 662 builder `0x140c3cab0` also sets `b=1` and copies position.
- **(c) Numbers the bank gets and range:** **`gp_cluster_count`** WwiseID 1849066423 = 0x6E3683B7 (GameParameter asset 9800133 in 1800): `value = float(cluster.member_count)` = `float(q[cluster+0xa8])` (`0x140c3c779 mov rcx,[r14+0A8h]`, `0x140c3c788 cvtsi2ss xmm2,rcx`, `0x140c3c7a7 mov edx,6E3683B7h`, call `0x14401ff80` CSoundEngine::ChangeRTPCValue with game object `r9=cluster`); same ID/count also sent from cluster-event item slot `0x140c50d30` (`0x140c50dcb..d6`, bytes `BA B7 83 36 6E` at `0x140c50dce`, value = count of entries). **`gp_cluster_productive_building_count`** WwiseID 1773034598 = count of members whose Productivity entry is >0: 1800 Productivity id `0xFD0D19E5`; 117 Productivity id `0x90B7AD7F`. Values range `0..N` (member count); refute: RTPC recompute runs **before** validation, so transient counts `<ClusterCount`/`0` can be emitted on stop/start frame. 117 algorithm twin at `0x143251e00`/`0x143258df0`.
- **(d) What `ClusterEvent` plays and when:** 1800 ClusterEvent linked Audio (1800 template `+0xe8`) is played once on first valid frame via `0x14401f530` (654 path) or built as `0x145111790` items (662 path; item playback trigger UNKNOWN; refute item slot caller/playback trigger gap, one-shot path gap). 117: Audio fields `+0xe0/+0xe4/+0xe8/+0xf8` and **ClusterEvent container `+0x100`** (old note "ClusterEvent → +0xf8" **WRONG**: +0xf8 is `SoundEventType`, ClusterEvent is `+0x100`); linked Audio played through attachment **722** (`0x1429c8620`/`0x142a130d0`) at `0x14325968d`, stopped via `0x15070e2d0`; 117-only pair-list equality test `0x143294b60`; `0x14edbdf90` enforces `member_count >= ClusterCount`; one-shot raw `ClusteringDistance > dist²` at `0x143259c71`. Stop helper `0x15070e2d0` has an undecoded `+0xfa0` (4000) scheduling call (gap).
- **(e) When one stops / torn down:** stopping prunes members, stops/unregisters the cluster and plays StopEvent when count/positions fail (both games confirmed). Transient RTPC frame caveat above. 1800 662 item slot caller/playback trigger gap; 117 wrapper internals gap.
- **Addresses/finders (both games plain code):** 1800 `0x140c3b560` cluster ctor (0xd8 B), `0x140c3b640` record+4 event, `0x140c3b637` Cluster byte, `0x140c3b684/688` ClusteringDistance slot, `0x140c45de0` member fetch, `0x140c4324c..58/43445/43495/43566/435ac` join conditions **[WRONG direction, 2026-12-31 (read today, files also marked; deepseek (DeepSeek V4.1 Flash, Max), 2026-12-31): at `0x140c43442 comiss xmm0,xmm1` / `0x140c43445 ja 0x140c435f5` the jump goes to leave-out when `ClusteringDistance^2 > distance^2`, i.e. a sound NEARER to the ear than ClusteringDistance is left OUT; farther ones (distance^2 not < threshold) proceed to merge. Read compare and jump together and name the side that jumps.]**, `0x140c3b880/3b89d..b8a8` validity/outlier, `0x140c3bc70` mean/trim, `0x140c4385f..75` smoothed init, `0x140c3c774` transform queue `0x1449efb30`, `0x140c3c779..7af` RTPC gp_cluster_count `0x14401ff80`, `0x140c50d30` item slot RTPC (`0x140c50dcb..d6`), `0x140c3cab0` 662 builder, `0x14401f530` 654 playback, `0x145111790` 662 items, `0x140c439e0/43dd0` cluster cluster? (Job 279 pair), `0x140c43391..396` same-event check, `0x140c439e0/43dd0` ref. 117 `0x143251e00`/`0x143258df0` cluster alg, `0x1432597e0`/`0x143259b20` reset/stop, `0x1429c8620`/`0x142a130d0` attachment 722, `0x14325968d` ClusterEvent play, `0x15070e2d0` stop, `0x143294b60` pair-list equality, `0x143259c71` one-shot raw dist, `0x14edbdf90` count enforce.
- **Refute corrections:** 1800 +0x78 productivity counter (not median/mean), shipped about count cap artifact 22,613, 662 builder also sets b=1+copies position, RTPC recompute before validation → transient counts; 117 old ClusterEvent offset +0xf8 WRONG (+0x100); stop helper +0xfa0 gap; 1800 one-shot path/662 item slot caller gap; ear identity of listener +0x68..70; omitted SoundEventType fallback values; shipped distributions beyond about checks.
- **Viewer:** `rust/sound/src/rules_1800.rs` / rules in same crate types `gp_cluster_count = 1` always today → must use real member count and productivity count; viewer implementation gap.


### Job 279 refute update (appended 2026-12-31; independent re-read both games)

- **Readers confirmed with offsets:** 1800 MetaSoundConfig reader `0x1422b4460` (table 0x1452ae88): MusicEvent +0x10 (string 0x1452e65a8), EnvironmentEvent +0x14 (0x1452e65e0), MoodEvent +0x18 (0x1452e65d0); 117 reader `0x1426f58e0` (table 0x14564f820) same +0x10/+0x14/+0x18 (strings 0x14563ff68/ff50/ff88). 1800 AmbientMoodProvider `0x142063bc0` (table 0x1452aa3d0): Murmur word +0x12, DynamicEnvironmentType word +0x4a (`0x142064a07`, 0x1421454f0), ApplyMurmurAndMoodToModules byte +0x48; 117 `0x142a5ab70` (table 0x145685178): Murmur word +0x10, ApplyMurmur byte +0x30, DynamicEnvironmentType word +0x32 (`0x142a5b127`, 0x1427b5ca0), MonumentNoEventMurmur +0x34. 1800 SessionSoundConfig `0x1420baa60` (table 0x1452c2238): EnvironmentTypePriorities 23 floats +0x44; MurmurTypeMapping 122×12 B +0xa0 (MurmurEvent int+0, Priority int+4, WeightFactor float+8); AmbientMoodMapping 33×20 B +0x65c..; EnvironmentTypeMapping 23×20 B +0x8ec (color+0, sector1..4 +4/+8/+0xc/+0x10); MurmurCountGameParameter +0xaf0; MurmurCellRange +0xaf4; MoodSectorSizeMin/Max +0xaf8/+0xafc; MoodSectorSizeToFrustumRatio +0xb00; EnvironmentIrrigationFactor +0xb04; EnvironmentForestTreeFactor +0xb08; ListenerPositionInterpolationValue +0xab8; DelayBetweenMurmur +0xc40. 117 SessionSoundConfig `0x142810a20` (table 0x14566a6b0): EnvironmentTypePriorities 38 floats +0x18; MurmurTypeMapping 97×12 B +0xb0 (MurmurEvent+0, Priority+4, WeightFactor+8); EnvironmentTypeMapping 38×24 B +0x53c (20-B color + MatchedMaterialType word +0x550); MurmurCountGameParameter +0x900; MurmurCellRange +0x904; EnvironmentForestTreeFactor +0x90c; DelayBetweenMurmur +0x9a0.
- **Environment start/stop & kind:** 1800 `0x1415b3910` (command handler, case hash 0xb86b4298) reads MetaSoundConfig 9899005 (`0x142023490`), calls `0x14118b4a0("Music",+0x10)`, `("Environment",+0x14)`, `("AmbientMood",+0x18)` at `0x1415b3c20..3c3e` → EnvironmentEvent looping event on global sound object name "Environment"; `0x14118b4a0` resolves Audio WwiseID +0x10 (`0x142024490`), plays `0x14401f530(t1,wwiseID,name,0,0)`, schedules `0x144021ad0(...,now+del)`; if Audio template field +0xdc==0/absent (or sub-asset byte +0x14 !=0) stops with `0x14401f7c0` and `0x144021ad0(...,0)` (+0xdc name UNCHECKED). 117 `0x142ffaf30` mirrors: MetaSoundConfig 9899005 → `0x142a13490` → **`0x15070e2d0("Music"/"Environment"/"AmbientMood", id)` (protected part)** (WwiseID +0x10 via `0x142a149d0`; play/stop through protected `0x152227000`, `0x1521ffec0`, `0x152231620`, `0x152201830`, timing 0xfa0=4000 ms); protected `0x14e20f830` starts all three via protected `0x14e1f4230(arg1,&s_28,music+0x10,5,0,1 / env+0x14,8,0,0 / mood+0x18,9,0,0)`. **1800 kind pick:** 4 sector RTPCs no switch: `0x140c46750` (from ear update `0x140269540`) runs 4 sectors 90° apart (`0x140c46f70`), builds 23-int histogram from 0.25-m-scaled environment/terrain type byte grid over sector square (radius arg5), then for each of 23 EnvironmentTypeMapping entries takes AssociatedGameParameterSector k (base +0x8f0+(k−1)*4), resolves GameParameter WwiseID (+0x10), calls `0x14401ff80(engine,wwiseID,float(count[type])*100.0/float(v69),"Environment")` at `0x140c46e97` → **RTPC = count(type in sector)*100/total(v69) percent 0..100 on "Environment"** (v69 assumed sector total UNCHECKED). Environment type grid filler (`0x140c4e320` etc.) and consumer of EnvironmentTypePriorities (+0x44) NOT found UNCHECKED; `0x140c48190` only reads 23 EnvironmentGridColor ints (+0x8ec+20i) for overlay `0x140c48090` not sound. **117 has NO AssociatedGameParameterSector fields** (only EnvironmentGridColor + MatchedMaterialType); ships EnvironmentMoodTheme (31: WeightMultiplier, PlayEvent, GenericThemes, MoodCloseStateChoice), EnvironmentLocationTheme (25: WeightMultiplier, Threshold, PlayEvent, StopEvent, GenericThemes, Bus), EnvironmentMoodConfig (MoodSystemConfig MoodSamplingRangeAtMinHeight 20 / AtMaxHeight 50, SamplingIntervalMin 2000, Max 4000, EmitterPoolSize 3, DominantMoodCloseStateGroup 41018; MoodThemeConfig 30); readers themes `0x1429037a0`/`0x1429032c0`, config `0x14280d9e0`/`0x14280e020`; **consumers/picker/weights NOT read UNCHECKED**; lead `0x143dec7d0` builds 12 weights per object as `t1=clamp((min(1,C/42000)−0.2)/0.6,0,1); out[i]=100*w2[i]/sum(w2)*t1 + 100*w1[i]/sum(w1)*(1−t1)` with arrays +0x96c..+0x994/+0x998..+0x9c0 and +0x9c=(1−t1)[+0x968]+t1[+0x964] (probable 117 mood/environment weight fade over 42 s, role UNCHECKED). **Fade:** no time/curve/cross-fade in any environment path; `0x14401ff80` has no fade arg; start/stop only schedules times; Wwise RTPC/bus fade in .bnk not read UNCHECKED.
- **Murmur start rule both games identical:** 1800 `0x140c4a0b0` (vtable slot table 0x145111808): now_ms=int((clock−last)*1000) (`0x140c4a1ed`); reads DelayBetweenMurmur +0xc40 (`0x140c4a315/328`); calls picker `0x140c4adc0` iff `(b[arg1+0x48]!=0 && q[arg1+0x40]+Delay < now_ms) || (q[arg1+0x38]+Delay+0x3a98 < now_ms)` (0x3a98=15000 ms) (`0x140c4a2d1/428` fields +0x38 current time when murmur placed, +0x40 scheduled end from container duration, +0x48 active flag; partly inferred from writers). 117 `0x1432609e0` identical with Delay +0x9a0: v18=1 when flag48 and +0x40+Delay<now; v19=0xff when +0x38+Delay+15000<now; call `0x143261880` when ((v19>>7)|v18)!=0 (`0x143260cb7..cdc`); 117 also "Play next Murmur" command (`0x14043f9f0` at `0x143260e86`→immediate `0x143261880`), 1800 console `0x140c4a350` only "Show Murmur" prints remaining time/delay no forced-next. **Picker both:** collect murmur entries from grid cells within MurmurCellRange (1800 +0xaf4, 117 +0x904), keep only highest Priority (+0xa4 / 117 +0xb4 in 12-B row), weight = float(u8(count))*WeightFactor (+0xa8 / +0xb8): 1800 `0x140c4b945..0x140c4ba41`; 117 `0x143261cf6..0x143261d33`; 117 picks by RNG (`0x155c6eeb0`/32767*total, `0x143261da8..dfc`) then resolves MurmurEvent; 1800 same weighted selection `0x140c4ba0b..0x140c4c13f` (RNG callee not separately read UNCHECKED). **Count RTPC:** both set MurmurCountGameParameter WwiseID (gp_murmur_count 200088 1800 / 32804 117): 1800 i[s_190+0xaf0] → `0x14401ff80(engine,wwiseID,value,"MultiAction")` near `0x140c4c3a5..3ef`; 117 with +0x900 final call site not read UNCHECKED.
- **Clusters re-read:** Audio-template readers only (1800 `0x142070d40` ClusterCount +0xd0; 117 `0x142a6b970` IsLooping+0x18, Cluster+0xe0, ClusterRange+0xe4, ClusterCount+0xe8, ActivationRangeOffset+0xec, MaxAttenuation+0xf0, StopEvent+0xf4, ClusterEvent+0xf8 old note; **Job 285 proved ClusterEvent is +0x100 and +0xf8 = SoundEventType**); no consumer found in this pass; rule in Job 285.
- **Corrections:** 1800 EnvironmentTypeMapping runtime array **23 slots** (base +0x8ec, stride 20 B, 23×20=0x1cc ends +0xab8; 22 XML entries base + 1) — clarified; 117 GlobalSoundGameObjects ordinals from old doc (Environment 8, AmbientMood 9, Murmur1..4 10..13) conflict with dataset Ids (Environment 6, AmbientMood 7, Murmur1..4 8..11, Voice2D 5) and exe calls use name strings not ordinals → UNCHECKED/likely WRONG; Murmur counts 342/551 not recounted (about gives 490 elements 1800; 584 117 incl 38 SessionSoundConfig mapping +20 name-only) UNCHECKED plausible; EnvironmentTypeMapping 23 slots.
- **Gaps:** 117 EnvironmentMoodTheme/LocationTheme/EnvironmentMoodConfig consumers and whole mood picker; 0x143dec7d0 42 s weight blend role; 1800 environment grid filler 0x140c4e320/0x140c40dd0.., how DynamicEnvironmentType/EnvironmentTypePriorities/tree-lake-irrigation factors become grid types; 1800 divisor v69; Audio template +0xdc; 117 protected 0x15070e2d0 field; fade in bank; 1800 RNG callee; caller of 0x1410fa... none.

## Many that are alike sound as one (Anno 1800, 2026-12-31)

Files (Codex desktop, Astra, Extra High), confirmed 2027-01-01 for event identity,
distance, radius and minimum count only. The nearest-only individual is a viewer choice.
See “Independent Anno 1800 placements” below for the playback consumer.

Written and read in the exe by files (Opus 5.6, Medium), 2026-12-31.

`rust/sound/src/crowd.rs`, begun by `library.rs::gathered`, moved by `ear.rs`. Job 285 named the functions; every line here was
read again in today's Anno1800.exe (confirmed 2026-12-31). One hears: a row of equal workshops or farms far away is one fuller
place with a recording of its own, and who comes near hears the nearest one alone.

- **Who gathers.** An `Audio` with `Cluster` 1 (335 of 22,613 in Anno 1800). `0x140c3b560` makes the record of a cluster from
  it: `+4` the sound, `+0xc` `ClusterCount`, `+0x10` `ClusterRange`, `+0x14` the `ClusteringDistance` that the asset with
  `GlobalSoundEventConfig` has for its `SoundEventType`. What an asset does not say comes from properties.xml: range 5, count 4,
  type Default; a type that is not in the list has 8.
- **Each frame** `0x140c42a50` goes through the looped sounds near enough to be heard, begins a cluster with each and hands it to
  `0x140c42f50`, which lets others join. With D = ClusteringDistance, R = ClusterRange, n members at p_i (metres), the ear at e:
  - the same sound (`0x140c43396`);
  - **farther from the ear than D**: `0x140c43442 comiss D^2, |p - e|^2`, `0x140c43445 ja` leaves it out when D^2 > |p - e|^2.
    **Job 285 had this the wrong way round** (it says that one joins when it is nearer than D);
  - middle m = (sum of p_i) / n with it in it, and |p_i - m|^2 <= R^2 for every member (`0x140c43566`, `0x140c435b3`);
  - it counts from `ClusterCount` members on (`0x140c3b8a8`: n < count is no cluster). Its members are taken out of the list of
    what is played (`0x140c7dc50` through `0x140c92dc0`), so they are silent.
- **One that stands already** loses the members nearer than D (`0x140c43258`); then, in `0x140c3bc70`, as long as
  max |p_i - m|^2 > R^2 the furthest goes and m is made anew.
- **What is played** is not the same sound several times: `ClusterEvent` names another one (`AudioLink`), of which most are
  recordings of their own with `_CL` in the name (329 of the 335 name one; 271 another sound than their own, 58 the same).
- **What the bank is told** (`0x140c3bc70`): `gp_cluster_count` (0x6E3683B7) = n at `0x140c3c7af`;
  `gp_cluster_productive_building_count` (0x69AE5C66) = how many members have a productivity (0xFD0D19E5) above 0 at
  `0x140c3c7c8`; and of every other value that its members are told the middle one, sorted[(n - 1) >> 1] (`0x140c3c638`).

- **A silenced member takes nobody's place.** The game does not play it at all, so it does not count for a limit of voices. Ours keeps it ready and silent, and
  `mixer.rs::fates` leaves it out (`Now::is_there`). Before that the small playground, whose `ClusterEvent` is its own sound with room for one, was silent.

Left out, each by name: `ClusterSmoothPositioning` (a middle that glides; nothing that gathers walks in our scenes); members that
change from one cluster to another while the camera moves (the groups are made once for a scene, with all members); the limit of
80 m and the activation range before the grouping. Of those that are heard alone the viewer plays the nearest (its own choice, as
before: a scene plays equal objects once). Six sounds gather but name no `ClusterEvent`: played as before.

Files (Codex desktop, Astra, Extra High), 2027-01-01. The once-per-CFG description
is historical for independent looped ambient events. Gathered events retain the shortcut.

Files (Codex desktop, Astra, Extra High), confirmed 2027-01-01. Member removal via
`0x140c92dc0` and `0x140c7dc50` is per object and loop index. WRONG as a game rule:
nearest alone. The viewer shortcut above has since been removed. See “Cluster members
and individual loops” below.

**Anno 117: not built.** The same rule stands there in the plain code: the ear at `0x143259007` and `0x143259272` (again
D^2 > distance^2 leaves it out), the middle and the range at `0x143259373` to `0x1432593b4`, the two numbers at `0x14325281a` and
`0x143252835`; and its sounds name 303 `ClusterEvent`s in `audio_generated.xml`. But what compares the number of members with
`ClusterCount` is `0x14edbdf90` (protected part), which files has not read; job 285 says `member_count >= ClusterCount`. Until that is
confirmed `Index::gathers` stays empty for that game and nothing changes.

- CHECKED, 2026-12-31, by files (Opus 5.6, Medium): all 676 objects with such a sound, one alone beside ten of it, for 10 s, at work. All have their sound
  for all; none is silent together that is heard alone; the middle one of them is 4.1 dB louder than one alone. One is more than 10 dB lower with its own sound for all
  (`pumpkincompeti`, -56.9 to -68.3; why was not looked at, it is a random choice). Where the sound for all is another recording
  than the single one, it can be up to 27 dB lower (`production_colony02_24`): that is the game's own file. In 4 s, or without work, some were silent: their calls come every 6 to 20 s.

## What people murmur at a place, and the speech of Anno 1800 (2026-12-31)

Written and read in the exe by files (Opus 5.6, Medium), 2026-12-31.

`rust/sound/src/murmur.rs`, begun by `library.rs::murmurs`, pulled again and again by `timeline.rs::again`. Job 279 named the functions; every line
here was read again in today's Anno1800.exe (confirmed 2026-12-31). One hears: who comes near a market, a mine or homes hears people speak there every 20
seconds or so, in the picked language.

- **Who has one.** `AmbientMoodProvider/Murmur` of an asset (335 assets and 7 templates say one; 114 kinds are mapped to a sound, a priority and a weight in the
  asset with `SessionSoundConfig`). An unsaid priority counts as 0 (`0x1420b9183`).
- **The grid** (`0x1402304a0`, `0x140230890`, `0x140230950`): cells of 8 by 8 m (`0x140267419`), each with how many of each kind stand in it. A building adds 1 to the
  cell under its middle and, if the area of its BuildBlocker is over 25 m^2 (`0x140230a2a`), 1 to that under each of its four corners (`0x140c7fdd0`).
- **When** (`0x140c4a0b0`): now > end of the last one + `DelayBetweenMurmur` (20 s). If its length is not known yet: begin + delay + 15 s.
- **Which** (`0x140c4adc0`), with e the ear on the ground, p = e / 8 m and s = `MurmurSectorSize` (1):
  - the cells from trunc(p - (s - 0.5)) to before trunc(p + (s - 0.5)) on both axes; those where that same kind was heard last do not count for it;
  - only the kinds with the highest priority; weight = count * `WeightFactor`; r = rand / 32767 * (sum of the weights); going through them the
    first with weight >= r is taken, else r = r - weight. The cell is drawn in the same way by its count;
  - it sounds at ((i + 0.5) * 8 m, ground, (j + 0.5) * 8 m), and its bank is told the value of asset 200088 = the sum of the counts in the cells
    with |dx| + |dz| <= `MurmurCellRange` (1). Those cells stay "heard last" until another one is heard.
- **The speech.** The sounds of the murmur lie only in the banks of a language (`4028561937.bnk`, BNK_VO_MURMUR), which our list of events left out
  ("objects have no sounds in them": WRONG). Which folder: `0x1407281b0` takes `GlobalConfig/Languages/<name>/AudioLanguage` of asset 2001270 (+0x518 +
  0x40 * number) and hands the word as it is to `0x1440213f0`, which sets the language of the sound engine (`0x144aa00e0`). `0x14401b400` makes the path of each
  file: root, then, if the flag +0x18 of the request is set (`0x14401b5fb`), that word and a slash, then `<number>.wem` or `.bnk`. Ours:
  `files/src/language_1800.rs::speech`, used by `rules_1800.rs`. Found again by `%u.wem` and by `ba 76 89 1e 00` (the number of the asset).
  That the lowest bit of the last of the nine bytes before the silence in a bank is that flag: counted in the files, not read in the exe: all
  1,147 recordings of what is murmured have it, and all lie in the folders of the languages.
- **WRONG in job 279:** `0x140c4e320` does not fill the grid of the surroundings; it sets the states of the region and the level of civilisation.

Left out, each by name: what the state of a building adds (riot, fire, illness), attractiveness (`0x140230ce0`, `0x140230b80`), happiness (`0x140230e50`), festivals
and incidents (`0x140230f70`), the event at a monument (`0x140231120`): none of these happen in the viewer. The speech goes with the language of the texts; the game keeps one of
its own (`AudioLanguage`, `0x140a6fb8c`). Anno 117: not built, its place in the program is not read by files.

The noise of the ground (the other half of job 279): "The noise of a place".

## The echoes (Anno 1800, 2027-01-01)

What is heard of a sound beside itself: a copy goes to a bus for echoes, is changed there and is added. files (Opus 5.6, Medium), 2027-01-01; the
instructions read in today's `Anno1800.exe`.

- **The rule** with its formulas and addresses stands in the head of `rust/sound/src/echo.rs`. Read from the banks by `bank.rs` and `bank_135.rs`, put together
  by `tree.rs` (`echoes`, `sent`), how loud by `ear.rs`, mixed by `mixer.rs`.
- **Who says where it goes.** The reader of a node (`0x144a01e00`) keeps in a byte before the four buses whether the node says its own (bit value 4) and whether
  four numbers follow (8). `0x144a13dc0` takes the nearest node with the first, or the topmost. A bus that names such buses sends a copy of all that goes through it
  (`0x144a83010`, `0x144a29650`).
- **By distance** a copy has a curve of its own (the third of an attenuation, `0x144a2db20` into +0x38). Without one it stays as loud as at the
  sound itself: each record begins with 1 (`0x1449f4fd2`), and only 157 copies of a node's own in the whole game have none. The cone of a sound counts only for the
  sound, not for its copies (+0x30 alone).
- **What the buses do** (bank 1355168291): `FX_REV_EXT_PARK` (535442016) lowers what is below 500 Hz by 2 dB; `FX_REV_EXT_WALD` (573902860) takes away what
  is below 50 Hz and 4 dB around 800 Hz. So these two are no room that rings on, but a second, slightly thinner copy. In the program they make an object fuller,
  not wetter.
- **CHECKED** with the installed games: the constants in the exe; the five factors of all seven kinds of filter beside what `0x1449ab170` itself calculates
  (`anno_research 1800 run`), largest difference 0.000003; 15,229 of 53,943 sounds of Anno 1800 have copies that play. 24 objects, 10 m and 60 m away, 6 s each, with
  echoes against without: those that reach one are 0.3 to 1.8 dB louder, the others the same, and nothing goes over the limit. Anno 117: 24 objects, no difference at all.
- **NOT there**, and told in the log: a room (`1666979807`, music; `2094656510`, animals and savanna) and a delay (`3197392747`, music at buildings), together 366 uses by
  events. Their formulas are not read whole (Job 271). The two filters that each send can have of its own (+0x14 and +0x18 of the record of `0x1449f3ad0`) are not used.
  A curve that changes an equaliser while it plays is not read; the two above have none.
- **Cost:** the mixer took 7.8 s instead of 5.2 s for those 288 s of sound (profile `quick`).
- Not heard by a person yet, and not compared with the running game.

## The noise of a place (Anno 1800, 2027-01-01)

Over an industry, homes, a field or a harbour one hears what the game mixes for such a place, as one endless sound that follows the camera. files (Opus 5.6,
Medium), 2027-01-01; the instructions read in today's `Anno1800.exe`.

- **The rule** with its formulas and addresses stands in the head of `rust/sound/src/surroundings.rs`: cells of 4 m, four squares around the ear, and for each
  kind percent = count * 100 / n^2 under the number that `EnvironmentTypeMapping/<kind>/AssociatedGameParameterSector1` to `4` names. Read by
  `rules_1800.rs` (`surroundings`), begun by `library.rs` (`surrounds`), told by `ear.rs`.
- **Switches that turn while something plays.** The event (`atmo_environment`, 9818358) chooses its recordings with 64 switches that go by those percents. A
  switch whose container says so looks again while it plays (the byte after the usual switch, kept as bit 1 of +0xBE, `0x144a6b525`), and when it
  turns, `0x144a6a640` ends what the new one does not play and begins what the old one did not:
  `loud(t) = (t - t0) / comes` for what begins and `1 - (t - t0) / goes` for what ends, both straight, in milliseconds from the 14 bytes of each
  child (`0x144a6b8a7`: number; bits 1 first only, 2 stays; mode; goes; comes). Only mode 1 has a fade when it ends (`0x144a6bd5e`). At the first
  start nothing fades in (`0x144a6aa10`). Ours: `bank_135.rs` (`Fade`), `tree.rs` (`Turned`), `timeline.rs` (`TurnedTrack`, `Level`),
  `mixer.rs`. Of all events of Anno 1800 only this one has such switches, so no other sound changed.
- **CHECKED** with the installed game, one object in the picture, camera 30 m high, 4 s, loudness against the same without any percents (-50.9 dB, the
  sound of the bed alone): an industry of one mine +1.5 dB at 6 %, homes of scholars +1.1, a hotel +1.0 at 25 %; a field, a harbour and
  the homes of the first tier change it by less than 0.1 dB with one building. An object of the kind `None` has no such sound at all. How many shown files
  have which kind: 158 fog, 153 field, 83 industry, 44 and 33 homes, 13 homes of no tier, 11 harbour, 3 scholars, 4,786 none.
- **NOT there:** the ground itself (meadow, forest, coast, water), as a scene has no map: its cells are counted and told to nobody. How a percent glides to
  its next value before a switch sees it (INFERRED: it does not matter for a camera that stands). A switch that was the same at the last start
  of the same event leaves out children with bit 1 (`0x144a6ae2e`): not built, as this event starts once. Pictures without perspective have the bed alone.
- **Anno 117:** nothing of it. Its rule lies at `0x1432603e0` and `0x14325c8c0` (job 279, not read again), and what looks again while it plays is not
  read from its banks (`bank_172.rs`); it plays as before.
- **Cost** (profile `quick`, other work running): 32 runs: the slowest 100 ms of a run took under 7 ms in 27 of them, 8 to 50 ms in the others (INFERRED:
  a recording is read for a switch that turns); the first 100 ms took 29 to 88 ms, in seven runs 0.2 to 1.3 s. The program has 2.5 s waiting (`output.rs`), so that is not heard.
- Not heard by a person yet.

CHECKED with the installed game, 2026-12-31: 414 buildings of 48 kinds; 46 kinds are heard within 90 seconds, and the other two (`wwe_voc_mur_highlife_monument_phase_conversation_01`
and `_03`) have a chance of 30 in 100 in their bank and fell out of it in this run. All 1,147 recordings of what is murmured are there in each language that can be
picked, in four folders (en_us, fr_fr, de_de, ru_ru). NOT checked: listened to by ear, and a whole scene beside the game.

## The noise of a place, Anno 117: read, not built (2027-01-01)

files (Opus 5.6, Medium), 2027-01-01, read today in Anno117.exe and the copies of the settings; nothing of it is built. It is NOT the way of Anno
1800: no numbers that one sound follows, but a sound of its own for each theme, that is started, stopped and made loud on each side.

- **The themes.** `SessionSoundConfig/EnvironmentLocationConfig/LocationThemeConfig` names 23 assets `EnvironmentLocationTheme` (coast, forest, sea,
  homes of the lower and of the higher tiers ..). Each has `GenericThemes` (kinds of place, a set of bits), `Threshold`, `PlayEvent`, `StopEvent`,
  `Bus`. Read by 0x1429032c0: `WeightMultiplier` +0x10, `Threshold` +0x14, `PlayEvent` +0x18, `StopEvent` +0x1c, the set +0x20, `Bus` +0x28.
  `WeightMultiplier`: the three functions below the protected part that ask for a theme do not use it.
- **The count**, 0x14325c8c0 with 0x14325ce60, when the ear or the look changes (0x142d0e2bb): e is the ear, d the way the camera looks on the
  ground (length 1), k = 0 to 3 a quarter around the ear;

```text
f = d turned by (k * 90 - 90) degrees, r = f turned by another 90 degrees
D = the longest way from the ear (on the ground) along the four directions to an edge of the picture / 4 m, at least 1
s = 4 m * min(2, max(0.5, D / 8))                                              the distance of two points, 2 to 8 m
p(i, j) = e + s / 2 * (f + r) + s * (i * f + j * r),  i and j from 0 to 7;  its cell is trunc(p / 4 m)
percent(k, kind) = count * 100 / 64                                            always of 64, also where cells lie outside
```

  A cell that fails the test at 0x14325d14b (INFERRED: what the game does not let one see) counts as kind 25.
- **On and off**, 0x14325e740: v = the mean over the last second (0x14325eb70) of the sum of percent over the kinds of the theme and all four quarters;
  v >= Threshold starts `PlayEvent`, v < Threshold starts `StopEvent`, each once. The percents go to 100: a threshold of 0.1 is less than one cell.
- **How loud**, 0x14325bf30 (handed over at 0x14d601dd4, protected part, not read): for channel c of the quarter k,
  `gain = min(1, max(0, sum over the kinds of the theme of percent(k, kind) / 100))`, a plain factor and not dB; k = 0 is channel 1, 1 is 0, 2 is 2,
  3 is 3. INFERRED: it is for the `Bus` of the theme, and the channels are in front left, in front right, behind left, behind right.
- **OPEN, asked as a job:** what writes the kind of a cell (the grid at `[0x140b257a0() + 0x98]`: width +0, height +4, bytes +8): is it
  `AmbientMoodProvider/DynamicEnvironmentType` of the object there, with `EnvironmentTypePriorities` (`SessionSoundConfig` +0x18, 4 bytes for each
  kind), as in Anno 1800? Until then no object of ours may say what its cell is.
- Our program does not use it yet; later `rust/sound/src/surroundings.rs`, one sound for each theme. To find it again: the tag `GenericThemes`, its
  reader, and who asks for that property (0x142a14d90).

## Job 306 — Anno 117: what fills the grid of kinds of place that the noise of a quarter goes by (2027-01-01; [partly]: read/copy path and histogram formulas proven, runtime cell writer and object-priority rule NOT FOUND)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01. Helpers a/b/c/d read 2027-01-01; parent merged and read key lines. Other readings are **deepseek's subagent, not read again by deepseek** where marked. Signatures: parent `deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01`.

### Short answers

- **(a) Who writes the bytes of the grid and when:** **runtime object/frame writer NOT FOUND / UNKNOWN** (helper a/b). Proven layout refinement: `W=0x140b257a0()` (27 insgns; returns `q[q[thread+0x1c0]+0x5b0]` with guards), `W+0x98` holds **"EnvironmentGrid"** (name string `0x1456d7838`; world serializer `0x142d37ad0` vtable `0x1456d0c68` slot22 `0x1456d0d18` pairs it via `0x142d4e3b0`), which is a holder `G=q[W+0x98]`; the grid struct is **`H=q[G]`**: `i32 width` at H+0, `i32 height` at H+4, **`qword data` pointer at H+8**, one byte per cell `b[data + width*z + x]`, cell size 4 m (`int(0.25*coord)`, constant 0.25 `0x1463239d4`). World ctor `0x142d36e90` allocates holder at `0x142d37264` (16-B block + 32-B block). Proven **byte writers are load/copy paths**: (1) serializer `0x142d37ad0` cases 14/18 → `0x142d83300` (414 B) takes `src=q[arg4+0x18]` and calls **`0x143c55540(src,H,&rect)`** (copy formula whole: src descriptor width `i[src]`, height `i[src+4]`, data `q[src+8]`, position floats +8/+0x10 offset `int(0.25*f)`, angle +0x20 snapped to quarter turns `0x14e0eaf10`→`0x142d7b0c0` rotation, mask bit-grid +0x68, strip scale `i[src+0x70]`/4; for each destination cell `(x,y)` if mask bit set copies `b[dst_data + y*dstW + (x+t5)] = b[src_data + y'*srcW + x']` for 4-cell strips; if mask 0 copies rect unrotated; bounds against dest width/height); (2) stream save/load `0x150cd8760`/`0x142433ba0` path (format unread); (3) wold grid rebuild cases 6/15/16/13/17 do NOT rebuild EnvironmentGrid (only `0x142d4e3b0` serializer; other bit grids Water/River/Ford use `0x142243c80`/`0x1422441f0`). Island gamedata lead (`ANNO117-12-GAMEDATA.md` 261/310, not re-read files): `WorldManager/EnvironmentGrid/EnvironmentGRid` documents with attributes `x`, `y`, `val` (196 documents in 117; `val` only for EnvironmentGRid) = per-cell values loaded into same grid (consistent with copy path; meaning of serializer cases 0/1/14/18 and source file/chunk UNKNOWN). Protected candidate `0x14d606e90` **(protected part)** is only user of string `"EnvironmentHandler"` (`0x1456d7390`), called from `0x142d0be80`, unread. Trigger/frequency (session start, object built/removed, frame tick) UNKNOWN; 54 caller functions of `0x140b257a0` touching +0x98 listed in helper b as next leads, none verified writer.
- **(b) Cell rule for objects / highest `EnvironmentTypePriorities`:** **NOT PROVEN / UNKNOWN; refuted as a computation at the sampling point.** `0x14325ce60` (909 B) reads pre-stored grid byte `b[data+width*z+x]` (kind index 0..37) with **no object list, no AmbientMoodProvider, no priority lookup**; histogram 38 ints per sector. `AmbientMoodProvider/DynamicEnvironmentType` reader `0x142a5ab70` stores resolved word at block **`+0x32`** (text `0x14568cc18`, via `0x1427b5ca0` at `0x142a5b127`); `SessionSoundConfig/EnvironmentTypePriorities` reader `0x142810a20` stores **38 floats at `+0x18`** (4 B per kind; defaults `0x14280d230()`, per-kind `Priority` via `0x14042e8e0`; asset 9899004); **no consumer found** of `+0x18` priorities or of `+0x32` runtime word; no `None`, tie, footprint/strict ground/middle/radius, empty-cell rule read. Because grid is a world/map grid serialized by name and read as material index by `0x1432603e0` via `0x143bfc120` into 38-entry EnvironmentTypeMapping (`+0x53c` stride 24, MatchedMaterialType word `+0x550`), the cell byte is pre-stored map/environment data, not computed at sampling; whether a builder elsewhere fills it from object priority like names suggest is UNKNOWN and strongest counter-lead is gamedata `EnvironmentGRid` `val` bytes.
- **(c) `WeightMultiplier`:** **not used** in `0x14325ce60` (cell counts), `0x14325e740` (theme start/stop) or `0x14325bf30` (0..1 loudness buffer); readers `0x1429032c0` (EnvironmentLocationTheme) and `0x1429037a0` (EnvironmentMoodTheme) store WeightMultiplier at `+0x10` (text `0x145679990`, only two uses of string; about: 41 elements values 1/4/5/2/3/6; properties default 1 only for EnvironmentMoodTheme line 6141; LocationTheme default unset/constructor unread). Sound functions use only `GenericThemes` bitmask (`+0x20` LocationTheme / `+0x18` MoodTheme), `Threshold` (`+0x14`), `PlayEvent` (`+0x18`), `StopEvent` (`+0x1c`), `Bus` (`+0x28`). Other consumer of `+0x10` outside four functions UNKNOWN (protected caller `0x14d601d10` **(protected part)** owns `0x14325bf30` output struct and mood picker `0x143dec7d0` unread). **Formulas whole:** (1) `0x14325ce60` per sector `s=0..3`: allocate 38 int zero; camera dir `n=(cx,cz)` normalized via `0x14325e600`; `θ=s*(π/2)−π/2`; rotate `n'=(cx·cos−cz·sin, cx·sin+cz·cos)`; `p=(−n'_z,n'_x)`; 8×8 samples `P(i,j)=C+S·((i+0.5)·n'+(j+0.5)·p)` (i,j=0..7); cell `ix=trunc(0.25*Px), iz=trunc(0.25*Pz)`; if in bounds kind `b[data+width*iz+ix]`; optional override if flag `b[q[arg1+0x18]]!=0`, second grid `G2=q[q[q[arg1+8]]+0x60]` at 1 m cell and BSS byte `0x14746f96c]==0`: `al=0x143b3a340(G2,trunc(Px),trunc(Pz))`; if `(1<<b[q[arg1+0x10]]) & al ==0` then **kind=25** (0x19, name UNKNOWN); if kind<38 `count[kind]++`. (2) `0x14325c8c0` listener evaluator (only caller `0x142d0e130` when ear moved >1e-6): per sector/kind `pct = float(count)*100*0.015625 = count*100/64 = count*1.5625`, stored at float index `(sector+1)*38+kind` of 5×38 array; for each EnvironmentLocationTheme in SessionSoundConfig asset 9899004 vector `+0xa18`: `Sum(theme)=Σ_s Σ_{k in GenericThemes bits} pct[s][k]` (0..400) → `0x14325e740(themeId,Sum)`. (3) `0x14325e740` rolling 1 s average: append `{Sum,now_ms}` per theme in map `0x1472efc80` (`now_ms=trunc(1000*(now−start))`, QPC `0x140454280`); prune entries older >1000 ms; `avg=Σ/n` else 0; if `avg < Threshold` nothing; if `avg>=Threshold` and not active→insert active map `0x1472efc40`, play `PlayEvent` via `0x142ff7450`→`0x14e1f4230` **(protected part)**, arg4=8 Environment; if `Threshold > avg` and active→remove, play `StopEvent`; net sound runs while 1 s mean share ≥ Threshold. (4) `0x14325bf30` loudness buffer (only use at `0x14d601dd4` in protected `0x14d601d10` **(protected part)**): for s=0..3 `Sum_s=Σ_{k in GenericThemes bits} L[(s+1)*38+k]`; `V_s=clamp(Sum_s/100.0,0,1)`; destination row permutation `R={1,0,2,3}`, `c=b[arg1+0x0c]`, `rowStride=(c+7)&~7`; store `f[arg1]+R[s]*(rowStride+1)=V_s`; no Wwise inside.
- **(d) Refuter:** at computation point kind comes from stored EnvironmentGrid byte, not object priority; grid serialized with world by name "EnvironmentGrid" and used as material index; gamedata `EnvironmentGRid` val per cell is competing source; writer still UNKNOWN, so "island map writes it" strongly supported but not proven down to writer; "only objects fill it" not proven and possibly wrong.
- **(e) Bottom line for files (three sentences):** Our program can fill the same grid for a scene from the island's `WorldManager/EnvironmentGrid/EnvironmentGRid` gamedata `x,y,val` per 4 m cell (`val` kind 0..37) — the world serializer/loader path `0x142d37ad0`/`0x142d4e3b0`/`0x142d83300`/`0x143c55540` copies these bytes into `H=q[q[world+0x98]]={width+0,height+4,data+8}`; object tags `AmbientMoodProvider/DynamicEnvironmentType` (block+0x32) and `SessionSoundConfig/EnvironmentTypePriorities` (38 floats +0x18) exist in the data but no code joining them to a cell writer was found yet, so an object-priority builder is not proven. For `rust/sound/src/surroundings.rs` read the shipped EnvironmentGrid data (kinds 0..37, 4 m cells) and run the proven histogram formulas (`0x14325ce60` 8×8 samples/sector, `count*100/64`, 4×38, start/stop by 1 s mean vs Threshold, loudness clamp(sum/100,0,1)); do not invent a highest-priority object rule until the writer is found.

### Address table (what code does · find again · viewer use)

| Address | What code does | Find again | Viewer use |
|---|---|---|---|
| `0x140b257a0` | World getter `q[q[thread+0x1c0]+0x5b0]` guarded | 27 insns | `W` for grid |
| `0x142d37ad0` | World grid serializer by case `i[arg3+0x10]-1`; "EnvironmentGrid" name paired with `q[W+0x98]` via `0x142d4e3b0` | names table `0x1456d0d18`; text `0x1456d7838` | names the grid |
| `0x142d4e3b0` / `0x142d83300` / `0x143c55540` | EnvGrid wrapper/serializer/copy: cases 14/18 copy source descriptor rotated/masked into `H`; other cases stream write/read | calls `0x150cd8760`/`0x143c55540`; 0.25 constant `0x1463239d4` | load/copy path of cell bytes |
| `0x14325ce60` | Histogram 38 ints per sector: 8×8 samples rotated, `trunc(0.25*pos)`, grid byte kind, optional kind 25 override, counts | only caller `0x14325c8c0@0x14325cc6c` | sampling formula |
| `0x14325c8c0` | Listener evaluator 4×38 percentages `count*100/64`, theme sum `GenericThemes`, calls `0x14325e740` | caller `0x142d0e130@0x142d0e2bb` | per-sector kind percentages |
| `0x14325e740` + `0x14325e9a0`/`0x14325eb70` | 1 s rolling average per theme, prune >1000 ms, vs Threshold; play PlayEvent/stop StopEvent via protected `0x14e1f4230` | only caller `0x14325c8c0@0x14325cdf8`; maps `0x1472efc80`/`0x1472efc40` | theme start/stop rule |
| `0x14325bf30` | Loudness buffer per sector `clamp(sum/100,0,1)`, row map `{1,0,2,3}`, stride `(c+7)&~7` | use `0x14d601dd4` in protected `0x14d601d10` | loudness formula |
| `0x143bfc120` / `0x1432603e0` | Read grid byte at pos `trunc(0.25*x/z)`; material index via 38-entry mapping `+0x53c` word `+0x550` | callers `0x142ff7870`, `0x143257830`, `0x143515ce0`, `0x143c32880`, `0x143ca59e0` | grid also material index source |
| `0x142a5ab70` | AmbientMoodProvider reader: DynamicEnvironmentType → `w[block+0x32]` via `0x1427b5ca0` | tag `0x14568cc18` at `0x142a5b127` | object kind tag, consumer UNKNOWN |
| `0x142810a20` | SessionSoundConfig reader: EnvironmentTypePriorities 38 floats `+0x18` (Priority per kind) | tag `0x14565f130`; defaults `0x14280d230` | priorities array, consumer UNKNOWN |
| `0x1429032c0` / `0x1429037a0` | Theme readers: WeightMultiplier +0x10, Threshold/Play/Stop/GenericThemes/Bus; MoodTheme +0x10/+0x14/+0x18/+0x20 | text `0x145679990` | WeightMultiplier unused in sound formulas |
| `0x14d606e90` **(protected part)** | Only user of "EnvironmentHandler" string, called `0x142d0be80`, unread | text `0x1456d7390` | candidate runtime environment handler UNKNOWN |
| `0x1472e6618` | global pointer → +0x270 → +0x4f8 → +0xc0 listener array in `0x14325bf30` | read `0x14325bf50` | listener array chain |
| `0x14746f96c` | BSS byte, nonzero disables second-grid override in `0x14325ce60` | bytes BSS | mask override switch UNKNOWN |

### Old notes marked (2027-01-01)

- Lead "grid at `[0x140b257a0()+0x98]`, width +0, height +4, one byte per 4 m cell from +8": **refined, 2027-01-01 (deepseek (DeepSeek V4.1 Flash, Max); read by deepseek's subagents a/b/d):** `W+0x98` holds holder `G`, grid struct is `q[G]` with width+0, height+4, **data pointer +8** (not inline bytes at +8).
- Old sound.md Job 279 "listener evaluator 4×37 percentages of 64": **WRONG, 2027-01-01 (deepseek (DeepSeek V4.1 Flash, Max); read by deepseek's subagents b/c, not read again by deepseek):** 4 sectors × **38** kinds (38 ints, loop 0..37); value `count*100*0.015625 = count*100/64 = count*1.5625`; confirmed formula otherwise.
- Old note `0x14325ce60` counts cells by kind: **confirmed 2027-01-01** with 8×8 samples/sector and optional kind=25 override via second grid `G2=q[q[q[arg1+8]]+0x60]` and `0x143b3a340` when flag/bit/BSS allow; EnvironmentType 25 name UNKNOWN.
- Old note `0x14325e740` starts/stops one sound per EnvironmentLocationTheme: **confirmed/refined 2027-01-01:** rolling 1 s mean vs Threshold, PlayEvent/StopEvent via protected `0x14e1f4230`; args/global maps listed.
- Old note `0x14325bf30` sets loudness: **refined 2027-01-01:** per-sector `clamp(sum/100,0,1)` into caller buffer rows `{1,0,2,3}`; no Wwise call; caller protected `0x14d601d10` UNKNOWN.
- Old gap "grid builders/DynamicEnvironmentType writer": **unchanged partly, refined:** read/copy path and names proven; runtime cell writer NOT FOUND; consumer of priorities `+0x18` and DynamicEnvironmentType `+0x32` NOT FOUND; source file/chunk if any UNKNOWN; island gamedata EnvironmentGRid lead stands.
- Old note "`0x142d37ad0` cases 14/18 load stored sub-grid" vs job e: EnvironmentGrid wrapper `0x142d4e3b0` cases 14/18 copy source into H; vtable slot22 caller/protected; Water/River/Ford cases 13/17; no EnvironmentGrid rebuild in 6/15/16.

### Gaps / not checked

- (a) Runtime writer of EnvironmentGrid cell bytes NOT FOUND; trigger/frequency UNKNOWN; 54 candidate callers of 0x140b257a0 touching +0x98 not inspected; protected `0x14d606e90` "EnvironmentHandler" and `0x142d0be80` unread; serializer case meaning/source file/chunk UNKNOWN; EnvironmentGrid byte source possibly gamedata `WorldManager/EnvironmentGrid/EnvironmentGRid` (`x,y,val`) not re-read from files here.
- (b) None/tie/footprint/empty-cell rule UNKNOWN; consumer of EnvironmentTypePriorities +0x18 and of AmbientMoodProvider +0x32 runtime NOT FOUND; object priority hypothesis unproven/refuted at sampling point; EnvironmentType 25 name and override grid semantics UNKNOWN.
- (c) Other consumer of WeightMultiplier +0x10 outside four functions UNKNOWN (protected caller 0x14d601d10 / mood picker unread); arg1 struct of 0x14325bf30 beyond +0/+0x0c UNKNOWN; identity of listener arrays not proven; camera direction fields sign convention not read; shipped Threshold/GenericThemes values not fetched; no `run` test.
- (d) Writer still missing; "island map writes it" supported by name/serialization/material use but not proven down to writer.
- This job marked `[partly]` for missing runtime writer and object-priority rule; next reading is 54 callers + protected 0x14d606e90 and gamedata loader `0x142d83300` cases.

## Job 309 — Anno 117: when is a building connected to a street (`OBJ_ConnectedToStreet` 53) (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01. Parent re-read `0x143661630` event 9 (short/code), sound.md Job 233 leads, names list; helpers set/clear/b/c/refuter read 2027-01-01; helper readings are deepseek's subagent, not read again by deepseek where say so.

### Short answers

- **(a) Who sets and who clears the bit, whole rule (helpers set + clear + refuter; deepseek's subagent, not read again by deepseek except parent re-read of 0x14305a410 table refs and 0x14305f890/0x14305fd90 short; read 2027-01-01):** State = 8 B `{u32 StateBits = i[obj+0xb4], u32 PauseReasons = i[CPropertyPausable(410)+0x10]}` (built in CGameObject::ChangeState `0x14337f830` and CPropertyPausable::SetPaused `0x143623c10`); bit 4 = pause reason index 2 (`1<<2`) = MissingStreet (`IsPausedByMissingStreet` `0x144556040` reads `(i[comp410+0x10] >> 2) & 1`, `0x1445560c7 44 8B 47 10`, `0x1445560cb 41 C1 E8 02`, `0x144556139 41 80 E0 01`). Only writer is `CPropertyPausable::SetPaused` `0x143623c10(comp410, idx 0..11, on)` (883 B): `cmp edx,0Ch; jae` at `0x143623c54` (throws for idx>=12), early return if bit already equals `on` (`0x143623c7c..d2`), update `i[comp+(idx>>5)*4+0x10]` = on ? mask|(1<<idx) : mask&~(1<<idx) at `0x143623d2b`, dispatch only when `b[obj+0xb4]&1` (GameLogic) at `0x143623dd4`. Across all 38 refs of `0x143623c10` **index 2 is passed at exactly three call sites**: (1) `0x14305dcfa` in `0x14305d820` (1846 B, street/traffic connection job) and (2) `0x14305dff8` in `0x14305df60` (544 B, per-entry helper): resolve object `obj = 0x14306bcd0(manager, q[entry], 1)` (213 B; island object map, requires StateBits bit 0 mask 1), `comp410 = obj.vt2(410,1)`, `on = !(b[entry+8] != 0 && i[J+0x58] != 1)` (bytes `0x14305dce1..f2` / `0x14305dfdc..0x14305dff8`; J = job, `J+0x48` target recording `{+0x28 assetGUID, +0x50 target object id, +0x58 cached entity}`, `J+0x50` dirty byte, `J+0x58` status 0..2), then `SetPaused(comp410, 2, on)`: **bit 2 is cleared (connected) only when the entry flag is nonzero and status != 1; otherwise it is set (missing street)**; (3) `0x1430a98cf` in `0x1430a97f0` (311 B): unconditional `SetPaused(comp410, 2, 0)` for every live object (`b[obj+0xb4]&1`) in street-manager `+0x310` map key `0x161` (353) list, taken when the target asset has no `Participant` block 803 (0x323) or its `ProfileType w[block+0x10] == 0` (`0x14305d859..d8b1`). **Cells counted at an object** (`0x14305fd90`, 991 B, called from `0x14305f890` at `0x14305f915/0x14305f924`): per entry it calls `0x143271440` — **TileConnector** component 364 set 0 (`0x1436674d0(comp,0)`), 12-B entries `{int x,z,dir}`, kept only if `0x14308fd50(entity,&out,entry)` returns low bit 1 in all four words (`home_18 & home_1a & home_1e & home_1c & 1`, `0x1432715dd`) — then `0x143270c80` — **footprint** cells: if comp 364 exists and `b[comp+0x88]&1` (Street connector type) it skips footprint; else if comp 338 BuildBlocker exists it enumerates its rectangle (`0x14226fca0`), else the single cell `(int(f[obj+0x9c]), int(f[obj+0xa4]))` (object position). So **not the door and not a settings tag: Street TileConnector cells if that component exists, otherwise all BuildBlocker footprint tiles (or the centre tile)**. For each 48-B cell it queries **path layer 2**: path manager `0x142c9cfa0()`, layer object `q[q[pm+0x238]+0x90][2]`, `vt2(cell)` at `0x14305ff92` with `floor((x+0.5)/cellSize)`, `floor((z+0.5)/cellSize)`; skip if `(result & 3) == 1` (`0x14305ffa6`; default out-of-layer word `0x3fffffd` has low bits 1), else collect `(result >> 2) & 0xffffff` (region id, up to 4 dedup, grows if more). **Street kinds:** layer 2 is the **Street path layer** (OCB Job 145 docs: 32-bit per-tile grid: bits 0..1 state (1 = not on layer), bits 2..25 region id 24 B, bits 26..27 speed class, bits 28..31 travel-axis mask; mask bytes for dirs 0..7 = 1,2,4,8,1,2,4,8, 8 directions incl diagonal); `0x14305fd90`/`0x14305f890` read **no** street asset/style/kind filter — every tile on Street layer 2 counts through its region id only. **Exact flag formula and corner (follow-up addendum; deepseek's subagent clear, parent re-read 0x14305f890 selective lines; read 2027-01-01):** `0x14305f890(job, ctx, A, T, out)` (1277 B) builds records `{qword ref at +0, small vector of distinct 4-byte region ids at +8 (count at +0x18, <=4 inline)}` via `0x14305fd90` for A and T. Formula: `S0 = { region(c) : c cell of a ref in T, (word(c)&3) != 1 }`; seed unordered set S (job+0xd68; FNV-1a-64 of 4-byte region id; `0x1405111b0` inserts) with S0; repeat until no change: scan every record r' of A with at least 2 distinct regions; if its region set has at least one region in S and at least one not in S (hit/miss flags `0x14305fa47..fb5a`; records with <=1 region skipped), set restart flag and insert all its regions into S (`0x14305fb63..fbb3`), restart the A loop (`0x14305fbd9`); final `flag(r) = 1 iff { region(c) : c cell of ref r in A, (word(c)&3) != 1 } \ S != {}` (empty region set → 0; `0x14305fc24..fd47`; output entries `{ref, flag}` via `0x14309b9e0`). So in `0x14305d820` a list entry has `b[entry+8] != 0` when at least one cell region of the object is outside the street-region closure seeded by T, and the main loop computes `on = !(b[entry+8] != 0 && i[J+0x58] != 1)` before `SetPaused(comp410, 2, on)`. **Corner:** code tests only region-id membership/closure, never coordinates or adjacency; a street diagonally across a corner counts **iff the tiles get the same Street-layer region id**; layer step test uses 8 dirs offsets (1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),(0,-1),(1,-1) and accepts diagonal dirs only when the tile's diagonal travel-axis bit is set (`(word>>28) & maskDir[dir] != 0`, maskDir dirs 0..7 = 1,2,4,8,1,2,4,8, OCB doc lines 7720-7736); whether region-id flood propagation uses exactly that 8-neighbour step is INFERRED (not re-read). **Which street kinds:** only the Street path layer 2 is queried; no asset GUID/style/kind filter in `0x14305fd90`/`0x14305f890`, only `(word&3)==1` skip (not on Street layer); speed-class bits 26..27 are not read here. **Sides:** call1 `0x14305f890(job, ctx, &s_1a88 (job ref .ifo "railroad" dummy cells via 0x14e31aac0, protected part), &s_8f8 (kind-0 property-871 buildings), &s_1c70)`; call2 `0x14305f890(job, ctx, &s_11c0 (kind-1 property-871 buildings), &s_1a88 (job ref "railroad" cells), &s_1e58)` (`0x14e52dea0` at `0x14305da4a`, key 871/0x367; kind 0/1 from `w[block+0x18]` of property-871 block `0x142a1eb10`, meaning UNKNOWN); `0x14e31aac0` (665 B) **(protected part)** looks up `.ifo` dummy name `"railroad"`@0x1456fae58 via `0x14339c910` and fills cell container via `0x14e4dba00` **(protected part)**; the job also updates property 400 icon 2001088/87991/87998 and warehouse property 871 loading speed (`0x143809b60`/`0x143809d60`), and `0x14305f1e0` (1706 B) filters shared regions with `0x142cc5b50(pathMgr, 2, job+0x78, job+0x6f0)` (layer 2 Street).**
- **(b) Which buildings have the behaviour: settings tag, default and reader (helper b; deepseek's subagent, not read again by deepseek except parent re-read of 0x144556040, 0x143623c10, 0x1433acfd0, 0x1433e25f0 key lines; read 2027-01-01):** The state passed to `0x143661630` event 9 is an 8-byte struct `{u32 StateBits (object+0xB4), u32 PauseMask (CPropertyPausable+0x10)}` built by `CPropertyPausable::SetPaused` `0x143623c10` (init `{0x47,0}` at `0x143623cd9`; copies at `0x143623d02..d12` old and `0x143623d8d..dcc6` new). **Bit 4 (`1<<2`) is pause reason index 2, "paused by missing street"**: Lua getter `IsPausedByMissingStreet` `0x144556040` computes `(i[comp410+0x10] >> 2) & 1` (`0x144556131 8B 40 10`, `0x144556135 41 C1 E8 02`, `0x144556139 41 80 E0 01`). **Gate tag: `Pausable` (property id 410 = 0x19A)**, declared in `properties.xml` lines 2277 (`DefaultContainerValues`) / 2405 (`DefaultValues`: `<Pausable />`, empty) and `properties-meta.xml` line 13493 (`Pausable` > `CanPauseManually`, bool, default 0; defaults lines 14572/14700). Reader chain: registrar `0x143ad9d00` writes id `0x19A` and string `Pausable`@`0x14563ccd8` at `0x143adcebb..d6`; property-410 block parser `0x14275ff20` (reader table `0x14564b128` = base `0x14564a458` + 410*8) reads `CanPauseManually`@`0x1456468c0` into block+0x10 via bool `0x140400350` (`0x14275ff5a`); component `CPropertyPausable` interface table `0x145729df0`, pool alloc `0x1433c9170` zeroes `i[comp+0x10]=0` at `0x1433c91bd`. A building has the bit only if its asset/templates carry `Pausable`: shipped 117 counts 570 in `assets.xml` (549 empty, 21 `CanPauseManually 1`) and 50 in `templates.xml` (29/21), 43 kinds; a building without it has no component 410, its state word +4 stays 0, `SetPaused(comp410,2,...)` never runs, event 9 cannot show 1→0, sound never fires. **`RequiresStreetConnection` is NOT the building tag** (parent-confirmed): it is the `GlobalUnitDefinition` feedback `.fc` tag in `0x14456f5d0` → block `arg1+0x21`, default 0 via `0x14457a35c` (root reader `0x14456edb0`→`0x14457a2a0`), runtime consumer UNKNOWN; `StreetConnectionCache` (`0x14340a780`, hash-tag saved-record field `arg1+0x138`, read only from protected callers), `StreetConnectionIndicator` (`ColorConfig` field), `StreetConnection`/`NoStreetConnection` (PlayerCounter dataset names registered by `0x1439ff5a0`) are no building gates.
- **(c) Who sends event 9 and when (helper c + clear; deepseek's subagent, parent re-read 0x1433e25f0/0x1433acfd0/0x1433a410 table ref; read 2027-01-01):** Sender chain is synchronous from `CPropertyPausable::SetPaused` `0x143623c10` (883 B; only on an actual pause-mask change and only when `b[obj+0xb4]&1` GameLogic): calls `0x1433acfd0(obj, oldState*, newState*)` (395 B; only caller `0x143623c10` at `0x143623e29`) → calls every component slot 1 with `edx=9` (`0x1433ad09d BA 09 00 00 00`, `0x1433ad0a5 FF 50 08`; sound slot1 `0x1436614f0` ignores 9) and builds event-9 object at `{vtable 0x145727ec8, +8 oldPtr, +0x10 newPtr, +0x18 obj}` (`0x1433ad0d0`), calling dispatcher `0x14337b8c0` (924 B) → walks asset property list (`0x1429c7350`), resolves each property (`obj.vt2(obj,id,0)`), and calls event vtable slot 2 **`0x1433e25f0`** (116 B; table `0x145727ed8`): looks up property index `0x1429c72c0(q[obj+0x20], id)`, tests event-9 accept bit `i[obj+(idx>>5)*4+0x50]`, then **`mov edx,9` (`0x1433e2633 BA 09 00 00 00`), `mov r9,[r11+10h]` (new), `mov r8,[r11+8]` (old), `jmp qword ptr [rax+10h]` (`0x1433e264d 48 FF 60 10`)** into component slot 2 **`0x143661630(prop, 9, old, new)`**, which plays event 53 when old `[old+4]&4` set and new `[new+4]&4` clear and owner `0x1433886e0(obj,0)==i[thread[0x1a0]]`. **When:** NOT immediate at street placement. A street/building change marks the job dirty `b[J+0x50]=1` (dirty setter `0x14305d090` at `0x14305d2c2 C6 .. 50 01`; update slot 25 calls 0x1430be160 / maps manager+0x310 refs and sets dirty). At the next run of slot 48 **`0x14305a410`** (177 B; class table base `0x145704a18`, slot48 entry `0x145704b98` = base+0x180; parent verified ref) it checks `q[J+0x48]!=0` and `i[+0x28]!=0`; if session flag `i[q[0x14746edc8-8]+0x60]+0x10 & 0x100` is set it returns unless `0x142fb5290(q[0x1472e6600]) % 20 == 0` (`0x14305a44d..470`); requires path manager `0x142c9cfa0()!=0`, dirty `b[J+0x50]!=0`, and protected `0x14d4a7cb0` return false; then calls **`0x14305d820(J)`** at `0x14305a4a5`, clears dirty `b[J+0x50]=0`, and always tail-calls `0x14305e730(J)`. Slot48 is called by periodic/update dispatchers `0x143060c90` (314 B; table slot0 of `0x145705090`/`0x14573b388`, call `0x143060cf7`) and `0x14309d160` (162 B; table slot0 of `0x1456ff9a8`, call `0x14309d1d5`), each walking a vector of elements and calling slot48 when the element's active bit is set; **who calls those two dispatchers (simulation tick/frame/scheduler) and the tick period are UNKNOWN**; `0x14305d820` is also called directly from protected `0x14e311300` at `0x14e31146a` **(protected part)**. So the sound comes at the next evaluation of the dirty street-connection job after the street/building change, not at the instant the street is laid (and can be delayed further by the %20 throttle and busy check).
- **(d) Refuter (helper refuter; deepseek's subagent, parent re-read key lines; read 2027-01-01):** The expected reading "bit 4 at +4 = the building has no street" is **partly refuted/refined**: the bit is not a street-connection flag of a building state but **pause reason index 2 (`MissingStreet`) of CPropertyPausable's 12-bit pause mask**, carried as the `+4` dword of the old/new `{u32 StateBits, u32 PauseReasons}` state (`0x143623c10`/`0x14337f830`). Meaning proven by Lua getter `IsPausedByMissingStreet` `0x144556040` (`(i[comp410+0x10]>>2)&1`); sibling getters bit0 `IsPausedByPlayerManual` `0x144555d40`, bit1 `IsPausedByShutdown` `0x144555ec0`, bit3 `IsPausedByRuin` etc. Bit 2 has only the three call sites of `0x143623c10` above; no other cause sets it (all 38 refs/33 functions checked); a direct write bypassing `0x143623c10` is UNKNOWN/not exhaustively searched (low risk). Shortest proof against a naive "door/edge tile" rule: the only writer `0x14305d820` is the harbour/villa traffic-connection evaluation (icons 2001088 `NoTrafficConnectionToHarbour` assets.xml line 1451143, 87991 `NoTrafficConnectionToVilla` line 1451214, 87998 `VillaIsNotConnected` line 1451232; warehouse property 871 loading speed), counts TileConnector comp 364 Street set 0 cells or BuildBlocker comp 338 footprint/centre via **Street path-layer-2 region IDs** (not a door test, not a settings tag, not every edge tile necessarily), and uses model `"railroad"` dummies of the target through `0x14e31aac0` **(protected part)**; exact `entry+8` flag semantics/status `J+0x58` values 0/1/2, class name of J and corner/diagonal region connectivity remain **UNKNOWN**. Leads refuted: `RequiresStreetConnection` is `GlobalUnitDefinition` feedback `.fc` tag +0x21 default 0 (reader `0x14456f5d0`, root `0x14456edb0`→`0x14457a2a0`, not a building tag); `StreetConnectionCache` `0x14340a780` is a hash-tag saved-record field `arg1+0x138` read only from protected callers; `StreetConnectionIndicator` is `ColorConfig` field; `StreetConnection`/`NoStreetConnection` are PlayerCounter dataset names registered by `0x1439ff5a0`; `IsPausedByMissingStreet` `0x14451a920` is Lua registration. Job 233's "sender of event 9/state struct UNKNOWN" is now answered (above).
- **(e) Bottom line for window (three sentences, parent):** Play `OBJ_ConnectedToStreet` (the object's `SoundEmitter` list `OBJ_ConnectedToStreet` = event ordinal 53, template offset `+0x5d8`, `0x143661740`/`0x143662160`) only when a building of the local player has bit 2 of its `CPropertyPausable` pause mask (property 410, the `+4` word of the old/new state; tag `Pausable` must exist) change from 1 (`IsPausedByMissingStreet`: no street) to 0 (connected) in one state update, i.e. the event-9 transition; never while it stays connected or disconnected, never on 0→1 (a street lost), and never for another player's building. In the game that update is `CPropertyPausable::SetPaused(comp410,2,0)` from the street-connection job `0x14305d820` (Street path-layer 2 region-id match of the building's counted cells/TileConnector-or-footprint against the other side), evaluated not at the moment the street is laid but at the next run of dirty-job slot 48 `0x14305a410` (called by dispatchers `0x143060c90`/`0x14309d160`; optional %20 throttle/busy check); so our program should play the sound when its own recomputation sets that MissingStreet bit 1→0 once, not on every street-lay event or every frame. Because the exact flag computation inside `0x14305f890`/`0x14305fd90` (which cells/diagonal corner and entry-flag semantics) is only partly decoded, our program must not invent a door-only rule; it should use the proven condition (local owner, Pausable building, old MissingStreet 1 → new 0, once) and wait for the remaining geometry if it wants the full cell test.

### Details

- Parent verified `0x143661630` (`CPropertySoundEmitter` slot 2, vtable `0x14574d560`, 272 B): event 9 branch at `0x14366169f`; bytes `41 8B 41 04 83 E0 04` (mask bit 4 of dword `arg4+4` = new state), `41 F6 40 04 04 74 2F` (test bit 4 of byte `arg3+4` = old state; je skip), `85 C0 75 2B` (skip if new still has bit); then owner compare `call 0x1433886e0(q[comp+8],0)` vs `i[thread[0x1a0]]`, then `mov r8d,35h` (53 = `OBJ_ConnectedToStreet`) and `call 0x143661740`. Fires once per old-set → new-clear transition of bit 2 at +4, only for the local owner; does not fire while clear or on 0→1.
- Parent correction to helper set's table wording: the street-connection job's class/vtable is **`0x145704a18`** (used by ctor `0x14e30e1c0` at `0x14e30e24e`, table slot 48 entry `0x145704b98` = base+0x180 = `0x14305a410`; parent read `about`/`refs`); `0x145704ae0` is the slot 25 entry inside that table (base+0xc8), not a table itself. Parent verified bytes `0x14305dcf2 BA 02 00 00 00` + call `0x143623c10`, `0x14305dff2` byte ending `BA 02 00 00 00`/call `0x14305dff8`, and `0x14305a4a5 E8 76 33 00 00 C6 43 50 00` (call `0x14305d820`, then clear dirty `b[J+0x50]=0`).
- Parent checked `RequiresStreetConnection` (word 0x1457c5470): reader `0x14456f5d0` writes it to GlobalUnitDefinition/feedback actor record `arg1+0x21` (tags MinRepeatTime 0x1457c5410, MaxRepeatTime 0x1457c5400, UnitCreationMode 0x1457c5430, Priority 0x14563f928, WalkSequence 0x1457c5420, WalkHome 0x14456f6c4, WalkHomeSequence 0x1457c5448, SearchRadius 0x1457c5490); it is the unit/feedback actor flag (docs shared/fixes/animation-and-feedback.md:294, 618), NOT the building street-connection tag; do not use it for (b) without proof.
- Parent note: leads `0x1439ff5a0` ("NoStreetConnection"/"StreetConnection") and `0x14451a920` ("IsPausedByMissingStreet") are Lua/session API registrars called from `0x143acd230` (session Lua enum/function registrar, caller `0x143acece0`) and `0x1440a5ee0` (AccountSetting/lua registrar, 23382 B); they are not direct writers of the bit.
- Parent verified `0x1433886e0` mode 0 (`arg2` u8 = 0) returns `i[obj+0xc]` at `0x143388786` (owner/participant id); event 9 compares it with `i[thread[0x1a0]]` (local participant). Parent verified `0x143661740` gate `b[comp+0x10]&8` at `0x143661761`; resolves template `0x142a13e90` then dispatches `0x143662160(..., event 53)`; sound 53 template offset `+0x5d8` (`OBJ_ConnectedToStreet`) per sound.md Job 233 re-read.

## Job 313 — Both games: the grid of kinds of place while the game runs (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01. Subagents a/b/c/d read 2027-01-01 (deepseek's subagent, not read again by deepseek where say so); parent merged. Protected addresses (>= 0x1478ed000) marked (protected part).

### Short answers

- **(a) What the byte of a cell means (helper a + d):** **Anno 117: the cell byte is a single EnvironmentType index 0..37** into the 38-entry `SessionSoundConfig/EnvironmentTypeMapping` array (asset 9899004), not a bit mask and not the dataset `Id` (PROVEN `0x143bfc120` grid read `b[data + width*iz + ix]` with 0.25 scale at `0x1463239d4`; `0x1432603e0` `movzx eax,word [r10+rax*8+0x550]` at `0x143260487`). Source: `datasets.xml` DataSet `EnvironmentType` id 324 line 9336 (38 items in order) + `SessionSoundConfig/EnvironmentTypeMapping` in asset 9899004. Order: 0 None, 1 CoastRock, 2 CoastSand, 3 FieldGeneric, 4 Forest, 5 Lake, 6 LakeShore, 7 Marsh, 8 Meadow, 9 Mountain, 10 MountainTop, 11-14 ResidenceRomanT1-T4, 15-17 ResidenceCelticT1-T3, 18-19 ResidenceCelticRomanizedT2/T3, 20 Sea, 21 SeaClose, 22 BuildingResidence, 23 BuildingIndustry, 24 Harbor, 25 Fog, 26 IncidentFire, 27 IncidentIllness, 28 IncidentRiot, 29 RiverCrossing, 30 Embankment, 31 Desert, 32 SeaCalm, 33-35 ResidenceEgyptT1-T3, 36-37 ResidenceEgyptRomanizedT2/T3. **Correction to job 306: kind 25 = Fog** (was UNKNOWN); observed shipped grid bytes 0x14/0x15 = 20/21 = Sea/SeaClose. **Anno 1800: its own 23-entry `EnvironmentType` dataset** (datasets.xml line 9895): 0 None, 1 Ocean, 2 Coast_Sand, 3 Coast_Cliff, 4 Meadow, 5 Forest, 6 Mountain, 7 Building_Residence, 8 Building_Industry, 9 Field, 10 Harbor, 11 Mountain_Side, 12 Fog, 13 ResidenceT1, 14 ResidenceT2, 15 ResidenceT3, 16 ResidenceT4, 17 ResidenceT5, 18-22 remaining residence/other entries; histogram bounds 23 (`0x140c46f70`); 1800 byte-as-index mapping is by the same grid/histogram code but not re-read byte-for-byte (INFERRED/UNCHECKED).
- **(b) Who writes a cell on build/take-away and the priority rule (helper b):** **NOT FOUND in either game** — no function takes an object + `DynamicEnvironmentType` + footprint and stores a grid byte was found; no consumer of `EnvironmentTypePriorities` (38 floats in 117 / 23 in 1800 SessionSoundConfig) or of `AmbientMoodProvider/DynamicEnvironmentType` (1800 reader `0x142063bc0` stores word `+0x4a`) was found; clearing beyond load/copy paths NOT FOUND. Leads refuted: 117 protected `0x14d606e90` **(protected part)** (307 B, bytes `40 53 48 83 ec 60 48 83 b9 c0 00 00 00 00 48 89`, wrapper `0x142d0be80`, table `0x1456d1ef8` slot0) and 1800 `0x140267cf0` are island-gamedata component **serializers** for "EnvironmentHandler", not grid writers. New proven: **1800 also loads an island-gamedata `EnvironmentGrid`/`EnvironmentGRid` chunk** (`SessionSoundManager`, serializer `0x1468d80f0` 232 B, text `0x145076aa8`, bytes `48 89 5c 24 08 48 89 74 24 10 57 48 83 ec 30 80 79 40 00 48 8d 15 9e e9 79 fe`), same `x,y,val` byte path; `AmbientMoodGrid` serializer `0x140c3a810` exists. Next leads: protected slots `0x14d608f40`/`0x14d6071b0`/`0x14d601d10` in 117 table `0x1456d1ef8` (protected part), 1800 vtable `0x1450762b0`.
- **(c) How cells around the camera become theme loudness — 306 confirmed with corrections (helper c):** core confirmed: 8×8 samples per sector, 4 sectors, `pct = count*100/64` (`count*100*0.015625`), theme sum over `GenericThemes`, rolling mean vs `Threshold`, `clamp(sum/100,0,1)`; fill order and addresses: `0x14325ce60` histogram 38 ints per sector, `0x14325c8c0` per-sector percentages + theme sum, `0x14325e740` rolling mean/start-stop, `0x14325bf30` sector sum/clamp. **Corrections:** (1) sample side `S` is not fixed: `S = 4 * min(2, max(0.5, 0.125 * max(0.25 * probeDist)))` metres → S∈[2,8] m, computed in `0x14325c8c0` from two ground probes `0x14227df90` maxed over sectors, constants `0x14632392c`=0.125, `0x146323af0`=0.5, `0x146324018`=2, `0x146324238`=4; sample `P = C + S*((i+0.5)*n' + (j+0.5)*p)`, i,j=0..7, n'=rotate(camera dir, θ=s*π/2−π/2), p=(-n'_z,n'_x); (2) **kind 0 is skipped when storing percentages** (`0x14325cc78 66 85 D2 74 30 test dx,dx; je`; loop 0..37, only kinds 1..37 stored); (3) G2 second-grid override enabled iff `b[[rsi+0x18]] != 0 && b[0x14746f96c] == 0` (`0x14325d065`, `0x14325d123`); `G2=q[q[q[rsi+8]]+0x60]`; `0x1433a340` 32×32 block bitmask; if `(1 << i[q[rsi+0x10]]) & mask == 0` → kind = **25 (Fog)** (`0x14325d15d B9 19 00 00 00`); (4) `0x14325e740` resolves theme via `0x142a14d90`, reads Threshold `f[+0x14]`, PlayEvent `i[+0x18]`, StopEvent `i[+0x1c]`; rolling mean entries `{float Sum, int time_ms}` in ordered map `0x1472efc80` (`0x14325e9a0`, `0x14325eb70` prunes `now_ms - entry_ms > 1000` strict so window ≤1000 ms old), average sum/count (count 0→0); stop when `Threshold > avg` strict; `0x14325bf30` guard/lock chain and stack row map `{1,0,2,3}`; protected caller `0x14d601d10` **(protected part)**.
- **(d) Anno 117 same program and Anno 1800 ground share (helper d):** 117 grid layout confirmed in its own exe (world getter `0x140b257a0()`→W, `W+0x98` holder G, `H=q[G]={width+0,height+4,data+8}`, 1 byte per 4 m cell; load/copy `0x142d37ad0`→`0x142d4e3b0`/`0x142d83300`/`0x143c55540`; writer still NOT FOUND). **Anno 1800:** 23-entry EnvironmentType table; frame ear update `0x140269540` calls `0x140269623` → `0x140c46750`: `r4=0x140231c50()` WorldManager, `s_100=q[r4+0x90]` grid holder (same width/height/data layout); 4 sectors 90° apart from camera forward; per sector `0x140c46f70` loops radius `arg5=t20` cells (arg6=4.0 m), samples `P=center+(i+0.5)*dir*4+(j+0.5)*perp*4`, `cell=(int(0.25*Px), int(0.25*Pz))`, OOB skipped, `hist[kind]++` (23 ints), optional Fog override kind 12; emits per type/sector `RTPC = 100 * hist[type] / v69` on "Environment" at `0x14046997`→`0x140c46e97` (`v69` assumed sector total, UNCHECKED); 1800 grid writer NOT FOUND (old lead `0x140c4e320` refuted).
- **(e) Bottom line for files (parent):** The cell byte is the EnvironmentType kind index (117 38 kinds, kind 25 Fog; 1800 own 23 kinds, Fog 12), and job 306's loudness formulas hold with the S-clamp/kind-0 skip/G2 Fog override; implement the reader/formula as corrected, and keep the runtime object→cell writer/priority rule unbuilt because it is UNKNOWN in both games.

## Job 314 — Anno 1800: three echoes that are not played (two rooms and one delay) (2027-01-01)

**WRONG, 2027-01-01, files (Codex Astra, Extra High).** The four workers listed below cover
only one channel configuration type. The parameter entry jumps to the parser.
The earlier advice to implement from the named presets lacks a proven bank binding.

**PROVEN dispatch only, confirmed 2027-01-01 by files (Codex Astra, Extra High).**
In the installed Anno 1800 executable, Process `0x1449db620` chooses one of six
workers for the output buffer. Find the selector again by
`8B 47 08 8B C8 81 E1 00 0F 00 00 81 F9 00 01 00 00`. At this decision a zero
frame count skips dispatch. Let C be the unsigned 32-bit word at buffer +8,
T = C & 0xf00 and M = (C >> 12) & 0x63f. These are bit fields without units.
The compares and jump table in the installed executable give these calls in code order.
Each receives the effect and the buffer. None is used in the viewer.

| Worker | Condition | Call bytes for relocation |
|---|---|---|
| 1. `0x1449de960` | T = 0x100 and M in {3, 4, 8, 11, 12} | `E8 88 31 00 00` |
| 2. `0x1449df530` | T = 0x100 and M in {7, 15, 0x603} | `E8 3F 3D 00 00` |
| 3. `0x1449e03d0` | T = 0x100 and either M = 0x607 or M − 0x60b in {0, 4} | `E8 AD 4B 00 00` |
| 4. `0x1449e1200` | T = 0x100 and M − 0x60b in {40, 44, 48, 52} | `E8 D0 59 00 00` |
| 5. `0x1449dc6f0` | T = 0x200 and (C & 0xff) ≤ 4 | `E8 A7 0E 00 00` |
| 6. `0x1449dd4a0` | T = 0x200 and (C & 0xff) > 4 | `E8 50 1C 00 00` |

Other combinations skip these six calls. The table uses an unsigned index
M − 0x60b bounded to 0 through 52 before reading the selector byte.
The parameter table entry `0x1449e40b0` jumps (`E9 1B 5D E0 14`) to
`0x1597e9dd0`, which starts by copying three floats from input offsets 0, 4, 8
to object offsets 8, 12, 16 (`F3 0F 10 02 48 8D 5A 04 F3 0F 11 41 08`).
This parser is also unused by the viewer.

**UNKNOWN binding and sound output.** Installed `1355168291.xml` and `.json`
from data33.rda name the three auxiliary buses below. The separate `.txt` from
data31.rda lists RoomVerb 48620415 and Delay 2180422931 as effects on lines
1190 and 1212. These lists do not pair a bus with an effect or prove the binary
parameters. No BNK payload was extracted or inspected here. Worker recurrences,
the layouts actually played, event counts and playback remain unchecked.
`rust/sound/src/bank.rs::effect` accepts only Equaliser. In
`rust/sound/src/tree.rs`, `effects` reports NOT FOUND and skips the bus when
any effect is unknown. No Rust change.

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01. Subagents rooms/delay/users/refute read 2027-01-01 (deepseek's subagent, not read again by deepseek where say so); parent merged.

### Short answers

- **The three echoes:** `1666979807 FX_MUSIC_REAR_REVERB` and `2094656510 FX_mucho_reverbo` both use the same Wwise RoomVerb FxShareSet `48620415 Have_U_Ever_Been_Outside` (blob 186 B at Init bank 1355168291 offset 46525..46710) — identical parameters, only send routing/level differs; `3197392747 FX_DELAY_EXT_CITY` uses Wwise Delay FxShareSet `2180422931 One_Tap_Quarter_Second` (plugin `0x6A`, 18-byte blob `9a 99 99 3e 00 00 a0 41 00 00 c8 42 00 00 00 00 01 01` = f32 0.3, 20.0, 100.0, 0.0 + u8 1,1). (Bank side from Job 244/264/271; blob values shipped.)
- **Delay whole formula (helper delay + refuter):** Plugin table `0x145e5c848` entry `0x145e5c8b8` {type 3, id 0x6A, create `0x1449a9550`, createParams `0x1449a95a0`}; Delay vtable `0x144f6fb30` Process slot 7 `0x1449a95d0` → core **`0x1449a9be0`** (973 B). Init `0x15977fb90`: `L = (int(fs * f[param+0x18]) + 3) & ~3` samples (rounded up to multiple of 4; shipped 0.3 s → 14400 at 48 kHz, 13232 at 44.1 kHz); channels `i[+0x38]`, feedback flag `b[+0x44]=b[param+0x14]`, if `(arg4&0x8000) && !feedback` drop LFE channel (channels-1). Feedback-distance update `0x15977eb60`: if `b[param+0x14]!=0 && f[param+8]!=0`: `f1=0x144998d30(f[param+8])`, `v1=(20*f1 < -0.6 ? -60/(20*f1) : 100)`, `i[state+0x40]=int(float(i[state+8]) * v1)` (uses line length state+8, not fs). SetParam `0x1449a9840` (props 0..5, >5 returns 31): prop0 `f[+0x18]=i[arg3]` raw bits (seconds, dirty `+0x1d`); prop1 `clamp(f,0,100)*0.01 → f[+8]` feedback (dirty `+0x15`); prop2 `clamp(f,0,100)*0.01 → f[+0xc]` wet/dry mix (note: prop2 does NOT set dirty +0x15 in `short 0x1449a9840`); prop3 `clamp(f,-96.3,0) → powf(10, v*0.05) → f[+0x10]` output linear (dirty `+0x15`); prop4 `b[+0x14]=(f!=0)` feedback enable (dirty `+0x15`); prop5 `b[+0x1c]=b[arg3]` (dirty `+0x1d`). Core per-sample (`state+0xc` write index w, 0..L−1, circular `line[]`): `d = line[w]`; `out = (x*(1-B) + d*B) * C`; `line[w] = d*A + x`; `w = (w+1) % L`; gains ramp linearly per sample over the block of validSamples n from `current + step` to target: `A = feedback*0.01` (forced 0 when feedback disabled), `B = mix*0.01`, `C = 10^(dB/20)`. For shipped blob: A=0.2, B=1.0 (full wet), C=1.0 (0 dB), feedback on, initial line zeros → audible `out = d`, `line = x + 0.2*d`, delay 0.3 s rounded to 4 samples. Refuter corrections: Job 271's effective length / feedback-distance / 117-twin write equation were wrong as above; `param+0x14`/`+0x1c` are proven feedback/LFE gates. **UNKNOWN:** blob→runtime mapping (raw copy `0x15977cca0` obfuscated; only inferred via 117 twin), `0x144998d30` log base (log10 INFERRED), roles of `state+0x40/+0x18/+0x1c` and `buffer+0xc=0x11/0x2d`, tail <4 samples, exact per-sample ramp start; all shipped values lie inside SetParam ranges so clamp on load untestable.
- **Rooms whole formula (helper rooms):** Both buses share the 186-B blob; blob→runtime 200-B param mapping/conversions read in `0x1597e9dd0` (731 B; `powf(10,x*0.05)` levels and the `-0.15` exponent offset on blob `+0x4c`); Init `0x1449db920`, Process dispatch `0x1449db620`, repatch `0x1449e22f0`, final 3-way ramp mix `0x1449e6420`, ER delay builder `0x1597ea3c0`, unit ring skeleton `0x1449e4660`; addresses/bytes/parameter conversions listed in helper answer. **UNKNOWN:** full late-reverb recurrence, full stereo-width cross-mix, filter coefficient formulas, SetParam switch map, pattern table values; same blob for both room buses means only routing/level differs.
- **Shipped uses (helper users; Job 264 table):** `FX_mucho_reverbo` 5,097 sounds of their own (animals, savanna, meadows, stone coast; bus/node example `Animals` from Job 264 report); `FX_MUSIC_REAR_REVERB` 2 sounds of their own (music of the pavilion; `pavilion_music_3d` example from Job 264 report); `FX_DELAY_EXT_CITY` 16 sounds of their own (music of the pavilion, music at buildings); together **366 uses by events** (doc). Exact event IDs/per-echo counts were **NOT verified** in banks this pass (users answer partial; examples are doc leads, not re-extracted).
- **Bottom line for files (parent):** The two room echoes (same RoomVerb blob 48620415) and the delay (One_Tap_Quarter_Second: 0.3 s, 20 dB feedback, 100% wet, 0 dB out) are the three unplayed echoes; implement Delay by the per-sample `out=(x*(1-B)+d*B)*C`, `line[w]=d*A+x`, L=(int(fs*0.3)+3)&~3 formula; RoomVerb parameter mapping/DSP is only partial (late recurrence/stereo width/filters UNKNOWN); examples of shipped users are named from Job 264 but not all re-verified in banks.
- **main scope correction (Codex Astra, Extra High), 2027-01-01 — applies to “Delay whole formula,” “Rooms whole formula,” and the preceding implementation advice:** Today's installed Anno 1800 code confirms Delay core `0x1449a9be0` processes runtime state/buffer through the Process wrapper `0x1449a95d0`; this does not prove that the Init-bank blob maps to the runtime fields shown above. The raw-copy candidate `0x15977cca0` is a 1,788-byte function whose current `short` still reports `NOT UNDERSTOOD`; the shipped blob’s `0.3/20/100/0` values therefore cannot be assigned to runtime A/B/C, and the claimed audible result is not proven. Re-find the core from the Delay plugin-table entry (type 3, id `0x6A`) and Process slot 7. The 189-byte table function `0x1449a99a0`, found at entry `0x144f6fba0`, calls the candidate and returns; this finds the opaque routine but does not reveal the blob mapping. The current Rust sound path only constructs Equaliser bus effects (`rust/sound/src/tree.rs` and `echo.rs`), so neither Delay function is used by viewer output.
- **RoomVerb scope:** Today's installed Anno 1800 code confirms parser `0x1597e9dd0` copies blob fields into the runtime parameter object and converts selected level fields; it is called from `0x1449e40b0`, and the current Rust sound path does not use it. Process `0x1449db620`, found through the RoomVerb Process table entry at `0x144f79570`, dispatches by output-channel layout to separate workers (`0x1449de960`, `0x1449df530`, `0x1449e03d0`, `0x1449e1200`); the current note does not trace every worker end-to-end. Shared helper `0x1449e5800` updates four delay-line lanes and is called from `0x1449dc6f0` and `0x1449df530`, but that helper is not the whole RoomVerb recurrence. These functions are not used by current viewer output, which supports Equaliser only. Keep the RoomVerb DSP recurrence PARTIAL/UNKNOWN; the 117 twin is not evidence for 1800.


### Job 314 addendum — shipped uses re-verified in the live banks (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01; helper users read 2027-01-01 (deepseek's subagent, not read again by deepseek). Counts measured today with rust/sound Bank::read over all 48 live v0x87 root SFX banks + Init 1355168291.bnk (3,890 events; 4 non-v0x87 files v84/v86/stale init skipped; 8 language-folder banks not counted): FX_MUSIC_REAR_REVERB 1666979807 = 7 events, FX_mucho_reverbo 2094656510 = 343 events (339 with default tree::playback), FX_DELAY_EXT_CITY 3197392747 = 17 events; sum 367 event-echo pairs (363 default), 357 distinct events (353 default). Doc's old '366 uses by events' is NOT reproduced (difference UNKNOWN). Examples proven in bank bytes: FX_MUSIC_REAR_REVERB — event wwe_sfx_bld_service_04_lp 2276960949 (bank 3319325792.bnk), node 656769118 own send slot 0 (node +8 dB, send default 0 dB) -> RoomVerb 48620415; bus-send example Play_mus_all_bot_1701 34743413 via bus 261482201 slot 0 Send0 -13 dB (also slot1 Delay -16 dB). FX_mucho_reverbo — wwc_sfx_anm_herds_seal_CL 45919396 (262733697.bnk), node 349856876 slot 2 Send2 -10 dB and bus 949388280 slot 2 Send2 -13 dB, BusVolume +10 dB -> 48620415; also wwc_sfx_anm_zoo_panther 73398309, wwe_sfx_bld_monument_crane_movement 2016273545. FX_DELAY_EXT_CITY — wwe_sfx_bld_celebration_anm_song_forward 372040813 (2949497804.bnk), bus 2115978561 slot 0 Send0 -16 dB -> Delay 2180422931; also wwe_sfx_bld_service_colony02_02_lp 838665778 (2436901765.bnk) bus 2115978561. (supersedes the 'examples from Job 264 not re-verified' caveat in the Job 314 section above; the three buses are AuxBus parent 984691642, effects 48620415/48620415/2180422931.)


### Job 314 addendum 2 — RoomVerb 48620415 whole parameters/formulas [DSP recurrence partial; see main correction above] (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01; helper rooms2 read 2027-01-01 (deepseek's subagent, not read again by deepseek). Both buses 1666979807 and 2094656510 use one FxShareSet 48620415 Have_U_Ever_Been_Outside (Wwise RoomVerb plugin 0x76, 186-byte blob Init bank 1355168291 offset 46525..46710; byte-identical in 2949497804.bnk) — identical parameters; only routing/send levels differ. Blob→200-byte runtime param parser  x1597e9dd0 (731 B; start bytes 48 89 5C 24 08 57; dB→linear pow10(x*0.05) at levels, reverb pow10(dB*0.05−0.15); no clamps on blob load); SetParam  x1449e38f0 (1975 B; ids 0..110); defaults  x1449e3790; Init  x1449db920; Process dispatch  x1449db620; ER builder  x1597ea3c0; ER ring  x1449e4660; delay lengths  x1449d9fd0+ x1449da290; unit alloc  x1449e2bd0; damping coeff  x1449e50d0/ x1449e5010; late network  x1449e5800/ x1449e52b0/ x1449e5cc0; filters  x1449e3330/ x1449e2730+ x1449da400/da990/daf20; final 3-way ramp mix  x1449e6420; repatch  x1449e22f0. Blob 48620415 values (blob off → runtime off): decay T 3.0 s (0x00→+0x08), HF damping D 5.05 (0x04→+0x0c), diffusion 100% (0x08→+0x10), stereo width 90° (0x0c→+0x14), filter1 1.5 dB/210 Hz/Q1.0 (+0x18/+0x1c/+0x20), filter2 −7.5 dB/6830 Hz/Q0.65 (+0x24/+0x28/+0x2c), filter3 −4 dB/8440 Hz/Q1.0 (+0x30/+0x34/+0x38), front/rear/center level 0 dB→1.0 (+0x3c/+0x40/+0x44), LFE −96.3 dB→1.53e-5 (+0x48), dry 0 dB→1.0 (+0x4c), ER 0 dB→1.0 (+0x50), reverb −37 dB→pow10(−1.85−0.15)=0.01 (+0x54), ER/reverb on 1 (+0x99), ER pattern 29 (+0x5c), reverb delay 145 ms (+0x60), room size 75% (+0x64), ER F/B delay 50 ms (+0x68), density 50% (+0x6c), room shape 100% (+0x70), reverb units N=12 (+0x74), tone controls OFF (+0x98=0 → all three filters bypassed), filter positions/curves 3/0,3/1,3/2 (+0x80..+0x94), input center 0 dB→1.0 (+0x78), input LFE −96.3 dB (+0x7c), tuning floats 8,50,2,0.1,0.8,66,15,5,40,100,50 (+0x9c..+0xc4). Formulas: six one-pole coeffs c=1−6.28318548*40/fs (blob +0xbc=40 → 0.994764 @48 kHz); pre-delay L=int(0.145*fs)=6960 @48k; main ring Lmain=int(2^0.75 * min(row29 taps)*fs*0.001); late feed delay i[inst+0x120]=int((0.145+3.0)*fs)=150960 @48k; unit delay times p=(A1−A0)*0.01*Density+A0=8+0.42*Density=29.0 ms, q=(A4−A3)*0.01*RoomShape+A3=0.1+0.007*RoomShape=0.8, base=q*p, top=2p−q*p, temp_k=base+(k/(4N−1))*(top−base), t_k=temp_k*(1+A2*0.01*U_k) with LCG s=s*0x0BB38435+0x3619636B mod 2^32 seed 0x006B4CC7 (U 0..1, jitter +0..2%), L=int(t_k*0.001*fs) made odd and free of small odd divisors (add 2); ER tap scale 2^(RoomSize*0.01)=2^0.75=1.68179, tap delay=int((scale*time−base)*0.001*fs)&~3; damping: e=−3L/(T*fs), g=10^e, c=0.5756462732485116*e (ln10/4), f1= sqrt(1−1/c) if c*(1−D²)>1 else D (blob D=5.05 → f1=5.05 for typical lines), per line t=min(c_L*(1−f1²),0.999), a=(1−t)*g, b=−t; late network 12 units ×4 lines Householder H=I−0.5J (S=y0+y1+y2+y3, y_i'=y_i−0.5*S), sum scaled 1/sqrt(12)=0.288675, damping two-tap nesting t=x1*a+(x0*a+prev*b)*b (exact SIMD recurrence PARTIAL); stereo width t=0.707105994+w*0.00162718899 (180°→1.0, 0°→0.707106), s=sqrt(max(1−t²,0)); blob w=90 → t=0.853553, s=0.521005; final mix dst[i]=gD*dst+gA*A+gB*B with linear amp ramps over n≤256 (gD/gA/gB per-sample step (g1−g0)/n), dry/ER/reverb weights with old/new ramp, center/LFE ×0.707105994. UNKNOWN/PARTIAL: ER table row 29 tap lists ( x144f78d28+29*40) and main-ring numeric length; exact per-sample SIMD recurrence of 4-line FDN; runtime +0x58/inst+0x1b8 meaning; multichannel 0x200 blocks ( x1449dc6f0/ x1449dd4a0); shipped event IDs (see addendum 1 for re-verified bank events).


### Job 314 addendum 3 — Delay tail/buffer/SetParam details (2027-01-01)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01; helper delay read 2027-01-01 (deepseek's subagent, not read again by deepseek). Tail length  x15977eb60: if feedback disabled or A==0 tail=L; else f1=log10f(A) ( x144998d30), 1 = (20*f1 < -0.6 ? -60/(20*f1) : 100), state.tail = trunc(float(L) * v1) (consts 20  x14550dce0, -0.6  x14550e150, -60  x14550e294, 100  x14550dde8; old note 'fs*v1' WRONG — uses L=state+8,  x15977eba4). Shipped A=0.2, L=14400 @48k → tail 61805 samples (1.2876 s); 44.1 kHz L=13232 → 56792. Delay time change (prop 0) sets dirty +0x1d and re-inits lines, not dirty +0x15, so tail not recomputed on that path. Buffer AkAudioBuffer: q[+0]=data, i[+8]=channel config (low byte channels, bit 0x8000 LFE), w[+0x10]=maxSamples, w[+0x12]=validSamples, i[+0xc]=status code; old 'i[+0xc] channel config 17' WRONG. Core tail block  x1449a9bfb..0x1449a9cd4: if status != 0x11 set state+0x18=-1; else if state+0x18==0 && valid==0 skip; elif state+0x18==-1 or valid>0 set state+0x18=state+0x1c=tail; else if tail>state+0x1c add (tail−state+0x1c); avail=maxSamples−valid; take=min(state+0x18,avail); zero avail*4 per channel, set valid=maxSamples; if state+0x18!=0 write status 0x2d ( x1449a9ccd) — old 'return code 45' WRONG. Core gain ramp: first sample of block uses current a0,b0,c0, sample k uses a0+k*step with step=(target−cur)/N (vectorised 4-wide; 4x steps); only floor(n/4) 4-sample chunks processed (tail 1–3 samples skipped if N not multiple of 4, UNKNOWN if Wwise always multiple of 4); feedback disabled zeroes param+8 ( x1449a9cec); after channels state+0x20..+0x2f = 16 B param+8..+0x17 and state+0x30..+0x37 = 8 B param+0x18..+0x1f (verbatim; old 'double accumulator' WRONG). Init  x15977fb90: L=(trunc(fs*delay)+3)&~3, channels u8(cfg), if cfg&0x8000 && !ProcessLFE drop LFE (channels−1), allocate ch arrays of L floats zeroed, return 1; 0 channels return 2. Wrapper  x1449a95d0: dirty +0x1d →  x15977fb90 then if return 1 clear lines  x159780810 (memset 0, write pos 0), clear dirty; dirty +0x15 →  x15977eb60; then core. Defaults  x1449a9800: 0.5 s, feedback 0, mix 0.5, output 1.0, flag4 0 dirty1, flag5 1. Raw blob→param copy  x15977cca0 obfuscated in 1800; 117 twin  x144f89ec0 readable (same layout): delay raw bits, feedback*0.01, mix*0.01, output powf(10,dB*0.05), flags +0x10/+0x11, dirty +0x15/+0x1d. Prop2 (mix) does NOT set dirty +0x15 (old note WRONG). Shipped Delay example: event 838665778 wwe_sfx_bld_service_colony02_02_lp (BNK_SFX_africa_service 2436901765) → Sound 360581744 → bus 2115978561 building_and_events → AuxBus 3197392747; also pavilion_music_3d bus 261482201; BNK_VO_murmur 4028561937 (4 language copies) direct nodes (17 each, e.g. 1214625316 wwe_voc_mur_mercier).

## Job 325 — Both games: the sounds of the mouse in build mode (2027-01-01, partial)

deepseek (DeepSeek V4.1 Flash, Max), 2027-01-01. Subagent piece read 2027-01-01 (`deepseek's subagent, not read again by deepseek`); parent merged. **Partly:** triggers NOT FOUND for 1800 ActiveSounds (event 0)/downgrade direct, 117 `BLD_MoveSuccess` 14 / `BLD_Copy` 31 / `BLD_Downgrade` 24 / `OBJ_Select` 12 / `OBJ_DestroyOrKill` 6 / damage stages; Wwise bank-level volume curves not decoded; 1800 250 m gate `0x14076b530` lookup semantics unclear; exact 31-row Sound menu picture not seen (rows cover all 117 building SoundEmitter leaves + 1800 counterparts).

**Anno 1800** — dispatcher `0x140db97c0(out, assetGuid, tmpl, event u16, variant u16)` single switch `0x140db9ac6`; offsets by `bytes` today: event 0 `+0x10 ActiveSounds`, 1 `+0x70 BuildFailed`, 2 `+0x88 BuildMoveStart`, 3 `+0x58 BuildSuccessful`, 4 `+0xd0 BuildUpgrade`, 5 `+0xe8 BuildUpgradeFailed`, 7 `+0x28 DestroySounds`, 8 `+0x160 Vehicle/MovementStart`, 9 `+0x178`, 10 `+0x190`, 11 `+0x1a8 Projectile*`, 12 `+0x1c0`, 13 `+0x1d8 WeaponActivation/Deactivation`, 14 `+0x40 SelectionSounds`, 15 `+0x1f0 SpawnSounds`, 16 `+0x220 ProductionSounds`, 17 `+0xa0 BuildMoveSuccess`, 18 `+0xb8 BuildMoveEnd`, 19 `+0x250`, 20 `+0x268`, 21 `+0x280 IncidentFire/Riot/Illness`, 22 `+0x2b0 BuildingRuined`, 23 `+0x2c8 BuildingRepaired`, 24 `+0x298 ExplosionOneShots`, 25 `+0x148 BuildCancelWaypoint`, 26 `+0x130 BuildAddWaypoint`, 27 `+0x118 BuildDowngrade`. MP branch `0x140db9883` (key event−3): 3→`+0x2e0`, 17→`+0x2f8`, 4→`+0x310`, 7→`+0x328`, 23→`+0x340`, 27→`+0x358`; invalid session (0/8) with variant ≠ 0xffff returns empty (`0x140db9a84`). Object play `0x140db8630` (gate `f6 41 28 20` at `0x140db865c`, dispatcher at `0x140db8695`; event 14 goes to `0x14076c340` UI/selection, others `0x140db8770`→`0x140c427f0` 3-D on comp 665); global play `0x14076b0f0(soundMgr−8, Audio GUID, globalObjIndex, 0, 0)` (table `0x1450d98c0`: 0 GUISound, 2 BuildModeStreet, 12 MultiAction; no gain arg).
- Build-mode rows:
  - `ConstructionSounds/BuildSuccessful` event 3: set down `0x1408c3e30` at `0x1408c5323` calls `0x140db8630(comp665,3,variant)` unless flags bit0 (`0x1408c531c`); also `0x140b0b6f6`, `0x140b442f7`; per building/module (`BuildGameObject`), row/area >1 also one batch event 3; `ConstructionSounds/BuildSuccessfulUnique` (+0x100) appended behind 3 by `0x140dba37b..455` when list non-empty, session valid, variant≤15, `0x140c57470(...)==0` (only asset 601470 Dockland-Main Audio 269580), once per savegame.
  - `BuildFailed` event 1: refused placement `0x140b2e770` at `0x140b2f0d9` calls `0x140db8630(comp665,1,0xffffffff)` when refusal mask≠0 (`0x140b2f032`) and `b[arg3]==0` (`0x140b2f026`; ghost tick `0x140b2c650` arg3=1 per frame, arg3=0 from mouse router `0x140b34670` at `0x140b347dd`); quota fail `0x140b30390` at `0x140b304dd`; module-list removal `0x140b44350` at `0x140b443d4`; once per refused click/module; batch helper `0x140b42d50` event `2*flag+1` on global 2.
  - `BuildMoveStart` 2 / `BuildMoveEnd` 18: slot 24 `0x140b2a630` at `0x140b2ae72` / `0x140b2a78b` per hand object.
  - `BuildMoveSuccess` 17: `CGameObject::BuildMove 0x140c16d20` at `0x140c1793f` when `(arg6>>1)&1` and comp 665; callers `0x140b30840`/`0x140b30923`, `0x140c18180`/`0x140c18695`, `0x1414eda10`/`0x1414edc5f`; multi commit `0x140b47cb0` at `0x140b48989` posts batch event 17 if `record+0x58!=0` else 3.
  - `BuildUpgrade` 4 `0x140c1b9c0`/`0x140c1bac4`; `BuildUpgradeFailed` 5 `0x140c1b1d0`/`0x140c1b2c3`/`0x140c1b39f` and `0x14027b9b0`/`0x14027bf57`.
  - `BuildDowngrade` 27: no direct `0x140db8630` caller; batch MultiAction only `0x140c1c1e0`/`0x140c1c33c` (linked change GUID from UI) and `0x14027b9b0`/`0x14027caca` (`i[rect+0x15c]==2 ? 23 : (home_10!=0 ? 27 : 4)`).
  - `ConstructionStreetSounds/BuildAddWaypoint` 26 `BuildCancelWaypoint` 25: `0x140b42c40` at `0x140b42c9e` event `(arg3^1)+25`; plays via `0x14076b0f0(...,2,0,0)` at `0x140b42cd3`; callers `0x140b39ce0`/`0x140b39d79`, `0x140b40260`/`0x140b4056a`; per waypoint; 25 has 0 assets fill it → silent as shipped.
  - Non-SoundEmitter: `SessionSoundConfig/PipettePick` (+0x24) `0x140281d40`/`0x14028269a`, stamp `0x14028248f`, multi `0x140282ae0`/`0x140283436`, Audio 9818392 `wwe_sfx_aui_pipette`, global 0; `UISoundConfig/BuildModeRotateSound` (+0x33c) `0x140b42b40` reads asset 9899003, plays Audio 214788 `wwe_sfx_aui_check` global 0 at `0x140b42b9a`; `ConstructionModeEnd` (+0x2bc) `0x140b42fd0`/`0x140b4303b`, Audio 214627 `wwe_sfx_aui_deselect`.
  - `DestroySounds` event 7 single `0x140c14650`/`0x140c14892` when flags bit5 and `b[obj+0x58]&0x21`, rect >1 `0x14027e880`/`0x14027f0f6` `0x14076b270(...,7)`, helper `0x140b42e80`/`0x140b42f13`.
  - `SelectionSounds` 14 (corrected: selection is event **14** `+0x40`, `0x1408decf0` at `0x1408df8ac`; events 12/13 are WeaponActivation/Deactivation): once per selection, 3-D on selected comp 665, reader `0x1420dcf03`/`0x1420dd1c1`; `BuildingRuined` 22 `0x140cf0090`/`0x140cf075a`; `BuildingRepaired` 23 `0x140cf0ed0`/`0x140cf1604`; `ActiveSounds` 0 no caller passing 0 found among 31 callers NOT FOUND; incident 19/20/21/24 not mouse (`0x140aba110`/`0x140aba9c6`, `0x140ac3af0`/`0x140ac3dfb`); MP lists 0x2e0/0x310/0x328/0x2f8/0x340/0x358.
  - Batch `0x14076b630`: gate `0x14076b530(&pos, assetGuid)` at `0x14076b76a` (session lookups + squared distance to `0x140231840()` point `+0x38` ≤ 62500 = 250 m; exact lookup UNKNOWN); ground pos `0x14116dda0`/`0x1407340b0`; then `0x14401ff80(engine, wwise(200918), countBuild, "MultiAction")` at `0x14076b7cc` and RTPC 200919 countBlueprint at `0x14076b7f2`; blueprint switch `0x14076bda0(engine, i[cfgS+0xbdc], choice, "MultiAction")` at `0x14076b83b`, choice formula `arg8!=0 ? +0xbe0 : (arg7<=0 ? +0xbec : (arg6<=0 ? +0xbe0 : +0xbe8))` (`0x14076b7ff..82e`); event list `0x140db9730`; each GUID `0x14076b0f0(arg1, guid, 12, 0, 0)` at `0x14076b893`; handler `0x14152f710` calls at `0x14152f97b` from command `0x14076b270` (`0x140b2d460`/`0x140b2e3c8` area event 3; `0x14027e880`/`0x14027f0f6` event 7; `0x140b47cb0`/`0x140b48989` 17/3; `0x140c1c1e0`/`0x140c1c33c` 27; `0x14027b9b0`/`0x14027caca` 4/23/27).
  - Loudness: no trigger passes a gain; 3-D object events on comp 665/emitter (Wwise Audio, default 9818759/9818760 MaxAttenuation 170); global events on global Wwise objects 0/2/12; batch sets RTPC 200918 countBuild, 200919 countBlueprint, switch group 200783; 2-D global unpositioned.

**Anno 117** — dispatcher `0x143662160(out, assetGuid, tmpl, event u16)` (4 args; variant `w[q[thread+0x88]+0x198]` `0x1436621d0`; local id `0x142e0e370`; invalid session `[0x14746ec98]` 0/8 with non-0xffff returns empty `0x143662473`); single switch `0x14366228b`: 0 `+0x10 OBJ_Active`, 1 `+0x88 BLD_BuildFail`, 2 `+0xa0 BLD_MoveStart`, 3 `+0x70 BLD_Build`, 4 `+0xe8 BLD_Upgrade`, 5 `+0x100 BLD_UpgradeFailed`, 6 `+0x28 OBJ_DestroyOrKill`, 12 `+0x58 OBJ_Select`, 14 `+0xb8 BLD_MoveSuccess`, 15 `+0xd0 BLD_Cancel`, 16 `+0x4e8`, 17 `+0x500`, 18 `+0x518 Incident*`, 19 `+0x560 OBJ_RuinedOwned`, 20 `+0x5a8 OBJ_Repaired`, 21 `+0x548 BLD_ExplosionOneShot`, 22 `+0x190 BLD_StreetWaypointCancel`, 23 `+0x178 BLD_StreetWaypointAdd`, 24 `+0x130 BLD_Downgrade`, 29 `+0x5c0 OBJ_Repairing`, 30 `+0x148 BLD_Rotate`, 31 `+0x160 BLD_Copy`, 50 `+0x40 OBJ_SelfDestroy`, 51 `+0x590 OBJ_RuinedByCombat`, 52 `+0x118 BLD_BuildNewUnique`, 53 `+0x5d8 OBJ_ConnectedToStreet`, 60 `+0x6a0 OBJ_DamageStage_01`, 61 `+0x6b8 DamageStage_02`, 63 `+0x578 OBJ_RuinedNotOwned`, 64 `+0x530 BLD_IncidentTremor`. MP switch `0x143662229` (key event−2): 2→`+0x608`, 3→`+0x5f0`, 4→`+0x638`, 14→`+0x620`, 20→`+0x668`, 24→`+0x680`, 50→`+0x650` (fallback single `+0x40` at `0x14366231f`). Object play `0x143661740` (gate `b[comp+0x10]&8` at `0x143661761`, dispatcher `0x143661794`; event 12 → `0x142ff9240`→`0x14e20a790` (protected part, body not read); others `0x143661880` jmp `0x14fc95b50` (protected part)). Global batch `0x143515ce0(kindOrdinal, event, assetGuid, pos, countBuild, countBlueprint, blueprintFlag)`: kind 2 BuildModeConstruct, 3 BuildModeDestruct, 4 BuildModeWaypoint (table `0x145658be0`, index 0-based item ordinal of `GlobalSoundGameObjects`; >17 default `0x145658c70`; `0x143515e22`); RTPCs from SessionSoundConfig `+0x958/+0x95c` (`0x143515dbc..e0d`, 32807 `gp_ui_place_count_bld`, 32808 `gp_ui_place_count_blueprint`) set via `0x1445a4ee0` at `0x143515e6b`/`0x143515ea1`; blueprint switch group `+0x38`, choices `+0x3c` on / `+0x40` mixed / `+0x44` off from SoundEmitterConfig 43597 record via `0x14c6e6240` (protected part) at `0x143515eae..ecf`, applied `0x14e2024a0` (protected part) at `0x143515eee`; material switches at pos via `0x1432603e0` twice and protected `0x15221c0f0` (`0x143515f48..12`); event list `0x1436620e0`; play each GUID via `0x14e1f4230` (protected part) at `0x14351605a`.
- Build-mode rows:
  - `ConstructionSounds/BLD_Build` event 3: `0x143150c30` at `0x143151c62` calls `0x143661740(comp733, asset, 3)` unless flags bit0 (`0x143151c3e`); also `0x1432e9500`/`0x1432e993a`; batch kind 2 `0x1435163b0`/`0x1435164e9` `0x143515ce0(2,3,asset,avgPos,count,0,0)`, `0x143516190`/`0x1435161fb` event `2*flag+1`, `0x14415a410`/`0x14415a6d4` event 1/3; per building placed, row/area one batch; `BuildNewUnique` (+0x118) appended behind event 3/4 by dispatcher `0x1436635f9..6e7` when session valid, `0x1426f3690(assetGuid)==0`, variant≤15, `+0x118` non-empty; per-player block via protected `0x1501c7310` (`0x14366367a`).
  - `BLD_BuildFail` 1: `0x143505080` at `0x143505718` plays `0x143661740(r26, asset, 1)` on preview comp 733 when `i[arg2+4]!=0` (`0x143505683`) and warning path `b[arg3]==0` (`0x143505679`); from `PlaceObjects 0x143501570` (`0x143501a4e`, `0x143501a6a`); quota `0x143506260`/`0x143506624`.
  - `BLD_MoveStart` 2: `0x142fd9a60` (vtable `0x1456f6180`) loops objects `+0x48`, at `0x142fda061` event 2 on each comp 733, then build mode 117653 (`0x142fda07c`).
  - `BLD_MoveSuccess` 14: trigger NOT FOUND below boundary (36 refs of `0x143661740` none passes 14; only protected callers `0x14d552610`/`0x14d5528a9`, `0x14f1be8b0`/`0x14f1be930`, `0x14ff80a70`/`0x14ff80c9c`); data ready (367 assets/69 templates); inferred per moved building.
  - `BLD_Cancel` 15: `0x143509800`/`0x143509a41` `0x143515ce0(2,15,asset,pos,1,0,0)` when arg4==2 then leaves; other `0x143152530`/`0x14315258d`, polygon `0x14350cce0`/`0x14350ce53`/`0x14350d04c`; once per cancel/leave (count 1).
  - `BLD_Upgrade` 4 `0x143606ce0`/`0x143606df6`, `0x143384ec0`/`0x143385284`; `BLD_UpgradeFailed` 5 `0x14369fc00`/`0x1436a006c`; `BLD_Downgrade` 24 trigger NOT FOUND below boundary (only protected callers; data 200 assets/161 default 43976); `BLD_Rotate` 30 slot 28 `0x1434fd4d0`/`0x1434fd6e5`, preview `0x143505b00`/`0x1435060a2` when direction changed (`b[tool+0xd1]==0` at `0x14350607a`), finalization `0x14351b640`/`0x14351dad5` when record `+0x58` differs, further `0x1437063e0`/`0x143706590`; once per turn/direction change; `BLD_Copy` 31 trigger NOT FOUND below boundary (pipette `0x14350be10` no sound call; only protected callers; default 43982; inferred pipette).
  - `ConstructionStreetSounds/BLD_StreetWaypointAdd` 23: graph tools `0x143544ee0`/`0x14354500f`, `0x14354cc60`/`0x14354cd7d`, `0x1435540b0`/`0x1435541df`, `0x14355b670`/`0x14355b78d`, `0x143562a90`/`0x143562bad`, `0x14356a1d0`/`0x14356a2ff` call `0x143515ce0(4,23,asset,pos,count..)`; default 43811 `evt_ux_3d_construction_street_waypoint_add_start` (IsLooping 1); per waypoint set. `BLD_StreetWaypointCancel` 22: `0x14f98c570` at `0x14f98c5d5` (protected part) calls `0x143515ce0(4, (arg5^1)+0x16 = 22/23, asset, pos, arg4^1, arg4, arg4)`; caller `0x143516120`; default 43812; per taken-back waypoint.
  - `OBJ_SelfDestroy` 50: `0x14337fdb0` bit5 gate, `0x14337ff3d` thunk `0x1433838a0` → `0x14f1be8b0` (protected part); recursive modules `0x1433821db` flags `&0xffff7fff` keeps bit5; multi-target rect loop end `0x142fe05f6` → `0x142ff76c0` → `0x14e1f6180` (protected part) event 50 at avg pos N−B/B/0; MP list `+0x650` fallback `+0x40`; per object/module + rect batch.
  - `OBJ_Select` 12: event 12 branches to global `0x142ff9240`→`0x14e20a790` (protected part); no below-boundary caller passes 12 (35 callers checked) — trigger NOT FOUND.
  - `OBJ_Active` 0: `0x143662040`/`0x1436620c1` when armed: `b[obj+0xb4]&1`, template resolves, `(comp+0x10)&2`, `&4==0`, `&0x10==0` (`0x14366207e..b2`), Health comp 386 ruin flag `0x14372edd0`==0; called from `0x143661630` event 8 when change bit0 0→1 (`0x14366168d..98`), `0x143387d90`, `0x1437b1290`, `0x144140c20`, protected `0x150074f60`; once when armed.
  - `OBJ_ConnectedToStreet` 53: `0x143661630` event 9 at `0x14366169f..6f6` when `(old state+4)&4` set and new clear and owner equal (`0x1433886e0`, `0x1436616e4`); once when street connects.
  - Ruined 19/63/51: `0x1437b09a0`/`0x1437b0e2a` variable v14 (weapons→51, else owner→19 else 63); `OBJ_Repaired` 20 `0x1437b1290`/`0x1437b17c0`; `OBJ_Repairing` 29 `0x14372ee10`/`0x14372ef66`; incidents 16/17/18/21/64 not mouse (`0x143783cc0`/`0x143783d33` event `w[arg1+2]`; explosion 21 list +0x548 no asset fills per old note); damage stages 60/61 triggers not re-read UNKNOWN; MP 7 lists as above.
  - Protected 117 parts touched: `0x14fc95b50` object play, `0x14e1f4230` global play, `0x14e20a790` select play, `0x14f1be8b0` single demolish play, `0x14e1f6180` multi demolish batch, `0x14f98c570`/`0x14f98c5d5` waypoint cancel caller, `0x14d552610`, `0x14ff80a70` callers of `0x143661740`, `0x14c6e6240` SoundEmitterConfig record, `0x14e2024a0` blueprint switch, `0x15221c0f0` material switches, `0x1501c7310` per-player block BuildNewUnique — marked (protected part), bodies not read.
  - Loudness 117: same shape: object events 3-D on comp 733 (protected play body); global batch `0x143515ce0` on kind's global object (2/3/4) with RTPCs 32807/32808 (`0x1445a4ee0`) + SoundEmitterConfig switch group `+0x38`/choices `+0x3c/+0x40/+0x44` + material switches at pos; actual dB/curves inside Wwise events/bank (not decoded); defaults MaxAttenuation 170 (e.g. 43979/43980).

**Gaps/NOT read:** exact 31-row picture's object/asset not identified; triggers listed above NOT FOUND/UNKNOWN; Wwise event internals; 1800 tree brush BuildSound `0x140298f60`/`0x14076b930` not re-read; `0x14076b530` lookup semantics not decoded; no frame/sound heard.

**Resource mapping only — confirmed against today's installed data (files (Codex Astra, Extra High), 2027-01-01):**
- 1800 Audio 9818759 / WwiseID 40107473 is included by bank 900779387 (`BNK_UI_main`): 8 `IncludedMemoryFiles` IDs: 128216359, 212056341, 218226852, 325652640, 671084909, 934138142, 1000738355, 1055795990.
- 117 Audio 43888 / WwiseID 3848772124 is in bank 1412296107 (`BNK_NONPREPARED`): 12 `MediaRef` rows, 6 distinct IDs (112096477, 151665706, 205997741, 485080599, 757178311, 925298954); each matches a `Media/File` ID in that bank's installed XML.
- Rust source path checked: `rules_1800.rs` uses `bank_list.rs` for event-to-bank lookup; `rules_117.rs` reads the Audio WwiseID and listed banks; `Bank::media` resolves media IDs. This validates metadata mapping only, not bank-binary contents, which candidate plays, or any trigger/action behavior.

## Independent Anno 1800 placements

Files (Codex desktop, Astra, Extra High), confirmed 2027-01-01 in installed Anno 1800
and today's raw instructions. Consumer `rust/sound/src/library.rs::set_without`.
The test uses the shipped sound banks and the viewer mixer. No recording of the running game.

1. **Owner and position.** In the component setup, `0x140dba69b` registers the owner and
   `0x140dba700` calls the position path. Find it from `SoundEmitterDummy` at
   `0x140db8483`, lookup at `0x140db84ba`, alternate query at `0x140db852d`,
   owner coordinates at +0x40..+0x48 on the fallback at `0x140db853e`, and submission at
   `0x140db8571`. We use the supplied placement. A complete match to the dummy transform
   and the alternate query remains UNKNOWN.
2. **Active loops.** The start call at `0x140db93dd` requests list zero, which reads the
   +0x10..+0x18 vector at `0x140db9ac8`. Per event, `0x140db86e3` calls the dispatcher.
   Find `4C 8B 43 08` at `0x140db879b`, owner from component+8, before the call at
   `0x140db87c6`. The callee looks up that object in session+0x98 at `0x140c4286e`.
   The nonzero Audio+0x14 branch (`80 7F 14 00 75 42` at `0x140c428b0`) appends a
   loop entry, `48 89 04 CF` at `0x140c4291b`. The owner's list starts at +0x20
   with count at +0x38 and 8 bytes per item. Thus two owners may queue the same event.
3. **Clustering.** Before playback `0x140c41072` calls the group pass, which calls the
   candidate check at `0x140c42deb`. Match the event (`39 08 0F 85` at `0x140c43394`).
   For candidate p and listener e, exclude if D² > sum over XYZ of (p - e)²
   (`0F 2F C1 0F 87` at `0x140c43442`). With m = sum(p_i)/n after adding p,
   reject if any sum over XYZ of (p_i - m)² > R² (`0F 2F CE 77 40` at `0x140c435b0`).
   D is ClusteringDistance and R is ClusterRange in metres. Find ClusterRange and
   ClusterCount at `0x142070f02` and `0x142070f18`, offsets +0xcc and +0xd0. The copy
   at `0x140c3b643..652` puts count at +0xc and range at +0x10. The count check
   (`48 39 81 A8 00 00 00 0F 82` at `0x140c3b8a1`) rejects n < ClusterCount.
   This patch leaves `crowd.rs` and all events already handled by `gathered` alone.
4. **Independent playback.** After grouping, `0x140c410a5` resolves the object and
   loop index. Look for the owner lookup at `0x140c45e77`, index check against
   +0x38 at `0x140c45ec4` and entry = base + 8 × index (`48 8D 3C C1` at
   `0x140c45f4c`). The consumer at `0x140c411ed` calls the position routine which
   sends the record's +0x10 position at `0x140c4504d` (`E8 9E B6 3D 03`).
   `4D 8B 46 08` at `0x140c41200` loads that record's +8 object ID before
   `0x140c4120a` calls `rdse::CSoundEngine::PlaySoundEffect`. The identity used
   for playback follows the object through to the consumer. A CFG path alone loses it.
5. **Voice limits.** The separate pass at `0x1449fa328` calls a group check that
   skips a zero limit (word +0x10, branch `0x144a035a0`) or count at +8 <= limit
   (`0F 86 35 01 00 00` at `0x144a035af`). An excess can reach the call at
   `0x144a036c6`. No change to `Mixer::fates` or gain. Full ranking parity UNKNOWN.

**Viewer.** The 0.0.20 log at 21:55:16.086 reports the four-asset cutoff for three
more buildings. Main already removed that cutoff. Separately, `plays::heard_in_scene`
combines repeated CFGs, storing additional positions in `Asked.also`. Before this fix
the surroundings and groups saw these positions but independent ambient events used
only the first. Now each additional position gets its own timeline for looped Anno 1800
ambient events outside the gathered set. Cues, one-shots, per-CFG play state, crowd
selection and Anno 117 stay unchanged. `desk/sounds.rs` replaces the set on Object,
so active sounds can restart. Off, resting or hidden playback and zero work share can
mute the scene. Neither the event name count nor the gain alone proves audible output.

**Installed check.** Run `cargo test -p anno_sound scene_placements -- --ignored --nocapture`
with ANNO_1800 pointing to the installation. For heavy_04 the two active loops were
214813 (R 10, D 9, count 2, cluster 214811) and 206298 (R 8, D 7, count 2, cluster
206299). At x = ±15 m the former scene path had four timelines versus six for separately
submitted placements. After the change both paths had six. At x = ±11 m neither event
qualifies for a cluster either. The test counts nonzero direct samples per exact XYZ
after voice gain and fades, before reverb, and nonzero final stereo output separately.
At each eye [x,3,4] it renders 12 consecutive 2,400-frame blocks at unity volume.

| Eye x in order | Left | Right | Both in one block | Output |
|---|---:|---:|---:|---:|
| -11 | 12 | 0 | 0 | 12 |
| 0 | 12 | 12 | 12 | 12 |
| 11 | 1 | 12 | 1 | 12 |
| 100 | 0 | 1 | 0 | 1 |
| -11 | 12 | 0 | 0 | 12 |

**Open.** The near pair at ±6 m creates two groups. The viewer still chooses one
nearest individual for each group when members separate. Matching that choice to the
game remains UNKNOWN. With default Play, replacing the right building at +11 with
heavy_10 or electricity_01 produced event names but no nonzero direct samples at its
position in those 60 blocks. Neither production state nor the bank decision behind
that result is established. No OS endpoint, live viewer or island run in this check.

## Cluster members and individual loops

Files (Codex desktop, Astra, Extra High), confirmed 2027-01-01 in Anno 1800.
This supersedes the nearest-only limitation above. The game suppresses the individual
loop of **each accepted member**. Another building with the same sound can keep playing.

1. The near test for an existing group compares D² with squared distance as above.
   At `0x140c43255` (`0F 2F C1 76 11`) the branch skips removal for D² <= distance².
   Otherwise `0x140c43263` calls the member removal helper. At `0x140c4369f` the count
   check from the preceding section must succeed. The failure branch at `0x140c436a6`
   bypasses the following member loop.
2. Find the callback table via `48 8D 05 65 DC 4C 04` at `0x140c436e4`.
   For each member (`0x140c43720` copies the key and `0x140c437a6` loops), the call
   `FF 50 10` at `0x140c43763` uses slot 2, table `0x145111350` + 0x10. The thunk
   `0x140c92dc0` loads the captured tree from +8 and jumps to `0x140c7dc50`.
   Here `4C 39 48 20` at `0x140c7dc73` compares owner +0x20 and `39 48 28` at
   `0x140c7dc7e` compares event index +0x28. A hit decrements the size at
   `0x140c7dcb4` and unlinks the node at `0x140c7dcbe`. It does not erase by GUID.
3. The post-group playback loop checks the surviving tree with these same keys at
   `0x140c41157` and `0x140c41162`. Missing keys skip playback, as does already
   playing (`41 80 7F 04 00` at `0x140c4119e`). After the position and play calls
   above, `0x140c4120f` sets that loop's +4 flag. The branch `0F 85 01 FE FF FF`
   at `0x140c41289` returns for the next owner/index until the sentinel.

`library.rs::gathered` now stages one Anno 1800 seat per placement using its own CFG
and parameters, alongside the cluster seats. If preparation fails the partial set
is discarded. `crowd.rs::heard` marks every member outside a sounding group individually.
`Stands::follows` supplies presence to the existing gain and limit paths. No change to
thresholds or limits. Viewer groups are still formed at scene creation. Dynamic movement
between groups, updating aggregate parameters after membership changes, exact silent
timeline phase on re-entry and performance with large crowds remain unverified.

**Installed regression.** Run `cargo test -p anno_sound scene_ -- --ignored --nocapture`
using ANNO_1800. Four heavy_04 objects at x = -4, 4, 30, 36, y = z = 0 form two pairs
per event. With the eye at [0,1.5,2], the first pair is near enough to leave both
groups and the second remains together. The same 12-block direct sample test as
above yielded left/right/both/output 12/0/0/12 before and 12/12/12/12 after.
The original ±11 test still passed. The synthetic group test also checks a permanent
outlier plus an active group, dissolution, exact distance equality and rejoining.

**Different buildings.** A separate local probe used `Library::set` with one installed
CFG at [11,0,0], ear [11,3,4], default Play then sequence 3000, 60 blocks of 2,400
frames, ambient timelines only. Counts are candidate bank voices on the named loop
and nonzero direct blocks at that position across the ambient mix.

| CFG | Loop GUID | Default sequence | Default voices / blocks | 3000 voices / blocks |
|---|---:|---:|---:|---:|
| heavy_04 | 206298 | 1000 | 34 / 60 | 31 / 60 |
| heavy_10 | 239321 | 0 | 0 / 0 | 26 / 29 |
| electricity_01 | 200832 | 1000 | 0 / 0 | 34 / 60 |

At zero Productivity the latter two banks produced no candidates for the named event.
`tree.rs::tells_silence` reported that changing parameter 4245494245 alone could lift a
voice above the quietest threshold. Its first successful sample, 0.5, is a diagnostic
probe value only. Twelve blocks in a separate run missed all heavy_10 output even
with 3000 selected. Counts depend on timing and the selected recordings.

**Game state boundary.** Find Productivity by `BA E5 19 0D FD` at `0x140db8334`.
The branch with component 338 reads its sequence through +0x18 at `0x140db82e1`
and compares with the sequence table +0xf7c at `0x140db82fa`. Equality also needs
`0x140c1d040` called at `0x140db8306`. With component 338 present, that helper
tests (byte at +0x28 AND 5) == 5 at `0x140c1d05c` (`0F B6 40 28 24 05 3C 05`).
Both true selects 100 at `0x140db830f`, otherwise zero at `0x140db8319`.
This describes only that branch. `rules_1800.rs::playing` uses the work sequence
alone as the viewer's approximation. The scene lacks the verified runtime component
flags. No forced productivity, substituted sequence or volume change. No live
game audio, speaker, island or Anno 117 playback comparison.
