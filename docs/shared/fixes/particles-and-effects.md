# Particles and effects (Anno 1800 + Anno 117)

Particle effects: fire, smoke, sparks, spray, refractive particles.

Inside a section, entries are in the order they were written; a later one can correct an earlier one.

## Contents

- [Open issues](#open-issues)
- [How effects are drawn](#how-effects-are-drawn)
- [Which effects are shown](#which-effects-are-shown)
- [Oil and other refractive particles (2026-12-21)](#oil-and-other-refractive-particles-2026-12-21)
- [Effects on people and vehicles (2026-12-21)](#effects-on-people-and-vehicles-2026-12-21)
- [Missing fire and lamps (2026-12-22)](#missing-fire-and-lamps-2026-12-22)
- [No fire on torches: time of day (2026-12-22)](#no-fire-on-torches-time-of-day-2026-12-22)
- [117 Volcano: eruption, phase effects and lava (2026-12-22)](#117-volcano-eruption-phase-effects-and-lava-2026-12-22)
- [Damage fires on intact buildings and ships (2026-12-22)](#damage-fires-on-intact-buildings-and-ships-2026-12-22)
- [Effects without a model: River's lava splashes (2026-12-23)](#effects-without-a-model-rivers-lava-splashes-2026-12-23)
- [Broken pieces that fly apart, Anno 117 (2026-12-24)](#broken-pieces-that-fly-apart-anno-117-2026-12-24)
- [Smoke in the scene: soft edges, wind and lamps, both games (2026-12-24)](#smoke-in-the-scene-soft-edges-wind-and-lamps-both-games-2026-12-24)
- [Streams: water, sparks, flames and trails, both games (2026-12-24)](#streams-water-sparks-flames-and-trails-both-games-2026-12-24)
- [Shadows on smoke, both games (2026-12-24)](#shadows-on-smoke-both-games-2026-12-24)
- [Smoke that stays behind, both games (2026-12-24)](#smoke-that-stays-behind-both-games-2026-12-24)
- [Normal maps of effects, both games (2026-12-24)](#normal-maps-of-effects-both-games-2026-12-24)
- [Effect pictures in full size, both games (2026-12-24)](#effect-pictures-in-full-size-both-games-2026-12-24)
- [Fire and lamps on a joint, both games (2026-12-24)](#fire-and-lamps-on-a-joint-both-games-2026-12-24)
- [Lamps and effects moved by their own steps, both games (2026-12-24)](#lamps-and-effects-moved-by-their-own-steps-both-games-2026-12-24)
- [Smoke, steam and fire of objects in the Rust program](#smoke-steam-and-fire-of-objects-in-the-rust-program-2026-12-26)
- [Explosions, impacts and fireworks: which one plays](#explosions-impacts-and-fireworks-which-one-plays-2026-12-26)
- [Destruction explosions, both games (2026-12-26)](#destruction-explosions-both-games-2026-12-26)
- [The Anniversary Rocket's firework stands high above its platform: shipped so (Anno 1800, 2026-12-28)](#the-anniversary-rockets-firework-stands-high-above-its-platform-shipped-so-anno-1800-2026-12-28)

## Open issues

- OPEN (effects, from audit_effects): engine particle features the viewer does not draw, by reach: wave / churn materials (the 126 skipped emitters counted refractive ones too; those are drawn since 2026-12-21). **[Job 189, 2026-12-29: "126" is a stale audit count; current skip is per wave/churn material in `rust/render/src/particles.rs:432-463`; see "Job 189".]** Reading is complete: every .rdp parses and every CFG entry is collected.
- OPEN (particles, approximations): (shadows, soft edges and wind since 2026-12-24, 1800 night darkening since 2026-12-22), over-sky translucent sprites blend in display space, wave / churn materials skipped (they draw into the game's water surface); refractive ones are drawn since 2026-12-21.
- SOLVED in the Rust program (2026-12-26, version nine), from "Oil and other refractive particles": ground decals come before them in both games, 117 bends before glass, 1800 after it. See "Hot air in the Rust program" below.
- OPEN, from "Effects on people and vehicles (2026-12-21)": lights on actors are still not collected. Held effects of figures placed without a feedback script (the naumachia rowers) stay at their old place. The dust of residence_colony_02_tier01_normal_m_02 hangs on a broom the person does not hold and is left out.
- People's effects and lamps in the Rust program (`shows`, 2026-12-28): the two lines around this one describe the Python program. In Rust each
  begins with that part of the person's script whose sequence shows it (`rust/files/src/parts.rs` `person`, `rust/app/src/smoke.rs` `now`,
  `rust/app/src/lamplight.rs` `of`). COUNTED over all 3,309 scenes of both games, seen within the first minute
  (`what_joints_and_people_carry`): Anno 1800 172 of 189 effects on people, among them all 24 of `riot_torch`; Anno 117 294 of 317. Lamps on
  people are read in the code only, NOT counted. Why the others do
  not come in that minute: their person comes later. The 13 files concerned were opened a second time (12 with effects on people): each opening
  deals the people anew, so other ones were late: 27, in hippodrome.cfg of dlc02 (23, Anno 117), institution_colony02_03 (2),
  stadium_03_world_championship_var01 and beach_house_01 (1 each, Anno 1800). The first run of each one's script begins after 65 to 315
  seconds, and 25 of the 27 people are there within 15 minutes. SOLVED (2026-12-29), nothing was wrong:
  the other two of the hippodrome and 6 torches on joints in camseq04_crowd_01_procession (117) are for the night only, and the count was made by day. In the parade
  groups of Anno 117 a `DAYNIGHT_TRANSFORM` with `TimeSlice` 1 stands before `torch_parade_01.cfg`, in all 105 places where they name it (52 files) **[Job 190, WRONG count, 2026-12-29: today `both about torch_parade_01.cfg` gives 54 files, 105 FileName refs; TimeSlice 1 night fact confirmed (`0x142327820` env+0x3c9c > rand, FadeTime 0 returns 1); see "Job 190".]**. Counted again at night: 6 of 6
  in the procession at once, the two of the hippodrome from second 206 on. Their bearers walk (sequence 100694785) and are left out while their group stands (100691457), as the
  file says.
- OPEN, from "Missing fire and lamps (2026-12-22)": A person's effect that plays once starts on the package clock, so 30 (1800, mostly riot_torch) end before the person appears; when the game creates it is INFERRED only. **[Job 191, 2026-12-29: confirmed as viewer bug only (`app/particle_playback.py:359-360`, `rust/app/src/smoke.rs:514`); engine starts own effect at node ctor clock (`0x141cb3aed`) and track effect at local StartTime (`0x141cb48e5..e7`); actor/node creation moment UNKNOWN; see "Job 191".]** Seven 1800 cannon flash lamps fade in too briefly to pass the viewer's half-alpha gate.

## How effects are drawn

- FIXED (scan: Anno 1800 particle effects): Complete Package previews draw CFG particle effects (smoke, steam, sparks, molten glow) as camera-facing sprites after the opaque scene, on the viewer clock. `.rdp` is a baked simulation, not emitter rules: `app/particle_rdp.py` reads it (port of anno-editor `formats/src/rdp.rs`), all 307 shipped 1800 effects parse and sample. `app/particle_playback.py` decides which entries run under the playing sequence (DisableEffects, Type-1 particle track elements, VISIBILITY/COLOR_TRANSFORM) and builds the quads (anno-editor `sprites_mesh`/`particle_uv`, checked against `data/shaders/fx/particle.fx`). `app/particle_assets.py` loads effects and textures; `app/gl_particles.py` blends them (additive SRC_ALPHA/ONE, covering SRC_ALPHA/INV_SRC_ALPHA, defines.fxh). Every entry logs `effect planned` / `effect loaded` / `effect skipped` with the reason (tag `effects`). Heavy 06 on sequence 3000: 20 entries drawn (21 material batches), about 1,400 quads, measured in a real GL context; on sequence 1000 all are skipped (`VISIBILITY_TRANSFORM needs 64; sequence 1000 raises 32`). Anno 117 is untouched.
- FIXED (particles): entries hung on a joint (BONELINK_TRANSFORM; 207 of 5,869 1800 entries) now ride their joint. The 1800 link names the CFG's MODEL by `ModelID` and the joint by `BoneID`, an index into that model's RDM skeleton (or by `BoneHash`). The package walk records each (CFG, ModelID) placement; `particle_playback.hang_on_joints` names the joint; `particle_assets.follow_joints` puts the emitter at joint bind world (inverse IBM) * own (corrected 2026-12-21: no extra X mirror, the joint matrices already hold it), and each frame the joint's skinning matrix carries it along, the same way bone-linked props follow. Heavy 06 on 3000: its ten entries sit on the ten molten pots `part02_lil_c_*` (BoneID 0-8 and 14 of model 1, 12 cm above each pot) and move with the pose; 30 emitters now draw (the collector had also merged entries 8-16, which share one offset). A joint that cannot be found, or a host without a skin, is logged (`effect joint unresolved` / `effect skipped`). Sweep of all 83 1800 CFGs with joint-hung effects, under every sequence, resolving as the app does: 267 running entries find their joint, 830 are hidden by their sequence, 12 stay unresolved (an explosion on the dlc03/cdlc04/queen airships' destruction hull, hidden under 1000/2000 with no drawn twin; logged). Airship destruction fire hangs on a hull copy the sequence hides (alpha 0, 1.005 scale): this borrowed the drawn hull's bones (WRONG, removed 2026-12-24: the engine does not draw what hangs on an undrawn model, see [Fire and lamps on a joint](#fire-and-lamps-on-a-joint-both-games-2026-12-24)). Heavy 07's two links name BoneID 4/6 on a mesh without a skeleton (start invisible anyway). Full builds checked: Heavy 06 pots, excavator_02 (5 on conveyor/slide/pivot), harbor_colony03_08 (crane cabin). Tests: test_particle_effects (joints by index and hash, collector keeps each entry, emitter rides its joint).
- FIXED (particles): flipbooks mix the current and next frame by the fractional frame, as functions_particle.fxh SampleMovieTexture does (lifetime flipbooks reach the last frame unmixed; looping ones mix the last into the first). Sprite vertices carry the next frame's UV and the mix (VERTEX_FLOATS 12); the mix is in the fragment shader, since two blended quads would multiply the weights. Heavy 06 at 6 s: 7,944 of 10,380 vertices mid-frame; 30 fps frame-to-frame pixel change 0.0445 -> 0.0303 mean, worst 8 -> 3 levels. The shader's motion-vector textures (cParticleMovieMotionTex) need no port: none of the 307 shipped 1800 .rdp files names MovieMotionPath or MovieMotionMultiplier.
- FIXED (particles): effects blend in scene-linear light and are tone mapped with the scene, as in the game. With effects loaded, the scene shader writes linear light (`u_linear_out`) into an RGBA16F target (gl_hdr: scene + glow attachments, alpha = coverage), sprites blend into it, and one composite applies the same display transform (`_TONEMAP_GLSL`, now shared). Sprites follow particle.fx psMain: GammaToLinear(texture) x colour x boost (no longer clamped to 1), light 1.7 for additive and unlit effects (covering unlit ones were drawn at 1.0); lit effects under Anno 1800 game light take cLgtAmbient x 0.7 + lerp(1, cLgtDiffuse, 0.4) x ((n.L x 0.5 + 0.5)^2.5), n bent 0.8 toward the corner (CalculateNormalWSQuadParticle). Real GL check, Heavy 06 package: direct vs HDR route without sprites differ by at most 1 level on any channel (game and forest light), no GL errors. Models without effects keep the direct route. Blended meshes now keep alpha as coverage (glBlendFuncSeparate).
- FIXED (particles, speed): a package with effects ran at ~35 fps (Heavy 06: 25 of 26 ms in the particle pass, Python building six corners per sprite). Sprites are now one 21-float record each (particle_playback.INSTANCE_FLOATS), uploaded once per frame and expanded on the GPU with glDrawArraysInstanced; `corner_vertices` is the CPU reference the vertex shader follows and the tests use. Tick quaternions are built once per effect. Heavy 06: Python sprite work 37 -> 11.6 ms a frame; full frame ~38 -> ~16 ms; real-GL frame matches the CPU-built one to within 1 level (game and forest light). Then the sampling moved to the GPU as in the game: each effect's ticks are an RGBA32F data texture (Rdp.tick_texels), each material's particles a static buffer (Rdp.particle_table), and the vertex shader samples, fades, picks the flipbook frame and places the corners; Python only computes one header per emitter material (particle_playback.frame_draws). Rdp.frame / _add_sprites / particle_uv / corner_vertices stay as the tested CPU reference. Heavy 06 full frame with effects: 16 -> 1.6 ms (0.8 ms without); real-GL frame matches the CPU reference to within 1 level, no GL errors.
- FIXED (effects, self-occlusion): SelfOcclusion effects (117 effects, 3237 placements in 1011 CFGs, e.g. factory_11 excavator dust and chimney smoke) drew evenly lit; the game darkens the side of the effect facing away from the sun. Ported functions_particle.fxh GetSelfOcclusion to the particle vertex shader (to = (centre - vertex) / |world * extents|, occlusion = saturate(dot(to, -cLgtDirection) * 0.5 + 0.5) x SELF_OCCLUSION_INFLUENCE 1.0) and particle.fx's use of it (diffuse x saturate(1 - occlusion), non-additive only: HARDCODE-AUDIT.md:1427); Rdp.self_occlusion, SpriteBatch.occluded, CPU reference particle_playback.self_occlusion / sprite_light. Only under the game light (no sun, no occlusion). Verified on factory_11's 6 effects by GL readback: vertex term = formula within 2e-6 (1897 pixels), fragment light = sprite_light exactly (1877 pixels; darkest 0.708 of the unlit 1.7). T_Occlusion / MaxSH stay unread, as in the exe. Tests: test_particle_effects.SelfOcclusionTest.

## Which effects are shown

- FIXED (user: "we still dont have oil animations", gas pump flame / oil well): a CFG whose sequences only raise conditions played none unless one was idle (1000 / 100691457), so nothing gated by them ran. 1800 scan: 345 CFGs, 250 with gated transforms; 152 raise only in sequence 0 (gas pump production_colony03_06_module_01: 0 raises 32, the flame's COLOR_TRANSFORM goes alpha 0 -> 1), 148 only in work 3000 (oil well heavy_10_module_01: 65536 turns the drill's ANIMATION_TRANSFORM, shows dust and sparks; factory_02, food_01, heavy_03, coastal_01 ...). cfg_text.condition_sequence now falls back to the work sequence, then sequence 0 (IslandEditor-Old ANNO1800-ANIMATION-SELECTION.md 3.3: the fishing boat's CurrentSequenceId 0 raises 32); idle still wins, 117 state ids stay out. The oil well's water_fountain01 needs 32, which none of its sequences raises: it stays off. Tests: tests/test_terrain_cutout_decals.py.
- FIXED (117 particle effects not drawn at all, 2026-12-10): fires, torches, sparks and smoke were missing from every 117 package (AssetBrowser._draws_particle_effects was 1800 only). Now 117 runs the same plumbing (particle_rdp reads all 417 shipped 117 .rdp; plan_runs / follow_joints / the GPU tick sampler are shared) and draws through a second program, the gl_particles source compiled with GAME_117; app/particle_117.py is the CPU reference for every place 117's particle_bindless.fx / functions_particles.fxh differ from 1800: ParticleCenterOffset added after the turn to x/y; ViewAligned 2 (PMVA_XZ, 12 materials) upright; vertices dropped under alpha 0.01; flipbook frames mixed in premultiplied alpha; albedo ramp (texture R -> colour, 115 materials) and emissive ramp (texture G -> glow x LinearStep(0.05, 1, a) x cfg EmissiveIntensity, 61); 6-way light maps (47 flipbooks: diffuse x Particle6WayLightingFactor of the sun, ambient x the maps' channel sum); light = ambient x 0.7 + the full sun x nDotL (1800 keeps 40 %), additive = NightGlowBrightness (1.5 in every amb_<region>_01.xml, now read by game_lighting); BypassExposure on unlit sprites x 1 / Exposure. Texture v: 117 has two vertex entries; the scene path is ParticleCombined (vsParticleCombined, RTT_PARTICLES -> CompositeParticles) with 1800's mad(pos, (1, -1), 0.5); ParticleDefault's (1, 1) is not it, and the shipped fire flipbooks store the flame base-down (fire_03_diff alpha: 0 in the top third of a frame, 36,706 in the bottom), so only the 1800 mapping draws them upright. Fire flipbooks carry the flame in G and A only (R 0..3), so their colour is all emissive ramp. Effect caches are per game. Checked (headless MeshViewer, effects forced on where the sequence disables them): ceremonial_ground braziers burn upright with sparks (80 batches), torch_01_burning, fire_basket_02_daynight (fire + sparks + 6-way smoke_burning_roof_02), residence_tier02_06 chimney smoke; 1800 factory_11 smoke unchanged ("particles 1800" program). Not ported: 6-way point / spot lights, shadow map, distance LoD / scale / fade (DistanceFade on 10 materials), DisableViewAngleFade (17), motion-vector flipbooks (10), blend textures (44 materials, BlendTexIntensity 0 in all), wave / churn / refractive (draw no colour of their own, skipped as in 1800). Tests: tests/test_particle_117.py (31). Full suite 1,148 OK.
- FIXED 2026-12-12, see the Binary Ninja evidence entry (117 "Neutral Idle 1" turns most building fires off, 2026-12-10): sequence 100691457 (anno-editor names it Neutral Idle 1, the sequence a placed object plays when the game sets none) carries DisableEffects 1 in 229 of the 117 cfgs that hold PARTICLE entries, and in 48 of them it is the only sequence (ceremonial_ground, wicker_man_01, public_barrow, burial mount, sportsfield_01). plan_runs follows anno-editor playback.rs (an idle sequence with DisableEffects stops the model's own effects; a working sequence starts them), so these cfgs open with their fires off and the viewer offers no other sequence (the picker needs two). The grove's 54 fire / spark / smoke entries only show with no sequence playing. Open question: what the game plays for a working public building or an ornament whose cfg has no working sequence (likely none, effects on); until that is settled the viewer keeps the idle behaviour.
  - Update 2026-12-12 (evidence survey):
    - The only proven consumer of DisableEffects is the model glow. Instance bit 16 is read in model_base.fxh:197-201, and model_common.fxh:468-472 has "Conditionally disable glow (sequences can be flagged as "DisableEffects")" with glowFactor *= effectsEnabled. Checked in the 1800 shader source; 117 sets the same bit (IslandEditor ModelInstance117.cs:101-106).
    - Nothing in the exe notes ties the flag to CFG particles. anno-editor's rule has no exe citation (INFERRED).
    - 117 data: properties.xml defaults Mesh/DefaultSequence to Neutral Idle. Of the SequenceEvents, MeshFeedbackWork asks for Work Neutral, falling back to LegacyWork; only Theater, Colosseum, Hippodrome and Observatory set HasMeshFeedback. None of the 48 objects' assets overrides the sequence, and their 670 particle entries carry no VISIBILITY or COLOR gate. 1800 activation (ANNO1800-ANIMATION-SELECTION.md:89-104) drops a request for a sequence the CFG lacks, so the object stays on its idle. Whether its fires show therefore depends only on the unproven particle rule.
    - Viewer (removed 2026-12-12): a "No sequence (effects on)" pick (cfg_text.NO_SEQUENCE) was offered while this was unsettled. It is gone now that DisableEffects keeps particles on.
    - Checked on shared/.../ceremonial_ground.cfg: game default 54 of 64 entries off; No sequence 64 running. Tests: test_no_sequence_pick. Full suite 1,154 OK.
    - Settled 2026-12-12: the game default stays Neutral Idle; its DisableEffects turns off only the model glow (FIXED, see `rendering-and-materials.md`, "Glow"), and the fires run (Binary Ninja evidence entry, same place).

## Oil and other refractive particles (2026-12-21)

User: "the oil missing animations and effects", 1800 Heavy colony 01 01.

- CAUSE: the viewer dropped every refractive particle material. The oil's effect `soap_bubbles_dist.rdp` has two; they bend the picture behind them. 42 1800 CFGs use such effects.
- NOW: `app/particle_refraction.py` reads the rule from particle.fx / particle_bindless.fx and `app/gl_refraction.py` draws them over a copy of the scene, after the opaque and before the blended parts. Wave and churn particles stay out: the game draws them into its water surface.
- MEASURED: the refraction changes 20,377 pixels of the tank picture (at most 85 of 255).
- NOT SHOWN: the tank's two steam emitters and its dark smoke wait for condition 32. None of the building's sequences raises it, and no engine code raising it for a working factory was found, so they are likely unused in the game too (not fully proven).

### Hot air in the Rust program (2026-12-26)

- FAULT: the picture was bent last of all, smoke, fire and glass with it. In the games the copy that is bent holds only what is solid and the ground
  pictures (addresses: `ANNO1800-FRAME-PASS-MAP.md` and `ANNO117-RENDER-CORE.md`, "Hot air"). 117 draws glass, water and smoke over the bent picture; 1800
  bends among its smoke, and smoke behind the hot air is gone where it bends.
- NOW: `Picture::draw` goes: solid parts and ground pictures, copy, (117: bend), glass and water, lights, smoke (1800: with what bends among it), flares.
- NOT A FAULT: the thin rings one sees in the hot air. They stand in the shipped picture `heat_distortion_01_diff_0.dds` (256 x 256; 69 % of its alpha is 0,
  the mean 19 of 255). The formula was read against psRefractive of both games and is the same: alpha of picture times colour, to the power of 0.2, soft edge,
  0.03 times (0.7, 0.7), 0.3 of it at 400 m.
- COUNTED in 4K, 117 `forest_coal.cfg` with and without: 0.178 % and 0.373 % of the dots differ (up to 182 of 255); two runs of the same picture differ in
  0.080 % and 0.640 % (moving fire). `fire_mid_01.cfg` alone: 0, nothing stands behind it.
- NOT A GAP: the games do not bend dots of water (`WATER_STENCIL_REF`). Only the sea and lakes write that mark (`water_ocean.fx`, `water_inland_water.fx`),
  never the water of an object (`model_water.fx`), and the viewer draws no sea. (42 `.cfg` of 1800 have such effects, 2 of them water of their own: the rum and
  schnapps modules of the hacienda.)

## Effects on people and vehicles (2026-12-21)

User: "missing water spray", 1800 Ci fire story 02.

- CAUSE: particle effects on feedback actors were never collected, so the firefighters' hose had no water. The sequence list was also filled from the actors instead of the object.
- NOW: `app/actor_effects.py` places each actor's effects, lets them run on the sequence the actor plays at that moment, and moves and fades them with the actor. Effects on a joint follow it; an extra X mirror that made the spray point backwards was removed, for joint-hung lights too (the joint matrices are already mirrored; measured on heavy_06, excavator_02, harbor_colony03_08 and the firefighter).
- MEASURED: no water drops at 5 s, 37 at 5.4 s, 153 from 6 s on.
- FIXED in review: an effect in a file the person does not show was drawn (Anno 117: 9 soldiers without a torch and 5 officers had flames), and an effect in a held file stood at the feet. `scene_markers` now hides such files as the package walk does and names the joint they hang on (`heldLink`). encampment_siege_engines: two flames, both on `r_hand_prop_jnt` of a guard who holds a torch. Over all 1,283 Anno 117 scenes 735 effects on people became 98; Anno 1800 unchanged at 190 (2,015 scenes). No scene fails.
- SPEED: crowded scenes read the same sequence tables for every person. `cfg_text` now keeps them per file text (identical to the old code on all 7,927 1800 and 12,757 Anno 117 data CFGs) and a sequence without running effects is planned once: stadium_03_local 12.7 s -> 0.5 s in this step.
- TESTS: `test_actor_effects` (11).

## Missing fire and lamps (2026-12-22)

User: "missing fire what i selected", 117 heavy_glass.

- CAUSES, all in our marker walk: at most 64 effects and 48 lamps per object; a night copy at the same place dropped as a duplicate; lamps and child files (other than people's) not judged by VISIBILITY and COLOR; 117 objects without a sequence showing wreck smoke; 117 child files planned under the parent's sequence; lamps of 1800 turrets never read.
- NOW: `scene_markers` judges lamps, effects and files by the state the package walk placed the object in. No caps. Only records equal in every field merge.
- MEASURED (`python -m tools.audits.audit_effects 1800|117`, every CFG), before -> after. 1800: effects shown 3,897 -> 4,010, lamps 8,727 -> 8,562 (466 lamps of wrecks and explosions hidden). 117: effects shown 18,290 -> 20,764, lamps 8,986 -> 9,745.
- STAYS OFF by the game's rules: effects another sequence starts, and those behind damage, visibility or colour. NOT SHIPPED: the files of 21 (1800) and 5 (117) entries, and textures of 6 and 3 effects. Waves that are drawn into the game's water surface are not rendered.
- FIXED: only the first 16 lit lamps shone. Now all do (`app/lamp_grid.py`), as in both games: `constants_light.fxh` keeps lamps in 4096-float4 buffers **[Job 190, WRONG/misleading, 2026-12-29: 1800 LIGHT_ARRAY_SIZE 4096, FLOAT4_PER_POINT_LIGHT 2 -> 2048 point lights per view (`0x141e462d0`, spot 1365, decal 819); 117 points are StructuredBuffer cPointLights 3 float4 each, engine cap 6000 points/frame (`0x14251b7d0` at 0x14251b870), cSpotLights[4096] x8 max 512 and cAreaLights[4096] x5 max 819; see "Job 190".]** and `functions_light.fxh` gives each point the lamps of its cell (NUM_LIGHT_CLUSTERS 32 x 16 x 16, read from each game's own shader). The app's cells cut the box around the lamps instead of the view, which gives the same light. 117 coliseum_small, 194 lamps at night: 3.3 lamps per cell in a comparable test scene, 6.3 ms a frame.
- TESTS: `test_scene_marker_walk`, `test_scene_markers`, `test_audit_effects`.

## No fire on torches: time of day (2026-12-22)

- Cause: the Game world was always noon. Most 117 fires carry DAYNIGHT_TRANSFORM TimeSlice 2, "Day End to Day Begin"
  (6,046 entries in 766 files), so the game's own rule hid them. Files, textures and placement were right.
- Fixed: worlds "Game Dawn", "Game Dusk" and "Game Night" for both games, and a toolbar button "Night: N more fires and
  lamps". Hours come from asset 142671, weights from the exe of each game (`daytime.py`, `daytime_117.py`,
  `daytime_1800.py`); 117 sun and moon skies are baked per hour (`tools/bake_sky_117.py`, `sky_117.json`).
- PROVEN, 117 (analysed addresses): caller `0x142473910`, weights `0x142474630`, sun and moon path `0x142473c90`, hour map
  `0x14f5108b0`. 1800: weights `0x14f9a79e0`, constants `0x141e77c20`, DAYNIGHT `0x141c9c400`, hour map `0x14f4654e0`.
- Added: 117 eye adaptation (`eye_adaptation_117.py`) from `eye_adaptation.fx`, pass `0x1426525f0`, start values
  `0x1425b3f80`, maximum from globals.xml. Without it the night was unreadable. It runs at Dawn, Dusk and Night.
- An independent review confirmed five faults of this change, all fixed: rigid parts took dawn and dusk for plain day
  (`rdm_skin._own_delta`); a paused picture kept a half-adapted brightness; the first Game Night of a lone `.rdm` read
  assets.xml on the window's thread (now read after the mesh); 1800 was lit by the noon sky cube at every hour; 1800
  sprites were not darkened at night.
- PROVEN, 1800 sky cubes: `0x141e79a2c` takes the noon pair when cDayNight.z is over 0.5, else night, and always dawn as
  the second. INFERRED: their blend is the formula quoted in functions_pbr_lighting.fxh; its writer in the exe is NOT
  FOUND. PROVEN, sprites: particle.fx:890 and :935, DarkenAtNight on when omitted (`0x141cb5f82`; 1,028 of 5,405 entries
  switch it off). This closes the older open point on night darkening of sprites.
- INFERRED: that eye adaptation is on (the writer of its switch, settings +0x28 bit 0, is NOT FOUND); that Night, which
  has no Time in the asset, is hour 0.
- APPROXIMATE: it measures the building alone, without the land around it. It is left out of the plain Game world.
- MISSING: ApplyRandomOffset (needs an object id; 0 is used). FadeTime is built since (`rendering-and-materials.md`, "Lamps and fires fade in at night"). "Game" is the hour of
  the highest sun, not 12:00.
- Measured: camel pasture, drawn fires 0 of 10 by day and 10 of 10 at night, lamps 1 and 11 of 11. military_armor 17 and
  27 effects, food_beer 0 and 8. Frame time 5.7 to 10.5 ms and 5.8 to 11.0 ms.
- Every effect file named after fire, torch, flame, spark and the like was loaded: 117 45 of 45; 1800 109 of 112. Of the
  other three, two are not in the archives (`vl_pucklegun_new.rdp`, an old `riot_torch.rdp`) and one is only a water wave.
  Volume lines (1 file in 117, 6 in 1800) are drawn as quads, an approximation.

## 117 Volcano: eruption, phase effects and lava (2026-12-22)

- FIXED: the sequence picker listed only sequences that move a model, so "Work Attack 1" (19 effect windows, 8 sounds) could
  not be played (`cfg_text.drives_something`, `_sequence_info`).
- FIXED: the floor grid was drawn over smoke. Effects write no depth, so they were drawn a second time on their own and
  the grid went under them. Eruption at 8 s: 9.2 % of the frame changes; calm volcano: 0.003 %. Since 2026-12-25 the grid
  is a part of the background and the second drawing is gone (`ground-water-and-placement.md`, "the ground grid").
- FIXED: effects of the volcano phases (`phase_effects_117.py`). `.ifo` dummies name VisualEffectConfig assets in `MetaTags`;
  a VolcanoPhase names its sequence (`PhaseSequence`). Prelude (144831): small smoke. Eruption (144837): splashes from 30 s,
  smoke column and 4 lights from 45 s of the phase, 8 s of which pass before the sequence. After the sequence (60 and
  90 s) 7.1 % of the frame differs from its start; before, 0 %.
- FIXED: the volcano's `.ifo` repeats two tags 1,305,599 times on one dummy; they are dropped before the XML is parsed.
- INFERRED: the three splash CFGs take turns in file order, 6 s each. FadeTime (4 s) is not applied, its curve is not
  decoded. GUID 152542 on the light dummy has no VisualEffectConfig in assets.xml; it is logged.
- MISSING: Phase 3 - Winter (145212: cloud 147047, smoke) names no sequence, so no pick shows it. Effects with
  `NeedsAnnoEditorDummy` stand on islands, not on this CFG. Ash, ambient light, rockfall and camera shake of the phases.
- Flowing lava was MISSING here until 2026-12-23, see "117 flowing lava rivers (2026-12-23)" below.
- REJECTED by the user on 2026-12-22: a lava pass with the numbers recorded in anno-editor from older builds. It was
  removed the same day; do not bring it back with typed-in numbers.
- Egyptian Monument Small Phase 2 (182160) is one still model in the game's files: no FILE, PARTICLE, LIGHT or `.fc`, and its
  two sequences are empty. The big one (151180) builds with 686 moving parts, 100 effects and 45 lights.

## Damage fires on intact buildings and ships (2026-12-22)

User: "why his harbour is burning? invistigate it", 117 Caeso kontor main 01 GUID 37496.

- CAUSE: six FILE entries (large fires, window fires, roof smoke) carry DAMAGE_TRANSFORM with StartDamage 20, 40 or 100 and StartScale 0.3. The viewer drew them at StartScale on an undamaged object and hid only a StartScale of 0. That rule came from anno-editor and had not been read in either exe. The 14 small `fire_big_01` braziers (scale 0.8) have no condition and always burn.
- PROVEN per game: below StartDamage the step fails, so the entry is not drawn, whatever its StartScale (a shown one first fades out). 1800: `0x141c9bfe0` (vtable slot 0xd0), switch-off `0x141cca4a0`. 117: installed `0x1423272a0`, analysed copy `0x142326170` (slot 0xe8), switch-off `0x1424d8420`; the FILE loop `0x14232b720` skips the file when a step returns 0. Damage and both limits are bytes (0..255).
- INFERRED: damage 0 is an intact object (fires and smoke grow with the number). The code that sets it was not traced.
- FIXED: `cfg_text.damage_scale` gives 0 below StartDamage; entries, lights and particles all use it.
- CHECKED on every object with a damage entry, old code against new: 117 4 of 16 changed (`caeso_kontor_main_01`, `ship_01`, `ship_02`, `kandis_ship_02`), 1800 7 of 177 (six battle cruiser files, `pyro_ship_03`). Only the damage effects and their lights went.
- TESTS: `test_damage_and_state_gates` (each game's own numbers).

## Effects without a model: River's lava splashes (2026-12-23)

User: "Assets Load. .. why river is not loading?", then "Make them play". 117 River, GUID 1001608.

- CAUSE: River has an empty `<Mesh />` and names two CFGs (`LavaRiverSplashVFX`: lava_splash_01, lava_splash_02) that hold PARTICLE entries only. `_load_cfg` looked for models and images, found neither and showed "No referenced images"; the 3D view, the only place that loads particles, was never opened.
- FIXED (both games, `effect_only.py`, `_effect_only_box`): a CFG whose tree places no mesh but holds effects opens in the 3D view as a package without triangles. The tab is called "3D (effects)"; Static, Blender and Export are not offered, they need a mesh.
- Framing: the camera is fitted to the sprites of the whole run (at most 400 stored particle states per material). Where none shows by day, the CFG's own Center/Extent is used; all 185 (117) and 130 (1800) CFGs with only PARTICLE entries ship one.
- VIEWER CHOICE, not a game rule: an effect that plays once is repeated when the longest of the object is over, and the info line says so. The game's own rhythm for the splashes (`TickTime` 4000, `VFXDuration` 3000, `SpawnPercentage` 0.1) belongs to the River on the island and is not played.
- SWEEP of every such CFG, child effect files included, built and loaded: 117 187 (182 show, 35 repeated), 1800 148 (126 show, 48 repeated), 0 failures. The other 27 state their reason: damage effects on an intact object, files the archives lack, wave effects, entries that are no `.rdp`, no loadable texture. Four 1800 ones (impact_brick, impact_concrete, impact_metal, riot_throw_stones_01) play in another sequence; the view opens with the sequence picker.
- MEASURED in the app: the lava splash changes up to 2.2 % of the frame, is over at 3.0 s and is the same picture at 4 s as at 1 s.
- The flowing lava itself: next section. CFGs with lights only still open as before.
- TESTS: `test_effect_only` (8).

## 117 flowing lava rivers (2026-12-23)

User: "make the flowing lava river work too". Anno 117 only (`lava_scene_117.py` and the modules it names).

- PROVEN, data: the lava is no part of any CFG. VolcanoEruptionBalancing (144830) names volcano 144835; `gamedata.data` of
  `roman_dlc01_island_continental_01.a7m`, the only island with lava, places it at (322.615, 16.99, 586.259) and holds 7
  River objects (GUID 1001608) with IWF_LAVA, one lasting (LavaFlowOffset -9999). `rd3d.data` has the terrain heights
  (int16, 1/256 m). `file_db.py` reads both.
- PROVEN, numbers: the 26 `cLava*` fields are in no shipped file. The constructor of the MT_INLANDWATER material writes
  them (installed `0x14257e590`, analysed copy `0x14257d440`), in code that is scrambled on disk. `exe_interpreter.py`
  works through that constructor in the player's own exe at run time (0.9 s, once) and `lava_numbers_117.py` reads the
  result by the field order of the shipped `constants_inland_water.fxh`. Nothing is typed in; what cannot be read is
  logged as NOT FOUND and the lava is not drawn. MAX_RIVER_FLOW_SPEED, cIWWaveSpeed and the pieces per stretch: same file.
- PROVEN, mesh and passes: strip builder `0x142512560`; flow picture (strips, ExpandFlow, Dilate) `0x142513c40`; draw **[Job 247, WRONG 2026-12-31 + refute fix: addresses are not function starts: `0x142512560` lies inside `0x142511c30` (3619 B; 0 direct callers); `0x142513c40` lies inside strip builder `0x1425136b0` (5615 B, called at `0x1425123a5`), not `0x142511c30`; `0x1425156c0` lies inside `0x142514d90` (2655 B flow-texture cluster manager, not a draw); flow-texture generation pass not read today; see `docs/shared/fixes/rendering-and-materials.md` Job 247]**
  `0x1425156c0`. The shaders are the shipped `LavaRiverDefault` of `water_inland_water.fx`, translated at run time.
- When it flows: with "Work Attack 1" (Eruption 144837) the lava breaks out FadeStartTime 3 s into the phase, 5 s before
  the sequence, and spreads on. Under other sequences only the lasting river shows, by the shader's own rule.
- Models are mirrored along X in the viewer, so the island is too. Measured against the volcano mesh: mirrored, the river
  points lie 0.87 m above it (median, 163 of 228 over the mesh); unmirrored 5.63 m.
- PROVEN (Anno117.exe): cLavaTimer = max(0, scene time - start) / 1000, negated while the switch is off (0x142565df8 to **[Job 247, shape confirmed, WRONG full formula refute-fixed 2026-12-31: `0x142565e14..e41` gives `max(0, (u32[obj+0x2c] - q[0x1472e72a0][+0x248] + [obj+0x38])/1000)` negated if `byte[0x1472e72a0][+0x324]==0`; obj `[[0x14746f610]+0x3dc8]`; lies in function `0x142564bd0` (6905 B); see rendering-and-materials.md Job 247]**
  0x142565e52). Start and switch are +0x248 and +0x324 of the object at [0x1472e72a0], set only by 0x1422e9cc0, which the
  queue function 0x142d32fc0 calls for. A volcano's phase (0x142d30cd8 to 0x142d30d51; LavaConfig read at 0x142bcb990): **[Job 247, 2026-12-31: `0x142d30cd8` is NOT a function start — lies inside `0x142d304a0` (3392 B, StartPhase); LavaConfig reader `0x142bcb990` confirmed via both about; the 300 s rules were not re-read line by line today (INFERRED); see rendering-and-materials.md Job 247]**
  HasLava off: a running lava is stopped, 300 s ago; FadesOutLava: running since 300 s; FadesInLava: stopped since 300 s;
  at FadeStartTime the switch becomes what FadesInLava says, from now on (0x142d2eea9). Shipped: phase 144837 fades in at
  3 s, phase 145212 fades out at 600 s and plays no sequence. In `rust/files/src/lava_117/mod.rs` since 2026-12-26.
- INFERRED: cIWHeightOffset is 0. **[Job 247, 2026-12-31 + refute fix: still INFERRED/NOT FOUND — constructor `0x14257e590` (87 B) tail-jumps to protected `0x14ae2aef0` (>=0x1478ed000; body NOT read/UNKNOWN); run stopped outside exe; no value in shipped file; see rendering-and-materials.md Job 247]**
- VIEWER CHOICE: the River asset shows all rivers of that island fully flowed out, its splash on the lowest inner point of
  the longest river.
- APPROXIMATE: one flow picture for all rivers instead of one per group; the grain is averaged over the edge smoothing's
  samples instead of the game's TAA; lit by the viewer's own 117 sun and sky.
- MISSING: shadows and lamps on the lava; the island's terrain, so rivers beyond the volcano model hang free and end where
  the terrain hides them; splashes thrown up at random along the rivers (SpawnPercentage, TickTime); the lava fading out
  after 600 s of Winter (145212), which names no sequence; volcanoes that stand turned (none ships; logged).
- TESTS: `test_lava_rivers_117` (22).
- CHECKED 2026-12-31 (`checks` saw two short lumps with hard ends across a gully, `volcano_main_performance_01.cfg`): the rivers lie where the island has them. All points of the seven rivers were set against the triangles of the volcano
  below them: rivers 3, 4 and 6 lie mostly within a metre of the surface, mirrored along x they are mostly 5 to 18 off. While no phase plays only rivers marked as lasting show: that is river 6 alone (9 points, about 30 metres long, offset -9999), and
  what one sees are its parts above our surface (from 3.0 over it to 0.8 below). In the game the island's own ground lies there and not this mesh, whose heights differ from it in places by up to 10 metres (rivers 2 and 5).
  UNKNOWN: how that river looks in the game; the ground of the island is not drawn here.

## Broken pieces that fly apart, Anno 117 (2026-12-24)

The rubble of impacts, collapsing buildings and destroyed units hung still in one spot. `app/vertex_animation_117.py`; work plan row 116. Viewer label CLOSE.

- PROVEN in functions_vat2.fxh:73-257 (`GetHoudiniVtxAnimAttribs`, called from model_common.fxh:99 and, for the shadow, model_footer.fxh:95), rigid type ported whole:
  - Two shipped pictures hold the movement: a column per piece, a row per key frame, four half floats a texel; one says where the piece is, one how it is turned.
  - The mesh names the column in its second UV set and carries the pivot in its colour. The app rounded that colour to 8 bits and dropped the second UV set; pieces now get both as stored (`rdm_mesh.parse(pieces=True)`).
  - The two nearest key frames are blended. Without LOOPED the last one stays.
  - VTX_ANIM_FLIP_Z turns the finished corner's z around, so the stored mesh is the mirror image of what the game shows. The app drew it unmirrored before.
- PROVEN in Anno117.exe (analysed copy): the time is a millisecond counter of the file's own object (+0x40), set to 0 when it is made (0x1424c8da0), raised by the frame time (0x1424c9290, 0x1424c9740) and handed to the shader by 0x1424b2fc0. DisableEffects stops it (0x1424cdae0); a looped sequence with RestartEffects rewinds it (0x142475ac0); 0x14a1e02a0 sets it to 0 again.
- PROVEN in the files: 1,715 materials in 77 CFGs, all ShaderID 20; 1,714 fly and all their pictures ship. Anno 1800 has the switch in no CFG and in no shader. In shipped data DisableEffects never meets such pieces, and RestartEffects only in sequence 302016001 of two scorpion files, which does not show them; neither rule is built.
- CHECKED: the card's picture against the same pieces placed by an own calculation from the raw files, dust off: impact_stone_mid_01, impact_ground_big_01 and collapsing_building_big_01 (three placements, turned and scaled), two moments each: at most 0.004 % of the pixels differ by more than 16 of 255. On dianas_ship_01 (moving ship) only the sails differ, which start anew in that check. onager and ship_hull_slots_04 break apart in "Combat Die 1". TESTS: `test_vertex_animation_117` (13).
- VIEWER CHOICE: an object without a timeline shows the flight again and again, in step with its dust (effect_only.replay, whole_rounds); the game removes the object instead. With a timeline the pieces fly once and lie still. The camera is framed on the flight above the ground.
- INFERRED: that the counter starts anew when a unit is destroyed (0x14a1e02a0 exists; which event calls it was not followed). The viewer starts it when the sequence is picked.
- LEFT OUT: `flag_test_01.cfg`, a developer's test flag and the only soft type (cloth-like, no pieces), stays still and is logged. Blender exports keep the pieces whole and unmirrored. Picking, slicing and the exploded view work with the unbroken pieces. The shader's uses for motion blur, outlines and ray tracing are not drawn by the viewer's passes.

## Smoke in the scene: soft edges, wind and lamps, both games (2026-12-24)

Smoke cut hard into walls, stood still in the wind and took no light from lamps. `app/particle_scene.py` (both games, every number from the loaded game's own files), `app/particle_lamps_117.py`, `gl_particles.py`, `gl_refraction.py`, `gl_hdr.copy_depth`; work plan rows 95, 10 and 11. Viewer label CLOSE.

- PROVEN, soft edges (1,069 CFGs of 117, 543 of 1800): the alpha is multiplied by saturate(gap to the scene behind / min(5.0, 0.2 x particle width)), after the 0.002 cut, additive and refractive ones too (particle_bindless.fx, functions_particle.fxh). Only the main list: 117 flag 0x10 in 0x1425a3380, passes 5 and 6; 1800 0x141d994ab-0x141d994fe, list 3. EarlyPass and 117's OpaqueWithDepth are drawn in other lists.
- PROVEN, wind (262 CFGs of 117, 404 of 1800): milliseconds of a baked frame x TimeScale x WindImpact x min(strength, 2.0) x 0.0002 x (age / life)^2 x life along the wind. Code: 117 0x1425a31c9-0x1425a3221, 1800 0x141d99188-0x141d991dd; the limit 2.0 is read from each exe. The wind is the one the plants sway in (session_winds).
- PROVEN, depth offset: UseDepthBias draws a sprite 1 m nearer to the camera (117 5 entries, 1800 121), UseVeryHighDepthBias 18 m (1800 only, 11).
- PROVEN, Anno 117 only: DistanceFade (10 materials) goes from 1 at 20 m to 0.1 at 500 m; a flipbook with MovieMotionPath reads its two frames moved along that map (ApplyMotionVectors); smoke with 6-way light maps takes the two point lamps that are strongest at the effect's centre (GetPointLights6WayLighting), colour x attenuation x the maps' answer.
- PROVEN, Anno 117: MovieFPS -1 plays no flipbook. 0x1425a2795-0x1425a27a6 then sends the effect's plain picture (TexturePath) and its crop. EXCEPT (2026-12-25): when the material names both 6-way light maps, the game turns -1 into 0 as it makes the material (0x142631357-0x14263138e in 0x1426312b0; +0xd8 and +0xf8 are the lengths of LightmapRTBkPath and LightmapLBtFPath, read at 0x14262f6e6 and 0x14262f7e4 into +0xc8 and +0xe8), so its sheet plays once over each particle's life. `particle_117.play_lit_sheets`. Anno 1800 has no such light maps and none of its 470 materials has a sheet without a speed.
- CHECKED on the card against an own calculation, 20 shipped objects: soft edges from the depth picture, mean error at most 0.0021 on the five objects with more than a few partly faded pixels (single pixels are off where the 16-bit test picture is too coarse); outline of all sprites with the wind 89 to 99 % the same, without it 31 to 88 %; lamp strength on 3,922 pixels and moved frames on 584 pixels, none off. 300 effects with 120 lamps cost about 4 ms more a frame in 117 and 0.3 ms in 1800.
- INFERRED: that 1800's list 3 is the one without EarlyPass.
- SOLVED (2026-12-25): four steam effects of 117 (steam_billow_big_01, _big_02, _mid_02, steam_on_place_big_01) and smoke_volcano_huge_05_still have MovieFPS -1 and no plain picture, 9 materials in all. All 9 name both light maps, so the exception above plays their sheets. Before, the app drew the whole sheet of 64 frames at once, a grid of small puffs over boiling water (ocean_water_boiling_big_02.cfg).
- LEFT OUT, both games (shadows on smoke came later, see "Shadows on smoke", and normal maps, see "Normal maps of effects"): following the terrain height (3,517 and 1,074), wave and churn materials, fading out with distance (DelayFadeOut only triples the size it goes by: 117 0x1424c5690). Anno 117 alone: thinning out with distance (WorstLoDDistance; since proven and built, see job 95 §95.1 below), ComplexLighting (all lamps and spot lamps, 3 materials; since proven and built, see job 95 §95.2 below), the VolumeBlended and OpaqueWithDepth passes. UNKNOWN: whether water is in the games' depth copy; the app's copy holds the solid scene only.
- TESTS: `test_particle_scene` (25).

## Streams: water, sparks, flames and trails, both games (2026-12-24)

Falling water, sparks, molten metal, tall flames and the trails of shots were loose flat pictures. Each particle is now one long ribbon. `app/particle_lines.py` (rules and the tested reference), `app/particle_trail.py` (where an emitter was), `app/gl_particle_lines.py` (the card), `particle_rdp.py`, `particle_playback.py`, `gl_particles.py`; work plan rows 10 and 95. Viewer label CLOSE. Addresses are of the analysed exes; each game was proven on its own.

- PROVEN, two kinds (material LineType): 1 is a marching line, from where the particle is back along the way it came; 2 is a trail along the places its emitter was at. The two games' shaders hold the same code (1800 particle.fx and functions_particle.fxh, 117 particle_bindless.fx: ProcessVertexMarchingVolumeLine, ProcessVertexStaticVolumeLine, GetVertexDataForLineSegment); the numbers in it are read from the loaded game's own file.
- PROVEN, 16 pieces: 1800 passes PARTICLE_LINE_SEGMENT_COUNT with the value at 0x1451fc5b0 (0x141d9708a) and builds the ribbon at 0x141d973f0; 117 builds it at 0x14259d840 and draws 34 vertices and 96 indices (0x1425a3767). A marching piece is LineLength / 16 of the run long: 1800 0x14f9c76ca, 117 0x142631eae. All are read from the installed exe.
- PROVEN, look: the ribbon turns to the camera, each side as wide as the particle's size; a marching line fades in over its first 0.2 and out to its end and repeats its picture LineTiling times, a trail shows it once and fades by 3.5 - 4 x its share. No wind, no depth offset, no smallest alpha.
- PROVEN, dead particles: outside its life a particle stands at the nearer end of its way with no size, so a line closes there. 1800 0x141edb4b0 and 0x141edbe70; 117 0x14262d090 and 0x14262dde0.
- PROVEN, IsEmitterBound 0: the game keeps one place and one turn about the upright axis for each frame of the run, fills skipped frames in between and starts empty unless the effect says Invincible. 1800 0x141cb52f0 and 0x141cb5d40; 117 0x1424c4d20 and 0x1424c5b60. A marching line stays where its emitter was when the particle was born. So a trail needs a moving owner: a shot that stands still shows none, in the game as well.
- COUNTED: 21 effects of 1800 and 22 of 117 have such materials, all looped, none bends the scene. Trails are always unbound; marching lines are in 8 entries of 1800 and 1 of 117.
- CHECKED on the card against an own calculation, point by point, 9 shipped objects (6 of 1800, 3 of 117), some moved by hand: of about 803,000 points, 77 are off by more than 2 % in the place in the picture and fewer in colour, strength and depth. A frame takes under 2 ms longer (factory_04.cfg, 6 emitters; 6.25 ms is the cap of the test screen). The first version was wrong there: GLSL's % is undefined for negative numbers.
- INFERRED: a point of a ribbon without a direction (0 / 0 in the shader) takes the pieces that touch it with it.
- VIEWER: a jump of the timeline starts a trail anew, because the places in between never were. unicorn_01.cfg, the only 117 object with an unbound marching line, opens without effects in the sequence that was tried, so that case is tested only in 1800 and by unit tests.
- LEFT OUT: streams are not in exports (ordinary sprites stay behind their owner since "Smoke that stays behind"). A stream that falls below the ground can show in front of a thin floor (ornament_fountain_01.cfg): the viewer has no terrain that would hide it.
- SPEED: the numbers are read from the exe while effects load (`particle_lines.exe_numbers`, called by particle_assets.load_emitters), at the addresses of the installed exes. Before, Anno 117 searched its whole exe in the first frame with a stream: 634 ms, now 15 ms, also after a game update.
- TESTS: `test_particle_lines` (20).

## Shadows on smoke, both games (2026-12-24)

Dust, steam and falling water now lie in the shadow of the walls and roofs around them, where the game's files ask for it.

- PROVEN (data): a CFG entry asks with `ReceiveShadows` 1: 52 of 5,863 entries of Anno 1800, 130 of 12,718 of Anno 117. The rest says 0; so most chimney smoke takes no shadow in the games either.
- PROVEN (which materials): never additive, scene-bending or wave ones. Anno1800.exe 0x141cb7150-0x141cb7197 defines PARTICLE_USE_SHADOWMAP from entry +0xd0 unless the material is additive or the draw mode is 3 or 6. Anno117.exe 0x1425a3380 sets draw flag 0x800 (PCF_USE_SHADOWMAP, `shared_constants.fxh:62`) from entry +0xf8 unless additive or draw kind 4, 7 or 8.
- PROVEN (how much, 1800 `particle.fx:902-911`, 117 `functions_particles.fxh:59-69`): the sun's part of the light x lerp(1 - SHADOWMAP_INFLUENCE, 1, shadow), influence 0.9, filter radius 5, 12 samples, at the moved place of each pixel. It is the shadow map of the scene with its parts. The surrounding light stays. 1800 adds its drifting clouds (the smaller of both, times the bright factor). 117 weakens the sun before it adds the lamps.
- ADDED: `particle_shadow.py` (numbers from each game's own shader; one missing means no shadow and a NOT FOUND line), `gl_sun_shadow.py` (the lookup that the scene shader had; models, sprites and streams now share it), record field `shadows`. Works in the studio worlds and the parallel view too, with their single shadow box.
- MEASURED, the graphics card against `functions_shadow.fxh` worked out in Python from the shadow map read back: factory_11 4 and heavy_06 2 of 1,500 points off by more than 0.02; small_bathhouse_01, roman_grecco_noria, 117 waterfall_01 and the stream of cultural_02_module_09_c (wholly in shadow, 23,293 pixels darker) 0 of 1,500 each. cultural_03_module_02_c from far away 17 of 485, INFERRED: a pixel there holds several thin ribbons; close up 0 of 209.
- CHECKED: the scene shader has the same lines as before, only in another order; two-games check: nothing changed but the new field. No measurable cost (6 to 10 ms a frame with and without). TESTS: `test_particle_shadow` (12).
- LEFT OUT: Anno 117's clouds on smoke (`GetCloudShadow`; the app draws no clouds of 117 on anything), the reflection pass, exports. An effect without a model has nothing around it that casts, so it stays lit. Not compared with a picture of the running game.

## Smoke that stays behind, both games (2026-12-24)

Smoke, dust, splashes and confetti whose CFG entry says IsEmitterBound 0 stay where they came out when their ship, cart or shot moves on. Before, the whole cloud moved along. `app/particle_trail.py` (the rule, tested reference), `app/gl_particle_trail.py` (the card; sprites, scene-bending sprites and streams share it), `gl_particles.py`, `gl_refraction.py`, `particle_playback.py`, `effect_only.py`; work plan rows 10 and 95. Viewer label CLOSE.

- PROVEN (shaders, 1800 `functions_particle.fxh` and 117 `particle_bindless.fx`, GetEmitterWorldMatrix): an ordinary sprite takes the emitter of the frame it was born in, blended towards the frame before by its rank among those born together. Only the turn about the upright axis is kept, not a tilt. Place, direction, size and self-shading all use it. The places are the ones proven for "Streams" (1800 0x141cb52f0, 117 0x1424c4d20), read from each game's own exe; the 117 flag is bit 1 (0x1425a3380).
- COUNTED: 705 of 5,863 entries of 1800 (34 with streams, 3 whose .rdp did not load in the count) and 132 of 12,718 of 117 (9 with streams, 5 not loaded). Every entry writes the tag, in both games.
- VIEWER, not the game: after the start or a jump of the timeline the smoke is there at once, as if its owner had always stood there. The game starts empty unless the effect says Invincible; streams of type 2 do that here too. What the viewer itself moves (exploded view, ground height) takes its smoke along.
- When the turn is NOT FOUND in the exe, these entries are not drawn (NF-PARTICLE-STREAM in the log).
- MEASURED on the card against an own calculation, owners moved by hand by about 1 to 2.5 m: fishing_boat and agriculture_vehicle_01 (1800), quadriga_rear_01, smoke_volcano_rock_01 and residents_confetti_01 (117). Place, opacity, size and distance within 2 % at every inner pixel of the first four (sampled every 4th pixel each way, 166,780 pixels). Confetti: no inner pixel missing, place off by up to 6 % of a petal, INFERRED: rounding of the 16-bit picture that was read back.
- CHECKED: two-games check, 0 of 80 objects changed in each game. Speed: 6.25 ms a frame before and after, the cap of the test screen. TESTS: `test_particle_trail` (9).
- MEASURED, shots of 1800: moved by hand projectile_cannon_01.cfg (11,381 inner pixels) and projectile_firebomb.cfg (33,001), standing projectile_howitzer_01.cfg (55,257): none off by more than 2 %. confetti_01.cfg as the confetti of 117: off by up to 3 % of a petal. A shot's sequence repeats (cannon 0.6 s, howitzer 1 s) and its smoke starts anew each time.
- The cannon shot did not open in 3D in the first test: the still shadow pass lacked `u_places`, fixed since by `gl_viewer._SHADOW_UNIFORMS` (app-and-tools.md); not a fault of this change.
- WHERE IT SHOWS: only when an owner really moves in the viewer, and most ships and carts run on the spot there. Of 15 objects opened in the live app with this smoke running and nothing moved by hand, the owner's way during one run of the effect was: harbor_08.cfg 0.49 m, factory_05.cfg 0.29 m, heavy_02.cfg 0.01 m, the other 12 (7 of 1800, 5 of 117) 0. In Anno 117 no moving owner was found yet.
- LEFT OUT: an effect that is hidden for a while and moves meanwhile shows smoke along that way (the game marks those frames dead); lamps and wind are still taken at the owner's present place; exports. Not compared with a picture of the running game.

## Normal maps of effects, both games (2026-12-24)

Lit smoke, dust, shot dirt and rats that ship a normal map are shaded with it. `app/particle_normal.py` (the rule, tested reference), `app/gl_particle_normal.py` (the card), `particle_rdp.py`, `particle_assets.py`, `particle_playback.py`, `gl_particles.py`; work plan rows 10 and 37 (1800), 95 (117).

- PROVEN (which map): a still sprite takes the effect's `NormalMapPath` with its picture's crop; a flipbook takes its material's `MovieNormPath`, never the effect's. The app never read `MovieNormPath` before. The switch is on when that texture exists: Anno1800.exe 0x141d985a0 (ParticleNormalEnabled), Anno117.exe 0x1425a3380 (draw flag 0x40, PCF_NORMAL_ENABLE). Only lit, non-additive colour materials read it.
- PROVEN (the shaders, 1800 `particle.fx` and `functions_particle.fxh`, 117 `particle_bindless.fx`): with a map the normal is that of the flat square, not the ball. Tangent = the particle's turned x axis, bitangent = cross(normal, tangent), turned round on back faces. A flipbook mixes two frames and stores red and green only; the depth is worked out.
- FIXED on the way, PROVEN in both shaders (GetPositionOffsetWS): a sprite with its own turn is always lit on the camera's side. The app lit it from its back when it faced away. Also the direction to the camera is taken from each particle, not once for the picture; this includes the fading of sprites seen edge-on. Lit effects with own-turn sprites: 14 in 1800 (250 of 5,863 entries), 11 in 117 (12 of 1,449 entries; the copies under `shared/` not counted).
- INFERRED: which side Direct3D takes as the front (clockwise, its default; the exe's setting was not read). It fits the data: in the four 1800 maps measured, stored green points down the picture. The 117 rat map alone does not show it.
- COUNTED, entries that get a map: 1800 31 (dirt_shot_miss 11, dirt_shot_miss_02 11, smoke_city_fire_01_loop 5, dust_building_set_01 3, dust_building_set_rect_01 1); 117 6 (the rats of depot and granary tiers 1 to 3; again under `shared/`). debris_planks01 and explosion_rocks_large name a map too, but are not lit, so the games never read it.
- MEASURED, the normal on the card against an own calculation: fire_smoke_01.cfg and construct_dust.cfg from their CFGs, the two dirt effects (1800), rats_depot_tier01 (most seen from behind) and smoke_city_fire_01_loop (117) loaded alone: 26,887 pixels, none off by 2 degrees, the worst 0.9. With against without the map the picture changes by at most 28 of 255 (dirt) and 44 of 255 (rats).
- CHECKED: two-games check, 0 of 80 objects changed in each game. Speed: 6.25 ms a frame before and after, the cap of the test screen. TESTS: `test_particle_normal` (10).
- WHERE IT DOES NOT SHOW YET: the dirt of projectile_howitzer_01.cfg is not drawn in the sequences opened (2410, 2411); for puckle_gun_02.cfg the log says its colour step leaves it clear. Not checked against the exe. The burning gunboat's smoke did not run in sequences 0, 1005 and 2000. The rats need the game's state 1073741824, which no sequence raises.
- LEFT OUT: normal maps with the 6-way light and on streams (no shipped effect has one); exports. Not compared with a picture of the running game.

## Effect pictures in full size, both games (2026-12-24)

Every picture of an effect is loaded in the size it ships in. The viewer's own limits are gone: 256 pixels for still sprites (shipped up to 1,024), 2,048 for flipbooks (up to 9,728 wide), 1,024 for the light and motion maps of Anno 117 (up to 4,096). `app/particle_assets.py`, `particle_117.py`, `gl_particles.py`, `anno_asset_browser.decode_image` (size None).

- The card now gets the shipped packed picture with its own smaller levels, as in the games; before, a shrunken unpacked copy.
- PROVEN (1800 `functions_particle.fxh` SampleMovieTexture, SAMPLETEXTURE2D_LOD at level 0): a flipbook is read at its first level only; the viewer does so too. Anno 117 picks the level by the distance, as before.
- A decoded picture is kept only while an open package uses it. Before, all were kept until the app closed; in full size that could pass 1 GB in Anno 117.
- MEASURED, before / after (memory of the pictures, unpacked in RAM / on the card): heavy_06.cfg 4 / 5 MB, now 36 / 9; factory_11.cfg 4 / 5, now 36 / 9; 117 waterfall_01.cfg 2 / 2, now 10 / 3. The heaviest found, two effects of volcano_main_performance_01.cfg loaded alone (9 pictures): 55 / 73, now 492 / 123; loading 2.3 s, now 1.0 s. Drawing the effects takes as long as before.
- CHECKED: two-games check, 0 of 80 objects changed in each game (it does not cover pictures). TESTS: `test_particle_effects`, `test_particle_117`, `test_particle_normal`.
- LEFT OUT: the unpacked copy in RAM is only needed by cards that cannot read the packed form, but is always made.

## Fire and lamps on a joint, both games (2026-12-24)

What hangs on a model's joint (BONELINK_TRANSFORM) follows three rules. They were found in each exe on its own. Code: `app/joint_hosts.py`, used by `scene_markers.py`, `particle_playback.py`, `particle_assets.py`, `mesh_viewer.py` and the package walk in `anno_asset_browser.py`.

- PROVEN, size: the link takes the joint's position and rotation, never the model's scale; the entry keeps its own (1800 step 0x141c907f0, pose 0x141cac750; 117 step 0x14a306d50, pose 0x1424b5880). Models, props and cloth were right already; effects and lights still took the scale over.
- PROVEN, hidden models: what hangs on a model that is not drawn is not drawn. 1800: the model's update 0x141caa610 clears bit 1 at +0x54 first and sets it once it is drawn; the pose asks for it. 117: 0x1424b2fc0 clears bit 0x200000 at +0x50 first and calls 0x1424bac30, which sets it, only after the steps, the alpha test and the clip test passed. Without the bit the link counts as a failed step (0x141cca4a0, 0x1424d8420).
- This replaces the old rule that a hidden hull lends its bones to the effects on it. That was never proven and is wrong.
- FIXED: a file held on a joint (a torch in a hand) gives its flame and lamp to that joint in every opened object, not only in feedback actors. When a file stands several times in an object, each copy holds its own.
- FIXED: a lamp on a part that a sequence hides for a while goes out with it.
- REACH, size (links on scaled models): 1800 81 effects and 148 lights in 130 CFGs together with models and props; 117 1 effect and 3 lights. Held files with their own lights or effects: 117 324 in 166 CFGs, 1800 4 in 4.
- REACH, shown on an undrawn model with the sequence each file opens with: 1800 34 effects, 3 models, 13 prop containers; 117 145 files, 15 models. Examples: hats of absent scooter riders, the explosion on an airship's destruction hull, torches of guards who have no clip.
- MEASURED: heavy_06.cfg, ten effects: 1.8 cm off and 0.85 of their size before, 0.0 and 1.0 now. santa_reindeer_rudolph.cfg, lamp: 3.3 cm and 1.2 before, 0.0 and 1.0 now. horse_drawn_carriage_colony02_02_rear.cfg: flame and lamp moved from under the carriage to the lamp. 117 flagship_01.cfg: the fire stands inside the drawn basket of its hanging lamp. 117 riders_auxilia_01.cfg at night: each flame is about 5 cm past one end of the torch in its rider's hand.
- CHECKED: two-games check, 1 of 80 objects changed in 1800 (airship.cfg, meant), 0 of 80 in 117. TESTS: `test_joint_hosts` (both games), `test_particle_effects`, `test_animation_stretch`, `test_actor_effects`.
- LEFT OUT:
  - The game may let an entry whose link fails linger for a short fade time (1800 0x141cca4a0, 117 0x1424d8420); the viewer drops it at once.
  - 117: 0x1424bac30 clears the bit again for some draw states (bits 31, 19, 5 and 25 at +0x38 of the state). UNKNOWN which data sets them; not handled.
  - 117: a file held by a file that is itself held (42 records in 15 CFGs, the coliseum's naumachia ships) follows the inner holder; the outer one's movement is not added.
  - Links to a joint that the model lacks, and an orientation written before the link: rows of their own in the [plan](../plans/engine-work-plan.md).

## Lamps and effects moved by their own steps, both games (2026-12-24)

- PROBLEM: a lighthouse's beam, a prison tower's searchlights and the candles on a turning carousel or parade cart stood still while the model under them moved.
- RULE: a LIGHT or PARTICLE runs the same list of steps as a MODEL, and a FILE hands its place on to all in it, so ANIMATION_TRANSFORM, DISTANCESCALE_TRANSFORM and an ORIENTATION that changes with a state move them as they move a model. PROVEN: one list reader for all entries (1800 0x141c98090, 117 0x142320f90) and one run of the list per kind (117 PARTICLE 0x1424c5460, LIGHT 0x14232e760, FILE 0x14232b720).
- BUILT: `scene_markers._moves` gives a record the links a model has in the package's rig (`package_glb.motion_links`, `placement_switch`), its own and those of the FILEs above; `actor_effects.OwnSteps` runs them with the same function (`rdm_skin.motion_delta`) for lamps (`actor_lamps.py`) and effects (`particle_playback.frame_draws`). Behind a joint only the steps after the link count: the joint has moved by the others.
- COUNTED, records that move now: 1800 46 lamps and 45 effects in 66 CFGs; 117 910 lamps and 309 effects in 146 CFGs. All other fields of these and of every other record in those files are the same as before.
- MEASURED, 1800 at night: docks_lighthouse_02_2x2's beam turns 15 degrees in 1.7 s and 45 in 5.0, as its step says (2.618 x 0.06 a second); 3rd_party07_prison_tower's two searchlights swing by 8 degrees; christmas_carousel's nine lamps go round.
- LEFT OUT, the viewer's own choice: a lamp that its steps only shake, by less than a hundredth of its reach, stands still (117: 315 lamps of fires, 1 to 10 mm). Its shadow would have to be drawn anew for every picture.
- TESTS: `test_moving_markers` (each rule for both games), `test_unit_scale`.

## Smoke, steam and fire of objects in the Rust program (2026-12-26)

`app/src/smoke.rs` shows the PARTICLE entries of an object; `files/src/particle_rules.rs` reads the soft edges and the
pull to the camera from the shader of each game.

- In: sequences and hours, soft edges, pull, glow, Anno 1800's darkening at night, slicing, going with the pieces, and
  smoke last in an assembly (viewer's own choice).
- Seen in pictures, Anno 1800: heavy_06 by day, at night, blown up and docked, heavy_02, ornaments_fountain_01.
  Anno 117: food_bakery by day.
- Streams of LineType 1 (`files/src/stream_rules.rs`, `render/shaders/streams.vert`): numbers from each game's shader and
  exe, found at the addresses under "Streams" above. Viewer's own rule: seen from above, nothing of a stream is drawn
  that is lower than the place of the object; the games have terrain there. Seen on ornaments_fountain_01.
- What bends the scene (`files/src/bend_rules.rs`, `render/shaders/bends.frag`). CLOSE: the games do it before what one
  can look through, here it comes after. Runs without an error; not yet seen for certain in a picture.
- Wind (`files/src/wind.rs`), both games: heading, turns, gust, strength and the limit for particles. The addresses are in
  `app/weather_1800.py` and `weather_117.py` and were found there in the exes of this project. Every run has another
  heading, a `--check` always the same. Seen on food_bakery. Dust, plants and cloth do not take this wind yet.
- Effects on joints and people (2026-12-26, both games): `Living::effects` and `Smoke::hangs`; the time of an effect begins with each part
  of its owner's script. Compared in pictures: heavy_06 30 of 30, heavy_02 25 of 25, factory_04 9 of 9, 117 roman_ship_01 12 of 12.
- Trails, particles that stay behind, dimming (2026-12-26, both games): `trail_rules.rs`, `Smoke::trails`, `Particles::follow`. No picture
  has shown a real trail yet: look at 117 coliseum_naumachia.cfg.
- The two strongest lamps on smoke (117): `particle_lamps.rs`; heat haze above the burning hole: `burn/fire.rs`. Not compared with Python.
- What goes into the water is not built: no .cfg of a building has such particles in either game, only ships and effects at sea (counted by DeepSeek, job 1 of `engine-work-plan.md`), and the viewer shows no sea. (Fading with the distance in 117, the sun's shadow on smoke and the steps that move an effect are in: `How::fade`, `particle_shadow.rs`, `Emitter::turns` by `figure/hook.rs`; read in the code 2026-12-26.)
- Fields of the shipped effects that `files/src/rdp.rs` passes over (all 417 of Anno 117 and 307 of Anno 1800 read, 2026-12-26). Anno 1800: none.
  Anno 117, reader `0x14262f690`:
  - `BlendTexIntensity` (44 materials): 0 in every file, so the blended scrolling pictures of particle_bindless.fx:1949 are never used. Nothing to build.
  - `TerrainAdapt` 1 (9 materials, the rats of the granary, dlc03): particles follow the height of the ground (:863). Nothing to see here: our ground is flat.
  - `DepthScale` not 0 (20 files; it needs light maps, which 6 of them have: dust_caldera_explosion_01, smoketrail_volcano_rock_01 and _02, smoke_cloud_huge_01,
    smoke_volcano_huge_05 with 15, smoke_volcano_huge_05_still). MISSING: each pixel is moved in depth by DepthScale x (alpha of LBtF - 0.5) before the
    depth test (:1940, technique ParticleCombinedDepthChange). **ANSWERED 2026-12-26 (Anno 117, PROVEN):**
    - Reader and default: `0x14262f690` reads `DepthScale` (`0x142630c29` `lea rax,[0x1455a42c8]`, `0x142630c42`
      `lea r8,[rbp+91Ch]`, `0x142630c53` `call 0x14042e8e0`) into the material-property temp at `+0x1FC` (base
      `rbp+720h`). Its default is `0.0f`: `0x1426321f0` clears `[rbx+1FCh]` at `0x14263234a` (`89 BB FC 01 00 00`,
      `edi=0` from `0x142632206`), called at `0x14262f8b6`/`0x142631f06` before the properties are read.
    - Copied to the material record (size `0xE8`): `0x142632400` at `0x142632ccd` `8B 87 FC 01 00 00
      mov eax,[rdi+1FCh]` -> `0x142632cd3 89 43 70 mov [rbx+70h],eax`. The record is appended to the `.rdp` particle
      definition's `+0x58` vector (`0x142633026..0x1426330d6`, `add qword [rcx+8],0E8h`; capacity growth calls protected
      `0x1426a5930 -> 0x14b0d13a0`, not read).
    - `0x142633490` (called by `0x14262d810` at `0x14262dd09`) reads `ParticleCount`, `P_Starts`, `P_Ends`, `P_Materials`
      and builds deduplicated `0xB8` runtime entries in the definition's `+0xD8` vector (material index resolved at
      `0x142633893..0x14263389d`, `imul r14,rax,0E8h; add r14,[r13+58h]`; new entry via `0x1425529e0` at `0x1426339b4`,
      `add qword [r15+8],0B8h` at `0x1426339b9`; growth at `0x1426a16f0 -> 0x14b0c64b0`, protected, not read).
    - **Condition:** `0x1425529e0` sets bit `0x40` of entry `+0x0C` iff `DepthScale != 0.0f`:
      `0x142552ac1 C5 FA 10 4B 70 vmovss xmm1,[rbx+70h]`, `0x142552ac6 vxorps xmm0,xmm0,xmm0`,
      `0x142552aca vucomiss xmm1,xmm0`, `0x142552ace 7A 06 jp 0x142552ad6`, `0x142552ad0 75 04 jne 0x142552ad6`,
      `0x142552ad2 32 C0 xor al,al`, `0x142552ad6 B0 40 mov al,40h`, `0x142552ad8 80 E2 BF and dl,0BFh`,
      `0x142552adb 0A D0 or dl,al`, `0x142552add 41 88 53 0C mov [r11+0Ch],dl`. Nothing else sets that bit.
    - **Technique chosen:** `0x1425a44d0` (`0x1425a2440 -> 0x1425a32e0 -> 0x1425a44d0`; `0x1425a3352..0x1425a338f`
      loops the definition's `+0xD8` entries, stride `0xB8`) computes the effect technique index in `edi`:
      `0x1425a4674 A8 40 test al,40h` / `0x1425a4676 setne dil` / `0x1425a467a 83 C7 0B add edi,0Bh` (opaque:
      `11` = `ParticleOpaqueWithDepth`, `12` = `ParticleOpaqueWithDepthChange`);
      `0x1425a46b9 F6 43 0C 40 test byte [rbx+0Ch],40h` / `0x1425a46bf setne dil` / `0x1425a46c3 83 C7 07 add edi,7`
      (`7` = `ParticleCombined`, `8` = `ParticleCombinedDepthChange`);
      `0x1425a46c8 F6 43 0C 40 test byte [rbx+0Ch],40h` / `0x1425a46ce setne dil` / `0x1425a46d2 83 C7 09 add edi,9`
      (`9` = `ParticleCombinedDownscaled`, `10` = `ParticleCombinedDownscaledDepth`). Line materials (`entry+0x0E` =
      material `LineType` != 0) take `5`/`6` (`ParticleLine`/`ParticleLineReflection`, `0x1425a4633..0x1425a4646`) and
      never a DepthChange technique. Indices are declared order in `particle_bindless.fx` (0 `ParticleDefault`, 1
      `ParticleReflection`, 2 `ParticleWave`, 3 `ParticleChurn`, 4 `ParticleRefraction`, 5 `ParticleLine`, 6
      `ParticleLineReflection`, 7/8/9/10/11/12 as above); the even/odd pairs are exactly the three techniques whose
      `PassthroughDefines` add `PARTICLE_DEPTH_CHANGE` (shader lines 2709, 2748, 2785). The index is stored in the
      batch record at `0x1425a475a 41 89 3F mov [r15],edi`.
    - **Selection call and draw:** render callback `0x142634410` (thunks `0x1422ae560` etc; type in `edx`) gets the
      batch vector via `0x1425a3270` (`0x142634485`) and the effect from `[0x1472E7288h]+0x1E0`
      (`0x142634469 4D 8B A1 E0 01 00 00 mov r12,[r9+1E0h]`; loaded from `data/shaders/fx/particle_bindless.fx` at
      `0x14259eec0`). In the batch loop it calls `0x1426347a0 41 8B 55 00 mov edx,[r13]`,
      `0x1426347a4 49 8B CC mov rcx,r12`, `0x1426347a7 E8 E4 4F EB FF call 0x1424e9790`, which selects technique
      `edx` in the effect's `+0x38` table (`0x1424e97c0..`), then draws the batch (`0x1424e9870`, command-list draws,
      `0x1424e9950`). If `0x1424e9790` returns not 1 the batch is skipped (`0x1426347ac..0x1426347af`).
    - **`MaterialParams.w`:** `0x1425a33d0` fills the `PerConfigData` appended to `CParticleManager+0x460` (stride
      `0x150`; GPU `ConfigDataBuffer` created at `0x1425a4f85` with `imul ecx,edx,150h`). For each of up to 8 materials
      (`def+0x58`, stride `0xE8`) it writes `MaterialParams[i].w` at element `+0x8C+i*0x10` (`MaterialParams` at `+0x80`,
      float4 each): `0x1425a3b7e 47 38 AC 01 D4 00 00 00 cmp byte [r9+r8+0D4h],r13b` (`LineType == 0`), then
      `0x1425a3ba2 49 8D 40 70 lea rax,[r8+70h]` -> `0x1425a3bb7 49 03 C1 add rax,r9` -> `0x1425a3bc4 8B 00 mov eax,[rax]`
      -> `0x1425a3bc6 41 89 82 84 00 00 00 mov [r10+84h],eax` (`r10` = element `+8+i*0x10`); if `LineType != 0` it loads
      `entry+0xDC` (`LineTiling`) instead (`0x1425a3bb0 49 8D 80 DC 00 00 00 lea rax,[r8+0DCh]`). So for a normal
      particle material **`MaterialParams[i].w = DepthScale`** (bit-exact float from `.rdp`; 0 if the tag is absent);
      for line materials `.w = LineTiling` and DepthScale is not used. Shader: `particle_bindless.fx:1941` reads this
      `.w` as `depthScale` only under `PARTICLE_DEPTH_CHANGE`, and applies it only inside `IsMovieParticle` and
      `data.DrawCall.Flags & PCF_6_WAY_LIGHTING` (`:1935..1944`), which is why the depth shift is seen only with a
      light map even though the exe selects the DepthChange technique from `DepthScale != 0` alone.
    - Protected code met but not needed/read: `0x1426a5930 -> 0x14b0d13a0`, `0x1426a16f0 -> 0x14b0c64b0` (vector
      capacity growth only), `0x1425a2e90 -> 0x14ae69ea0` (secondary vtable slot 1, not used in this path), and the
      vector-grow helpers `0x14269bea0 -> 0x14b08c2e0`, `0x14269c0a0 -> 0x14b08d070`, `0x14269c2b0 -> 0x14b090360`,
      `0x14269c4b0 -> 0x14b092fa0`. No protected address was read.
    - BUILT 2026-12-26 (`particles.rs` `Kind::Moves`, `particles.frag` MOVES_DEPTH): a shader of its own, only for flipbooks with light maps and a
      scale that is not 0; the soft edge still takes the place before, as in the game. No picture yet.
  - `ComplexLighting` 1 (smoketrails_volcano_huge_01, smoke_volcano_huge_05, _still): lit by every lamp near the pixel, spots too
    (functions_particles.fxh:81). BUILT 2026-12-26 (`particle_lamps.rs`). Seen at `volcano_main_performance_01` by night, 12 s after it broke out:
    the smoke over the crater is lit by it, which was black before.
- FIXED 2026-12-26 (Rust): the blast of a show pushes smoke and fires away again (`u_frame_seconds` was never set, so they stood still).
- Numbers of the light on particles (both games) come from the shipped shaders (`particle_rules.rs` `Shares`), the 37 steps from each exe, and what
  only adds light glows by the light document's NightGlowBrightness in 117 (2026-12-26). Ramps are looked up by the square root, as the game does.

- **Smoke goes with the wind** (checked by pictures 2026-12-27, v0.0.13): the same building at the headings 0 and 90, from above and from the side: `service_02`, `heavy_08`, `factory_02` of Anno 1800 and
  `heavy_bronze` of Anno 117. It leans to the game's +x at 0 and to +z at 90, so with the wind, and a quarter turn of the wind turns it a quarter turn; clearest in Anno 117. Anno 117 loads the
  direction at 0x1424c4a6d and 0x1424c4a72 (read again that day). Not read again: the sign inside the shipped shaders. Not looked at: smoke of ships and of shows. No sound of either game goes by the
  wind's direction (looked for by names; the wind sounds of Anno 1800 are set to a side by hand).

## Explosions, impacts and fireworks: which one plays (2026-12-26)

### Anno 1800: which hit is shown

- PROVEN, what plays: `rdgs::CPropertyProjectile::OnImpact` (`0x140d8e4e0`) takes the hit type of the shot (`0x140d8e970`
  `movsx rcx,word ptr [rsi+98h]`), its entry in `EffectSequences` of the projectile (`0x140d8e978` `movzx ecx,word ptr
  [rax+rcx*2+78h]`) and the number of that sequence (`0x140d8e98f` `[rax+rcx*4+0EA0h]`), and starts it on the projectile's
  own .cfg. 0 to 5 are `HitWood`, `HitBrick`, `HitSteel`, `HitConcrete`, `MissWater`, `MissLand` (datasets.xml
  `MilitaryHitType`); asset 2001270 gives them the sequences 2400, 2401, 2402, 2403, 2410, 2411. Open a
  `projectile_*.cfg` and choose one of them to see it.
- PROVEN, a direct hit: `0x140cfe980` collects the points of the target that its .ifo names `hit_wood`, `hit_brick`,
  `hit_metal`, `hit_concrete` (table `0x145123d70`, four names, the place in it is the hit type), in that order. A target
  without any has one point of type 0, wood (`0x140cfea8e` to `0x140cfea9d`). The shots of a salvo take one after the other
  (`0x140cfe418` to `0x140cfe426`). Shipped: 232 .ifo with 449 wood, 179 brick, 513 metal and 201 concrete points.
- PROVEN, a miss: water, or land where the cell under it has bit 8 (`0x140cfe2ea` to `0x140cfe2f8`: `(0x20 | bit) >> 3`).
- PROVEN, an `ExplodingProjectile` (mortar, howitzer, torpedo, bomb): always `MissWater` or `MissLand`, by the height of the
  ground above 0 (`0x140d8e347` to `0x140d8e3a8`); what stands there does not count. That the block
  `0x14200ec90` returns, which decides it, is `Exploder` is INFERRED from what `OnImpact` takes out of it.
- The sound of a hit goes by the same type: `SessionSoundConfig`, `ProjectileHitMaterialSwitchConfig`, in asset 9899004.

- Built for the shows (2026-12-27, `Kind::misses` in `rust/app/src/explosions.rs`): the shell of the monster gun and the bomb of the airship go off with `missland`, over the water with `misswater`,
  on the ground under the place that they hit and as large as in the game. Before, the shell showed nothing, and the bomb showed `hitconcrete` at the height of the roof: its sparks are worked out
  beforehand over a ground at their own height, so they lay in the air. The stones and the earth that a rock of the volcano (Anno 117) throws up hung there for the same reason.

### Anno 117: which hit is shown

- PROVEN in the data: each `Projectile` names an `ImpactConfigFile` for Ground, Water, Sand, Wood, Stone and Soldier.
  `UnitFeature`, `ProjectileConfig`, `ImpactMaterialTable` (asset 28044) leads there from the material of what is hit: BLDStone,
  BLDBrick, BLDConcrete, BLDSteel, BLDCoal, BLDStreetStone, BLDBridgeStone, ENVCoastRock, ENVMountain, ENVMountainTop and
  ENVHarbor to Stone; BLDWood, BLDBridgeWood, UNTShipWood and UNTSiegeEngineWood to Wood; BLDSand and ENVCoastSand to Sand;
  BLDWater, ENVLake, ENVLakeShore, ENVSea and ENVSeaClose to Water; UNTArmoredBody and UNTBody to Soldier; all others to
  Ground (the default in properties.xml). Read at `0x1428b8360`.
- PROVEN in the exe (2026-12-26), the hit itself, `0x143bc3b10`: it takes the material of what is hit (`0x143bc3a30`) and
  gives it to `0x143bc65c0`, which starts the effect.
  - The table is 51 numbers of 16 bits at +0x770 of the record of `UnitFeature` (cleared to 0, Ground: `0x1428b6ac0`);
    place `n` is the n-th name of the DataSet `MaterialType` (names from `0x145657d38` on; UNTShipWood is 22), not its `Id`.
  - `movsx rcx,[r15+r13*2+770h]` at `0x143bc67ae`: a material above 50, or a result above 5, shows no effect. Then the
    list of that ImpactMaterial in the Projectile's record: 24 bytes each from +0x78 on (`0x143bc67f4` to `..6800`). An
    empty list shows nothing; there is no way back to Ground. Of several `Variations` one is drawn evenly
    (`0x143bc681d`). `UseRandomRotation` (+0x70) turns it anyhow about the upright axis (`0x143bc68ff`).
  - The material is `0x143bc63f0`: first the `SoundEmitter/MaterialType` of the asset that is hit (+0x698, read at
    `0x1428474d4`, asked at `0x143bc6457`), when it is not NONE; else the material that the session has for that spot
    of the ground (`0x14329e6c0`); else the kind of ground, by a table of asset 9899004 (+0x550, `0x143bc6572`).
  - Water (1) and UNTShipWood set the byte +0xE0 of the projectile (`0x143bc3bff`, `0x143bc3bf9`): use not followed,
    nothing of ours waits for it.
- `_deprecated`: of its 101 explosion and firework files (221 .rdp and 6 .cfg in all) other shipped files name 7:
  `ci_fire_02`, `ci_fire_smoke_01` (221 files, 5 of them assets), `fire_moveable_standard_01`, `heavy_prod_sparks_square`,
  `hit_wood_base`, `hit_wood_base_smoke` and `metal_shards_explosion_smoke` (all three: ship_01.cfg). No firework among them.
- The default of `ExplosionEffects` (`effects/military/explosions/harbor_generic_xpl_01.cfg`) is NOT PRESENT in Anno 117.

### Whether each of them plays when it is opened

Checked in the Rust program with the test `how_effects_play` (`rust/app/src/smoke.rs`; `ANNO_PLAYED` names a list of files): every
file with explosion, impact, hit, firework, dynamite or projectile in its path that places something, in each of its sequences.

- Anno 1800: 104 files, 100 with effects, and all 100 play. Without effects by their own data: `cultural_02_module_10_no_fireworks`,
  `firework_platform_01_no_effects`, `impact_crater_01` (a decal) and `dynamite_01` (a model).
- Anno 117: 29 files, 28 with effects, and all 28 play. `meteorite_impact_location_01` is models and a decal.
- NOT PRESENT in the archives of Anno 1800, so these parts are missing in the game too: `propaganda_impact_01.rdp` and
  `propaganda_impact_02.rdp` (the hits 2410 and 2411 of `dm_propaganda_impact_01` and `_02` show nothing), `explo_dust_01.rdp` and
  `explo_dust_streaks_01.rdp` (`dust_explosion_stone` is only its stones), `vl_pucklegun_new.rdp` (`puckle_gun_01`).
- Never seen because the file itself keeps their colour at alpha 0 in every state: the last column of the tables. Exceptions:
  `line_cloudy_white` and `cannon_ball_small_01` are trails, and a shot that stands still leaves none.

MENDED on 2026-12-26:

- `projectile_howitzer_*`, `projectile_mortar_01` and `projectile_bomb_01` showed the ball and no explosion in the sequences 2400,
  2403 and 2411 (and 2410 half of it). Cause, our own rule and none of the games: where no model is drawn, a stand-in state was raised that
  shows one, here 32, and at 32 these effects have alpha 0. A sequence that was picked and starts effects needs no stand-in
  (`parts::whole`).
- `impact_brick`, `impact_concrete`, `impact_metal`, `puckle_gun_01` (1800) opened empty and offered no sequence, and the impacts of
  117 did not offer their only one (100690433, "Neutral Die 1"); `impact_water_big_radial_01` lacked its column of water. Now the
  sequences are offered also when only effects wait for them, or when nothing plays without the only one. VIEWER CHOICE: an
  effect without a model that shows nothing by itself opens in the first sequence that shows it (`Shelf::in_its_moment`); in the game the hit
  starts it.
- `kamikaze_projectile_a` was a point in the picture: its ring that bends the picture is scaled by 15,000 and sent the camera 12 km
  away. What only bends the picture no longer counts for the camera (`Smoke::reach`).

OPEN: entries that no sequence starts run from the shot on, not from the hit (howitzer and mortar: `water_shot_miss_01`,
`water_shot_miss_01_02`, `dirt_shot_miss`, `dirt_shot_miss_02`, `hit_distortion_base`, `very_large_area_water_miss_01`). They play once, 1 to 4 s. How
long a shot flies follows from `ProjectileSpeed` (mortar 4, howitzer 40) and the distance, so a mortar shell has them behind it when it
lands. The viewer has no flight and begins both at once.

In the tables: *Asset* is the first asset that names the file; "own" is what it plays when nothing is picked; *Brightest at* is the second at which
most of it is seen (alpha times area of all particles, 120 moments); the size is that of all particles over the whole run. In Anno 1800 the
sequences are 2400 wood, 2401 brick, 2402 steel, 2403 concrete, 2410 water, 2411 land, 0 in flight. The sounds are without their beginning
`wwe_sfx_` (1800, `ProjectileSounds/ProjectileImpact` of the asset, or a SOUND track) and `evt_` (117, `OBJ_ProjectileImpact`).

#### Anno 1800

| Effect | Asset | Sequence | Seconds | Then | Brightest at | Size in m | Sound of the game | Never seen |
|---|---|---|---|---|---|---|---|---|
| `firework_stage_v01` | 50342 | own | 33.8 | loops | 11.1 | 17 x 24 x 15 | none |  |
| `firework_stage_v02` | 50342 | own | 26.6 | loops | 14.5 | 19 x 26 x 15 | none |  |
| `thank_you_firework` | none | own | 26.6 | loops | 14.5 | 23 x 31 x 18 | jp_firework_big, jp_firework_crazy, jp_firework_launch |  |
| `unicorn_firework` | none | own | 33.8 | loops | 11.1 | 20 x 29 x 18 | jp_firework_big, jp_firework_crazy, jp_firework_launch, jp_firework_small |  |
| `3rd_party_10_fireworks_01`, `guild_house_01` | 128996, 110497 | own | 8.2 | loops | 1.8 | 6.3 x 9.4 x 6.1 | none |  |
| `dm_big_mine_projectile` | none | 0 | 0.4 | loops | 0.2 | 1.2 x 1.0 x 1.0 | none |  |
|  |  | 2400 | 6.3 | ends | 2.2 | 16 x 16 x 16 |  |  |
|  |  | 2402 | 3.2 | ends | 1.4 | 16 x 16 x 16 |  |  |
|  |  | 2403 | 4.9 | ends | 2.2 | 16 x 16 x 16 |  |  |
|  |  | 2410 | 4.0 | ends | 2.1 | 16 x 16 x 16 |  |  |
| `dm_regular_mine_projectile` | none | 1050 | 4.9 | ends | 2.2 | 16 x 16 x 16 | none |  |
|  |  | 1051 | 3.2 | ends | 1.4 | 16 x 16 x 16 |  |  |
|  |  | 1052 | 6.3 | ends | 2.2 | 16 x 16 x 16 |  |  |
|  |  | 2300 | 4.0 | ends | 2.1 | 16 x 16 x 16 |  |  |
| `dm_propaganda_impact_01` | none | 0 | 1.0 | loops | 1.0 | 1.3 x 1.2 x 1.3 | none | line_cloudy_white, propaganda_impact_01 |
| `dm_propaganda_impact_02` | none | 0 | 1.0 | loops | 1.0 | 1.3 x 1.2 x 1.3 | none | line_cloudy_white, propaganda_impact_02 |
| `dynamite_shop` | 101122 | own | 16.3 | loops | 0.2 | 8.8 x 7.9 x 9.9 | none |  |
| `dynamite_target_decal_01` | 102487 | own | 2.0 | loops | 0.0 | 1.0 x 1.0 x 1.0 | none |  |
| `ci_explosion_01` | 141655 | own | 3.1 | ends | 1.7 | 5.4 x 6.2 x 6.5 | none |  |
| `ship_target_decal_01` | none | own | 2.0 | loops | 0.0 | 1.0 x 1.0 x 1.0 | none |  |
| `dust_explosion_stone` | none | own | 17.7 | loops | 0.4 | 12 x 3.3 x 9.7 | none | explo_dust_01, explo_dust_streaks_01 |
| `explosion_01_land` | none | own | 3.1 | loops | 1.2 | 9.1 x 4.2 x 9.3 | none |  |
| `explosion_01_water` | 111151 | own | 7.2 | loops | 0.8 | 6.5 x 5.9 x 6.5 | none |  |
| `harbor_building_explosion_01` | 101994 | own | 5.3 | ends | 0.7 | 5.8 x 3.8 x 5.9 | none |  |
| `harbor_generic_xpl_01` | 2001270 | own | 4.5 | ends | 1.0 | 9.1 x 8.8 x 9.7 | none |  |
| `harbor_generic_xpl_02` | 1010560 | own | 3.3 | ends | 0.9 | 5.8 x 5.9 x 6.7 | none |  |
| `harbor_generic_xpl_03` | 1010278 | own | 4.5 | ends | 1.0 | 3.4 x 3.1 x 3.6 | none |  |
| `impact_brick` | none | 1090 | 3.5 | ends | 1.1 | 4.9 x 2.3 x 5.0 | none |  |
| `impact_concrete` | none | 1090 | 3.3 | loops | 1.1 | 4.9 x 2.3 x 5.0 | none |  |
| `impact_metal` | none | 1090 | 3.2 | loops | 0.9 | 2.9 x 1.2 x 2.7 | none |  |
| `impact_wood` | none | own | 2.9 | ends | 1.1 | 3.4 x 2.7 x 3.1 | none |  |
| `land_impact_01` | none | own | 2.9 | ends | 0.8 | 5.3 x 3.4 x 5.4 | none |  |
| `water_impact_01` | 2001270 | own | 4.0 | ends | 1.4 | 5.2 x 5.3 x 5.2 | none |  |
| `dropgood_parachute_water` | 1051 | 0 | 1.7 | loops | 0.2 | 0.4 x 0.4 x 0.4 | com_water_impact_os |  |
|  |  | 2400, 2403, 2410 | 2.1 | ends | 1.6 | 10 x 11 x 10 |  |  |
|  |  | 2411 | 2.5 | 1 of 3 loop | 1.6 | 11 x 11 x 10 |  |  |
| `dropgood_parachute_watermine` | 1048 | 0 | 1.7 | loops | 0.2 | 0.4 x 0.4 x 0.4 | com_sea_mine_impact_os |  |
|  |  | 2400, 2403, 2410, 2411 | 2.1 | ends | 1.6 | 5.2 x 5.3 x 5.2 |  |  |
| `flak_cannon_01` | 2037 | 0 | 3.3 | loops | 0.1 | 0.7 x 0.6 x 0.6 | com_small_single_impact_os | cannon_ball_small_01, hit_wood_base |
|  |  | 2400, 2411 | 3.3 | 2 of 3 loop | 0.4 | 0.9 x 0.3 x 0.8 |  |  |
|  |  | 2401 | 3.3 | 2 of 4 loop | 0.3 | 3.0 x 1.5 x 2.6 |  |  |
|  |  | 2402 | 3.3 | 3 of 5 loop | 0.7 | 2.4 x 3.0 x 2.7 |  |  |
|  |  | 2403 | 3.6 | 2 of 4 loop | 0.2 | 3.0 x 1.5 x 2.5 |  |  |
|  |  | 2410 | 3.3 | 3 of 4 loop | 2.1 | 2.4 x 2.7 x 2.7 |  |  |
| `kamikaze_projectile_a` | 102080 | own | 2.9 | ends | 0.2 | 31 x 8.4 x 31 | com_kamikaze_impact_os |  |
| `projectile_bomb_01` | 1047 | 0 | 1.7 | loops | 0.2 | 0.4 x 0.4 x 0.4 | com_bomb_impact_os |  |
|  |  | 2400 | 4.3 | ends | 0.7 | 8.3 x 7.3 x 8.9 |  |  |
|  |  | 2403 | 2.9 | ends | 1.2 | 10 x 5.7 x 11 |  |  |
|  |  | 2410 | 2.9 | ends | 1.0 | 8.1 x 7.9 x 8.9 |  |  |
|  |  | 2411 | 3.4 | ends | 1.2 | 9.2 x 3.8 x 10 |  |  |
| `projectile_cannon_01` | 100501 | 0 | 1.1 | loops | 0.6 | 1.3 x 0.7 x 0.8 | com_big_multi_impact_os, com_mid_multi_impact_os, com_small_single_impact_os |  |
|  |  | 2400, 2401, 2402, 2403, 2410 | 3.6 | ends | 1.1 | 4.9 x 2.9 x 5.0 |  |  |
|  |  | 2411 | 3.6 | ends | 1.1 | 4.9 x 3.1 x 5.0 |  |  |
| `projectile_cannon_area_very_large_01` | 101955 | 0 | 1.0 | loops | 0.1 | 0.4 x 0.4 x 0.4 | com_big_bertha_impact_os |  |
|  |  | 2410 | 3.9 | ends | 0.7 | 10 x 9.0 x 9.9 |  |  |
|  |  | 2411 | 3.4 | ends | 1.1 | 23 x 8.7 x 25 |  |  |
| `projectile_cannon_large_01` | none | 0 | 1.7 | loops | 0.1 | 0.5 x 0.5 x 0.5 | none |  |
|  |  | 2400 | 6.2 | ends | 1.4 | 8.4 x 6.7 x 7.9 |  |  |
|  |  | 2401 | 3.1 | ends | 1.0 | 7.9 x 3.8 x 8.0 |  |  |
|  |  | 2402 | 4.1 | ends | 1.4 | 8.0 x 5.3 x 8.1 |  |  |
|  |  | 2403 | 3.6 | ends | 1.2 | 9.8 x 4.7 x 10 |  |  |
|  |  | 2410 | 2.9 | ends | 1.4 | 6.8 x 4.4 x 6.9 |  |  |
|  |  | 2411 | 3.4 | ends | 0.7 | 9.8 x 6.5 x 9.9 |  |  |
| `projectile_cannon_medium_01` | none | 0 | 0.3 | loops | 0.0 | 0.4 x 0.4 x 0.4 | none | hit_brick_base, hit_brick_base_smoke, hit_concrete_base, hit_concrete_base_smoke, hit_distortion_base, hit_metal_base_smoke02, hit_wood_base, hit_wood_base_smoke, water_shot_miss_01_02 |
|  |  | 2400, 2401, 2402, 2403 | 3.1 | ends | 0.6 | 3.1 x 2.7 x 3.0 |  |  |
|  |  | 2410 | 2.9 | ends | 1.4 | 2.6 x 2.6 x 2.6 |  |  |
|  |  | 2411 | 4.0 | ends | 1.1 | 4.0 x 2.6 x 4.1 |  |  |
| `projectile_cannon_medium_line_ship_01` | 101974 | 0 | 1.1 | loops | 0.6 | 1.7 x 0.9 x 1.0 | com_big_multi_impact_os, com_mid_single_impact_os | hit_wood_base, hit_wood_base_smoke |
|  |  | 2400, 2401, 2402, 2403 | 3.6 | ends | 1.0 | 4.9 x 2.7 x 5.0 |  |  |
|  |  | 2410 | 3.6 | ends | 1.0 | 4.9 x 2.3 x 5.0 |  |  |
|  |  | 2411 | 3.6 | ends | 1.0 | 4.9 x 3.1 x 5.0 |  |  |
| `projectile_cannon_modern_01` | 102033 | 0 | 0.2 | loops | 0.0 | 0.4 x 0.4 x 0.4 | com_airship_gun_impact_os, com_big_single_impact_os |  |
|  |  | 2400, 2401, 2402, 2403 | 3.6 | ends | 1.1 | 4.9 x 3.4 x 5.0 |  |  |
|  |  | 2410 | 3.6 | ends | 1.1 | 4.9 x 2.9 x 5.0 |  |  |
|  |  | 2411 | 3.6 | ends | 1.1 | 4.9 x 3.5 x 5.0 |  |  |
| `projectile_cannon_modern_small_01` | 102267 | 0 | 0.2 | loops | 0.0 | 0.4 x 0.4 x 0.4 | com_small_single_impact_os |  |
|  |  | 2400, 2401, 2402, 2403, 2410 | 3.6 | ends | 1.1 | 4.9 x 2.9 x 5.0 |  |  |
|  |  | 2411 | 3.6 | ends | 1.1 | 4.9 x 3.5 x 5.0 |  |  |
| `projectile_cannon_small_01` | 101973 | 0 | 3.6 | 2 of 8 loop | 1.1 | 4.9 x 2.9 x 5.0 | com_small_single_impact_os |  |
|  |  | 2400, 2401, 2402, 2403, 2410 | 3.6 | ends | 1.1 | 4.9 x 2.9 x 5.0 |  |  |
|  |  | 2411 | 3.6 | ends | 1.1 | 5.2 x 3.0 x 5.4 |  |  |
| `projectile_cannon_small_02` | none | 0 | 3.6 | 3 of 9 loop | 1.1 | 4.9 x 2.9 x 5.0 | none |  |
|  |  | 2400, 2401, 2402, 2403, 2410 | 3.6 | ends | 1.1 | 4.9 x 2.9 x 5.0 |  |  |
|  |  | 2411 | 3.6 | ends | 1.1 | 5.2 x 3.0 x 5.4 |  |  |
| `projectile_chain_shot_01` | 102626 | 0 | 0.3 | loops | 0.0 | 0.4 x 0.4 x 0.4 | com_small_single_impact_os | hit_brick_base, hit_brick_base_smoke, hit_concrete_base, hit_concrete_base_smoke, hit_distortion_base, hit_metal_base_smoke02, hit_wood_base, hit_wood_base_smoke, water_shot_miss_01_02 |
|  |  | 2400, 2401, 2402, 2403 | 3.1 | ends | 0.6 | 3.1 x 2.7 x 3.0 |  |  |
|  |  | 2410 | 2.9 | ends | 1.4 | 2.6 x 2.6 x 2.6 |  |  |
|  |  | 2411 | 4.0 | ends | 1.1 | 4.0 x 2.6 x 4.1 |  |  |
| `projectile_dynamite_01` | 101204 | 0 | 1.7 | loops | 0.2 | 1.2 x 1.0 x 1.0 | dynamie_fishing_impact_os |  |
|  |  | 2410 | 6.4 | ends | 2.1 | 11 x 8.7 x 12 |  |  |
| `projectile_dynamite_testing2` | none | 0 | 5.7 | 1 of 8 loop | 1.8 | 17 x 10 x 18 | none |  |
|  |  | 1070 | 5.7 | ends | 0.6 | 17 x 10 x 18 |  |  |
|  |  | 2410 | 5.7 | ends | 1.3 | 20 x 10 x 22 |  |  |
| `projectile_firebomb` | 101562 | 0 | 0.8 | loops | 0.8 | 0.8 x 0.8 x 0.8 | com_ignite_impact_os |  |
|  |  | 2400, 2402, 2403, 2410 | 3.5 | ends | 0.9 | 5.1 x 5.4 x 4.7 |  |  |
|  |  | 2401 | 2.9 | ends | 1.4 | 2.1 x 2.1 x 2.1 |  |  |
| `projectile_fishing_net_01` | 105525 | 2410 | 2.0 | ends | 1.3 | 4.0 x 1.4 x 4.4 | exp_optatt_diver |  |
| `projectile_flamethrower_01` | 102405 | 0 | 0.8 | loops | 0.8 | 0.8 x 0.8 x 0.8 | none |  |
|  |  | 2400, 2401, 2402, 2403 | 3.5 | ends | 0.9 | 5.1 x 5.4 x 4.7 |  |  |
|  |  | 2410 | 2.9 | ends | 1.4 | 2.1 x 2.1 x 2.1 |  |  |
| `projectile_flamethrower_blue_01` | 1538 | 0 | 0.8 | loops | 0.6 | 0.5 x 0.5 x 0.5 | none |  |
|  |  | 2400, 2401, 2402, 2403 | 3.5 | ends | 1.0 | 3.0 x 3.3 x 2.9 |  |  |
|  |  | 2410 | 2.9 | ends | 1.4 | 2.1 x 2.1 x 2.1 |  |  |
| `projectile_howitzer_01` | 102338 | 0 | 1.0 | loops | 1.0 | 1.3 x 1.2 x 1.3 | com_small_single_impact_os | line_cloudy_white |
|  |  | 2400 | 4.3 | ends | 0.7 | 8.3 x 7.3 x 8.9 |  |  |
|  |  | 2403 | 2.9 | ends | 1.2 | 10 x 6.2 x 11 |  |  |
|  |  | 2410 | 2.5 | ends | 1.1 | 16 x 16 x 16 |  |  |
|  |  | 2411 | 3.4 | ends | 1.2 | 9.2 x 5.3 x 10 |  |  |
| `projectile_howitzer_02` | 102339 | 0 | 1.0 | loops | 1.0 | 1.3 x 1.2 x 1.3 | com_mid_single_impact_os | line_cloudy_white |
|  |  | 2400 | 4.3 | ends | 0.7 | 8.3 x 7.3 x 8.9 |  |  |
|  |  | 2403 | 2.9 | ends | 1.2 | 10 x 6.2 x 11 |  |  |
|  |  | 2410 | 2.5 | ends | 1.1 | 21 x 21 x 21 |  |  |
|  |  | 2411 | 3.4 | ends | 1.2 | 9.2 x 5.3 x 10 |  |  |
| `projectile_howitzer_03` | 102340 | 0 | 1.0 | loops | 1.0 | 1.3 x 1.2 x 1.3 | com_big_multi_impact_os | line_cloudy_white |
|  |  | 2400 | 4.3 | ends | 0.7 | 8.3 x 7.3 x 8.9 |  |  |
|  |  | 2403 | 2.9 | ends | 1.2 | 10 x 6.2 x 11 |  |  |
|  |  | 2410 | 2.5 | ends | 1.1 | 19 x 21 x 19 |  |  |
|  |  | 2411 | 3.4 | ends | 1.2 | 9.2 x 5.3 x 10 |  |  |
| `projectile_mortar_01` | 100444 | 0 | 1.0 | loops | 1.0 | 1.3 x 1.2 x 1.3 | com_mortar_impact_os | line_cloudy_white |
|  |  | 2400 | 4.3 | ends | 0.7 | 8.3 x 7.3 x 8.9 |  |  |
|  |  | 2403 | 2.9 | ends | 1.2 | 10 x 6.2 x 11 |  |  |
|  |  | 2410 | 2.5 | ends | 1.1 | 19 x 21 x 19 |  |  |
|  |  | 2411 | 3.4 | ends | 1.2 | 9.2 x 5.3 x 10 |  |  |
| `projectile_mortar_battery_01` | none | 0 | 8.3 | 1 of 6 loop | 1.4 | 5.2 x 5.3 x 5.2 | none | very_large_area_water_miss_02 |
|  |  | 2400 | 4.3 | ends | 0.6 | 8.1 x 7.3 x 8.5 |  |  |
|  |  | 2403 | 2.9 | ends | 1.1 | 10 x 6.2 x 11 |  |  |
|  |  | 2410 | 2.9 | ends | 0.7 | 7.9 x 4.3 x 8.9 |  |  |
|  |  | 2411 | 3.4 | ends | 1.1 | 9.2 x 5.3 x 10 |  |  |
| `projectile_rocket_01` | 7081 | 0 | 0.8 | loops | 0.8 | 0.8 x 0.8 x 0.8 | com_rocket_impact_os |  |
|  |  | 2400, 2402, 2403, 2410 | 3.5 | ends | 0.9 | 5.1 x 5.4 x 4.7 |  |  |
|  |  | 2401 | 2.9 | ends | 1.4 | 2.1 x 2.1 x 2.1 |  |  |
| `projectile_torpedo_01` | 100445 | 0 | 0.4 | loops | 0.2 | 1.2 x 1.0 x 1.0 | com_big_multi_impact_os, com_torpedo_impact_os |  |
|  |  | 2400 | 6.3 | ends | 2.2 | 9.8 x 7.7 x 10 |  |  |
|  |  | 2402 | 3.2 | ends | 1.4 | 12 x 7.4 x 13 |  |  |
|  |  | 2403 | 4.9 | ends | 1.8 | 11 x 7.7 x 9.9 |  |  |
|  |  | 2410 | 4.0 | ends | 2.0 | 8.0 x 7.4 x 7.8 |  |  |
| `projectile_torpedo_02` | 100458 | 0 | 0.4 | loops | 0.2 | 1.2 x 1.0 x 1.0 | com_torpedo_impact_os |  |
|  |  | 2400 | 6.3 | ends | 1.7 | 16 x 20 x 16 |  |  |
|  |  | 2402 | 3.2 | ends | 1.4 | 16 x 20 x 16 |  |  |
|  |  | 2403 | 4.9 | ends | 1.7 | 16 x 20 x 16 |  |  |
|  |  | 2410 | 3.8 | ends | 1.7 | 18 x 24 x 18 |  |  |
| `projectile_torpedo_03` | 100459 | 0 | 0.4 | loops | 0.2 | 1.2 x 1.0 x 1.0 | com_torpedo_impact_os |  |
|  |  | 2400 | 6.3 | ends | 2.2 | 16 x 16 x 16 |  |  |
|  |  | 2402 | 3.2 | ends | 1.4 | 16 x 16 x 16 |  |  |
|  |  | 2403 | 4.9 | ends | 2.2 | 16 x 16 x 16 |  |  |
|  |  | 2410 | 4.0 | ends | 2.1 | 16 x 16 x 16 |  |  |
| `puckle_gun_01` | none | 2400, 2401, 2402, 2403 | 3.6 | 1 of 10 loop | 1.1 | 4.9 x 2.9 x 5.0 | none | cannon_ball_small_01, vl_pucklegun_new |
|  |  | 2410 | 3.6 | 1 of 9 loop | 1.1 | 4.9 x 2.9 x 5.0 |  |  |
|  |  | 2411 | 3.6 | 1 of 11 loop | 1.1 | 4.9 x 2.9 x 5.0 |  |  |
| `puckle_gun_01_debug` | none | 0 | 2.2 | loops | 0.1 | 0.9 x 0.4 x 0.4 | none | cannon_ball_small_01 |
|  |  | 2400 | 3.0 | 5 of 10 loop | 1.0 | 3.4 x 2.7 x 3.1 |  |  |
|  |  | 2401 | 2.9 | 5 of 10 loop | 0.9 | 3.0 x 1.6 x 2.6 |  |  |
|  |  | 2402 | 2.9 | 1 of 6 loop | 0.6 | 1.5 x 1.4 x 1.6 |  |  |
|  |  | 2403 | 3.6 | 5 of 10 loop | 1.0 | 4.9 x 2.3 x 5.0 |  |  |
|  |  | 2410 | 2.9 | 1 of 5 loop | 0.9 | 1.5 x 1.5 x 1.6 |  |  |
|  |  | 2411 | 2.9 | 5 of 10 loop | 1.0 | 2.9 x 3.5 x 2.9 |  |  |
| `puckle_gun_02` | 102217 | 0 | 3.3 | loops | 0.1 | 0.7 x 0.4 x 0.4 | com_small_single_impact_os | cannon_ball_small_01 |
|  |  | 2400 | 3.3 | 2 of 7 loop | 1.0 | 3.4 x 2.7 x 3.1 |  |  |
|  |  | 2401 | 3.3 | 2 of 7 loop | 0.9 | 3.0 x 1.6 x 2.6 |  |  |
|  |  | 2402 | 3.3 | 2 of 7 loop | 0.6 | 1.5 x 1.4 x 1.6 |  |  |
|  |  | 2403 | 3.6 | 2 of 7 loop | 1.0 | 4.9 x 2.3 x 5.0 |  |  |
|  |  | 2410 | 3.3 | 2 of 6 loop | 1.0 | 1.6 x 1.7 x 1.7 |  |  |
|  |  | 2411 | 3.3 | 2 of 7 loop | 1.0 | 2.9 x 3.5 x 2.9 |  |  |
| `firework_shoot_resident_mode` | 142796 | own | 5.4 | ends | 2.1 | 9.7 x 6.3 x 6.9 | none |  |
| `guild_house_02` | 191970 | own | 8.2 | loops | 3.9 | 9.0 x 12 x 6.9 | none |  |
| `guild_house_03` | 191971 | own | 8.2 | 9 of 11 loop | 4.0 | 13 x 15 x 12 | none |  |
| `rocket_jump_resident_mode` | 2001270 | own | 8.2 | loops | 4.9 | 9.3 x 12 x 7.2 | none |  |
| `chair_out_the_window_01` | none | own | 10.0 | loops | 1.2 | 1.0 x 0.4 x 2.5 | none |  |
| `chair_out_the_window_01_var01` | none | own | 10.9 | loops | 4.3 | 1.2 x 0.5 x 2.7 | none |  |
| `chair_out_the_window_01_var02` | none | own | 10.9 | loops | 6.7 | 1.2 x 0.5 x 2.7 | none |  |
| `chair_out_the_window_02` | none | own | 13.2 | loops | 4.2 | 1.2 x 0.5 x 1.3 | none |  |
| `chair_out_the_window_02_var01` | none | own | 30.7 | loops | 8.3 | 1.2 x 0.5 x 1.3 | none |  |
| `chair_out_the_window_02_var02` | none | own | 46.9 | loops | 9.6 | 1.0 x 0.5 x 1.2 | none |  |
| `chair_out_the_window_03` | none | own | 11.3 | loops | 1.6 | 1.2 x 0.5 x 2.6 | none |  |
| `chair_out_the_window_03_var01` | none | own | 9.3 | loops | 2.8 | 1.2 x 0.5 x 2.8 | none |  |
| `chair_out_the_window_03_var02` | none | own | 11.8 | loops | 1.8 | 1.2 x 0.5 x 2.8 | none |  |
| `splash_fish_vs_fish` | none | own | 1.9 | ends | 1.4 | 2.6 x 2.6 x 2.6 | none |  |
| `dynamite_fishing_explosion` | 101063 | own | 5.7 | ends | 1.2 | 5.3 x 1.8 x 7.0 | none |  |
| `explosions` | 102668 | own | 3.6 | ends | 1.8 | 20 x 23 x 24 | none |  |
| `firework_platform_01`, `firework_platform_01_green` | 10293, 10293 | 0, 1000, 2000, 3000 | 24.1 | loops | 11.8 | 11 x 19 x 9.2 | none |  |
| `firework_platform_01_red` | 10293 | 0, 1000, 2000, 3000 | 26.9 | loops | 11.8 | 11 x 19 x 9.2 | none |  |
| `firework_platform_02` | 10306 | 0, 1000, 2000, 3000 | 29.0 | loops | 5.2 | 12 x 20 x 10 | none |  |
| `firework_platform_02_green` | 10306 | 0, 1000, 2000, 3000 | 28.6 | loops | 21.4 | 12 x 20 x 10 | none |  |
| `firework_platform_02_red` | 10306 | 0, 1000, 2000, 3000 | 28.4 | loops | 21.4 | 12 x 20 x 10 | none |  |
| `firework_platform_03`, `firework_platform_03_green`, `firework_platform_03_red` | 10310, 10310, 10310 | 0, 1000, 2000, 3000 | 27.3 | 15 of 18 loop | 1.2 | 18 x 20 x 12 | none |  |
| `firework_platform_04`, `firework_platform_04_green` | 10336, 10336 | 0, 1000, 2000, 3000 | 23.5 | loops | 18.9 | 15 x 21 x 13 | none |  |
| `firework_platform_04_red` | 10336 | 0, 1000, 2000, 3000 | 21.8 | loops | 18.8 | 15 x 21 x 13 | none |  |
| `25_fireworks` | none | own | 29.0 | loops | 5.2 | 12 x 20 x 10 | jp_firework_big, jp_firework_launch, jp_firework_small |  |
| `25_fireworks_green` | none | own | 28.6 | loops | 21.4 | 12 x 20 x 10 | jp_firework_big, jp_firework_launch, jp_firework_small |  |
| `25_fireworks_red` | none | own | 28.4 | loops | 21.4 | 12 x 20 x 10 | jp_firework_big, jp_firework_launch, jp_firework_small |  |
| `9_fireworks`, `9_fireworks_green`, `9_fireworks_red` | none | own | 27.3 | 15 of 18 loop | 1.2 | 18 x 20 x 12 | jp_firework_big, jp_firework_launch, jp_firework_small |  |
| `anno_fireworks`, `anno_fireworks_green` | none | own | 24.1 | loops | 11.8 | 11 x 19 x 9.2 | jp_firework_big, jp_firework_crazy, jp_firework_launch |  |
| `anno_fireworks_red` | none | own | 26.9 | loops | 11.8 | 11 x 19 x 9.2 | jp_firework_big, jp_firework_crazy, jp_firework_launch |  |
| `ship_fireworks`, `ship_fireworks_green` | none | own | 23.5 | loops | 18.9 | 15 x 21 x 13 | jp_firework_big, jp_firework_launch |  |
| `ship_fireworks_red` | none | own | 21.8 | loops | 18.8 | 15 x 21 x 13 | jp_firework_big, jp_firework_launch |  |

#### Anno 117

| Effect | Asset | Sequence | Seconds | Then | Brightest at | Size in m | Sound of the game | Never seen |
|---|---|---|---|---|---|---|---|---|
| `firework_shoot_resident_mode` | none | own | 5.4 | ends | 2.1 | 9.7 x 6.3 x 6.9 | none |  |
| `guild_house_01` | none | own | 8.2 | loops | 1.8 | 6.3 x 9.4 x 6.1 | none |  |
| `guild_house_02` | none | own | 8.2 | loops | 3.9 | 9.0 x 12 x 6.9 | none |  |
| `guild_house_03` | none | own | 8.2 | 9 of 11 loop | 4.0 | 13 x 15 x 12 | none |  |
| `rocket_jump_resident_mode` | none | own | 8.2 | loops | 4.9 | 9.3 x 12 x 7.2 | none |  |
| `dust_soldier_impact_01` | none | own | 2.5 | ends | 1.1 | 0.9 x 0.4 x 0.4 | none |  |
| `dust_soldier_impact_02` | none | own | 1.5 | ends | 0.2 | 1.3 x 0.6 x 1.5 | none |  |
| `impact_earth_mid_01`, `impact_sand_mid_01` | 26295, 26295 | 100690433 | 6.0 | ends | 0.4 | 3.0 x 5.4 x 3.2 | uni_grn_com_onager_imp |  |
| `impact_earth_small_01`, `impact_sand_small_01` | 26518, 26518 | 100690433 | 2.0 | ends | 0.2 | 0.4 x 0.8 x 0.4 | uni_grn_com_arrow_imp, uni_grn_com_javelin_imp, uni_grn_com_scorpion_imp, uni_grn_com_sling_imp |  |
| `impact_explosive_small_01` | 31820 | 100690433 | 2.4 | ends | 0.2 | 1.7 x 1.4 x 1.8 | uni_grn_com_torch_imp |  |
| `impact_stone_mid_01` | 26295 | 100690433 | 4.8 | ends | 0.4 | 2.6 x 2.1 x 2.7 | uni_grn_com_onager_imp, uni_grn_com_scorpion_imp |  |
| `impact_stone_mid_02` | 49808 | 100690433 | 4.0 | ends | 0.3 | 2.6 x 2.1 x 2.7 | none |  |
| `impact_wood_mid_01` | 26295 | 100690433 | 5.2 | ends | 0.5 | 2.7 x 2.1 x 2.6 | uni_grn_com_onager_imp, uni_grn_com_scorpion_imp |  |
| `impact_wood_mid_02` | 49808 | 100690433 | 4.0 | ends | 0.3 | 2.6 x 2.2 x 2.7 | none |  |
| `impact_splash_directional_01` | 26518 | own | 1.1 | ends | 0.3 | 3.9 x 1.8 x 1.9 | uni_grn_com_scorpion_imp |  |
| `impact_splash_radial_01` | 26295 | 100690433 | 5.8 | ends | 1.4 | 4.4 x 4.5 x 4.9 | uni_grn_com_onager_imp |  |
| `splash_fish_vs_fish` | 185932 | own | 1.9 | ends | 1.4 | 2.6 x 2.6 x 2.6 | none |  |
| `impact_ground_big_01` | 149382 | 100690433 | 13.3 | ends | 1.7 | 14 x 17 x 14 | env_spot_rockfall_impact |  |
| `impact_sand_big_01` | 149382 | 100690433 | 13.3 | ends | 0.9 | 14 x 17 x 14 | env_spot_rockfall_impact |  |
| `lava_explosion_huge_01`, `lava_explosion_huge_02` | none | own | 2.1 | loops | 0.0 | 24 x 24 x 24 | none |  |
| `lava_explosion_huge_03` | none | own | 3.2 | loops | 0.0 | 24 x 24 x 24 | none |  |
| `lava_explosion_huge_colliding_01` | 149397 | own | 8.3 | ends | 3.3 | 36 x 44 x 39 | none |  |
| `lava_explosion_huge_colliding_02` | 149397 | own | 8.3 | ends | 3.2 | 24 x 37 x 28 | none |  |
| `lava_explosion_huge_colliding_03` | 149397 | own | 8.3 | ends | 2.3 | 25 x 24 x 25 | none |  |
| `impact_water_big_radial_01` | 149382 | 100690433 | 15.1 | 2 of 5 loop | 0.7 | 9.6 x 10 x 13 | env_spot_rockfall_impact |  |

## Destruction explosions, both games (2026-12-26)

Answer to plan job 24, each game decoded from its own exe. In both games the destruction effect is not a
`DestructionEffect`, `ImpactEffects` or `BombImpactEffectList` entry: it is the Health/Attackable ruin transition
spawning the `.cfg` paths of `ExplosionEffects` at points of the object (`"expl"` dummies if present, otherwise its
box).

### Anno 1800

- **Trigger:** `CPropertyAttackable::DeactivateToRuinState` (`0x140cf0090`) calls `0x140cf4440(property, 1)` at **[Job 239 confirmed 2026-12-30: smoke/explosion/sequence fields + 25-try terrain rule, sequence seqId `i[settings+0xea0]`, same formulas; see Job 239]**
  `0x140cf07e7` (`B2 01` `mov dl,1`; call `0x140cf07ec`). This is reached when hitpoints reach the ruin/death branch
  from `SetHitpoints` (`0x140cf2d00` -> `0x140cf0090` at `0x140cf302d`) and from `CIncidentManager::ExecuteIncidentExplosion`
  (`0x14089d980` -> `0x140cf0090` at `0x14089e0c8`). The other two callers of `0x140cf4440` (`0x140ce8fc0` at
  `0x140ce915d` and `0x140cea2c0` at `0x140cea32c`) pass `dl=0` (`xor edx,edx`): ruin smoke and the sequence only, no
  explosions. `0x140cf4440` keeps this flag at `[rbp+5B8h]` (entry `0x140cf4443` saves `dl` to `[rax+10h]`).
- **Config object and fields:** `0x140cf4440` gets the Attackable config through
  `0x14200dd90([property+8]+0x18)` at `0x140cf44cb`. The XML reader is `0x142069260` (table slot `0x1452a9d40`):
  - `+0x80` begin / `+0x88` end / `+0x90` capacity: `ExplosionEffects` vector of UTF-16 paths; each `Item` is read by
    `0x142068820` (`ExplosionEffectFilePath`, `0x14008cbc0` presence test, `0x1420a1800` string read) and pushed at
    `+0x80..+0x88`. A missing path inside an `Item` calls `0x142068880`, which returns the shared empty string at
    `0x1464225A0` (not a path); the shipper default is supplied by the property system (below).
  - `+0x98` dword `ExplosionEffectsMin` (`0x142069f8b..9C`), `+0x9C` dword `ExplosionEffectsMax`
    (`0x142069fa1..B2`).
  - Same record's ruin-smoke fields: `+0x58..+0x60` vector `RuinSmokeParticles` (`SmokeParticleFilePath`),
    `+0x70` `RuinSmokeParticlesMin`, `+0x74` `RuinSmokeParticlesMax`, `+0x78` float
    `RuinSmokeParticleRectBorderPercent`.
- **Count:** `0x140cf4be2..4bf2` loads `Min`/`Max` and calls `0x141fa95d0(rng, min, max)`. `0x141fa95d0` is an
  inclusive integer draw: equal limits return that value (`0x141fa95e8..5fd`), otherwise it draws with `0x141fa9710`
  and maps it with high multiplication over `max-min+1` (`0x141fa9603..620`). `Min > Max` skips the whole block
  (`0x140cf4b66..72`).
- **Positions:** first `0x140cf4b78..4bb2` calls `0x140c1c9f0(gameObject, out, "expl", 1)` (`"expl"` at `0x14511b674`);
  `0x140cac9e0` looks up model parts named `expl` and returns 44-byte entries (inline storage for up to 25, heap
  above; `0x44C` dword count at `out+0x44C`, i.e. `rbp+4BC`). If entries exist: one random start index `0x141fa95d0(rng, 0, count-1)` at
  `0x140cf4bd2`, then explosion `i` uses dummy `(i + start) % count` (`0x140cf4c40..4c64`). At least one dummy is
  used without a box point. If none: each explosion is a random point in the object's box; `0x140cf4c81..4ca4` draws
  X and Z with `0x141fa9690(rng, min, max)` (inclusive float draw) around the object position obtained from component
  `0x152` via `0x14106c3d0`; the box extents are `[comp+0x3A8]` (X half = `0.5 * size * (1-border)`) and
  `[comp+0x3B0]` (Z half = `size * (1-border)`), where border is `[config+0x78]`; Y is the object's Y.
  Terrain/water rejection when the object needs it (`0x140cf4778`, flag `[rbp+5B0h]`): the box point is redrawn up
  to 25 times (`comiss` with `0x14550dcfc` = 25 at `0x140cf4d38`, `0x140cf47f6`) until the height-map cell does not
  have bit 8 set (`test byte ptr [rcx+rax+34h],8` at `0x140cf4d2a` / `0x140cf47e7`); if all 25 fail, that explosion
  is dropped (`0x140cf4fc5`). (The same 25-try rule is used by the ruin-smoke loop.)
- **Path, rotation, size, time:** per explosion `0x140cf4e12..4e58` picks one path uniformly from the
  `ExplosionEffects` vector: if more than one entry, `0x141fa9710` draw + high-multiply index (`0x140cf4e30..4f`);
  otherwise index 0. Rotation is a random yaw in `[0, 2π]` (`0x141fa9690` with `6.28318548` at `0x140cf4d8c..4d97`)
  built as a quaternion (`+0x44..+0x53` of the spawn record); scale is `1.0` (`0x140cf4ef4`). All explosions are
  spawned in one synchronous loop (no timer/delay; the loop increments at `0x140cf4fc5` and calls the spawn again).
  Spawn call is `0x141c58910` at `0x140cf4f60` (message command `0x47` in the per-player stream, or direct
  `0x141c5f870` -> `0x141e659b0` if no local stream); it passes the region GUID, path string, transform/quaternion
  struct, `10000` (`0x2710`) and `[0x1462DA328]+0xEA0` (the same value used as the sequence ID below). Size is
  therefore the effect file's own size at scale 1, not a per-explosion scale from the config.
- **Ruin smoke and sequence:** before the explosion block the same function runs the `RuinSmokeParticles` loop
  (`0x140cf46f3..4b59`): count `0x141fa95d0(rng, +0x70, +0x74)`, path from `+0x58..+0x60`, spawn through
  `0x141c587d0` at `0x140cf4a30` (message command `0x45`, direct `0x141c5f6a0`). Per smoke particle it calls
  `0x141c59440` at `0x140cf4a92`; this is **object start sequence** (`0x141c555f0`, message command `0x59`, see
  `ANNO1800-ANIMATION-MAP.md`), not a sound call: sequence ID is `[0x1462DA328]+0xEA0`, start time `rbx` (from
  `[owner+0x78]+0x64`), `1.0`, `-1`, `0xA6`. So the building's ruin animation starts with the ruin smoke.
- **Sound:** no sound engine call and no sound ID exists in `0x140cf4440` or its spawn wrappers. The only call that
  could carry a sound is the started sequence `[0x1462DA328]+0xEA0` (its `.cfg` may contain sound events; not
  decoded here) or the object's own SoundEmitter. The shipped SoundEmitter data holds `BuildingRuined` (Sound 203848
  for 68 assets, 203849 for 5; 73 assets.xml entries), `DestroySounds` (928 assets, mostly Sound 9818756, 42× 238319,
  38× 200777, 29× 278974; reader `0x1420db3d0`/`0x1420dc520`, field names 0x1452b7cd8 / 0x1452b7b78) and
  `IncidentSounds.ExplosionOneShots` (Sound 203849 on residences; `0x1420d7dc0`/`0x1420d8fa0`), but the function
  that plays them on destruction was not traced; PROVEN absence in the explosion path, actual sound UNKNOWN.
- **Defaults / object naming none:** `properties.xml`/`propertiespc.xml` line 2040 (`DefaultContainerValues >
  Attackable`) set `ExplosionEffects > ExplosionEffectFilePath data/graphics/effects/military/explosions/
  harbor_generic_xpl_01.cfg`; assets set `harbor_generic_xpl_02.cfg` (28 in assets.xml, 18 assetspc) or `_03.cfg`
  (14 / 10) and templates inherit the default. `ExplosionEffectsMin`/`Max` occur in no `properties.xml` or
  `templates.xml` element (only the toolone ValueDefinition); shipped assets set `Min` 1 (68), 2 (18), 3 (10) and
  `Max` 1 (53), 2 (24), 3 (14), 4 (1), 5 (4) in assets.xml (assetpc 48/16/10 and 33/24/12/1/4). Thus an object that
  names none inherits `harbor_generic_xpl_01.cfg`; if neither it nor a template sets `ExplosionEffectsMin`/`Max`,
  both are 0 and the draw gives 0 explosions. Data counts: `ExplosionEffects` 74× assets.xml / 53× assetspc,
  `ExplosionEffectsMin`/`Max` 96× each in assets.xml (kinds HarborWarehouse7, HarborBuildingAttacker,
  FactoryBuilding7, HarborWarehouseStrategic, HarborDepot, HarborLandingStage7_BuildPermit, AirshipPlatform,
  DocklandModule, etc.).
- **Other names on the job list:** `TurretExplosionEffectAsset` is an `Attacker` property (`0x14206b710` reads it to
  config `+0x4C` with `0x140090840`; asset 3700 harbor_18 = 102183; assets.xml 22×: 101994/2296/101975/102183,
  assetspc 6×: 101994; properties.xml default 0). Its consumer is `0x140cf1bb0`: it checks `[attackerConfig+0x4C]` [WRONG, 2026-12-27 (job 81, raw code): `0x140cf1bb0` consumes the Attackable config `+0x4C` = `IslandWarFlag`, not an Attacker property: r14 comes from `0x14200dd90(q[owner+0x18])`, which calls `0x14209ef50(entity+8, ..., &315)` (315 = 0x13B = Attackable); reader `0x142069260`: `0x1420694bc 4C 8D 43 4C lea r8,[rbx+4Ch]`, `0x1420694c0 lea rdx,[0x1452b1a80] "IslandWarFlag"`, `0x1420694ca call 0x140090840`. See assets-and-packages.md "Anno 1800: the flag of war on a building (job 81)".]
  nonzero (`0x140cf1cad`, dword at `0x140cf1eb3`), looks up the object's `"warflag"` dummy (`0x14511bfb0` at
  `0x140cf1cb8`, lookup `0x140c1c8c0`), takes the dummy position and spawns the VisualObject asset id through
  `0x14088ae60` at `0x140cf1eba` (`edx = [config+0x4C]`, `r8d = 0`); entries are VisualObjects (101994
  "TurretExplosion01", 102183 "ShotCannon01_var1", etc.). It is separate from the `0x140cf4440` building path and is
  called from `0x140cea2c0`, `0x140cf0ed0` and `0x140cf2150`. `BombImpactEffectList` exists only in the UI pybind11
  binding (`0x143c3fdc0` = `ObservableArray<CBombBarrageContainerObject>`, `0x143c79e60`, and `.BombImpactEffectList`
  string `0x14540d700`); it is in no shipped settings/data file (NOT PRESENT as a game data tag).

### Anno 117

- **Trigger:** `RuinStateHelper::EnterRuinState` (`0x1437b09a0`) calls `0x1437b1d00` at `0x1437b0f60`; its bool
  argument is tested at `0x1437b1ddb` (`test bl,bl`) and, when true, calls `0x1437b2350` at `0x1437b1de2`
  (explosion effects). `EnterRuinState` is reached from `0x14372ee10` (call at `0x14372eeff`; the Health ruin/death
  branch) and from two obfuscated callers. `0x1437b1d00` also does the ruin smoke loop and the ruin sequence.
- **Config object and fields:** `0x1437b2350` gets the Health config through `0x1429f8cd0([property+0x20])` at
  `0x1437b23b4..23c9` (`r14`). Reader `0x14295f310` (and `0x14295e2e0` for the other Health container) fills:
  - `+0x98` begin / `+0xA0` end / `+0xA8` capacity: `ExplosionEffects` vector; `ExplosionEffectFilePath` read by
    `0x14295e0f0` / `0x14295e2e0` (`0x14042c1b0`), converted to UTF-16/string objects; `Item`, `Item ` (with space),
    `VectorElement`, `InheritedIndex` handled in `0x14295f310`/`0x14295e2e0`.
  - `+0xB0` dword `ExplosionEffectsMin` (`0x14295ff84..97`), `+0xB4` dword `ExplosionEffectsMax`
    (`0x14295ffb1..`), both through `0x140402180`.
  - `ExplosionEffects` exists only once in `properties.xml`/`properties-meta.xml` (line 2858/2859, `Health >
    DefaultContainerValues > ExplosionEffects > ExplosionEffectFilePath data/base/graphics/library/effects/military/
    explosions/harbor_generic_xpl_01.cfg`); that default `.cfg` is NOT PRESENT in Anno 117's shipped files (already
    noted above under "which hit is shown"). `ExplosionEffectsMin`/`Max` occur only as ValueDefinition names in
    properties-meta.xml (line 12558/12562), in no shipped asset/template element in this data set; the reader writes
    them only when present (`0x14295ff84..` / `0x14295ffb1..`). **The default is 0 and 0 (PROVEN, 2026-12-26):** the constructor
    `0x14295e6c0` leaves both fields alone, but slot 3 of the class (table `0x145676330`, `0x14295e7a0`) sets the
    record back: with a parent (`0x1429602f0`) it copies the parent's two numbers (`0x14295e882..894`), without one it
    writes 0 into both (`33 FF` `xor edi,edi` at `0x14295e94e`, `48 89 BB B0 00 00 00` at `0x14295e98f`). It runs when
    the record is made (`0x1429d0ff7`) and at the start of the reader (`FF 50 18` at `0x14295f345`); a missing tag
    leaves the field as it is (`0x140402180`). So `Min` and `Max` are 0 for every object of the shipped files, the
    draw between 0 and 0 gives 0, and `0x1437b2350` places no explosion: Anno 117 as shipped shows none of
    `ExplosionEffects` when a building falls, which fits its missing default file. The viewer uses none for 117.
  - Ruin-smoke fields of the same Health config: `+0x70/+0x78/+0x80` vector `RuinSmokeParticles` (paths via
    `SmokeParticleFilePath`), `+0x88` `RuinSmokeParticlesMin`, `+0x8C` `RuinSmokeParticlesMax`, `+0x90` float
    `RuinSmokeParticleRectBorderPercent` (reader `0x14295f310`, `0x14295fa5d..fadc`).
- **Count:** `0x1437b244d..245b` checks `Min > Max` and leaves (`jle` continues; `0x1437b244d` loads `+0xB4`,
  `0x1437b2454` compares `+0xB0`). `0x1437b24f2..2503` calls `0x1404589b0(rng, +0xB0, +0xB4)` -> count at
  `[rbp+5C8h]`; if 0 skip. `0x1404589b0` is the game's inclusive integer range draw (same role as 1800's
  `0x141fa95d0`); `0x140458ad0` is the inclusive float range draw (same role as `0x141fa9690`).
- **Positions:** `0x1437b2490..24c5` calls `0x143387960(obj, out, "expl", 1)` (`"expl"` at `0x145758508`) to find
  model parts named `expl`; `0x143387960` jumps to copy-protected `0x14f1dc1e0` (not read), result count at
  `[rbp+4C4h]`, list at `rbp+20`. If count > 0: random start via `0x1404589b0(rng, 0, count-1)` at
  `0x1437b24e7`, then dummy
  `(i + start) % count` (`0x1437b2610..2644`, entry stride `0x2C`). If none: random box point; `0x1437b2544..25c4`
  computes `(1 - border)` with `[+0x90]` and reads the object box via `0x14337e1b0` on the mesh/transform component
  `rsi = [owner+0x88]`, using `[rsi+0xC08]` and `[rsi+0xC10]` (X half = `0.5 * size * (1-border)`, Z half =
  `size * (1-border)`); Y is the object's Y; `0x140458ad0` draws X and Z per explosion (`0x1437b2652..2667`).
  There is no terrain-cell retry loop in the 117 explosion function.
- **Path, rotation, size, time:** per explosion `0x1437b26dd..270f` picks a path uniformly from the
  `ExplosionEffects` vector (`0x1404589b0(rng, 0, count-1)`; one entry -> 0), copies it via `0x140b5e440`, then
  calls `0x1422d1c80` at `0x1437b27f0` with the region/player index, path, `10000` (`0x2710`), object/effect index
  and `0`; `0x1422d1c80` jumps to copy-protected `0x14a259670` (stopped there, spawn internals not used). Yaw is
  random `[0, 2π]` via `0x140458ad0` +
  `0x14076e070`/`0x14076e2d0` (`0x1437b2675..26a6`), scale `1.0`. `0x1437b2715..2760` fills the spawn record:
  position, quaternion (`+0x44..+0x53`), scale/identity tail. All spawns are synchronous in one loop (`0x1437b2800`
  increments and branches back to `0x1437b2610`); no time gap is in the data or code.
- **Ruin smoke and sequence:** `0x1437b1d00` after the `0x1437b2350` call runs the `RuinSmokeParticles` loop:
  count `0x1404589b0(rng, +0x88, +0x8C)` at `0x1437b1f09` (Min > Max skip at `0x1437b1ecc`), path from
  `+0x70..+0x78`, spawn via `0x1422d1a50` at `0x1437b21fa` (writes message command `0x53` into the per-player
  stream with the effect path and 64-byte transform record; direct fallback `0x1422e0bc0`), then starts the sequence
  with `0x1422d3500` at `0x1437b222a` (writes message command `0x8F`: object index, sequence ID, 8-byte start time,
  `1.0`, `-1`, `0xA6`; same shape as 1800's object-start-sequence command `0x59`; direct fallback `0x1422e4080`).
  The sequence ID is `0x144979840(0x146c657b4)` (`lea rcx,[0x146c657b4]` at `0x1437b1f26..2d`, stored `[rbp-7C]`,
  passed as `r9d`; `0x144979840` jumps to copy-protected `0x1547fdb80`, not read, so its semantic name is not
  known). Then `0x1422d43a0` at `0x1437b228c` jumps to copy-protected `0x14a27b610`; stopped there (not read, no
  command id or handler claimed).
- **Explosion spawn wrapper:** `0x1422d1c80` jumps to copy-protected `0x14a259670`; stopped there, so the command
  id and payload encoding are not claimed. The caller's arguments are the region/player index, path, `10000`
  (`0x2710`), object/effect index and `0`.
- **Sound:** no Wwise/sound engine call exists in `0x1437b2350` or `0x1437b1d00`; the two wrappers that jump to
  copy-protected code are noted above and were not read further. The shipped data has a SoundEmitter field
  `BLD_ExplosionOneShot` (properties-meta line 45395; reader `0x14283e9b0`/`0x14283ff50`); its link to
  `EnterRuinState` was not followed: sound trigger UNKNOWN.
- **Other names on the job list (not the Health destruction explosion):**
  - `DestructionEffect`: under `ColorConfig > MeshGraphColors`; reader `0x142aa2080`/`0x142aa2910`, record at
    `ColorConfig+0x410` (`r13+0x410`, copied at `0x142aa249a..24a4`), nested reader `0x142aa1c50` (`ParticleEffectCfg`
    path at record `+0`, `Sparseness` at `+8` via `0x140402180`), plus `FlashDuration`/`FlashColor`. Defaults:
    `properties.xml` line 3261 `construct_dust_rect.cfg` + `Sparseness 2`; only asset 140577 `ColorConfig`
    (`collapse_smoke.cfg`, line 185575). It is the MeshGraphColors dust effect of a colour config; its runtime
    consumer was not traced (UNKNOWN) and it is not called by `0x1437b1d00`/`0x1437b2350`.
  - `ImpactEffects`: under Projectile values; 20 assets.xml entries (Projectile, e.g. asset 149382 "Projectile
    Volcano Main"), reader `0x142784120` sets `UseRandomRotation` (`+0`), then reads the nested `ImpactEffects`
    dictionary (6 list slots, stride `0x18`: Ground/Water/Sand/Wood etc), `Variations` -> `ImpactConfigFile`
    path items (`0x142784250` -> `0x142783b80`; paths like `impact_ground_big_01.cfg`). Other readers
    `0x1427844a0`/`0x142785090`/`0x1427857c0`. This is projectile impact, not building destruction; consumer not
    traced (UNKNOWN).
  - `ImpactEffectCfg`: ResidentCamFeature field, reader `0x1427ddae0` stores the path at `+0x70` (`r15+0x70`,
    `0x1427ddd6e..8b`); only asset 142796 `ResidentCamFeature` sets `miasma_burst_01.cfg` (line 232582). Not
    destruction; consumer UNKNOWN.
  - `RuinSmokeParticlesMin/Max` defaults exist in `properties.xml` DefaultValues Health: Min 2 (line 2911), Max 4
    (line 2912); `RuinSmokeParticleRectBorderPercent` 0.2 (line 2913); assets set Min 0/1 and Max 0/1/3 on 9 assets
    (PirateBuildingAttackable, MeshGraphHealthDummyBuffable, PirateBuildingKontorUnit). Default ExplosionEffects path
    is `harbor_generic_xpl_01.cfg` as above.

## Particle entry settings per instance in Anno 117 (job 97, 2026-12-27, installed exe + shipped CFGs)

### 97.1 The `PARTICLE` config and its reader (`0x1424c7070`)

**PROVEN** the 117 `PARTICLE` node reader is `0x1424c7070` (table slot, 1482 B, installed exe; the
container table is in `ANNO117-01-CONTAINER.md`). It gates on `0x14a4b6580` and reads every tag through
the generic helpers (`0x140402050` wide string/handle, `0x1404004d0` wide string, `0x14042e8e0` float,
`0x140400350` bool byte, `0x1404fbe60` float3/colour):

| tag | offset in PARTICLE config | notes (PROVEN reader sites) |
|---|---|---|
| `Name` | `+0x40` | `0x1424c70a8..0x1424c70bf` |
| `FileName` | `+0x60` | `0x1424c70cb..0x1424c70e2` |
| `TextureAtlas` | `+0x80` | `0x1424c7346..0x1424c7360` |
| `GpuParticleParams` | `+0xb0` (vector) | `0x1424c75ff..0x1424c7619` (`0x142636090`) |
| `Color` | `+0xd0..+0xd8` (float3) | `0x1424c72d4..0x1424c72ee` |
| `SubImageSize` | `+0xdc` (float3) | `0x1424c736c..0x1424c7453`; normal path is a child node lookup when `arg2+0x91 != 0` |
| `Alpha` | `+0xe8` (float) | `0x1424c72fa..0x1424c7314` |
| `EmissiveIntensity` | `+0xec` (float) | `0x1424c7320..0x1424c733a` |
| `TimeScale` | `+0xf0` (float) | `0x1424c70ee..0x1424c7108`; all 12,723 shipped `PARTICLE` entries carry it (10,751 are `1`, up to `10`) |
| `WindImpact` | `+0xf4` (float) | `0x1424c7114..0x1424c712e` |
| `ReceiveShadows` | `+0xf8` (bool) | `0x1424c713a..0x1424c7157` |
| `SoftParticlesEnabled` | `+0xf9` (bool) | `0x1424c7163..0x1424c7180` |
| `EarlyPass` | `+0xfa` (bool) | `0x1424c718c..0x1424c71a9` |
| `VolumeBlended` | `+0xfb` (bool) | `0x1424c71b5..0x1424c71d2` |
| `VolumeBlendOpaquePass` | `+0xfc` (bool) | `0x1424c71de..0x1424c71fb` |
| `IsEmitterBound` | `+0xfd` (bool) | `0x1424c7207..0x1424c7224` |
| `UseDepthBias` | `+0xfe` (bool) | `0x1424c7230..0x1424c724d` |
| **`DelayFadeOut`** | **`+0xff` (bool)** | `0x1424c7259..0x1424c7276` (`48 c7 45 b8 0c 00 00 00` length 12, `0x140400350`); **12,723 occurrences in 1,545 CFGs: 11,145 are `0`, 1,578 are `1`** |
| `AlwaysVisible` | `+0x100` (bool) | `0x1424c7282..0x1424c729f` |
| `BypassExposure` | `+0x101` (bool) | `0x1424c72ab..0x1424c72c8` |
| `DistanceScaleStartDistance;` | `+0x104` | `0x1424c745a..0x1424c7474` |
| `DistanceScaleStartScale;` | `+0x108` | `0x1424c7480..0x1424c749a` |
| `DistanceScaleEndDistance;` | `+0x10c` | `0x1424c74a6..0x1424c74c0` |
| `DistanceScaleEndScale;` | `+0x110` | `0x1424c74cc..0x1424c74e6` |
| `WorstLoDDistance;` | `+0x114` | `0x1424c74f2..0x1424c750c` |
| `WorstLoDDensity;` | `+0x118` | `0x1424c7518..0x1424c7532` |

The six semicolon tags and their defaults (reset `0x14ab83860`: 10/1/100/1/40/0.3) are already in
`ANNO117-OPTIMIZATION-MAP.md` §7.5 (`0x1424c7070`). The runtime effect handle is `config+0xa0` (loaded
from `FileName`; `+0xa0` not set by this reader), the GPU particle parameter vector is `+0xb0..+0xb8`, and
`config+0xa8` is a second runtime pointer tested by the part node. **Protected** code is not read: the
gate `0x14a4b6580` and the reset `0x14ab83860` lie at/above `0x1478ed000` and stay UNKNOWN.

### 97.2 The per-instance PARTICLE part node and when it starts

**PROVEN** each PARTICLE appears as a scene part node of size **`0xd0`**, vtable **`0x1455907f8`**, made in
`0x1424c3fc0`, released in `0x1424c40a0` (`ANNO117-OPTIMIZATION-MAP.md` §7.5):

- `+0x8` parent scene node; `+0x10` pointer to the PARTICLE config above; `+0x18` slot/flags;
  `+0x20/+0x28` conditions list; `+0x38` state word (low 20 bits = GPU slot index, `0xfffff` = none;
  bit `0x100000` = active transition; bit `0x200000` = drawn/active); `+0x3c` reset timer/state;
  `+0x44..+0x8b` copied 72-byte draw record (ancestor flags at `+0x44`, including `RenderPropertyFlags`
  bit `0x2000000`); `+0x90` trace buffer (16 bytes per effect frame, allocated on activation when
  `IsEmitterBound == 0` and `+0x90 == 0`); `+0xa0..+0xb8` GPU parameter copy; `+0xb8` last sampled clock;
  `+0xc0` event list; `+0xc8` timing mode byte (`0xff` = unset after ctor/reset, `0` disables the clock path).
- **`+0x30` = start clock (ms), `+0x34` = speed multiplier (ctor sets `1.0f` at `0x1424c4063`; reset
  `0x1424c4126`), `+0x40` = normalized effect phase.**
- **Activation `0x1424c4230` (table slot)**: reads the two game clocks and stores the selected one into
  `part+0x30` at `0x1424c426b` (`89 4b 30`): if the parent node's `+0x44` bit `0x1000` is set, clock =
  `[0x14746f0c8]+0x320`; otherwise clock = `[[0x14746f610]+0x3dc8]+0x2c` (the same two-clock rule as
  lights, `ANNO117-OPTIMIZATION-MAP.md` / `ANNO117-ENGINE-SETTINGS.md`). It then sets `+0xb8` to
  `((IsEmitterBound | effect+0xe) != 0) - 2` (so `-2` or `-1`), registers the GPU slot when
  `config+0xa8 != 0` and the low slot is not `0xfffff`, and allocates `16 * frameCount` bytes at `+0x90`
  when `IsEmitterBound == 0` (`0x1424c4375..0x1424c4392`).
- **Clock rebase `0x1424c6470`** (called on clip start `0x142478a80` at `0x142478ab9`, on release, and
  protected callers): returns immediately if `part+0xc8 == 0`; if `+0xc8 == 0xff` sets `part+0x34 = 1.0`;
  if the effect exists and is **not looped** (`effect+0xc == 0`), it re-anchors `part+0x30` to the new
  clock keeping the elapsed time (`0x1424c6508` for `ctx+0x320`, `0x1424c651a` for view `+0x2c`).
- **Per-frame draw `0x1424c5010`** (table vtable slot) calls the update **`0x1424c52e0`**; `0x1424c52e0`
  first rejects hidden records (`b[record+0x44] & 6 == 0` or `i[record+0x38] & 0x800a0 != 0`, return 0),
  then calls **`0x1424c65b0`** at `0x1424c534c`. A false return clears `part+0x3c` and the active bit.
  When `b[record+0x2f] != 0` and `0x1424c65b0` stayed active, it computes the phase with `0x1424c4f10`
  into `part+0x40` and processes the effect's event/trace list with `0x1424c6b10` (`0x1424c5e70`).

### 97.3 Timing rules: TimeScale, duration, loops and out-of-step phase

**PROVEN** in `0x1424c65b0` (installed exe, all sites verified):

- **Effect period** = `u32[effect+4] * f[effect+8] * TimeScale[config+0xf0] * f[part+0x34]`, where
  `effect = [config+0xa0]` (`0x1424c65b0`: `0x1424c6660..`; `0x1424c4f10`: `0x1424c4f7e..0x1424c4f9f`).
  `effect+4` is the frame count (also used as the frame index span in `0x1424c5e70` at `0x1424c6110`),
  `effect+8` the frame time; `effect+1` must be nonzero and `effect+2` zero for a valid effect,
  `effect+0xc` is the looped byte, `effect+0xd` the event-list flag, `effect+0xe` another event flag.
- **Expiry (non-looped only)**: if `effect+0xc == 0`, `0x1424c65b0` compares `elapsed = now - part+0x30`
  with `int(period)` and returns **false** when `elapsed >u int(period)` (`0x1424c6660` is the branch after
  that compare; the unsigned compare jumps to the end at `0x1424c66be`). **Looped effects skip expiry**
  (`0x1424c6608`: `if b[effect+0xc] != 0 goto 0x1424c6662`). The part is then not drawn (`0x1424c52e0`
  clears `+0x3c`).
- **Phase `0x1424c4f10(part, elapsed, wrap)`** (61 instructions):
  - returns 0 when the effect is missing/invalid or already marked `effect+2 != 0`;
  - if `[ctx+0x220] & 0x20000000000000` is set the phase is the constant **0.5** (`0x1424c4f69`), else
    `elapsed / period`;
  - if **looped** (`effect+0xc != 0`) adds the per-entry out-of-step offset
    `((part_address & 0xfff) % 37) * (1/37)` (`0x1424c4fa8`: `and ecx,0fffh; imul eax,eax,25h;
    mulss [0x146323864]` with `0.0270270277` = 1/37, 37 = `0x25`); the part pointer supplies the
    instance index, so the game's phase is a heap-address low-12-bit function (the same 37-step rule as
    Anno 1800; `rust/files/src/particle_rules.rs` already reads `0x1424c4fa8` for 117 and
    `rust/app/src/smoke.rs:479` applies it to looped effects);
  - when `wrap` (argument 3) is true and phase > 1 and looped, returns `phase - floor(phase)`
    (`0x1424c4fe1..0x1424c4ffa`).
- **Trace/event sampling `0x1424c5e70`** (called via `0x1424c6b10` from `0x1424c55a1`): guards
  `IsEmitterBound == 0` (`b[config+0xfd] == 0` needs `part+0x90 != 0`, `0x1424c5e93..0x1424c5eab`) and
  `frameCount != 0`; computes phase before (`f5`, from `part+0xb8 - start`) and now (`f6`), resets the
  trace via `0x1424c6cb0` when `f6 - f5 > 1`, maps phase to a frame index
  `min(int(frac * frameCount), frameCount - 1)`, and interpolates the frame records along the part's
  motion. `0x1424c6b10` allocates/keeps the event list `part+0xc0` when `effect+0xd` is set and visits
  the effect's 40-byte event records (`(effect+0x90 - effect+0x88)/40`, event time at `+0x24`) to queue
  events. The per-entry start clock and expiry above replace the old viewer assumption that all timing
  follows Anno 1800.

### 97.4 Fade-out and `DelayFadeOut` (the rule the viewer still ignores)

**PROVEN** the distance/size fade lives in **`0x1424c67e0`** (called from `0x1424c65b0` at
`0x1424c669f`, with the camera view record at `[0x1472e7218]` and particle manager `[0x1472e7288]`):

- **Particle manager (`MT_PARTICLE`, id `0x0e`, ctor `0x14259de60`, global `[0x1472e7288]`)** defaults **[Job 250, confirmed 2026-12-31 + refute fix: bytes `0x14259e481..4c4` store +4d0=0.1f, +4d4=0.85f, +4d8=200f, +4dc=0, +4e0=0.98f, +4e4=2.5f, +4e8=0x01010101, +4ec=0, +4f0=0, +4f8=0, `[0x1472e7288]=this` at `0x14259e4d9`; NO later writer of fade fields +4d0..+4ec found below 0x1478ed000 (vtable `0x1455978f8` has 29 slots / 19 distinct non-default targets; `refs 0x1472e7288` 42 sites in 31 functions; slot 22 `0x14259fb00`→`0x1425a5360` writes `+4f8`; shutdown `0x14259e68a` clears global); only ObjectViewDistance `[0x1472e71b0]+0xd0` read live; see Job 250]** defaults
  written by the constructor (`0x14259e481..0x14259e4d8`): `+0x4d0 = 0.1f`, `+0x4d4 = 0.85f`,
  `+0x4d8 = 200.0f`, dword `+0x4e8 = 0x01010101` (so bytes `+4e8..+4eb = 1`), byte `+0x4ec = 0`,
  qword `+0x4f0 = 0`, then `[0x1472e7288] = this` (`0x14259e4d9`).
- `0x1424c680f`: if byte `[manager+0x4e8] == 0` the function returns **0** (no fade). Otherwise: **[Job 250, confirmed 2026-12-31 + refute fix: fade formula `0x1424c67e0` matches terms EXCEPT camera angle is `f[row+0x694]` (row = i[view+0x20]<u (q[view+0x48]-q[view+0x40])/5088 ? q[view+0x40]+i[view+0x20]*5088 : 0), not `view+0x694`; caller `0x1424c65b0` uses (1−f2)²; DelayFadeOut ×3, VolumeBlended skip; skips only if M_always!=0 + record flag/AlwaysVisible/WaveParticle 0x142633f90; see Job 250]**
  1. **Outer distance ramp**: only when `VolumeBlended [config+0xfb] == 0` (`0x1424c68f9..0x1424c6915`),
     `clamp((horizontal_dist - 0.6 * 200) / (200 - 0.6 * 200), 0, 1)` using `manager+0x4d8 = 200`
     (`0x1424c6917..0x1424c695d`); `VolumeBlended` skips this ramp.
  2. **Size/alpha ramp**: from the object's transform scales (`arg3`, else factor 2), the effect
     transform's largest scale (`t10`), `Alpha [config+0xe8]`, and:
     - if byte `[manager+0x4ec] != 0`, `v18 = t10 * Alpha * t10` (squared), else `t10 * Alpha`
       (`0x1424c6991..0x1424c69b4`);
     - **if `DelayFadeOut [config+0xff] != 0` AND byte `[manager+0x4eb] != 0`, `v18 *= 3.0`**
       (`0x1424c69bb`: `cmp byte [r14+0ffh],0; je; cmp byte [rsi+4ebh],0; je; vmulss xmm6,xmm6,[3.0]`
       at `0x1424c69ce`) — the effect's fade term is stretched **three times** farther;
     - if `arg3 != 0 && b[arg3+0x10] != 0`, `v18 *= 0.5` (`0x1424c69d6..0x1424c69e9`);
     - the ramp uses `ObjectViewDistance` (`[settings+0xd0]`, `0x1424c6a00..0x1424c6a15`):
       near = `0.1 * OVD * 0.85` (`manager+0x4d0 * OVD * manager+0x4d4`), far = `0.1 * OVD`
       (`0x1424c6a15..0x1424c6a24`); the returned factor is clamped 0..1 and added to the outer ramp,
       then clamped 0..1 (`0x1424c6a5b..0x1424c6ae9`).
- **What the caller does with the factor `f2`** (`0x1424c65b0`):
  - `f2 <= 1e-6` → no fade (`0x1424c66ac`);
  - `f2 == 1` → the part is **dropped** (returns false at `0x1424c66be`);
  - otherwise the record's alpha byte `record+0x2c >> 24` is multiplied by **`(1 - f2)^2`**
    (`0x1424c66c9..0x1424c66f7`, rounded to 8 bits).
  - **`AlwaysVisible [config+0x100]`** skips this fade/drop entirely when byte `[manager+0x4ea] != 0`
    (default 1), as does a record whose flags `+0x44` carry bit `0x2000000` (`0x1424c6670..0x1424c6683`;
    see `ANNO117-OPTIMIZATION-MAP.md` §7.5 for the `RenderPropertyFlags` propagation).
- **Viewer status (read-only, 2026-12-27):** `app/particle_playback.py` (`particle_entry_fields` lines
  77-133) reads `TimeScale`, `Color`, `Alpha`, `WindImpact`, `SoftParticlesEnabled`, `EarlyPass`,
  `ReceiveShadows`, `UseDepthBias`, `EmissiveIntensity`, `BypassExposure`, `IsEmitterBound`,
  `SubImageSize`, visibility/day-night/colour transforms and damage scale, but **`DelayFadeOut` appears
  nowhere in `app/` or `rust/` (0 occurrences)** and the 117 fade rule above (two ramps, `(1 - f2)^2`,
  `AlwaysVisible`, manager switches) is not implemented; the viewer's `effect_time`/`emitter_time`
  (lines 348-380, 802-808) are viewer/anno-editor rules, not the 117 activation clock `0x1424c4230`
  + non-looped expiry + clip-start rebase `0x1424c6470`. The 37-step out-of-step phase is already read
  and used in Rust (`rust/files/src/particle_rules.rs:98-119` from `0x1424c4fa8`; `rust/app/src/smoke.rs:479`).
### 97.5 Checked against the Rust program (archives chat, 2026-12-27)

- **Confirmed in the disassembly** (0x1424c67e0 to 0x1424c6ae9, and its caller 0x1424c66ac to 0x1424c66f7), in one line: gone = min(1, outer + clamp((max(1, d - size / 2)
  x angle / s - 0.085 OVD) / (0.015 OVD))), with *size* = largest scale x (2 x largest half size + the largest particle), *s* = size x `Alpha`, x 3 with `DelayFadeOut`,
  x 0.5 with the byte +0x10 of the effect's box, *angle* = view +0x694. *outer* runs from 0 at 120 m to 1 at 200 m across the ground, and is 0 for `VolumeBlended`.
  The alpha is then multiplied by (1 - gone)^2; at 1 the effect is not drawn.
- **Same as the game already:** `TimeScale`, the end of what is not looped, the steps of 1/37.
- **MISSING in `rust/`:** this fading. `Tiny::of_effects` only leaves out what is too small and gives it no share. Seen: from about 120 m away smoke and fire of 117 stay
  as dense as near, and small ones go at once. 12,656 of 12,723 entries do not say `AlwaysVisible`; 1,578 say `DelayFadeOut`.
- **The byte +0x10 of the box (PROVEN):** 0x142633a2a sets it to 1, and 0x142633a4c back to 0 as soon as one material has not bit 8 at +0xc. That bit is bit 3 of the
  material's byte +0x10 (0x142552a82), which the reader sets for `Refractive` (0x14262fc69, 0x14262fd61). So an effect whose materials all only bend the picture counts half.
- **Never faded:** 0x142633f90 asks for the bit of `WaveParticle` (bit 4, 0x14262fe72). An effect with a wave keeps its alpha. **[Job 189, confirmed 2026-12-29: WaveParticle bit 4 `0x14262fe72`; see "Job 189".]**
- **The alpha of the whole object is not in this rule**; the caller multiplies the two (0x1424c66c9 to 0x1424c66f7).
- **Which `Alpha`:** only the number written in the entry (+0xe8, stored by the reader at 0x1424c7306, read at 0x1424c69ab; no other code writes it). The alpha of a
  COLOR_TRANSFORM or of what holds the effect does not make it count smaller. Example: `ship_smoke01` on the Celtic bronze foundry (`Alpha` 1, colour step 0.2, scale 1.76)
  is whole up to about 121 m and gone by size at 142 m; the dust of the pigment workshop (`Alpha` 0.15) is gone from about 29 m (both with OVD 600 and *angle* 1).
- **In Rust since 2026-12-27:** `files/src/effect_afar_117.rs`, used in `app/src/smoke.rs`. Not used for the smoke of the shows (guns, explosions, volcano).

- **Residual UNKNOWNs:** the protected gate/reset of the PARTICLE config (`0x14a4b6580`, `0x14ab83860`),
  every caller at/above `0x1478ed000`, what sets `part+0xc8` (default `0xff`; only 0 and 0xff branches
  were read), the exact `ctx+0x220` quality bit meaning, and the callers that switch the two clocks
  outside the read paths (audio/event sink of `0x1424c6b10`).

## 96. Anno 117 `.rdp` loader checks/defaults and particle object/mesh cache (job 96, 2026-12-27, installed exe + shipped data)

All addresses below are in the installed `Anno117.exe`, unless a 1800 address is named for comparison.
The existing 117 material details in §97.5 above (`DepthScale` at `+0x70`, `LineType` `+0xd4`,
`MaterialParams.w`, `MovieFPS == -1`) stay valid; this section completes the loader checks, defaults,
failure paths and the two caches.

### 96.1 Load chain and entry points

- **Resource loader callback `0x1425a1de0`** (method table slot `0x1455978a8`) gets the file path from
  the read job (copied into a bounded wide string, max 1024 wchars: `0x1451e6510`/`0x1451e6bb0`),
  calls `0x14259fb10(manager, path, 0, 0)` to fetch/create the cached particle-object record, then
  `0x14262d1a0(record)` reset, then **`0x14262d810(record, bytes, length)`** (the `.rdp` reader). After the
  call it writes `word[record]=0x0101`, `byte[record+2] = !ok` (`0x1425a1f87..8e`) and calls the
  progress waiter `0x1425a1ff0` (`0x1425a1f94`). Status bytes: `+0`, `+1` = loaded/requested, `+2` = failed.
- **Two reload paths** `0x1426b2d00` and `0x1426b8180` (also `0x1426b2ed0`) call `0x14262d1a0` +
  `0x14262d810` again with a new buffer (warm reload of an existing object, same check flags written to
  `byte[obj]`/`byte[obj+2]` by their callers). Other `0x14262d810` caller is the load job `0x1425a1de0`.
- **Reader `0x14262d810` (1,424 B)**:
  - null/empty input (`arg2==0 || arg3==0`) returns false (`0x14262d83d..849`).
  - **Format chosen by content, not extension**: if `length >= 3` and first three bytes are `RDM`
    (`'R'=82`, `'D'=68`, `'M'=77`; `0x14262d85f..874`) it calls `0x144dd7950` (binary DM reader, printing
    object allocated via `0x15555e620`, size `0x128`) into a local wrapper; parse failure or empty root
    object list (`(q[+0x100]-q[+0xf8])>>3 == 0`) fails (`0x14262d8a7..8c1`). This branch copies pre-parsed
    fields straight from the DM root (`0x14262dbf9..0x14262dcb0`): header bits byte0 bit0 Looped, bit1
    Lighting, bit2 DoSort, bit3 Invincible, bit4 -> `record+0xf`; dwords +4/+8/+0xc -> FrameCount/FrameTime/
    MaxScale; float4 at +0x10.. -> MaxSH (`+0x44`), +0x20/+0x24/+0x28 -> Center, +0x2c..+0x34 -> Extents.
    Only an `RDM` binary container takes this branch.
  - **Shipped `.rdp` are XML text** (`data/...` files start with `<FrameCount>`; first 3 bytes are not RDM)
    → text property-tree parser `0x1482b2be0` with flags `b[+0x91]=1`, `b[+0xac]=1`, `d[+0x80]=1`,
    `b[+0x48]=0`, `b[+0x88]=1` (`0x14262d8cc..914`), then `0x14042be10` parse (`0x14262d976`); parse
    failure fails (`0x14262d98b`). The XML branch starts by clearing word at `record+0xd`
    (`DoSort`/`Invincible` = 0) and 16 bytes at `record+0x44` (`MaxSH` = 0,0,0,0) (`0x14262d9a9/9b4`).
  - **Header tag offsets** (117): `FrameCount` u32 `+0x04`, `FrameTime` f32 `+0x08`, `Looped` bool `+0x0c`,
    `DoSort` bool `+0x0d`, `Invincible` bool `+0x0e`, `MaxScale` f32 **`+0x14`**, `Center` f3 **`+0x18`**,
    `Extents` f3 **`+0x24`**, `Lighting` bool `+0x40`, `SelfOcclusion` bool `+0x41`, `MaxSH` f4 `+0x44`.
    (1800 uses MaxScale `+0x10`, Center `+0x14`, Extents `+0x20`; do not copy 1800 offsets into 117 code.)
  - **Required tags:** the six readers `FrameCount` (`0x14042dec0`), `FrameTime`/`MaxScale`
    (`0x14042e8e0`), `Looped`/`SelfOcclusion`/`Lighting` (`0x140400350`) have their return values ANDed in
    `r8b` (`0x14262daf7`: `u8(r16) & (u8(r15) & (u8(r14) & (u8(r13) & (u8(r12) & u8(r11)))))`, stored at
    `[rbp+48h]`), and `0x14262dcec test r8b,r8b / je fail` fails the whole load if any of the six tags is
    missing/unreadable. `DoSort`, `Invincible`, `MaxSH`, `Center`, `Extents` are read but not in the AND;
    the first three are zeroed before reading, `Center`/`Extents` are not cleared by `0x14262d810` (all
    417 shipped files contain both; the readers only overwrite a present tag — missing ones would leave
    whatever the pooled record held, an engine hazard not hit by shipped data).
  - **Limits/clamps:** `FrameCount >u 256` fails (`0x14262dcb5 cmp dword [rdx],100h / ja fail`, i.e. 0..256
    pass the header; 0 is not separately rejected). Extents x/y/z are each raised with `vmaxss` to the
    float at `0x146323764` = `1e-6` (`0x14262dcc1` load, `0x14262dcc9/cd2/cdb`, stores `0x14262dce3/e7`).
  - Then the three sub-readers must all succeed in order: **`0x14262f690`** (effect + materials),
    **`0x142633490`** (particle arrays), **`0x14262dda0`** (T_ arrays + GPU preparation); first false fails
    (`0x14262dcf8..0x14262dd1f`). On failure the parser objects and the temporary DM wrapper are freed
    (`0x155560ca0`/`0x14072bba0`, `0x14262dd2e..dd7a`).

### 96.2 Effect and material reader `0x14262f690` (11,100 B)

- **Effect pictures:** `TexturePath` and `NormalMapPath` are read first (`0x1404004d0`); if non-empty they
  load a texture via `0x142603c40` and register bindless id kind 8 via `0x142402e10([0x1472e7300]+0x60, tex,
  8, 0)` into effect `+0x30` (`TexturePath`) and `+0x38` (`NormalMapPath`) (`0x14262f792..7d1` and again at
  `0x142632159..19f`). Both optional: shipped 417 `.rdp` have `TexturePath` in 128, `NormalMapPath` in 3.
- **`Materials` is required** (`0x14042b7a0` presence read at `0x14262f7f3`): if absent the reader later
  sees `v2==0` and returns false (`0x1426321a7`); an empty `<Materials>` or a material element with no
  children (`q[q[parser+8]+0x28]==0`, `0x14262f813`) takes the error branch `0x142631cd5` (`0x1482b6ee0` on
  the key, silent when parser flag `+0x91` is set) and yields no materials. At the end it requires a
  non-empty material vector `record+0x58..0x60` (`0x1426321b5`); zero materials fails the whole `.rdp`.
- **Per-material conversion `0x142632400` (4,227 B)** is called for every `<Material>` after
  `0x14262cbe0` (reads material name/attribute; substitutes `"NULLPTR ERROR"` if the name getter is null)
  and returns false → whole `.rdp` fails (`0x142631beb..bfe`, failure clears record). Material record is
  **0xE8 bytes** (`record+0x58` vector, stride `0xE8`, growth pushed via protected
  `0x14b0d13a0` through `0x14263344f`).
- **No material-count cap in the parser**, but the GPU upload/technique builder **`0x1425a33d0`** loops
  only `min(material_count, 8)` (`0x1425a384c` and loop end `0x1425a3bff`: `(end-start)/232 <u 8 ?
  (end-start)/232 : 8`), so materials beyond the first 8 are parsed but never uploaded in
  `MaterialParams`/`PerConfigData` (`0x150`-byte stride, `CParticleManager+0x460`). Shipped 117 files
  contain 1..6 materials (1:283, 2:80, 3:30, 4:15, 5:8, 6:1 files, 639 materials total), so no shipped
  file loses a material.
- **Material defaults** come from reset `0x142634e80` (record config) and `0x1426321f0` (0x200-byte path
  struct: 10 empty wide strings at `+0x08,+0x28,...,+0x128`, hash helper `+0x148`, `+0x1fc=0`). The
  relevant reset values at `0x142634e80` (bytes verified):
  - `+0x00` = 0 (Order), `+0x08` and `+0x0c` = `0x1f`, byte `+0x10 &= 0x20`, byte `+0x11 &= 0xf9`;
  - pointers/textures `+0x18,+0x20,+0x28,+0x38..+0x68,+0x78,+0x80,+0x88,+0x90,+0xa8,+0xb0,+0xb8,+0xc0,
    +0xd8,+0xe0` = 0; `+0x70` (DepthScale) = 0; `+0xc8` = 0; bytes `+0xcc` and `+0xd4` (LineType) = 0;
  - **`MovieFPS` at `+0x30` = `-1.0f`** (`0x142634ec6`), **`MovieMotionMultiplier` at `+0x34` = `1.0f`**
    (`0x142634ecd`) — the reader also sets these defaults before its calls (`0x1426304f3` `s_5f8=-1`,
    `0x14263052a` `s_5f4=1`);
  - four floats at `+0x98,+0x9c,+0xa0,+0xa4` = `1.0f`, and `+0xd0` = `1.0f` then overwritten:
    **ColorBoost at `+0xd0` is computed from the material's `Order` byte** (`i[r8]` at start of
    `0x142632400`, `movzx eax,byte [r8]` at `0x14263247a`):
    `1.0 + pow(7.0 * Order / 100.0, 2.2)` (`vmulss 0x1463242c8=7`, `vdivss 0x146324498=100`,
    `0x146324080=2.2`, `0x1451db860`, `vaddss 0x146323cb0=1`, store `0x1426324b8 [rbx+0xd0]`).
  - `cropUVWH` default is `(0,0,1,1)` in both exes (Anno 1800 `0x141edc58d` loads `(0,0,1,1)`; 117
    `0x142634e80` supplies the two 1.0 entries at `+0x98/+0x9c`, the zero x/y are the zero-initialized
    part; Rust `files/src/rdp.rs` reads these numbers from the exe for both games).
- **All other material tags are optional**; missing ones keep the reset defaults above (bool/enum 0,
  floats 0 unless listed). Shipped tag counts out of 639 materials: `Order`, `ColorBoost`, `Refractive`,
  `ViewAligned`, `Additive` 639; `WaveParticle` 637; `LineType` 616; `LineTiling` 274; `LineLength` 270;
  `cropUVWH` 487; `DepthScale` 125; `DisableViewAngleFade` 17; `DistanceFade` 95; `OpaqueWithDepth` 133;
  `ChurnParticle` 126; **[Job 189, confirmed 2026-12-29 via `both about`: 117 ChurnParticle 60 .rdp, 126 occurrences; WaveParticle 1800 469/117 637; see "Job 189".]** `MovieFPS` 418; `MovieMotionMultiplier` 270; `MeshPath`/`MeshTexPath`/`MeshNormPath`
  **0** (see 96.4); `MovieTexPath` 408; `MovieNormPath` 28; `MovieMotionPath` 10; `LightmapRTBkPath`/
  `LightmapLBtFPath` 47 each; `AlbedoRampPath` 115; `EmissiveRampPath` 61; `ComplexLighting` 90;
  `TerrainAdapt` 22; `ParticleCenterOffset` 99; `BlendTexIntensity` 44 (all 44 are 0.0).
- **`MovieFPS == -1` exception (PROVEN):** `0x1426324ca..4de`: if `MovieFPS` is `-1.0f` and both
  `LightmapRTBkPath` and `LightmapLBtFPath` are non-empty (path-struct string lengths at `arg3+0xd8` and
  `+0xf8` both non-zero), the record's MovieFPS `+0x30` is set to `0.0f` (flipbook plays from light maps
  instead of plain texture). 18 shipped materials have `MovieFPS == -1` (`-1` 11 + `-1.000000` 7).
- **`T_Occlusion` is ignored by the 117 loader**: 36 shipped `.rdp` files carry
  `<T_Occlusion>CDATA[...]` (e.g. `dust_building_set_01.rdp`), but `0x14262dda0` checks only the four
  T_ arrays below; no 117 consumer was found in the loader path (kept as UNKNOWN/dropped).

### 96.3 Particle arrays `0x142633490` and T_ arrays `0x14262dda0`

- **`0x142633490` (1,620 B)** reads, in order, `ParticleCount` (`0x14042dec0`, default 0), then allocates
  and reads the three CDATA blobs with `0x14a1274e0`:
  `P_Starts` = `ParticleCount * 2` bytes (u16 per particle), `P_Ends` = `ParticleCount * 2` bytes,
  `P_Materials` = `ParticleCount` bytes (u8 material index). **All four readers must return true**
  (`if (u8(r3) & (u8(r2) & u8(r1)) & u8(r4)) != 0 goto 0x142633763`, else cleanup+return 0) → missing
  `ParticleCount` tag, missing blob, wrong blob length or wrong tag fails the whole `.rdp`.
  (Binary RDM branch `0x1426336e0..760` takes the same arrays pre-split from the DM root.)
- The 6-byte particle records vector `record+0x70` is resized to exactly `ParticleCount` (shrink or grow;
  growth via `0x14a96f050` protected), each record copies `(start u16, end u16, material u8)`, then
  `0x142686000(record+0x70, record+0x78, count, arg4)` runs on the array (`0x14263383d..863`).
- For each particle (`0x142633882..a19`) the material index byte indexes `record+0x58 + index*0xE8`
  **without a range check** (engine trusts data; all shipped files satisfy it, max index 5 vs 6
  materials; 0 violations in 417 files). Runtime entries (`record+0xd8`, stride `0xB8`) are deduplicated
  by `0x142552c10` and created by `0x1425529e0(entry, material_record, start, flag1, flag2)`:
  - **flag1 (`v22`)** = `DoSort != 0 && (material+0x10 & 4)==0 && material+0x18 == 0 && material+0xd4
    (LineType) == 0` (`0x142633954..978`), passed as the 4th arg;
  - **flag2 (`v23`)** = `record+0xf != 0 && material+0x18 != 0` (`0x142633987..994`): only the binary RDM
    header bit4 sets `record+0xf`; the XML branch never writes it (object reset leaves 0), so for shipped
    XML `.rdp` this flag is always 0. `material+0x18` is the particle-mesh resource from `MeshPath`
    (never used by shipped files).
  - `0x1425529e0` sets entry bit `0x40` at `+0x0c` iff material `DepthScale` (`+0x70`) != 0.0f
    (`0x142552ac1..add`, same as §97.5).
  - Each entry increments its count dword at `entry+8` (`0x1426339f2 i[v19-0xb0]++`; since entries are
    stride `0xB8`, `v19-0xb0 = entry+8`), then `0x142633a2a..a63` computes `record+0x10` = 1 if every
    runtime entry has bit 8 of `entry+0x0c` (all materials refractive), else 0, numbers entries at `+4`
    and sorts with `0x142686370`. `ParticleCount == 0` skips the loop but still returns true (shipped
    minimum is >0).
- **`0x14262dda0` (1,088 B)** validates and prepares the four T_ arrays:
  - `TotalTickCount` read with `0x14042dec0` default 0 and its result set into the AND with the four array
    results; missing `TotalTickCount` or any T_ tag fails.
  - Each tag is found by exact 8-byte name compare (immediate comparisons `T_Positions`/`T_Rotations`/
    `T_Scales`/`T_Colors`; `0x14262de69..dfa9`) and its CDATA length (`node+0x20`) must equal:
    `T_Positions = TotalTickCount * 6` bytes, `T_Rotations = TotalTickCount * 3`,
    `T_Scales = TotalTickCount * 3`, `T_Colors = TotalTickCount * 4` (`0x14262dea5`, `0x14262df1e`,
    `0x14262df6f`, `0x14262dfbf`). Only a wrong/missing tag or wrong length fails; contents are not
    validated here. (Binary RDM branch `0x14262dffa..e07d` checks the pre-split DM vectors with the same
    length formulas.)
  - On pass it allocates a work buffer of `(q[record+0x78]-q[record+0x70])/6` particle entries times
    `w[record+4]` (FrameCount) times 4 bytes (`0x14262e0d0..0f5`: `imul eax, t15*word[record+4], 4`)
    and runs five helpers in sequence: `0x14262e1e0` (positions), `0x14262e990` (rotations),
    `0x14262ef30` (scales), `0x14262f2e0` (colors), `0x142633af0` (final buffer); the load succeeds only
    if **all five plus the earlier checks** return true (`0x14262e1a4..e6`, AND chain at `0x14262e1ca`,
    `0x14072bba0` frees work buffer). Units read from exe: `POSITION_UNIT = float 0x146323774 =
    1/32767` (load `0x14262e2e7`, muls `0x14262e425/436/448`), `ANGLE_UNIT = 2*pi/255` (2pi
    `0x1463242b8` load `0x14262ea2a`, 255 `0x146324540` load `0x14262ea32`, mul/div
    `0x14262eaec..eb1b`, reload `0x14262ec98/eca0`). These units are already read at run time by Rust
    `files/src/rdp.rs`.

### 96.4 Particle object cache and particle mesh cache

- **Object cache `0x14259fb10(manager, path, arg3, arg4)`** (2 callers: loader `0x1425a1de0` and
  `0x1424c6f90` for a CFG PARTICLE entry): empty path fails (`q[arg2+0x10]==0` → return 0). It copies the
  path, lowercases ASCII A-Z **unless the 2nd character is `:`** (`0x14259fbb2..bfd`: `if len>1 &&
  w[2] != ':'?` actual test `if len<=1 goto ...; if w[char1]==':' skip lowercasing`), maps `\` (92) to
  `/` (47) with `0x1403af590`, and unless the result starts with `//` (compared against wide string
  `0x14543d3a0` = `//`) runs the slash cleanup loop (`0x14259fc34..cff`: collapses/removes empty path
  segments). Cache is the map/tree at `manager+0x130` keyed by the normalized string; hit returns the
  cached record. Miss allocates a 72-byte request (`0x144f1cbf0(72)` at `0x1425a00ea`), stores the path
  (`0x1403aa0f0`), inserts into `manager+0x130` (`0x1403d8dd0`), tracks it in `manager+0x150/+0x180`
  (vector and second map) and starts the async read `0x1425a0900` (which either reads immediately or
  queues on the CFileIO thread via `0x1403ab250`/`0x1403aadb0`; jobs waited by manager slots
  `+0x1f8/+0x1fc`, ctor defaults `0x14259e481..4e4` as in §97.4). Loader completion callbacks:
  `0x1425a1de0` (success/failure parse), failure lambdas **`0x1425a0b80`** and **`0x1425a1060`** log
  `"Loading particle object file {} failed"` (`0x14559da40`) through logger `[0x1472e6548]`
  (`0x14056a730`/`0x1403d5d50`), mark flags, and call `0x14262d1a0(record)` / set `byte[record]=1`,
  `byte[record+2]=1`.
- **Particle mesh cache `0x1425a1270(manager? , path)`** (`GetParticleMeshRefCounted` main function,
  called only from `0x142632400` at `0x142632508` for a non-empty material `MeshPath`): same path
  normalization as above, manager from `[0x1472e7288]`, cache map at **`manager+0x1b0`**; miss allocates a
  72-byte entry (`0x144f1cbf0(72)` at `0x1425a1788`), inserts `0x1403d8dd0`, starts `0x1426677c0`, and
  stores the mesh request at `material_record+0x18`; `MeshTexPath` then loads a texture via `0x142603cb0`
  kind `0x207ffff` at `material+0x20` (branch `0x142632515..591`), `MeshNormPath` loads
  `0x142603c40` at `material+0x28`, and clears bit 2 of `material+0x10` (`0x14263284a and 0xfb`). If
  `MeshPath` is present but `MeshTexPath` is empty, `0x142632515 je 0x142633458` returns false → the
  material (and whole `.rdp`) fails. Failure/cleanup lambda **`0x1425a1910`**
  (`GetParticleMeshRefCounted::<lambda_2>`, called from table `0x145591ad8` slot `0x1426b77f0`, with
  `0x1426b7d00`/`0x1425a1060` for the object loader) logs
  `"Loading particle mesh file {} failed"` (`0x14559dbc0`) through `[0x1472e6548]`, decrements the
  per-thread logging depth at `q[q:thread[88]]+0x1dc` (`0x1425a1a56`), sets bit0 of byte
  `[q[arg1+0x28]+0x30]` (`0x1425a1afd..aff`) and calls `0x144f25b38(arg2)` (returns the request).
  **No shipped 117 `.rdp` material has `MeshPath`,
  `MeshTexPath` or `MeshNormPath`** (0 of 639), so the mesh cache never runs for shipped data; it is
  only for modded/future content (and any such material would need both MeshPath and MeshTexPath).
- **Related message strings** (all in installed exe): `"Loading particle object file {} failed"` at
  `0x14559da40`; `"Loading particle mesh file {} failed"` at `0x14559dbc0`; particle shaders
  `data/shaders/fx/particle_bindless.fx` at `0x14559db00` and `gpu_particles.fx` at `0x1455a3450`.

### 96.5 Shipped 117 `.rdp` audit (all 417 files, installed data)

- **Header:** `FrameCount`, `FrameTime`, `MaxScale`, `Looped`, `SelfOcclusion`, `Lighting`, `DoSort`,
  `Center`, `Extents` present in 417/417; `Invincible` in 414/417 (3 omit → game default 0);
  `MaxSH` in 216/417 (201 omit → default 0); `TexturePath` 128/417, `NormalMapPath` 3/417.
  `FrameCount` min 2, max 255, none 0 or >256. `FrameTime` most common `33.333332` (253 files) and
  `33.333336` (120); other values include `121.25` (7), `17.916666` (6), `114.583336` (6),
  `83.333336` (3), `168.125` (3), `161.250015` (3). `MaxScale` never 0 (1.0 x24, 0.5 x11, 2.0 x10,
  0.968231 x7, 0.03 x7, 0.15 x6, 0.1 x6, 1.499153 x5 ...). Extents components never 0 and never
  below 1e-6 (no clamp hit in shipped data).
- **Arrays:** all 417 have `ParticleCount`, `P_Starts`, `P_Ends`, `P_Materials`, `TotalTickCount`,
  `T_Positions`, `T_Rotations`, `T_Scales`, `T_Colors`; **0 length mismatches**: every
  `P_Starts`/`P_Ends` = `2*ParticleCount`, `P_Materials` = `ParticleCount`, `T_Positions` =
  `6*TotalTickCount`, `T_Rotations` = `3*TotalTickCount`, `T_Scales` = `3*TotalTickCount`,
  `T_Colors` = `4*TotalTickCount`. `ParticleCount != TotalTickCount` always (total ticks is simulated
  ticks across frames, not particle count; ratio varies widely).
- **Materials:** 639 `<Material>` blocks in 417 files; distribution 1:283, 2:80, 3:30, 4:15, 5:8, 6:1;
  no file >6 (so the engine's 8-material GPU cap never drops shipped content). Every material has
  `Order`, `ColorBoost`, `ViewAligned`, `Refractive`, `Additive`; `P_Materials` max index is always
  `< material count` (0 violations; histogram max index 0:290,1:73,2:30,3:15,4:8,5:1 files).
  `MovieFPS == -1` in 18 materials (str written `-1` 11 + `-1.000000` 7). `T_Occlusion` present in 36
  files, ignored by the loader.
- **Viewer status (read-only check)**: Rust `files/src/rdp.rs` already loads the ColorBoost formula and
  material defaults from the exe (`0x142632482`, `0x142634e80`/`4ec6`/`4ecd`), reads the units, rejects
  frame counts outside `1..=256` (`MOST_FRAMES=256`, line 452-455), requires the header and arrays and
  checks `starts/ends < frame_count` and `material < materials.len()` (lines 480-492); it also validates
  `P_Materials` index range (game itself does not). It does not read or warn about: `MovieFPS == -1` +
  both lightmaps → 0 rule, `T_Occlusion` (ignored by game too), `MeshPath` materials (none shipped),
  materials beyond 8 (none shipped), `Center`/`Extents` missing (none shipped), and its ColorBoost
  default/reset comes from the exe rather than hard-coded typed numbers. Python
  `app/particle_rdp.py` still carries typed copies of these defaults (`movie_fps=-1`, `crop=(0,0,1,1)`,
  `motion_multiplier=1`, `MIN_EXTENT=1e-6`, `MAX_FRAMES=256`, `REQUIRED` header/blob list) which match
  the exe but are not read from it; it does not error on extra/unknown tags or `T_Occlusion` either.
  Consequence for shipped data: no silent look difference from these checks/defaults was found; the
  remaining risk is only for modded `.rdp` with missing required tags, wrong array lengths, >8
  materials, or the `MovieFPS == -1` dual-lightmap case (47 materials name each light-map path and 18
  have MovieFPS -1; the -1 -> 0 exception fires only when both light-map paths are present).

### 96.5b Which of it our viewer does not follow (Claude, archives helper, 2026-12-27: all 417 files read again with a parser of its own, 639 materials)

- **Correction to 96.5:** the rule "`MovieFPS` -1 and both light maps: 0" IS in our code (`files/src/effect_pictures.rs`, `play_lit_sheets`). It counts in 5 files:
  `steam_billow_big_01`, `steam_billow_big_02`, `steam_billow_mid_02`, `steam_on_place_big_01`, and `smoke_volcano_huge_05_still`, which names no `MovieFPS` and so starts at -1.
- **One rule is missing: `DoSort`** (51 files have 1; `rdp.rs` accepts the word and does nothing with it). PROVEN how it reaches the card: `0x142633490` sets bit 4 of the
  entry's byte `+0xc` when the file sorts and the material is additive neither by its flag nor a line nor a mesh; `0x1425a3c90` (`0x1425a4407`) then copies the list at `+0xc0` of the running effect
  (12 bytes each, the first four are the number of the particle) into `CParticleManager+0x478`, the buffer "ParticleRenderer SortingIndicesBuffer" (`0x1425a4e30`), and
  `particle_bindless.fx:1532, 1624` draws them in that order (`PCF_USE_SORTING`). Without it they go in the order of the file, and so does ours, always.
  In 50 files a material is mixed and not added, 74 materials: there the order can be seen. 44 of the 50 files are named by a `.cfg`, 124 in all; among the objects with them are the iron smelter
  (`heavy_iron.cfg`), the charcoal burner (`forest_coal.cfg`), the glass maker and the hippodrome's building site. INFERRED, no picture made: in thick smoke, puffs behind lie over puffs in front.
  **UNKNOWN and needed before it is built:** who fills `+0xc0`, by which key, and how often.
- `TerrainAdapt` (9 materials in 3 files, the rats of the granaries) is not read: it needs the island's ground, on flat ground nothing would change.
- All other checks and defaults: no shipped file meets a case in which ours does something else. Not compared: the order of materials within one effect (`0x142686370`).

### 96.6 Residual UNKNOWNs (job 96)

- Protected >= `0x1478ed000` targets called here were not inspected: vector growth `0x14b0d13a0`/
  `0x14b06ce50`/`0x14b0c64b0`/`0x14a96f050`, resource/job services behind `0x1426677c0`/`0x1425a0900`/
  `0x1403ab250`, and the GPU buffer creation helpers called by `0x14262e1e0`/`e990`/`ef30`/`f2e0`/`633af0`
  (their arguments/bytes are proven; internal D3D12 resource formats not read).
- Exact semantics of the material record's four 1.0f defaults at `+0x98..+0xa4` (named in code only as
  reset values; `cropUVWH` mapping is proven in Rust `rdp.rs` by instruction pattern `0x142634e80` +
  `0x142634ec6`, the remaining two 1.0 floats' consumer was not traced).
- Meaning of binary RDM header bit4 (`record+0xf`) and the branch gated by `material+0x18 != 0`; no
  shipped file hits this path.
- Consumer of `<T_Occlusion>` in 117 (loader ignores it; 36 shipped files carry it).

## 1800 CParticleRenderer: terrain height following and DelayFadeOut (job 10, 2026-12-27, installed exe + shipped shader)

Anno 1800 only; all addresses are the installed `Anno1800.exe` unless marked 117. Bytes were re-read with
`anno_research 1800 bytes/code`: every instruction cited below has its bytes checked. The 117 side is only quoted from
§97.4/§97.5, job 106 and the shipped 117 shader, for the differences; no 117 value is carried into 1800.

Where the two rules live: the particle renderer is still slot 10, `CParticleRenderer`, vtable `0x1451fcae8`
(re-checked: 20 slots, ctor `0x141d95f80`, alloc `0x1a88`; `FillParticleStructuredBuffers` `0x141d985a0`). The CFG
`PARTICLE` node is kind 5, record `0xE0` B, ctor `0x141cb3a60`, vtable `0x1451edea0` (secondary `+0x30` =
`0x1451ede90`). Slot `+0x58` of that vtable = `0x141cb49d0` is called from the part walker `0x141cbf770` at
`0x141cbf9d7` (`FF 50 58`), and calls **`0x141cb5920`** at `0x141cb4a2e` (`E8 ED 0E 00 00`, the only direct caller).
Both remaining items are computed **inline in `0x141cb5920`** (1055 B, 3 parts), not in a separate fade helper as in
117. Its `rdx` (`rbx` in the function) is the shared 0x40-byte transform/render state (`+0x00` pos xyz, `+0x0C`
quaternion, `+0x1C` scale, `+0x24` packed ARGB `0xAARRGGBB`, `+0x30`/`+0x38` flags; ANNO1800-ANIMATION-MAP.md
"Transform state" / "The state that 0x141c952b0 changes"); `rcx` (`rdi`) is the node.

### 1. Config fields, reader and defaults (PROVEN)

| tag | PARTICLE config field | reader in `0x141cb6070` | default (reset `0x141cb5ed0`) | shipped 1800 CFGs |
|---|---|---|---|---|
| `AdaptTerrainHeight` | `+0xd6` bool | `0x141cb61a1 4C 8D 83 D6 00 00 00` (`lea r8,[rbx+0D6h]`), `0x141cb61ab 48 8D 15 66 3E 53 03` (`rdx=0x1451ea018`), `0x141cb61b5 E8 D6 1B 3C FE` (`call 0x140077d90`, bool, r9d=0) | 0 (`0x141cb5f77 48 C7 83 D0 00 00 00 00 00 00 01` writes qword `+0xd0 = 0x01000000`: only `+0xd3` IsEmitterBound = 1, so `+0xd6` = `+0xd7` = 0) | PARTICLE entries: 1,074 ones / 4,727 zeros among tagged entries (ground-water-and-placement.md §B1); absent tag keeps 0 |
| `DelayFadeOut` | `+0xd7` bool | `0x141cb61ba 4C 8D 83 D7 00 00 00`, `0x141cb61c4 48 8D 15 FD 4F 53 03` (`rdx=0x1451eb1c8`), `0x141cb61ce E8 BD 1B 3C FE` (`call 0x140077d90`) | 0 (same qword `0x141cb5f77`) | 5,783 uses in 1,358 `.cfg`: 655 ones / 5,128 zeros (`both about DelayFadeOut`; `census1800.tsv`) |
| `AlwaysVisible` | `+0xd8` bool | `0x141cb61d3 4C 8D 83 D8 00 00 00`, `0x141cb61dd 48 8D 15 3C 50 53 03` (`rdx=0x1451eb220`), `0x141cb61e7 E8 A4 1B 3C FE` | 0 (`0x141cb5f82 66 C7 83 D8 00 00 00 00 01` writes word `+0xd8 = 0x0100`: `+0xd8` 0, `+0xd9` DarkenAtNight 1) | 5,732 `.cfg` uses: 593 ones / 5,139 zeros |

There is **no `TerrainAdapt` in 1800**: `both about TerrainAdapt` reports it in no 1800 file or string, and
`census1800.tsv` has no such tag; the 1800 `.rdp` material path has no terrain field. `TerrainAdapt` is a 117 `.rdp`
material tag only (below).

### 2. When `0x141cb5920` runs, and in which order (PROVEN)

- Entry gate `0x141cb593b..0x141cb5960`: if `b[node+0x40] != 0 || b[node+0xd8] != 0 || i[node+0x54] != 0` continue,
  else return 0 (`0x141cb5960 0F 84 76 03 00 00` -> `0x141cb5cdc`). Non-looped expiry `0x141cb5966..0x141cb59c0`
  (`t1 = clock - node+0x48 >u int(FrameCount*FrameTime*TimeScale*node+0x4c)` -> return 0).
- Transformers: clear bit 31 of `state+0x30` (`0x141cb59d0 btr edx,1Fh`, store `0x141cb59d7`); if `node+0x18 & 1`
  skip, else call slot `+0xD0` of each transformer with the state (`0x141cb5a00..0x141cb5a1f`, `call [rax+0D0h]` at
  `0x141cb5a10`); any return 0 hides the node. Then colour default: if bit 31 and bit 30 of `state+0x30` are clear,
  `or dword [state+0x24], 0x00FFFFFF` (`0x141cb5a2e`); special `0x141cb5a35..0x141cb5a5c` sets `state+0x24 =
  0xff64ff64` and bit 31 when `state+0x30` bit 30 is set and `[[0x1462d7748]+0x310] >> 21 & 1`.
- Active check `0x141cb5a78..0x141cb5a88`: `r14b` = (`state+0x38 & 1` ? 0 : (transformers passed && `node+0x40 != 0`));
  `b[node+0xd8]` is stored in the caller's visible byte `[r12]` (`0x141cb5a7f`); if `b[node+0xd8] == 0 && r14b == 0`
  return 0. **Only then** runs terrain adaption (`0x141cb5a8e..0x141cb5ad9`) and, after it, the fade
  (`0x141cb5ade..0x141cb5d13`). The fade therefore measures the height **after** terrain adaption.

### 3. Following the terrain height (PROVEN)

Inside `0x141cb5920`, after the transformer list and the active check:

- Gate: `0x141cb5a92 80 BE D6 00 00 00 00` (`cmp byte [rsi+0D6h],0`, `rsi = [rdi+0x10]` config) -> `je 0x141cb5ade`.
  Then `0x141cb5a9b 48 8B 05 9E 6C 60 04` (`rax = [0x1462bc740]` CSessionManager), `+8` session non-null
  (`0x141cb5aa2/aa9`), `[session+0x80]` terrain non-null (`0x141cb5aab..ab5`), and `state+0x30 & 0x1000000 == 0`
  (`0x141cb5ab7 F7 43 30 00 00 00 01`, `jne 0x141cb5ade`).
- Query: `xmm1 = f[state+0x00]` (x) loaded `0x141cb5ac5 F3 0F 10 0B`, `xmm2 = f[state+0x08]` (z) loaded
  `0x141cb5ac0 F3 0F 10 53 08`; `0x141cb5ac9 E8 C2 74 11 00` calls **`0x141dccf90` = `World_GetTerrainHeight(x,z)`**
  (GetHeightEx: analytic plane if terrain `+0xA0` set, else island under the point `0x141dccad0`, no island -> float at
  `0x14550e26c`; ground-water-and-placement.md §B1). Result in `xmm0`.
- Offset: `y_in` was the state y saved **before** the transformer list: `0x141cb59cc F2 0F 10 03` (`movsd xmm0,[rbx]`),
  `0x141cb59de F2 0F 11 44 24 20` (`movsd [rsp+20h],xmm0` -> x at `+20h`, y at `+24h`), `0x141cb59d4 8B 43 08`
  (`z`) and `0x141cb59e4 89 44 24 28`; the instruction `0x141cb5ace F3 0F 5C 44 24 24` is
  (`subss xmm0,[rsp+24h]`), `0x141cb5ad4 F3 0F 58 43 04` (`addss xmm0,[rbx+4]`, current y after transformers),
  `0x141cb5ad9 F3 0F 11 43 04` (`movss [rbx+4],xmm0`). Formula: **y = H(x_after, z_after) - y_in + y_after**.
- Consequence: the whole emitter instance (all particles of that CFG entry) is moved to the ground height at the
  entry's own post-transformer x,z, once per update. No per-particle sampling and no terrain code in the shader:
  1800 `particle.fx` includes only `global.fxh`, `constants_particle.fxh`, `functions_scattering.fxh`,
  `functions_undiscovered.fxh`, `functions_shadow.fxh` (conditional) and `functions_particle.fxh`; none of them
  names terrain, `SampleTerrainHeightMap` or `Height` (`particle.fx`, `functions_particle.fxh`,
  `constants_particle.fxh` searched; `functions_terrain.fxh` is not in the particle chain). `.rdp` materials have no
  terrain tag. This matches job 38 (`ANNO1800-TERRAIN-MAP.md` §9 / ground-water-and-placement.md §B1).
- Difference from 117: 117 has the same CFG placed-part flag (`AdaptTerrainHeight` on PARTICLE via protected
  `0x14a4b6580`, runtime `0x1424c65b0` / host `0x1424c2a80`, job 106) **plus** a `.rdp` material tag `TerrainAdapt`
  (reader `0x14262f690`; `both about TerrainAdapt`: 22 uses in 8 `.rdp` files, 13 zeros / 9 ones) that sets draw flag
  `PCF_TERRAIN_ADAPT = 1 << 17` (`shared_constants.fxh:72`) and makes the vertex shader sample the terrain height map
  **per particle vertex**: `particle_bindless.fx:863-868` `SampleTerrainHeightMap(emitterPosWS, false)` at the emitter
  and `AdjustToTerrainHeight(positionWS, emitterTerrainHeight, false)` (`functions_terrain.fxh:537`). 1800 has no
  material tag, no draw flag and no such shader path.

### 4. DelayFadeOut and the distance/size fade in `0x141cb5920` (PROVEN)

The fade is one block (`0x141cb5ade..0x141cb5d13`), applied after terrain adaption. It is a **distance/size fade of
the whole instance**; `DelayFadeOut` only doubles the size term. There is **no manager switch** (unlike 117's
`+0x4e8..+0x4ec` bytes): 1800 reads only the object flag, the config byte, the ocean/WaveParticle check and
`CEngineSettings` here.

**Skip gates** (all jump to `0x141cb5d16` -> `al=1`, alpha unchanged):

1. `0x141cb5ade F7 43 38 00 00 00 02` (`test dword [rbx+38h],0x2000000`), `0x141cb5ae5 0F 85 2B 02 00 00`: skip
   when `state+0x38` bit 25 is set (object `RenderPropertyFlags` bit 25; 641 of 7,927 CFGs have it;
   ANNO1800-OPTIMIZATION-MAP.md §2.2).
2. `0x141cb5aeb 80 BE D8 00 00 00 00` (`cmp byte [rsi+0D8h],0`), `0x141cb5af2 0F 85 1E 02 00 00`: skip when
   `AlwaysVisible` (+0xd8) is 1.
3. `0x141cb5af8..0x141cb5b02` (`rcx = rbp` effect doc, `E8 70 91 22 00 call 0x141edec70`, `jne 0x141cb5d16`): skip
   when `0x141edec70(effect)` returns 1. That helper (`0x141edec84..0x141eded01`) loops the 0x40-byte draw records
   `q[effect+0xd8]..q[effect+0xe0]` (stride 0x40), calls `[0x1462bc658].vt1()` (ocean renderer active) and returns 1
   if active **and** some record's byte 0 (`WaveParticle`, copied from material `+0x13` by `0x141ede250`,
   `0x141ede76a`) is non-zero. So an effect containing a `WaveParticle` material never fades while the ocean is
   active (11 `.rdp` files carry `WaveParticle 1`; 141 CFGs reference them; WATER-ENGINE-MAP.md §6/§9). **[Job 189, confirmed 2026-12-29 in logic/counts: `0x141edec70` non-fade for WaveParticle, 11 rdp/141 cfg; see "Job 189".]**
4. `0x141cb5b08 48 8B 0D D9 6A 60 04` (`rcx = [0x1462bc5e8]` CEngineSettings), `0x141cb5b0f 83 B9 84 00 00 00 00`
   (`cmp dword [rcx+84h],0`), `0x141cb5b16 0F 8D FA 01 00 00` (`jge 0x141cb5d16`): skip when the forced mesh level
   (`CEngineSettings+0x84`, ctor default -1 at `0x141c34dcd`; writers `0x141c40f13`, `0x141c41a0d` reset -1 in
   `0x141c412f0`, `0x141c465be` in command `0xa` handler `0x141c46150`) is >= 0. Normal play has -1, so the fade runs.

**Size term** (`v18`):

- With an effect doc (`rbp = [config+0x88]`): `v17 = 2 * max(Extents.x, Extents.y, Extents.z) + MaxScale`
  (`0x141cb5b55..0x141cb5b84`: `movsd xmm1,[rbp+20h]`, `mov eax,[rbp+28h]`, `maxss`, `addss xmm6,xmm6`,
  `addss xmm6,[rbp+10h]`); with no doc: `v17 = 2.0` (`0x141cb5b86 F3 0F 10 35 ...` -> `0x14550da48` = `00 00 00 40`).
- `t10 = v17 * f[state+0x1c]` (`0x141cb5b92 F3 0F 59 73 1C`; `state+0x1c` = the scalar scale of the 0x40-byte state,
  ANNO1800-ANIMATION-MAP.md state layout / `0x141ca7780` multiplies holder×child scale).
- **DelayFadeOut**: `0x141cb5b97 80 B8 D7 00 00 00 00` (`cmp byte [rax+0D7h],0`, `rax=[rdi+10h]` config),
  `0x141cb5b9e 74 0A`; if non-zero `0x141cb5ba0 0F 28 C6 / F3 0F 58 C6 / 0F 28 F0` (`xmm0 = xmm6 + xmm6; xmm6 = xmm0`)
  -> `v18 = 2 * t10`. No manager gate, no `Alpha` factor (cfg `Alpha` at `+0xec` is not read in `0x141cb5920`; it is
  applied later on the GPU: `0x141d985a0` at `0x141d9913a F3 0F 59 A3 EC 00 00 00`/`mulss xmm4,[rbx+0ECh]` builds
  `ParticleColor = packed ARGB(state+0x24)/255 × cfg Color/Alpha`), and no 0.5 refractive factor.

**Thresholds and factor**:

- `s2 = clamp((v18 - 1) / 10, 0, 1)^2` (`0x141cb5bb2..0x141cb5c1d`: `subss xmm0,xmm7` with 1.0 at `0x14550d868`,
  `divss xmm0,[0x14550dc94]` = 10.0, `maxss xmm12,xmm0` with 0, `minss xmm12,xmm7`, `mulss xmm12,xmm12`).
- `OVD = f[[0x1462bc5e8]+0x98]` (ObjectViewDistance linear, not squared; `0x141cb5be9 F3 44 0F 10 89 98 00 00 00`).
  `near = 0.81*OVD*s2 + 28*(1-s2)` (`0x141cb5bff` with 0.81 at `0x14550d7cc` `29 5C 4F 3F`;
  `0x141cb5c34` with 28 at `0x14550dd20` `00 00 E0 41`). `far = 0.96*OVD*s2 + 52*(1-s2)` (`0x141cb5c5a` with 0.96 at
  `0x14550d82c` `8F C2 75 3F`; `0x141cb5c6e` with 52 at `0x14550dd98` `00 00 50 42`). Denominator `far - near`
  (`0x141cb5c9d`) = `0.15*OVD*s2 + 24*(1-s2)`.
- `d` = **3D** Euclidean distance from the camera eye `[0x1462bc808]+0x10/+0x14/+0x18` (`0x141cb5b1c 48 8B 35 E5 6C 60 04`,
  `0x141cb5b37 F2 0F 10 46 10 8B 46 18`, squares at `0x141cb5bf7..c2c`, `sqrtss` else call `0x144c0b370` at
  `0x141cb5c55`) to the state position after terrain adaption.
- `F = f[[0x1462bc808]+0x6f4]` (`0x141cb5ca2 F3 0F 59 8E F4 06 00 00`), the linear FOV factor = inner camera
  `C+0x6ec` = `tan(fov/2)/tan(0.375)` (written by camera update `0x141c7b8e6`; 0.375 at `0x14550d678` `00 00 C0 3E`;
  ANNO1800-CAMERA-MAP.md §50.1-50.2; BADV `C = BADV+8`).
- `f2 = clamp( (max(1, d - 0.5*v18) * F - near) / (far - near), 0, 1 )` (`0x141cb5c63..0x141cb5cc5`:
  `xmm6 *= 0.5` (`0x14550d700` `00 00 00 3F`), `0x141cb5c7c F3 0F 5C C6 subss xmm0,xmm6`, `0x141cb5c99 F3 0F 5F C8
  maxss xmm1,xmm0`, `0x141cb5ca2` ×F, `0x141cb5caa F3 41 0F 5C CB subss xmm1,xmm11`,
  `0x141cb5cb5 F3 41 0F 5E C9 divss xmm1,xmm9`, `0x141cb5cc0 F3 44 0F 5F C1 maxss xmm8,xmm1` with 0,
  `0x141cb5cc5 F3 44 0F 5D C7 minss xmm8,xmm7` with 1).

**What is done with `f2`**:

- `f2 <= 1e-6` (`0x141cb5cca 44 0F 2F 05 52 77 85 03` -> `0x14550d424` `BD 37 86 35`; `jbe 0x141cb5d16`): no change,
  return 1.
- `f2 == 1` (`0x141cb5cd4 44 0F 2E C7 / 7A 0B / 75 09`; `0x141cb5cdc 41 C6 04 24 00` `mov byte [r12],0`, `xor al,al`):
  the instance is hidden (caller `0x141cb49d0` sets `node+0x54 = 0` and hides it).
- else the alpha byte of `state+0x24` (bits 24..31) is replaced by `trunc(float(alpha) * (1 - f2)^2)`:
  `0x141cb5ce5 8B 53 24` (`edx = state+0x24`), `and edx,0FFFFFFh`, `shr eax,18h`, `0x141cb5cf8 F3 0F 59 FF`
  (`(1-f2)^2`), `0x141cb5d07 F3 0F 2C C0` (`cvttss2si`), `0x141cb5d0b..d13` (`movzx ecx,al; shl ecx,18h; or ecx,edx;
  mov [rbx+24h],ecx`).
- Order with the rest of the alpha: the transformers (COLOR_TRANSFORM etc.) ran first, then this fade multiplies the
  state alpha; back in `0x141cb49d0` the 1200/1500 ms window fade multiplies the same byte (`0x141cb4b96..0x141cb4bbb`),
  the state is copied to `node+0x5c..+0x9b` (`0x141cb4d59..0x141cb4d7b`, so `node+0x80 = state+0x24`), and on the GPU
  `0x141d985a0` multiplies it by cfg `Color`/`Alpha` (above) into `cParticlePerConfig.ParticleColor`. No shader
  distance fade exists in 1800 `particle.fx` or `functions_particle.fxh` (`distanceFade` is 117's
  `particle_bindless.fx` shader constant only; `app/particle_scene.py` reads it for 117 alone).

### 5. Shipped reach and activation (PROVEN counts)

- `AdaptTerrainHeight` on 1800 PARTICLE entries: 1,074 ones, 4,727 zeros (ground-water-and-placement.md §B1); tag
  absent keeps 0. The runtime step runs only for an active instance (gate §2) and only when the session has a terrain
  and `state+0x30` bit 24 is clear (no shipped file sets that bit; terrain_adapt.py docstring).
- `DelayFadeOut` 1: 655 entries (5,783 tag uses in 1,358 CFGs). It doubles `v18`, so for e.g. `v18=2` at s2=`(2-1)/10`
  the near/far thresholds grow; it does not change `AlwaysVisible`, the object bit, the wave skip or the forced-LOD
  skip.
- `AlwaysVisible` 1: 593 `.cfg` uses; object `RenderPropertyFlags` bit 25: 641 of 7,927 CFGs; WaveParticle: 11 `.rdp`s,
  141 CFGs; forced mesh level >= 0 only when set by command `0xa`/`0x141c40ce0` (normal -1).

### 6. Differences from Anno 117 (each proven in its own exe/shader)

| | Anno 1800 | Anno 117 (§97.4/§97.5, job 106) |
|---|---|---|
| fade code | inline in runtime `0x141cb5920`, called from node update `0x141cb49d0` (slot `+0x58`, vtable `0x1451edea0`) | separate `0x1424c67e0`, called from `0x1424c65b0` at `0x1424c669f` |
| size | `(2*max Extents + MaxScale) * state scale (+0x1c)`, ×2 if DelayFadeOut | largest scale × (2×half extents + MaxScale) × cfg `Alpha`, ×3 if DelayFadeOut and manager `+0x4eb`, ×0.5 if refractive-only box `+0x10` |
| thresholds | `near = 28..0.81*OVD`, `far = 52..0.96*OVD` blended by `s2=clamp((v18-1)/10,0,1)^2`; `F = view+0x6f4 = tan(fov/2)/tan(0.375)`; 3D distance | outer ground ramp 120..200 m (0.6×200..200) skipped by `VolumeBlended`; inner `0.1*OVD*0.85 .. 0.1*OVD` via manager `+0x4d0=0.1,+0x4d4=0.85,+0x4d8=200`; view `+0x694`; `VolumeBlended` field exists only in 117 |
| manager switches | none | `+0x4e8`, `+0x4ea` (AlwaysVisible), `+0x4eb` (DelayFadeOut gate), `+0x4ec` |
| DelayFadeOut | `+0xd7`, **×2**, unconditional when byte is 1 | `+0xff`, **×3**, only if `manager+0x4eb != 0` |
| WaveParticle | skip when ocean active AND any material record byte 0 = 1 (`0x141edec70`) | `0x142633f90` asks the material WaveParticle bit; effect keeps alpha |
| aligned alpha rule | `(1-f2)^2`, drop at f2=1, skip below 1e-6 | same `(1-f2)^2` (record+0x2c >>24), drop at f2=1 |
| terrain | CFG `AdaptTerrainHeight` `+0xd6` only, CPU query `0x141dccf90` in `0x141cb5920`; no `.rdp` tag, no shader terrain code | CFG flag (job 106) **plus** `.rdp` `TerrainAdapt` (reader `0x14262f690`, 22 uses / 9 ones) -> `PCF_TERRAIN_ADAPT` -> `particle_bindless.fx:863-868` height-map sample per particle vertex |

### 7. Viewer status (read-only, 2026-12-27)

- **Terrain, 1800 CFG flag:** already applied on the viewer's flat ground in both stacks.
  `app/terrain_adapt.py`: `ADAPTING_OWNERS["1800"]` includes `PARTICLE`; `stand()` sets
  `y = terrain.height + world[13] - parent_world[13]`, reached through `package_glb.stood` (line 563) from
  `scene_markers.add_particles` (line 588, owner `"PARTICLE"`). Rust: `rust/files/src/parts.rs` `File::effects`
  (line 1276) calls `self.stood(entry, Kind::Prop, here)`, whose 1800 branch (line 1090) sets
  `place.position[1] = ground.height + place.position[1] - parent.position[1]`. Measured on all 3,356 CFGs with Files
  or the tag: 93 entries move, 65 of them PARTICLE (monument_04_03 fires down 0.345 m; ground-water §B1).
  **Gap:** the real height map/slopes (`0x141dccf90` at the entry's x,z) are not sampled; the viewer ground is flat at
  the picked height, and `state+0x30 & 0x1000000` is not modelled (set by no shipped file). For 1800 there is nothing
  else to build for particles: no `.rdp` material tag and no shader sampling exist.
- **DelayFadeOut / distance fade, 1800:** **not implemented anywhere in the viewer.** `DelayFadeOut` has 0
  occurrences in `app/` and `rust/`. `app/particle_playback.py`! `_entry_fields` reads `TimeScale`, `Color`, `Alpha`,
  `WindImpact`, `SoftParticlesEnabled`, `EarlyPass`, `ReceiveShadows`, `UseDepthBias`, `UseVeryHighDepthBias`,
  `EmissiveIntensity`, `BypassExposure`, `IsEmitterBound` (default 1 for 1800), `DarkenAtNight` (default 1), transforms
  and `SubImageSize`; it does not read `DelayFadeOut` or `AlwaysVisible`. Rust `files/src/emitter.rs` `Look::read` has
  the same fields and neither flag. The only fades in the viewer are: 117's shader `distanceFade` (`app/particle_scene.py`
  `_FADE`/`distance_share`; Rust `files/src/particle_rules.rs` `ParticleRules::fade` from `particle_bindless.fx`,
  used in `render/src/particles.rs` `left_at`), and the object least-size fade (`Tiny::thins`/`Smoke::thins`, a
  different rule). So at present 1800 smoke and fire keep full alpha and stay drawn at every distance; `DelayFadeOut`
  does nothing; the four skip gates (object bit 25, `AlwaysVisible`, WaveParticle with ocean, forced mesh level) are
  absent; the viewer's own camera FOV (45° in `gl_viewer`) is used instead of `view+0x6f4`.
  To build it, the per-emitter calculation is exactly §4 using the viewer's camera distance and FOV factor, applied to
  the emitter's tint alpha (which already contains cfg `Alpha` and COLOR_TRANSFORM) before the drop test.

### 8. Corrections and re-checked stale items (job 10)

- **Line "Smoke in the scene" (2026-12-24):** "following the terrain height (3,517 and 1,074)" — the counts are
  117 PARTICLE 3,517/9,206 and 1800 PARTICLE 1,074/4,727 (ground-water-and-placement.md §B1); the 1800 CFG flag has
  been applied on flat ground by Python since 2026-12-26. The remaining terrain gap is 117's `.rdp` material
  `TerrainAdapt` (rats; 117-only), not 1800's CFG flag.
- **Same line:** "fading out with distance (DelayFadeOut only triples the size it goes by: 117 0x1424c5690)" — the
  old 117 address is stale (installed 117 fade `0x1424c67e0`, DelayFadeOut ×3 at `0x1424c69ce`, §97.4); 1800 is a
  second, different implementation in `0x141cb5920`, ×2 at `0x141cb5b97..0x141cb5ba7`. `docs/shared/engine/game-data-scan.md:579`
  repeats the stale 117 address; 1800's factor is ×2.
- **ANNO1800-OPTIMIZATION-MAP.md table row "Particles | no tags for it in the exe ... NOT PRESENT":** true only for
  the `WorstLoD` tags; 1800 has a full built-in particle distance/size fade in `0x141cb5920` (no tag except
  `DelayFadeOut`/`AlwaysVisible`).
- **Line 374 `TerrainAdapt`:** 117-only; current count 22 uses in 8 `.rdp` files (13 zeros, 9 ones).
- **Re-checked, still current in the installed exe:** CParticleRenderer vtable `0x1451fcae8` (20 slots, ctor
  `0x141d95f80`); soft-edge flag read `0x141d994ab` (`0F B6 83 D1 00 00 00` doc+0xd1), wind `0x141d99188`,
  ReceiveShadows gate `0x141cb7150` (`41 80 BE D0 00 00 00 00`), `FillParticleStructuredBuffers` `0x141d985a0`,
  line segment constant `0x1451fc5b0` = `10 00 00 00` (16) loaded at `0x141d9708a` (`4C 8D 0D ...`), unbound
  emitter places `0x141cb52f0`/`0x141cb5d40`, dead-line bakes `0x141edb4b0`/`0x141edbe70`. Nothing in the five
  2026-12-24 items was found stale in the exe; only the two remaining items are now decoded.

### 8b. Which of it our viewer does not follow (materials helper, 2026-12-27: job 10 read, all 307 `.rdp` and the PARTICLE entries of all `.cfg` counted; the exe was not read again)

- **Terrain height: nothing to see.** The entries follow the ground on our flat floor already (`parts.rs`, `stood`); only a landscape with slopes would show more.
- **Thinning out with the distance: MISSING, and seen.** 5,842 entries name a shipped effect. Whole at every distance: 590 say `AlwaysVisible`, 256 are in objects with bit 25, 344 have a
  `WaveParticle` (only while the sea is active). The other 4,758, in 1,227 `.cfg`, thin out. With `ObjectViewDistance` 600, the viewer's angle of 45 degrees and the entry's own scale (that of
  what holds it is not counted) they begin at 27 to 508 m (half of them by 54 m) and are gone at 49 to 593 m (half by 80 m). Gone at 100 m: 2,724; at 200 m: 3,386. Ours are as dense there as
  near by. Examples: the bubbles of the steelworks `heavy_02` begin at 27 m and are gone at 50 m; a chimney of size 6 at 140 and 178 m.
- **`DelayFadeOut`:** 489 of those entries, in 125 `.cfg`. They stay longer: gone at 554 m instead of 197 m (medians). It has nothing to do with the end of an effect in time.
- WRITTEN, not built and not looked at yet: `effect_afar_1800.rs` (numbers read from the exe; wanted whole in the shows). `effect_size.rs` is another rule (what is too small on the screen).
- The scale state+0x1c: the whole state goes to +0x5c of the node (0x141cb4d60), so it is its +0x78, the one number that the particles are drawn larger by. Ours takes the scale that it draws them
  with. UNKNOWN only which axis the game takes where the three are not alike.
- The scale of what holds an entry is in the rule: 0x141cb5b92 multiplies by state+0x1c, and an object that hangs on another gets its own times that of its holder there (0x141ca77dc, where bit 0 of
  +0x64 of the link is set). Ours takes the scale of the whole place; tests: `what_its_place_makes_larger_counts_so`, `the_scale_of_a_holder_makes_its_effects_larger` (a brazier held 3.5 times larger).
  Which file entries go through that link was not traced; the size that counts and the size that is drawn are one number in any case.
- While a show plays, all effects stay whole in both games. That is ours: `picture.rs` asks for all, the rules know nothing of shows.
- Bit 25 of an outer file holds for all files in it (ANNO1800-OPTIMIZATION-MAP.md); a bit that only an inner file has is not followed.

### 8c. How an effect of 1800 ends when it is switched off (materials helper, 2026-12-27, read in the exe)

- The marks of the `.rdp` box: `Looped` +0xc, `DoSort` +0xd, `Invincible` +0xe (reader 0x141edac80, at 0x141edaf39, 0x141edaf8a, 0x141edafa1). On or off is +0x50 of the node, the time of the
  change +0x54 (0x141cb4a5e to 0x141cb4b0f).
- PROVEN, without `Invincible` (289 of 307 files): after it is switched off it is drawn on for one whole run, `FrameCount` x `FrameTime` x `TimeScale` x +0x4c **[Job 191, confirmed behaviour 2026-12-29, address clarified: draw cutoff is `0x141cb5920` `0x141cb59b3..c0` -> `0x141cb5cdc`; `0x141cb4be1` is the non-Invincible timer comiss/jbe in `0x141cb49d0` clearing node+0x54 at `0x141cb4be3`; see "Job 191".]**
  (0x141cb4be1). What is born in that time gets no mark of being alive (0x141cb5499, 0x141cb5659). So nothing new comes and what is in the air ends its way. It does not fade.
- PROVEN, with `Invincible` (18 files, 52 entries): its alpha goes down over 1,200 ms, and up over 1,200 ms when it is switched on, that only if it is `Looped` (0x141cb4a97 to 0x141cb4bbb).
- OURS: built 2026-12-27 for v0.0.12 (`files/src/effect_run.rs`: `Run::at`, `Habits`, marks for each frame of the run). Before, `Run::since` cut the puffs of a sequence off in the air.
  Seen in 4K pictures 2026-12-27 (before and after): the steam of `railway_steampunk_01.cfg` (sequence 2000, speed 3) blows to its end; one run of it is 171 x 33.33 ms x 0.4 = 2,280 ms, just the
  time that the sequence has it on (0 to 2280), and it takes 0.76 s because +0x4c is 1 / speed (0x141cb48bc). Before, it stopped after a third. The dust of `agriculture_vehicle_01bis.cfg` (off at 1.69 s) thins out
  and is gone at 3.6 s. The foam of `sunken_treasures_diving_spot_01.cfg` loops, so it goes on by the time of its object and does not begin anew (0x141cb48d1).
- NOT TRACED: who sets +0x40 (whether the end of a window of a sequence is that switch), what the shader does with the marks of being alive, and all of it in Anno 117. **[Job 191, partly answered 2026-12-29: +0x40 count set by `0x141cc10d0` (`0x141cc11f8`), `0x141cc7980` (`0x141cc7a9e`), ON inc `0x141dbc2d8`, OFF dec `0x141dbc57c`, pause dec `0x141dbc439`, resume inc `0x141dbc480`; shader alive consumer & 117 UNKNOWN; see "Job 191".]** To be proven before it is built.

### 9. Residual UNKNOWNs

- What triggers `CEngineSettings+0x84 >= 0` (the forced mesh level; command `0xa` handler `0x141c46150`, writer
  `0x141c465be`, and `0x141c40f13` from `[rdi+0x3f8]`; caller/meaning not decoded; default -1).
- The exact writer path of `state+0x1c` (scalar scale) when a non-uniform transformer scale reaches a PARTICLE node;
  for shipped uniform scales the field is proven as the shared state scale (ANNO1800-ANIMATION-MAP.md).
- `state` origin for a PARTICLE node folded in an object is INFERRED to be render object `+0x78` (WATER-ENGINE-MAP
  §9.3); the fade's inputs as passed in `rdx` are proven regardless.
- `0x141cb5920` also contains the special colour path `0x141cb5a35..0x141cb5a5c` (`state+0x24 = 0xff64ff64` when
  `state+0x30` bit 30 and `CRenderEngine+0x310` bit 21 are set); its purpose was not part of this job.
- The real terrain query's plane/island writer remains per job 38; the viewer has no height-map query yet (flat ground
  only).
- 117 numbers above are taken from the already-proven §97.4/§97.5/job 106 notes and the shipped 117 shader; 117's
  code was not re-decoded here.

## 1800 particle instance runtime (CFG node type 5): pool, age, terrain and fade (job 11, 2026-12-27, installed exe + shipped data)

Anno 1800 only; every address below is the installed `Anno1800.exe` and was re-read with `anno_research 1800 code/bytes/short/slots`.
The renderer-side terrain/DelayFadeOut block (`0x141cb5920`, inline) is job 10 above and is only referenced here, not repeated.
Terms: **config** = the `0x118`-byte `PARTICLE` entry (reader `0x141cb6070`); **node** (called "instance" in older water notes)
= the `0xE0`-byte CFG kind-5 record (vtable `0x1451edea0`) whose pool the engine allocates per `CConfigManager`; **state**
= the shared `0x40`-byte runtime block (`+0x00` xyz, `+0x0c` quaternion, `+0x1c` scale, `+0x24` packed ARGB, `+0x30`/`+0x38`
flags; ANNO1800-ANIMATION-MAP.md "Transform state"). No 117 code was read.

### 1. Config object (`0x118` B, vtable `0x1451ee3e8`) and reader `0x141cb6070` (PROVEN)

- Class: vtable `0x1451ee3e8` (13 slots). Size **0x118 (280)** from its destructor `0x141cff050`: `0x1443d619c(arg1, 280, ...)`
  (`0x141cff07c`); ctors `0x141cb5d90` (partial, `0x141f14630`) and `0x141cb5e50` (`0x141cff050`, `0x141f14630`); reset
  `0x141cb5ed0`. Slots: `+0x00` `0x141cff050` dtor, `+0x08` `0x140401930` kind getter (`mov eax,5`), `+0x18` `0x141cb5ff0`
  load `.rdp`+atlas, `+0x20` `0x141cb6270`, `+0x28` `0x141cb76f0` post-load fixup, `+0x30` `0x141cb6030`, `+0x38`
  `0x141cb6070` serializer (table `0x1451ee420`), `+0x60` `0x141cb6e90` size.
- Reset `0x141cb5ed0` defaults (bytes checked): `+0x88` doc ptr=0 (`0x141cb5f5f`), `+0xc8` byte=0, `+0xcc` TimeScale=1.0
  (`0x141cb5f6d C7 83 CC 00 00 00 00 00 80 3F`), `+0xd0..+0xd7` qword `0x01000000` (`0x141cb5f77 48 C7 83 D0 00 00 00
  00 00 00 01`: only `+0xd3` IsEmitterBound=1), `+0xd8..+0xd9` word `0x0100` (`0x141cb5f82`: AlwaysVisible 0,
  DarkenAtNight 1), `+0xdc` WindImpact=0, `+0xe0/+0xe4/+0xe8` Color=(1,1,1) (`0x141cb5f2d..5f56`), `+0xec` Alpha=1.0
  (`0x141cb5f91`), `+0xf0` TextureAtlas empty, `+0x90..+0xc0` zero (`0x141cb5fc2..fdc`).
- Reader `0x141cb6070` (497 B; base `0x141c96fc0`, `ConfigType`; table `0x1451ee420`):

| field | offset | reader call site (bytes verified) |
|---|---|---|
| `Transformer` (vector) | `+0x18` | `0x141cb609e` `0x141c98090(rbx, rdx, "Transformer"@0x1451ef858, rbx+0x18)` |
| `CollisionShapes` | `+0x30` | `0x141cb60b4` `0x141c98090(..., "CollisionShapes"@0x1451ef810, rbx+0x30)` |
| `Name` | `+0x48` | `0x141cb60c7` `0x140077b40` (string) |
| `FileName` | `+0x68` | `0x141cb60da` `0x140077c70` (file; the `.rdp`) |
| `TimeScale` | `+0xcc` | `0x141cb60f0` `0x140090960` (float) |
| `WindImpact` | `+0xdc` | `0x141cb6106` `0x140090960` |
| `ReceiveShadows` | `+0xd0` | `0x141cb611f` `0x140077d90` (bool, r9d=0) |
| `SoftParticlesEnabled` | `+0xd1` | `0x141cb6138` |
| `EarlyPass` | `+0xd2` | `0x141cb6151` |
| `IsEmitterBound` | `+0xd3` | `0x141cb616a` |
| `UseDepthBias` | `+0xd4` | `0x141cb6183` |
| `UseVeryHighDepthBias` | `+0xd5` | `0x141cb619c` |
| `AdaptTerrainHeight` | `+0xd6` | `0x141cb61a1 4C 8D 83 D6 00 00 00` / `0x141cb61b5 E8 D6 1B 3C FE` (`0x140077d90`) |
| `DelayFadeOut` | `+0xd7` | `0x141cb61ba 4C 8D 83 D7 00 00 00` / `0x141cb61ce E8 BD 1B 3C FE` |
| `AlwaysVisible` | `+0xd8` | `0x141cb61d3` / `0x141cb61e7` |
| `DarkenAtNight` | `+0xd9` | `0x141cb61ec` / `0x141cb6200` |
| `Color` | `+0xe0` (3 floats) | `0x141cb6216` `0x141c240f0(..., "Color"@0x14511f2f0, rbx+0xe0)` |
| `Alpha` | `+0xec` | `0x141cb622c` `0x140090960` |
| `TextureAtlas` | `+0xf0` | `0x141cb6242` `0x140077c70` |

- **Load (`+0x18`, `0x141cb5ff0`, 58 B):** `0x141cb5ffd mov rcx,[0x1462bc768]` (pooled loader `0x141e7fa10`, 0xf0-byte objects),
  `rdx=config+0x68`, `r8b=1`, `call 0x141e7fa10` at `0x141cb600a`, result stored at `0x141cb6016` (`+0x88` = `.rdp`
  document), then tail-jump `0x141cb7890(config, config+0xf0)` (`0x141cb6025 E9 66 18 00 00`) loads the atlas
  textures into `+0x100/+0x110`.
- **Post-load EarlyPass fixup (`+0x28`, `0x141cb76f0`):** only if `config+0xd2 != 0`: (a) if `+0xd1` SoftParticlesEnabled
  != 0 → `+0xd2 = 0` (`0x141cb7702 C6 81 D2 00 00 00 00`); (b) scans the doc's 0x40-byte draw records
  `doc+0xd8..+0xe0` (`sar r8,6`), tests `byte [rec+0x0d] & 4` (Refractive) at `0x141cb7730 F6 00 04` → `+0xd2 = 0`
  (`0x141cb7743`); (c) if `doc+0x0d` DoSort != 0 → `+0xd2 = 0` (`0x141cb7751`). An early-pass entry is thus demoted to
  the main list whenever it is soft, has a refractive record or is sorted.
- **Node attach (`node slot +0x48`, `0x141cb3cc0`, 196 B):** called from `0x141e58790` right after config `vt4` (`+0x20`
  `0x141cb6270` at `0x141e587ca`) answers true. It calls `0x141c9a6e0(node, arg2)` → `0x141c96990` copies the config's
  transformer pointer list (`config+0x18`) into `node+0x20` and calls each transformer's slot `+0x48`; then, if the doc
  is valid, `0x141cb5d40(node)` sets the history sentinel `node+0xc8` (`((config+0xd3&1 | doc+0x0e)!=0) - 2`, i.e. -1
  if bound or Invincible, -2 otherwise; `0x141cb3d56..42`), and when `config+0xd3 == 0` and `node+0xa0 == 0` allocates
  `16 × FrameCount` bytes (`0x141cb3d5c B8 10 00 00 00; mul rax,rdx` with `edx=doc+4`; `call 0x1443d6124`) into
  `node+0xa0` (`0x141cb3d77`). Node reset slot `+0x50` `0x141cb3d90` frees `+0xa0` and `+0xd0` and restores the ctor
  defaults.

### 2. Node record (`0xE0` B, vtable `0x1451edea0`) and its pool (PROVEN)

- Vtable `0x1451edea0` (26 slots): `+0x08` kind 5 `0x140401930`, `+0x38` `0x141cb3c50` (duration: 1200 ms if
  `Invincible` doc else `int(FrameCount·FrameTime·TimeScale·node+0x4c)`; requires doc valid else 0), `+0x48` attach
  `0x141cb3cc0`, `+0x50` reset `0x141cb3d90`, `+0x58` per-frame update `0x141cb49d0`, `+0x80` `0x141cb4f20` (effect box).
  Secondary table at `node+0x30` = `0x1451ede90` (slot 0 = render callback `0x141cb4de0`); at `node+0x38` = `0x1451edf78`
  (counter object, notify slot `+0x08` = `0x141cb5810`, `0x141cb3a9a..ac9`).
- Ctor `0x141cb3a60` (211 B, called by the pool) initializes:
  `+0x08` owner=0, `+0x10` config=0, `+0x18` flags byte=0, `+0x20` transformers=0, `+0x28` count=0, `+0x30` secondary
  vtable, `+0x38` counter vtable, **`+0x40` count byte = 0xFF** (`0x141cb3aa9 C6 41 40 FF`), `+0x48` spawn clock =
  `i[[0x1462bc7d0]+0x4d60]+0x34` (`0x141cb3adc..aed`), `+0x4c` time multiplier = 1.0 (`0x141cb3aff C7 42 4C 00 00 80 3F`),
  `+0x50` visible byte 0, `+0x54` qword 0, `+0x68..+0x77` identity quaternion (`+0x68` qword 0, `+0x70` 0, `+0x74` 1.0 at
  `0x141cb3ad5`), `+0xa0` history ptr 0, `+0xa8..+0xc7` 256-bit alive bitset zero, `+0xc8` = -2 (`0x141cb3b0d
  C7 82 C8 00 00 00 FE FF FF FF`), `+0xd0` sort list 0, `+0xd8` prev-active byte 0.
- **Pool:** embedded in `CConfigManager` (`[0x1462bc7e8]`) at `+0x3890`, vtable `0x145204770` (dtor `0x141f0fd90`, slot
  `+0x08` grow `0x141f143a0`, slot `+0x38` `0x141f14470`). `0x141f143a0`: block size **64 nodes** (`0x141f143ad
  48 C7 02 40 00 00 00`), allocation **0x3808 B** (`0x141f143bd B9 08 38 00 00; call 0x1443d6124`; header qword 64 at
  `0x141f143cc`), constructs 64 × 0xE0 with ctor `0x141cb3a60` and free-fn `0x141cb3b40` (`0x141f143d7 lea rax,[0x141cb3b40]`,
  `0x141f143e3 lea r9,[0x141cb3a60]`, `0x141f143ea BA E0 00 00 00`, `0x141f143ef 41 B8 40 00 00 00`, `call 0x1443d612c`),
  and pushes the block pointer into the pool's block vector `pool+0x08..+0x18`.
- **Creation:** `CConfigManager` factory `0x141e571b0` switches on the config kind (`edx` 0..30, jump table
  `0x1E58708`); **case 5** is `0x141e57507..0x141e575c5`: `lea r14,[rdi+3890h]`; if the pool's free vector
  `[r14+0x20..+0x28]` is empty it calls `[pool.vt+0x08]` (`0x141e57530 FF 50 08`, i.e. `0x141f143a0`) and pushes the 64
  returned node pointers (stride `0xE0`, `0x141e575b8 48 81 C6 E0 00 00 00`) into the free vector
  (`0x141e57590..b8`). Common tail `0x141e58634..4c`: pops the last pointer (`[r14+0x28]-8`) and writes
  `0x141e58648 4C 89 7B 08` (`node+0x08 = r15 = arg4`, the owner), `0x141e5864c 4C 89 63 10` (`node+0x10 = r12 = arg3`,
  the config). Callers: `0x141c96990` at `0x141e571b0` (via `0x141c9a6e0`), `0x141e58790` (config attach path). Release
  `0x141e58890` case 5 at `0x141e58c42` reads `[manager+0x3890]`, calls its vtable slot `+0x40` (`0x14004ee00`, stub)
  and touches `manager+0x38b0`; a push back to the free vector was not observed here → UNKNOWN.

### 3. Activation: sequence type-1 track element → node counter byte `+0x40` (PROVEN)

- **Setup `0x141cc10d0`:** every PARTICLE node counter `node+0x40` is set to `0xFF` (`0x141cc11ea..11f8`; models likewise
  at `0x141cc113b..1148`); then every SEQUENCE node calls `0x141cc7980`, which walks its tracks and for every type-1
  `TrackElement` (reader `0x141dbb790`/`0x141cc93d0`: `StartTime +0x08`, `EndTime +0x0c`, `ParticleID +0x10`) resolves the
  target node by id and writes its counter `0` (`0x141cc7a91..7a9e`). So a node no sequence names keeps `0xFF`
  (always active); any named node starts `0` (hidden). Sequence stop/reset `0x141cc09f0` repeats this (`0x141cc0b71`).
- **Running `0x141dbc1d0`** (event loop of sequence node clock `0x141dbb960`): when a type-1 element is active (branch
  `r1==1` at `0x141dbc26b`): resolves the node through `0x141cbfb90(layer, 5, ParticleID)` at `0x141dbc291`; stores the
  counter object pointer `node+0x38` in the event (`+0x30`, `0x141dbc29f`); if `node+0x40 == 0`, calls
  `0x141cb48b0(node, max(0, int(seqnode+0x3c local time) - element.StartTime), seqnode+0x2c speed)` at `0x141dbc2bd`; **[Job 191, confirmed 2026-12-29; see "Job 191".]**
  then if speed > 0 increments `node+0x40` (saturating at 255, `0x141dbc2d6..da`) and calls the counter notify slot
  `node+0x38` vt+8 (`0x141dbc2e0`); if speed <= 0 sets event flag bit 2 (`|4`, `0x141dbc2e7`) instead. On leaving the
  window, stop handler `0x141dbc550` (`0x141dbc361`, `0x141dbbbdc`) decrements `node+0x40` if non-zero and calls the
  notify (`0x141dbc57c..582`); at `0x141dbc40a..48b` (`0x141dbc3a0` type-1 branch) a speed change toggles the counter
  through flag bit 2. Result: **visible while at least one active type-1 element names the node (count > 0);
  0xFF = never named (always); overlapping elements stack.**
- `0x141cb48b0` (59 B, bytes checked): `xmm0 = 1.0 / xmm2` (0x14550d868 / sequence speed) stored `node+0x4c`
  (`0x141cb48bc F3 0F 5E C2`, `0x141cb48c0 F3 0F 11 41 4C`); if `doc+0x0c Looped == 0`: `node+0x48 = clock - edx`
  (`0x141cb48d3..e7`); for a looped doc the spawn clock is left as it was. (Corrects the older water note that only the
  timeline player writes `+0x4c`: this is the ordinary sequence event path of island objects too.)
- Counter notify `0x141cb5810` (258 B; object = `node+0x38`, so fields are `count=+0x08`, `spawn=+0x10`, `mul=+0x14`):
  if count == 0xFF it resets `node+0x4c = 1.0` (`0x141cb5827 C7 41 14 00 00 80 3F`); it computes `clock - spawn` and
  writes `1/(1/node+0x4c)` back (numerically the same value) and, when `doc+0x0c Looped == 0`, writes
  `node+0x48 = clock - elapsed` (the same spawn tick). Its only proven net effect is the 0xFF clamp of `+0x4c`.

### 4. Per-frame path from object draw to the particle renderer lists (PROVEN)

1. Object draw `0x141ca61d0` (table `0x1451eec30`) builds the 0x40-byte state (placement adjust `0x141ca40f0`, alpha
   cap `min(alpha, [arg1+0x21])` at `0x141ca6257`) and calls `0x141cbf770(file, &state, arg2)` at `0x141ca6500`.
2. Part walker `0x141cbf770` (703 B): models `0x141cc1f90` first (`0x141cbf786`); tiny-part gate (`state+0x38 &
   0x2000000` or high bit of `[0x1462d7748]+0x310` or bit0 of `[0x1462d7748]+0xe5` disables it; screen factor
   `v20 = 540/(sqrt(obj+0x68)·0.393626571)·state+0x1c`, constants `0x14550ded8`/`0x14550d68c`): per part size from
   `objcfg+0x98[v18]` vs `[0x1462bc5e8]+0xb8` → skip below, alpha ramp between 1× and 1.3× (`0x14550d8c8`); if
   `state+0x38 & 0x800` → `0x141cc55d0` screen test, 0 skips; copies the 0x40-byte state to the stack, calls
   the part's slot `+0x58` (vtable `0x1451edea0` slot 11 = **`0x141cb49d0`**) with `(node, &statecopy, arg3)` at
   `0x141cbf9d7 FF 50 58`; restores `state+0x24` alpha (`i[arg2+0x24]=v17`, `0x141cbf9da`; the tiny fade is per part).
   Sequence kind 10 is skipped (`0x141cbf8e7`).
3. Node update `0x141cb49d0` (1027 B):
   - Gate (bytes checked): `0x141cb49db F7 42 38 00 50 00 00` `test [rdx+0x38],0x5000`; `0x141cb49eb je fail`
     → **requires bit 12 or bit 14 of `state+0x38`**. `0x141cb49f1 F7 42 30 A0 00 0C 00` `test [rdx+0x30],0xC00A0`;
     `0x141cb49f8 jne fail` → requires all of bits 5,7,15,26,27 of `state+0x30` clear. **[Job 190, WRONG bits, 2026-12-29: `0xC00A0` is bits 5,7,18,19 (`0x20+0x80+0x40000+0x80000`); same mask in LIGHT update `0x141ca1e6e F7 C2 A0 00 0C 00`; writers of state+0x38 bits 12/14 and state+0x30 mask bits still UNKNOWN; see "Job 190".]** `0x141cb49fe..4a20`: config
     `[node+0x10]`, doc `[config+0x88]` non-null, `doc[+1] != 0`, `doc[+2] == 0`, else fail (return 0).
   - `0x141cb4a2e E8 ED 0E 00 00` calls **`0x141cb5920(node, state, &visible_byte)`** (the only direct caller).
     If `al == 0`: `node+0x54 = 0` (`0x141cb4a39 89 7B 54`). Visibility-change timer block `0x141cb4a3c..b0f`
     (see §6). `0x141cb4b12..1f`: if `node+0x50` visible == 0 and `node+0x54 == 0` → return 0 (not submitted).
   - Alpha block `0x141cb4b25..be6`: if doc valid and `node+0x54 != 0`: elapsed = `clock - node+0x54`; if
     `doc+0x0e Invincible != 0`: v2 = visible ? `min(elapsed/1200,1)` : `max(0, 1 - elapsed/1200)` (1200 =
     `0x14550df24`), if `elapsed/1200 > 1` → `node+0x54 = 0`, if v2 != 1 then `state+0x24` alpha = `trunc(alpha·v2)`
     (`0x141cb4bbb 89 4E 24`); if Invincible == 0: clears `node+0x54` only when `elapsed > period`
     (`FrameCount·FrameTime·TimeScale·node+0x4c`, `0x141cb4bc0..be3`), alpha unchanged.
   - Hook `0x141cb4be6 F6 46 3C 01`: if `state+0x3c & 1` → `0x141cc4740(node+8 owner, state, visible, 2)` at
     `0x141cb4bfe` (shared visibility fade: modes at entry+0x18, sqrt for mode 5 `0x1443fe4c0`, 0.4 at `0x14550d694`;
     changes `state+0x24` alpha).
   - If `state+0x27` (alpha) == 0 → return 0 (`0x141cb4c07 je fail`; node+0xd8 not updated). Else: age
     `0x141cb48f0(node, clock - node+0x48, 1)` at `0x141cb4c20` stored `node+0x58` (`0x141cb4c29`);
     if doc valid: `r = 0x141cb52f0(node, state)` at `0x141cb4c58`; `dil = 1` if it returned 1
     (`0x141cb4d4f 40 B7 01`); if `r == 1 && doc+0x0d DoSort != 0 && node+0xd0 == 0` builds the sort vector
     (§5); `node+0xd8 = dil` (`0x141cb4d52 40 88 BB D8 00 00 00`), copies state 0x40 B to `node+0x5c..+0x9b`
     (`0x141cb4d59..7b`, four `movups`), and if `dil != 0` pushes pointer **`node+0x30`** into the output vector
     `arg3` (`0x141cb4d80..b2`; grow via `0x141cf13a0`); returns `dil`.
4. Render callback `0x141cb4de0` (`node+0x30` slot 0; object = secondary vtable) receives `node+0x30` and routes the
   node into CParticleRenderer lists: doc valid required; `0x141edec70(doc)` true (ocean active and some record byte 0
   WaveParticle) → wave list `+0xc0` (`0x141cb4e5c..70`); then if `config+0xd2 EarlyPass != 0 || doc+0x0f != 0` →
   early list `+0xf0`, else main list `+0x120` (`0x141cb4e75..ab`); if `state+0x38 & 0x1000` (bit 12) → reflection
   list `+0x90` (`0x141cb4eb5..f7`). `doc+0x0f` is bit 4 of the `.rdp` header word (`0x141edad8b` `shr eax,4` -> `+0xf`;
   its meaning is UNKNOWN). Per-frame fill job `0x141d96c80` → `0x141d985a0` builds the three structured buffers (job 45/10).

### 5. Age, spawn, desync and emitter history (`0x141cb48f0`, `0x141cb52f0`) (PROVEN)

- **Age `0x141cb48f0`** (214 B, bytes verified): if doc null or `doc+1 == 0` or `doc+2 != 0` → 0. Else
  `t = float(elapsed) / (float(FrameCount[doc+4]) · FrameTime[doc+8] · TimeScale[config+0xcc] · node+0x4c)`
  (`0x141cb4939..56`, `0x141cb4951 mulss [rcx+4C]`, `0x141cb4956 divss`). If `doc+0x0c Looped != 0`: add
  `((node_address & 0xfff) % 37) · 0.0270270277` (`0x141cb495f 81 E1 FF 0F 00 00`, magic `0BACF914D` at
  `0x141cb4965`, `imul eax,eax,25h` at `0x141cb497a`, `mulss [0x14550d4f8]` at `0x141cb4986`, `addss`). If wrap arg
  (`r8b`, loaded `0x141cb48f8`) != 0 and `t > 1.0` (`0x14550d868`) and Looped: `t -= floorf(t)` (`0x144c0af48` at
  `0x141cb49a8`). Callers pass wrap=1 (`0x141cb4c14 41 B0 01`) for `node+0x58`, wrap=0 in `0x141cb52f0`
  (`0x141cb54f4/5528 xor r8d,r8d`).
- **Clock:** `i[[[0x1462bc7d0]+0x4d60]+0x34]` (same integer clock as sequences, ctor `0x141cb3adc..aed`; unit ms is
  INFERRED, consistent with `FrameTime` in ms in `.rdp`).
- **Spawn tick `node+0x48`:** set to clock by ctor `0x141cb3a60` and reset `0x141cb3d90`; set to
  `clock - (local time - element.StartTime)` by `0x141cb48b0` (`0x141dbc2bd`) for a non-looped doc when its type-1
  element starts; looped docs keep the clock they were created with (phase comes from the address desync above).
- **Emitter history `0x141cb52f0`** (1302 B; called only when alpha > 0 and doc valid):
  1. Gate: `config+0xd3 IsEmitterBound != 0` OR `node+0xa0 != 0`, else return 0 (`0x141cb5308..2e`).
  2. Yaw from the state quaternion (`state+0x0c..0x18`): `0x141cb5398..53ea` computes dot/quaternion terms;
     thresholds `0.449` (`0x141cb53d5 mulss [0x14550d6c4]`, negative `0x14550e128`); branch 1 `atan2(q.w,q.x)·-2`
     (`0x141cb53ed mulss [0x14550e200]` = -2), branch 2 `atan2·+2`, else `-atan2((2x·w - 2y·z), ...)`
     (`0x14499a608`); wrapped to [0, 2π) with fmod `0x144b9bb0c` and `6.28318548` (`0x14550dc44`), negatives +2π,
     2π→0 (`0x141cb544a..75`). This is the upright-only turn the shader uses for unbound emitters (no tilt).
  3. `v6` (byte `[rsp+0xD0]`, "simulate"): 1 if doc valid & `doc+0x0e Invincible != 0`, or `node+0x50` visible != 0;
     else 0 (`0x141cb5478..54ae`).
  4. Previous age `f6 = 0x141cb48f0(node, (node+0xc8 <= 0xfffffffd ? node+0xc8 : 0) - node+0x48, 0)` at
     `0x141cb54fa`; current age `f8 = 0x141cb48f0(node, clock - node+0x48, 0)` at `0x141cb5538`; if `f8 - f6 > 1.0`
     calls `0x141cb5d40(node)` (`0x141cb554d`). `0x141cb5d40` (75 B) sets `node+0xc8 = ((config+0xd3 & 1 | doc+0x0e) != 0)
     - 2` = **-1** (bound or Invincible) or **-2** (unbound, not Invincible).
  5. If `node+0xc8 <= 0xfffffffd` (a real previous clock): previous slot `r15 = clamp(int(frac(f6)·FC), 0, FC-1)`
     (`0x141cb54ae..551d`, FC=FrameCount), target slot `rax = clamp(int(frac(node+0x58)·FC), 0, FC-1)`
     (`0x141cb54ae..54de`), `r11 = (target - r15 + FC) % FC`. For `i = 1..r11`: `index = (r15+i) % FC`,
     `t = i/r11`; if **unbound** (`r12b = config+0xd3 == 0`): `history[index] = lerp(prev→cur)` for
     `xyz` and yaw (`0x141cb5672..6fd`, 16-byte stride at `node+0xa0`); alive = old bit(index) && v6 except last
     frame = v6 (`0x141cb5646 bt eax,ecx`, `0x141cb5650..66`, `cmove` at `0x141cb5710`); call
     `0x141cb5880(node, alive, index)` at `0x141cb5719`. If bound (`r12b != 0`) history is not written.
  6. If `node+0xc8 > 0xfffffffd` (sentinel) or no step: `0x141cb5732..57a1` loops all `FC` frames, writes the
     current state pos (`state+0x00/+0x04/+0x08`) and yaw into `history[index]` when unbound
     (`0x141cb5740..77a`), and calls `0x141cb5880` with bit value `(node+0xc8 == -1)` (`0x141cb5781..91`): sentinel
     -1 (bound or Invincible) sets **all alive bits 1**; sentinel -2 (unbound, not Invincible) clears them (starts
     empty). A bound emitter (`IsEmitterBound != 0`) never writes a history buffer (none is allocated); the shader
     uses the node world matrix for bound docs.
  7. `0x141cb5880` (bytes verified): bitset word address `node+0xa8 + 16·(index>>7) + 4·((index>>5)&3)`, bit
     `index & 31`; value != 0 ORs the bit, 0 ANDs the complement (`0x141cb58f0..5911`); bitset spans `node+0xa8..+0xc7`
     (256 bits). End: `node+0xc8 = clock` (`0x141cb57f2 89 8E C8 00 00 00`), returns 1.
- **Sort list `node+0xd0`** (node update `0x141cb4c65..d45`): only when doc `DoSort` (+0x0d) != 0 and `node+0xd0 == 0`:
  allocates a 24-byte vector (`0x1443d5968(0x18)`), fills `(doc+0xa0 + i, -1)` (8-byte pairs, second float `-1.0`
  `0x141cb4cf0 C7 44 24 5C 00 00 80 BF`) for `i in 0..(doc+0x90 - doc+0x88)/36` (`imul 0x0E38E38E38E38E39h`), so the
  sorted element count is the doc's vector of 36-byte records at `+0x88..+0x90`. Per-frame fill `0x141d96c80` calls
  `0x141cb3ed0(node, ...)` for DoSort nodes at `0x141d96d4c` before building buffers; the sort math there was not
  decoded further (UNKNOWN).

### 6. What the node update decides: visibility timer and fade interplay (PROVEN)

- `0x141cb5920` entry gate (`0x141cb593b..5960`): continue if `node+0x40 > 0` (counter), OR `node+0xd8 != 0`
  (submitted last frame), OR `node+0x54 != 0` (timer); else return 0 (`0x141cb5960 je 0x141cb5cdc`, writes
  `byte [r12] = 0` at `0x141cb5cdc`, returns al=0).
- Non-looped expiry `0x141cb5966..59c0`: **[Job 191, confirmed 2026-12-29: `0x141cb59be 3B C2 0F 87`; see "Job 191".]** if doc valid and `Looped (+0xc) == 0`: `elapsed = clock - node+0x48`; if
  `elapsed >u int(period)` (`0x141cb59b9 cvttss2si rdx,xmm0; 0x141cb59be cmp eax,edx; 0x141cb59c0 ja 0x141cb5cdc`) →
  return 0 (visible byte 0). Period is computed with the same `FrameCount·FrameTime·TimeScale·node+0x4c` as the age.
- Transformers / default colour / special colour `0x141cb59c6..5a63` are job 10 §2 (bytes re-checked): bit 31 of
  `state+0x30` cleared; `node+0x18 & 1` skips the transformer loop, otherwise bit 0 of `state+0x38` is cleared
  (`0x141cb59ea 83 63 38 FE`) before the transformers run; after the loop RGB is forced white unless bit 31 or bit 30
  of `state+0x30`, and `state+0x38 & 1` (set by a transformer) forces the pass result to 0 (`0x141cb5a65 F6 43 38 01;
  0x141cb5a69 41 0F 45 C6`). `node+0x18 & 2` + `[[0x1462d7748]+0x310] >> 21 & 1` sets `state+0x24 = 0xff64ff64` and
  bit 31 (`0x141cb5a35..5c`).
- Visibility out: `0x141cb5a65..5a7f`: **[Job 191, confirmed 2026-12-29; see "Job 191".]** `r14b = (node+0x40 > 0) ? (transformers_ok && !(state+0x38 & 1) ? 1 : 0) : 0`,
  stored `byte [r12]` (`0x141cb5a7f 45 88 34 24`); then if `node+0xd8 != 0 || r14b != 0` continue to terrain/fade
  (`0x141cb5a83..8e`), else return 0 (`0x141cb5ce1`).
- Terrain + DelayFadeOut block `0x141cb5a8e..5d13` = job 10 §3 and §4 (config `+0xd6`/`+0xd7`/`+0xd8`, gate `+0xd6`,
  `session [0x1462bc740]+8` terrain `+0x80`, `state+0x30 & 0x1000000 == 0`, query `0x141dccf90` at `0x141cb5ac9`,
  `y = H - y_in + y_after`, skip gates object bit 25 / AlwaysVisible / `0x141edec70` / settings+0x84, `v18` doubled by
  DelayFadeOut, `(1-f2)^2` alpha, hide at f2 == 1 with `[r12] = 0`, al = 0). It runs **only after** visibility out and
  **before** the alpha timer/age/state copy; its outputs reach the GPU through `node+0x04`-side copy at
  `node+0x5c..+0x9b` (`node+0x80` = `state+0x24`).
- Visibility-change timer `0x141cb49d0` `0x141cb4a5b..b0f`: when `[rsp+58]` (new visible) differs from `node+0x50`,
  writes `node+0x50`; only if `0x141cb5920` returned 1: if doc valid and `doc+0x0e Invincible != 0`: if visible != 0
  and `Looped == 0` → `node+0x54 = 0` (`0x141cb4aa3`); else `clock = session clock`, if `node+0x54 == 0` stores
  `node+0x54 = clock` (`0x141cb4ab8 je 0x141cb4b0f`); else `elapsed/1200`; visible branch
  `node+0x54 = clock - trunc(max(0, 1 - elapsed/1200)·1500)` (`0x141cb4adc mulss [0x14550df38]`), invisible branch
  `node+0x54 = clock - trunc((1 - min(elapsed/1200, 1))·1200)` (`0x141cb4af8 mulss xmm5`). For non-Invincible docs
  the whole block jumps to `0x141cb4b05` and stores `node+0x54 = clock`. Thus the 1200/1500 ms alpha fade-in/out is
  **only for Invincible documents**; non-invincible looped effects hidden by counter=0 keep being submitted (with
  `v6 = 0` so `0x141cb52f0` clears all alive bits → GPU draws no particle) **[Job 191, WRONG, 2026-12-29: `0x141cb52f0` sets only newly crossed frames alive=`oldbit&&v6` (last=`v6`) (`0x141cb5659..5666`, call `0x141cb5880` at `0x141cb5719`); old bits remain, particles in air finish; submission stops when visible=0 && timer=0 (`0x141cb4b1f`), timer set `0x141cb4b0f` and cleared `0x141cb4be3` after elapsed>period; see "Job 191".]** until `elapsed > period` clears
  `node+0x54`, and non-looped ones expire by the `0x141cb5920` check above.

### 7. Bone links (`BONELINK_TRANSFORM`), order with terrain (PROVEN)

- Transformer slot 26 (`+0xD0`) = `0x141c907f0` (table `0x1451efc88`; reader `0x141c909d0` → protected
  `0x14f914ad0`): conditions `0x141cca420` against `state+0x34`; requires runtime `+0x10` config and `+0x20` host model;
  joint pose `0x141cac750(model, cfg SkeletonID +0x24, cfg BoneID +0x28, &out, 0)` at `0x141c90844`; on success copies
  bone position to `state+0x00/+0x04/+0x08` and quaternion to `state+0x0c..+0x18` (`0x141c9086f..7b`, scale is never
  copied), ORs low 15 bits of runtime `+0x1c` with `0x7fff`; on failure calls `0x141cca4a0(runtime, 0, state)` and
  returns its result (link-fail linger; viewer drops the entry at once).
- Order inside `0x141cb5920`: state x,y,z saved to `[rsp+20..28]` before the transformer list (`0x141cb59cc F2 0F 10 03`,
  `0x141cb59d4 8B 43 08`, `0x141cb59de..e4`); BONELINK runs as one of the transformers (`0x141cb5a00..10 call
  [rax+0D0h]`); terrain then uses post-transformer x,z and `y = H(x_after,z_after) - y_in + y_after`
  (`0x141cb5ace..ad9`) where `y_in` is the pre-transformer y. A joint-hung particle with `AdaptTerrainHeight` therefore
  stands at ground height at the **joint's** x,z with the joint's height above the placement kept; the viewer leaves
  joint-hung entries unadapted (`stood` returns early when `here.joint(entry)` is set).

### 8. Wind at node level (PROVEN)

- Not in `0x141cb49d0`; computed per visible node in `FillParticleStructuredBuffers` `0x141d985a0` for the 128-byte
  `cParticlePerConfig` row `r9` (`+0x78` ParticleWindImpactPerFrame): `0x141d99188..dd` (bytes checked):
  `rdx=config`, `rcx=doc`, `r8d=FrameCount [rdi+4]`; `xmm1 = float(FrameCount)·FrameTime[doc+8]·TimeScale[config+0xcc]·
  node+0x4c` (`mulss [r15+4C]` at `0x141d991ab`), `divss xmm1, float(r8)` (`0x141d991b9`, FC cancels),
  `× WindImpact[config+0xdc]` (`0x141d991d1`), `× min([0x1462bc7c8]+0x28, 2.0)` (`0x141d991bd..c9`, 2.0 at
  `0x14550da48`), stored `[r9+0x78]` (`0x141d991dd F3 41 0F 11 49 78`). Simplified:
  **WindImpactPerFrame = FrameTime(ms) · TimeScale · node+0x4c · WindImpact · min(wind strength, 2.0)**. The 1800
  shader multiplies it by its own constant (read by viewer `ParticleRules` `wind`). The same row carries
  `ParticleAge = node+0x58` (`0x141d98bf2`), `ParticleScale = node+0x78` (`0x141d99180`), `ParticleColor` from
  `node+0x80` × config Color/Alpha (`0x141d990e3..9917b`), emitter matrix from `node+0x5c..+0x77`, and 32-byte alive
  bits from `node+0xa8..+0xc7` (job 45; job 10 §4 alpha chain).

### 9. Shipped reach and stale notes corrected (job 11)

- Counts already proven in job 10 / "Smoke that stays behind": `AdaptTerrainHeight` 1,074 ones / 4,727 zeros;
  `DelayFadeOut` 655 ones / 5,128 zeros; `AlwaysVisible` 593 ones; `IsEmitterBound` 0 in 705 of 5,863 entries (every
  entry writes the tag). `Invincible` and `DoSort` are optional `.rdp` flags default 0 (`0x141edaede`).
- **Stale "Invincible has no consumer" (WATER-ENGINE-MAP old lines 6840/8006/8180):** consumers exist in the node
  update (`0x141cb4a93`, `0x141cb4b64`, 1200/1500 ms alpha fade and 1200 ms duration `0x141cb3c8c`), the history sender
  (`0x141cb548f`) and `0x141cb5d40` (-1 sentinel: alive bits start all 1).
- **Stale "only the timeline player writes node+0x4c" (WATER-ENGINE-MAP §9.1/§9.3):** `0x141cb48b0` is called by the
  ordinary sequence event loop `0x141dbc1d0` for type-1 particle track elements (`0x141dbc2bd`), so island objects
  playing such a sequence get `node+0x4c = 1/sequence speed` and their non-looped spawn tick back-dated.

### 10. Viewer status (read-only, 2026-12-27)

- **What matches at node level:** Rust `files/src/emitter.rs` `Look::read`/`Unsaid::read` and Python
  `particle_playback.py` `_entry_fields` read `TimeScale` (clamped 1 if <=0), `Color`×`Alpha`, `WindImpact`,
  `SoftParticlesEnabled`, `EarlyPass`, `ReceiveShadows`, `UseDepthBias`, `UseVeryHighDepthBias`, `EmissiveIntensity`,
  `BypassExposure`, `IsEmitterBound` (default 1 from `0x141cb5f77`), `DarkenAtNight` (default 1 from `0x141cb5f82`,
  Rust reads the reset bytes), `SubImageSize`. Looped desync `((ptr&0xfff)%37)/37` is emulated from the entry index
  (Rust `rules.out_of_step` read from `0x141cb495f`, Python `PHASE_STEPS`), not the heap address (irreproducible).
  Wind per frame is computed as `frame_time × TimeScale × WindImpact × min(strength, limit)` with the shader
  constant and 2.0 limit read from the exe (`smoke.rs` `how.wind`, `particle_scene.py` `wind_reach`).
  Unbound emitters: `trail_rules.rs` `Turn::read` reads the ±0.449 thresholds and multipliers from `0x141cb53d5`;
  `render/src/trail.rs` / `app/particle_trail.py` keep per-frame places+yaw, interpolate skipped frames, carry alive
  bits, and use the `-1` sentinel idea (`invincible`) for the first-frame fill.
- **Gaps / approximations for 1800 at the instance runtime:**
  1. **DelayFadeOut / distance fade / skip gates / 1200–1500 ms invincible fade:** absent in both stacks (job 10 §7):
     no `0x141cb5920` fade, no `AlwaysVisible`/object-bit25/WaveParticle/settings+0x84 gates, no `Invincible` alpha
     timer or duration-1200 path (`rdp.invincible` is used only for trails), no `state+0x30`/`state+0x38` entry
     gates (`0x5000` required, `0xC00A0` clear), no special `0xff64ff64` colour path, no `0x141cc4740` visibility-fade
     hook. The only distance fade is 117's `ParticleRules::fade` (`How::fade` is None for 1800).
  2. **Sequence counter semantics:** viewer uses per-sequence type-1 `Window`s and `Run::since` (Rust) / `effect_time`
     (Python); it does not model the node's `0xFF` default vs `0` setup, overlapping type-1 elements stacking,
     counter stop decrement, the `0x141cb48b0` spawn back-date / `node+0x4c = 1/speed` (sequence speed is applied
     once by dividing the window age by `clock.speed`; engine also divides the period by speed via `+0x4c`), or the
     speed<=0 flag-bit2 toggle of `0x141dbc3a0`.
  3. **Unbound start:** engine starts unbound **non-Invincible** emitters with alive bits cleared (empty) and fills
     skipped frames; Rust `smoke.rs` (`always = rdp.invincible || no TRAIL material`) and Python `particle_trail.py`
     give ordinary unbound sprites (LineType 0) full history at once ("as if its owner had always stood there"),
     which is a documented viewer simplification, not the engine rule.
  4. **Bone links + terrain:** viewer applies `AdaptTerrainHeight` only at load on flat/picked ground
     (`parts.rs` `stood`/`File::effects`, `app/terrain_adapt.py`/`package_glb.stood`/`scene_markers.add_particles`),
     skips joint-hung entries (`here.joint` early return), does not sample the real height map/slope (`0x141dccf90`),
     does not model `state+0x30 & 0x1000000`, and drops a failed BONELINK at once instead of `0x141cca4a0` linger.
  5. **Sorting (`DoSort`):** (built 2026-12-27, `files/src/particle_order.rs`, `handin34`; what stood here before:) viewer parses `DoSort` only; no `node+0xd0` sorted list (`0x141cb4c65..d43`) or
     `0x141cb3ed0` pre-fill reorder; no GPU wave sorting list (`cbParticleSortingIndices`).
  6. **Part tiny fade:** Rust `effect_size.rs`/`Smoke::thins` and Python duplicate the size fade at a fixed
     threshold (job 10/optimization map): not per-node on the state copy as `0x141cbf770` does (alpha restored after
     each part), and not disabled by the engine's three bypass flags.

### 11. Residual UNKNOWNs (job 11)

- Writers of `node+0x18` bits 0 (skip transformers) and 1 (special colour) — no writer found in the node ctor /
  update; likely set by the owner/object setup (not traced).
- Meaning of `doc+0x0f` (bit 4 of the `.rdp` header word stored by `0x141edad8b`) that diverts a node to the early
  list, and the `.rdp` header word's other bits.
- What writes `state+0x38` bits 12/14 (entry gate `0x5000`, bit 12 also reflection list), `state+0x38 & 0x800`
  (`0x141cc55d0` gate), `state+0x30` bits 5/7/15/26/27 (`0xC00A0` gate, bit 24 terrain exemption) **[Job 190, WRONG bit list, 2026-12-29: mask `0xC00A0` = bits 5,7,18,19 (not 15,26,27); "not found" writer status confirmed 2026-12-29; see "Job 190".]** and `state+0x3c`
  bit 0 (`0x141cc4740` hook) on particle objects; and the full mode table of `0x141cc4740`.
- The 36-byte records at `doc+0x88..+0x90` and the sorting algorithm in `0x141cb3ed0` (DoSort path).
- Release path of a kind-5 node back to the pool free list (`0x141e58890` case 5 `0x141e58c42` only touches pool
  slot +0x40 stub and `manager+0x38b0`); caller of reset slot `+0x50` `0x141cb3d90`.
- What `0x141cb5810`'s reciprocal round-trip is for (decompiled bytes give a numeric no-op; only the 0xFF clamp of
  `node+0x4c` is a proven net effect).
- Unit of the shared clock `[[0x1462bc7d0]+0x4d60]+0x34` is INFERRED ms (consistent with `.rdp` FrameTime).
- Viewer: no 1800 CParticleRenderer pass implemented in Rust (`render/src/particles.rs` has no pass 9 wave list and
  no `0x141cb5920` fade); Python quad path is the approximated one (job 10 §7).

## 1800 CParticleManager: the `.rdp` effect cache (job 37, 2026-12-27, installed exe + shipped data)

Anno 1800 only; every address was re-found and its bytes checked in the installed `Anno1800.exe`. The job line says
effects load and play, normal maps and pictures in full size work since 2026-12-24; this section decodes the engine's
path-keyed effect cache behind that and states what the viewer still does not follow.

### 37.1 Manager, vtables and cache fields (PROVEN)

- **Creation.** The common render-engine factory `0x141c3dd70` case **12** (`0x141c3e128`) allocates `0x118` B
  (`0x141c3e12d call 0x1443d5968`) and calls **`0x141e7f150`** at `0x141c3e139` (ctor string `"CParticleManager"` at
  `0x14520b660`). Ctor stores global **`[0x1462bc768]`** at `0x141e7f346` (`48 89 3d 1b d4 43 04`).
- **Vtables.** Primary **`0x145207558`** (24 slots, bytes verified; dtor `0x141e7f390`→`0x141e7f3d0` slot 0); secondary
  base at object `+8` `0x145207620`; resource-listener subobject at `+0x48` vtable **`0x145207528`** (12 slots);
  embedded block-pool subobject at **`+0x70`** vtable **`0x145205480`** (17 slots; slot 1 at vtable `+8` =
  `0x141f1c430`, slot 8 at `+0x40` = `0x14004ee00` pure stub).
- **Fields built by the ctor.**

  | offset | content (PROVEN from ctor/use) |
  |---|---|
  | `+0x30` | 72-B sentinel list (links self) |
  | `+0x40` | zero dword |
  | `+0x48` | resource-listener subobject (`0x145207528`); base handler `0x1400783d0` called first on load completion |
  | `+0x70` | block-pool subobject (`0x145205480`): `+0x78/+0x80/+0x88` block-pointer vector, `+0x90` begins the free list |
  | `+0x90/+0x98/+0xa0` | free vector of `0xf0`-B effect records (begin/end/cap) |
  | `+0xa8/+0xb0` | **path→record map** (72-B sentinel at `+0xa8`, count at `+0xb0`); node `0x48` B: tree links/colour, wstring key at `+0x20`, record pointer value at `+0x40` |
  | `+0xb8/+0xc0/+0xc8` | deferred request vector, entries `0x28` B = wstring path (`0x20` B) + record pointer (`+0x20`) |
  | `+0xd0/+0xd8` | **pending-GPU map** (40-B sentinel at `+0xd0`, count at `+0xd8`); node `0x28` B, key and value both the record pointer (`+0x20`) |
  | `+0xe0` | 32-B heap object, vtable `0x1452031d0` (role UNKNOWN) |
  | `+0x100` | second 72-B sentinel (role UNKNOWN; untouched by the cache path) |
  | `+0x110` | byte "one request was already started in this service period" (see 37.3) |

### 37.2 The `0xf0`-B effect record and its pool (PROVEN)

- **Pool refill `0x141f1c430`** (called through pool vtable `0x145205480` slot 1, `call [rax+8]`): writes count 64
  (`q[arg2]=40h`), allocates `0x3c08` = `8 + 64 × 0xf0` at `0x141f1c44d..452`, stores `0x40` at the block header,
  constructs the 64 elements by `0x1443d612c(block+8, 0xf0, 0x40)` with r9 = **`0x141eda8a0`** passed through
  `[0x144eca7f8]` → `0x144c0bbe0` (`ff e0 jmp rax`), pushes each element pointer `block+8+i*0xf0` into the free vector
  `manager+0x90..+0xa0`. The cache pops the last pointer (`0x141e7ff94`). The pool's `+0x40` slot is a pure stub.
- **Record ctor `0x141eda8a0`** initializes the object: zeroes the four vectors at `+0x58/+0x60/+0x68`,
  `+0x70/+0x78/+0x80`, `+0x88/+0x90/+0x98`, `+0xd8/+0xe0/+0xe8`; clears `+0x30`, `+0x38`, `+0xa8..+0xd0`, header bytes
  `+0x40..+0x47`, word `+0` and byte `+2`; writes `q[+4]=0` (FrameCount/FrameTime), `i[+0xc]=0`, `i[+0x10]=0x1f`,
  `i[+0x1c]=0`, `d[+0x20]=1,d[+0x24]=1` (Extents default 1), `i[+0x28]=0x1f`, `i[+0xa0]=-1`.
- **Ready bytes in the record.** `+0` = parse completed (set 1 by load completion word `0x0101`, cleared by reset);
  `+1` = marked ready/second state (set to 1 by load completion, by `0x141e7fa10`'s immediate branch, and by the
  pending scan once GPU resources are ready); `+2` = parse failure (`!parseOk`). Ctor/reset leave all three zero.
- **Reset `0x141eda9d0`** is a jump to **`0x14f9c6610`** (`e9 3b bc ae 0d`). It releases GPU resources `+0x30`,
  `+0x38` and `+0xa8..+0xd0` through `0x141c431f0`; loops the material vector `+0x58..+0x60` (stride `0x68` B):
  material `+0x18` through `0x141e80c80` and `+0x20/+0x28/+0x38/+0x40/+0x48` pushed into texture-manager release queue
  `[0x1462bc750]+0x480` then zeroed; clears vectors `+0x70..+0x80`, `+0x88..+0x98`, `+0xd8..+0xe8` and materials
  `+0x58..+0x60`; sets `+0xa0=-1`, word `+0=0`, byte `+2=0`. `+0x30` is the texture created from `TexturePath` by
  `0x141edc370` (`0x141edc486` call → store `0x141edc48b`); `+0x38` is the `NormalMapPath` texture (`0x141edc424`
  reads it; `0x141ede03d` creates it via `0x141ebc9f0`, store `0x141ede042`). The `+0xd8..+0xe0` vector holds the
  0x40-B draw records (`0x141edec70`, job 10 §4).

### 37.3 Lookup, path rule, request and deferred queue (`0x141e7fa10`, 2,601 B; PROVEN)

Signature: `(manager, wstring* path, bool load_if_missing [r8b], bool/int immediate [r9b])`.

1. **Empty path → 0.** The length at `q[path+0x10]` is tested at `0x141e7fa49..0x141e7faa1`; length 0 returns 0.
2. **Normalize a copy.** Lowercase each wchar through `0x140053610`, **except** when length > 1 and the 2nd wchar
   is `':'` (`0x141e7fb07..13`, drive letter); replace `\` (92) by `/` (47) with `0x1400524b0` (`0x141e7fb66`);
   if the first two wchars equal the wide `"//"` at `0x14505042c` (`0x141e7fb7b..b3`) keep them, otherwise build an
   allowed-char set from the wide `"/"` at `0x145050418` (`0x140051850`) and strip all leading `/` characters by
   finding the first non-`/` (`0x141e7fbbb..0x141e7fd0c`; an all-`/` path becomes empty).
3. **Cache lookup** in map `manager+0xa8` by the normalized wstring (`0x141e7fd38..0x141e803bb`). A hit returns the
   record pointer stored at tree node `+0x40` immediately; **no status check is done on a hit**.
4. **Miss with `load_if_missing == 0`** returns 0 (`0x141e7fe9f`). Caller `0x141e80f90` uses this lookup-only path.
5. **Record allocation:** if free vector `manager+0x90..+0x98` has no entry, call pool slot 1
   `(manager+0x70).vt1(&count)` and push the returned 64 pointers; pop the last record `t14`. If none, return 0.
6. **Request scheduling:**
   - `arg4 (r9b) != 0`: call the resource handler immediately with **flags `0x60 | arg4`, mode 3**
     (`0x141e80089..dc`: `neg eax; sbb dl,dl; and dl,3` → 3), then mark record byte `+1 = 1` and skip the pending map
     (`0x141e802f2..f4`). Used by the config-command caller `0x141cb6a60` (r8b=1, r9b=1 at `0x141cb6bc8..bda`).
   - `arg4 == 0` and byte `manager+0x110` was 0: write `+0x110 = 1` and call the resource handler now with
     **flags `0x60`, mode 0** (`0x141e7ffba..0x141e800dc`).
   - `arg4 == 0` and byte `manager+0x110` was 1: append `{path, record}` (`0x28` B) to vector `manager+0xb8..+0xc0`
     (`0x141e7ffd2..0x141e80067`, growth `0x141f21970`); the load starts later from the service method.
   - All three call the single request function **`0x141f78490`** with
     `([0x1462da2d8], &path_copy, manager+8, 1, record, flags, mode)` at `0x141e800dc` (or `0x141e7f783` from the
     queue). See `ANNO1800-ARCHIVE-FILEDB-MAP.md` item 7 for that function; file request completion reaches slot 19
     `0x141e80f90`.
7. **Publish:** insert the path→record node into map `manager+0xa8` (`0x141e8025c..0x141e802e7`, node `0x48` B,
   value at `+0x40`), and for `arg4 == 0` insert the record into pending map `manager+0xd0`
   (`0x141e802fe..0x141e803b5`, node `0x28` B, key/value record at `+0x20`). Return the record pointer.
   The caller therefore receives a placeholder record before the file arrives; byte `+0` stays 0 until completion.

### 37.4 Service method slot 10 (`0x141e7f6f0`) and ready scan (PROVEN)

- If `[[0x1462d7748]+0x388] != 0` (render-context RT-override flag, see lighting map), the deferred queue is skipped
  (`0x141e7f706..15 jne 0x141e7f7b7`); the pending scan still runs.
- Otherwise clear `manager+0x110 = 0` (`0x141e7f71b`); if the deferred vector is non-empty, pop its **last** entry
  (LIFO), start its request through `0x141f78490(..., flags 0x60, mode 0)` (`0x141e7f783`), pop/free the path string,
  and set `manager+0x110 = 1` again (`0x141e7f7a8..b0`). Thus at most one deferred load starts per service call;
  requests arriving after that are queued until the next call.
- **Pending scan** over `manager+0xd0` (nodes at map root `+0x28`? iteration uses tree links; record = `q[node+0x20]`):
  1. skip if byte `[record+0] == 0` (`0x141e7f7e4` — parse not finished);
  2. if `record+0x30` non-null call its vtable `+0x10`; require true (`0x141e7f7ed..fe`);
  3. if `record+0x38` non-null call its vtable `+0x10`; require true (`0x141e7f804..15`);
  4. for every material, stride `0x68` B, `record+0x58..+0x60` (`0x141e7f81b..be`):
     - material `+0x18` non-null → require byte `[material+0x18 + 0x18] != 0`;
     - material `+0x20`, `+0x28`, `+0x38`, `+0x40`, `+0x48` non-null → each vtable `+0x10` must return true;
  5. if all ready: set **byte `[record+1] = 1`** (`0x141e7f8c8`), remove and free the pending-map node
     (`0x140070370`, `0x1443d5960`); otherwise leave it for the next call.
- **Pending count slot 11 `0x141e7f9e0`** returns
  `(q[manager+0xc0] - q[manager+0xb8]) / 40 + i[manager+0xd8]` (queued + pending records).

### 37.5 Load completion slot 19 (`0x141e80f90`, vtable `0x145207558+0x98`; PROVEN)

- Calls base handler `0x1400783d0(manager+0x48, arg2, arg3, arg4)` (`0x141e80fb7`); if `i[arg3] != 0` returns.
- Copies the result's path string (length `i[arg3+0xc]`, ≤1024 wchar-buffer bytes; invalid/too-long throws error 22
  via `0x1443e97e0`/`0x1443e9a28`) into a stack wide buffer, converts it with `0x14004e610` (`0x141e81085`), and
  calls **`0x141e7fa10(manager, name, 0, 0)`** at `0x141e81099` (lookup only). If 0, returns after freeing.
- Resets the found record: `0x141e81129 call 0x141eda9d0` → `0x14f9c6610`; parses the data block at
  `arg3 + i[arg3+0x10] + 8` with size `i[arg3+0x14]` through **`0x141edac80`** (`0x141e81142`).
- Stores **`mov word [rdi], 0101h`** at `0x141e81147` (bytes `+0=1`, `+1=1`), and **`byte [rdi+2] = !parseOk`**
  (`0x141e8114c xor al,1`, `0x141e8114e mov [rdi+2],al`).
- Calls vtable slot `+0xb8` = **`0x141e81280(manager, record)`** (`0x141e8115a call [rax+0B8h]`) and slot `+0xa8`
  stub `0x14004ee00` (`0x141e81169`).
- **`0x141e81280`** walks the two lists at `[[0x1462bc7e8]+0x50]` and `[[0x1462bc7e8]+0x90]` (this global is the
  `CConfigManager` singleton, `ANNO1800-OBJECT-CONFIG-MAP.md` job 39; each list node's `+0x30` is passed) and calls
  manager slot `+0xb0` = **`0x141e81320(manager, list_item, record)`** for each.
- **`0x141e81320`** iterates that item's node vector `+0x80..+0x88` (part nodes): for each node whose vtable slot
  `+8` returns **5** (`PARTICLE`) and whose **`node+0x88 == record`**, it calls `0x141cb7670(node)` (zeroes
  `node+0x90/+0x98/+0xa0/+0xa8/+0xb0/+0xb8/+0xc0`), `0x141cb7760(node)`, then the node's vtable slot `+0x18`
  (bytes at `0x1451ee400` = `0x141cb5ff0`, the effect-load binding method). So a completed load/reload invalidates
  the cached pointers of every PARTICLE node already pointing at the placeholder and re-runs its effect binding.

### 37.6 Cache clear (slot 4 `0x141e7f520`) and callers (PROVEN)

- **Clear** iterates map `manager+0xa8`: resets every record (`0x141eda9d0`), calls pool vtable `+0x40` (pure stub
  `0x14004ee00`, `0x141e7f572 call [rax+40h]`), pushes the record back to free vector `manager+0x90..+0xa0`, frees
  map nodes, resets the sentinel and sets `manager+0xb0 = 0` (`0x141e7f5ff..21`); destroys queued path strings and
  sets `manager+0xc0 = manager+0xb8` (`0x141e7f62c..72`); frees pending-map nodes, resets its sentinel and sets
  `manager+0xd8 = 0` (`0x141e7f679..c8`). No direct caller in code (vtable slot only; engine call site UNKNOWN).
- **Node callers of `0x141e7fa10`:**
  - **`0x141cb5ff0`** = PARTICLE node vtable `+0x18` (vtable `0x1451ee3e8`; slot bytes at `0x1451ee400` =
    `0x141cb5ff0`): `0x141cb6004 xor r9d,r9d; 0x141cb6007 mov r8b,1; call 0x141e7fa10` with
    `(manager, node+0x68, 1, 0)` (`0x141cb600a`), stores result **`node+0x88`** at `0x141cb6016`, then tail-jumps
    `0x141cb7890(node, node+0xf0)` (`0x141cb6025`) which refreshes the node's texture binding at `node+0x110` from
    `record+0x30` via `0x141ebca50` (`0x141cb79fa`).
  - **`0x141cb6a60`** = PARTICLE config-command handler (node vtable `0x1451ee3e8+0x50`, slot at `0x1451ee438`):
    command `kind 1` (`w[arg2+2] - 0x6d == 1`, i.e. `0x6e`) copies the string at `arg2+0x10` to `node+0x68`
    (`0x141cb6b71`), calls `0x141e7fa10(manager, node+0x68, 1, 1)` (`0x141cb6bc8..bda`: r9b=1, r8b=1), stores
    `node+0x88`, calls `0x141cb7890`, node slot `+0x28` (`0x141cb6bfb`), `0x141cb7670`, `0x141cb7760`.
  - **`0x141e81099`** is the load-completion lookup (37.5), r8=0, r9=0.

### 37.7 Shipped-facing meaning and viewer status

- The cache key is the fully normalized path (`\`→`/`, lowercased except drive prefix, leading `/` stripped unless
  `//`), so path case and separators do not cause duplicate `.rdp` records. The record is `0xf0` B, allocated in
  blocks of 64 and reused after reset; the engine keeps it until slot-4 clear or manager shutdown and tracks its
  asynchronous placement + GPU readiness in the `+0xd0` pending map.
- **Viewer (Rust/Python) today:** effects load and play, normal maps and full-size pictures work since 2026-12-24
  (`app/particle_assets.py`, `app/particle_rdp.py`, `rust/files/src/rdp.rs`, `rust/files/src/effect_pictures.rs`;
  see "Normal maps of effects" and "Effect pictures in full size"). Python **`EffectCache`**
  (`app/particle_assets.py:51-87`) keys a dict by `effect_path` (`\`→`/`, strip, lower), stores `(Rdp or None,
  error)` for the process lifetime, and keeps decoded pictures in a `WeakValueDictionary`; it has no placeholder,
  no parse/ready/failure triple, no pending-GPU map, no deferred LIFO queue, no slot-4 reset/eviction and no
  reload-notification callback. Rust `rust/app/src/shipped.rs` `Shipped::of` calls `Rdp::read` afresh per call;
  `rust/app/src/smoke.rs` keeps only a per-scene `known` map keyed by `(effect file, picture cells)` with error
  strings, not a manager-wide path cache; `rust/app/src/cloud.rs` and `rust/app/src/smoke.rs` hold `Rdp` values
  directly. Missing engine-follow items in the viewer: asynchronous placeholder/status gating, GPU-resource ready
  scan, deferred one-per-frame request queue, free-list record reuse and reload invalidation of bound nodes
  (`0x141e81280`→`0x141e81320`). The normal-map/full-size items of the job line themselves are already covered by
  the earlier sections and need no further build for this line.

### 37.8 Residual UNKNOWNs (job 37)

- Exact meaning of record byte `+1` separate from `+0`/`+2`, and every consumer of those bytes outside the pending
  scan (for example whether particle drawing checks `+1` or `+2`; `0x141cb5920` uses the record fields directly).
- Purpose of the ctor's `+0x100` sentinel, `+0x40` dword, `+0xe0` object (vtable `0x1452031d0`), manager list
  `+0x30`, and vtable slots 15-17 (`0x140068c00` repeated), 18 `0x141e811c0` (status 0x7fffffff/0x9fffffff sets
  manager+0x58), 20 `0x141e811f0` (PARTICLE-node visit, no direct callers, vtable only), 21 stub.
- What the eight record pointers `+0xa8..+0xd0` (released through `0x141c431f0`) and vectors `+0x70/+0x88` hold by
  name; exact material `+0x18` object and `0x141e80c80` role.
- Caller of slot 4 `0x141e7f520` (clear) through engine vtable; whether any shipped path triggers reload rather
  than first load; exact semantics of `0x141f78490` flags `0x60`/`0x61` and modes 0/3 beyond what
  `ANNO1800-ARCHIVE-FILEDB-MAP.md` proves.
- The generic element-constructor loop `0x1443d612c` writes through `[0x144eca7f8]`→`0x144c0bbe0` (`jmp rax`); the
  `0x141eda8a0` ctor is proven as r9, but the thunk's exact calling convention is not separately decoded here.

## 117 DoSort: particle draw order and sorting (job 55, 2026-12-27, installed exe + shipped data)

All addresses are the installed `Anno117.exe`; every cited instruction was checked with `anno_research 117 bytes/code/short`.
No code at or above `0x1478ed000` was inspected. Shipped counts are from §96.5/§96.5b (417 `.rdp`, 639 materials).

### 55.1 What was wrong in the earlier notes and lead

- **`part+0xc0` is not an event list.** It is the per-running-effect **sort list**: a vector of 12-byte entries, one per
  sortable particle record of the effect, allocated and filled once by `0x1424c6b10` (`§55.3`). `§97.3`'s "event list"
  wording and the lead's "particle's number first, other 8 bytes unknown" are corrected here.
- **The 40-byte records at `effect+0x88..0x90` are not event records.** They are per-particle **sort/anchor records**
  (start/end local position, start/end normalized time, particle index, material index), built only when `DoSort != 0`
  by `0x14262e1e0` (`§55.2`). `record+0x24` is the material index, not an event time.
- **The two vectors passed to `0x1424c4510` are the other way round from the lead:** `arg2` (`manager+0x228` =
  view+0x30) is `CameraData.CamDirection`; `arg3` (`manager+0x200` = view+0x08) is `CameraData.CamPosition` (`§55.4`).

### 55.2 The 40-byte sort records at `effect+0x88..0x90` — builder `0x14262e1e0` (PROVEN)

`0x14262e1e0` is the `T_Positions` decoder/preparer called from `0x14262dda0` in the `.rdp` load chain. While decoding
particles it appends these records to the vector at effect `+0x88/+0x90` (stride `0x28` = 40 bytes):

| offset | type | value in `0x14262e1e0` |
|---|---|---|
| `+0x00,+0x04,+0x08` | f32 x3 | start position (local): `Center(+0x18) + Extents(+0x24) * (i16 T_Positions / 32767)`; writes `0x14262e638/63d/642` |
| `+0x0c,+0x10,+0x14` | f32 x3 | end position (local), same formula at the particle's last frame; writes `0x14262e65f/664/669` |
| `+0x18` | u16 | particle index (loop index); written `0x14262e5a2` (`89 45 B0`), read back at `0x14262e567` (`movsx eax,word [r8-0x10]`) to update the same particle's record instead of appending a second one |
| `+0x1c` | f32 | start time = `float(startFrame)/float(effect+4 FrameCount)`; write `0x14262e64a` (`[end-0xc]` = record+0x1c) |
| `+0x20` | f32 | end time = `float(endFrame)/float(effect+4 FrameCount)`; write `0x14262e671` (`[end-8]` = record+0x20) |
| `+0x24` | u32 | material index (byte `P_Materials[i]` zero-extended); template write `0x14262e5ac` (`89 45 BC`), copied to record `+0x24` at `0x14262e5be..5c7` |

When records are built (all PROVEN byte tests):

- **Only for `DoSort != 0`:** `0x14262e4d1` `80 7F 0D 00 cmp byte [rdi+0Dh],0` / `0x14262e4d5 je 0x14262e682` skips everything when `DoSort == 0`.
- **Only for particles whose material fails none of these filters:** material `+0x10` bits `0x04`, `0x08`, `0x10`
  all clear (`0x14262e4f9..51f`: `test dl,4/8/10h; jne skip`); material `+0x18` (mesh pointer) `== 0`
  (`0x14262e507..50d`); material `+0xd4` (LineType) `== 0` (`0x14262e525..52d`). These are the same additive/line-style
  exclusions as the batch `flag1` below, plus bits `0x08`/`0x10` (meaning of bits 3/4 UNKNOWN here).
- When the vector is empty on the first appended record, `effect+0xa0` is set to the current particle index
  (`0x14262e583` `89 87 A0 00 00 00`; reset `0x14262d1a0` wrote `-1` at `0x14262d688`). In every other build it stays the
  first particle index; `0x1424c4510` uses it as base (`§55.5`).
- No records are built for shipped `DoSort == 0` effects; `effect+0x88` stays empty.

### 55.3 The 12-byte list at `part+0xc0` — builder `0x1424c6b10` (PROVEN)

`0x1424c6b10` is called from the part-node per-frame update `0x1424c52e0` at `0x1424c55a1` (`E8 6A 15 00 00`)
after the phase `part+0x40` was computed. Order of guards and fill:

1. `0x1424c6b41/45`: `effect+1 == 0` → return false; `0x1424c6b4b/4f`: `effect+2 != 0` → return false (same loaded/ok/failed
   status as `0x1424c4510`).
2. `0x1424c6b55` calls `0x1424c5e70`; only if it returns true continues (`0x1424c6b5a test al,al / je return 0`).
3. `0x1424c6b62/66`: `cmp byte [effect+0Dh],0 / je 0x1424c6c8f` — **no list when `DoSort == 0`**.
4. `0x1424c6b6c/74`: `cmp qword [part+0C0h],0 / jne 0x1424c6c8f` — **allocated and filled only once per running effect**
   (`0x1424c6b9f call 0x144f1cbf0(24)` allocates the vector header `{begin,end,cap}`, stored at `0x1424c6bbc`). On later
   frames the existing list is kept (its keys are recomputed/sorted every frame by `0x1424c4510`).
5. Fill loop `0x1424c6c00..0x1424c6c7e`: count = `(effect+0x90 - effect+0x88) / 40` (`0x1424c6bc6..be8`, magic
   `0x6666666666666667h`); for index `i`:
   - `entry+0` (u32) = `effect+0xa0 + i` — particle number; store `0x1424c6c27` (`89 1A` with `ebx = base+i`);
   - `entry+4` (f32) = **`-1.0f`** (`0xBF800000`, constant at `0x14632489c`); store `0x1424c6c29` (`C7 42 04 00 00 80 BF`);
   - `entry+8` (u32) = i32 of 40-byte record `+0x24` (material index); load `0x1424c6c24` (`41 8B 00`), store `0x1424c6c30` (`89 42 08`);
   - `end += 0xC` (`0x1424c6c33`); growth path calls `0x142546330 -> 0x14ad1da90` (protected vector helper, not read).

So the three dwords of a 12-byte entry are exactly: **`+0` particle number, `+4` float sort key (starts at -1.0f),
`+8` material index**. Only `+0` is copied to the GPU (`§55.8`); `+8` is used only by the host sorter (`§55.6`).

### 55.4 Per-frame camera copy and the two vectors of `0x1425a2440` (PROVEN)

- **Camera copy `0x14259f700`** = CParticleManager primary vtable `0x1455978f8` slot `+0x50` (per-frame lifecycle slot).
  It calls `0x14246ab10` on manager `+0x1c8/+0x1d0/+0x1d8`, then reads the view list global `[0x1472e7218]`:
  active view index `i[viewmgr+0x20]`, array `q[viewmgr+0x40]`, end `+0x48`, stride `0x13E0` (5088). If the index is in
  range, `rax = view_record`; otherwise a zeroed stack record (`0x14259f763..785`). It copies the 52 bytes
  `view_record+0x08..+0x3B` verbatim into **`manager+0x200..+0x233`**:
  `0x14259f791` `vmovups ymm0,[rax+8]` → `0x14259f7b0` `C5 FC 11 83 00 02 00 00 vmovups [rbx+200h],ymm0`;
  `0x14259f7b8` `vmovups xmm1,[rax+28h]` → `0x14259f7bd` `C5 F8 11 8B 20 02 00 00 vmovups [rbx+220h],xmm1`;
  `0x14259f7c5` `mov eax,[rax+38h]` → `0x14259f7c8` `89 83 30 02 00 00 mov [rbx+230h],eax`.
  Then it posts the particle worker job `0x140420f40(q[0x1472e65d0], i[manager+0x1f8], manager+0x90, 0xffffffff, 0)` at
  `0x14259f7d6` (callback object = the secondary base at `manager+0x90`, whose slot `+0x10` is `0x1425a2440`).
- **Meaning of the copied fields:** `0x14252e330` packs the active view record into GPU `CameraData`
  (`constants.fxh:19-24`: `CamPosition`, `CamLookAt`, `CamDirection`, ...) with `CamPosition = V+0x08,+0x0c,+0x10`,
  `CamLookAt = V+0x14,+0x18,+0x1c`, `CamDirection = V+0x30,+0x34,+0x38`. Thus:
  - `manager+0x200..+0x20B` (view+0x08) = **camera position** (world);
  - `manager+0x228..+0x233` (view+0x30) = **camera direction/forward** (unit vector; ctor default `(-0.70710677,-0.70710677,0)` at `0x14259e1b8..1cc`, with position default `(100,100,0)` at `0x14259e162..17a`).
- **`0x1425a2440`** (`this = manager+0x90`; secondary vtable `0x145597aa0`, slot `+0x10`) copies:
  - `arg2` = 12 bytes at `this+0x198` = `manager+0x228` (view+0x30, **CamDirection**): load `0x1425a2453`
    `C5 FB 10 81 98 01 00 00 vmovsd xmm0,[rcx+198h]`, `0x1425a2463` `8B 89 A0 01 00 00 mov ecx,[rcx+1A0h]`;
  - `arg3` = 12 bytes at `this+0x170` = `manager+0x200` (view+0x08, **CamPosition**): load `0x1425a2480`
    `C5 FB 10 8F 70 01 00 00 vmovsd xmm1,[rdi+170h]`, `0x1425a2474` `44 8B 87 78 01 00 00 mov r8d,[rdi+178h]`.
  At each `call 0x1424c4510` it passes `rdx = &direction_copy`, `r8 = &position_copy` (`0x1425a252c/2531/2535`,
  `0x1425a26d5/26da/26de`, `0x1425a2894/2899/289d`).

### 55.5 Per-effect depth key — `0x1424c4510` (PROVEN arithmetic)

Signature `0x1424c4510(rcx = running effect part, rdx = camera direction ptr, r8 = camera position ptr)`.
Early exits: `q[config+0xa0] == 0` (`0x1424c457b..589`), `byte[effect+1] == 0` (`0x1424c4594`), `byte[effect+2] != 0`
(`0x1424c459f`), `q[part+0xc0] == 0` (`0x1424c45b0..5b8`). `config = q[part+0x10]`, `effect = q[config+0xa0]`.

1. **Effect matrix:** it builds a 4x4 affine matrix `M` at `rbp-60h` from `part+0x44..+0x68`:
   translation `(x,y,z) = f[part+0x44],f[part+0x48],f[part+0x4c]` (these are the first 12 bytes of the copied
   72-byte ancestor draw record = object world position), 3x3 orientation/scale from `part+0x50..+0x5c`
   (quaternion) and `part+0x60,+0x64,+0x68` (scale). The constants used are the 4x4 identity at `0x146bdad70`
   (`ad70=ad84=ad98=adac=1.0`). `M` is local→world in column-vector form (`translation` in column 3, indices 12..14).
   `0x1424c4945 call 0x142279330(&out, &M)` computes **`A = M^-1`** (world→local; verified by `run 0x142279330` on
   translation-only and rotation matrices: inverse translation appears at `A+0x30..0x38`).
2. **Three vectors brought into effect-local space** with `A` applied to `(x,y,z,1)` (constant term = `A[12..14]` added!):
   - `P_local = A * point(CamDirection)`; stored from `0x1424c494a..49ec` (loads/uses `A[0..2,4..6,8..10,12..14]`; out y at `[rbp+0D8h]`, out x at `[rsp+2Ch]`, out z at `[rsp+28h]`; the `vaddss ... [rbp-6Ch]` at `0x1424c4976` adds `A[13]` etc).
   - `Q_local = A * point(CamPosition)`; stored from `0x1424c49f2..4a60` (out y `[rsp+24h]`, x `[rsp+34h]`, z `[rsp+3Ch]`; translation added at `0x1424c4a18` etc).
   - `W_local = A * point(env+0x54, 0, env+0x58)` from environment renderer `[0x1472e72e8]`: wind direction
     `cos/sin` at `env+0x54/+0x58`, strength `env+0x50`; transformed at `0x1424c4a66..4ad9` into `[rsp+30h]/[rsp+20h]/[rsp+38h]`.
     Note the input x/z are the wind x/z; y is 0, and the same affine `A` (with translation) is applied.
3. **Loop over the 12-byte sort list** (`0x1424c4ae9..4d23`): count = `(q[q[part+0xc0]+8]-q[q[part+0xc0]])/12`;
   for entry index i: particle number = `i[q[q[part+0xc0]] + i*12]` (`0x1424c4b6b` `41 8B 04 84`);
   `record_index = number - i[effect+0xa0]` (`0x1424c4b6f` `2B C3`); record address = `q[effect+0x88] + record_index*40`
   (`0x1424c4b73` `48 8D 34 80`, then `r14+rsi*8 = r14 + idx*40`). `R = q[effect+0x88] + record_index*40`:
   - `phase = f[part+0x40]`, `start_time = f[R+0x1c]`, `end_time = f[R+0x20]`.
     If `start_time <= end_time` (`0x1424c4b96 vcomiss xmm1,xmm0 / jbe 0x1424c4bc3`):
     `s = clamp((phase - start_time)/(end_time - start_time), 0, 1)` (`0x1424c4bc3..bcf`).
     Else (wrapped particle): `s = clamp(fmodf(phase + 1.0 - start_time, 1.0)/(end_time - start_time + 1.0), 0, 1)`
     (`0x1424c4b9c..bc1`, helper `0x1451e0328` = `fmodf`; constants 1.0 at `0x146323cb0`).
   - `progress = s`; `one - s = xmm7` (`0x1424c4bd4`).
   - **Drift scalar:** `K = powf(s, 2) * float(FrameCount) * ( FrameTime * config[0xF0] * part[0x34] * config[0xF4] ) * min([env+0x50], 2.0) * 0.000199999995`.
     Code: `0x1424c4bfb call 0x1451db860(s, 2)` (`powf`, constant 2.0 at `0x146324018`); `t43` at `0x1424c4c04..c27`
     = `float(effect+4) * f[effect+8] * f[config+0xF0] * f[part+0x34] / float(effect+4) * f[config+0xF4]`
     (= `FrameTime * TimeScale * partSpeed * WindImpact`); `0x1424c4c2f..c48` multiplies by
     `float(FrameCount)`, `min([env+0x50],2.0)`, and `0.000199999995` (`0x146323790`, bytes `17 B7 51 39`).
   - **Particle position now (local):**
     `pos_now = (1-s) * f[R+0x00,R+0x04,R+0x08] + s * f[R+0x0C,R+0x10,R+0x14] + K * W_local`
     (`0x1424c4c4d..c5b`, `0x1424c4c73..c94`, `0x1424c4c9d..cbf`; the loop pairs x with R+0/+0xc, y with R+4/+0x10, z with R+8/+0x14; this is not a coordinate permutation, the code just evaluates y then x then z).
   - **Key:** `key = (pos_now - Q_local) · P_local`
     `= (pos_x + K*W_x - Q_x)*P_x + (pos_y + K*W_y - Q_y)*P_y + (pos_z + K*W_z - Q_z)*P_z`;
     stored as float at **`entry+4`** by `0x1424c4ccf` `C4 C1 7A 11 4C 84 04 vmovss [r12+rax*4+4],xmm1`
     (`r12 = entries begin`, `rax = i*3`). All three transformed vectors are paired with their matching coordinate
     (x↔x, y↔y, z↔z). Entries are updated in place; no entry is added/removed here.
4. **Material copy and sort call:** after the loop it reads the effect materials vector `(effect+0x60 - effect+0x58)/0xE8`
   (`0x1424c4d3c..d62`), allocates `count*0xE8` (`0x140391590`), copies all materials (`0x1451e6510`), stores the
   `{begin,end,cap}` header at `rsp+48h`, then calls **`0x14253c700(entries_begin, entries_end, count, &materials_copy)`**
   at `0x1424c4e0f` (`E8 ..`), frees the copy via `0x142544e20` at `0x1424c4e1a`.
5. **World-space reading (PROVEN arithmetic consequence, intent UNKNOWN):** with `A = M^-1` written as
   `U^-1` on the 3x3 part and translation `-U^-1 t`, both `P_local` and `W_local` are transformed with `w=1`, so they
   include the effect position `t` (the camera position `Q_local` also includes it, but it cancels against the particle's
   local coordinates only for `Q`). For `M` with translation `t = part+0x44..0x4c` and 3x3 `U`,
   `key = ( U^-1(w_p - c + K*(w0 - t)) ) · ( U^-1(d - t) )` where `w_p` is particle world position, `c` camera pos,
   `d` camera direction, `w0=(env+0x54,0,env+0x58)` wind point; for a uniform scale/rotation `U=sR` this is
   `(w_p - c + K*(w0 - t)) · (d - t) / s²`. **The camera direction and wind point are therefore not pure directions
   in this exe: the inverse matrix's translation term is added to them.** Follow the local-space formula above if
   exact parity is wanted; whether this is intentional or an engine quirk is UNKNOWN (no protected code involved).

### 55.6 How the list is sorted — `0x14253c700` (PROVEN)

`0x14253c700(begin, end, count, materials)` sorts 12-byte entries in place. Threshold: if byte length `< 396` (`0x18C`
= 33 entries, `0x14253c730` `cmp rax,18Ch / jl 0x14253c7e9`) it uses **insertion sort**; for `>=33` entries it partitions
with `0x142545ea0`/`0x142545c80`/`0x14254da50` and recurses, then finishes with insertion/rotation passes
(`0x142545c80`, `0x14254da50`). The partition helpers compare the same three keys (e.g. `0x142545ea0` `0x142546066..9f`
and `0x142545c80` `0x142545d43..e63`).

**Comparator** (insertion code `0x14253c810..8d5`; `rsi`=first sorted entry, `rbp`=new entry; `edi`=new material index,
`r8d`=first material index; `r11 = newMat*0xE8`):
1. **`u8(material_copy[material_index].+0xCC)` = XML `Order`**, ascending:
   `0x14253c830` `44 0F B6 8C 11 CC 00 00 00 movzx r9d,byte [rcx+rdx+0CCh]`;
   `0x14253c840` `44 38 8C 11 CC 00 00 00 cmp byte [rcx+rdx+0CCh],r9b`; `jb 0x14253c97f` (new Order < first →
   shift right). `material_index` is `entry+8` (`0x14253c816 movsxd r8,dword [rsi+8]`; `0x14253c81a movsxd rdi,dword [rbp+8]`);
   index into materials is `i*0xE8` (`0x14253c823 imul rcx,r8,0E8h`; `0x14253c839 imul rcx,rdi,0E8h`);
   `rdx = q[arg4]` = copied materials begin.
2. **Material index ascending** when Order equal: `0x14253c850 cmp edi,r8d / 0x14253c853 jl 0x14253c97f`
   (signed dword `entry+8`).
3. **Key float `entry+4` descending** when Order and material index equal (same material index):
   `0x14253c859 vmovss xmm1,[rsp+34h]` (new key; entry qword at `[rsp+30h]`);
   `0x14253c864 vcomiss xmm1,[rsi+4]`; `0x14253c869 ja 0x14253c97f` — if **new key > first key**, new goes before;
   backward shift loop `0x14253c880..8d5`: compares Order (`0x14253c89a cmp [rdx+r11+0CCh],al`), then
   `0x14253c8a6 cmp edi,r9d / jl 0x14253c8c0`, then `0x14253c8b4 vcomiss xmm1,[r8+4] / 0x14253c8ba jbe 0x14253c974`.
   **Result: larger key comes first (descending).**
4. In normal view `P_local` is the camera forward direction and positive depth increases away from the camera, so
   descending key is **far-to-near** (the far puffs are drawn first, nearer ones later). With the affine translation
   term of `§55.5(5)` the effective axis is `(d - t)`; the sort order is always descending by the computed `key`.

### 55.7 When sorting runs (cadence, threads, lists) (PROVEN)

- `0x1425a2440` is the CParticleManager render callback (secondary vtable `0x145597aa0` slot `+0x10`), posted by the
  per-frame lifecycle slot `0x14259f700` (`§55.4`) once per call for the active view. Every call runs the sort for
  every `DoSort` effect in the two drawn part lists; there is **no frame counter, no n-th frame skip, no cached camera**
  in `0x14259f700`/`0x1425a2440`/`0x1424c4510`: each call recomputes all keys for all entries and re-sorts.
  The job posting is at `0x14259f7d6` (`call 0x140420f40` with `0xffffffff`), so the work runs on the job system's worker
  (the manager's `+0x1f8` job id is waited in `0x14259fa00` before `0x1425a4e30` GPU upload); the worker dispatches
  `0x1425a2440` with `arg2 = 0xffffffff` (full pass) or `arg2 = 1..16` (split chunks).
- `0x1425a2440` takes `rcx = manager+0x90`. The part lists it iterates are at `rcx+0x250..+0x2e0` =
  manager `+0x2e0..+0x370` (7 lists; type 5 at `manager+0x340`, type 6 at `manager+0x328`). The sort pre-pass covers
  **only lists 5 and 6**:
  - **list 5** (`manager+0x340`, offsets `[rdi+0x2b0]`): `0x1425a2696..26ee` (single-thread when count < 100) or split
    across 16 workers when `count = (end-begin)/8 >= 100` (`0x1425a26ae` `48 83 F8 64 cmp rax,64h`,
    `0x1425a26b2 jae 0x1425a2783`; `0x1425a279a r15d=0x10`, loop `0x1425a27a4..27c4` posts 16 jobs via
    `0x140420f40(queue, i[manager+0x1fc], manager+0x90, k, ...)` (`[rdi+0x16c]`, rdi=manager+0x90) with `k` in
    `arg2`; chunk = `(count>>4)`,
    worker k covers `[chunk*k, chunk*(k+1))` for `1..15`, `k=16` covers `chunk*15..count`; wait `0x140420b80` at
    `0x1425a2852`).
  - **list 6** (`manager+0x328`, `[rdi+0x298]`): always sorted single-thread in the main branch after list 5:
    loop `0x1425a2865..28a9` calling `0x1424c4510` at `0x1425a289d`.
  - Worker entry (arg2 1..16): `0x1425a24da..2540`; computes chunk of list 5 (`0x1425a24f6 imul rbx,rdx` with
    `rdx = arg2-1`, `0x1425a2500 lea rsi,[rbx+rax]`), loops the chunk at `0x1425a2510..2540`, calls `0x1424c4510`
    at `0x1425a2535`. Then returns.
  - Main branch (`arg2 == 0xffffffff`, `0x1425a2550`) sorts list 5 (single-thread if <100 at `0x1425a26de`, or after
    wait of the 16 workers), then list 6 at `0x1425a289d`, then draws all 8 effect lists via `0x1425a32e0` at
    `0x1425a2998,29f8,2a58,2ab8,2b18,2b75,2bd8`.
- Calls to `0x1424c4510` only from these three sites in `0x1425a2440`: `0x1425a2535` (worker chunk list 5),
  `0x1425a26de` (single-thread list 5), `0x1425a289d` (list 6). Each site checks `byte[effect+0x0d] != 0` before calling.

### 55.8 Copy to the GPU sorting buffer — `0x1425a3c90` at `0x1425a4475` (PROVEN)

- Inside `0x1425a3c90` (called from `0x1425a32e0` for a batch/effect): loop `0x1425a43ec..4414` scans the effect's
  runtime entries at `effect+0xd8..+0xe0` (stride `0xB8`) and tests `F6 40 0C 04 test byte [rax+0Ch],4` at
  `0x1425a4403`; this is **flag1** bit 2 of `entry+0x0c`, set by `0x1425529e0` at `0x142552a72` as
  `(old & 0xfb) | (arg4 * 4)` where `arg4 = DoSort != 0 && (material+0x10 & 4)==0 && material+0x18 == 0 &&
  material+0xd4 == 0` (`0x142633954..978`). If no entry has bit 2, the copy is skipped (`0x1425a4414 jmp 0x1425a44ae`).
- First matching entry: `rsi = q[part+0xC0]` (`0x1425a4419` `48 8B B3 C0 00 00 00`), null → skip (`0x1425a4420/23`).
  Count = `(effect+0x90 - effect+0x88)/40` = number of 40-byte sort records (`0x1425a4429..445a`, magic
  `0x6666666666666667h`). Destination is the dword vector at `CParticleManager+0x478`
  (`0x1425a4430 lea rbx,[r12+478h]`), named `"ParticleRenderer SortingIndicesBuffer"` (`0x14259d558`, uploaded in
  `0x1425a4e30` at `0x1425a50bb`). `0x1425a4475 call 0x1404179e0` resizes the vector by count dwords.
- Copy loop `0x1425a4490..44a5`: for `i = 0..count-1`, `entry = entries[i]`:
  `rax = entries_begin`; `rcx = i*3`; `ecx = [rax + rcx*4]` = **`entry+0` (particle number)**; store
  `[dest + old_count*4 + i*4] = ecx`. Thus the GPU buffer receives only the first dword (particle number) of each
  sorted 12-byte list entry, in sorted order, appended after the previous entries; the old count is stored as the
  per-config `SortedIndicesOffset` at `0x1425a44a7` (`mov [r15+80h],r12d`, `r12d` = old count).
- Shipped shader `particle_bindless.fx:1532-1535` and `:1624-1627`: when `data.DrawCall.Flags & PCF_USE_SORTING`,
  `particleID = cParticleSortingIndices[data.PerConfig.SortedIndicesOffset + instanceIDNoOffset +
  data.DrawCall.InstanceIDOffset]`; otherwise `particleID = instanceIDNoOffset + InstanceIDOffset`. So the sorted
  buffer's order is exactly the draw order of the instanced vertices of each sorted batch.

### 55.9 Order of materials within one effect — `0x142686370` (PROVEN)

`0x142633490` builds deduplicated `0xB8`-byte runtime entries at `effect+0xd8` via `0x1425529e0` (one per unique
material; see §96.3). Relevant fields (`0x1425529e0`):

- `entry+2` (byte) = material index (arg3 = byte `P_Materials[i]`); `0x142552a5a` `45 88 43 02 mov [r11+2],r8b`
  (r8b = low byte of arg3).
- `entry+3` (byte) = `material+0xCC`; `0x142552a49` `0F B6 83 CC 00 00 00 movzx eax,byte [rbx+0CCh]` (rbx = material
  record), `0x142552a50` `41 88 43 03 mov [r11+3],al`. **`material+0xCC` is the XML `Order` byte** (`§55.10`).
- `entry+8` = particle count; `entry+4` = prefix sum (`InstanceIDOffset`) computed at `0x142633a40..a5a`
  (`i[v25+4] = v26; v26 += i[v25+8]`), `entry+0x0c` bit 2 = `flag1` (`0x142552a72`).
- `0x142633a99 call 0x142686370(effect+0xd8 begin, end, count, DoSort)` sorts these `0xB8` entries once at load.
  Threshold `6072` bytes = 33 entries (`0x1426863aa` `cmp rax,17B8h / jl`), insertion sort for `<33`, partition
  helpers `0x1426a1d00`/`0x1426a1900`/`0x1426b0980` for larger lists (same comparator; e.g. `0x1426a1e30..1ef5`
  compares bytes `+3`, then `+2`; `0x1426b0b7a..b8e` same).
- **Comparator of `0x142686370`** (insertion `0x1426864f1..53d`): primary **`byte[entry+3]` = Order ascending**
  (`u8(q[entry] >> 24)`), secondary **`byte[entry+2]` = material index ascending** (`u8(q[entry] >> 16)`):
  `0x1426864f4 shr rdx,18h; 0x1426864f8 cmp dl,[rdi+3]; 0x1426864fb jb shift`; then `0x142686503 shr rcx,10h;
  0x142686507 cmp cl,[rdi+2]; 0x14268650a jb shift`; backward loop `0x142686520..53d` shifts while previous key is
  larger. Equal keys keep insertion order (stable for `<33`; partition helper may not guarantee equal-key stability,
  material index is unique per entry anyway).
- The draw loop of `0x1425a32e0` iterates `effect+0xd8..+0xe0` in this sorted order and calls `0x1425a44d0` for each
  entry; `0x1425a44d0` builds the draw call (`[r15] = technique`, `InstanceIDOffset` from entry+4, count from entry+8,
  `SortedIndicesOffset` etc). Thus **batches of one effect are drawn by `Order` ascending, then material index
  ascending — not in XML `<Material>` order**. `0x1424c6b10`/`0x14253c700` use the same Order→material-index primary
  pair for the per-particle list, so the 12-byte list groups particles of each material contiguously in the same
  material order; a sorted batch's contiguous slice of `cParticleSortingIndices` is then ordered by descending key
  within that material.

### 55.10 What material `+0xCC` is: the `Order` tag (PROVEN)

- Reset `0x142634e80` at `0x142634f37` `88 81 CC 00 00 00 mov byte [rcx+0CCh],al` sets default **0**
  (and `+0xD4` LineType 0 at `0x142634f3d`).
- Material reader `0x14262f690` holds the material record being built at `rbp+630h` (`0x14262f8a3 lea rcx,[rbp+630h]`
  reset call at `0x14262f8aa`). **`rbp+630+0xCC = rbp+0x6FCh`**:
  - tag name `"Order"` at `0x1455a416c` (`0x14262f8c9/8ef/97e/9b4`);
  - shipped XML path (`b[parser+0x91] == 1`, `0x14262f8c3` takes `0x14262f9a4`) finds the `Order` node at
    `0x14262f9d7 call 0x140429ef0`, then `0x14262f9eb` `4C 8D 85 FC 06 00 00 lea r8,[rbp+6FCh]` and
    `0x14262f9f5 call 0x14042af20`, which parses the number through `0x140438d10` and writes the output byte to
    `[arg4]` = `rbp+6FCh` (`0x140438db3 b[arg4]=v1`);
  - the other path (`0x14262f922 lea r9,[rbp+6FCh]`, `0x14262f935 call 0x140438d10`) writes the same byte; read back
    at `0x14262f93c` `movzx edx,byte [rbp+6FCh]`.
  - the finished `0xE8`-byte record is copied into `effect+0x58` vector at `0x14263303c..0x1426330d6`
    (16-byte blocks + qword; includes `+0xCC`).
- Same `Order` byte feeds ColorBoost `0x14263247a..4b8` (`^ (7*Order/100)^2.2 + 1` into material `+0xD0`); byte `+0xCC`
  is the raw Order value used by both sorts.
- Shipped: all 639 materials in 417 `.rdp` carry `<Order>` (§96.2); absent tag would keep 0.

### 55.11 Effects without `DoSort` and view order (PROVEN)

- `DoSort == 0`:
  - no 40-byte sort records are built (`0x14262e4d1 je skip`), so `effect+0x88..0x90` stays empty;
  - `part+0xc0` sort list is never allocated (`0x1424c6b62/66 je 0x1424c6c8f`), and `0x1424c4510` returns early on
    `q[part+0xc0] == 0` (`0x1424c45b0..5b8`);
  - `flag1` (`0x142552a72`) = 0 → entry `+0x0c` bit 2 clear → `0x1425a3c90` skips the sorted buffer copy;
  - shader `PCF_USE_SORTING` is off, so `particleID = instanceIDNoOffset + data.DrawCall.InstanceIDOffset` — particles
    of each material batch are drawn **in particle index / file order** (the order of `<P_Starts>/<P_Ends>/<P_Materials>`
    / the `P_` arrays, filtered per material in file order).
  - **Across materials it is still not XML `<Material>` order:** `0x142686370` sorted the `0xB8` batches by
    `Order` ascending then material index ascending (`§55.9`), and the shader instances are issued in that batch order.
- `DoSort == 1`:
  - within each sortable material batch, particles are drawn in the sorted 12-byte-list order (Order asc, material
    index asc, key descending) via `PCF_USE_SORTING`;
  - materials/batches themselves still follow `0x142686370`'s `Order` asc, material index asc order (`§55.9`);
  - materials failing the record filter (additive bit `0x04`, bit `0x08`, bit `0x10`, mesh, LineType) get no 40-byte
    record and no `flag1` bit 2; their batches keep non-sorted instance order.
- The observed symptom "far puffs behind lie over near puffs in front in ours" is the missing far-to-near within-material
  sort: the game draws far-first by descending key in the sorted buffer; ours currently draws every material's
  particles in file order.

### 55.12 Shipped counts and viewer status

- Shipped counts (already in §96.5/§96.5b, not recounted here): 51 of 417 `.rdp` ask for `DoSort = 1` (job line:
  44 of them are used by objects); in 50 files a material is mixed and not added (74 materials) there the order can
  be seen; 44 of those 50 files are named by a `.cfg` (124 uses). All 639 materials carry
  `Order`/`ColorBoost`/`ViewAligned`/`Refractive`/`Additive` (§96.5). The Order values of all 639 materials were not
  re-tabulated here (order default 0; byte stored unsigned).
- **Rust `files/src/rdp.rs` (read-only check):** reads `Order` into `Material.order` (`"Order"` match line ~315,
  default 0 line ~266) and accepts the header word `DoSort` only in the generic `words` map (line ~424); `Rdp` struct
  (line ~382) has no `do_sort` field, and no sort records, sort list, key formula or material batch sort is built.
  `rust/app/src/smoke.rs` has no DoSort/sort logic either; it feeds `Particles`.
- **Rust `render/src/particles.rs` (read-only check):** `Part` is one per material in XML material order
  (`for (number, material) in rdp.materials.iter().enumerate()` line ~401-455); each part's particle array is the
  particles filtered by `particle.material == number` in file order (line ~426-430) and drawn by one
  `glDrawArraysInstanced` (line ~761) in that order with **no per-particle depth sort**. `Particles::draw` builds one
  tuple per part across all effects and sorts parts by: additive flag, then effect depth
  `view[2]*at[0] + view[6]*at[1] + view[10]*at[2] + view[14]`, then `part.order` ascending (lines ~675-693). So:
  - DoSort particle sorting: **MISSING** (no 40-byte records, no 12-byte list, no `powf(s,2)`/wind drift key, no
    `0x14253c700` comparator, no GPU sorting indices buffer / `PCF_USE_SORTING`).
  - Material order inside an effect: **APPROXIMATE/MISSING** — viewer splits materials in XML order and sorts parts
    globally by additive/depth with `Order` only as the fourth key; engine sorts `B8` batches strictly by
    `Order` asc then material index asc and draws all batches of one effect in that order; viewer also places all
    additive parts after non-additive parts, which the engine does not do here.
  - `DoSort == 0`: viewer's per-material particle order is file order (same as engine), but its material batch order
    differs as above.
- To follow the engine: add a `do_sort` flag to `Rdp`; build per-effect 0xB8 batch entries and sort them by
  (Order, material index); for `DoSort == 1` build the 40-byte per-particle records from `P_Starts/P_Ends/P_Materials`
  and `T_Positions`/`Center`/`Extents`, fill the 12-byte list once, recompute the exact key each frame from the active
  view camera + effect world matrix inverse + wind drift, sort with (Order, material index, key descending), and use
  the sorted particle-number buffer per material batch; use the same record filter for which particles are sortable.

**Built 2026-12-27 by the renderer chat, Rust only: `files/src/particle_order.rs`, used by `render/src/particles.rs`; both games (Anno 1800:
`0x141cb3ed0`, sorted at `0x141cf8460`, 5 files).** The archives chat wrote it a second time by mistake, from the exe of Anno 117 alone, and
came to the same formula with the same fault of the game in it; only the renderer's stays. Checked in the exe: the filter (`0x14262e4f9` to
`0x14262e52d`; bit 3 is `Refractive`, `0x14262fd5e`, bit 4 `WaveParticle`, `0x14262fe72`), the key with the translation in it
(`0x1424c497b`), the order of the materials (`0x1425a3370` to `0x1425a33a5`). In all 51 files the sorted particles lie in one piece and the
sorted materials come first, so that the numbers of 55.13 always fit. In 4K one sees little of it: impact on sand at most 21 of 255
steps, fog 4, smoke of ruins and riots 1.

### 55.13 Residual UNKNOWNs (job 55)

- **Intent/semantics of the affine translation on the direction and wind point** (`P_local = A*point(d)`,
  `W_local = A*point(w0)`, w=1, `§55.5(5)`): arithmetic PROVEN; whether the engine accounts for it elsewhere (e.g.
  effect `t` near zero in normal play) or it is an engine quirk is UNKNOWN. It changes the effective sort axis from the
  camera direction to `d - t` (and adds `-t` to the wind vector) whenever the effect's world translation is nonzero.
- **Order of `entry+0` particle number vs actual GPU particle index:** entry `+0` is `effect+0xa0 + record_index`,
  while the 40-byte record stores the real particle index at `+0x18`; if particles failing the record filter interleave
  with sortable particles, `base + record_index` is not the particle index. The code never copies record `+0x18` into
  the list; whether shipped `DoSort` effects always have a contiguous sortable range from the first sortable particle
  was not checked in all 51 files.
- **Meaning of material `+0x10` bits `0x08` and `0x10`** (the record builder also skips particles whose material has
  these bits; only bit `0x04` is checked in `flag1`), and whether the record filter and `flag1` can disagree for some
  shipped material; bit/tag names not decoded here.
- **List assignment `0x1425a2c10`:** this job confirmed sorts for lists 5 (`manager+0x340`) and 6 (`manager+0x328`) only;
  whether any `DoSort` effect can ever be placed into lists 0..4 (where its list would be copied unsorted if flag1 set)
  was not traced.
- **Call frequency of primary slot `+0x50` at the frame/manager loop level:** PROVEN that each call copies the active
  view and posts the worker job, and that every posting re-sorts; how many times the engine calls the manager slot per
  frame/view outside this module (and exact job-system dispatch inside `0x140420f40`/`0x140420b80`) was not traced
  further.
- **Equal-key stability:** insertion-sort path keeps order; the partition helpers used for >=33 entries compare the
  same three keys but equal-key order in the quicksort path was not tested (material index is unique per batch entry,
  so ties only across equal Order+material index, which is the same material).
- `entry+4` initial sentinel `-1.0f` is overwritten every sorted call; if a DoSort effect resides in an unsorted list
  (see list assignment above), its list would keep `-1.0f` and be copied as-is.
- All job-system/protected helpers called from these functions were not read (`0x14ad1da90`, `0x14b0d13a0`, etc.);
  no code at or above `0x1478ed000` was inspected.

## How an effect ends when it is switched off (job 56, 2026-12-27, installed exes + shipped shaders)

Installed `tools\Anno1800.exe` and `tools\Anno117.exe` (117 SHA-256 `4FCB96B3…9F65`), read with
`anno_research bytes/code/short/callers/refs`, plus the shipped `particle.fx` / `functions_particle.fxh` /
`constants_particle.fxh` (1800) and `particle_bindless.fx` (117). Each game was decoded in its own exe; no value was
carried across. Anno 117 code at `>= 0x1478ed000` was not read (protected targets named UNKNOWN below).

### 56.1 Anno 1800: the switch is the sequence event counter `node+0x40` (PROVEN)

- **The switch is the sequence, not the object state.** `node+0x40` is the count byte of the 0x18-byte counter
  subobject at `node+0x38` (`count = +0x08`, notify `vt+8`). It is raised/lowered only by the sequence event loop:
  - **Setup/reset:** constructor sets `0xFF` (`0x141cb3aa9 c6 41 40 ff`); setup `0x141cc10d0` sets every PARTICLE
    counter to `0xFF` and every SEQUENCE calls `0x141cc7980`, which writes `0` (`0x141cc7a9e`) for each node named by a
    type-1 `TrackElement`; it also zeroes the MODEL node's `node+0x40` for type-0 track elements (resolves type 2 at
    `0x141cc7a4c..7a9e`, particle path type 1 → type 5) (job 11 §3). Thus a node no sequence names stays `0xFF`
    (never switched off) and a named node starts switched off until its element starts.
  - **On (start of a type-1 window):** sequence tick `0x141dbb960` calls the event loop `0x141dbc1d0` at
    `0x141dbbb00` (`0x141dbc1d0`, type-1 active branch `0x141dbc26b`): resolves the PARTICLE node via
    `0x141cbfb90(layer, 5, ParticleID)` at `0x141dbc291`, resolves node+0x38 at `0x141dbc29b`. If the counter is 0 it
    calls `0x141cb48b0(node, max(0, local - StartTime), seq speed)` at `0x141dbc2bd`; `0x141dbc2d4` compares `al,0xFF`,
    `0x141dbc2d6` is the `jae` branch, and if speed > 0 and count < 0xFF the inc/store is at `0x141dbc2d8..2dc`
    (`fe c0 88 41 08`), then the notify slot at `0x141dbc2e0`.
  - **Off at the end of the window:** when local time reaches the element's `EndTime` (`0x141dbc223` / `0x141dbc340`),
    the event loop calls `0x141dbc550(arg1, record+0x10, 0)` at `0x141dbc361` only if gate `0x141dbc345..355` holds
    (record+0x18 bit1 clear and bit0 set; otherwise it just unlinks at `0x141dbc366`), then unlinks the event;
    `0x141dbc550` decrements the counter if non-zero and calls notify (`0x141dbc57a..584`, call at `0x141dbc582`,
    `fe c8 88 41 08 48 8b 01 ff 50 08`).
  - **Off at sequence end/stop/reset:** when the sequence reaches its end, tick `0x141dbb960` calls
    `0x141dbbba0(arg1, 0)` at `0x141dbbb59`; `0x141dbbba0` walks the active event list and calls `0x141dbc550` for each
    (`0x141dbbbd0..db`, `e8 70 09 00 00`) — the same stop routine is called from sequence reset/free
    `0x141cc09f0` (`0x141cc0a8b`), `0x141cc0e10` (`0x141cc0e74`), `0x141cc1980` (`0x141cc19a5`),
    `0x141cc1c20` (`0x141cc1c4b/1c95`) and `0x141dbb8f0` (`0x141dbb8fb`).
  - **Pause/resume:** sequence speed crossing 0 toggles the counter through `0x141dbc3a0` type-1 branch
    (outer gate `test byte [rdi+1Ch],4` at `0x141dbc40a..40e`): the dec/inc opcodes are at `0x141dbc439` /
    `0x141dbc480`, the stores at `0x141dbc43b` / `0x141dbc482`; speed==0 and state bit2 clear decrements, speed>0 and
    bit2 set increments.
  - **What object state does:** the object's draw state gates the part-node update (`0x141cb49d0` requires
    `state+0x38 & 0x5000` and rejects `state+0x30 & 0xC00A0`, job 11 §4) and caps alpha (`state+0x24`); neither writes
    `node+0x40`. So the on/off switch is the sequence window/stop, not a placed/condition state of the object.
- **After the switch, non-Invincible (289 of 307 `.rdp` files):** counter 0 makes `0x141cb5920`'s visibility output 0
  (`0x141cb5a65..5a7f`: `r14b = (node+0x40 > 0) ? (transformers_ok && !(state+0x38 & 1) ? 1 : 0) : 0`; the
  `state+0x38 & 1` test is `0x141cb5a65`, `cmovne` `0x141cb5a69`, stored at `0x141cb5a7f`), which `0x141cb49d0` stores
  into `node+0x50` (`0x141cb4a5b..64`) and on the visible→hidden change sets `node+0x54 = clock` (`0x141cb4a97` /
  `0x141cb4b05..0f`). **`node+0xd8` is the actual stays-submitted gate:** it is written at `0x141cb4d52`
  (`b[arg1+0xd8]=v5`, `v5=1` when the node is pushed to the output vector at `0x141cb4d7e/4d93`) and read at
  `0x141cb5953` and `0x141cb5a78`; if `node+0xd8 == 0` and the counter is 0, `0x141cb5920` returns visible 0 immediately
  at `0x141cb5cdc/5ce1` and `0x141cb59d0` clears the timer at `0x141cb4a39`, so there is no linger. The node stays
  submitted for **one whole run** of its own:
  - non-looped: expiry `clock - node+0x48 > int(period)` at `0x141cb59b9..59c0` returns false, writes visible 0 at
    `0x141cb5cdc`, so it ends after the period (`FrameCount · FrameTime · TimeScale · node+0x4c`, job 10 §8c);
  - looped: while hidden and `node+0x54 != 0` it keeps reaching `0x141cb4bc0`, where
    `clock - node+0x54 > period` clears `node+0x54` (`0x141cb4be1..e3`); the next frame `node+0x50 == 0` and
    `node+0x54 == 0` exits at `0x141cb4b1a..dc6`.
  - **No new alive marks are born after the switch:** emitter history `0x141cb52f0` computes `v6` ("simulate") at
    `0x141cb5478..54ae` as 1 only if `doc+0x0e Invincible != 0` or `node+0x50 != 0`; for a hidden non-Invincible
    node `v6 = 0`. New history frames get `alive = old_bit(index) && v6` (last frame `v6`) at
    `0x141cb5646..5664` (`bt eax,ecx`, `test r8b,r8b`, `mov bl,1` only when both; last-frame `cmove` at
    `0x141cb5710`), and the sentinel path sets all bits to `(node+0xc8 == -1)` at `0x141cb5781..91`. Existing alive
    bits stay until their history slots are rewritten.
- **What the shader does with the alive bits (PROVEN, shipped `particle.fx` + `functions_particle.fxh`):**
  - CPU packs the 256-bit alive bitset into the GPU `ParticlePerConfigCB` record: `FillParticleStructuredBuffers`
    `0x141d985a0` copies `node+0xa8..+0xb7` to `[r9+0x00]` (`0x141d98bd3`) and `node+0xb8..+0xc7` to `[r9+0x10]`
    (`0x141d98bdf`), where `r9 = (slot << 7) + [r14+0x1a0]` (stride 0x80, `0x141d98bbc..bc0`). That is the first
    field `ParticleEmitterAlive` of `constants_particle.fxh:41`.
  - `particle.fx:121` calls `GetEmitterWorldMatrix(particleID, tickCoords.y, emitterScale)`; the function
    (`functions_particle.fxh:234..243`) reads the born frame index from `cParticleBornTex.r`
    (`born = uint(saturate(bornF) * 255 + 0.5)`) and multiplies `emitterScale *= GetParticleAliveFac(born)`.
    `GetParticleAliveFac` (`functions_particle.fxh:777..794`) tests
    `ParticleEmitterAlive[emitterIndex / 128][(emitterIndex / 32) % 4] & (1 << (emitterIndex % 32))` and returns
    `1.0` or `0.0`. `particle.fx:132` then sets `totalScaleX = scaleWithoutEmitterScale.x * emitterScale`: a particle
    whose born frame has no alive bit is collapsed to zero scale (not visible). For volume lines,
    `particle.fx:531` multiplies each segment's `currentEmitterScale *= GetParticleAliveFac(currentEmitterIndex)`.
    So no new particles appear after the switch; the ones already in the air finish their own lifespan.
- **Invincible (`doc+0x0e != 0`, 18 files / 52 entries):** `v6` stays 1, so alive marks continue; the visible change
  starts the 1200 ms alpha path (`0x141cb49d0`): on visible→hidden `node+0x54 = clock` or, if already non-zero, is
  re-anchored by `clock - trunc((1 - min(elapsed/1200, 1)) · 1200)` (`0x141cb4aed..b03`); on hidden→visible with
  `Looped == 0` `node+0x54 = 0` (`0x141cb4aa3`) and with `Looped != 0` re-anchored by
  `clock - trunc(max(0, 1 - elapsed/1200) · 1500)` (`0x141cb4ad1..eb`; constant `1200 = 0x14550df24` loaded into
  xmm5 at `0x141cb4a4b`, `1500 = 0x14550df38`, `1 = 0x14550d868`). While `node+0x50`/timer state is in the fade path
  (`0x141cb4b64..bbb`) it computes `e = elapsed/1200`, picks `min(e,1)` when visible and `max(0,1-e)` when hidden
  (`0x141cb4b6e..b83`), scales the alpha byte `state+0x24 >> 24` at `0x141cb4b96..bbb`; when `e > 1` it clears
  `node+0x54` at `0x141cb4b8c`; for Invincible this branch jumps over the non-Invincible period check at
  `0x141cb4bc0` (`0x141cb4bbe eb 26`), so the 1200 ms fade end clears the timer. Non-looped effects still expire by
  period at `0x141cb5920` regardless of Invincible. For non-Invincible the period branch `0x141cb4bc0..be3` clears
  `node+0x54` once `clock - node+0x54 > FrameCount · FrameTime · TimeScale[config+0xcc] · node+0x4c`.
- **Byte note:** key bytes verified here: `0x141cb3aa9`, `0x141cc7a9e`, `0x141dbc2d4`, `0x141dbc2d6` (branch),
  `0x141dbc2d8` (inc/store `fe c0 88 41 08` at `0x141dbc2d8..2dc`), `0x141dbc57a` (call at `0x141dbc582`),
  `0x141dbc439/43b`, `0x141dbc480/482`, `0x141dbbb59`, `0x141dbbbdb`, `0x141cb4a39`, `0x141cb4a97`, `0x141cb4aa3`,
  `0x141cb4adc`, `0x141cb4af8`, `0x141cb4b05`, `0x141cb4be1`, `0x141cb4d52`, `0x141cb5a7f`, `0x141cb5cdc`,
  `0x141d98bd3`, `0x141d98bdf`.

### 56.2 Anno 117: the switch is the clip-use byte `part+0xC8` (PROVEN readable; end call protected UNKNOWN)

- **The switch:** the PARTICLE scene node `part` (0xd0 B, vtable `0x1455907f8`, job 97 §97.2) carries a use-counter
  byte at `+0xC8` (`0xFF` = never named / always on, `0` = off/reset). It is raised/lowered by the same helper pair as
  the model counter `+0x6E` (job 46), with a non-2 context selecting the particle byte:
  - **Setup/reset `0x1424ce130`:** for each Type-1 particle node named by the sequence it sets `part+0xC8 = 0`
    (`0x1424ce346 c6 87 c8 00 00 00 00`); for unnamed node(s) it sets `0xFF` and calls clock rebase `0x1424c6470` at
    `0x1424ce35d` (`0x1424ce356 c6 87 c8 00 00 00 ff`).
  - **On:** `0x142478a80(context)` for non-kind-2 increments `[node+0xC8]` if `< 0xFF` at `0x142478ab0`
    (`88 88 c8 00 00 00`) and calls `0x1424c6470` at `0x142478ab9`. Readable callers: type-1 element start in
    `0x1424777d0` at `0x142477924` (context kind 1 stored at `0x1424778c7..8e4`), pause resume `0x1424779f0` at
    `0x142477a9a`, and a third readable caller `0x142478052` in `0x142477cf0` besides those two.
  - **Pause off/resume:** pause at sequence speed == 0 in `0x1424779f0` calls `0x142478ad0` at `0x142477a70`,
    decrementing `[node+0xC8]` if non-zero at `0x142478afe` (`88 88 c8 00 00 00`) and rebasing at `0x142478b07`;
    resume calls `0x142478a80` at `0x142477a9a` and clears state bit2 (`0x142477a9f`). That pause call is the only
    readable caller of the lowerer.
  - **Window end:** when local time reaches the record's EndTime, `0x1424777d0` calls `0x142477c00` at
    `0x1424779bc`, a 5-byte jump to protected `0x14aa393d0` (`E9 CB 17 5C 08`), gated at `0x1424779a9..9ad` (record+0x18
    bit1 clear and bit0 set; otherwise it skips to `0x1424779c1`). Its body (`>= 0x1478ed000`) is not
    read here: its calls to `0x142478080` (fade-out) and `0x1424c6470` are indexed, but whether it decrements
    `part+0xC8` is **UNKNOWN**. Release `0x1424c40a0` calls `0x1424c6470` at `0x1424c40c7` (for `+0xC8 == 0` it
    returns immediately at `0x1424c647c/651e`; for non-looped it keeps elapsed time at `0x1424c6508/651a`).
  - **Not object state:** object/record flags act only as visibility gates (`record+0x44 & 6 == 0` and
    `record+0x38 & 0x800a0 != 0` reject the update at `0x1424c52ff/530c`, job 97 §97.2; `record+0x44 & 0x100`
    forces the visible byte to 0 at `0x1424c6777..677e`), never write `part+0xC8`.
- **Visible latch:** `0x1424c65b0` computes `visible = (part+0xC8 != 0) && !(record+0x44 & 0x100)`, conditional also on
  `v9` (object bit25 `0x2000000`, config+0x30 & record+0x40, transformers), at
  `0x1424c6777..6795` (`cmp byte [part+0xC8],0` at `0x1424c6781`, `cmova` at `0x1424c678b`, store `mov [r15],bpl` at
  `0x1424c6795`). Its caller `0x1424c52e0` compares it to previous bit20 `0x100000` of `part+0x38` and writes the
  bit (`0x1424c5392..53a6`); `0x1424c5010` writes the keep-active return into bit21 `0x200000` at
  `0x1424c5052` (`89 4b 38 81 e2 00 00 20 00`). The same visible byte is the output of the per-frame draw
  `0x1424c5010 → 0x1424c52e0`; its caller `0x1425a2440` copies the record at `0x1425a2727..2748`, calls
  `0x1424c52e0` at `0x1425a2752`, and mirrors the active bit at `0x1425a2757..2764`.
- **Alive marks and shader (117):**
  - Trace sampling `0x1424c5e70` computes `v5` at `0x1424c605f..6084` = 1 iff the effect is valid and
    `doc+0x0e Invincible != 0`, or `part+0x38 & 0x100000` (visible latch) is set; otherwise 0. For each history slot
    `0x1424c6242..6251` tests the old bit once for the starting slot (`v10`) and computes `v12 = old_bit(start) && v5`;
    the fill loops then write `r10d/v13 == last ? v5 : v12` (`cmove edx,eax` at `0x1424c6308` / `0x1424c6349`, calls
    `0x1424c630b` / `0x1424c634c`) — intermediate newly filled frames inherit the **starting slot's** old bit, not their
    own old bit. The sentinel branch (`part+0xb8 == -1` or `-2`) writes each slot's alive as
    `(part+0xb8 == -1)` via `with_low` at `0x1424c63bc` / `0x1424c63e0` (so sentinel -1 = all alive, -2 = all dead).
    Alive bits are the 256-bit bitfield at **`part+0x98..+0xb7`**, written by helper
    `0x1424c6520..65aa`: it computes `part + 0x98/0x9c/0xa0/0xa4 + (idx >> 7) * 16` by `(idx >> 5) & 3`, sets or clears
    bit `idx & 31` (`shlx ecx,ecx,r8d` at `0x1424c6593` `C4 E2 39 F7 C9`; `test dl,dl` at `0x1424c6598`; `andn` at
    `0x1424c65a2` `C4 E2 70 F2 C0`). After the switch `visible = 0`, `v5 = 0` (unless Invincible), so new frames get
    alive 0; existing frames keep their bit until the history advances over them.
  - Shipped `particle_bindless.fx`: `PerConfig.EmitterAlive` at line 85, `GetParticleAliveFac` lines 212..232 reads
    the bit (same index formula at line 230), line 295 multiplies `emitterScale *= GetParticleAliveFac(data, born)`
    and line 1351 multiplies each stream segment's `currentEmitterScale *= GetParticleAliveFac(data, currentEmitterIndex)`;
    dead birth frames collapse in scale, so no new particles come while those on screen finish.
- **What goes on after the switch-off (PROVEN in `0x1424c65b0` / `0x1424c52e0`):**
  - Entry gate at `0x1424c65c3..65e2`: if `part+0xC8 == 0` and old active bit `0x200000 == 0` and `part+0x3c == 0`
    → return false (visible 0, active cleared at `0x1424c5052`/`0x1425a2757`; `0x1424c5140..515c` queues a removal
    callback `0x1424c52a0` into `arg3+0x68`, and `0x1424c52a0` calls `0x14262b660` and sets the low 20 bits to
    `0xfffff` — the part is not immediately removed inside `0x1424c5010`). Non-looped expiry at `0x1424c65fc..6660` computes
    `elapsed = clock - part+0x30` (chosen clock via `part+8+0x44 & 0x1000`) versus
    `int(effect+4 · effect+8 · config+0xf0 · part+0x34)` and returns false at `0x1424c66be` (`visible = 0`) once
    `elapsed > period`.
  - **Invincible (`doc+0x0e != 0`, same bit as job 97 §97.1 `record+0x0e Invincible`; job 97 §97.3 called
    `effect+0xe` loosely "another event flag"):** on a visibility change while active, `0x1424c52e0` sets/re-anchors
    timer `part+0x3c` (`0x1424c53f0..5407`, `0x1424c5462..54b4`): if `doc+1 != 0 && doc+2 == 0 && doc+0x0e != 0`:
    - visible→hidden starts or re-anchors at `clock - trunc((1 - min(elapsed/1200, 1)) · 1200)` (branch
      `0x1424c54a1..54b4`, `1200 = 0x1463245d0`);
    - hidden→visible with `Looped == 0` sets timer 0 (`mov edx,esi` at `0x1424c5401`, store at `0x1424c5407`,
      `89 11`, cite `0x1424c53ff..5407`); with `Looped != 0` re-anchors at
      `clock - trunc(max(0, 1 - elapsed/1200) · 1500)` (`0x1424c5485..549c`, `1500 = 0x1463245e4`);
    - while timer non-zero, `0x1424c54d2..552d` computes `e = (clock - timer)/1200`; if visible bit20 is set the
      factor is `min(e, 1)` (`0x1424c54ef`), else `max(0, 1 - e)` (`0x1424c54e5..54ed`); it multiplies the alpha byte
      `record+0x2c >> 24` and stores it back (`0x1424c5504..552a`); when `e > 1` the timer is cleared at
      `0x1424c54f7..54f9`; after the timer clears, `0x1424c5409..5416` returns false when bit20 is 0, so a looped
      Invincible effect ends after the 1200 ms fade-out. Non-looped Invincible still expires at its period above.
  - **Non-Invincible:** on visible→hidden `0x1424c53f4..5403` sets timer `part+0x3c = clock`; while active it stays
    on the node list (`0x200000`), visible byte 0, and `0x1424c552f..5552` checks the period with a **float compare**
    (`vcomiss`), not `int(...)`, and clears timer at `0x1424c5554` (the `int(...)`/unsigned compare is only in
    `0x1424c65b0` at `0x1424c6660`); the next
    frame `0x1424c5409..5416` returns false (`0x1424c55c8`) because bit20 == 0 and timer == 0. So a looped
    non-Invincible effect is **drawn on for one whole effect period after the switch-off**, with no alpha fade and no
    new alive marks; then it is dropped.
  - **Record copy/fade:** the same `0x1424c65b0` also applies the distance/size fade `0x1424c67e0` with alpha factor
    `(1 - f2)^2` at `0x1424c66c9..66f7` and the `AlwaysVisible`/object-bit25 skips (job 97 §97.4); that is separate from
    the switch-off timer above.
- **Key bytes verified here (117):** `0x1424ce344`, `0x1424ce346`, `0x1424ce356`, `0x142478a80/ab0`, `0x142478ad0/afe`,
  `0x142477924`, `0x142477a70`, `0x142477a9a`, `0x1424779bc`, `0x1424c5052`, `0x1424c52ff`, `0x1424c530c`,
  `0x1424c534c`, `0x1424c5392`, `0x1424c53f4`, `0x1424c5407`, `0x1424c5412`, `0x1424c5416`, `0x1424c548d`,
  `0x1424c54a9`, `0x1424c54d2`, `0x1424c54f9`, `0x1424c552a`, `0x1424c5554`, `0x1424c55c8`, `0x1424c6071`,
  `0x1424c607a`, `0x1424c6520..65aa`, `0x1424c6593`, `0x1424c65a2`, `0x1424c6608`, `0x1424c6660`, `0x1424c66be`,
  `0x1424c6781`, `0x1424c678b`,
  `0x1424c6795`, `0x1424c67c0`.

### 56.3 What our viewer does now (read-only check, 2026-12-27)

- Rust `Run::since` (`rust/files/src/emitter.rs:178..184`) returns `None` as soon as no window is on; the callers
  (`rust/app/src/smoke.rs:271, 301, 495, 689, 775`; 495/689/775 are the skip-entry callers) skip the entry at once, so
  in our smoke, fire and sparks everything disappears in one picture at the window end. Python `effect_time`
  (`app/particle_playback.py:348..380`) has the same
  `None` at window end. The engine's one-period linger after switch-off is **MISSING** in both stacks.
- The switch/alive-bit clamp after switch-off is missing: Rust `smoke.rs:156..159` starts unbound non-Invincible
  trail effects with `always = rdp.invincible || no TRAIL material`, and `rust/render/src/trail.rs:47,59` fills new
  alive rows with 1 independent of the switch; it does not emit alive 0 for frames born after switch-off. Python
  `particle_trail.py` mirrors this (job 11 §10 gap 3). No `0x141cb5920`/`0x141cb49d0` (1800) or `0x1424c52e0`/
  `0x1424c65b0` (117) timer/Invincible alpha fade exists in `rust/` or `app/` (jobs 10 §7-8c and 11 §10).
- The 117 alive bitset `part+0x98..+0xb7` and the 1800 bitset `node+0xa8..+0xc7` are not read as a switch mask; the
  viewer's document `looped`/`invincible` flags are parsed but only used by trails (1800, job 10 §7).
- **Estimated effect:** after the fix, on switch-off existing particles should stay until their own lifespan runs out
  and no new ones are born (1800 non-Invincible and 117 non-Invincible); Invincible effects fade their alpha over
  1200 ms instead of vanishing; 117 non-Invincible looped parts stay active for one effect period before release.

**Built 2026-12-27, 15:00, Rust only (`files/src/effect_run.rs`, used by `app/src/smoke.rs`; the marks go to `particles.vert` and
`streams.vert` as `u_marks`).** Read again in both exes before it was written; what came out beside 56.1 and 56.2:

- **An effect that loops keeps the time of its object in Anno 1800:** `0x141cb48b0` sets `node+0x48` only when `Looped` is 0
  (`0x141cb48d1`). So a new round of the sequence does not begin its smoke anew; ours did. When it was away for more than a run after its
  last picture, all marks are set or cleared at once: set when it moves with its emitter or is `Invincible`
  (`0x141cb52f0 -> 0x141cb5d40`), else it builds up from nothing.
- **An effect of Anno 1800 runs as fast as its sequence:** `node+0x4c = 1 / speed` (`0x141cb48c0`). Ours ran at its own speed: 77 entries
  in sequences with another speed than 1 (55 of them 3: the sparks of the power stations, the steam of the trains).
- **Anno 117:** the two rules above lie in protected code there (`0x14ab80ab0`, called at `0x142477910`): UNKNOWN, so each round begins anew and
  at the effect's own speed, as before. That the end of a window lowers the count is not readable either (`0x14aa393d0`); what follows on the
  count being 0 is, and that is what is built.
- The fade of 1200 ms and the 1500 of its way back are read from both exes (`0x141cb4a4b`, `0x141cb4adc`; `0x1424c5378`, `0x1424c548d`).
- **Counted over all shipped files:** Anno 1800 has 2,494 parts of sequences with an effect, 2,118 end before their sequence; Anno 117 918
  and 674. Most are exactly as long as their effect. Cut short by more than half a second were 58 and 22: the smoke of a destroyed
  big ship (7.9 s), the smoke of a damaged ship of Anno 117 (3.5 s), impacts on metal, trails of shells.
- Ours, no rule of the game: where the object opens it has been there for long, so what runs from the beginning is there as a whole and
  does not fade in.
- Not built: an effect that a condition (`Gate`) hides, not its sequence, still goes with it at once. In the game it lingers in the same way
  (`v10` of `0x141cb5920`); how much alpha the step leaves it then is not read.

**Checked in both exes and written 2026-12-27 (renderer chat, `handin34`, built and tested; the archives chat replaces `goes` by its `effect_run.rs`):** `Run::goes` (emitter.rs) lets an effect go on for one
run after its window, `How.off` hides what was not born before (`u_off` in particles.vert and streams.vert), a trail gets no new alive
marks, an Invincible one fades by the 1200 ms read at `0x141cb4a4b` (1800) and `0x1424c5378` (117). CLOSE: one that is switched on again
while it still fades begins at nothing; the games begin at `1 - min(elapsed/1200, 1)` of 1500 ms.

### 56.4 Residual UNKNOWNs (job 56)

- **117 protected end path `0x14aa393d0`:** whether it decrements `part+0xC8` (the only missing readable step in the
  Type-1 particle window end) is UNKNOWN; the helper lowerer `0x142478ad0` has no readable Type-1-end caller.
- Exact function that copies the 117 alive bitfield `part+0x98..+0xb7` into the GPU `PerConfig.EmitterAlive` buffer
  was not traced here; the CPU bit writes, bitfield offsets and shader read (`particle_bindless.fx:230,295,1351`) are
  proven.
- 1800 `0x141cb5920` special colour path (`state+0x38` bit 2 + `[[0x1462d7748]+0x310] >> 21`) and the exact
  `node+0x38` counter subobject `vt+8` notify consumers beyond the count are unchanged from job 11 §11.
- 117 alpha record byte `record+0x2c >> 24` is scaled in a per-frame copied record (caller `0x1425a2440` copies
  record+0x48 into stack before `0x1424c52e0`); exact lifetime of the copy and whether another path passes a
  persistent record was not traced.
- Shipped counts for 1800 Invincible/looped entries and 117 `Invincible`/`DoSort` files are from jobs 10/97; no new
  file scan was run for job 56.

## Anno 117 CParticleManager: the three left items of job 95 (2026-12-27, installed exe + shipped shaders + read-only code check)

The 2026-12-24 notes above ("Smoke in the scene" and the LEFT OUT line) named three things still open for
Anno 117: thinning out with distance, `ComplexLighting`, and the four steam effects whose picture did not
play. All three are now proven in the installed `Anno117.exe` / shipped shaders / shipped `.rdp` files and
are present in `rust/files` and `rust/render`; this section records the proofs and the current code lines.

### 95.1 Thinning out with distance (`WorstLoD`, PROVEN)

- **Tags and defaults:** `PARTICLE` reader `0x1424c7070` reads `DistanceScaleStartDistance;` +0x104
  (`0x1424c745a..7474`), `DistanceScaleStartScale;` +0x108 (`0x1424c7480..749a`), `DistanceScaleEndDistance;`
  +0x10c (`0x1424c74a6..74c0`), `DistanceScaleEndScale;` +0x110 (`0x1424c74cc..74e6`),
  `WorstLoDDistance;` +0x114 (`0x1424c74f2..750c`), `WorstLoDDensity;` +0x118 (`0x1424c7518..7532`).
  Defaults and shipped counts are in `ANNO117-OPTIMIZATION-MAP.md` §7.5 (defaults 10/1/100/1/40/0.3; 6,754
  entries name a distance). `0x1425a44d0` packs `0x8a00007f | (distance & 255) << 16 | (density*255) << 8`
  into `entry+0x70` at `0x1425a4dde` (near distance always 10 m, far size always 127/255*2; object
  `RenderPropertyFlags` bit 25, 0x2000000, writes `0xffffffff` = no thinning, also §7.5).
- **Shader (`fx/particle_bindless.fx` 765..818, 894..899):** `effectCenterWS = MUL(float4(Center,1),
  emitterWorldMatrix)` at 765; `camDist = length(CamPosition - effectCenterWS)` at 766; block runs only for
  `particleType != PT_WAVE && != PT_CHURN` and `DrawCall.LodValues != 0xffffffff` (774). Ten steps:
  `lodValue = RemapClamp(camDist, LOD_START, LOD_END, 0, 1) * 10`, `lodFade = 1 - frac(lodValue)` (784..785),
  `idHash = (particleID == 0 ? 0 : 1 + wang_hash(particleID)) % 255` (790), `lodDiscardThresholdNext =
  RemapClamp(ceil(lodValue), 0, 10, 1, MAX_LOD_FADE_PERC)` (line 788; the discard threshold is this clamped value, not raw
  `ceil(lodValue)`), discard when threshold * 255 < idHash (792..798), `lodScale = RemapClamp(floor(lodValue),0,10,1,
  MAX_LOD_SCALE) * (fadeOut ? lodFade : 1)` (801); `lodOpacity` stays 1 (line 802 commented), so the only opacity fade is
  the `fadeOut` block at 894..899; `distanceScale = RemapClamp(camDist, +0x104..+0x110)` (811); both multiply
  `scaleWithoutEmitterScale` (817..818).
- **Viewer:** `rust/files/src/emitter.rs` `Afar::unsaid` uses the six defaults/switch bytes from the exe; the installed
  exe bytes at `0x1425A4DD1` match the Rust byte pattern (`0x14AB8391F` is >= 0x1478ed000 and was not read/verified)
  and `Afar::of` reads the tags; `rust/render/src/particles.rs:942,949` sends `u_afar`/`u_grows`;
  `rust/render/shaders/particles.vert:96..119` implements `thinned()` (same ten steps, `wang_hash`, 255 modulus,
  `u_grows` distance scale). Built; no new picture measured in this job.

### 95.2 `ComplexLighting` (PROVEN; 3 materials)

- **Reader:** `0x14262f690` reads tag `ComplexLighting` (`0x1455a3fc0`) at `0x142631306`/`0x142631359`/
  `0x142631431` (the third `lea`, not `0x142631434` which is mid-instruction); the boolean lands in bit7 of the
  material record's flag byte `material+0x10` (stack
  `rbp+640h`, base `rbp+630h` = material record): `0x142631475 41 c0 e6 07` (`shl r14b,7`),
  `0x142631479 41 80 e7 7f` (mask low bits), `0x14263147d 45 0a f7` (`or r14b,r15b`),
  `0x142631480 44 88 b5 40 06 00 00` (store). Shipped scan of all 417 extracted 117 `.rdp`: 90
  `<ComplexLighting>` values, 87 = 0 and **3 = 1**, in `smoke_volcano_huge_05_still.rdp`,
  `smoke_volcano_huge_05.rdp`, `smoketrails_volcano_huge_01.rdp`.
- **Runtime entry and DrawCall flag:** `0x1425529e0` copies the material flags into runtime entry
  `entry+0x0c`: `0x142552a18 88 51 0c ...` sets entry bit1 (value 2) from material+0x10 bit7. Then
  `0x1425a44d0` builds `DrawCall.Flags`: `0x1425a4bc3 0f b6 53 0c` (byte [rbx+0Ch]), `d1 ea` (>>1),
  `83 e2 01` (&1), `c1 e2 10` (<<16), `0b d1 89 17` (OR and store at `0x1425a4bd1`) = **bit16
  `PCF_COMPLEX_LIGHT`** (`shared_constants.fxh:70`). The next lines `0x1425a4bd3..bdf` set bit5
  `PCF_DISTANCE_FADE` (0x20) from entry+0x0c bit7.
- **Shader:** vertex `particle_bindless.fx:953..958` (under `#define LIMIT_TO_TWO_POINTLIGHTS`, line 50)
  calls `GetPointLights6WayLighting(lights, effectCenterWS, ClosestPointLightsIds)` for
  `PCF_6_WAY_LIGHTING`, which picks the two strongest point lights at the effect centre.
  `functions_particles.fxh:79..145`: `if (IsGlobalFlagSet(GCF_PARTICLE_LIGHT_COMPLEX) || (input.Flags &
  PCF_COMPLEX_LIGHT))` (line 81; `GCF_PARTICLE_LIGHT_COMPLEX = 1<<14` `shared_constants.fxh:29`) it
  instead loops **all** `ClusterLights.NumPointLights` (86..110) and **all** `NumSpotLights` (113..143)
  at each pixel, with `GetPointLightAttenuation` and `Particle6WayLightingFactor`; spots are included with
  their cone (`dot(spotAngle)`, phi/delta, range checks).
- **Viewer:** `rust/files/src/rdp.rs:337` reads `ComplexLighting` → `complex_light`;
  `rust/render/src/particles.rs:609` passes `all_lamps: own.complex_light`; `rust/render/src/particle_lamps.rs`
  `strongest(..., all=true)` includes spots and uses `ROOM = 32` lamps. Built.

### 95.3 The four steam effects and `smoke_volcano_huge_05_still` (PROVEN, built)

- **Rule:** reader `0x14262f690` resets material `MovieFPS` (+0x30) to `-1.0f` (reset at `0x142634e80`, store
  `0x142634ec6`), reads both light-map paths; `0x142632400` tests `MovieFPS == -1.0f` (load at `0x1426324a7`,
  `vucomiss` at `0x1426324b4`; `0x1426324ca..4de` covers from the `jne` onward, store at `0x1426324de`) and both path
  lengths (`+0xd8` LightmapRTBkPath length, `+0xf8` LightmapLBtFPath length — these are path-length fields of the source
  struct `arg3` (`rbp+720h`), strings at `arg3+0xc8`/`+0xe8`, not the destination material record `rbx`) and in that
  case sets `MovieFPS` (+0x30) to `0.0f`: the sheet plays once over each particle's life instead of no flipbook/plain
  picture.
- **Shipped:** `steam_billow_big_01`, `steam_billow_big_02`, `steam_billow_mid_02`,
  `steam_on_place_big_01`, `smoke_volcano_huge_05_still` — 5 effects, 9 materials; 8 of the 9 carry
  `<MovieFPS>-1</>` (the four steam effects × 2 materials), while `smoke_volcano_huge_05_still`'s single material has
  **no `<MovieFPS>` tag** and gets -1 only from the reader's reset `0x142634e80`; all 9 have both light maps (see 96.5b /
  line 246 above; corrected count from 96.5b).
- **Viewer:** `rust/files/src/effect_pictures.rs:93..99` `play_lit_sheets` sets `movie_fps = 0.0` when
  `-1.0` and both paths exist; called from `rust/render/src/particles.rs:397` and `rust/app/src/shipped.rs:52`. Built;
  no new picture measured in this job.

### 95.4 Residual UNKNOWNs (job 95)

- Protected reset `0x14ab83860` lies at/above `0x1478ed000` and was not read; defaults are taken from the
  existing `ANNO117-OPTIMIZATION-MAP.md` §7.5 record.
- No new card/screenshot comparison was run for these three items in this job; earlier notes
  (`work-lists.md:173`, `particles-and-effects.md:434..436`) record the volcano smoke look.

## The Anniversary Rocket's firework stands high above its platform: shipped so (Anno 1800, 2026-12-28)

**[Job 188, 2026-12-29: confirmed with corrections below; full emitter-place formula in animation-and-feedback.md "Job 188".]**

- Question from a picture: `firework_platform_01.cfg` (asset 10293) is a small box, and its firework bursts far above it. The game's height or ours?
- **The game's.** The platform mounts `anno_fireworks.cfg` at (0, 0, 0) without a scale. **[Job 188, confirmed position/scale 2026-12-29; CORRECTION: it also has Rotation.x=0, Rotation.y=-1, Rotation.z=0, Rotation.w=-0 (`firework_platform_01.cfg:26-29`) = 180° about Y, no height change, rotates x/z; see animation-and-feedback.md "Job 188".]** That file has its heights in itself (`Position.y` of
  each effect): the four trails 0.56, the letters of ANNO 10.0 (`fireworks_anno_a`, `_n1`, `_n2`, `_o`, scale 0.5), the four last bursts 18.05 **[Job 188, confirmed heights/scales 2026-12-29; CORRECTION/ADDITION: there are five `fireworks_trail_02.rdp` entries at y=0.558370 (scales 1.4/1.37/1.35/1.4/1.3), not four; plus 4 omitted PARTICLE entries: `fireworks_explo_02_02.rdp` y 3.477375/3.553017 scale 1.3, `fireworks_basic_double.rdp` (0.558855,6.032711,0) scale 0.9, `fireworks_basic_lux.rdp` y 12.571960 scale 0.6; all 17 AdaptTerrainHeight 0, IsEmitterBound 1; see "Job 188".]**
  (scale 2), the lamps that flash 0.27, 5.86, 8.38 and 17.73. **[Job 188, confirmed values 2026-12-29 as four FILE light entries Position.y 0.273941/5.858204/8.381182/17.732878 scales 4/12/10/10; CORRECTION: they are light files (`street_lamp_02.cfg` ×3, `ship_lamp_small_blue_01.cfg`), not particles; 0.273941 one has AdaptTerrainHeight 1, other three 0; see "Job 188".]** The platform itself is 0.65 units high and 1.2 wide (MeshExtent of
  `firework_platform_01_no_effects.cfg`), so the letters stand about 15 times as high as it does. **[Job 188, confirmed 2026-12-29: mesh spans y −0.006885..0.652405 = 0.65929 high, 1.154122 wide; MeshExtent is half-size (0.577061,0.329645,0.372217), center y 0.322760; 10/0.65929=15.17; nothing of ours in between; see "Job 188".]** Nothing of ours is in between.
- Not checked: the running game beside it.

## Weather: what both games ship (game data, read by main on 2026-12-30)

The user, 2026-12-30: "we have weather and all this good things in the game. possible to decode?", then "go to the gamedata files and
find it all". Read in the shipped files of the installed games (Steam) with `anno_research <game> about` and `files`. **PROVEN (data)**
is what stands in a shipped file. The addresses are what the tool names as readers: **leads, not read in `code` yet** (DeepSeek's
jobs 224 and 225 read them). Nothing of this is drawn by the viewer today (`rust`: no reader of any of these tags; only the wind's
turning of asset 140832 is read, `files/src/wind.rs`).

### Anno 1800

**1. How strong the weather is and when it changes: asset 140832 `WeatherFeature`** (assets.xml line 737776; Template `WeatherFeature`).
- `WeatherPresets`: `Default`, `Storm`, `Apocalyptic` (and more), each with `WeatherConfigs` for the three `WeatherEffectType`s `Snow`,
  `Rain`, `SnowRain`, and with `Wind`. Each config: `MinDensity`, `MaxDensity`, `MinDensityChange`, `MaxDensityChange`, **[Job 224, WRONG 2026-12-30: 6 presets; only Default and ChristmasModerate_ForceAllowSnow have a `<Wind>` block (2 of 6), not each; see "Job 224" below.]**
  `MinTimeUntilNextDensityUpdate`, `MaxTimeUntilNextDensityUpdate` (ms). Default: Rain change 0.03 to 0.07, at most 0.3, next update in
  150,000 to 300,000 ms; Snow 0.9 to 0.9, next in 10,000 to 15,000 ms. Storm: Rain change 0.06 to 0.09, 0.3 to 0.5, next in 50,000 to
  70,000 ms; Snow change -0.05 to 0.05, 0.3 to 0.5.
- `RainFadeInDenominator` 35 (line 737926), `RainFadeOutDenominator`, `WindIndicatorDecalCfg`
  `data/graphics/effects/feedback/wind_direction_decal.cfg` (line 737927; the arrow on the water that shows the wind).
- Readers named by the tool: `0x142129050` (takes `WindIndicatorDecalCfg`, `RainFadeInDenominator`), `0x1421285c0` (takes the six
  density tags into `[rbx+0x0..0x10]`). **[Job 224, WRONG/imprecise 2026-12-30: `0x1421285c0` writes `MinDensityChange` +0x00, `MaxDensityChange` +0x04, `MinDensity` +0x08, `MaxDensity` +0x0C (float32) and `MinTimeUntilNextDensityUpdate` +0x10, `MaxTimeUntilNextDensityUpdate` +0x18 (int64), not +0x0..+0x10; `0x142129050` also reads `RainFadeOutDenominator` +0x310 (int32, 35) and 6 presets x 0x80 (table `0x145075148`); see "Job 224" below.]**
**2. Where it may rain:** `Region/AllowedWeather` (Flags of `WeatherEffectType`): `Rain` for asset 5000000 "Region Moderate" and
  5000001 "Region South America"; no other region names one. Reader: `0x142364fd0`.
**3. Who switches it on:** the action `ActionSetWeather` (`WeatherTypes`, `ChangeMirageEffect`, `SetMirageEffect`): items 105796 "QI
  Weather Snow", 105803 "QI Weather Rain", 105802 "QI Weather Stop" (empty: stops it); quest 138575 "Event18_AcidRain" (Rain), 138581
  "Event19_Heatwave" (mirage). Readers: `0x14153e1e0`, `0x141bd0f50` (`WeatherTypes` into `[rcx+0x40]`), `0x14205a5c0`.
**4. What a region's light file says** (`data/config/engine/ambientsettings/**.xml`, `AmbientArea > Info > Atmosphere`): `Debris`,
  `Wetness`, `Rain`, `RainGust`, and `Snow`; 80 and more files have them, nearly all 0. Not 0: `moderate_01_uncle_rain.xml` and
  `moderate_01_uncle_rain_heavy.xml` (heavy: `Wetness` 1, `Rain` 1, `RainGust` 1, `WindStrength` 3, `SkyCloudDensity` 0),
  `fpp_storm_test.xml`, `south_america_amazon_gc_2018.xml`, `south_america_amazon_campaign_fishing.xml`; snow in the `dlc03_*` files
  (the Arctic). Reader: `0x141c6e030` (`Debris` -> `[r14+0x3b4]`, `Wetness` -> `+0x3b8`, `Rain` -> `+0x3bc`, `RainGust` -> `+0x3c0`).
**5. What draws it:** `data/shaders/fx/environment.fx` (1,999 lines): snow as points in a cell around the camera (`vsSnow`, `gsSnow`,
  `psSnow`; `SNOW_CELL_SIZE`, `SNOW_CELL_EXTENDS`, `cSnowTimer`, `cSnowTex`, `cWeatherCellPosition`); rain as particles that the card
  itself moves, kept in two textures (`cRainPositions`, `cRainVelocities`; `vsRainParticle`/`psRainParticle` move them,
  `vsRain`/`gsRain`/`psRain` draw them; `cRainParticleCount`, `cRainDensity`, `cRainGustIntensity`, `GetRainWindDir`), with splashes
  where a drop meets a collider (`RAIN_SPLASHES_ENABLED`); `cDebrisTex` for blown debris. Snow lying on things: material `mSnow` in
  `include/functions_snow.fxh` (`SNOW_ENABLED`, `cSnowScale`, `cSnowDensity`, `cRooftopSnow`, `cSnowRoughness`, `cSnowMaskTex`).
  Drifting snow over the ground: post effect `data/config/engine/posteffects/post/snowdrift.pfx` with `posteffect_snowdrift.fx`,
  `data/graphics/effects/environment/snowdrift.dds` and `noise/noise01.png`. Cloud pictures `data/graphics/effects/clouds/weather_0.dds`
  and `weather1..4_0.dds` (4 MB each). Snow decals `data/graphics/landscape/terrain/decals/snow/`.

### Anno 117

Anno 117 **has weather**; the word `weather` only does not stand in its settings (first guess of main on 2026-12-30 was wrong). **[Job 225, WRONG for the settings, 2026-12-30: `WeatherMap` stands in 100 ambient XML files (81 non-empty), `WeatherFeature` asset 140832/template and `EnableWeatherEffects` AccountSetting 21334 exist; see "Job 225" below.]**
**1. Seasons:** assets of the kind `Season` in a `SeasonPool`: 150490 "DrySeason" (`SeasonDuration` 10,800,000 ms), 150491
  "FloodSeason" (`SeasonType FloodSeason`, 7,200,000 ms), four in all; `SeasonType` is `DrySeason` or `FloodSeason`. Each has **[Job 225, imprecise 2026-12-30: 2 Season assets (150490, 150491), 1 SeasonPool 150492 and 1 SeasonFeature 150493 — four related assets, not four Seasons; see "Job 225" below.]**
  `SeasonEffects` and a `VisualEffectConfiguration`: an array by `EnvironmentEffectType` (`SnowDensity`, `RainDensity`, `RainGusts`, **[Job 225, WRONG for shipped values, 2026-12-30: 0 shipped Season assets set `VisualEffectConfiguration`; only the template default `SnowDensity` empty item exists; schema in properties-meta lines 19355/19418; see "Job 225" below.]**
  `AirQuality`, `SoilQuality`, `WaterQuality`, `Wetness`) with `ActivateVisualEffect`, `EffectStrengthSeasonEnter`,
  `EffectStrengthSeasonExit`, `AdditionalEffectStrengths`. Readers named by the tool: `0x1427f94e0`, `0x1427fa170`.
**2. The volcano's phases** (DLC 1): `VolcanoPhase > EnvironmentSettings > EnvironmentEffect`, by `EnvironmentEffectType2`
  (`FoliageDensity`, `AshDensity`, `RainDensity`) with `IsActive`, `FadeStartEffectStrength`, `FadeEndEffectStrength`, `MaximumValue` **[Job 225, WRONG reader, 2026-12-30: `0x1439b9ad0` is only the Lua enum registrar; the real asset reader is `0x142bcbc10` called from `0x142bcc300` at `0x142bcc9e3`/`ad1`/`bd4` with offsets +0x48/+0x70/+0x98 and from `0x142bcd090` at `0x142bcd4c2`; see "Job 225" below.]**
  and points in time (`AdditionalStrengthPoints`: `Strength`, `AtPhaseTime` ms): 144837 "Phase 2 - Eruption" (ash to 0.4), 145212
  "Phase 3 - Winter", 145213 "Phase 4 - Bloom". Reader: `0x1439b9ad0`. **[Job 225, 2026-12-30: the reader is `0x142bcbc10`, not `0x1439b9ad0` (Lua enum registrar); see "Job 225" below.]**
**3. What a region's light file says** (`data/base/config/engine/ambientsettings/amb_*.xml`): `RainParticles`, `RainWetness`,
  `RainGust`, `Snow`, `SnowInfo` (`Speed` and more), `SnowDrift` (`Color` and more), `UseAsh`, `AshGlowBrightness`, `AshGlowChance`,
  `MinWetness`, `MaxTerrainGrassGlossiness`, `MaxTerrainNonGrassGlossiness`, `WindStrength`. About 70 files; `Snow` is 0 in nearly
  all, 0.999 in `amb_roman_dlc01_01` and the three `volcanicwinter` files (with `UseAsh` 1: the snow is ash), 0.936 in the two
  `eruption` files, 0.118 in `portrait_light_rain`. Reader: `0x1422f5d20` (`RainGust` -> `[arg1+0x200]`, `Snow` -> `+0x204`,
  `RainParticles` -> `+0x37c`, `RainWetness` -> `+0x37d`, `MinWetness` -> `+0xa50`); `UseAsh` by `0x1422f4720` (`+0x2c`).
**4. For the whole game** (`data/base/config/engine/globals.xml`): `Rain` (`StrengthNear` 0.005, `StrengthFar` 0.01, `FarDist` 90,
  `FadeDist` 50, `FallSpeed` 0.02, `Brightness` 0.5; reader `0x142578210` into `[arg1+0x380..]`), `Fog` (`FadeInStart` 0.13,
  `FadeInEnd` 0.19, `FadeOutStart` 0.21, `FadeOutEnd` 0.3), `Snowdrift` (three reductions for Egypt), and before them the wetness of
  surfaces (`BaseColorDarkening` 0.75, of trees 0.95, of grass 0.72, of water 0.75, `WetGlossiness`, `GlossFadeStart` 15,
  `GlossFadeRange` 50, `DistantGloss` 0.5, `StreakStrength`).
**5. What draws it:** `data/shaders/fx/environment.fx` (5,814 lines): the same rain particles as Anno 1800 grown on
  (`cRainParticleCount`, `cRainGustIntensity`, `cRainAddDensity`, `RAIN_SPLASHES_ENABLED`, `RAIN_WIND_FACTOR 20`), rainbows
  (`SCATTER_RAINBOWS`, `RAIN_RAINBOW_STRENGTH 0.3`, `RAINBOW_MAX_DISTANCE 1000`), and switches `EF_ASH_SNOW`,
  `EF_DISABLE_WEATHER_FX` (fog, snow and rain off for accessibility), `EF_DISABLE_RAIN_WETNESS`, `EF_DISABLE_WEATHER_RAIN` ("rain
  particles from weather map": so a map says where it rains). Files: `data/base/graphics/engine/environment/snow_0.dds`,
  `snowdrift.dds`; `data/base/graphics/library/effects/water/snow.cfg` with `rdp/snow_flakes_slow_fall.rdp`. A manager of its own
  is named in the game's scripts: `rdgs.CWeatherManager` (`data/script/types/generated/rdgs/cweathermanagerluabindings.lua`).
**NOT FOUND in the files of either game:** lightning or thunder as weather (Anno 117: 0 files named `thunder`; `lightning` only a
  menu picture and a statue's mesh; Anno 1800 not searched for these two yet). **[Job 224, partly WRONG/refined 2026-12-30: Anno 1800 has a lightning state machine `0x141e74d10` driven by rain density and `W+0xd0..+0xe0` (ctor defaults 15/300/6000/3000/-1) with flash `W+0x1c4`; no shipped WeatherFeature tag read for it, whether normal play raises it UNKNOWN; Anno 1800 was not searched for thunder. See "Job 224" below.]** **[Job 225, WRONG for Anno 117, 2026-12-30: 97 ambient XMLs carry `LightningStrength` (1 nonzero), `LightningTimeOfDay` 96, and the exe has a lightning ramp `0x1425735f0` called from `0x142571f40` at `0x142572427`; see "Job 225" below.]** **[WRONG, 2026-12-30, `checks`: the lightning needs no script; it runs by itself as soon as the rain density is 1 (`0x141e74d2c`), see the mark under "Job 224"]**


## Job 225 — Anno 117: is there weather, and what moves the sky (2026-12-30; 225A + parent own piece; installed `Anno117.exe` build 390 only below `0x1478ed000` + shipped files)


**[`checks`, 2026-12-30: job 225, the readers and formulas read again in today's `Anno117.exe` (below `0x1478ed000`) and the shipped ambient files.]**

- **confirmed 2026-12-30:** the clouds' three scrolls (`0x142571f40`, at `0x1425722b7`-`0x142572410`); the gust (`0x14257202b`-`0x1425720ae`);
  the wind `0x142573450` (angle, strength, turn by the archive's period); the lightning `0x1425735f0` (runs while `V+0xb2c` is above 0
  or a flash is still there; up ms * 0.08, down ms * 0.008; 6 patterns of 8; an event only when `+0x198` is not -1); the change from one
  ambient to the next `0x142518d90` (old * (1 - v) + new * v: weights in `0x1422f4ec0`, sum in `0x1422f5480`, 2720 bytes), and that RainGust, Snow
  and `+0xa94` really are weighted and summed there; the tags WindStrength, RainParticles, RainWetness, RainGust, Snow,
  MinWetness, LightningStrength, LightningTimeOfDay, WeatherMap in the ambient reader `0x1422f5d20`.
- **Counted again in 101 files whose name has `ambientsettings` in its path:** RainGust above 0 in 6 (amb_celtic_01, _02, _03, _05,
  _06_test, amb_roman_02); Snow above 0 in 11; LightningStrength above 0 in **one** (amb_roman_02: 0.15); LightningTimeOfDay in all 97 that have it;
  RainParticles in 25 of 30; MinWetness in 2; WeatherMap in 81 of 100. So lightning can show in one shipped ambient only.
- **Not in the short answer below and needed by who builds the snow:** `0x142571f40` weights it in four layers: density = clamp(`V+0x29c` +
  `[+0x30]`, 0, 1), four weights with steps of 0.25 (each * 4) at `+0x298`..`+0x2a4` (`0x142572149`-`0x142572192`), timer `+0x2a8` +=
  seconds * strength * 0.01, only its fraction kept (`0x142572111`).
- **Doubtful, not settled:** the notes call `[+0x40c] = [+0x550]` (`0x142577df0`) a "wetness copy", and say elsewhere that `+0x550` is the word
  of flags that switch weather off. The copy is there; what the value means is UNKNOWN until its writer is read.
- **Not read again, so still leads:** the fade of the weather map `0x142506be0` / `0x142506f30`, the wind's scheduler `0x143bfc830` /
  `0x143bfca00`, areas, the globals' offsets in `0x142578210` (its texts are there), seasons, the volcano's phases.

**Short answer.** **Yes, Anno 117 has weather data** (not a `WeatherPreset`/`Storm` system like Anno 1800): 101 ambient light files carry `RainGust`, `Snow`, `SnowInfo`, `SnowDrift`, `RainParticles`, `RainWetness`, `WeatherMap`, `LightningStrength`, `LightningTimeOfDay`, `MinWetness`, cloud fields; one `globals.xml` carries `Wetness`, `Rain`, `Fog`, `Snowdrift`; two `Season` assets (150490 DrySeason 10,800,000 ms / 150491 FloodSeason 7,200,000 ms) in SeasonPool 150492 + SeasonFeature 150493 are used by Region Egyptian 149678 (switch ambient files/river height and gameplay effects; 0 shipped Season assets set `VisualEffectConfiguration`); 3 of 5 `VolcanoPhase` assets drive `EnvironmentEffectType2` (`FoliageDensity` 0, `AshDensity` 1, `RainDensity` 2; real asset reader `0x142bcbc10` from `0x142bcc300` at offsets +0x48/+0x70/+0x98 — the lead "reader `0x1439b9ad0`" is WRONG, that is the Lua enum registrar). `Col Ensure Weather Root` (50774) is a dormant narrative Colosseum governor decision ("Ensure Weather", three buff options, 20 min) that switches nothing in weather (its StoryLine 50768 is DEPRECATED with 0 inbound references; `about 50774`'s exe hit is a call-displacement false positive). **What moves the sky/clouds/fog in a running session:** per-frame environment update `0x142571f40` scrolls cloud noise/curl offsets and normalized weather map scroll from `dt = V+0x40 clock` and live wind (`0x142573450`: theta = V+0x40c + env+0x4c, strength = clamp((gust+1)·WindStrength + delta, 0, 4), speeds env+0x128/+0x12c = 2·(cos,sin)·strength), computes gust (sin, period `fmod(i[V+0x2c]/50000, 40π)`), and calls lightning ramp `0x1425735f0` (+0.08·dt / −0.008·dt, clamp 0..1, forces sky rebuild `V+0x3cdd=1`); weather map switch `0x142504a70` sets P+0x130 start / P+0x138 end (duration ms) and fade `0x142506be0` gives `clamp((now−start)/(end−start),0,1)`, with blend `0x142577fa0` rebuilding sky `V+0x3cdd=1`; wetness compute `0x142577df0` copies `[0x1472e72e8]+0x550` into `[0x1472e72e8]+0x40c` (same env renderer object; `0x142577e94/9a`); fog fades with `cTimeOfDay.x` by shipped `environment.fx` `ComputeFogTimeOfDayMultiplier` using globals `Fog` FadeInStart/End/FadeOutStart/End (0.13/0.19/0.21/0.3, reader `0x142578210` → env+0x344..+0x350; cbuffer copy INFERRED). Ambient document fields (WeatherMap, CloudAlbedo, CloudShadowIntensity(+Ngt), PlanarCloudsDir, rain/snow/wetness/lightning flags, physical atmosphere) stay fixed per ambient sample; no per-frame writer read for them (ambient-area switches only). **Our viewer today:** only wind turning (`rust/files/src/wind.rs`) and 117 clouds from the static `WeatherMap` texture (`daylight_117.rs:303-309` reads weathermap; `clouds_117.rs:313-339` loads static WeatherMap, 360-386 density); no seasons, rain/snow/fog density, weather-map fade or lightning are read/drawn (`atmosphere_117.rs` has 0 weather hits; `clouds_117.rs` drops the blue rain channel). **Not read:** protected `>= 0x1478ed000` runtime consumers of ambient/volcano/season structures and `EnableWeatherEffects`; cbEnvironment fog writer; season effect wiring; wind consumer check in protected code → UNKNOWN/INFERRED as listed below.

### Job 225A — Anno 117: weather data (a) and `Col Ensure Weather Root` (b), viewer-today

Scope: letters (a), (b), and the viewer-today reading for those two letters. No repo file touched; scratch only
(`C:\Users\vadim\AppData\Local\Temp\opencode\ds\data\job225a`). Only `tools\dev\anno_research.exe` used; Binary Ninja never
opened. No Anno 117 code at/above `0x1478ed000` read or cited (protected callers named as UNKNOWN only).

## (a) Is there weather? YES — present in the shipped files; what sets what, and `EnvironmentEffectType2`

**Short answer.** Anno 117 ships weather/environment data: ambient light files carry rain/snow/ash/lightning/wind/wetness
fields, `globals.xml` carries global Rain/Fog/Snowdrift/Wetness numbers, two `Season` assets run in the Egyptian region
(switching ambient files and river height), `VolcanoPhase` assets drive `EnvironmentEffectType2`
(`FoliageDensity`, `AshDensity`, `RainDensity`), and the shaders implement rain/snow/fog/ash. What is **not present**
as a weather system: `WeatherPreset`/`WeatherTypes`/`AllowedWeather`/`WeatherFeature` weather data, a `Storm` weather
state, thunder, and any `ActionSetWeather` used by a shipped asset (schema only).

### Counts (commands and results)

Game folder `$g = "C:\Program Files (x86)\Steam\steamapps\common\Anno 117 - Pax Romana\maindata"`, scratch `$s`.

| Search | Command | Count |
|---|---|---|
| All archive entries | `anno_research 117 index "$g" "$s\index.tsv"` | **496,123** entries (496,124 lines with header) |
| All text files / tags | `anno_research 117 census "$g" "$s\tags.tsv"` | **34,483** text files, 0 not read, **12,581** tags |
| Ambient settings files | `anno_research 117 files "$g" ambientsettings --out "$s\amb_all"` | **101** `.xml` files (all under `data/base/config/engine/ambientsettings/`) |
| `about` name searches | `anno_research 117 about <name>` | counts below per name |

Ambient fields over the 101 files (parsed with a PowerShell regex over every file; `<tag>value</>`):

| Tag (ambient `<Info>`) | Files present | Non-zero | Examples |
|---|---:|---:|---|
| `RainGust` | 101 | **6** | `amb_celtic_01` 0.176471, `celtic_02` 0.178733, `celtic_03` 0.194570, `celtic_05` 0.176471, `celtic_06_test` 0.176471, `amb_roman_02` 0.147059 |
| `Snow` | 100 | **11** | `amb_roman_dlc01_01` 0.999, `dlc01_eruption_01` 0.936, `dlc01_eruption_int_01` 0.342, `dlc01_eruption_pre_01` 0.936, `dlc01_volcanicwinter_01/02`, `dlc01_volcwinter_01` 0.999, 4 portraits 0.118134 |
| `SnowInfo` (subtree) | 37 | — | fields `Speed, Length, Thickness, Alpha, Downwards, WobbleAmplitude, WobbleSpeed, DistanceFade, Color, UseAsh, AshGlowBrightness, AshGlowChance` |
| `SnowDrift` (subtree) | 30 | — | fields `Color, Intensity, ShadowIntensity, Stretch, Speed, Scale, SwitchSpeed` |
| `RainParticles` | 30 | **25 = 1** | `amb_egypt_01`, `amb_egypt_02`, `amb_roman_01`, 21 more egypt/roman + bob/portrait |
| `RainWetness` | 30 | **25 = 1** | same 25 files as `RainParticles` |
| `WeatherMap` | 100 | **81 non-empty** (19 empty) | `amb_celtic_01` -> `data\base\graphics\library\ambient\clouds\cloud_unique\celtic\celtic_01.png` |
| `UseAsh` (inside SnowInfo) | 37 | **12 = 1** | e.g. `amb_roman_dlc01_volcanicwinter_01` (snow = ash) |
| `LightningStrength` | 97 | **1** | `amb_roman_02` 0.150000 (all other 96 = 0) |
| `LightningTimeOfDay` | 97 | 71x `1`, 25x `1.000000`, **`amb_roman_02.xml:107` = `0.999000`** (not all 1/1.000000) | `amb_celtic_01` 1 |
| `MinWetness` | 99 | **2** | `amb_celtic_06_test` 0.08860762, `portrait_light_artificial_fallback` 0.11039 |
| `MaxTerrainGrassGlossiness` / `MaxTerrainNonGrassGlossiness` | 99 / 99 | — | e.g. 0.4 / 0.8 in `amb_celtic_01` |
| `CloudShadowIntensity` / `CloudShadowIntensityNgt` / `CloudAlbedo` | 99 / 95 / 37 | 34 non-zero CloudShadowIntensity | `amb_celtic_01` 0.8 |
| legacy `<Rain>` | **1** (`bob_sreenshots_back.xml` line 58 = 0.000000) | — | **not read** by ambient reader `0x1422f5d20` (it has no `"Rain"` tag string; it reads `RainParticles`, `RainWetness`, `RainGust`, `Snow`, `SnowInfo`, `SnowDrift`, `LightningStrength`, `LightningTimeOfDay`, `WeatherMap`, `MinWetness` among other fields: `WindStrength` +0x378, `CloudShadowIntensity`/`CloudShadowIntensityNgt`, `CloudAlbedo` +0x264, `MaxTerrainGrassGlossiness`, `MaxTerrainNonGrassGlossiness`, `PuddleColor`/`PuddleAlpha`, `Undiscovered*`, `TempVignette*`, `LUTTexture*`, `SkyBoxPathNight`, `EnvironmentMapPath`, `PlanarCloudsDir` etc.) |
| `WindStrength` | 101 | 99 | (letter (d), not analysed here) |

`globals.xml` (`data/base/config/engine/globals.xml`, 2,347 B, **the only file** with `<Rain>`, `<Fog>`, `<Snowdrift>`,
`<Wetness>` as globals; `about Fog`/`Snowdrift`/`StrengthNear`/`MaxPuddleness`):

- `Wetness` (line 68): `MaxPuddleness 0.2`, `PuddleFadeRange 0.2`, `BaseColorDarkening 0.75`,
  `BaseColorDarkeningTree 0.95`, `BaseColorDarkeningGrassPlant 0.72`, `BaseColorDarkeningWater 0.75`,
  `WetGlossiness 0`, `GlossFadeStart 15`, `GlossFadeRange 50`, `DistantGloss 0.5`, `StreakStrength 0`.
- `Rain` (line 80): `StrengthNear 0.005`, `StrengthFar 0.01`, `FarDist 90`, `FadeDist 50`, `FallSpeed 0.02`,
  `Brightness 0.5`.
- `Fog` (line 87): `FadeInStart 0.13`, `FadeInEnd 0.19`, `FadeOutStart 0.21`, `FadeOutEnd 0.3`.
- `Snowdrift` (line 92): `EgyptShadowReduction 0.7`, `EgyptVegetateReduction 0.7`, `EgyptCityReduction 0.7`.
- Reader **`0x142578210`** (1,372 B; in data table `0x145598b98`): `MaxPuddleness` -> `+0x318`
  (`0x14257825c/26b`, bytes seen), `StrengthNear` -> `+0x380` (`0x142578465/474`), `FadeInStart` -> `+0x344`
  (`0x1425785a4/5b3`), `EgyptShadowReduction` -> `+0x354` (`0x1425786a3/6b2`); tool-named offsets: Rain `+0x380..+0x394`
  (6 floats), Fog `+0x344..+0x350` (4 floats), Snowdrift `+0x354..+0x35c` (3 floats).

Ambient tag → field reader **`0x1422f5d20`** (5,081 B; called from protected `0x14a3ca0a4` in `0x14a3ca060`, above
boundary, UNKNOWN). Bytes read in `code`:
`RainGust` -> `+0x200` (`0x1422f6381 lea r8,[rsi+200h]`, call `0x14042e8e0` at `0x1422f6390`);
`Snow` -> `+0x204` (`0x1422f63aa`);
`RainParticles` -> `+0x37c` (`0x1422f613f`, bool reader `0x140400350` at `0x1422f6151`);
`RainWetness` -> `+0x37d` (`0x1422f616b`, call `0x1422f617d`);
`LightningStrength` -> `+0xa94` (`0x1422f685f`, call `0x1422f686e`);
`LightningTimeOfDay` -> `+0xa98` (`0x1422f6888`, call `0x1422f6897`);
`WeatherMap` -> stack via `0x1404004d0` at `0x1422f6b6e`, copied to `+0x844` at `0x1422f6b9b` (short form).
Sub-readers: `SnowInfo` -> `+0x208` via `0x1422f4720` (about names `Speed..AshGlowChance` fields), `SnowDrift` ->
`+0x240` via `0x1422f48f0` (about names `Color, Intensity, ShadowIntensity, Stretch, Speed, Scale, SwitchSpeed`).
Tool-named: `MinWetness` -> `+0xa50`, `CloudAlbedo` -> `+0x264`.

### `EnvironmentEffectType2` (the exact question)

- `datasets.xml` lines 4245–4261: `DataSet EnvironmentEffectType2`, **Id 2658**, items:
  `FoliageDensity` **Id 0**, `AshDensity` **Id 1**, `RainDensity` **Id 2**; Description: *"This is a dataset for DLC01 and
  is only used until Johannes and Jan Gihr implement the new weather/season/environment manager structure."*
- Generated Lua (shipped, `data/script/types/generated/datasets/environment_effect_type2.lua`, 480 B): `Invalid = -1`,
  `FoliageDensity = 0`, `AshDensity = 1`, `RainDensity = 2`, `Count = 3` (same numbering as the dataset Ids).
- **Who reads the dataset name:** `properties-meta.xml` line 69708: property `VolcanoPhase` >
  `EnvironmentSettings` > `EnvironmentEffect` (array) has `<DataSet>EnvironmentEffectType2</DataSet>`; and the exe
  function **`0x1439b9ad0`** (1,890 B), called **once**, from the big Lua registration function `0x143acd230`
  (4,835 B) at `0x143acd509`. `0x1439b9ad0` looks up Lua `"datasets"` (`0x1439b9b28`) then
  `"EnvironmentEffectType2"` (`0x1439b9b54/5f`), and calls `0x144b8c690` with the hard-coded names `"Invalid"`
  (`0x1439b9bea`), `"FoliageDensity"` (`0x1439b9ccf`), `"AshDensity"` (`0x1439b9dc4`), `"RainDensity"`
  (`0x1439b9eb2`), `"Count"` (`0x1439b9fa2`) to fill the Lua enum table. It reads **no asset** and sets no weather.
  **The lead "reader 0x1439b9ad0" for the volcano `EnvironmentEffect` is therefore WRONG as an asset reader.**
- **Actual reader of the assets' `EnvironmentEffect` items:** **`0x142bcbc10`** (1,542 B; strings `IsActive`,
  `FadeStartEffectStrength`, `FadeEndEffectStrength`, `MaximumValue`, `AdditionalStrengthPoints`; sub-reader
  `0x142bcbac0` for `Strength`, `AtPhasePercentage` -> `+0x4`, `UseAbsoluteTime` -> `+0x8`, `AtPhaseTime` -> `+0x10`;
  item fields: `IsActive` -> `+0x0` bool, `FadeStartEffectStrength` -> `+0x4`, `FadeEndEffectStrength` -> `+0x8`,
  `MaximumValue` -> `+0xc`, `AdditionalStrengthPoints` vector). Called from **`0x142bcc300`** (2,580 B, the
  `EnvironmentSettings` reader: strings `PhaseFadeInAmbient`, `Ambients`, `LavaConfig`, `EnvironmentEffect`,
  `FadeInNextPhaseWhenTimeLeft`) at three sites, one per dataset item:
  - `0x142bcc9e3` -> `0x142bcbc10(arg1+0x48, ...)` for `"FoliageDensity"` (name pointer table `0x145659a28` -> `0x14564fc30`);
  - `0x142bccad1` -> `0x142bcbc10(arg1+0x70, ...)` for `"AshDensity"` (`0x145659a30` -> `0x14564fc40`);
  - `0x142bccbd4` -> `0x142bcbc10(arg1+0x98, ...)` for `"RainDensity"` (`0x145659a38` -> `0x14564fc80`);
  and from **`0x142bcd090`** (1,267 B in 4 parts, reads `ContainerValues` and `EnvironmentEffect` at `0x142bcd383`) at
  `0x142bcd4c2`.
- **Shipped values** (3 of 5 `VolcanoPhase` assets use `EnvironmentEffect`; 144837, 145212, 145213):
  - 145352 "Phase 0 - Inactive": none; 144831 "Phase 1 - Prelude": none.
  - 144837 "Phase 2 - Eruption" (line 1555267): `EnvironmentEffect > AshDensity` (line 1555334) `IsActive 1`,
    `FadeEndEffectStrength 0.4`, `MaximumValue 1`, points `UseAbsoluteTime 1` at `AtPhaseTime 330000` (no Strength ->
    default 0) and `Strength 0.4` at `480000`.
  - 145212 "Phase 3 - Winter" (line 1555494): `FoliageDensity` (1, to Strength 1 at 720000), `AshDensity` (0.4 -> 1
    at 420000), `RainDensity` (to 1 by phase percentage 0.995; points 0.96/0.98/0.995), lines 1555543–1555589.
  - 145213 "Phase 4 - Bloom" (line 1555693): `FoliageDensity`, `AshDensity`, `RainDensity` (fade out by percentage
    0.08), lines 1555736–1555774.
  - Totals: `EnvironmentEffect` blocks 3; named items `AshDensity` 3, `FoliageDensity` 2, `RainDensity` 2 (7 rows);
    `AdditionalStrengthPoints` 7 vector blocks / `UseAbsoluteTime 1` 8, `AtPhaseTime` 8.

### The other dataset, `EnvironmentEffectType` (not `...Type2`) — two numberings

`datasets.xml` lines 355–384: `EnvironmentEffectType` **Id 2069**, 7 items: `SnowDensity` **Id 4**,
`RainDensity` **0**, `RainGusts` **5**, `AirQuality` **1**, `SoilQuality` **2**, `WaterQuality` **3**,
`Wetness` **7**. Its generated Lua (`environment_effect_type.lua`, 557 B) is *not* the same numbering:
`SnowDensity = 0, RainDensity = 1, RainGusts = 2, AirQuality = 3, SoilQuality = 4, WaterQuality = 5, Wetness = 6,
Count = 7` (and `Invalid = -1`). **Row where they differ:** `SnowDensity` dataset Id 4 vs Lua enum 0;
`RainDensity` Id 0 vs Lua enum 1. Lua registrar: `0x143993820` (2,419 B, called at `0x143acd2c9` in `0x143acd230`).
Schema use: `properties-meta.xml` lines 19355 (`SeasonConfig.EnvironmentEffectConfiguration`) and 19418
(`Season.VisualEffectConfiguration`); fields `ActivateVisualEffect`, `EffectStrengthSeasonEnter`,
`EffectStrengthSeasonExit`, `AdditionalEffectStrengths{TimeInSeason, EffectStrength}`; reader
`0x1427f7ad0` for the item fields and `0x1427f94e0` / `0x1427fa170` for the structs. **Shipped assets set
`VisualEffectConfiguration`/`EnvironmentEffectConfiguration`: 0** (`Select-String assets.xml` = 0 each);

### Seasons shipped in Anno 117

- 2 `Season` assets: **150490 DrySeason** (Asset line 1766645, Template line 1766646, GUID line 1766649, Name line 1766650; `SeasonDuration 10800000` ms = 10,800,000 / 1000 = 10,800 s =
  3 h) and **150491 FloodSeason** (Asset line 1766699, Template line 1766700, GUID line 1766703, Name 1766704; `SeasonType FloodSeason`, `SeasonDuration 7200000` ms = 2 h);
  1 `SeasonPool` **150492 FloodingSeasonPool** (Asset 1766760, Template 1766761, GUID 1766764, Name 1766765): `Seasons [150490,150491]`, `LoopAfterLastSeason 1`,
  `StartSeason 150490`, `StartSeasonDuration 7200000`; 1 `SeasonFeature` **150493 FloodingConfig** (Asset 1766782, Template 1766783, GUID 1766790, Name 1766791):
  `DefaultSeasonPool 150492`, `IsAdjustingRiverHeights 1`.
- Used by **Region Egyptian (asset 149678)**, line 1674131 `<SeasonConfig>150493</SeasonConfig>` (only consumer; the
  second `<SeasonConfig>` at 1766785 is the asset's own definition).
- Each Season also switches ambient files: both list `Ambients` `amb_egypt_02` (BlendDuration 60000 ms = 60 s) and
  `amb_egypt_01` (60 s, `StartOffset 481000`); `RiverHeight 0.01` (Dry) vs `0.5` (Flood), `RiverChangeDuration
  480000` ms (8 min); `GlobalIncidentType EgyptDrySeason` / `EgyptFloodSeason`; notifications 180726/180727.
- `SeasonEffects` point to 3 gameplay Effect assets, not weather: 155616 "Effect Positive Harvest Season Productivity"
  (line 1759991), 155627 "Effect Negative Flood Season Productivity" (1760024), 182638 "Effect Mixed Flood Season
  Attributes" (1760087), each with `AffectedProfiles 41, 600069, 600070, 42`.
- Template default: `templates.xml` lines 15884–15897: Template `Season` contains
  `VisualEffectConfiguration > SnowDensity > AdditionalEffectStrengths > Item` (empty item) — a **default**, not set by
  the two shipped Season assets; `templates.xml` line 15903 SeasonFeature default `FadeInNextSeasonWhenTimeLeft 10000`.
  Readers: Season `0x1427fa170` (4,637 B; in table `0x14566af70`; `SeasonDuration` -> `+0x20`, `SeasonType` stack),
  Season/VisualEffect struct `0x1427f94e0` (940 B, called at `0x1429d4e14` in `0x1429d2ba0`), SeasonPool `0x1427fc400`
  (`StartSeason` -> `+0x2c`, `StartSeasonDuration` -> `+0x30`, `LoopAfterLastSeason` -> `+0x28`), Lua enum SeasonType
  `0x1439a26e0` (called at `0x143acd3a1`; dataset line 1225; generated `season_type.lua` `DrySeason 0, FloodSeason 1`).

### Actions/conditions, WeatherFeature, Account setting, shaders, files

- `ActionSetWeather`: exists in schema only — `properties-meta.xml` lines 6537–6546 holds only
  `ChangeMirageEffect` (Boolean) and `SetMirageEffect` (Boolean); `templates.xml` lines 1090–1093 (empty property);
  `properties.xml` lines 1465, 1815 (empty defaults); **0 lines in assets.xml** (`ActionSetWeather: 0 lines`).
  Property-name registrar `0x143ad9d00` (33,497 B; takes `ActionSetWeather`) is a property registrar, not a weather
  reader. `ConditionSeason`, `ActionOverwriteSeason`, `ActionSetNewSeasonPool`: 0 lines in assets.xml (schema/templates
  only); `ActionEnableSeasonCycle` 4 lines and `ConditionVolcanoPhaseActive` 68 lines in assets.xml (conditions/actions
  used by quests/production).
- `WeatherTypes`, `AllowedWeather`, `WeatherPreset`: `about` says "not in the settings files; in all others: in no
  text file; exe: no …". `WeatherConfigs`, `WeatherStates`: 0 lines in the five XMLs, 0 rows in census tags, 0 index
  names (`Select-String`/`index.tsv`). `WeatherTypes`/`AllowedWeather`/`WeatherPreset` census tags 0, index names 0.
  `WeatherFeature` **asset 140832** (lines 233658–233667) contains only `<Standard>` and one empty `<WindFeature />`
  (no weather presets/configs); `about WeatherFeature`: "exe: no WeatherFeature". Template `WeatherFeature` =
  `templates.xml` lines 16206–16209 (only `WindFeature />`). Wind defaults live in `properties.xml` 4623–4629
  (`WindIndicatorDecalCfg`, `ChangeAfter_Min 600000`, `ChangeAfter_Max 1200000`, `BlendDuration 120000`,
  `MaxAngleChange 90`) — wind is letter (d), not analysed further.
- `EnableWeatherEffects`: AccountSettings asset **21334** line 1484045 (`ValueBool 1`); `datasets.xml` line 24183
  (`AccountSetting` item); `properties.xml` lines 10278–10285 (default); generated `account_setting.lua`:
  `EnableWeatherEffects = 83`, `BuildGrid = 14`. Exe **`0x143abc180`** (4,850 B; called at `0x143ace419` in
  `0x143acd230`) is the AccountSetting Lua enum registrar; it loads the string `"EnableWeatherEffects"` at
  `0x143abd1a2` (`48 8D 15 4F 99 BE 01`). It does not read or apply a renderer setting.
- Shaders/files: `data/shaders/fx/environment.fx` (196,293 B) shipped: defines `EF_ASH_SNOW` (bit 5, line 132),
  `EF_DISABLE_WEATHER_FX` (bit 6, line 133, "Disable fog/snow/rain for accessibility"), `EF_DISABLE_RAIN_WETNESS`
  (bit 7), `EF_DISABLE_WEATHER_RAIN` (bit 8, line 135, "Disable rain particles from weather map");
  `WeathermapProjection` lines 439–452; rain sample lines 1099–1108 (`SampleWeathermapInterpolated(...).xyz`;
  `rainStrength *= (weatherSample.z * ((weatherSample.x > 0.0) ? 1.0f : 0.0f))`); cloud shadow weather map lines
  3015–3026. `sky.fx` (49,232 B) and `include/functions_clouds.fxh` (30,438 B) present; `functions_weather.fxh`
  **ABSENT** (0 index entries). `data/base/config/engine/posteffects/snowdrift.pfx` is a **tombstone** in
  `zz_patchfiles_150.rda` (flags=8, size=0); `datasets/weather_effect_type.lua` and `datasets/weather_preset.lua`
  tombstones too (flags=8). Present: `data/base/graphics/engine/environment/snow_0.dds` (5,636 B),
  `snowdrift.dds` (21,632 B), `rainsplash.dds` (16,512 B), `rainstreak.dds` (11,365 B),
  `library/effects/water/snow.cfg` (1,720 B), `library/effects/air/fog_cloud_01/02` cfg/bfg/ifo.
  `rdgs.CWeatherManager` Lua stub (`script.rda`, 318 B) exposes only `isValid()`; `rdgs.CEnvironmentManager` has
  `SetWeatherMap(pFileName)`, `SetMirageEffect(mirageValue)`, `SetGlobalAmbient`, `SetSunDirection`, etc.;
  `rdgs.CSeasonManager` has season controls (`ForceSeason`, `PauseSeasonCycle`, ...).
- Storm/thunder/lightning: `thunder` — index **0** entries, census tags 0, exe no, but `about thunder` reports texts_english.xml said 7 times by Text (7) (e.g. lines 19769, 93166, 97193); `storm` — index **17**
  entries: `data/base/config/online/storm.ini` & `storm_debug.ini` (2), `stone_of_storm(s)_01` bfg/cfg/ifo (6),
  `bg_worldcard_storm_0.dds` (1), `dlc03/.../sand_storm_0[12]` bfg/cfg/ifo/rdp (8). No `Storm` weather tag/element
  exists. `lightning` — index **2** (`image_graphics_lightning_540x320_0.dds`, `zeus_lightning_01.rdm`) besides the
  ambient `LightningStrength`/`LightningTimeOfDay` fields above.
- Fog: `globals.xml` `Fog` 4 values (above); `NoFog` in LIGHT config 1,073 `.cfg` files / 6,683 occurrences (all 0,
  e.g. `chemical_lye.cfg` line 2293), reader `0x1423311c0` -> light config `+0xEC` (tool-named);
  `FogBank` template (`templates.xml` line 15435) and defaults (`properties.xml` 3035/3060) and 2 assets with an empty
  `<FogBank />` in assets.xml; **0** `<Fog>`/fog density/color tags in the 101 ambient files. Other `Fog` hits are
  audio/environment-theme references (`SessionSoundConfig` 9899004 lines 73092/73793, `ENVFog`; theme 38790).
  Volumetric fog lives in the shaders (`cFogDensity`, `cFogFadeInStart` in `cbEnvironment`, environment.fx after
  line 152) and is not a shipped weather setting here.
- **Verdict (a):** weather data **is present** in Anno 117 shipped files, but there is no `WeatherPreset`/`Storm`
  system; the shipped weather is ambient-file based + `globals.xml` + weather-map texture + DLC01 volcano
  `EnvironmentEffectType2` + DLC03 Egyptian seasons (which set ambients/gameplay effects; their
  `VisualEffectConfiguration` weather fields are never set by the shipped Season assets).

## (b) `Col Ensure Weather Root` (asset 50774, DecisionRoot) — what it decides and switches

- `assets.xml` lines 821271–821300: asset **50774**, Template `DecisionRoot`, Name `Col Ensure Weather Root`
  (line 821276). `DecisionRootOutput`: three empty `<Item />` (821279–821283). `DecisionRootStartComponent`
  **50769** (line 821284). `DecisionGovernorRequest`: `RequestDescription -6910393134940645540` (texts_english:
  `"Something is going on at the Amphitheatre..."`), `RequestIcon 68769`, `RequestParticipantOrIcon Value 27075`.
- Start component **50769** "Colosseum Decision" (`Decision`, lines 820959–821078):
  Headline -6906210280568568772 = **"Ensure Weather"** (texts_english line 114718); Text -6900020073646709481 =
  `"Superstitious patrons are worried about bad weather ruining the event because ... PHILIP'S NOTES: Naumachia in the
  Colosseum would be sheltered from bad weather..."`. Options (all `Infotip 0`):
  1. -6914935102757012445 `"Perform rituals and sacrifices for the gods"` — cost product 1010017 x 20000;
     SuccessOutput `Component 50770` (821057).
  2. -6903353164313228993 `"Construct temporary shelters"` — cost product 2176 x 40; SuccessOutput `50771` (821064).
  3. -6914165604001755343 `"Don't do anything"` — no cost; SuccessOutput `50772` (821071).
- Outcome Decisions (lines 821079–821210): 50770 "Option 1 Outcome" -> `ActionEffect` `EffectAsset 50707`
  "Colosseum Effect Increase Belief" (buffs 50706 "Colosseum - Area Belief Buff"); 50771 "Option 2 Outcome" ->
  `EffectAsset 50776` "Colosseum Effect Increase Health" (buff 50775 "Colosseum - Area Health Buff"); 50772
  "Option 3 Outcome" -> `EffectAsset 50778` "Colosseum Effect Reduce Health" (buff 50777 "Colosseum - Area Health
  Debuff"). Effect assets 50707/50776/50778 carry EffectScope `Area`, SourceCategory `Wonder`, Buffs, TimedEffect `EffectDuration 1200000` ms = 1200 s = **20 min** (blocks lines 382738-382787, 382959-382983); the outcome Decision ActionEffect wrappers 50770/50771/50772 carry `StartEffect 1`, `AffectProcessingParticipant 1`, `ReadTaggedLocation PlayerIslandColosseumEventN3` (lines 821111-821116, 821156-821161, 821198-821203); 0 hits of these tags inside the three Effect asset blocks.
- **Chain / how it is entered:** only references in all extracted XMLs (`(?<![0-9])50774(?![0-9])` etc.):
  - 50774: line 821275 (own GUID) and 821264 (`<Component>50774</Component>` in asset 50773 "Tag Player Island",
    Sequence, lines 821215–821270; its `ActionTagLocation` writes `WriteTag PlayerIslandColosseumEventN3`).
  - 50773: line 821219 (own GUID) and 822688 (`<Component>50773</Component>` = StartConnector of StoryLine **50768**
    "Colosseum Decision Naumachia N3 **DEPRECATED**", lines 822677–822713, System `GovernorDecisions`).
  - 50768: **only line 822681 (its own GUID) — 0 inbound references in assets.xml**. Downstream DecisionRootOutput is
    empty (three empty Items).
- **What it decides/switches:** a narrative Colosseum governor decision ("Ensure Weather") with three options that
  would grant one of three 20-minute Colosseum area buffs (Belief +, Health +, Health -); it contains **no weather,
  climate, ambient, sky or environment-effect element**, and switches nothing in the weather system. As shipped it is
  dormant: its StoryLine is marked DEPRECATED and has no inbound reference in `assets.xml`.
- **Exe hit in `about 50774` is a FALSE POSITIVE:** `about 50774` says "used at 0x141bb61f5 in 0x141bb61a0". Bytes at
  `0x141bb61f5`: `E8 56 C6 00 00` = `call rel32` with `0x0000C656 = 50774` decimal; target =
  `0x141bb61f5 + 5 + 0xC656 = 0x141bb61fa + 0xC656 = 0x141bc2850`. Function `0x141bb61a0` (314 B) is the Lua binding
  **`RemoveElementAt`** registered at `0x141b829d0` in `0x141b82640` (`0x144b8c820(v8, 0x141bb61a0, "RemoveElementAt",
  1, 0)`); it calls weak-reference decoder `0x141bc2850` (strings "Weak reference to {} was null.",
  "halo::CPhoenixArray"); nothing to do with assets, quests or weather.

## Viewer today (only for what (a)/(b) show)

Read `rust/files/src/atmosphere_117.rs` and `rust/files/src/clouds_117.rs`:

- `atmosphere_117.rs`: search for `rain|snow|fog|season|volcano|environmenteffect|weather` (case-insensitive) = **0
  hits**. It reads only the `<physicalatmosphere>` block: `Air::read` lines **205–245** (line 206
  `document.find("physicalatmosphere")`; scale 207; sun/mie/rayleigh/ozone lines 218–223; sunirradiance/groundalbedo
  227–228; mie/rayleigh/ozone/custom lines 229–243); defaults from the exe constructor lines 186–201. So no
  `RainGust`, `Snow`, `SnowInfo`, `SnowDrift`, `RainParticles`, `RainWetness`, `LightningStrength/TimeOfDay`, globals
  `Rain`/`Fog`/`Snowdrift`/`Wetness`, season or volcano `EnvironmentEffect` is read by the atmosphere module.
- `clouds_117.rs` (line numbers re-read 2026-12-30): the only use of weather data is the **weather map** for static
  clouds. `Clouds::read` takes the weather path as argument line **316**, builds the shipped path `shipped(weather)`
  line **338** and calls `Picture::weather` at line **339**; `Picture::weather` lines **217–239** reads BC7
  red+green of the fine level and red of a coarse level — line **238**
  `Some([of(&fine, 0), of(&fine, 1), of(&coarse, 0)])` (no blue channel, which is the rain strength in
  environment.fx line 1105); `density` lines **360–381** uses `cover`, `kind`, `any` for cloud density only.
  Header lines **4–6** state the cloud pass ignores movement (`GetCloudScrollFactor of sky.fx is 0`) and there are no
  flat clouds (`positions.txt` absent). No weather effects, no rain/snow/fog, no season/volcano EnvironmentEffect,
  nothing of DecisionRoot 50774.
- Therefore today the viewer has none of (a)'s weather elements except the static weather-map cloud texture (cloud
  density only), and nothing of (b).

## Twelve checks (result)

1. Comparison direction: N/A (no arithmetic branch claimed).
2. Address is what claimed: every function cited by start (`about 0x…` gives size) and every call by call address:
   `0x1439b9ad0` (1890 B) called at `0x143acd509`; `0x142bcbc10` (1542 B) called at `0x142bcc9e3/ad1/bd4` and
   `0x142bcd4c2`; `0x142bcc300` (2580 B) called at `0x142bcd57e` & `0x142bcfec5`; `0x142bcd090` (1267 B) calls it;
   `0x141bb61a0` (314 B) call at `0x141bb61f5`; `0x1422f5d20` (5081 B); `0x142578210` (1372 B); `0x1427f94e0`
   (940 B), `0x1427fa170` (4637 B), `0x1427fc400`; `0x143abc180` (4850 B) called at `0x143ace419`; `0x143ad9d00`
   (33497 B).
3. Two numberings: `EnvironmentEffectType2` dataset Ids 0/1/2 == Lua enum 0/1/2; `EnvironmentEffectType` dataset Ids
   (SnowDensity 4, RainDensity 0, Wetness 7) != Lua enum 0/1/6; shown by row.
4. Numbers computed: call displacement `0x0000C656 = 49152+1536+80+6 = 50774`; field stride `0x70-0x48 = 0x28`,
   `0x98-0x70 = 0x28`; counts scripted and quoted; `1200000 ms = 1200 s = 20 min`; `10800000 ms = 3 h`,
   `7200000 ms = 2 h`, `60000 ms = 60 s`, `480000 ms = 8 min`.
5. Write width: bool reader `0x140400350` (`RainParticles`, `RainWetness`; byte at `+0x37c/+0x37d`), float reader
   `0x14042e8e0` (`RainGust`, `Snow`, `LightningStrength/TimeOfDay`, …), time reader `0x14042ead0` (`AtPhaseTime`),
   vector reader `0x14042c1b0`; types also stated in properties-meta (Boolean/Float/Time/Vector).
6. "There is none" counts: `thunder` index 0; `WeatherTypes/AllowedWeather/WeatherPreset/WeatherConfigs/WeatherStates`
   `about` "in no text file" + census 0 tags + index 0 names; `ActionSetWeather` assets.xml 0 lines; `SnowDensity`
   assets.xml 0 lines, `VisualEffectConfiguration` assets.xml 0 lines; `ActionSetWeather` etc. shown in 5 XMLs only
   as schema/template defaults; `Storm` weather element 0; 17 storm-named paths listed.
7. Value source: 50774 not passed as asset id anywhere; 0xC656 is rel32 displacement in `E8 56 C6 00 00`; dataset
   enum names loaded from hard-coded strings in `0x1439b9ad0`; ambient counts/value examples from shipped XML.
8. Two lists side by side: `EnvironmentEffectType` (7) vs `EnvironmentEffectType2` (3); `VisualEffectConfig`
   (16 assets, volcano VFX) vs `VisualEffectConfiguration` (property, 0 assets); `CWeatherManager` stub (only
   `isValid`) vs `CEnvironmentManager`/`CSeasonManager`.
9. All ways in/out: 50774 chain traced up (StoryLine 50768 DEPRECATED, 0 inbound) and down (Decision 50769 -> 3
   outcomes 50770/71/72 -> Effect 50707/76/78; DecisionRootOutput empty); reader 0x1439b9ad0 one caller only; readers
   0x142bcc300 two callers, 0x142bcbc10 4 call sites; `about 50774` exe hit refuted by bytes.
10. Default vs data: Season template default `VisualEffectConfiguration > SnowDensity` (templates.xml 15889–15895)
    vs 0 shipped Season assets setting it; `ActionSetWeather`/`ConditionSeason`/`ActionOverwriteSeason`/
    `ActionSetNewSeasonPool` properties/templates defaults vs 0 assets; `WeatherFeature` template default
    `WindFeature` vs asset 140832 empty; ambient record defaults in protected initializer not read.
11. Function behavior not name: `0x1422aca10` matched "Rain" via "Terrain" pass names (it is the render-pass registry,
    not an ambient reader); `0x141bb61a0` is Lua `RemoveElementAt`; `0x1439b9ad0` is enum registrar not asset reader;
    `0x143abc180` is AccountSetting enum registrar not renderer; `0x143ad9d00` is property registrar.
12. Our own code read: `atmosphere_117.rs` lines 205–245 (`Air::read`; defaults 186–201), 0 search hits for weather terms; `clouds_117.rs` lines 4–6 header, 217–239 `Picture::weather` (line 238 `Some(...)`), 313–348 `Clouds::read` (weather param 316, `shipped` 338, call 339), 360–386 `density`; cited above.

## Before DONE

### (1) Formula with numbers from a shipped file

- **EnvironmentEffect item offset:** `offset(id) = 0x48 + 0x28 * id` relative to the `EnvironmentSettings` struct.
  Check with the three dataset items and the shipped asset 145212 "Phase 3 - Winter": id 0 `FoliageDensity` ->
  `0x48 + 0 = 0x48` (call `0x142bcc9e3`), id 1 `AshDensity` -> `0x48 + 0x28 = 0x70` (call `0x142bccad1`), id 2
  `RainDensity` -> `0x48 + 0x50 = 0x98` (call `0x142bccbd4`); asset 145212 has all three blocks at lines
  1555543/1555559/1555572.
- **Asset-id false positive:** `target = call_addr + 5 + rel32` = `0x141bb61f5 + 5 + 0x0000C656` =
  `0x141bb61fa + 50774` = `0x141bc2850`; the bytes `56 C6 00 00` are `rel32`, not an asset id.
- **Timed effect:** `EffectDuration 1200000 ms / 1000 = 1200 s / 60 = 20 min` (effect 50707 line 382755, 50776
  line 382780, 50778 line 382976).

### (2) Lines I could not break after a second read (addresses/bytes; refuter pass)

- `0x141bb61f5` bytes `E8 56 C6 00 00` -> target `0x141bc2850`; `0x141bb61a0` = `RemoveElementAt` (second read
  `bytes`, `short 0x141bb61a0`, `short 0x141b82640`, `short 0x141bc2850`).
- `0x142bcc9e3` `E8 28 F2 FF FF`, `0x142bccad1` `E8 3A F1 FF FF`, `0x142bccbd4` `E8 37 F0 FF FF`,
  `0x142bcd4c2` `E8 49 E7 FF FF` all -> `0x142bcbc10`; argument registers/offsets `+0x48/+0x70/+0x98` re-read in
  `code 0x142bcc300` (`0x142bcc9df lea rcx,[r14+48h]`, short labels at `ad1/bd4`).
- `0x142bcc912` `48 8D 05 DF 88 AD 02` "EnvironmentEffect"; `0x142bcc9a8` `48 8B 15 79 D0 A8 02` table `0x145659a28`
  -> `"FoliageDensity"` (`0x14564fc30`); `0x142bcd383` `4C 8D 25 6E 7E AD 02` "EnvironmentEffect".
- `0x1439b9ad0`: `0x1439b9b54` `48 8D 15 95 EE CC 01`, `0x1439b9bea`..`0x1439b9fa2` five calls `0x144b8c690`;
  bytes `E8 C2 C5 EE FF` at `0x143acd509` -> `0x1439b9ad0`; `callers` = 1.
- `0x1422f5d20`: `0x1422f6381` `lea r8,[rsi+200h]`; `0x1422f63aa` `+204h`; `0x1422f613f` `+37Ch`;
  `0x1422f616b` `+37Dh`; `0x1422f685f` `+0A94h`; `0x1422f6888` `+0A98h`; `0x1422f6b4d/6b6e` `WeatherMap`.
- `0x142578210`: `0x14257825c/26b` `+318h`; `0x142578465/474` `+380h`; `0x1425785a4/5b3` `+344h`;
  `0x1425786a3/6b2` `+354h`.
- XML lines re-read: assets 50774 block 821271–821300; 50769 820959–821078; 50773 821215–821270; 50768 822677–822713;
  datasets 4245–4261, 355–384; properties-meta 6537–6546, 69708; templates 15889–15895; globals 68/80/87/92.

### (3) Findings count

**PROVEN 18; INFERRED 2; UNKNOWN 1** (claims 1–21 in section (a)/(b)/viewer above: PROVEN = 1–12, 14–17, 19–20;
INFERRED = 13, 21; UNKNOWN = 18; tool-named offsets from `about` not re-read as instruction bytes are marked
"tool-named"). Exact list:
PROVEN: 1 ambient fields/counts; 2 legacy Rain unread; 3 globals values/reader; 4 EnvironmentEffectType2 dataset+Lua
registrar; 5 volcano values/real reader; 6 EnvironmentEffectType numbering/schema; 7 seasons; 8 ActionSetWeather
schema/0 assets + absent weather presets; 9 EnableWeatherEffects; 10 storm/thunder/lightning; 11 fog elements;
12 shader/file presence/tombstones; 14 50774 asset fields; 15 Decision 50769 options/outcomes; 16 reference chain;
17 exe false positive; 19 atmosphere viewer; 20 clouds viewer.
INFERRED: 13 EnableWeatherEffects -> EF_DISABLE_WEATHER_FX link; 21 viewer conclusion from read code.
UNKNOWN: 18 no runtime trigger of StoryLine 50768 outside XML.

### (4) Exact address/byte table (what the code does in the engine / our viewer use / finds it again)

| Address / bytes | What it does in the engine | Viewer use | Finds it again |
|---|---|---|---|
| `0x141bb61f5` `E8 56 C6 00 00` (in `0x141bb61a0`, 314 B) | Lua binding `RemoveElementAt`: decodes weak ref via `0x141bc2850`; call's rel32 `0xC656` = 50774 only a coincidence | not used | bytes `e856c60000`; strings "Weak reference to {} was null.", "halo::CPhoenixArray"; registration at `0x141b829d0` |
| `0x141b829d0` in `0x141b82640` | registers method `RemoveElementAt` for Lua array class (`0x144b8c820(v8, 0x141bb61a0, "RemoveElementAt", 1, 0)`) | not used | string `RemoveElementAt` `0x1455140a0` |
| `0x1439b9ad0` (1890 B), call site `0x143acd509` | fills Lua enum `datasets.EnvironmentEffectType2` from dataset table + hard-coded names Invalid/FoliageDensity/AshDensity/RainDensity/Count; reads no assets | not used | text `EnvironmentEffectType2` `0x1456889f0`, `FoliageDensity` `0x14564fc30`, `AshDensity` `0x14564fc40`, `RainDensity` `0x14564fc80`, `Invalid` `0x1454d0bc0`; single caller `0x143acd230` |
| `0x143acd230` (4835 B), `0x143acd509` | startup Lua enum/property registration block (~400 calls) | not used | call `0x143acd509` |
| `0x142bcbc10` (1542 B) | reads one `EnvironmentEffect` item (`IsActive +0x0`, `FadeStartEffectStrength +0x4`, `FadeEndEffectStrength +0x8`, `MaximumValue +0xc`, `AdditionalStrengthPoints`); sub `0x142bcbac0` reads points | not used | strings `IsActive` `0x1455294a0`, `FadeStartEffectStrength` `0x1456a5680`, `FadeEndEffectStrength` `0x1456a5638`, `MaximumValue` `0x14555bcf8`, `AdditionalStrengthPoints` `0x1456a5650` |
| `0x142bcc300` (2580 B), calls `0x142bcc9e3/ad1/bd4`, `0x142bcd57e` | reads `EnvironmentSettings` (`PhaseFadeInAmbient`, `Ambients`, `LavaConfig`, `EnvironmentEffect` FoliageDensity/AshDensity/RainDensity at `+0x48/+0x70/+0x98`, `FadeInNextPhaseWhenTimeLeft`) | not used | strings `PhaseFadeInAmbient` `0x1456a5230`, `EnvironmentEffect` `0x1456a51f8`, name-pointer table `0x145659a28/a30/a38` |
| `0x142bcd090` (1267 B, 4 parts), call `0x142bcd4c2` | same reader for `ContainerValues` / `EnvironmentEffect` | not used | strings `ContainerValues` `0x14563ef18`, `EnvironmentEffect` `0x1456a51f8` |
| `0x1427fa170` (4637 B, table `0x14566af70`) | Season asset reader (`SeasonDuration +0x20`, `SeasonType`, `VisualEffectConfiguration`, `SeasonEffects`, `Ambients`, ...) | not used | strings `SeasonDuration` `0x14565c790`, `VisualEffectConfiguration` `0x14565c6f0` |
| `0x1427f94e0` (940 B, call from `0x1429d4e14`) | reads Season-like struct incl. `VisualEffectConfiguration`, `AdditionalEffectStrengths`, `ActivateVisualEffect`, `SeasonEffects`, `Ambients` | not used | strings `ActivateVisualEffect`, `EffectStrengthSeasonEnter` |
| `0x1427fc400` | SeasonPool reader (`Seasons`, `LoopAfterLastSeason +0x28`, `StartSeason +0x2c`, `StartSeasonDuration +0x30`) | not used | strings `LoopAfterLastSeason`, `StartSeason` |
| `0x1422f5d20` (5081 B) | ambient light file reader; fields in section (a); caller `0x14a3ca0a4` protected UNKNOWN | not used | tag strings `RainGust` `0x145568220`, `Snow` `0x145568214`, `RainParticles` `0x1455682f8`, `RainWetness` `0x1455682e8`, `WeatherMap` `0x145568ab8`, `LightningStrength` `0x145568b70` |
| `0x142578210` (1372 B, table `0x145598b98`) | globals.xml reader (`Wetness/Rain/Fog/Snowdrift`; offsets above) | not used | strings `StrengthNear` `0x14559bb70`, `FadeInStart` `0x145534438`, `EgyptShadowReduction` `0x14559bbe8`, `MaxPuddleness` `0x14559bb40` |
| `0x143abc180` (4850 B), `0x143abd1a2` | AccountSetting Lua enum registrar; loads `"EnableWeatherEffects"` name | not used | text `EnableWeatherEffects` `0x1456a6af8`; caller `0x143ace419` |
| `0x143ad9d00` (33497 B) | property registrar; takes `ActionSetWeather` property name | not used | property table entry `ActionSetWeather` |
| `0x1423311c0` | LIGHT config reader; `NoFog -> +0xEC` (tool-named) | not used | tag `NoFog` |
| `0x1422aca10` (6206 B) | render-pass registry (registers G-buffer/forward/water passes); matched `about Rain` only through "Terrain" in pass names | not used | pass-name strings "Terrain (G-Buffer)" etc. |

### (5) What I could not read, and why

- Protected code at/above `0x1478ed000` (not read per rule): caller `0x14a3ca060` of ambient reader `0x1422f5d20`;
  runtime consumers of the ambient record fields (RainGust/Snow/…), weather-map transitions
  (`UpdateWeatherMapInterpolated` etc.), season manager runtime, volcano phase runtime, `CEnvironmentManager` /
  `CSeasonManager` implementations — UNKNOWN.
- Runtime consumer of the structures filled by `0x142bcc300` / `0x142bcbc10` (how FoliageDensity/AshDensity/RainDensity
  reach renderer/shader constants; formulas from phase to shader) — not traced in 225A (other piece/225B; likely
  partly protected) — UNKNOWN.
- `EnableWeatherEffects` value consumer: only its enum registration found; no below-boundary renderer read found in
  225A; link to `EF_DISABLE_WEATHER_FX` is INFERRED.
- Whether any Lua script references StoryLine 50768 / DecisionRoot 50774 by GUID (we searched the extracted XMLs and
  `about 50774` only; scripts not searched) — UNKNOWN.
- Wind (letter d) and cloud/fog animation over time (letter c) not analysed here; wind docs not re-read.
- No repo file edited, so the required old-place marks (`shared/fixes/particles-and-effects.md` lines 2923, 2927;
  plan line 1331; `ANNO117-OCEAN.md` etc. if applicable) must be placed by the parent chat.

### Leads: confirmed / WRONG (2026-12-30)

- `shared/fixes/particles-and-effects.md:2927` "Reader: `0x1439b9ad0`" (volcano EnvironmentEffect): **WRONG** —
  `0x1439b9ad0` is the Lua enum registrar for `datasets.EnvironmentEffectType2`; the element reader is `0x142bcbc10`
  called from `0x142bcc300` at `0x142bcc9e3/ad1/bd4` and from `0x142bcd090` at `0x142bcd4c2` (confirmed 2026-12-30).
- `shared/fixes/particles-and-effects.md:2923` "Each [Season] has `SeasonEffects` and a `VisualEffectConfiguration`":
  **WRONG for shipped values** — 0 shipped Season assets set `VisualEffectConfiguration` (only template default
  `SnowDensity` empty item); schema exists in properties-meta lines 19355/19418 (confirmed 2026-12-30).
- Plan job 225 lead "the word weather stands in no settings element of Anno 117": **WRONG** — `WeatherMap` in 100
  ambient XML files (81 non-empty), `WeatherFeature` asset 140832/template, `EnableWeatherEffects` account setting
  (confirmed 2026-12-30).
- `particles-and-effects.md:2937` reader `0x142578210` offsets: **confirmed** for `MaxPuddleness +0x318`,
  `StrengthNear +0x380`, `FadeInStart +0x344`, `EgyptShadowReduction +0x354`; remaining offsets tool-named.
- `particles-and-effects.md:2930` ambient tags and `0x1422f5d20`: **confirmed** (RainGust +0x200, Snow +0x204,
  RainParticles +0x37c, RainWetness +0x37d, LightningStrength +0xa94, LightningTimeOfDay +0xa98, WeatherMap +0x844,
  SnowInfo +0x208, SnowDrift +0x240); `Rain` legacy tag in `bob_sreenshots_back.xml` not read (confirmed).
- `cloth-and-plants.md:127` EnvironmentEffectType order 0 SnowDensity … 7 Wetness: matches generated Lua enum, not
  dataset.xml Ids (4,0,5,1,2,3,7) — confirmed.
- `about 50774` exe use `0x141bb61f5`: **WRONG** (call displacement `0xC656=50774`) (confirmed 2026-12-30).
- `ANNO117-06-ATMOSPHERE.md:431` "bob_sreenshots_back.xml sole legacy-shaped file": consistent with our search
  (only file with legacy `<Rain>`; `about` shows `Info > Atmosphere`); not re-read fully.

### Target doc recommendation

Create **`docs/anno117/engine/rendering/ANNO117-WEATHER.md`** (new, genuinely new subject: seasons, volcano
`EnvironmentEffectType2`, ambient weather fields, globals weather, weather map/rain in shaders, `EnableWeatherEffects`,
`Col Ensure Weather Root`), and add cross-references from `docs/anno117/engine/rendering/ANNO117-06-ATMOSPHERE.md`
(§10.3 reader table) and `docs/shared/fixes/particles-and-effects.md` ("Weather: what both games ship", with the WRONG
marks above placed in place). `ANNO117-06-ATMOSPHERE.md` remains the sky/LUT record doc; weather does not fit there
wholesale.


### Job 225 (Anno 117, parent own piece) — (c) dead-time clouds/fog/lightning and (d) wind animation (2026-12-30; installed `Anno117.exe` build 390 below `0x1478ed000` + shipped `environment.fx`/`globals.xml`/`properties.xml`; raw `about`/`short`/`code`/`bytes`)

#### (c) What moves the clouds and the fog over time in Anno 117 (PROVEN below 0x1478ed000, raw `short`/`code`/`bytes` today 2026-12-30; INFERRED/UNKNOWN marked)

- **Cloud scrolls in the environment renderer `0x142571f40`** (vtable slot 10 `0x145598b18`, global `[0x1472e72e8]`, gate `b[[0x14746f0c8]+0x3c0]!=0`, clock `t = f[V+0x40]`, `V = [[0x14746f610]+0x3dc8]`). Constructor `0x142570cd0` initialises: `+0x164 = 1250.0` (`0x449c4000` at `0x142570dd7`), `+0x170 = 0.75` (`0x142570d50`), `+0x174 = 0.1` (`0x142570d5a`), and state `+0x128/+0x130/+0x138/+0x140/+0x148` = 0 (`0x142570d9f..dbb`). Per frame (before the scroll block `0x142571f40` calls `0x142573320` at `0x142571f6c`, which builds the weather-disable flags word `env+0x550` from session flags `[0x14746f0c8]+0x220` bits 0x800000000000/0x8000000000000/0x21c and `V+0x2cc/+0x414/+0x415` and env bytes `+0x7d4/+0x7d6/+0x7d7`: bits 0x10/0x20/0x40/0x80/0x100/0x200/0x1/0x2/0x4):
  - `dt = f[V+0x40] − f[env+0x168]`, stored to `+0x168` (`0x1425722b7..bf`); `P = f[env+0x164]`; `a = dt·f[env+0x128]`, `b = dt·f[env+0x12c]`; `wind = (cos θ, sin θ)` in `env+0x54/+0x58` (written by `0x142573450`, see (d)).
  - Normalized weather scroll: `f[env+0x130] = fmod(P·f[env+0x130] + a, P)/P`, `f[env+0x134] = fmod(P·f[env+0x134] + b, P)/P` (raw `0x142572265..0x142572339`, `fmodf 0x1451e0328`; `xmm15 = 0` at `0x1425720fe`). These are cbClouds `cWeatherScroll.x/.y` (field map SKY-CUBE §9.3; old lead).
  - Noise scroll (`+0x138/+0x13c/+0x140` = `cCloudNoiseScroll.xy/.z`): `x += a + 0.1·dt·wind.x`, `y += 0.1·dt`, `z += b + 0.1·dt·wind.y` (`0x142572341..0x142572399`, `+0x172`→ `xmm8 = f[env+0x174] = 0.1` at `0x14257227b`).
  - Curl scroll (`+0x144/+0x148/+0x14c` = `cCloudCurlScroll.xy/.z`): same with `0.75` (`xmm11 = f[env+0x170]` at `0x14257229d`; `0x1425723a1..0x142572410`).
  - Numeric check: `dt=0.016 s`, `strength=1`, `θ=0` → `env+0x128 = 2·1·1 = 2`, `env+0x12c = 0`; with old `+0x130=0`, `P=1250`: new `+0x130 = fmod(0 + 0.016·2, 1250)/1250 = 0.0000256`; noise `x += 0.032 + 0.1·0.016·1 = 0.0336`, `y += 0.0016`, `z += 0`.
- **Wind that drives those scrolls — `0x142573450`** (called from slot 15 `0x142572b80` at `0x142572b8d`, and from protected `0x14a399640` at `0x14a39976c`, body UNKNOWN): `θ = f[V+0x40c] + f[env+0x4c]` (`0x14257348d`); `cosf 0x1451dcec0`, `sinf 0x1451dd3c0` → `env+0x54 = cos θ`, `env+0x58 = sin θ` (`0x1425734ac/b1`); `strength = clamp((f[env+0x3c]+1)·f[V+0x410] + f[env+0x40], 0, 4)` stored `env+0x50` (`0x1425734cf..0x1425734ea`); `env+0x128 = 2·cos θ·strength`, `env+0x12c = 2·sin θ·strength` (`0x1425734f7/507`); copies to `+0x5c..+0x70` only when stored tick `i[env+0x74] == 0` (first pass; `0x142573557` `85 D2 75 28` test edx,edx; stores `0x14257355b..57e`, sets `+0x74` = current tick); afterwards the archive shifts only when `float(current) >= float(stored) + period` (`0x14257359f` `72 28 jb` return; period = 1000/f[V+0x2f8] if >0 else 5000; shift `0x1425735a1..5c4`) — not on every tick change. `f[V+0x410]` is the ambient sample's `WindStrength` (`V+0x98` record `+0x378`; reader `0x1422f5d20`); `f[V+0x40c]` is the sample record `+0x374` with no tag writer read here → source UNKNOWN (protected initialiser). `env+0x40` is the runtime strength add (gameplay `WindStrengthDelta`; old OCEAN doc lead not re-read today). `env+0x3c` is the gust (below).
- **Gust `0x142571f40` at `0x14257202b..0x1425720ae`** (re-read today): `t = fmod(float(u32(i[V+0x2c]))/50000, 125.663712 = 40π)`; `u = t·100·f[env+0x48]`; `gust = sin(u − 0.5·sin u)·f[env+0x44]·(0.5·sin(0.37)·sin(0.079) + 0.5)` stored `env+0x3c`; skipped when `(q[[0x14746f0c8]+0x220] & 0x4000000000) != 0` (line 0x14257205f). Clock: `i[V+0x2c]` (game time ms, 32-bit).
- **Weather-map switch loader `0x142504a70(P, src, dst, duration_ms)`** (short today): sets `P+0x130 = i[V+0x2c]` (fade start) and `P+0x138 = start + arg4` (end) at `0x142504bbd..bc8`; copies current Q1 texture set (`P+0x40`) into Q2 (`P+0xb8`) via `0x142504be6`; releases old planar-cloud texture `P+0x140` at `0x142504eb6` and creates the new one at `0x142504f6a`; the pending texture arrives at `P+0x248` and is moved to `P+0x158` by `0x142506be0` (`0x142506c6f`). Command 0x11c (`0x1422ec810`) calls it; weather map switch does not touch LUT fields (old Job 199 lead; not re-read today).
- **Weather-map switch/fade `0x142506be0`** (weather object `P = [[0x1472e7260]+0x20]+0x90`): `now = i[V+0x2c]`; `v = clamp((now − P+0x130)/(P+0x138 − P+0x130), 0, 1)`; `P+0xac = v`, `P+0x124 = 1 − v`; if `P+0x138 == P+0x130` → `P+0xac = 1`, `P+0x124 = 0` (`0x142506cf3..0x142506d34`). `0x142506f30` calls the map blend `0x142577fa0` with share `v = clamp((now − P+0x230)/(P+0x238 − P+0x230), 0, 1)` at `0x14250703c`, or with 1 when the interval has ended (`0x142507007`); `0x142577fa0` binds source/target textures, writes share `f[t1+0x400]=share` and `i[t1+0x408]=0`, and sets `b[V+0x3cdd]=1` at `0x142578143` (sky/SH rebuild). `0x142577df0` ("UpdateWetness") copies `i[[0x1472e72e8]+0x550]` into `i[[0x1472e72e8]+0x40c]` (`0x142577e13` loads rbx global, `0x142577e94/9a` bytes `8B 8B 50 05 00 00` / `89 8B 0C 04 00 00`; source is env renderer+0x550, not weather P) and dispatches compute effect 18 at `0x142577e8c`.
- **Lightning `0x1425735f0`** (called from `0x142571f40` at `0x142572427`): runs when baseline `f[V+0xb2c] > 0` or flash `f[env+0x27c] != 0`; if baseline <= 0 and flash == 0: `0x142573644 jbe 0x142573b8f` returns only when `i[env+0x26c]==0`, otherwise `0x14257365e` jumps to `0x142562560` (thunk onward to protected target, body not read); schedule times in `i[V+0x2c]`; ramp direction `f[+0x278]` flips to −1 when strike older than `+0x18c`, to +1 when next sub-strike time `+0x270` is passed; flash `f[+0x27c] += dt·0.08` (`dt = i[V+0x34]`) if dir > 0 else `-= dt·0.008`, clamped `[0,1]`, flips dir −1 at >=1 (`0x142573a8d..0x142573b6d`); sets `b[V+0x3cdd]=1` at `0x142573b78` while flash changes; event call id `i[env+0x198]` at `0x142573a6a` is gated by `b[env+0x274] != 0` (`0x142573a3c je skip`), `i[env+0x198] != -1` (`0x142573a4b/4f`), and `q[session+0x88] != 0`; afterwards `b[env+0x274] = 0` at `0x142573a7a`. Numeric check: `dt=16 ms`, flash=0.5, dir +1 → +1.28 → clamp 1, dir flips −1; next 16 ms → 1 − 0.128 = 0.872.
- **Fog time of day** (shipped `data/shaders/fx/environment.fx` lines 1676-1689, read today): `fadeFac = LinearStep(cFogFadeInStart, cFogFadeInEnd, cTimeOfDay.x) · LinearStep(cFogFadeOutEnd, cFogFadeOutStart, cTimeOfDay.x)`; `ComputeFogTimeOfDayMultiplier(fogType) = lerp(1 − fogType, 1, fadeFac)` (fogType 0 normal all-day fog, 1 morning-only fog). `cTimeOfDay.x` = time of day 0..1 (0.5 noon). The four fade constants come from `globals.xml` `Fog` through reader `0x142578210` (`FadeInStart` → env+0x344, `FadeInEnd` → +0x348, `FadeOutStart` → +0x34c, `FadeOutEnd` → +0x350; `0x1425785ab..0x142578637`); ctor defaults are 0.13/0.19/0.21/0.3 (`0x142570f2b..f49`), equal to the shipped globals.xml values. Mapping of renderer +0x344..+0x350 to cbEnvironment `cFogFade*` (environment.fx cbuffer lines 155-163) is INFERRED (names/values match; cbEnvironment writer not read today). `ComputeFogDensity*` returns 0 when `EF_DISABLE_WEATHER_FX` is set (line 1698). `cFogMapTexture` readers `0x1424ff9b0`/`0x142573da0` (names index); fog-map sampling code not read today → UNKNOWN.
- **Ambient record fields and how they change:** the ambient sample record at `V+0x98` (2720 bytes = `0xAA0`; reader `0x1422f5d20`/`0x1422f4720`) holds `WeatherMap`, `CloudAlbedo`, `CloudShadowIntensity(+Ngt)`, `PlanarCloudsDir`, `PhysicalAtmosphere` coefficients, rain/snow/wetness/lightning strengths and flags. No clock-driven writer of their own was found in the read code (universal absence across protected code not searched -> UNKNOWN); the per-frame change found is the ambient evaluator `0x142518d90(V+0x50)` (called from `0x142474a60` at `0x142474a99`; clock `i[V+0x2c]`; re-read today with raw `short`):
  - **Transition:** `v1 = (now − q[V+0x2078]) / (q[V+0x2080] − q[V+0x2078])` (`arg1+0x2028/+0x2030` with `arg1 = V+0x50`; start/end are **qword 64-bit** fields cleared at `0x142518ed2/d9` and read/subtracted as qwords; `now = i[V+0x2c]` is 32-bit). If `v1 >= 1`: copies the new sample `V+0x15d8` (`arg1+0x1588`) into baseline and output (`0x1451e6510(..., 2720)` at `0x142518e84`/`0x142518e9d`) and clears start/end (`0x142518ed2..d9`). If `0 < v1 < 1`: calls `0x142519a50` twice at `0x142518fe2` (weight v1) and `0x142518fcb` (weight 1-v1) (separate helper; its role beyond call sites not analysed -> UNKNOWN, U3); then weighted copies `0x1422f4ec0` at `0x142518ff9` (new sample `arg1+0x1588`, v1) and `0x142519013` (old baseline `V+0xb38` = `arg1+0xae8`, 1-v1), sum by `0x1422f5480` (`0x142519022`), output to `V+0x98` (`0x142519034` via `0x1451e6510`). If `v1 <= 0`: copies baseline `V+0xb38` and `0x142519a50` weight 1 (`0x142519055..0x142519069`).
  - **Spatial areas:** for each area record in vector `V+0x80` (`arg1+0x30`; position/radii at record `+0xaa0..+0xaac`): `d = horizontal distance to the view position`; `w = 1` if `d <= RadiusInner` (`+0xaa8`), else `w = 1 − clamp((d − RadiusInner)/(RadiusOuter − RadiusInner), 0, 1)` while `d < RadiusOuter` (`+0xaac`), else `0` (`0x142519153..0x1425191d4`); sum `S = Σw`; leftover weight `1 − S` blends the remainder (`0x1425192c1..0x1425192f3`); per-record weights go to vector `V+0x35d0` (`arg1+0x3580`, resized by `0x1404179e0` at `0x142519132`).
  - **Weighted copy / sum:** `0x1422f4ec0(sample, out, weight)` copies 2720 bytes and scales numeric fields by `weight` (e.g. `+0x200`, `+0x204`, `+0x208`, `+0x240`); `0x1422f5480(a, out, b)` copies `a` then adds `b`'s scalar fields: `+0x200 RainGust` (`0x1422f5902`), `+0x204 Snow` (`0x1422f593a`), `+0x208 SnowInfo` (`0x1422f59c3..9fd`), `+0x240 SnowDrift` (`0x1422f5abe`), `+0xa94 LightningStrength` (`0x1422f5cc6`), `+0xa98 LightningTimeOfDay` (`0x1422f5cde`). Numeric check: now=60000, start=0, end=240000 → `v1 = 0.25`; old Snow=0.4, new Snow=0.8 (only new weighted by v1 via `0x1422f4ec0`) → `0.25·0.8 + 0.75·0.4 = 0.5`. So the active ambient weather values are blended during ambient transitions and across ambient areas; the `WeatherMap` texture switches/fades separately through `0x142504a70`/`0x142506be0`/`0x142577fa0` (above). Our viewer uses none of these functions (no ambient evaluator in `rust/`).
  - **UNKNOWN:** the direct writer of the fog constants' cbEnvironment copy and of `cFogDensity/cFogHeight/cFogColorFactor` in the same cbuffer (field names environment.fx lines 155-163; values source not read today); whether any season change writes these ambient fields (CSeasonManager `0x142cd2fe0`/`0x142cd37e0` exists, effects wiring not traced).
- **Seasons/wind scheduler:** `CSeasonManager` functions named in the exe: `SwitchToNextSeason 0x142cd2fe0` (fires `OnSeasonChanged` string `0x1456d61e0` at `0x142cd3107`; calls `StartNextSeason 0x142cd37e0` at `0x142cd32e6`), `StartNextSeason 0x142cd37e0`, `StartStartSeason 0x142cd65c0`, `ForceSeason 0x142cd3420`, `UpdateSeasonalRiverHeight 0x142cd4c10`; tag/offset serializer `0x142cd0150` with tags `SeasonStartTime +0x50`, `SeasonEndTime +0x58`, `ActiveSeasonPool +0x60`, `SeasonEffectCycle +0x6c`, `CurrentSeason +0x80`, `NextSeason +0x98`, `UsedSeasons`, `ActiveSeasonEffects` (`0x142cd0150` short today; tag/offset names checked, read/write direction not independently proven). How season VisualEffectConfiguration/Snow/Rain densities reach the ambient sample was not traced → UNKNOWN (225A handles shipped Season assets).
- **Wind heading scheduler (WeatherFeature asset 140832 WindFeature block from `0x142a01b50`):** `0x143bfc830` computes clock `now` from session state (`TLS thread+0x1c0` state +0x2c; states 5/6 fallback, state 8 uses `q[+0x618]`), returns if `now < obj+0x30`; wait `r4 = 0x1482f3710(q[rng+0x48], i[block+0x18], i[block+0x20])` at `0x143bfc957` (protected helper >= 0x1478ed000, body NOT read; label randomEven and r4 semantics UNKNOWN/INFERRED); `maxrad = f[block+0x30]·0.0174532924`; `delta = uniform(-maxrad, +maxrad)` via `0x140458ad0`; sets `b[+0x28]=1`, `f[+0x20]=f[+0x38]` (start), `q[+0x10]=now`, `q[+0x18]=now + q[block+0x28]` (blend end), `f[+0x24]=wrap(f[+0x38]+delta, 2π)`, `q[+0x30]=now + r4` (next change). `0x143bfca00`: if blend flag, `share = clamp((now−start)/(end−start), 0, 1)`; shortest arc `d = wrap(target−start, 2π)`, if `d >= π` subtract `2π`; `cur = wrap(start + d·share, 2π)`; if `now >= end`, `cur = target` (`0x143bfca99..0x143bfcb81`). Shipped defaults: 225A's check of properties.xml WindFeature.

#### (d) Wind in Anno 117 and whether weather changes it
- **Direction and strength (re-read today):** `0x142573450` (see (c)) sets live direction `(cos θ, sin θ)` with `θ = V+0x40c + env+0x4c` (raw `0x14257348d`), strength `clamp((gust+1)·V+0x410 + env+0x40, 0, 4)` (raw `0x1425734cf..4ea`). `V+0x410` is the current ambient sample's `WindStrength` (sample record +0x378, reader `0x1422f5d20`; confirmed 2026-12-30); `V+0x40c` = sample record +0x374, ambient base wind angle whose source/writer was not found (**UNKNOWN**; old OCEAN doc re-read today: no tag in `0x1422f5d20`); `env+0x40` runtime strength add (`WindStrengthDelta`; old cloth doc lead, writer not re-read today -> INFERRED/UNKNOWN); `env+0x4c` live heading: constructor `0x142570cd0` also writes it — `0x14257124b` bytes `48 89 77 4C` zeroes qword `+0x4c..+0x53` (heading `+0x4c` + strength `+0x50`), `0x14257124f` sets qword `+0x54 = 1.0` (`+0x58=0`); protected `0x14a399640` at `0x14a399767` may overwrite it later (body UNKNOWN), so it is not the only writer. `gust` is the sin formula above. Heading over time comes only from the WeatherFeature WindFeature scheduler `0x143bfc830`/`0x143bfca00` (wait/delta/blend; old Job 69 lead re-read today by short).
- **Wind to the shader (re-read today):** cbPerFrame fill `0x142564bd0` (called from `0x142564460` at `0x14256447b`; `cbPerFrame = arg1+0x80`; raw `0x1425656c6..714`) reads `env+0x50/+0x54/+0x58` and `dt = f[V+0x34]·0.001`: `cAccumulatedWind.xy += (env+0x54, env+0x58)·env+0x50·dt` at `cbPerFrame+0x80/+0x84` (`0x1425656fc/714`), `cLastWindDirection` = previous `cCurrWindDirection` (`0x1425656c6`), `cCurrWindDirection = (env+0x54, env+0x58)` at `+0x88/+0x8c` (`0x1425656ce/6de`), `cCurrWindStrength = env+0x50` at `+0x98` (`0x1425656d6`), previous strength `+0x9c` (`0x1425656e6`). Numeric check: dt=16 ms (`V+0x34=16`), strength=2, θ=0 → cAccumulatedWind.x += 1·2·0.016 = 0.032. Our viewer does not use this fill (own wind constants in `rust/render`).
- **Do rain/snow/season/weather-map fields change wind?** In the read code paths no: cloud/weather scroll uses wind, not the reverse (`0x142571f40`), weather map blend `0x142577fa0`/wetness `0x142577df0`/lightning `0x1425735f0` do not write `env+0x54/+0x58/+0x50` or `+0x128/+0x12c`; ambient `RainGust`/`Snow`/`RainWetness` readers are separate fields (`0x1422f5d20`: `+0x200/+0x204/+0x37c/+0x37d`). **NOT PRESENT in read paths**; protected initialisers (`0x14a399640`, `0x14d6b31a0`) and season-effect wiring not read → **UNKNOWN** whether anything else touches the wind.
- **Our viewer today (re-read 2026-12-30):** `rust/files/src/wind.rs` reads the wind's turning/gust for both games (`Turning::of_117` lines 50-59, `Gust::Anno117` line 76, header lines 1-2); `rust/files/src/clouds_117.rs`/`daylight_117.rs` render clouds from the ambient `weathermap` (`daylight_117.rs:303` reads `own.path("weathermap")`; `clouds_117.rs:313-348` `Clouds::read` takes `weather: &str` at line 316, `shipped(weather)` at 338, `Picture::weather` at 339; `clouds_117.rs:360-386` `density` samples `[cover, kind, any]` (line 369)); no season, rain/snow density or weather-map blend animation is read/rendered in rust (grep: no `SeasonPool`/`RainParticles`/`RainWetness`/`SnowInfo`/`UseAsh`/`EnvironmentEffect` in `rust/`). Not re-read in `rust/render` beyond grep.

#### Address / byte table (what code does in Anno 117 · our viewer · finds again)
| Address · bytes | What code does (Anno 117, below 0x1478ed000) | Our viewer | Finds again |
|---|---|---|---|
| `0x142571f40` (slot 10 `0x145598b18`; cloud scroll raw `0x142572265..0x142572410`, call `0x1425735f0` at `0x142572427`) | Environment renderer per-frame update: weather-disable flags word, gust, cloud scroll/noise/curl accumulators, lightning update call | not used | vtable slot 10; global `[0x1472e72e8]`; clock `V+0x40` |
| `0x142573450` (405 B; `0x14257348d..0x142573507`) | Live wind: direction `(cos,sin)(V+0x40c+env+0x4c)` → env+0x54/+0x58, strength `clamp((gust+1)*WindStrength+delta,0,4)` → env+0x50, speeds env+0x128/+0x12c | not used | callers `0x142572b8d` (slot 15), protected `0x14a39976c`; constants 0.1/4 |
| `0x142573320` (302 B) | Builds weather-disable flags word env+0x550 from session flags `[0x14746f0c8]+0x220` bits and V+0x2cc/+0x414/+0x415, env bytes +0x7d4/+0x7d6/+0x7d7 | not used | called `0x142571f6c`; bytes `0x142573327..44d` |
| `0x1425735f0` (1457 B; `0x142573b11..b78`) | Lightning scheduler/ramp: flash += dt·0.08 or −= dt·0.008, clamp [0,1], flips at ≥1, sets V+0x3cdd=1, plays event env+0x198 | not used | called `0x142572427`; defaults from ctor fields |
| `0x142506be0` (835 B; `0x142506cf3..d34`, `0x142506c6f`) | Weather-map fade: clamp((now−P+0x130)/(P+0x138−P+0x130),0,1) → P+0xac and 1−v → P+0x124; moves pending texture P+0x248→P+0x158 | not used | weather object P=`[[0x1472e7260]+0x20]+0x90`; callers `0x1424799bf` |
| `0x142506f30` (525 B; `0x142506fad..0x14250703c`) | Calls `0x142577fa0` blend with clamp share; weather map update trigger | not used | called `0x1425d8852`; `UpdateWeatherMapInterpolated` string `0x14559ba78` |
| `0x142577fa0` (466 B; `0x142578143`) | Binds weather map blend textures and writes share, sets V+0x3cdd=1 sky rebuild | not used | callers `0x142507007`/`0x14250703c`; string `0x14559ba78` |
| `0x142577df0` (422 B; `0x142577e94/9a`) | UpdateWetness: copies `[0x1472e72e8]+0x550` to `[0x1472e72e8]+0x40c` (env renderer fields) and dispatches compute effect 18 | not used | caller `0x142506f80`; string `0x14559ba58` |
| `0x142504a70` (weather map loader; `0x142504bbd..bf9`, `0x142504eb6`, `0x142504f6a`) | Weather-map switch loader: sets P+0x130=start, P+0x138=start+duration_ms; copies Q1→Q2 texture set, releases old P+0x140 planar texture, creates new | not used | command 0x11c caller `0x1422ec810` (call `0x1422ec9b3`); string `data/base/graphics/library/ambient/planar_clouds/{}` `0x14558c500` (WeatherMap/PlanarCloudsDir tags belong to ambient reader 0x1422f5d20) |
| `0x142578210` (1372 B; table `0x145598b98`) | globals.xml reader: Wetness +0x318..+0x340, Rain +0x380..+0x394, Fog +0x344..+0x350, Snowdrift +0x354..+0x35c | not used | tag strings `StrengthNear` `0x14559bb70`, `FadeInStart` `0x145534438`, `MaxPuddleness` `0x14559bb40` |
| `0x142570cd0` (env renderer ctor; defaults `0x142570d50/d5a/dd7`, `0x142570f2b..f49`) | Constructor defaults: cloud period +0x164=1250.0, speeds +0x170=0.75/+0x174=0.1, fog fade +0x344..+0x350 = 0.13/0.19/0.21/0.3 | not used | global `[0x1472e72e8]`; vtable `0x145598ac8` |
| `0x143bfc830` (459 B) / `0x143bfca00` (417 B) | WeatherFeature wind scheduler: Wait/angle-delta schedule (`0x143bfc830`) and shortest-arc blend (`0x143bfca00`) using session clock ms | viewer `wind.rs` reads the frozen numbers but not scheduler runtime | manager tick `0x142d388e0` slots 51; `WindFeature` block `0x142a01b50` |
| `0x1422f5d20` (5081 B) | Ambient light XML reader: RainGust +0x200, Snow +0x204, RainParticles +0x37c, RainWetness +0x37d, LightningStrength +0xa94, LightningTimeOfDay +0xa98, WeatherMap +0x844 | not used (only static weather map texture via clouds_117) | caller protected `0x14a3ca0a4`; tag strings listed in 225A |
| `0x142cd2fe0` (891 B) / `0x142cd37e0` (1516 B) / `0x142cd0150` (1426 B) | CSeasonManager switch/start/serialize: OnSeasonChanged event `0x1456d61e0`; SeasonStartTime +0x50, SeasonEndTime +0x58, pools, effects, current/next season | not used | names `rdgs::CSeasonManager::SwitchToNextSeason`/`StartNextSeason`; serializer tags |

## Job 224 — Anno 1800: the weather, from its data to what one sees (2026-12-30; 224A data side + 224B draw/effects + parent own ambient checks; installed `Anno1800.exe` + shipped files)


**[`checks`, 2026-12-30: job 224, the readers and formulas read again in today's `Anno1800.exe` and in the shipped `environment.fx` / `functions_wetness.fxh`.]**

- **confirmed 2026-12-30:** the reader of one WeatherConfig `0x1421285c0` (fields at `+0/+4/+8/+0xC/+0x10/+0x18`); the choice of the
  preset `0x14028e470` (override, else 3 with the Christmas flag `0x1468c7710`, else 0) and that it starts in phase 2; the region bits
  at `0x14028efb8`; the tick `0x14028c950` (approach 0.004 for each tick); the density `0x14028ebe0`, all three phases; the blend
  of light, fog, sun and cloud `0x141e74050` with all its numbers; the four snow weights and their timer `0x141d8ba60`; the gates and
  draws of rain `0x141e33e60` and snow `0x141e33860`; in the shader `vsSnow`, `GetNewPosition`, `GetRainWindDir` and the culling in `gsRain`.
- **WRONG, 2026-12-30: "lightning only if a script raises `W+0x1c4`; activation in normal play UNKNOWN".** `0x141e74d10` (the storm step,
  each frame) raises it itself: `0x141e74d2c` compares the rain density (region's Rain + weather, kept in 0..1) with 1. At 1 the storm
  runs; below 1 it is put back (`0x141e74d38`-`0x141e74d55`) and nothing flashes. No script is needed.
  - Formula: next strike = now + 3000 + random(0..1) * (9000 - 3000) ms (`+0xdc` = 3000, `+0xd8` = 6000); one of 6 patterns with up to 8
    times each (`+0xe4 + pattern * 32`); a time counts for 300 ms (`+0xd4`); flash = clamp(flash + ms * 0.08, 0, 1) while it rises, and
    clamp(flash - ms * 0.008, 0, 1) while it falls, turning at 1 (`0x141e75215`-`0x141e752a1`). A sound event only when `+0xe0` is not -1;
    its start value is -1, so none.
  - What one sees: with the maximum densities given below (Default rain 0.3, Storm 0.5) **neither flashes**; only the presets that reach 1
    do (Apocalyptic, FirstPersonNonsense_Rain), or a region whose own Rain is 1.
- **Not said below and needed by who builds it:** a preset whose MinDensity is above 0 (Storm, Apocalyptic, FirstPersonNonsense_Rain)
  never leaves its fade-out: the counter is set to 0 each time (`0x14028ed77`) and the density is held at MinDensity, so that rain never
  stops. Only with MinDensity 0 (Default rain) does it stop, wait and begin again.
- **A lead for the UNKNOWN "exact rain RT sizes":** `vsRain` reads 16000 x 3 texels (x = id % 16000, y = id / 16000; 48000 points).
- **Not read again, so still leads:** the numbers of the shipped presets and the region table, ActionSetWeather, how the density reaches
  `W`, the wind's scheduler `0x1468c6cf0`, puddles, scattering `0x141da2ef0`, WindIndicatorDecalCfg, the fog bank, the cloud layer, the debris.

**Short answer.**
- **(a) `WeatherFeature` asset 140832** (assets.xml 737776; 6 presets in table `0x145075148`: Default, Storm, Apocalyptic, ChristmasModerate_ForceAllowSnow, FirstPersonNonsense_Rain, FirstPersonNonsense_Snow; `<WeatherStates>/Orkan/WeatherOfDoom` have 0 rows in all 24,433 text files, old note WRONG) is read by parser **`0x142129050`** (table `0x1452c0140`; PROVEN 500 B): presets at record+0x10+pr·0x80, per preset `0x14fcf4860` reads 3 `WeatherConfigs` at slot+0..+2·0x20 (table `0x145075178`: Snow 0, Rain 1, SnowRain 2; fields `MinDensityChange` +0, `MaxDensityChange` +4, `MinDensity` +8, `MaxDensity` +0xC floats; `MinTimeUntilNextDensityUpdate` +0x10, `MaxTimeUntilNextDensityUpdate` +0x18 int64 via `0x1421285c0`), `Wind` at slot+0x60 (`ChangeInterval` +0x60, `ChangeIntervalRandomDeviation` +0x68, `BlendInterval` +0x70 int64; `MaxDirectionChange` +0x78 float; only Default and Christmas have Wind blocks = 2, not one); `RainFadeOutDenominator` record+0x310 int32 = 35, `RainFadeInDenominator` +0x314 int32 = 35, `WindIndicatorDecalCfg` +0x318 heap string (`wind_direction_decal.cfg`). Session **WeatherManager** (factory `0x1402a4d80` case 142 at `0x1402a5de7`, "WeatherManager", vtable `0x145074fa8`, reached via `0x14028c100` = q[session+0x4a8]) selects preset index `pr` (word `mgr+0x68`) only when override byte `mgr+0x6a` != 0; else `pr = 3` (Christmas) when `0x1468c7710()` true (game-setup flag bit + region index 1 Moderate), else `0` Default; reload on first tick (`0x14028c950`), `ActionSetWeather 0x14153e2c0` (`0x14028f8b0`), command handlers `0x1413ffef0`/`0x141532d70`. Region parser `0x142364fd0`: `RegionID` → word region+0x18 index in `0x14519ced0` (0 Meta,1 Moderate,...), `AllowedWeather` → dword region+0x48 3-bit mask (bit 0 Snow,1 Rain,2 SnowRain); shipped only 5000000 Region Moderate and 5000001 South America have `Rain` (mask 2). `ActionSetWeather` `OnExecute 0x14153e2c0` reads 3-bit `WeatherTypes` (+0x40 via `0x14153e1e0`/`0x141bd0f50`; properties reader `0x14205a5c0` mask +0x10) and `0x14028f8b0(mgr, type or 0xffffffff)` enables entries/clears densities; mirage `0x14028fbf0` sets mgr+0xa5 and env flag 0x4000.
- **(b) Density update formula (PROVEN, 224A §4):** three entries (0 Snow,1 Rain,2 SnowRain) at mgr vector `+0x38` stride 0x48; densities live mgr+0x50 Rain, +0x54 Snow, +0x58 SnowRain. Timer `period = draw_int(RNG, MinTimeUntilNextDensityUpdate, MaxTimeUntilNextDensityUpdate)` via `0x141fa95d0` = `floor((w·(hi−lo+1))>>32)+lo` ms; when due, `step = draw_float(RNG, MinDensityChange, MaxDensityChange)` via `0x141fa9690` = `(floor((w·1000001)>>32)/1000000)·(b−a)+a`; update `0x14028ebe0`: types 0/1: count>10 → phase=(T>MinDensity); phase 1 fade-out `T -= step`, `period /= int32[record+0x310]` (RainFadeOutDenominator 35), if T<=0 phase=2; phase 0 fade-in `T += step`, `period /= int32[record+0x314]` (RainFadeInDenominator 35); type 2: phase 2→1, after 10 updates phase 1→0 with T=uniform(MinDensity,MaxDensity), phase 0 after 3 updates → phase 1 T=MinDensity; clamp T to [MinDensity,MaxDensity]. Tick `0x14028c950` moves current D toward T by at most 0.004 per tick (`0x14028cac1..cb02`), copies to mgr+0x50/+0x54/+0x58, and sends densities to env: rain op 0x105 `0x141c68540` writes `A+0x4d18 = clamp(rain,0,1)`; snow op 0x104 `0x14f8fc990` writes `A+0x4d14`; activation copies to live weather W (`q[0x1462bc7c8]`) `W+8 = clamp(A+0x4d14,0,1)` snow, `W+0xc = clamp(A+0x4d18,0,1)` rain (`0x141e965f0`/`0x141e65f90`). Numeric check from shipped Default Rain (Min 0, Max 0.3, change 0.03..0.07, times 150000..300000): step range, phase 2 wait period 150000..300000 ms; every phase 0/1 update divides period by 35 -> 150000/35=4285..300000/35=8571 ms; Default Snow starts phase 2 (first 10 timer fires undivided 10000..15000 ms, then phase 0 285..428 ms), density constant 0.9. Christmas forced snow: when 0x1468c7710 true and clock−mgr+0x60 > 0x83d600 (8,640,000 ms), entry target/current=0.5, mgr+0x54=0.5, period 11000.
- **(c) What draws rain and snow (PROVEN, 224B):** shipped `data/shaders/fx/environment.fx` (60,100 B, 1,999 lines; loaded by `0x141d8a4d0` at `0x141d8a844`, defines SNOW_CELL_SIZE 10/EXTENDS 30, RAIN_CELL_SIZE 8/EXTENDS 30, DEBRIS_CELL_SIZE 4/EXTENDS 60) with techniques way 0 `Snow` (`vsSnow/gsSnow/psSnow`, 1000 points, snow.png, `cSnowTex`), way 1 `RainParticle` (`vsRainParticle/psRainParticle`, two-MRT position/velocity textures `cRainPositions`/`cRainVelocities`, double-buffer parity `0x141d8bb90` (`+0x58=(+0x58−1)&1`)), way 2 `Rain` (`vsRain/gsRain/psRain`, 48000 points, `cRainTex` rainstreak.dds, `cSplashTex` rainsplash.dds, gust `cRainGustIntensity`, `cRainDensity`), way 3 `Debris` (64 points, debris.psd), way 4 `CloudLayer` (cloud_layer.png), way 5 `FogBank` (fog.png). Pass `RegisterPasses 0x141c389b0` registers "Transparent Environment" (`0x141c390c8` → `0x141c39780` → `0x141e32790`→`0x141e34c10` fog bank) and "CloudLayer, Rain & Snow etc." (`0x141c391f1` → `0x141c39830`: Snow `0x141e33860`, RainParticle+Rain `0x141e33e60`, Debris `0x141e34290`, CloudLayer `0x141e34820`), both passId 6/subId 21. `cbEnvironment` 108 B written by `0x141f12590` from `arg2+0x78 = state+0x88` (arg2 = state+0x10): cWeatherCellPosition, cWeatherVisibilities (snow weights `clamp((t4−k·0.25)·4,0,1)`, t4=clamp(A+0xbac+W+8)), cCloudTexCoord0/1/2 (`0x141e34820` scrolls at factors 0.01/0.008/0.006 from W+0x2c/+0x30/+0x28 and clock step `float(u32(i[A+0x3c]))/1000`), cCloudParameters, cSnowTimer, cRainGustIntensity=clamp(A+0xba8+W+0x10,0,1), cRainParticleCount=48000. Textures loaded by `0x141e739e0`: snow.png, rainstreak.dds, rainsplash.dds, cloud_layer.png, fog.png, debris.psd (rainsplash2_bump.dds is water ripple map `0x141ec3510`, not weather). cWetness=clamp(B+0xb00+W+0x14,0,1), cRainDensity=clamp(B+0xb04+W+0xc,0,1), cSkyCloudDensity, cWind* written by cbPerFrame fill `0x141e678a0`.
- **(d) What else density changes (PROVEN, 224B):** weather blend `0x141e74050(W, B=A+0xa0)` when rain/snow >0: `t2 = max(clamp(B+0xb04+W+0xc), clamp(B+0xb0c+W+8))·B+0xb10` (WeatherFogDensity); ambient/diffuse colors scale by 0.9/luma and 0.55, HorizonColor lerp toward 0.15·old + 0.85·t12·WeatherFogColor; ZenithColor toward 0.15·old + 0.68·t12·WeatherFogColor (0.80·0.85); three atmosphere scalars lerp to 0.01/3.5/0.1; SunColor rgb lerp to 0.2 and alpha to 1.0 by t2², CloudParams[0] *= 1−0.6·t2, CloudParams[1] += 0.2·t2; lightning state machine `0x141e74d10` driven by rain density and W+0xd4..+0xe0 (defaults 300/6000/3000/−1; W+0xd0=15 read by caller 0x141e74050 for flash strength; only if script raises W+0x1c4 — no shipped WeatherFeature tag; normal-play activation UNKNOWN). Wetness: `ApplyPuddles` (functions_wetness.fxh 10-41) mudFactor/accumulatedWater thresholds 1−cWetness ±0.2, albedo ×0.8, gloss→1, metallic→0, normal up; `ApplyRainRipples` (functions_water.fxh 247-280) intensity `3·strength·cRainDensity^0.33·(1−saturate(|pos−cam|/180))^3` (shader exponent 0.33, not 1/3). Sound: no direct sound/RTPC call in weather manager (vt48/vt49 on 0x1462d5ba0 unproven, I4); SessionSoundConfig reader `0x1420baa60` reads `RainRtpc` +0xc64, `SnowRtpc` +0xc68; `0x14076adb0` (120 B) resolves asset 9899004, reads `i[r2+0xc64]` (RainRtpc id), resolves parameter via `0x142024490` -> `i[+0x10]`, calls `0x144020180(q[0x1462fa080], v2, farg2)`; who passes rain density is still UNKNOWN; Wwise events UNKNOWN. Wind: WeatherFeature `<Wind>`+gust+ambient `WindStrength` via `0x141e73f10` (heading = A+0xbc8+W+0x24; strength clamp(A+0xbcc+W+0x1c+W+0x20,0.1,4)); rain/snow density does not change wind; wind feeds snow/rain/debris/clouds/water; cloud shadows use wind. Ambient `<Atmosphere>` reader `0x141c6e030` fields: SkyCloudDensity +0x3b0, Debris +0x3b4, Wetness +0x3b8, Rain +0x3bc, RainGust +0x3c0, Snow +0x3c4, WeatherFogDensity +0x3c8, WeatherFogColor +0x3cc (block offsets +0xaf8..+0xb14). **[WRONG, 2026-12-30, `checks`: the lightning needs no script; it runs by itself as soon as the rain density is 1 (`0x141e74d2c`), see the mark under "Job 224"]**
- **(e) `WindIndicatorDecalCfg`:** tag parsed by `0x142129050` into WeatherFeature+0x318 heap string (`0x1421291f6`/`0x142129234`) = `data/graphics/effects/feedback/wind_direction_decal.cfg`, a standard single-particle decal config with `wind_direction_decal.rdp` (1 particle, 28 frames, frame time 33.333 ms looped, `icon_wind_direction.psd`, Scale 3.4, Alpha 0.59, Color 0.667). **Consumer found (2026-12-30):** `0x1408ed370` (area/site effect logic, called from table entry `0x1408e4840` at `0x1408e4865`) resolves WeatherFeature 140832 and reads `q[r24+0x318]` at `0x1408ed9ef/v97`; when non-null it scans the wide-string length and passes that path (arg5) to `0x141c587d0(q[0x1462d6d58], u16(effectId), 4, arg, path, &s_b8, ...)` at `0x1408edbfb` (effect start helper: copies the string into effect object property via `vt7(..., (len+1)*2+2, arg5)` at `0x141c58886`); when WeatherFeature is absent/type 0 it uses fallback string `q[q[0x1462da328]+0x10a8]`. Exact play state/when the effect starts is still UNKNOWN (not runtime-traced); old "arrow on water" remains INFERRED.
- **Our viewer today:** no weather drawing at all in `rust/render`/`rust/files` (no rain/snow/wetness/weather fog/lightning pass; grep hits are comments/117 strings/const names only, not an 1800 weather pass); `daylight_1800.rs` reads ambient light/day curves but no weather tags (wind fields `windstrength`/`winddirection` at lines 438-439); `cloud_shadow_1800.rs` drifts cloud shadows with wind; `wind.rs` reads only Default `<Wind>` tags statically for cloth/clouds (lines 36-47); `regions.rs:172` treats WeatherFeature as a non-piece asset class; density state, AllowedWeather, ActionSetWeather, RainFade denominators, WindIndicatorDecalCfg are NOT PRESENT.
- **Not read/UNKNOWN:** command-handler packet sources writing override block (`0x1413ffef0`, `0x141532d70`) and writer of mgr+0x6a; tick cadence of slot 48 (0.004 per tick not per second); sound RTPC consumers/Wwise rain/snow events; when the `WindIndicatorDecalCfg` effect starts (consumer `0x1408ed370` known, play state not); `cbMaterialSnow.cSnowDensity` writer; exact rain RT sizes/parity semantics; `RegisterPass` body ordering; lightning activation in normal play; Arctic env parameter command semantics (call args 128/-1 known); second preset reader `0x142128b70`/`0x14fcf5470` consumer; protected 117 not involved. Old docs marked at places: water map shipped check (WRONG), cloth "Only Default has Wind" (WRONG), particles §1 offsets (WRONG/imprecise), particles lightning (partly WRONG/refined). **[WRONG, 2026-12-30, `checks`: the lightning needs no script; it runs by itself as soon as the rain density is 1 (`0x141e74d2c`), see the mark under "Job 224"]**

### Job 224A — Anno 1800 weather, data side (letter (a) and part of (d))

Date: 2026-12-30. Game: **Anno 1800 only** (installed `Anno1800.exe`, read with `tools\dev\anno_research.exe 1800 ...`; shipped files from the installed `maindata`). No Anno 117 value was used or compared. No repo file was edited; this file is scratch only.

Scope: the `WeatherFeature` reader and every tag with its field offset; which preset a session/region takes and when it changes; `ActionSetWeather`; region `WeatherTypes` / `AllowedWeather`; and the data-side part of (d): what the density/settings change through data (ambient fields, sound RTPC ids, wind fields). The drawing pass is NOT in this piece (224B). Densities' own update formulas are included because the field behaviour cannot be stated without them.

---

## 0. Answer in short (wanted letter by letter)

**(a) Reader and every tag with its field offset.**
- `WeatherFeature` (asset 140832, `assets.xml` line 737776) is read by parser **`0x142129050`** (500 B; in table `0x1452c0140`; PROVEN, §3 rows 1–9). Record base `r2` = result of `0x142015e90(assetMgr.vt3(140832))` (asset-values object).
  - `WeatherPresets`: 6 fixed child names, table `0x145075148` = `Default` (0), `Storm` (1), `Apocalyptic` (2), `ChristmasModerate_ForceAllowSnow` (3), `FirstPersonNonsense_Rain` (4), `FirstPersonNonsense_Snow` (5); each goes to **`record+0x10 + pr*0x80`** (slot 0x80 B). Missing child = copy of template slot (`0x14fcf62a0`) or zeroed default (`0x142128d70`/`0x142128760`).
  - per preset `WeatherConfigs` (`0x14fcf4860`): 3 fixed names, table `0x145075178` = `Snow` (0), `Rain` (1), `SnowRain` (2); each at **`slot+0x00 + ty*0x20`**; parsed by `0x1421285c0`:
    - `MinDensityChange` **+0x00** float (`0x140090960`→`0x14008bb90`), `MaxDensityChange` **+0x04** float, `MinDensity` **+0x08** float, `MaxDensity` **+0x0c** float, `MinTimeUntilNextDensityUpdate` **+0x10** int64 (reader `0x140090ab0`→`0x14008b9f0`), `MaxTimeUntilNextDensityUpdate` **+0x18** int64 (same int64 reader). (Old doc wrote "+0x0..0x10": WRONG/imprecise, see §6.)
  - per preset `Wind` (`0x14fcf4860`): at **`slot+0x60`**: `ChangeInterval` **+0x60** int64 (`0x140090ab0`), `ChangeIntervalRandomDeviation` **+0x68** int64, `BlendInterval` **+0x70** int64, `MaxDirectionChange` **+0x78** float (`0x140090960`). Record-relative offsets seen in scheduler `0x1468c6cf0`: `r2+pr*0x80+0x70/+0x78/+0x80/+0x88` (numbering trap: slot = record+0x10; §7, §5.6).
  - after `WeatherPresets`: `RainFadeOutDenominator` **record+0x310** int32 (`0x140090840`→`0x14008b900`, integer text formatter; `short` said float — WRONG, see §7), `RainFadeInDenominator` **+0x314** int32, `WindIndicatorDecalCfg` **+0x318** qword heap string pointer (presence `0x14008cbc0`, old freed `0x1443d6500`, string read `0x1420a1800`).
  - second path `0x142128b70`/`0x14fcf5470` reads a preset block under `ContainerValues` (`WeatherConfigs`, `Wind`) with the same field layout (called from `0x142128df0` and `0x1573982b2`; consumer not followed, P10).
- **Which preset a session takes and when it changes.** Session weather manager is class **"WeatherManager"** (constructed in factory `0x1402a4d80` case type 142 at `0x1402a5de7`, 0xC0 B, vtable `0x145074fa8`, reached via `0x14028c100` = `q[session+0x4a8]`, session `q[q:thread[0x88]+0x1580]`). Preset index `pr` (word `mgr+0x68`) is only used when override byte `mgr+0x6a` != 0; otherwise `pr = 3 (ChristmasModerate_ForceAllowSnow)` if `0x1468c7710()` is true, else `pr = 0 (Default)` (`0x14028e470`, `0x1468c6cf0`). `0x1468c7710()` = game-setup flag `b[q[q[0x1462d5b88]-8]+0x30 +0xfc] & 1` **and** current region record word `[+0x18] == 1` (= `Moderate`, index 1 in table `0x14519ced0`). Reload happens: first tick after construction (`+0xa4=1` cleared at `0x14028c9d9..0x14028c9ed` calls `0x14028e470`+`0x14028ee00`), on `ActionSetWeather` (`0x14028f8b0`→`0x14028e470`), on the session command handler `0x141532d70` (`0x141532fc8/0x141532fd0`, writes whole override block `+0x68..+0x8f`) and on the command handler `0x1413ffef0` (`0x141400313/0x14140031b`). No writer of byte `+0x6a` itself was found inside the weather manager code (only reads; writers of the block are the command handlers above; see §8).
- **Region tags:** `RegionID` string → word **region+0x18** = index in table `0x14519ced0` (0 Meta, 1 Moderate, 2 Colony01, 3 Arctic, 4 Africa, 5 Mod1, 6 Mod2, 7 Mod3), reader `0x142364fd0` (`0x14236518e 66 45 89 6E 18`); absent inherits `properties.xml` `DefaultValues/Region/RegionID=Moderate` (line 10896) → index 1 for asset 5000000. `AllowedWeather` (Flags) → dword **region+0x48** bit mask, bit = name index of `0x145075178` (0 Snow, 1 Rain, 2 SnowRain); cleared `0x142365712 41 89 7E 48`, set `0x14236587a 43 09 54 86 48` (`or [r14+r8*4+48h], 1<<idx`). `WeatherTypes` on `ActionSetWeather` = the same 3-bit meaning (bit0 Snow, bit1 Rain, bit2 SnowRain): parser `0x14153e1e0`/`0x141bd0f50` (`WeatherTypes`→**+0x40** 0x1402393f0, `ChangeMirageEffect`→**+0x44** bool, `SetMirageEffect`→**+0x45** bool); properties/export reader `0x14205a5c0` builds the 3-bit mask at **arg1+0x10**, bools +0x14/+0x15.
- **ActionSetWeather** `OnExecute` **`0x14153e2c0`** (1093 B; its own log string "rdgs::CActionSetWeather::OnExecute" @0x1451789a0): gets weather manager (`0x14028c100`); gets action record via vt slot 8 (+0x40) → pointer to the 32-bit WeatherTypes word; if `i[rax]==0` calls `0x14028f8b0(mgr, 0xffffffff)` (clears densities + rebuilds entries, nothing enabled); else for bit bx=0..2 set calls `0x14028f8b0(mgr, bx)` (clears densities `+0x50..+0x5b`, rebuilds entries via `0x14028e470`, clears env rain/snow for region to 0, enables entry with `entry+0x42==bx`: `entry+0x40=1, entry+0x28=10, entry+0x30=0`). Then if ChangeMirageEffect (vt slot 0x50) true, reads SetMirageEffect (vt slot 0x60) → `0x14028fbf0(mgr, bool)`: sets `mgr+0xa5` and adds/removes env parameter `0x4000` (mirage) for local region.

**(d) data side — what the density/settings change through data.**
- Density state of the three weather types: `mgr+0x50` = **Rain** current density, `mgr+0x54` = **Snow**, `mgr+0x58` = **SnowRain** (init 0; PROVEN, §3 rows 14–17). Each tick `0x14028c950` moves each enabled entry's current (`entry+0x14`) toward target (`entry+0x10`) by at most **0.004** (`0x14550d488`) and copies it to `+0x50/+0x54/+0x58` (type 1→+0x50, 0→+0x54, 2→+0x58).
- **Ambient/environment:** weather manager calls `0x141c5b0d0` (rain density → env opcode **0x105** → `0x141c68540` writes `A+0x4d18 = clamp(arg,0,1)`; bytes `0x141c685a3 F3 0F 11 80 18 4D 00 00`) and `0x14f8ef2d0` (snow density → env opcode **0x104** → `0x14f8fc990` writes `A+0x4d14`, store at `0x14f8fc9f3` `F3 0F 11 80 14 4D 00 00`). A = scene-settings object `[0x1462bc7d0]+0x28` or a per-region object; both fields are copied to live weather `W=q[0x1462bc7c8]` at session activation: **W+8 = clamp(A+0x4d14,0,1) (snow)** and **W+0xc = clamp(A+0x4d18,0,1) (rain)** at `0x141e965f0` (`0x141e96644..94`) and `0x141e65f90` (`0x141e66126..64`, `0x141e66282..c0`). Ambient document fields that feed the same blend: `<SkyCloudDensity>` +0x3b0, `<Debris>` +0x3b4 (bool), `<Wetness>` +0x3b8, `<Rain>` +0x3bc, `<RainGust>` +0x3c0, `<Snow>` +0x3c4, `<WeatherFogDensity>` +0x3c8, `<WeatherFogColor>` +0x3cc (float4) read by `0x141c6e030` (arg1 = block+0x748, so block offsets +0xaf8 SkyCloudDensity, +0xafc Debris, +0xb00 Wetness, +0xb04 Rain, +0xb08 RainGust, +0xb0c Snow, +0xb10 WeatherFogDensity, +0xb14 WeatherFogColor; PROVEN, §3 rows 43–45). Drawing blend `0x141e74050` (not read again here; drawing side 224B).
- **Sound:** no direct sound/RTPC call in the weather manager functions (vt48/vt49 on `0x1462d5ba0` unproven, I4). In data, `SessionSoundConfig` parser `0x1420baa60` reads **`RainRtpc` → +0xc64** (int32) and **`SnowRtpc` → +0xc68** (int32) (`0x1420bbb02 lea r8,[r14+0C64h]`, `0x1420bbb09 lea rdx,"RainRtpc"`, `0x1420bbb18 lea r8,[r14+0C68h]`); candidate consumers I saw in the field search were `0x14076adb0` / `0x140dcb0c0`, NOT read in this job → UNKNOWN (sound side is outside this piece, see §8).
- **Wind:** preset `Wind` tags feed scheduler `0x1468c6cf0` (init from `0x14028e470` at `0x14028e639` with arg2=1; next turn from tick `0x14028c950` at `0x14028cb25` with arg2=0). Fields: `mgr+0x98` next deadline, `+0xa0` current angle offset (rad), `+0xa8/+0xb0` blend start/end clock, `+0xb8/+0xbc` start/target angle; outputs go through `0x14028f750` → `0x141c5b150` (opcode 0x109) → `0x141c68670`, which writes **`W+0x24`** (`0x141c6875d F3 0F 11 41 24`) and calls `0x141e73f10` (live wind `W+0x28` strength, `+0x2c/+0x30` cos/sin; base from ambient `<WindStrength>` `S+0xbcc` and `<WindDirection>` `S+0xbc8`). Default and Christmas preset carry the 4 Wind tags; the other 4 presets inherit zeros (`0x1421286d0`) — with `ChangeInterval=0`, deviation 0, BlendInterval 0, MaxDirectionChange 0.
- **Christmas forced snow:** when `0x1468c7710()` true (Moderate + feature flag), in `0x14028ee00` when type 0 allowed and `clock(0x1443f3c94) - mgr+0x60 > 0x83d600` (8,640,000 = 2 h 24 min if ms): entry current & target = 0.5, `mgr+0x54=0.5`, `entry+0x38=clock`, `entry+0x30=11000` (0x2af8), `entry+0x28=9`, `entry+0x44=2`, `mgr+0x60=clock` (`0x14028efee..0x14028f007`).
- **Mirage:** `0x14028fbf0` sets `mgr+0xa5` and calls `0x14f8f2440(env, region, -1, 0x4000)` when on / `0x14f8f40e0(env, region, -1, 0x4000)` when off (region id from local player `0x1400ea2a0`→`0x1408949c0`/`0x1402a84a0`); region-change slots `0x14028c680`→`0x1468c6420` and `0x14028c790`→`0x1468c6a00` branch on region word `[+0x18]`: type 4 (Africa) calls `0x14028fbf0` on/off, type 3 (Arctic) calls `0x14f8f2440(..., 0x4c000009^0xb3fffff6, 494666.25f^0x48f189c8)` (exact id/param not decoded, U4).

---

## 1. Evidence counts

**PROVEN = 52** (45 address/behaviour entries in the §3 table, rows 1–47 minus duplicate row 38 and empty row 48, plus 7 formula/numeric checks in §4); **INFERRED = 5** (I1–I5, §8); **UNKNOWN = 9** (U1–U9, §7).

---

## 2. Shipped-data counts (with the commands that found them)

Commands used (from repo root, scratch `$s=C:\Users\vadim\AppData\Local\Temp\opencode\ds\data\job224a`):
- `anno_research.exe 1800 files "<steam>\Anno 1800\maindata" assets.xml --out $s\data` → 5 `assets.xml` files (main `data33.rda` 289,292,488 B + `dlc10`, `dlc11`, `dlc12`, `eoy21` scenario copies).
- `anno_research.exe 1800 files ... templates.xml properties.xml --out $s\data2`.
- `anno_research.exe 1800 census "<steam>\Anno 1800\maindata" $s\census.tsv` → **24,433 text files, 0 not read, 11,879 tags**.
- Direct scans of the extracted main `assets.xml` (single `Select-String` pass) for the exact lines below.

**Main `assets.xml` (asset 140832, lines 737773–737936; PROVEN, §2 commands above):**
- `WeatherPresets` **1** element (line 737784) with **6** child presets in this exact order:
  `Default` (line 737785), `Storm` (737815), `Apocalyptic` (737843), `ChristmasModerate_ForceAllowSnow` (737871), `FirstPersonNonsense_Rain` (737888), `FirstPersonNonsense_Snow` (737912).
  Code table `0x145075148` names, read byte-by-byte: 0 `Default` @0x14506b408, 1 `Storm` @0x14504e728, 2 `Apocalyptic` @0x145076668, 3 `ChristmasModerate_ForceAllowSnow` @0x145076698, 4 `FirstPersonNonsense_Rain` @0x145076678, 5 `FirstPersonNonsense_Snow` @0x145076608 — identical order (check #8, both lists side by side; my first read of pointer 0x145075170 as 0x145066608 was a transcription slip, actual bytes `08 66 07 45` = 0x145076608 = FirstPersonNonsense_Snow).
- `WeatherConfigs` **6** elements (lines 737786, 737816, 737844, 737872, 737889, 737913) holding **14** type configs: `Snow` 6, `Rain` 4 (absent in ChristmasModerate_ForceAllowSnow and FirstPersonNonsense_Snow), `SnowRain` 4 (absent in those two).
- tag occurrences inside asset 140832: `MinDensity` 10, `MaxDensity` 13, `MinDensityChange` 12, `MaxDensityChange` 12, `MinTimeUntilNextDensityUpdate` 14, `MaxTimeUntilNextDensityUpdate` 14; `Wind` blocks **2** (Default lines 737808–737813; ChristmasModerate_ForceAllowSnow lines 737882–737887) with `ChangeInterval` 2×900000, `ChangeIntervalRandomDeviation` 2×300000, `BlendInterval` 2×120000, `MaxDirectionChange` 2×90.
- `RainFadeOutDenominator` **35** (line 737925), `RainFadeInDenominator` **35** (line 737926), `WindIndicatorDecalCfg` `data/graphics/effects/feedback/wind_direction_decal.cfg` (line 737927).
- Example numbers of the presets (from the XML read): Default: Snow 0.9/0.9 (no change tags), 10000/15000; Rain change 0.03/0.07, MaxDensity 0.3 (no MinDensity), 150000/300000; SnowRain change 0.05/0.1 MaxDensity 0.3, 45000/75000. Storm: Snow change −0.05/0.05, 0.3/0.5, 10000/15000; Rain 0.06/0.09, 0.3/0.5, 50000/70000; SnowRain 0.06/0.125, 0.15/0.5, 45000/75000. Apocalyptic: Snow −0.05/0.05, 0.8/1, 10000/15000; Rain 0.03/0.07, 0.8/1, 50000/70000; SnowRain 0.1/0.2, 0.4/0.85, 45000/75000. ChristmasModerate_ForceAllowSnow: only Snow change 0.03/0.07, MaxDensity 0.3, 150000/300000 + Wind 900000/300000/120000/90. FirstPersonNonsense_Rain: Snow only times 60000/60000; Rain 0.2/0.2, 0.6/1, 20000/20000; SnowRain 0.1/0.2, 0.4/0.85, 60000/60000. FirstPersonNonsense_Snow: Snow 0.2/0.2, 0.6/1, 20000/20000.

**Regions (main `assets.xml`; PROVEN, §3 row 27):** 5 assets with `<Template>Region</Template>`:
| asset | line | Name | RegionID (tag) | word +0x18 | AllowedWeather |
|---|---|---|---|---|---|
| 5000000 | 1256237 | Region Moderate | absent → default Moderate (properties.xml line 10896) | 1 | `Rain` (line 1256250) = bit 1, mask 2 |
| 5000001 | 1258404 | Region South America | Colony01 | 2 | `Rain` (line 1258419) = bit 1, mask 2 |
| 5000005 | 1259952 | Meta | Meta | 0 | absent (0) |
| 160001 | 3098311 | Arctic Region | Arctic | 3 | absent (0) |
| 114327 | 3889007 | Region Colony02 | Africa | 4 | absent (0) |

`AllowedWeather` occurs **2** times in main `assets.xml` (both `Rain`). No other region names one (census: 2 files, 4 occurrences = assets.xml 2 + assetspc.xml 2).

**Actions / WeatherTypes (main `assets.xml`; PROVEN, §3 rows 24–26):**
- `<WeatherTypes>` **4** occurrences: `Snow` 1 (line 4821788, asset 105796 "QI Weather Snow"), `Rain` 3 (4821908 asset 105803 "QI Weather Rain"; 5036550 and 5036781 asset 138575 "Event18_AcidRain").
- `<ActionSetWeather>` **7** occurrences: line 4821787 (`WeatherTypes Snow`), 4821848 (`<ActionSetWeather />`, asset 105802 "QI Weather Stop"), 4821907 (`Rain`), 5036549 (`Rain`), 5036780 (`Rain`), 5037027 (`ChangeMirageEffect 1`, `SetMirageEffect 1`), 5037247 (`ChangeMirageEffect 1`, `SetMirageEffect 1`).

**Other shipped files:** the 4 scenario/DLC `assets.xml` have **0** `WeatherPresets` (counted each file). Census across all 24,433 text files (tag rows; `files` includes assets.xml + assetspc.xml + properties/templates copies):
`WeatherPresets` files 5 / occ 5; `WeatherConfigs` 2 / 12; `AllowedWeather` 2 / 4; `WeatherTypes` 2 / 6; `ActionSetWeather` 5 / 14; `WindIndicatorDecalCfg` 2 / 2; `RainFadeOutDenominator` 2 / 2; `RainFadeInDenominator` 2 / 2; `MinDensity` 2 / 20; `MaxDensity` 2 / 26; `MinDensityChange` 2 / 24; `MaxDensityChange` 2 / 24; `MinTimeUntilNextDensityUpdate` 2 / 28; `MaxTimeUntilNextDensityUpdate` 2 / 28; `ChangeInterval` 2 / 4; `ChangeIntervalRandomDeviation` 2 / 4; `BlendInterval` 2 / 4; `MaxDirectionChange` 2 / 4. **`WeatherStates` 0 rows, `Orkan` 0 rows, `WeatherOfDoom` 0 rows** (NOT PRESENT in all shipped text files, census count).
`properties.xml`: `DefaultContainerValues/WeatherFeature/WeatherPresets` empty (`<WeatherConfigs /> <Wind />`), `DefaultValues/WeatherFeature/WeatherPresets` empty; `Region` DefaultValues `RegionID` = `Moderate` (line 10896). `templates.xml` line 9231 Template `WeatherFeature` has empty `<WeatherFeature />`; Template `Region` line 20103. So every missing weather sub-tag keeps the zero default (`0x142128650`/`0x1421286d0` zeroed struct) and missing region `RegionID` inherits `Moderate`.

---

## 3. Address / byte table (what the code does, viewer use, finds again)

Legend for "viewer": our Rust (see §6). Every address also has the text/bytes that find it after a game update.

| # | Address | Bytes / text | What it does | Viewer | Finds again |
|---|---|---|---|---|---|
| 1 | `0x142129050` | 500 B; `0x142129075 48 8D 15 DC 2F 19 03 lea rdx,[0x1452bc058]` "WeatherPresets"; `0x142129082 E8 C9 31 F6 FD call 0x14008c250` | WeatherFeature parser: 6 preset slots `record+0x10+i*0x80`; calls `0x142128a80` (copy default) + `0x14fcf4860`; then `RainFadeOut/In` and `WindIndicatorDecalCfg`. Called from table `0x1452c0140` (asset property parser table). | no | text "WeatherPresets" @0x1452bc058; six table 0x145075148; calls 0x14008c250 |
| 2 | `0x142129250` → `0x14fcf62a0` | 136 B; `0x14fcf62cc` call `0x142015e90` | gets template/base asset values (`q[arg1+8]`, `+0x40`); used as default preset source | no | call 0x142015e90; reads q[arg1+8] |
| 3 | `0x142128a80` | 228 B; copies 3×0x60+0x20 bytes | copies a 0x80-byte preset slot (3 configs + wind) | no | call in 0x142129050 @0x1421290e5 |
| 4 | `0x142128d70` / `0x142128760` / `0x142128650` / `0x1421286d0` | zero-init 0x80/0x20/0x60 defaults | zeroed default preset/config/wind structs (thread-local at 0x146424b70/b90/bc0) | no | tables/copy loops |
| 5 | `0x14fcf4860` | 589 B; `0x14fcf4913 call 0x14008c250` "WeatherConfigs"; `0x14fcf4922 call 0x1421285c0`; `0x14fcf4a5c call 0x140090960` "MaxDirectionChange" | per-preset parser: 3 config slots `slot+0x00+ty*0x20` (table `0x145075178` Snow/Rain/SnowRain), Wind at `slot+0x60` (ChangeInterval +0x60, Deviation +0x68, BlendInterval +0x70 int64 via `0x140090ab0`; MaxDirectionChange +0x78 float) | no | text "WeatherConfigs" @0x1452bc070, "Wind" @0x1452bc068, "ChangeInterval" @0x1452bbfa0 |
| 6 | `0x1421285c0` | 139 B; `0x1421285dd call 0x140090960` "MinDensityChange" @0x1452bc028; ... `0x142128629 call 0x140090ab0` "MinTimeUntilNextDensityUpdate" @0x1452bbfd0 | one WeatherConfig: MinDensityChange +0, MaxDensityChange +4, MinDensity +8, MaxDensity +0xC (float); MinTimeUpdate +0x10, MaxTimeUpdate +0x18 (int64) | no | six tag strings @0x1452bc028/010/000/ff0/fd0/fb0 |
| 7 | `0x142128b70` / `0x14fcf5470` | `0x142128b91` "ContainerValues" @0x1452b20e0; `0x142128bae` "WeatherConfigs"; `0x142128c1a` "Wind"; callers 0x142128df0, 0x1573982b2 | second preset reader under ContainerValues (same 0x80 layout; config defaults `0x142128650`, wind `0x1421286d0`) | no | text "ContainerValues" |
| 8 | `0x140090840` / `0x140090960` / `0x140090ab0` | 284 B each; call `0x14008b900` (int32 text), `0x14008bb90` (float text), `0x14008b9f0` (int64 text) | generic XML number readers: int32 / float32 / int64; absent tag leaves target unchanged (tail @0x140090a40 returns without writing) | no | call targets 0x14008b900/0x14008bb90/0x14008b9f0 |
| 9 | `0x1420a1800` | 284 B; `0x14008cbc0` presence test 149 B | reads string tag into `record+0x318` (heap string; old pointer freed by `0x1443d6500`) | no | call in 0x142129050 @0x142129234; text "WindIndicatorDecalCfg" @0x1452bc120 |
| 10 | `0x142128b70` config copy path: `0x142128c5e..0x142128c94` and `0x14fcf4a23..0x14fcf4a5c` | same strings | (see row 5/7) | no | — |
| 11 | `0x1402a4d80` (case 142 @ `0x1402a5de7`) | `0x1402a5e0f lea rax,[0x1450765f8]` "WeatherManager"; `0x1402a5e3c lea rax,[0x145074fa8]`; `0x1402a5e43 mov [rbx],rax`; alloc 0xC0 via `0x1443d5968` | session manager factory; builds WeatherManager: fields `+0x38/+0x40/+0x48` vector, `+0x50/+0x54/+0x58=0`, `+0x60=0`, `+0x6a=0`, `+0x6d/0x6f/0x71=0`, `+0x78/0x80/0x88=0`, `+0x8c=0`, `+0x90=0`, `+0x98=0`, `+0xa4=1`, `+0xa5=0`, `+0xa8/+0xb0=0x7fffffffffffffff`, registers callbacks `0x14028e8d0`/`0x14028e900` | no | string "WeatherManager" @0x1450765f8; vtable 0x145074fa8; case 142 in switch 0x1402a4d80 |
| 12 | `0x145074fa8` slots 45/46/48; `0x14028c100` | `0x14028c148 mov rax,[rbx+4A8h]` | vtable of WeatherManager; slot 45 `0x14028c790`→`0x1468c6a00`, 46 `0x14028c680`→`0x1468c6420` (region changed: Africa toggles mirage via `0x14028fbf0`, Arctic env param via `0x14f8f2440`), 48 `0x14028c950` tick. `0x14028c100` returns `q[session+0x4a8]` from `q[q:thread[0x88]+0x1580]`. | no | vtable 0x145074fa8; `+0x4A8` accessor |
| 13 | `0x14028c160` | 92 B; `0x14028c17b mov qword [arg1],0x145074fa8` | WeatherManager destructor (resets vtable, frees vector `+0x38`) | no | vtable use at 0x145074fa8 |
| 14 | `0x14028c950` | 831 B; `0x14028c985 i[arg1+0x90] bit0`; `0x14028c9e5 call 0x14028e470`; `0x14028c9ed call 0x14028ee00`; `0x14028ca87 call 0x141fa95d0`; `0x14028caab movss xmm3,[0x14550d488]` (0.004); `0x14028cae9/caf5/cb02` store `+0x50/+0x54/+0x58`; `0x14028cb07 cmp rbx,[rdi+98h]`; `0x14028cb25 call 0x1468c6cf0`; `0x14028cc66 call 0x14028f750` | WeatherManager tick: reload on `+0xa4`, density timer + update call `0x14028ebe0`, smooth step 0.004 to target, write current density to `+0x50/+0x54/+0x58`, wind deadline/blend/send; early return if bitset `+0x90` bit0 set. | no | slot 48 of 0x145074fa8; table entry 0x145075128 |
| 15 | `0x14028e470` | 506 B; `0x14028e4a6 FF 50 18` vt3(140832); `0x14028e4bd call 0x142015e90`; `0x14028e4ee 44 38 63 6A cmp [rbx+6ah],r12b`; `0x14028e4f4 0F B7 4B 68 movzx ecx,word [rbx+68h]`; `0x14028e4fa call 0x14028f4b0` (→0x1468c7710); `0x14028e501 BA 03 00 00 00`; `0x14028e509 66 0F 45 CA cmovne cx,dx`; `0x14028e527 48 89 43 40` (clear vector end); `0x14028e554..0x14028e581` load config fields; `0x14028e5bf..0x14028e5d9` optional clamp of `+0x74+8ty`; `0x14028e639 call 0x14028e670`→0x1468c6cf0 | rebuilds the 3 density entries from preset `pr` of WeatherFeature 140832; each entry 0x48 B with target from config (or clamp override), current from `+0x50/+0x54/+0x58`, period 1 ms, last 0, type, phase 2, disabled; calls wind init. | no | refs string 140832 immediate `0x22620`; call 0x142015e90 |
| 16 | `0x1468c6cf0` | 613 B; `0x1468c6d80 call 0x142015e90`; `0x1468c6dda 45 8B 44 37 78 mov r8d,dword [r15+rsi+78h]`; `0x1468c6df0 49 8B 54 37 70 mov rdx,qword [r15+rsi+70h]`; `0x1468c6deb call 0x141fa95d0`; `0x1468c6e05 48 89 AF 98 00 00 00`; `0x1468c6e27 call 0x141fa9690` (init 0..2π); `0x1468c6e51 movss [rdi+0A0h],xmm0`; `0x1468c6e65 F3 41 0F 10 8C 37 88 00 00 00 movss xmm1,[r15+rsi+88h]`; `0x1468c6e6f 49 8B 9C 37 80 00 00 00 mov rbx,[r15+rsi+80h]`; `0x1468c6e81 mulss xmm1,[0x14550d4dc]` (0.0174532924); `0x1468c6e91 call 0x141fa9690`; `0x1468c6f18 mov [rdi+0B0h],rcx`; `0x1468c6f1f movss [rdi+0BCh],xmm0`; `0x1468c6f3e mov [rdi+0A8h],rax` | wind scheduler: deadline = now + max(0, ChangeInterval + uniform_int(-dev,dev)); arg2=1 init: angle = wrap(uniform_float(0,2π)); arg2=0 next turn: delta = uniform_float(±MaxDirectionChange·π/180), target = wrap(a0+delta,2π), blend start/end/target stored. Record-relative offsets +0x70/+0x78/+0x80/+0x88 (slot-relative +0x60/+0x68/+0x70/+0x78). | `rust/files/src/wind.rs` reads the 4 tags statically (Turning::of_1800), not these offsets | immediate 0x22620; tags ChangeInterval etc; constants 0x14550d4dc |
| 17 | `0x14028ebe0` | 533 B; `0x14028ec3b call 0x141fa9690` (f4 uniform min/max change); `0x14028ec40 cmp byte [rsi+8Ch],0`; `0x14028ec70 mulss xmm6,[0x14550e1b0]` (−1); `0x14028ecac..0x14028ecba` type 0/1 vs 2; `0x14028eca8..` type 2; `0x14028ed40 FF 47 28`; `0x14028ed45 83 7F 28 0A`; `0x14028ed4b..ed59` phase = T>MinDensity; `0x14028ed6f 48 8B 47 30 mov rax,[rdi+30h]`; `0x14028ed7a 48 99 cqo`; `0x14028ed81 48 63 8B 10 03 00 00 movsxd rcx,dword [rbx+310h]`; `0x14028ed88 48 F7 F9 idiv rcx`; `0x14028ed8e 48 89 47 30`; `0x14028ed94 C7 47 44 02`; `0x14028eda5 addss xmm6,[rdi+10h]`; `0x14028edb1 48 63 8B 14 03 00 00 movsxd rcx,dword [rbx+314h]`; `0x14028edb8 48 F7 F9 idiv rcx`; `0x14028eddb F3 0F 11 47 10` clamp | density update on timer: see §4 formula; uses RainFadeOut/In denominators as int32 divisors on period. | no (formula not in viewer) | constants −1 @0x14550e1b0; offsets +310h/+314h; type switch +0x42 |
| 18 | `0x14028ee00` | 1706 B; `0x14028ee77 41 80 7C 7C 6D 00` (per-type flag +0x6d+2ty); `0x14028efbe..` region bit test +0x48; `0x14028effe 41 C7 44 24 54 00 00 00 3F` (+0x54=0.5); `0x14028f0c7 call 0x141c5b0d0`; `0x14028f1cd call 0x141c5b050`→0x14f8ef2d0; `0x14028f35a call 0x141c5b0d0`; `0x14028f445/0x14028f486` | applies allowed weather per entry (override pair, preset 3/Christmas, else region `AllowedWeather` bit), enables/disables entry, Christmas forced 0.5 snow, sends densities per type (Snow: rain 0 + snow; Rain: snow 0 + rain; SnowRain: both same). | no | calls 0x141c5b0d0 / 0x141c5b050; region check 0x142026190 |
| 19 | `0x14028f8b0` | 828 B; `0x14028f8d6 4C 89 61 50` (clear +0x50..+0x57); `0x14028f8da 44 89 61 58`; `0x14028f8de call 0x14028e470`; `0x14028f9a5 call 0x141c5b0d0`; `0x14028fbb0 66 44 39 78 42 cmp [rax+42h],r15w`; `0x14028fbb7 C6 40 40 01`; `0x14028fbbb C7 40 28 0A 00 00 00`; `0x14028fbc2 4C 89 60 30` | weather-type switch: clears all three densities, rebuilds entries, clears env densities for region, then enables entries of type `arg2` with counter 10 and period 0 (next update immediate). arg2=0xffff matches no entry (stop). | no | callers 0x14153e2c0, 0x141603d50 |
| 20 | `0x14028f750` | 350 B; `0x14028f881 call 0x141c5b150` | sender: packs current wind sample (clock ±100) into env opcode 0x109 for local region (or direct `0x141c68670`) | no | call 0x141c5b150 |
| 21 | `0x141c5b0d0` / `0x141c5b150` / `0x14f8ef2d0` | 123/172/123 B; `0x141c5b0fd t1.vt6(t1,261)`; `0x141c5b17a t1.vt6(t1,265)`; `0x14f8ef2fd t1.vt6(t1,260)`; fallbacks `0x141c68540` (writes A+0x4d18 clamp), `0x141c68670` (writes W+0x24 @0x141c6875d), `0x14f8fc990` (writes A+0x4d14 @0x14f8fc9f3) | environment-effect senders: opcodes 261 rain density, 260 snow density, 265 wind sample; per-region object if present (`q[env+0x70]+region*8`), else direct write. | viewer reads W+0x28/+0x2c/+0x30 elsewhere (cloud_shadow); not these funcs | immediate 261/265/260 in vt6 calls; fallback targets |
| 22 | `0x141c68540` | 108 B; `0x141c685a3 F3 0F 11 80 18 4D 00 00 movss [rax+4D18h],xmm0`; clamp min/max 0..1 | opcode 0x105 handler: `A+0x4d18 = clamp(rainDensity,0,1)` | no | store bytes; constant 1 @0x14550d868 |
| 23 | `0x141c68670` | 274 B; writes `W+0x24` @0x141c6875d, calls `0x141e73f10` @0x141c68762 | opcode 0x109 handler: blends wind angle samples by session clock and writes angle offset `W+0x24`, then updates live wind (cos/sin, strength). | no (viewer uses W fields for cloud shadow) | W global 0x1462bc7c8; call 0x141e73f10 |
| 24 | `0x14153e2c0` | 1093 B; `0x14153e5e0 call 0x14028c100`; `0x14153e5f7 41 FF 50 40 call [r8+0x40]`; `0x14153e600 83 3C 88 00 cmp dword [rax+rcx*4],0`; `0x14153e614 call 0x14028f8b0`; `0x14153e649 0F A3 D0 bt eax,edx`; `0x14153e654 call 0x14028f8b0`; `0x14153e668 41 FF 50 50 call [r8+0x50]`; `0x14153e675 41 FF 50 60 call [r8+0x60]`; `0x14153e67e call 0x14028fbf0` | ActionSetWeather OnExecute (see §0). Log call `0x14153e524` uses source path `D:\Projects\Anno7\Source\Components\GameSession\Actions\ActionSetWeather.cpp` and "rdgs::CActionSetWeather::OnExecute". | no | strings @0x145178950/0x1451789a0; table 0x1451afac0 |
| 25 | `0x14153e1e0` / `0x141bd0f50` | 112/100 B; `0x14153e1fe call 0x1402393f0` "WeatherTypes" @0x1451db4a8 → arg1+0x40; `0x14153e214 call 0x140099a40` "ChangeMirageEffect" @0x1451db4b8 → +0x44; `0x14153e22a` "SetMirageEffect" @0x1451db4d0 → +0x45 | ActionSetWeather readers (asset/template record layout); 0x141bd0f50 same without +0x48 tail; both call `0x140a92670(arg1,arg2)` base action parser (not read further). | no | tag strings @0x1451db4a8/b8/d0 |
| 26 | `0x14205a5c0` | 930 B; `0x14205a612 call 0x14008cbc0` "WeatherTypes"; `0x14205a62d call 0x140077b40`; `0x14205a632 i[arg1+0x10]=0`; loops table 0x145075178 (`0x14205a6b0 q[v6*8+0x145075178]`); bools `0x14205a7...` to +0x14/+0x15 | properties/export default-values reader: splits `WeatherTypes` string, builds 3-bit mask at +0x10 (bits 0..2), ChangeMirageEffect +0x14 bool, SetMirageEffect +0x15 bool. | no | immediate 0x145075178; tag string; table 0x1452aa470 |
| 27 | `0x142364fd0` | 11884 B; `0x142365075 call 0x140077b40` "RegionID" @0x1452f7ce0; `0x1423650e3 mov r14,[rcx+rax*8+0x519CED0h]`; `0x14236518e 66 45 89 6E 18 mov word [r14+18h],r13w`; `0x142365712 41 89 7E 48` (clear flags); `0x142365703 call 0x140077b40` "AllowedWeather" @0x1452f7da0; `0x14236587a 43 09 54 86 48 or [r14+r8*4+48h],edx` | Region parser (large asset Region record): RegionID string → index 0..7 word `+0x18` (default inherits); AllowedWeather Flags → bit mask `+0x48` (bit = index in 0x145075178, 0..2). Other region tags read in same function (Amberte, Trees, etc.; not this piece). | no | tag strings @0x1452f7ce0 / 0x1452f7da0; table 0x14519ced0; table 0x145075178 |
| 28 | `0x142026290` / `0x142026190` | 253 B each; call `0x14209ef50(arg1+8,&s_58,&home_8)` with size 704 / 703 respectively | accessors returning record pointers: 0x142026290 → object with GUID `+0x10` (region asset); 0x142026190 → region record. Used by 0x14028ee00 and 0x1468c7710. | no | size immediates 704/703; call 0x14209ef50 |
| 29 | `0x1400ea2a0` / `0x1408949c0` / `0x1402a84a0` | call chain in 0x14028ee00 @0x14028ef60..0x14028efa6 | local player → current region entity / region id; exact rules not decoded here (used only as routed by 0x14028ee00). | no | call addresses in 0x14028ee00 |
| 30 | `0x1413ffef0` (via `0x14152ab30`) | `0x141400281..0x141400313`: compares packet `u8(v23>>16)` with `b[r6+0x6a]` and `s_98` with `w[r6+0x68]`; `0x1414002f4 v[r6+0x68]`, `0x1414002fd v[r6+0x78]`, `0x141400307 d[r6+0x88]`; `0x141400313 call 0x14028e470`; `0x14140031b call 0x14028ee00`; caller `0x14152ab30` 646 B | session command handler: for packet u16(arg2)<=15, i16(arg3)=6 (branch 0x141400101) copies preset + per-type override block into WeatherManager `+0x68..+0x8f`, then reloads entries and applies. Exact packet source/caller not traced. | no | compares +0x6a/+0x68; calls 0x14028e470/0x14028ee00 |
| 31 | `0x141532d70` | 777 B; `0x141532eec call 0x14028c100`; `0x141532f68 cmp w[t7],5`; `0x141532f9f w[&s_a8+ty*2+0x4c]=257`; `0x141532faa v[r4+0x68]`, `0x141532fb3 v[r4+0x78]`, `0x141532fbd d[r4+0x88]`; `0x141532fc8 call 0x14028e470`; `0x141532fd0 call 0x14028ee00` | session command handler (same family, from `0x1402aa9b0`): builds override block from two packet words (preset 0..5 and type 0..2; pair set to 0x0101 = bytes flag 1, value 1), writes `+0x68..+0x8f`, reloads/applies. Exact meaning of pair/fields inferred only from layout (I1). | no | calls 0x14028c100/0x14028e470/0x14028ee00; immediates 257/0x4c |
| 32 | `0x14028cc90` | 6078 B; `0x14028d228` displays preset name (table 0x145075148, "WeatherPreset: " @0x145076818); reads `+0x68/+0x6a/+0xa5/+0x90`; calls 0x1468c7710; strings `SetChangeWind()`, `ToggleWindRender()`, `Toggle Mirage Effect`, `Rain & Snow` | debug panel of WeatherManager (read-only display + debug toggles in this function; no direct write to `+0x68/+0x6a` found here). Not called in normal play unless debug UI opened. | no | strings @0x145076818 / 0x145076718 / 0x145076740 |
| 33 | `0x141603d50` | 45 B; `0x141603d58 call 0x14028c100`; `0x141603d72 call 0x14028f8b0(r2,u16(arg1))` | thin wrapper: callers 0x140361240 / 0x1415ec380 "use" it as callback; sets a weather type by u16 arg. | no | call chain 0x14028c100→0x14028f8b0 |
| 34 | `0x14028fbf0` | 192 B; `0x14028fc0e b[arg1+0xa5]=arg2`; `0x14028fc62 call 0x14f8f2440(...,0x4000)`; `0x14028fca0 call 0x14f8f40e0(...,0x4000)` | mirage on/off: stored at `mgr+0xa5`; sends/removes env flag 0x4000 for local region. | no | immediate 0x4000; byte +0xa5 |
| 35 | `0x14028c680`→`0x1468c6420`, `0x14028c790`→`0x1468c6a00` | 298/295 B; `0x1468c64a6 call 0x142026190`; region type `w[r4+0x18]`: 3→`0x14f8f2440`, 4→`0x14028fbf0(1)`; 0x1468c6a00 type 4→`0x14028fbf0(0)` | vtable slots 46/45: region-type change side effects (Africa mirage on/off; Arctic env parameter). Exact Arctic parameter expression `0x4c000009^0xb3fffff6`, `494666.25f^0x48f189c8` not simplified/decoded (U4). | no | vtable slots 45/46; call 0x142026190 |
| 36 | `0x14028f4b0` | 34 B; tail-call `0x1468c7710` | wrapper called from 0x14028e470, 0x14028ee00, 0x1468c6cf0, 0x14028cc90. | no | call 0x1468c7710 |
| 37 | `0x1468c7710` | 174 B; reads `q[0x1462d5b88]`, `0x1462da330`; `(b[q[v1+0x30]+0xfc]&1)`; region lookup `0x142026290`/`0x142026190`; `w[r5+0x18]==1` | returns true when game-setup flag bit set AND current region is index 1 (Moderate); selects Christmas preset 3 and snow allowance. Flag name at +0xfc not read (U3). | no | q[0x1462d5b88]; region word +0x18 vs 1 |
| 38 | `0x14028ebe0` (already row 17) | — | — | — | — |
| 39 | `0x141fa95d0` | 93 B; body `((i[arg1 + i[arg1]*4 + 8] * (arg3 - arg2 + 1)) >> 32) + arg2`; calls `0x141fa9710` | integer uniform RNG draw in [arg2,arg3] inclusive from 32-bit state word (state struct from `0x1402667e0()+0x38`). | no | call 0x141fa95d0; formula line |
| 40 | `0x141fa9690` | 118 B; `*1000001 (0xf4241) >>32 /1000000 *(b-a)+a`; 1000000 @0x14550e004 | float uniform draw [a,b] from 32-bit state word (two constants 1000001 and 1000000). | no | constants 0xf4241 / 0x14550e004 |
| 41 | `0x141fa9710` | 35 B | advances the RNG state word (LCG-looking; exact seed formula not decoded here, state update proven by call sites; state layout 0x38 in object 0x1402667e0). | no | call 0x141fa9710 |
| 42 | `0x1420baa60` | 4718 B; `0x1420bbb02 4D 8D 86 64 0C 00 00 lea r8,[r14+0C64h]`; `0x1420bbb09 48 8D 15 50 A8 1F 03 lea rdx,[0x1452b6360]` "RainRtpc"; `0x1420bbb13 call 0x140090840`; `0x1420bbb18 lea r8,[r14+0C68h]`; `0x1420bbb29 call 0x140090840` "SnowRtpc" | SessionSoundConfig parser (asset 9899004 per sound.md, not re-read): `RainRtpc` +0xc64 int32, `SnowRtpc` +0xc68 int32. Consumers not read: field hits `0x14076adb0`, `0x140dcb0c0` (U2). | no | strings "RainRtpc" @0x1452b6360 / "SnowRtpc" @0x1452b6350; offsets +0xC64/+0xC68 |
| 43 | `0x141c6e030` | 1503 B; `0x141c6e175 call 0x140090960` "Wetness" @0x1450e0638 → arg1+0x3b8; `0x141c6e18b` "Rain" @0x14507658c → +0x3bc; `0x141c6e1a1` "RainGust" @0x1451e8bc0 → +0x3c0; `0x141c6e1b7` "Snow" @0x145075d00 → +0x3c4; `0x141c6e1cd` "WeatherFogDensity" @0x1451e8be8 → +0x3c8; `0x141c6e1e3 call 0x141ceeed0` "WeatherFogColor" @0x1451e8bd8 → +0x3cc; Debris +0x3b4; SkyCloudDensity +0x3b0 | ambient `<Atmosphere>` reader (arg1 = ambient block+0x748; so block fields +0xb00/+0xb04/+0xb08/+0xb0c/+0xb10/+0xb14); called from `0x141c70b20` @0x141c71346. These are the ambient document's weather numbers that the env/weather blend reads (drawing side 224B). | ambient docs read in `daylight_1800.rs` (other fields; wind lines 421-422) | tag strings 0x1450e0638 etc. |
| 44 | `0x141c70b20` | 3783 B; calls 0x141c6e030 @0x141c71346; uses `RainTintEnabled` @0x141c70cc3 | CAmbientSettings reader (61 tags; old map §J). RainTintEnabled is one ambient tag (block+0x89) | daylight_1800 reads ambient doc fields it knows | tags @0x1451e89c0 |
| 45 | `0x141e965f0` / `0x141e65f90` | `0x141e965f0` 173 B reads A+0x4d14/4d18 (`0x141e96644`, `0x141e9665c` maxss), writes W+8/W+0xc; `0x141e65f90` 1104 B reads `0x141e66126..64`, `0x141e66282..c0` | activation paths copying ambient env snow/rain base into live weather W (W+8 snow, W+0xc rain). Field search of 0x4d14/0x4d18: only these two functions (plus unrelated stack hits and the writer `0x141dbb0c6`). | no | globals 0x1462bc7c8 / 0x1462bc7d0; offsets 4D14h/4D18h |
| 46 | `0x1413ffef0` / `0x141532d70` (rows 30–31) | — | override-block command writers | no | — |
| 47 | `0x14028cc90` (row 32) | — | debug panel | no | — |
| 48 | `0x14028d70`? (none) | — | — | — | — |

Instruction-byte citations needed for old leads (copied from `code` dumps):
- `0x142129050`: `0x142129075 48 8D 15 DC 2F 19 03`, `0x142129082 E8 C9 31 F6 FD`, `0x1421291be 4D 8D 84 24 10 03 00 00`, `0x1421291c9 48 8D 15 70 2E 19 03`, `0x1421291e0 E8 54 76 F6 FD`, `0x142129204 49 8B 8C 24 18 03 00 00`, `0x14212920c 49 C7 84 24 18 03 00 00 00 00 00 00`.
- `0x1421285c0`: `0x1421285d3 48 8D 15 4E 3A 19 03`, `0x1421285dd E8 7E 83 F6 FD`, `0x1421285e2 4C 8D 43 04`, `0x142128608 4C 8D 43 0C`, `0x14212861b 4C 8D 43 10`, `0x142128622 48 8D 15 A7 39 19 03`, `0x142128629 E8 82 84 F6 FD`.
- `0x14fcf4860`: `0x14fcf48d6 41 89 06` (copy config), `0x14fcf4913 E8 38 79 39 F0`, `0x14fcf4922 E8 99 3C 43 F2`, `0x14fcf492d 48 8D 15 44 08 38 F5` (config names table), `0x14fcf4a23` call `0x140090ab0`.
- `0x14028e470`: `0x14028e4a6 FF 50 18`, `0x14028e4bd E8 CE 79 D8 01`, `0x14028e4ee 44 38 63 6A`, `0x14028e4f4 0F B7 4B 68`, `0x14028e4fa E8 B1 0F 00 00`, `0x14028e509 66 0F 45 CA`, `0x14028e554 F3 0F 10 49 04`, `0x14028e55d F3 0F 10 01`, `0x14028e561 F3 0F 10 51 08`, `0x14028e5d6 0F 28 D1` (clamp max), `0x14028e639 E8 32 00 00 00`.
- `0x14028ee00`: `0x14028ee77 41 80 7C 7C 6D 00`, `0x14028ee7f 41 0F B6 44 7C 6C`, `0x14028efae 0F 84 E1 04 00 00`, `0x14028effe 41 C7 44 24 54 00 00 00 3F`, `0x14028f0c7 E8 04 C0 9C 01`, `0x14028f1cd E8 7E BE 9C 01`.
- `0x14028f8b0`: `0x14028f8d6 4C 89 61 50`, `0x14028f8da 44 89 61 58`, `0x14028f8de E8 8D EB FF FF`, `0x14028f9a5 E8 26 B7 9C 01`, `0x14028fbb0 66 44 39 78 42`, `0x14028fbb7 C6 40 40 01`, `0x14028fbbb C7 40 28 0A 00 00 00`, `0x14028fbc2 4C 89 60 30`.
- `0x14153e2c0`: `0x14153e5e0 E8 1B DB D4 FE`, `0x14153e5f7 41 FF 50 40`, `0x14153e600 83 3C 88 00`, `0x14153e614 E8 97 12 D5 FE`, `0x14153e649 0F A3 D0`, `0x14153e654 E8 57 12 D5 FE`, `0x14153e668 41 FF 50 50`, `0x14153e675 41 FF 50 60`, `0x14153e67e E8 6D 15 D5 FE`.
- `0x142364fd0`: `0x14236518e 66 45 89 6E 18`, `0x142365712 41 89 7E 48`, `0x142365703 48 8D 15 96 26 F9 02`, `0x14236587a 43 09 54 86 48`.

---

## 4. Formulas whole, with units and numeric checks from the shipped file

All formulas are copied from `short`/`code` at the addresses given. Variables: `D` = density in 0..1 (unitless fraction; clamped to the config's MinDensity..MaxDensity); `T` = target density; `period` = time until next density update in **milliseconds** (int64); `clock` = session clock in ms (session kind 7 q[session+0x518], else `q[0x1462bc248]+0x78+0x64`).

### 4.1 Uniform integer draw (timer) — `0x141fa95d0` (PROVEN, §3 row 39)
```
draw_int(w, lo, hi) = floor( (w * (hi - lo + 1)) >> 32 ) + lo        // w = 32-bit RNG state word, lo/hi signed int32
```
Check with Default Rain `lo=150000, hi=300000` (lo/hi are int32 from record +0x18/+0x20 on entry):
- w=0 → 0 + 150000 = **150000 ms**
- w=0x80000000 → floor(2147483648·150001 / 2^32) + 150000 = 75000 + 150000 = **225000 ms**
- w=0xFFFFFFFF → floor(4294967295·150001 / 2^32) + 150000 = 150000 + 150000 = **300000 ms**
So result is in [MinTime, MaxTime] inclusive; with Default Rain 150000..300000 ms. Window 150000..300000 is the max deviation 150000 ms around the midpoint 225000 ms.

### 4.2 Uniform float draw (density change / wind angle) — `0x141fa9690` (PROVEN, §3 row 40)
```
u = floor( (w * 1000001) >> 32 ) / 1000000          // = floor((w*0xf4241)/2^32)/1e6 in [0,1]
draw_float(w, a, b) = u * (b - a) + a
```
Constants: 1000001 = 0xf4241, 1000000 @0x14550e004, formula `... float(...)/1000000 * (farg3-farg2) + farg2`.
Check Default Rain delta `a=0.03, b=0.07`:
- w=0 → u=0 → **0.03**
- w=0x80000000 → (0x80000000·0xf4241)>>32 = 500000 → u=0.500000 → 0.5·0.04+0.03 = **0.05**
- w=0xFFFFFFFF → 1000000/1000000 = 1.0 → **0.07**
MaxDirectionChange uses the same draw with `a = -90·0.0174532924 = -1.5707963 rad`, `b = +1.5707963 rad` (90° = 1.5707963 rad; constant 0.0174532924 at 0x14550d4dc).

### 4.3 Density update when the timer fires — `0x14028ebe0` (PROVEN, §3 row 17)
Called from tick `0x14028c950` at `0x14028ca99` when `clock - entry+0x38 > entry+0x30`; before that tick set `entry+0x38 = clock` and `entry+0x30 = draw_int(RNG, MinTime, MaxTime)`.

**Common first step** (all types, 0x14028ec3b):
```
step = draw_float(RNG, entry+0x00 MinDensityChange, entry+0x04 MaxDensityChange)     // may be negative
```
Then if `b[mgr+0x8c] != 0` (debug branch, default 0; no writer found, `0x14028ec40..0x14028eca3`):
```
if ((w*2)>>32) == 1: step = -step          // 50% sign flip (0x14028ec5e..0x14028ec70, mulss by -1 @0x14550e1b0)
T += step; clamp T to [MinDensity, MaxDensity]; count++
phase = 2
```
**Normal branch `b[mgr+0x8c]==0`:** switch on `entry+0x42` weather type (0 Snow, 1 Rain, 2 SnowRain):
- **type 0 or 1 (Snow, Rain)** (`0x14028eca8 cmp ax,1; jbe 0x14028ed40`):
```
count = count + 1
if count > 10:                       // cmp [rdi+28h],0Ah; jbe skip  (0x14028ed45)
    phase = (T > MinDensity) ? 1 : 0 // 0x14028ed4b..0x14028ed59 (seta al; cmp T, [rdi+8])
    count = 0
if phase == 1:                       // fade-out
    T = T - step
    period = period / (int32)[record+0x310 RainFadeOutDenominator]   // 64-bit idiv, 0x14028ed81..0x14028ed8e
    if T <= 0: phase = 2             // comiss 0,T; jb stay; else phase=2 (0x14028ed8b..0x14028ed94)
else if phase == 0:                  // fade-in
    T = T + step
    period = period / (int32)[record+0x314 RainFadeInDenominator]    // 0x14028edb1..0x14028edbb
// phase 2: nothing
clamp T into [MinDensity, MaxDensity]  // 0x14028edbf..0x14028eddb: if MinDensity > T: T=MinDensity; if T > MaxDensity: T=MaxDensity
```
- **type 2 (SnowRain)** (`0x14028eca8..0x14028ed3e`): no division of period.
```
count = count + 1
if phase == 2: phase = 1
else if phase == 1:
    if count >= 10: count = 0; phase = 0; T = draw_float(RNG, MinDensity, MaxDensity)  // 0x14028ed02 call 0x141fa9690
else if phase == 0:
    T = T + step
    if count >= 3: count = 0; phase = 1; T = MinDensity (raw i[rdi+10h]=i[rdi+08h], 0x14028ed2c..0x14028ed3b)
clamp T into [MinDensity, MaxDensity]
```
Numeric checks from asset 140832:
- **Default Rain**: MinDensityChange 0.03, MaxDensityChange 0.07, MaxDensity 0.3, MinDensity tag absent → 0 (defaults 0); times 150000/300000; denominators 35/35.
  - start T=0 (clamped), current in mgr+0x50=0. First update: count 1 (<=10), phase 2 → nothing; repeats 10 updates. Update 11: count=11 >10 → `phase = (T(0) > MinDensity(0)) = 0`, count=0; phase 0 → T=0+step (0.03..0.07); period = draw_int(150000,300000)/35 = **4285..8571 ms** (e.g. 300000/35 = 8571 int; 150000/35 = 4285). This repeats every drawn/35 ms with T clamped at MaxDensity 0.3 (≈5 steps: 0.3/0.07 = 4.29 → 5..10 steps); then 11 updates at T=0.3, each phase-0 update divides the drawn period by 35 (`0x14028edbb`) -> 4285..8571 ms each (11 updates ≈47–94 s, not 150–300 s each); then count>10 gives phase=1, T drops by step and period /35 on every fade update until T ≤ 0 → phase=2 and clamp T=0; phase 1 resets count=0 (`0x14028ed77`) every fade-out update. Range T = [0, 0.3]; phase 2 wait period 150000..300000 ms; phase 0/1 update periods 4285..8571 ms each. Density change per fade step 0.03..0.07.
- **Default Snow**: MinDensity 0.9, MaxDensity 0.9, change tags absent → 0; times 10000/15000; entries start phase=2 (`0x14028e58b C7 45 EC 02 00 00 00`, count 0) so the first 10 timer fires take the phase-2 path with undivided period draw_int(10000,15000) = 10000..15000 ms; update 11 count>10 sets phase=(0.9>0.9)=0, count=0; from then phase-0 updates divide period by 35 -> **285..428 ms** each (10000/35=285; 15000/35=428); step=0, density constant 0.9.
- **Storm Rain**: Min 0.3, Max 0.5, step 0.06..0.09, times 50000..70000 -> phase-2 initial waits 50000..70000 ms, every phase-0/1 update divides drawn period by 35 -> 1428..2000 ms each; from T=0.3: phase 0 adds step; 0.3→0.36..0.39→0.42..0.48→0.5 (3 steps, or 4 if steps small: 0.3+3·0.06=0.48 <0.5 so up to 4 steps); T stays 0.5 for 11 updates at 1428..2000 ms each (≈15.7–22.0 s, not 9–13 min), then phase 1 subtracts to 0.3 in ≤4 fade steps (each period 1428..2000 ms).
- **Default SnowRain**: change 0.05..0.1, Min 0 (absent), Max 0.3, times 45000/75000 ms → phase 2→1 on first update, waits 10 updates at normal 45-75 s, then phase 0 with T = uniform(0,0.3); then phase 0 adds step and after 3 updates resets phase 1 and T=0; period never divided by 35 for type 2.

### 4.4 Smooth approach and distribution to `mgr+0x50/+0x54/+0x58` — tick `0x14028c950` (PROVEN, §3 row 14)
```
// after 0x14028ebe0 may have moved T (entry+0x10), every tick for each enabled entry:
diff = |T - D|                                   // f[v8+0x10] - f[v8+0x14], abs via andps [0x14550f880]
if diff < 0.004:      D = T                      // comiss 0.004, diff; ja skip; snap (0x14028cac1..0x14028cada)
else if D > T:        D = D - 0.004              // 0x14028cac3..0x14028cacc
else if T > D:        D = D + 0.004              // 0x14028cace..0x14028cad7
entry+0x14 = D                                   // 0x14028cade
if entry+0x42 == 1: mgr+0x50 = D                 // 0x14028cae9 F3 0F 11 57 50   Rain
if entry+0x42 == 0: mgr+0x54 = D                 // 0x14028caf5 F3 0F 11 57 54   Snow
if entry+0x42 == 2: mgr+0x58 = D                 // 0x14028cb02 F3 0F 11 57 58   SnowRain
```
Check: Default Rain T=0.05, D=0 → after 1 tick 0.004, 12 ticks 0.048, 13th tick |0.05-0.048|=0.002 < 0.004 → D=0.05. Unit: density fraction per tick; tick frequency is the session update cadence (the tick is vtable slot 48; its caller cadence not read here, U5) — do not read 0.004 as per second.

### 4.5 Wind turn — `0x1468c6cf0` + tick (PROVEN, §3 row 16)
Init (`arg2=1`, called from `0x14028e470` via `0x14028e670` at `0x14028e639`):
```
period = ChangeInterval + draw_int(RNG, -ChangeIntervalRandomDeviation, +ChangeIntervalRandomDeviation)  // [r15+rsi+70h] + draw, 0x1468c6df0..0x1468c6df8
deadline(mgr+0x98) = clock + max(0, period)                    // 0x1468c6dfe cmovns rbp,rdx; 0x1468c6e02 add rbp,rbx; 0x1468c6e05
angle(mgr+0xa0) = wrap_to_2pi(draw_float(RNG, 0, 6.28318548))   // 0x1468c6e27..0x1468c6e51
mgr+0xb0 = 0x7fffffffffffffff (no blend)
```
Next turn (`arg2=0`, when `clock >= mgr+0x98` at tick `0x14028cb07..0x14028cb25`): same deadline; then
```
delta = draw_float(RNG, -MaxDirectionChange_rad, +MaxDirectionChange_rad)   // MaxDirectionChange_rad = float[rsi+r15+88h] * 0.0174532924 (0x1468c6e65..0x1468c6e89)
target(mgr+0xbc) = wrap_to_2pi(angle_old + delta)                          // 0x1468c6e91..0x1468c6ece
start(mgr+0xb8) = angle_old                                                // 0x1468c6f10
blendStart(mgr+0xa8) = clock                                               // 0x1468c6f3e
blendEnd(mgr+0xb0) = clock + BlendInterval                                 // 0x1468c6f18
```
Tick blend while `mgr+0xa8 != 0x7fffffffffffffff`:
```
if clock >= mgr+0xb0: angle = target; mgr+0xa8=mgr+0xb0=0x7fffffffffffffff   // 0x14028cb8c..0x14028cb9d
else:
    f = float(clock - mgr+0xa8) / float(mgr+0xb0 - mgr+0xa8)                 // 0x14028cbf7
    d = wrap_to_2pi(target - start)                                          // 0x14028cbf7 call fmod
    if d >= 3.14159274: d = d - 6.28318548                                   // into (-π, π] (0x14028cc19..0x14028cc1f)
    angle = wrap_to_2pi(start + d * f)                                       // 0x14028cc2f..0x14028cc57
mgr+0xa0 = angle; send 0x14028f750(mgr, angle)                               // 0x14028cc66
```
`wrap_to_2pi(x) = fmodf(x, 6.28318548); if (result < 0) result += 6.28318548; if (result == 6.28318548) result = 0` (0x144b9bb0c; constants 6.28318548 @0x14550dc44, π @0x14550db50).
Check with Default Wind values 900000 / 300000 / 120000 / 90:
- deadline draws: w=0 → 900000 + (−300000) = **600000 ms (10 min)**; w=0x80000000 → 900000 + 0 = **900000 ms (15 min)**; w=0xFFFFFFFF → 900000 + 300000 = **1200000 ms (20 min)**.
- `MaxDirectionChange = 90` → 90·0.0174532924 = **1.5707963 rad** (90°); delta draw uniform in [−1.5707963, +1.5707963] rad = [−90°, +90°].
- example: start 350° = 6.10865 rad, delta +20° = 0.34907 rad → target wrap = 10° = 0.17453 rad; target−start = −5.93412 rad; wrap → +0.34907 rad (< π); f=0.5 → angle = wrap(6.10865 + 0.17453) = 6.28318 → ~2π → wraps to ~0. Good.
- Non-Default presets: Wind tags absent → all four 0: deadline = clock + 0, target = wrap(angle+0) unchanged, BlendInterval 0. (Wind tags only in Default and ChristmasModerate_ForceAllowSnow.)

### 4.6 Christmas snow — `0x14028ee00` (PROVEN, §3 row 18)
```
if type==0 (Snow) and allow-by-Christmas (0x1468c7710() true):
    if t(0x1443f3c94()) - mgr+0x60 > 0x83d600 (8,640,000):
        entry+0x14 = 0.5; entry+0x10 = 0.5; entry+0x38 = t; entry+0x30 = 0x2af8 (11000); entry+0x28 = 9; entry+0x44 = 2
        mgr+0x54 = 0.5; mgr+0x60 = t
```
Check: 0x83d600 = 8·16^5? computed = 8,640,000 = 2 h 24 min = 144 min if the unit is ms. 0x2af8 = 11000 (11 s). `entry+0x28=9` then next update increments to 10 (not >10) so behaves as "wait".

### 4.7 Mirage / environment values
- Mirage: `mgr+0xa5 = arg2` (bool), env parameter 0x4000 added (`0x14f8f2440`) or removed (`0x14f8f40e0`) for local region (`0x14028fbf0`). No numeric formula beyond bool.
- Density to environment: rain `A+0x4d18 = clamp(rain,0,1)`; snow `A+0x4d14` (store in scrambled helper 0x14f8fc990; 0..1 range because copy to W clamps via maxss/min? Old lighting doc says clamp inferred 0..1; in 0x141e96644/4d14 read is maxss and later min with 1 per old map — mark INFERRED I2 for exact clamp inside scrambled helper). W+8 = clamp(A+0x4d14,0,1) snow; W+0xc = clamp(A+0x4d18,0,1) rain.

---

## 5. Viewer today (read of the Rust files)

- `rust/files/src/wind.rs` lines 36-47: `Turning::of_1800(asset)` parses **only** `<Default>` → `<Wind>` tags `ChangeInterval`, `ChangeIntervalRandomDeviation`, `BlendInterval`, `MaxDirectionChange` (test starts line 291, expected Turning line 296 uses 60/120/12/45). No other preset, no WeatherConfigs, no density, no timers, no denominators, no AllowedWeather, no ActionSetWeather.
- `rust/files/src/daylight_1800.rs` lines 438-439: ambient document reads `wind_strength: own.number("windstrength")`, `wind: own.numbers("winddirection", ["x","y"])` (base ambient wind only).
- `rust/files/src/cloud_shadow_1800.rs` lines 7–8, 39, 64-67: cloud shadows drift using the wind (strength `+28`, x `+2c`, z `+30`) and four exe numbers; line 64 comment names `Wind::blown`.
- `rust/files/src/regions.rs` line 172: only treats `template == "WeatherFeature"` as a non-piece asset class (no fields read).
- Search over `rust/files/src/*.rs` for `WeatherFeature|WeatherPreset|RainFade|AllowedWeather|ActionSetWeather|WeatherTypes|MinDensity|MaxDensity|WeatherConfig|WindIndicator` returned only `regions.rs:172` and `wind.rs:35` → **NOT PRESENT** in our viewer: WeatherConfigs/density state, density update formula, RainFade denominators, AllowedWeather, ActionSetWeather/WeatherTypes, WindIndicatorDecalCfg, sound/ambient weather fields. (The viewer has only the scheduled wind turn for Default and the ambient base wind; no rain/snow density.)

---

## 6. Old docs to mark (each old fact read again today)

1. `ANNO1800-WATER-ENGINE-MAP.md` §10.3 scheduler facts (asset 140832, sub_142129050 WeatherPresets, sub_14fcf4860 Wind, sub_1468c6cf0 offsets raw +0x70/+0x78/+0x80/+0x88, values 900000/300000/120000/90, shortest arc, sender 0x14028f750, 0x14028c950 tick / 0x14028e470 init): **confirmed 2026-12-30** with `code` (rows 16, 37, 20, 14, 15). The old line 2361 note "Raw reads ChangeIntervalRandomDeviation int32 preset +0x78 (`0x1468c6dda 45 8B 44 37 78`)" confirmed; offsets are **record-relative** (`rsi`=record base) because presets start at record+0x10, while slot-relative tags are +0x60/+0x68/+0x70/+0x78. Old line 2301–2304 wording "preset+0x60/+0x68" is WRONG as record offset (already has a mark; confirm).
2. `ANNO1800-WATER-ENGINE-MAP.md` §10.3 "Shipped-data check (2026-12-05)" ("base documents spell `<WeatherFeature><WeatherStates><Default|Storm|Orkan|Apocalyptic|WeatherOfDoom>`; DLC carry `<WeatherPresets>`; both contain exactly one `<Wind>` block"): **WRONG, 2026-12-30**: shipped main `assets.xml` (data33.rda) uses `<WeatherPresets>` (line 737784) with 6 children Default, Storm, Apocalyptic, ChristmasModerate_ForceAllowSnow, FirstPersonNonsense_Rain, FirstPersonNonsense_Snow; `<WeatherStates>`, `Orkan`, `WeatherOfDoom` have 0 rows in `census.tsv` (24,433 files); there are **2** Wind blocks (Default and ChristmasModerate_ForceAllowSnow), not one; the 4 scenario/DLC `assets.xml` have 0 WeatherPresets.
3. `ANNO1800-WATER-ENGINE-MAP.md` line 252 / line 2321: "DLC spelling is the one that reader matches; a reader for the base `<WeatherStates>` spelling is NOT FOUND": **WRONG today** — no `<WeatherStates>` exists in shipped files; reader 0x1452bc058 matches the only spelling `<WeatherPresets>` in main assets.xml.
4. `docs/shared/fixes/cloth-and-plants.md` line 96 ("Only its Default weather has a `<Wind>`"): **WRONG, 2026-12-30** — Default and ChristmasModerate_ForceAllowSnow have `<Wind>` (2 blocks, `ChangeInterval` count 2 in main assets.xml; census 4 occurrences both files). Scheduler facts confirmed.
5. `docs/shared/fixes/particles-and-effects.md` lines 2889–2903:
   - "0x1421285c0 takes the six density tags into `[rbx+0x0..0x10]`": **WRONG/imprecise** — fields are +0x00, +0x04, +0x08, +0x0C (float) and +0x10, +0x18 (int64) (bytes in §3 row 6).
   - Readers 0x142129050 (WindIndicatorDecalCfg, RainFadeInDenominator; also RainFadeOutDenominator and WeatherPresets), 0x1421285c0, 0x14153e1e0/0x141bd0f50 ([rcx+0x40] WeatherTypes; also +0x44/+0x45 bools), 0x14205a5c0, 0x142364fd0: **confirmed 2026-12-30** (0x14205a5c0 is the properties/export default-values reader: mask +0x10, bools +0x14/+0x15).
   - "Region/AllowedWeather Rain for 5000000 and 5000001; no other region names one; Reader 0x142364fd0": **confirmed 2026-12-30** (5 Region assets; 2 AllowedWeather lines; reader stores bit mask at region record +0x48).
   - "RainFadeInDenominator 35 line 737926, WindIndicatorDecalCfg line 737927": **confirmed** (RainFadeOutDenominator 35 line 737925, RainFadeInDenominator 35 line 737926, WindIndicatorDecalCfg line 737927).
6. `docs/shared/fixes/particles-and-effects.md` §4 (ambient `Wetness/Rain/RainGust/Snow` reader 0x141c6e030 fields +0x3b8..+0x3c0): **confirmed 2026-12-30** and extended: `Debris` +0x3b4, `SkyCloudDensity` +0x3b0, `Snow` +0x3c4, `WeatherFogDensity` +0x3c8, `WeatherFogColor` +0x3cc (arg1 = ambient block+0x748; block offsets +0xaf8..+0xb14).
7. `docs/shared/fixes/cloth-and-plants.md` line 96 gust/strength old facts (0x141e73f10 etc): not re-read in this job (other piece); only the WeatherFeature tags and scheduler were re-read.
8. `docs/anno1800/engine/rendering/ANNO1800-LIGHTING-MAP.md` lines 805/832 (A+0x4d14 snow, A+0x4d18 rain, W+8/W+0xc copy via 0x141e965f0/0x141e65f90): **confirmed 2026-12-30** by field search (writers 0x141c685a3, 0x14f8fc9f3; readers only 0x141e65f90/0x141e965f0) — old doc's "W+8 = clamp(A+0x4d14) snow, W+0xc rain" not re-read line-by-line but consistent with heap names and old §J.5; mark the clamp-inside-helper detail I2.

---

## 7. What was NOT read / UNKNOWN

- **U1** Exact packet layout and source of the two session command handlers writing the WeatherManager override block (`0x1413ffef0` via `0x14152ab30`; `0x141532d70` via `0x1402aa9b0`): only the manager writes (`+0x68..+0x8f`), the reload calls (`0x14028e470`, `0x14028ee00`) and the input checks (`u16(arg2)<=15`, `i16(arg3)=6`; `w[t7]<=5`, `w[t8]<=2`, pair 0x0101) were read. Whether the pair `+0x6c/+0x6d` and float/flag `+0x74/+0x78` are "forced density" from those commands is INFERRED (I1) from layout only. No writer of byte `+0x6a` found inside the weather manager functions (only reads at 0x14028d228, 0x14028e4ee, 0x14028ee87, 0x1468c6da5); the block writers above are the only writers found.
- **U2** Sound consumers of `SessionSoundConfig` `RainRtpc` +0xc64 / `SnowRtpc` +0xc68: `0x14076adb0` read 2026-12-30 (120 B; used at table `0x1450d9668`): resolves asset 9899004 via `0x142023990`, reads `i[r2+0xc64]` (RainRtpc asset id), resolves its parameter via `0x142024490` -> `i[r4+0x10]`, calls `0x144020180(q[0x1462fa080], v2, farg2)`; who calls it with the weather density value is NOT traced -> UNKNOWN. `0x140dcb0c0` reads `i[i16(r10)*32+r8+0xc64]` from another per-item asset record (`0x142026a90`), not SessionSoundConfig. Wwise rain/snow events UNKNOWN.
- **U3** The name/meaning of the game-setup bit `b[q[q[0x1462d5b88]-8]+0x30 +0xfc] & 1` in `0x1468c7710` (flag object `q[0x1462d5b88]` known as CGameSetup from docs; +0xfc bit0 not named).
- **U4** The Arctic environment parameter expression in `0x1468c6420` (raw re-read 2026-12-30): region type 3 calls `0x14f8f2440(env, u16(region_index), -1, 128)` with obfuscated immediates: `0x4c000009 ^ 0xb3fffff6 = 0xffffffff` (-1); `494666.25f` bits `0x48F18948 ^ 0x48f189c8 = 0x80` (128); type 4 calls `0x14028fbf0(arg1, 1)` (mirage on) and `0x1468c6a00` type 4 calls `0x14028fbf0(arg1, 0)` (off). Meaning of command 128 vs mirage 0x4000 (and 0x1468c6a00 expressions) still UNKNOWN.
- **U5** Tick frequency / caller of WeatherManager vtable slot 48 `0x14028c950`: vtable entry read, callers via table not traced; therefore "0.004 per tick" is not converted to per-second.
- **U6** Consumers downstream of `A+0x4d14`/`A+0x4d18` (weather blend `0x141e74050`, cbPerFrame, sound) — drawing piece 224B; only writers/readers of the fields listed.
- **U7** `0x142128b70`/`0x14fcf5470` second preset reader's consumer (`0x142128df0` ← `0x141ff4d70`, `0x1573982b2`) — only tag strings read.
- **U8** Exact clamp inside scrambled snow helper `0x14f8fc990` (only final store `0x14f8fc9f3` seen by old map; not re-read beyond store address) and mirage/Arctic env effect meanings.
- **U9** Reader of `record+0x318 WindIndicatorDecalCfg` FOUND 2026-12-30: `0x1408ed370` reads `q[r24+0x318]` at `0x1408ed9ef` and passes the path to `0x141c587d0` at `0x1408edbfb` (see §(e)); when the effect is started in play remains UNKNOWN.
- Not read: `0x141e73f10`/`0x141e73e00` formulas (job 69/62 already; only cited as downstream), `0x141c70b20` all 61 ambient tags, drawing shaders/pass, DLC scenarios content beyond tag count 0, weather-related sounds in audio banks (`Weather_Rain`, `RainSeason`, `SW_rain`, `gp_sfx_env_weather_rain` — only string hits/old sound.md).

---

## 8. INFERRED list (I1–I5)

- **I1**: The per-type override fields `mgr+0x6c+2ty` (byte value) / `+0x6d+2ty` (flag) and `mgr+0x74+8ty` (float) / `+0x78+8ty` (flag) are forced-density/forced-allow overrides set by the session command handlers `0x1413ffef0` / `0x141532d70` (layout + read sites `0x14028ee77..0x14028ee85`, `0x14028e554..0x14028e5d9`); no direct setter function was traced.
- **I2**: `A+0x4d14` snow helper clamp 0..1 (helper scrambled; copied into W+8 with max/min clamp in 0x141e965f0/0x141e65f90).
- **I3**: `0x1413ffef0` / `0x141532d70` are the way a preset override (`+0x68/+0x6a`) changes during a session (command packets); caller command ids not decoded.
- **I4**: `0x14028ee00`'s `q[0x1462d5ba0]-8` virtual calls (`vt48/vt49` around `0x14028f18b`, `0x14028f2b7..0x14028f318`, `0x14028f3f4..0x14028f403`) are the sound manager (0x1462d5ba0 is used as sound manager in sound.md line 1875/3298) receiving the density value; not followed.
- **I5**: `0x1413ffef0` command case 6 writes preset/per-type block from packet and compares old values (`0x141400281..0x141400313`); exact field mapping of the 0x28-byte block to the three types follows the manager layout.

---

## 9. Twelve checks (how each was applied here)

1. **Comparison direction:** clamp code read with operands named: `0x14028ed4b comiss xmm0(T), xmm1(MinDensity)` before `seta` → phase=1 iff T > MinDensity; `0x141e96644 maxss` etc; `0x14028e5c5 comiss xmm2(MinDensity), xmm0(value); ja` → if MinDensity > value result stays MinDensity, else `comiss xmm0(value), xmm1(MaxDensity); jbe` keeps value else Max. Example Min=0.3 Max=0.5 value=0.4 → 0.4; value=0.6 → 0.5; value=0.2 → 0.3.
2. **Address is the function/call claimed:** function starts cited (`0x142129050`, `0x1421285c0`, `0x14fcf4860`, `0x14028e470`, `0x14028c950`, `0x14028ebe0`, `0x14028ee00`, `0x14028f8b0`, `0x1468c6cf0`, `0x14153e2c0`, `0x142364fd0`, `0x14028fbf0`, `0x14028cc90`); calls cited by their call-instruction addresses (`0x142129082`, `0x1421285dd`, `0x14028c9e5`, `0x14153e654`, …).
3. **Two numberings:** record-relative vs slot-relative preset offsets shown (§0, §3 rows 5/16); region word `+0x18` = index in table `0x14519ced0` vs name; WeatherTypes bit index = index in table `0x145075178` (0 Snow, 1 Rain, 2 SnowRain) shown with asset values (`Snow`=1<<0, `Rain`=1<<1=2); preset order table vs assets.xml shown side by side (§2; index 3 Christmas vs index 4 FirstPersonNonsense_Rain differ between list orders? actually order identical; example of two numberings: table order vs "Id"/asset GUID 105796 etc).
4. **Numbers computed:** 0x145076608 string pointer correction; 0x83d600 = 8,640,000; 0/0x80000000/0xFFFFFFFF RNG checks computed by PowerShell and displayed; 0x14550e310 constant bytes `01 00 00 00...` read as 1 (initial period).
5. **Write width:** float vs int width read from instructions (`movss`, `movsxd rcx, dword [rbx+310h]`, `mov qword [rbx+98h]`, `mov word [rbx+68h]`, `mov dword [r14+48h]`).
6. **"There is none" with count:** DLC WeatherPresets 0 (5 assets.xml files counted); WeatherStates/Orkan/WeatherOfDoom 0 rows (census 24,433 files); AllowedWeather 2 in main assets.xml; no writer of +0x6a inside weather manager functions (field search); 0 viewer matches for weather tags (Select-String over rust/files/src).
7. **Value source:** preset index read from `mgr+0x68` only if `mgr+0x6a` else `0x1468c7710()?3:0`; `0x1468c7710` reads `q[0x1400ea2a0]` chain for region and `q[0x1462d5b88]` for setup flag; read `0x142015e90` result traced back to `assetMgr.vt3(140832)` in 0x14028e470 and 0x1468c6cf0.
8. **Two lists side by side:** preset names table 0x145075148 (byte-verified strings) beside assets.xml 6 child names; config names table 0x145075178 (Snow/Rain/SnowRain) beside asset children; region index table 0x14519ced0 beside RegionID strings; manager +0x50/+0x54/+0x58 identified by type branches in 0x14028e596..0x14028e5ba and 0x14028cae3..0x14028cb02 (not by neighbour).
9. **Every way in/out:** `0x14028ebe0` all paths listed (B+0x8c !=0, types 0/1 branch, type 2 branch, phase 2, clamp, ret); `0x14028e470` caller list (0x14028c9e5, 0x14028f8de, 0x141400313, 0x141532fc8); `0x14153e2c0` both branches (dword==0 → -1; else bits loop 0..2) and mirage branch.
10. **Default vs data:** missing tags leave 0 (default structs 0x142128650/0x1421286d0/0x142128760 zero; parser 0x140090960 absent path returns without write at 0x140090a40); `+0xa4=1` is only a reload flag overwritten by the tick; Default Rain MinDensity absent = 0 computed from defaults, not typed.
11. **Function behavior not name:** `0x14153e2c0` verified by its own strings/log source path, not named from docs; `0x1420baa60` identified as SessionSoundConfig reader by its tags (`RainRtpc`/`SnowRtpc` etc); `0x1413ffef0`/`0x141532d70` named by what they write, not by assumption.
12. **Our own code read:** `wind.rs` lines 36–47 show only Default Wind tags read; `daylight_1800.rs` 438–439 ambient wind; `cloud_shadow_1800.rs` 7–8/39/64–67; `regions.rs` 172 classification.

### Job 224B — Anno 1800 weather: (c) what draws rain and snow, (d) what else density changes, (e) WindIndicatorDecalCfg

Date: 2026-12-30. Scope: installed Anno 1800 exe only (`tools/dev/anno_research.exe 1800`, never Binary Ninja) and shipped 1800 files (extracted to `...\Temp\opencode\ds\data\job224b\data\`). Anno 117 never read in this piece. Reader of `WeatherFeature` tags, preset choice, `ActionSetWeather` and region data are 224A and are not repeated here; only the runtime fields they feed are named where this piece reads them.

Counts of tagged claims in this file (counted from the tags): **PROVEN 16, INFERRED 10, UNKNOWN 9** ("not read" is neither; several rows carry a tag once for several facts).

---

## (c) What draws rain and snow — the pass and the shader

### c.1 When it runs in the frame (PROVEN)

- **Pass registration:** `RegisterPasses` `0x141c389b0`. Two records, both with **subId 21 (`0x15`)** and **passId 6** (`0x141c38bd5 mov edi,4`; `0x141c38be1 mov esi,edi`; `0x141c38cbf sub rsi,1` → rsi=3; `0x141c390de` / `0x141c39207 lea edx,[rsi+3]` = 6; this is the transparent pass, "Pass 3 Transparent" in `ANNO1800-FRAME-PASS-MAP.md:86`):
  - `0x141c390c8` name `"Transparent Environment"` (`0x1451e3c50`), callback **`0x141c39780`** → `0x141e32790` → fog-bank technique (`0x141e34c10`, way 5) and later sky draws.
  - `0x141c391f1` name **`"CloudLayer, Rain & Snow etc."`** (`0x1451e3ce8`), callback **`0x141c39830`**.
  - Both records carry the same passId/subId pair in the shipped table; the registration order is: … "Light Lens-Flares", **"CloudLayer, Rain & Snow etc."**, "Post Effects" (`0x141c391d0..0x141c39212`). Whether both callbacks run in registration order or one list entry replaces the other is not read (`RegisterPass` `0x141c3d9f0` body not read) — INFERRED they are two steps of the same transparent-environment block.
- **Callback `0x141c39830`** (bytes `0x141c39836 80 79 10 00 cmp byte ptr [rcx+10h],0`; `0x141c39846 48 83 B8 88 03 00 00 00 cmp qword ptr [rax+388h],0` with `[0x1462d7748]` render context):
  1. gate: `b[state+0x10] != 0` and `q[[0x1462d7748]+0x388] == 0` (no bound RT override);
  2. `0x141e33860(state)` — **Snow** (technique way 0);
  3. `0x141e33E60(state)` — **RainParticle** simulation (way 1) then **Rain** draw (way 2);
  4. `0x141e34290(state)` — **Debris** (way 3);
  5. `0x141e34820(state)` — **CloudLayer** (way 4).
  `state` = the 0x61b8-byte weather-render state object created by `0x141d8bc10` (vtable `0x145209230`, 25,016 bytes), whose cbuffer/texture parameter slots are resolved by `0x141e32a60`. (The 0xa0-byte object `[0x1462bc6b8]`, vtable `0x1451fd010`, is the weather renderer manager: slot 2 `0x141d8a4d0` loads `data/shaders/fx/environment.fx`; slot 18 `0x141d8bc10` makes the state object; slot 9 `0x141d8ba60` updates the snow timer/visibilities; slot 12 `0x141d8bb90` flips the rain double-buffer parity `[+0x58]=( [+0x58]-1)&1`.)
- **Shader file:** `data/shaders/fx/environment.fx` (shipped 60,100 bytes, 1,999 lines; extracted), loaded by `0x141d8a4d0` at `0x141d8a844` via effect loader `0x141e9b9b0` into `[0x1462bc728]` (slot `+0x20` of the manager). No separate `.fxo` was extracted; the shipped source is the reference (the exe compiles it into `data/shaders/cache/*.fxo`, unnamed cache hashes).
- **`0x141d8a4d0` define constants** (read via `0x141e09f60/0x141e09ea0/0x141e08c10`): `SNOW_CELL_SIZE` 10 (`0x141d8a533`), `SNOW_CELL_EXTENDS` 30.0 (`0x141d8a558`), `RAIN_CELL_SIZE` 8 (`0x141d8a5a8`), `RAIN_CELL_EXTENDS` 30.0 (`0x141d8a5e9`), `DEBRIS_CELL_SIZE` 4 (`0x141d8a634`), `DEBRIS_CELL_EXTENDS` 60.0 (`0x141d8a67d`), `NUM_FOG_CONSTANTS` 512, `NUM_SCATTERING_VOLUME_CONSTANTS` 1024. (Same values confirm the shader's cell sizes: snow vertices = 10³ = 1000, debris = 4³ = 64.)

### c.2 Techniques, shaders, state blocks, targets, geometry (PROVEN from shipped `environment.fx`)

| Technique (order = way index) | VS / GS / PS | RenderTarget | Topology / VertexLayout | StateBlock |
|---|---|---|---|---|
| `Snow` (line 1850) | `vsSnow()`, `gsSnow()`, `psSnow()` | `RTT_DEFAULT` | `PointList` / `None` | `sbWeather` |
| `RainParticle` (1866) | `vsRainParticle()`, `psRainParticle()` | `R32G32B32A32F, R16G16B16A16F` (MRT position+velocity) | `TriStrip` / `QuadVertex` | `sbParticle` |
| `Rain` (1881) | `vsRain()`, `gsRain()`, `psRain()` | `RTT_DEFAULT` | `PointList` / `None` | `sbWeather` |
| `Debris` (1897) | `vsDebris()`, `gsDebris()`, `psDebris()` | `RTT_DEFAULT` | `PointList` / `None` | `sbWeather` |
| `CloudLayer` (1913) | `vsCloudLayer()`, `psCloudLayer()` | `RTT_DEFAULT` | `TriStrip` / `QuadVertex` | `sbCloudLayer` |
| `FogBank` (1928) | `vsFogBank()`, `psFogBank()` | `RTT_DEFAULT` | `TriStrip` / `QuadVertex` | `sbFogBank` |

Way-index ↔ technique match (PROVEN by bound textures/constants; way index passed to `0x141cdd150(obj, way)` and `0x141cdd240(ctx, idx, ...)` in each function):
- way 0 = **Snow**: binds `W+0x50` = `snow.png` to `cSnowTex` (`0x141e33978`), checks snow density `A+0xbac + W+8` (`0x141e338b6`), copies four visibility weights `[envMgr+0x30..0x3c]` to `cWeatherVisibilities` (`0x141e3396a`), draws `vt19(..., 1000, 0)` at `0x141e33d12`.
- way 1 = **RainParticle**: draws 4 vertices `vt19(..., 4, 0)` at `0x141e340ab` (fullscreen QuadVertex) into render-target bundle slot 7 (`0x141db3080(bundle, 7, ...)`, `0x141e33fb2`), binds `cRainPositions`/`cRainVelocities` (`+0x48/+0x50`) to the previous-parity pair (`t4+8`, `t4+0x10`), depth/stencil buffers (`+0x60/+0x68`) for the splash test.
- way 2 = **Rain**: sets `cRainGustIntensity` (`+0xec`) = `clamp(A+0xba8 + W+0x10, 0, 1)` and `cRainParticleCount` (`+0xf0`) = **48000** (`0x141e341a4/0x141e341b7`), draws `vt19(..., 48000, 0)` at `0x141e3420c`; binds `W+0x58` (`rainstreak.dds`) to `cRainTex` at `0x141e34152` (`q[arg1+0x28].vt2(..., q[W+0x58])`), `W+0x60` (`rainsplash.dds`) to `cSplashTex` at `0x141e34177` (`q[arg1+0x30].vt2(..., q[W+0x60])`); `0x141e33fda/0x141e33ff8` are the way-1 RainParticle binds: `q[arg1+0x48]` (cRainPositions) and `q[arg1+0x50]` (cRainVelocities) to the previous-parity RT textures.
- way 3 = **Debris**: gate `b[[0x1462bc6b8]+0x40] != 0` (written from `A+0x4d24` in `0x141e965f0` `0x141e96691..94`), binds `W+0x70` (`debris.psd`) to `cDebrisTex` (`0x141e34345`), draws `vt19(..., 64, 0)` at `0x141e346cd`.
- way 4 = **CloudLayer**: binds `W+0x68` (`cloud_layer.png`) to `cCloudLayerTex` (`0x141e34949`), writes the three cloud UV scroll float4s, draws 4 vertices `vt19(..., 4, 0)` at `0x141e34bba` (fullscreen quad).
- way 5 = **FogBank** (called by `0x141e32790` from "Transparent Environment" `0x141c39780`): gate on `W+0xb0..+0xb8` fog-bank list and stencil bit 15; binds `W+0xc8` (`fog.png`) to `cFogTexture` (`arg1+0x108`, `0x141e34cf9`), draws technique way 5 (`0x141e34d0f`); its per-instance cbuffer `cbFogBank` (`cFogInstanceData[512]`, `cFogColor`, `cFogAlphaPower`) is filled from the fog nodes (not densitity-driven, see (d)).

`renderstateblock`s (lines 1765-1844): `sbWeather` = `CullMode CCW; ZEnable TRUE; ZWriteEnable FALSE; STANDARD_ALPHA_BLEND_STATES`; `sbParticle` = `ZEnable FALSE; ZWriteEnable FALSE`; `sbCloudLayer`/`sbFogBank` = CCW, ZEnable TRUE, ZWrite FALSE, standard alpha; `sbDepthWrite` = Cull NONE, ZWrite TRUE, ZEnable TRUE, ZFunc ALWAYS (used by DownsampleDepth, not weather); `sbScatteringVolume*` = PREMULT alpha.

Geometry/buffers: Snow/Rain/Debris/CloudLayer/FogBank `VertexLayout=None` or `QuadVertex`, **no vertex buffer** — snow/rain/debris are `PointList` expanded in the geometry shader from `SV_VertexID`; counts 1000 / 48000 / 64; cloud layer & fog bank & RainParticle are `QuadVertex` TriStrip full-screen quads (4 vertices). Rain particle state textures `cRainPositions`/`cRainVelocities` live in the two-MRT target of technique `RainParticle` (bundle slot 7, double-buffered by `0x141d8bb90` parity `+0x58`; exact texture size not read — UNKNOWN). Rain textures are not touched by the CPU after creation (`0x141e739e0` loads snow/rainstreak/rainsplash/cloud_layer/fog/debris, no rain position texture in code; the two RTs are created engine-side).

### c.3 Shader behaviour (shipped `environment.fx`, line numbers cited)

- **Snow**: `vsSnow` (109-199): per-vertex ID: `rand = Rand(id*0.1, id*0.5)`; `uvw = (id % 10, (id/10) % 10, id/100)` / 10 + (0.25+0.5*rand)/10; `velocity = float3(cWindDirection.x, -0.6, cWindDirection.y)`; `progress = frac(1+rand + cSnowTimer)`; `worldPos = frac(uvw + normalize(velocity)*progress*SNOW_CELL_EXTENDS) * SNOW_CELL_EXTENDS + cWeatherCellPosition.xyz`; adds sine/cosine drift orthogonal to velocity with `cTimer.x*rand`; `VelocityWS = normalize(velocity - randVel*0.2)`; visibility index: `id%30==0 → 0 else id%8==0 → 1 else id%3==0 → 2 else 3`; `Visibility.x = cWeatherVisibilities[visIndex]`, `Visibility.y = Visibility.x > 0`.
  `gsSnow` (211-291): culls `visible==0`; `eyeFac = AbsPow(abs(dot(camToParticle, VelocityWS)), 100)`; rectangle from `center ± velocity*(0.03 + cWindStrength*0.1)`, thickness `(0.08 + eyeFac*0.04)*visible`, lerps velocity-stretched rect and camera-facing quad by `eyeFac`; `o.Position.z -= 0.1`.
  `psSnow` (295-312): `color = cSnowTex(UV)`; `AlphaTest(a, 0.05)`; luma clamp `lightDiffuseColor = cLgtDiffuse * min(8, luma)/luma`; `rgb *= 1.5 * (0.2 + cDayNight.x*0.8) * lerp(lightDiffuseColor, 1, 0.5)`; `a *= Visibility`; `CompressLDR`.
- **Rain particles** (`vsRainParticle` 431-437, `psRainParticle` 441-539, `InitRainParticle` 396-427, `GetRainWindDir` 389-392, `GetNewPosition` 381-385): `GetRainWindDir() = float3(cWindDirection.x*cWindStrength, -4.0, cWindDirection.y*cWindStrength)*0.12`; `GetNewPosition = p + v * cTimer.y * 25.0`; init: `randFac = cTimer.x*0.02*uv`, seeds ×79.948/165.34/243.432, `start = (Rand(seed1),Rand(seed2),Rand(seed3))`, xy→[-1,1], ×30 (radius), `MUL(cMtxViewInv)`, `startWS.y = abs(startWS.y)`; type in `.a`=0, age in `.a`=0. Each frame: simulate move; gust: `veloTexCoord = pos*0.02 - cTimer.x*windDir*(1,0,1)`, noise 3D `cNoiseTex3D` at three offsets → `veloChange.x/z = (n*2-1)*cRainGustIntensity*2.5`, plus `windDir*100*cRainGustIntensity*LinearStep(0.4,1,speedUp)`; `Velocity += veloChange*cTimer.y`; respawn if moved >10 in view space, outside NDC/depth, or below depth; with `RAIN_SPLASHES_ENABLED` (when `SHADER_QUALITY > 1`, line 14): if next position within 1.0 of depth-map world hit and stencil bit `WATER_STENCIL_REF` clear → type=1 splash, position pulled 0.05 back along motion; splash age `+= cTimer.y*5`, respawn at age >1.
- **Rain draw** (`vsRain` 569-584, `gsRain` 591-662, `psRain` 666-700): vertex ID → `x = id % 16000`, `y = id / 16000`; texel-fetch `cRainPositions(x,y)` and `cRainVelocities(x,y)`. `gsRain`: **cull `VertexID > uint(cRainParticleCount * cRainDensity)`** (line 593); drop quad 0.005×0.01 (splash 0.025×0.01, velocity (0,-0.15,0)); cull within 2.0 of camera; stretch `center ± velocity*(0.03 + cWindStrength*0.1)`; transforms by `cMtxViewProj`. `psRain`: type 0 samples `cRainTex` ×1.5; type 1 samples `cSplashTex`, `lerp(tex, circleColor, Age)` (`circleColor = 1 - distance(uv,(0.5,0.5)) - 0.5`) × `0.3*(1 - AbsPow(Age,6))`; `clip(r - 0.01)`; `a = r`; `rgb = lerp((6,3,0),(1,1,1), TintRain()?GetAirQuality():1)` (air-quality acid tint); `rgb *= 0.3 + cDayNight.x*0.7`; `*= lerp(lightDiffuseColor,1,0.75)`; `CompressLDR`.
- **Debris** (`vsDebris/gsDebris/psDebris` 704-870): cell `DEBRIS_CELL_SIZE=4`, extent 60, same pattern; `psDebris` samples `cDebrisTex`, `AlphaTest(a,0.02)`, `rgb *= lerp(cLgtDiffuse,1,0.5) * (0.2 + Random*0.8)`, `a *= Visibility`.
- **Cloud layer** (`vsCloudLayer/psCloudLayer`): uses `cCloudLayerTex`, `cCloudTexCoord0/1/2` and `cCloudParameters` (`cbEnvironment`).
- **Snow lying on surfaces** is a *material* feature, not the weather pass: material `mSnow` + `ApplySnow` in `data/shaders/include/functions_snow.fxh` (SnowEnabled/`cSnowScale`/`cSnowDensity`/`cRooftopSnow`/`cSnowRoughness`/`cSnowMaskTex` in `cbMaterialSnow`, defaults 1/0/0/6/off) — parallax volume noise (`cNoiseTex3D`) decides snow mask, `Gloss → 0.2`, `Albedo → 0.8`, `ReflectColorMask *= 1-snow`. `cSnowDensity` here is a per-material constant (0..1 default 0), **not** the weather density; no writer from the weather fields to `cbMaterialSnow` was found (`readers`/`writers` not traced — UNKNOWN).

### c.4 Constant buffers and their CPU writers (PROVEN)

`cbEnvironment` (environment.fx lines 20-31; written as **one 108-byte = 0x6c struct** by `0x141f12590` `0x141f125fe vt9(...,108)` at `0x141f12608`; then VT vt7(108) at `0x141f1261e` locking GPU memory; uploads from `arg2+0x78` (`0x141f125fe vt9(arg1, arg2+0x78, 108)`); callers pass arg2 = state+0x10, so source = state+0x88 = cbuffer+0, i.e. offsets below are state-relative minus 0x88 (or arg2-relative minus 0x78):

| cbEnvironment field (offset) | state field | writer (address) | value/formula |
|---|---|---|---|
| `cWeatherCellPosition` float4 (0x00) | state+0x88 = src+0x78 | `0x141e33ccb`/`0x141e33cbf` (snow, `v[arg1+0x88]=t14`, then `f[arg1+0x8c]=v23-3`), `0x141e34689` (debris) | snow: cell corner + y-3; debris: 60-unit cell corner; see formula F3 |
| `cWeatherVisibilities` float4 (0x10) | state+0x98 = src+0x88 | `0x141e3396a` (snow) `v[arg1+0x98] = v[envMgr+0x30]`; envMgr+0x30..0x3c written by `0x141d8ba60` | 4-phase snow density weights, formula F1 |
| `cCloudTexCoord0` float4 (0x20) | state+0xa8 = src+0x98 | `0x141e34ae3` (`v[arg1+0xa8]=t14`) | (tile 0.014, 0.014, frac scrollX, frac scrollY), factor 0.01, formula F4 |
| `cCloudTexCoord1` float4 (0x30) | state+0xb8 = src+0xa8 | `0x141e34b0e` | tile 0.018, 0.018, frac scroll, factor 0.008 |
| `cCloudTexCoord2` float4 (0x40) | state+0xc8 = src+0xb8 | `0x141e34b37` | tile 0.032, 0.032, frac scroll, factor 0.006 |
| `cCloudParameters` float4 (0x50) | state+0xd8 = src+0xc8 | `0x141e3493b` `v[arg1+0xd8] = v[A+0x888]` | ambient atmosphere block +0x888 (cloud params; A = `[0x1462bc7d0]+0x4d60`) |
| `cSnowTimer` float (0x60) | state+0xe8 = src+0xd8 | `0x141e3395c` `i[arg1+0xe8] = i[envMgr+0x44]`; envMgr+0x44 updated by `0x141d8ba60` | fraction accumulator, formula F2 |
| `cRainGustIntensity` float (0x64) | state+0xec = src+0xdc | `0x141e341b7` `min(max(0, f[A+0xba8]+f[W+0x10]),1)` | RainGust tag + runtime (`A+0x4d1c`→`W+0x10`) |
| `cRainParticleCount` int (0x68) | state+0xf0 = src+0xe0 | `0x141e341a4` `i[arg1+0xf0]=48000` (`0xbb80`) | constant 48000 (draw count matches `0x141e3420c`) |

`W` = `q[0x1462bc7c8]` (weather object, vtable `0x145208150`, ctor `0x141e73650`); `A` = active CAmbientSettings object `q[0x1462bc7d0]+0x4d60`; `B = A+0xa0` (working ambient block).

Global cbuffer fields used by weather shaders (constants.fxh lines 117-120; written by cbPerFrame fill `0x141e678a0`):
- `cRainDensity` (cbPerFrame+0x114): `0x141e68067..0x141e68091`: `clamp(B+0xb04 + W+0xc, 0, 1)` (code `movss [rax+0BA4h]` A+0xba4 = B+0xb04; `addss [rdx+0Ch]` = W+0xc; `maxss 0`, `minss 1`; store `[rdi+114h]`).
- `cWetness` (cbPerFrame+0x110): `0x141e6801a..0x141e68045`: `clamp(B+0xb00 + W+0x14, 0, 1)` (A+0xba0 = B+0xb00; W+0x14; clamp; store `[rdi+110h]`).
- `cSkyCloudDensity` (cbPerFrame+0xc0): `0x141e67d26` from `[0x1462bc7d0]+0x4e08` (copied from B+0xaf8 in `0x141e95bc0`).
- `cWindDirection`/`cWindStrength` (cbPerFrame+0xf8/+0x100): `0x141e67fe1..0x141e68003` from `W+0x2c` (cos), `W+0x30` (sin), `W+0x28` (strength).
- `cAirQuality` (cbPerFrame+0x2cc) = `A+0x4d28/100` with sign flipped by `RainTintEnabled` (B+0x89), used by `psRain`'s `TintRain()`.
- cbuffer upload of cbEnvironment: `0x141f12590` (above); per-shader binding of the named cbuffer/textures is resolved once by `0x141e32a60` (`cbEnvironment` → `q[arg1+0x18]`, `cSnowTex`→+0x20, `cRainTex`→+0x28, `cSplashTex`→+0x30, `cDebrisTex`→+0x38, `cCloudLayerTex`→+0x40, `cRainPositions`→+0x48, `cRainVelocities`→+0x50, shared depth/normals/stencil → +0x58..+0x68, `cFogTexture`→+0x108, `cbFogBank`→+0x100).

### c.5 Textures/files the weather pass loads (PROVEN)

Loaded by weather renderer slot 3 `0x141e739e0` (vtable `0x145208150+0x18`) through texture manager `[0x1462bc750]` → `0x141ebca50` (format flags 7, mip 1, etc.):

| path in exe | string addr | stored at | shader name |
|---|---|---|---|
| `data/graphics/effects/environment/snow.png` | `0x14520aea0` | `W+0x50` (`0x141e73a57`) | `cSnowTex` |
| `data/graphics/effects/environment/rainstreak.dds` | `0x14520af00` | `W+0x58` (`0x141e73ac1`) | `cRainTex` |
| `data/graphics/effects/environment/rainsplash.dds` | `0x14520af70` | `W+0x60` (`0x141e73b2b`) | `cSplashTex` |
| `data/graphics/effects/environment/cloud_layer.png` | `0x14520b0e0` | `W+0x68` (`0x141e73b95`) | `cCloudLayerTex` |
| `data/graphics/effects/environment/fog.png` | `0x14520b150` | `W+0xc8` (`0x141e73bff`) | `cFogTexture` |
| `data/graphics/effects/environment/debris.psd` | `0x14520b1b0` | `W+0x70` (`0x141e73c...`, tail of `0x141e739e0`) | `cDebrisTex` |

Shipped extracted files exist for all: snow `snow_0..4.dds`, rainstreak.dds 11,365 B, rainsplash.dds 16,512 B, cloud_layer_0..4.dds (extract shows cloud_layer_*.dds), fog_*.dds, debris_*.dds, snowdrift.dds, environment/rainsplash2_bump.dds. `rainsplash2_bump.dds` is **not** a weather-pass texture: it is loaded by the water texture setup `0x141ec3510` (`0x141ec377a`) for `cWaterRippleBumpMap` (3D ripple map used by `ApplyRainRipples`), confirmed. `snowdrift.dds` belongs to post effect `snowdrift.pfx`/`posteffect_snowdrift.fx` (cSnowDrift), not to environment.fx; `weather_0.dds`/`weather1..4_0.dds` are cloud pictures (not read further).

### c.6 Pass functions and their formulas (PROVEN; formulas written whole)

**F1 — snow visibilities and timer (`0x141d8ba60`, slot 9 of `0x1451fd010`; called each frame before the pass; reads `W+8`, `W+0x28`, `A+0x3c`):**
```
t4 = clamp( f[A+0xbac] + f[W+8], 0, 1 )              // Snow tag + weather snow density
w0 = clamp( t4 * 4.0, 0, 1 )                        // envMgr+0x30 -> cWeatherVisibilities[0]
w1 = clamp( (t4 - 0.25) * 4.0, 0, 1 )               // envMgr+0x34 -> [1]
w2 = clamp( (t4 - 0.50) * 4.0, 0, 1 )               // envMgr+0x38 -> [2]
w3 = clamp( (t4 - 0.75) * 4.0, 0, 1 )               // envMgr+0x3c -> [3]
acc = f[envMgr+0x44] + ( float(u32(i[A+0x3c])) / 1000.0 ) * f[W+0x28] * 0.01
f[envMgr+0x44] = acc - floorf(acc)                  // cSnowTimer fraction
```
*Numeric check from shipped file:* asset 140832 `WeatherFeature` Default > `WeatherConfigs` > `Snow`: `MinDensity 0.9` (`assets.xml:737788`) gives `t4 = 0.9` only when `W+8 = 0.9` (Default Snow target, via A+0x4d14→W+8) or ambient Snow tag 0.9; with `W+8 = 0` and ambient Snow tag 0, `t4 = clamp(0)=0` -> `w0=w1=w2=w3=0` (no snow). At `t4=0.9`: `w0=clamp(3.6)=1`, `w1=clamp(2.6)=1`, `w2=clamp(1.6)=1`, `w3=clamp(0.6)=0.6`. With wind strength `0.1` and a 16 ms value in `i[A+0x3c]`: step = `0.016 * 0.1 * 0.01 = 0.000016` (0.001/s). Unit of `i[A+0x3c]` is not re-proven (divided by 1000, so seconds if ms) — INFERRED ms.

**F2 — snow cell position (`0x141e33860`; 30-unit grid):**
`f1=floorf(cam.x/30)`, `f2=floorf(cam.y/30)`, `f3=floorf(cam.z/30)` (`0x141e33995..0x141e339ca`, camera `[0x1462bc808]+0x10/+0x14/+0x18`); loops i,j,k start at −3 (`0xFFFFFFFD`; `0x141e33a55/33aa9/33af5`) and run while <=3 (`0x141e33d31 inc ebx; cmp ebx,3; jle`; same for r15/r13 at `0x141e33d59/33d70`): **7 values −3..3, 343 candidate cells**; cell corners `((idx+f)*30)`; each candidate is tested with camera plane/distance helper `0x141fb4b90(&s108,&s_fc, cam+0x680)` (frustum) and non-oriented `dot(dir, cam+0x3c/0x38/0x40) > -0.1` (`0x141e33c5d`); each passing cell min corner `(v25,v23,t8)` is stored `v[arg1+0x88]=(v25,v23,t8,0); f[arg1+0x8c]=v23-3`, cbuffer uploaded at `0x141e33cd3` and 1000 points drawn at `0x141e33d12`; there is **no break after a passing cell** (store `0x141e33cbf`, y−3 `0x141e33ccb`, loop increments at `0x141e33d18/33d31`, continues), so every passing cell updates cWeatherCellPosition and draws 1000 points. Debris `0x141e34290` uses the same −3..3 loop and per-cell draw (`0x141e346cd`). *Numeric:* cam (100,50,100) -> f1=3,f2=1,f3=3; first candidate `((3−3)*30, (1−3)*30, (3−3)*30) = (0,−60,0)`; 343 candidates total.

**F3 — debris cell (`0x141e34290`; 60-unit grid):** same loop with `/60`, writes `v[arg1+0x88]` = `(v24,v22,t8,0)` (no y-3). Gate `b[[0x1462bc6b8]+0x40]` = `A+0x4d24`.

**F4 — cloud layer scroll (`0x141e34820`):**
```
step = float(u32(i[A+0x3c])) / 1000.0
h0 = f[state+0x6178] + W+0x2c * 0.01   * W+0x28 * step ;  f[state+0x6178]=h0
v0 = f[state+0x617c] + W+0x30 * 0.01   * W+0x28 * step ;  f[state+0x617c]=v0
cCloudTexCoord0 = (f[state+0x6170], f[state+0x6174], h0-floorf(h0), v0-floorf(v0))
h1 = f[state+0x6188] + W+0x2c * 0.008 * W+0x28 * step ; ... factor 0.008 → Coord1
h2 = f[state+0x6198] + W+0x2c * 0.006 * W+0x28 * step ; ... factor 0.006 → Coord2
```
init (`0x141d8bcb0..0x141d8bccc`): `(0.014,0.014,0,0)` at +0x6170, `(0.018,0.018,0,0)` at +0x6180, `(0.032,0.032,0,0)` at +0x6190. *Numeric:* W+0x2c=1, W+0x28=1.5, step=0.016 s: h0 advances `1*0.01*1.5*0.016 = 0.00024` per frame (tile stays 0.014).
Also `f[arg1+0xd8] = v[A+0x888]` → `cCloudParameters` (`0x141e3493b`), and gate: engine hint bit 18 (`(i[[0x1462d7748]+0x310] >> 18) & 1`) returns; bounds `A+0x88c` / `A+0x890` plane check (`0x141e34897..0x141e348b0`: `0 >= f[A+0x88c]` or `f[A+0x890] > f[cam+0x14]` skips).

**F5 — rain draw count & gust:** `cRainParticleCount = 48000` (`0x141e341a4`); `cRainGustIntensity = clamp(A+0xba8 + W+0x10, 0, 1)` (`0x141e341a4/0x141e341b7`); shader `environment.fx:593` culls `if (input[0].VertexID > uint(cRainParticleCount * cRainDensity)) return;` so IDs <= bound are kept; at density 0.3 bound 48000*0.3=14400, IDs 0..14400 inclusive = **14401 points** pass (cull strict >). *Numeric from shipped file:* Default Rain has no MinDensity tag (missing -> 0) and MaxDensity 0.3 (`assets.xml:737796`); line 737828 is Storm > Rain MinDensity 0.3. Splash sim runs 4-vertex fullscreen quad each frame with step `cTimer.y` (seconds) ×25 world units.

**F6 — rain check and density:** rain pass runs when `clamp(A+0xba4 + W+0xc, 0, 1) >= 1e-6` (code skips when `1e-6 > clamp`, `0x141e33ebc`); note this is the same expression as cbPerFrame `cRainDensity` (F_c.4). Snow pass runs when `clamp(A+0xbac + W+8, 0, 1) >= 1e-6` (skips when `1e-6 > clamp`, `0x141e338b6`).

---

## (d) What else the weather density changes

### d.1 Chain from data to runtime fields (PROVEN for the code; data tags are 224A's part, confirmed here where read)

1. **Data fields:** `WeatherFeature` asset 140832: `WeatherPresets` → 6 presets × 0x80 bytes in the parsed object (parser `0x142129050`: `arg1+0x10` presets; `0x142128d70` fills 6 × 128), each preset `WeatherConfigs` (Snow/Rain/SnowRain): 6 tags `MinDensity +0x10?`… parsed by `0x1421285c0` (`MinDensity` etc. read at `0x142129...`); `RainFadeOutDenominator`→feature+0x310, `RainFadeInDenominator`→feature+0x314 (both shipped 35, `assets.xml:737925/737926`), `WindIndicatorDecalCfg`→feature+0x318 (string ptr, `0x142129234`, formula in (e)). The game's weather scheduler **`0x14028e470`** (called from tick `0x14028c950` at `0x14028cb25` and init `0x14028e639`) takes asset 140832 (`0x14028e4a6`), gets its data `0x142015e90`, picks a preset index `v3` (`3` if `[arg1+0x6a]==0` and `0x1468c7710()!=0`, else `0`) and reads `r2 + v3*128 + 32*configIndex` fields at record `+0x10/+0x14/+0x18/+0x1c` = config `+0x00 MinDensityChange`, `+0x04 MaxDensityChange`, `+0x08 MinDensity`, `+0x0C MaxDensity` (raw `0x14028e566..0x14028e586`) and qwords `+0x20/+0x28` = config `MinTimeUntilNextDensityUpdate`/`MaxTimeUntilNextDensityUpdate` (int64) into a 0x48-byte update record (`mgr+0x38` vector); second scheduler branch `0x14028ebe0` does the random walk using session RNG `0x1402667e0` (`0x141fa9690(rng, f[arg2], f[arg2+4])`) and clamps `f[arg2+0x10]` between `f[arg2+8]` and `f[arg2+0xc]`. (Density update formula itself = 224A, not duplicated.)
2. **Runtime fields** in active CAmbientSettings `A` (`q[0x1462bc7d0]+0x4d60`, ctor default 0 `0x141dbb0c6..d4`; `ANNO1800-LIGHTING-MAP.md` J.3 re-read):
   - `A+0x4d14` **snow base** ← opcode `0x104` `ENVIRONMENT_SET_SNOW_DENSITY` (`0x141c684d0` → scrambled writer `0x14f8fc9f3 f3 0f 11 80 14 4d 00 00 movss [rax+4d14h],xmm0`; clamp seen on read `0x141e96644 maxss/minss`).
   - `A+0x4d18` **rain base** ← opcode `0x105` `ENVIRONMENT_SET_RAIN_DENSITY` (`0x141c68540`, `clamp(arg,0,1)` at `0x141c685a3`).
   - `A+0x4d1c` **rain gust** ← opcode `0x106` `ENVIRONMENT_SET_RAIN_GUSTS` (`0x141c685b0`, store `0x141c68604`).
   - `A+0x4d20` **wetness** ← opcode `0x107` `ENVIRONMENT_SET_WETNESS` (`0x141c68610`, store `0x141c68664`).
   - `A+0x4d24` **byte (debris on/off)** ← set from session env (`0x141e96691`) and copied to weather renderer `+0x40`.
   - Lua/console bindings `environmentSetSnowDensity` / `environmentSetRainDensity` exist (`0x14033cfa0`/`0x1415ec380` string uses) — they post the same opcodes; not traced further.
3. **Activation copy** `0x141e965f0` (`0x141e96644..0x141e96694`) and second path `0x141e65f90` (`0x141e66126..`): `W+8 = clamp(A+0x4d14,0,1)` (weather **snow density**); `W+0xc = clamp(A+0x4d18,0,1)` (**rain density**); `W+0x10 = i[A+0x4d1c]` (**rain gust**, float bits copied with `i`); `W+0x14 = i[A+0x4d20]` (**wetness**); `W+0x18 = b[A+0x4d24]`; `[0x1462bc6b8]+0x40 = b[A+0x4d24]`. (Old doc line 832 says live opcodes do not write W themselves; whether a live copy exists before next activation is UNKNOWN — not read further.)
4. **Ambient-area (data) fields** in working block `B=A+0xa0` (tags in region ambient XML, reader `0x141c70b20`: `Wetness B+0xb00`, `Rain B+0xb04`, `RainGust B+0xb08`, `Snow B+0xb0c`, `WeatherFogDensity B+0xb10`, `WeatherFogColor B+0xb14..b20`, `Debris B+0xafc`). So each consumer combines a **data-driven** area tag (`B+…`) with the **runtime** weather field (`W+…`).

### d.2 Light (PROVEN; `0x141e74050(W, B)` called from `0x141e43a90` step 12, re-read today)

If `clamp(B+0xb0c+W+8,0,1) > 0` or `clamp(B+0xb04+W+0xc,0,1) > 0`:
```
t2 = max( clamp(B+0xb04 + W+0xc, 0, 1), clamp(B+0xb0c + W+8, 0, 1) ) * B+0xb10     // weather fog density multiplies!
t3 = 1 - t2
luma(c) = 0.299 c.r + 0.587 c.g + 0.114 c.b
B+0x90..0x9c (ambient, 4 ch) = lerp(old, 0.9 * old / luma(old.rgb), t2)             // 0x141e74216
B+0xb0..0xbc (diffuse)       = lerp(old, 0.55 * old (rgb), old.a, t2)              // 0x141e742b9
B+0x76c..778 (HorizonColor)  = lerp(old, 0.15*old + 0.85*t12*B+0xb14..b20, t2)     // t12=A+0x4d04*0.5+0.5; 0x141e743ef
B+0x78c..798 (ZenithColor)   = lerp(old, 0.15*old + 0.68*t12*B+0xb14..b20, t2)     // 0.80*0.85=0.68; 0x141e7450b
B+0x754 (Atmosphere scalar)  = lerp(old, 0.01, t2)                                   // 0x141e74527
B+0x75c (Atmosphere scalar)  = lerp(old, 3.5,  t2)
B+0x764 (Atmosphere scalar)  = lerp(old, 0.1,  t2)
B+0x7b8..7c4 (SunColor)      = lerp(old, 0.2 (rgb), t2*t2); alpha +0x7c4 lerps to 1.0 // pow(t2,2); 0x141e745e2
B+0x7e8 (CloudParams[0])     *= (1 - 0.6*t2)                                          // 0x141e74621: old*0.4*t2 + old*t3
B+0x7ec (CloudParams[1])     += 0.2 * t2                                              // 0x141e74642: (old+0.2)*t2 + old*t3
```
(Lightning/storm stage `0x141e74d10` runs after, driven by rain density `t21 = clamp(B+0xb04+W+0xc,0,1)` and `W+0xd4..+0xe0` (`W+0xd4=300, +0xd8=6000, +0xdc=3000, +0xe0=-1`; `W+0xd0=15` ctor default is read by caller `0x141e74050` at `0x141e747e1` for flash strength, not by `0x141e74d10`; defaults from ctor `0x141e736ba..e2`; `W+0x1c4` flash intensity >0 then ambient lerp to `0.1*old/luma`, diffuse toward `(1-0.5k)*W+0xd0`, light dir = `W+0x1a4..` quaternion, bloom brightness, zenith lerp; not weather-preset-driven — only if a script/quest raises `W+0x1c4`, which no shipped setting was found to do here).) **[WRONG, 2026-12-30, `checks`: the lightning needs no script; it runs by itself as soon as the rain density is 1 (`0x141e74d2c`), see the mark under "Job 224"]**
These blocks feed cbPerFrame (`0x141e678a0`: `cLgtAmbient`, `cLgtDiffuse`, `cSkyCloudDensity`, `cWind*`, `cWetness`, `cRainDensity`, `cAirQuality`) and cbScattering (`0x141da2ef0` loads A = q[q[0x1462bc7d0]+0x4d60] (not B) and reads A+0x7f0 (=B+0x750), A+0xba4 (=B+0xb04 rain), A+0xbac (=B+0xb0c snow); at `0x141da3339` `t10 = float(int(float(int((1 - max(min(max(0,A+0xba4+W+0xc),1), min(max(0,A+0xbac+W+8),1))) * 50)) * A+0x7f0)) + f[cam+0x140]` (inner int before multiply by A+0x7f0, plus camera term); row 4049/4054 has A+0xba4/A+0xbac).

### d.3 Fog (PROVEN)

- **Weather fog density** `B+0xb10` (`WeatherFogDensity` tag) scales `t2` above; **WeatherFogColor** `B+0xb14..b20` blends into horizon and zenith colours (formula in d.2) and ambient colour is darkened ×0.55.
- **Scattering/fog shader side:** `cbScattering` fill `0x141da2ef0` reads `A+0xba4/A+0xbac (=B+0xb04/B+0xb0c) + W+0xc/W+8` (`0x141da3339`) and the scattering/fog scalars changed in d.2; see `ANNO1800-LIGHTING-MAP.md` J.5-J.6 and water map §10.2.
- **`FogBank` technique** (`0x141e34c10`, way 5, texture `fog.png`) draws fog-bank instances from `W+0xb0..+0xb8` vector — it does **not** read snow/rain density in `0x141e34c10` / `0x141e32790`; so the weather density changes fog through the ambient/scattering blend, not through the fog-bank instances.

### d.4 Wetness / gloss of surfaces (PROVEN for CPU and shader formulas)

- CPU: `cWetness = clamp(B+0xb00 + W+0x14, 0, 1)` (`0x141e6801a..0x141e68045`, cbPerFrame+0x110) where `B+0xb00` = region ambient `Wetness` tag and `W+0x14` = runtime wetness from `A+0x4d20` (opcode 0x107). `cRainDensity = clamp(B+0xb04 + W+0xc, 0, 1)` (`0x141e68091`, cbPerFrame+0x114) from ambient `Rain` + runtime rain.
- Shader `data/shaders/include/functions_wetness.fxh` `ApplyPuddles` (lines 10-41), called from `terrain.fxh:1551` (included at `terrain.fxh:110`):
  ```
  if (cWetness > 0):
    noise1 = cNoiseTex2(pos.xz*0.24).a; noise2 = cNoiseTex2(pos.xz*0.60).b; noise3 = cNoiseTex2(pos.xz*0.05).b
    puddleFactor = (noise1+noise2)*0.5 - noise3
    puddleThreshold = 1 - cWetness
    planarFactor = 1 - LinearStep(0, 0.2, GetTerrainHeightDiff(pos));  puddleFactor *= planarFactor
    mudFactor = LinearStep(puddleThreshold-0.2, puddleThreshold, puddleFactor)
    accumulatedWater = LinearStep(puddleThreshold, puddleThreshold+0.2, puddleFactor)
    Albedo = lerp(Albedo, Albedo*0.8, mudFactor)
    gloss = lerp(gloss, 1.0, accumulatedWater); metallic = lerp(metallic, 0.0, accumulatedWater)
    NormalWS = lerp(NormalWS, (0,1,0), accumulatedWater);  ApplyRainRipples(NormalWS, pos, 1.0)
  ```
- Shader `functions_water.fxh` `ApplyRainRipples` (lines 247-280), called also from water shaders (`water_ocean.fx:335`, `water_inland_water.fx:372/679`):
  ```
  if (cRainDensity > 0):
    distFac = (1 - saturate(|pos - cCamPosition| / 180))^3
    bump = cWaterRippleBumpMap(pos.xz*0.6, cTimer.x*0.8).r; bumpPosX/Y = neighbors by 1 texel
    intensity = 3.0 * strength * |cRainDensity|^0.33 * distFac
    normal.x += (bumpPosX-bump)*intensity; normal.z += (bumpPosY-bump)*intensity; normalize
  ```
  *Numeric check:* cWetness = 0.5 (`puddleThreshold=0.5`), noise gives `puddleFactor=0.5` on flat terrain → `accumulatedWater = LinearStep(0.5,0.7,0.5)=0`, `mudFactor = LinearStep(0.3,0.5,0.5)=1` → albedo ×0.8, no puddle; `puddleFactor=0.7` → `accumulatedWater=1` → gloss 1.0, metallic 0, normal up. `cRainDensity=0.125`, strength 1, distFac 1 -> `intensity = 3 * 0.125^0.33 = 3 * 0.5034778 = 1.510433` (exponent 0.33 in shader line 271).
- Snow lying on models: material `mSnow` (`functions_snow.fxh` lines 5-79, 110-179) with per-material `cSnowDensity` (default 0); independent of the weather density (no writer found — UNKNOWN). Arctic terrain snow/ice is `GetArcticTerrainGloss` (functions_terrain.fxh:671) from terrain arctic defines, not weather density.

### d.5 Sound (partly proven)

- A global settings/sound-name table parser `0x1420baa60` reads named audio control fields including `"RainRtpc"` → `arg1+0xc64` and `"SnowRtpc"` → `arg1+0xc68` (`0x1420bbb13`, `0x1420bbb29`; both strings exist at `0x1452b6360`/`0x1452b6350`). `0x14076adb0` reads `i[r2+0xc64]` (RainRtpc) from settings asset 9899004, resolves it through asset manager (`0x1462da330`), then calls `0x144020180([0x1462fa080], v2, farg2)` — INFERRED this is the Wwise RTPC setter path; the value `farg2` source was not traced (not read further).
- Data strings `"Weather_Rain"` (`0x1452ceb48`), `"Weather_Snow"` (`0x1452cea60`), `"RainSeason"` (`0x1452c95f0`) exist only in data tables (`0x1452d1da8`, `0x1452d1db0`, `0x1452c4410`), no code uses their strings directly.
- Lua/console `environmentSetRainDensity`/`environmentSetSnowDensity` set the same runtime density opcodes (see d.1).
- **UNKNOWN:** the Wwise event/state that plays rain/snow ambience and whether it reads `W+0xc`/`W+8` (audio engine not opened).

### d.6 Wind (PROVEN; data-driven via WeatherFeature `<Wind>`, not density)

- **Data-driven:** weather wind preset fields (`<Wind>` in asset 140832; `ChangeInterval` 900000, `RandomDeviation` 300000, `BlendInterval` 120000, `MaxDirectionChange` 90 — from cloth-and-plants.md job 69, not re-read here; scheduler tick `0x14028c950` → `0x1468c6cf0` verified as caller of WeatherFeature in this piece `0x14028e470`, `0x14028ebe0`). **Heading** `W+0x24`: render command 0x109 calls `0x141c68670` → `0x141e73f10`; **gust** `W+0x1c` from `0x141e73e00` (slot 8); **strength delta** `W+0x20` from ambient `WindStrengthDelta`.
- **Live wind** `0x141e73f10` (re-read today):
  ```
  t2 = f[A+0xbc8] + f[W+0x24]                         // heading angle = ambient heading (A+0xbc8) + W heading
  W+0x2c = cosf(t2);  W+0x30 = sinf(t2)
  W+0x28 = clamp( f[A+0xbcc] + f[W+0x1c] + f[W+0x20], 0.1, 4.0 )     // ambient WindStrength + gust + add
  // time-stamped blend records W+0x34..+0x48 for snowdrift post effect (cSnowDrift), every 2000 ms (0x7d0)
  ```
  *Numeric:* ambient WindStrength 1.0, gust 0.03, add 0 → `W+0x28 = 1.03`; heading 0 rad → `W+0x2c = 1`, `W+0x30 = 0`.
- **Where the wind is read:** `cWindDirection = (W+0x2c, W+0x30)`, `cWindStrength = W+0x28` in cbPerFrame (`0x141e67fe1..0x141e68003`); `vsSnow` (drift velocity); `GetRainWindDir()` and `psRainParticle` gust (`cWindStrength`, `cWindDirection`); `gsSnow`/`gsRain` stretch; snow timer rate (`0x141d8ba60` F1 uses `W+0x28`); cloud scroll (`0x141e34820` F4 uses `W+0x2c/+0x30/+0x28`); cloud shadows (`0x141e9e3a0` — `rust/files/src/cloud_shadow_1800.rs` says the shader's wind is strength +28, x +2c, z +30); water/wave readers (`0x141d17630`, `0x141d16a40` — job 62, not re-read). **Rain/snow density does not change wind** in the read functions; the wind fields are WeatherFeature `<Wind>` data + gust/add, and the snow/rain passes read wind as above.

### d.7 Data-driven vs runtime summary (PROVEN)

| Effect | Data-driven field (shipped file) | Runtime field (weather) | Consumer |
|---|---|---|---|
| Snow draw | ambient `Snow` B+0xb0c; WeatherFeature snow Min/Max density (via A+0x4d14 → W+8) | `W+8` (A+0x4d14) | F1/F2, `0x141e33860`, `vsSnow/gsSnow/psSnow` |
| Rain draw | ambient `Rain` B+0xb04; WeatherFeature rain density (A+0x4d18 → W+0xc) | `W+0xc` | F5/F6, `0x141e33e60` (48000×cRainDensity in `gsRain`); `cRainDensity` (cbPerFrame+0x114) |
| Rain gust | ambient `RainGust` B+0xb08 | `W+0x10` (A+0x4d1c) | `cRainGustIntensity` (`cRainGustIntensity` in `psRainParticle`), cast on water |
| Light / clouds | ambient light graphs, B+0xb10 fog density, B+0xb14..b20 fog colour, CloudParams B+0x7e8/7ec | `W+8`, `W+0xc` (and `W+0xd4..+0xe0` lightning only if raised; `W+0xd0` flash strength read by caller) | `0x141e74050` → B+0x90/b0/76c/78c/754/75c/764/7b8/7e8/7ec → cbPerFrame/cbScattering |
| Fog | ambient `WeatherFogDensity` B+0xb10, `WeatherFogColor` B+0xb14..b20 | (same t2 from W+8/W+0xc) | same blend; FogBank instances not density-driven |
| Wetness/gloss | ambient `Wetness` B+0xb00, `Rain` B+0xb04 | `W+0x14` (A+0x4d20), `W+0xc` | `cWetness`, `cRainDensity` → `ApplyPuddles`, `ApplyRainRipples` |
| Sound | audio table `RainRtpc`/`SnowRtpc`; data states `Weather_Rain`/`Weather_Snow` | INFERRED reads `W+0xc` (not traced) | not traced (UNKNOWN) |
| Wind | WeatherFeature `<Wind>` (ChangeInterval etc.), ambient `WindStrength` A+0xbcc | `W+0x1c` gust, `W+0x20` add, `W+0x24` heading → `W+0x28/+0x2c/+0x30` | cbPerFrame wind, snow/rain/debris/clouds/water; **not** density-driven |

---

## (e) WindIndicatorDecalCfg — what it is and when it is shown

- **Tag & reader (PROVEN):** `WeatherFeature/WindIndicatorDecalCfg: FileName` = `data/graphics/effects/feedback/wind_direction_decal.cfg` (`assets.xml:737927`, asset 140832). Reader `0x142129050`: presence test `0x14008cbc0(arg2,"WindIndicatorDecalCfg")` at `0x1421291f6`; if present, destroys old string at `feature+0x318` (`0x142129204..0x14212921d`), then `0x1420a1800(arg2,"WindIndicatorDecalCfg", &feature+0x318)` at `0x142129234` — stores the **path string** at `feature+0x318` (shipped `.cfg` extracted, 1,727 bytes).
- **What the file is (PROVEN, shipped data):** `wind_direction_decal.cfg` is a standard effect config (`<ConfigType>MAIN`): one particle config (`PARTICLE`) with `Transformer ORIENTATION_TRANSFORM`, `Position (-1.184551, 0.075567, 0)`, `Scale 3.4`, `FileName data\graphics\effects\particles\special\decals\wind_direction_decal.rdp`, `WindImpact 0`, `ReceiveShadows 0`, `SoftParticlesEnabled 0`, `UseDepthBias 1`, `AdaptTerrainHeight 0`, `DarkenAtNight 1`, `Color (0.667,0.667,0.667)`, `Alpha 0.59`, `IsEmitterBound 1`. The `.rdp` (extracted, 1,261 B; also 184 B `.bfg` and 797 B `.ifo`) has 1 particle, 28 frames, frame time 33.333 ms looped, `Lighting 0`, `ViewAligned 0`, `Additive 0`, texture `data\graphics\effects\feedback\icon_wind_direction.psd` (the wind-direction arrow icon). So the "decal" is a **single-particle effect / decal arrow** drawn with `icon_wind_direction`.
- **Consumer found (2026-12-30), when it is shown still UNKNOWN.** `0x1408ed370` (area/site effect logic, 3395 B; called from table entry `0x1408e4840` at `0x1408e4865`; `0x1408e4840` used at table `0x1450e9348`) resolves WeatherFeature asset 140832 at `0x1408ed9dc` via `0x142015e90`, reads `v97 = q[r24+0x318]` at `0x1408ed9ef` (or fallback string `q[q[0x1462da328]+0x10a8]` for type 0 at `0x1408ed9fa`), scans its UTF-16 length (`0x1408eda20..2c`) and calls `0x141c587d0(q[0x1462d6d58], u16(effectId), 4, arg, v91 path, &s_b8, v104)` at `0x1408edbfb`; `0x141c587d0` (307 B) resolves effect object `q[q[arg1+0x70]+arg2*8]` and sets the path string on it via `t1.vt7(t1, (v1+1)*2+2, arg5)` at `0x141c58886` (or starts `0x141c5f6a0` when absent). Also the same path participates in `0x1413b5930(&s_188, ...)` setup at `0x1408edaa9`. Whether the effect is spawned on water around ships/cursor or only in certain play states was not runtime-traced; no string `wind_direction_decal.cfg`/`wind_direction_decal` in exe (only tag `WindIndicatorDecalCfg` at `0x1452bc120`). Old note "the arrow on the water that shows the wind" (`particles-and-effects.md:2895`) remains **INFERRED**.

---

## Address / byte table (what it does; viewer use; what finds it again)

Our viewer uses none of these (see next section): every row says **not used**. "Finds again" = instruction bytes/string.

| Address | Bytes (key) | What the code does | Finds again |
|---|---|---|---|
| `0x141c390c8` / `0x141c391f1` | `48 8D 05 ...` names `0x1451e3c50` "Transparent Environment" / `0x1451e3ce8` "CloudLayer, Rain & Snow etc."; `41 B0 15` subId 21; `r9=0x141c39780` / `0x141c39830`; passId 6 | Register the two transparent-environment callbacks in `RegisterPasses 0x141c389b0` | strings `Transparent Environment`, `CloudLayer, Rain & Snow etc.` |
| `0x141c39830` | `80 79 10 00`; calls `0x141e33860/33e60/34290/34820` | weather pass callback: Snow, RainParticle+Rain, Debris, CloudLayer | bytes + call list; name string |
| `0x141d8a4d0` | path lea at `0x141d8a836` | loads `data/shaders/fx/environment.fx`; reads SNOW/RAIN/DEBRIS_CELL_SIZE/EXTENDS defines | path string `data/shaders/fx/environment.fx` |
| `0x141d8bc10` | alloc 0x61b8; vtable `0x145209230`; init cloud phases (0.014/0.018/0.032) | creates weather render state object (cbuffer/texture slots, cloud scroll accumulators) | vtable `0x145209230`, sizes |
| `0x141d8ba60` | reads `W+8`, `W+0x28`, `A+0x3c`; writes `envMgr+0x30..0x44` | snow visibility weights F1 + snow timer | `[0x1462bc7c8]` load; constants 0.25/0.5/0.75/4 |
| `0x141e32a60` | string uses `cSnowTex cRainTex cSplashTex cDebrisTex cCloudLayerTex cRainPositions cRainVelocities cbEnvironment cbFogBank cFogTexture` | resolves shader parameter/cbuffer/texture slots for environment.fx | those strings |
| `0x141f12590` | `FF 50 48` vt9, `movups` 6×16 + movsd + movd; `0x141f125fe vt9(arg1, arg2+0x78, 108)` | copies 108 B cbEnvironment from `arg2+0x78` = state+0x88 (arg2 = state+0x10) to GPU cbuffer | bytes; called from 5 sites (arg2 = state+0x10) |
| `0x141e33860` | `0x141e338b6` density gate; `0x141e33d12 vt19(...,1000,0)` | Snow technique (way 0): snow cell + visibilities + draw 1000 points | constants 1000, 3/15/30, texture W+0x50 |
| `0x141e33e60` | `0x141e33ebc` rain gate; `0x141e341a4` gust + 48000; `0x141e3420c vt19(...,48000,0)` | RainParticle sim (way 1, 4 verts) + Rain draw (way 2, 48000 points), ping-pong RTs | 48000 (`0xbb80`), `0x141db3080(...,7,...)` |
| `0x141e34290` | `0x141e342aa` gate `[0x1462bc6b8]+0x40`; `0x141e346cd vt19(...,64,0)` | Debris technique (way 3): 60-unit cell, 64 points, `debris.psd` | constant 64, W+0x70 |
| `0x141e34820` | reads `A+0x888`, `W+0x28/2c/30`, `A+0x3c`; `0x141e34bba vt19(...,4,0)` | CloudLayer technique (way 4): cloud UV scroll F4, 4 verts | constants 0.01/0.008/0.006, phases |
| `0x141e32790`→`0x141e34c10` | calls `0x141e34d0f` way 5 | Transparent Environment callback → FogBank way 5 (`fog.png`, `W+0xb0` list) | `0x141c39780`, W+0xc8 |
| `0x141e739e0` | lea strings `0x14520aea0/0x14520af00/0x14520af70/0x14520b0e0/0x14520b150/0x14520b1b0` | weather renderer slot 3: loads snow.png/rainstreak/rainsplash/cloud_layer/fog/debris textures into W+0x50/0x58/0x60/0x68/0xc8/0x70 | those path strings |
| `0x141e73650` | defaults W+0xd0=15,+d4=300,+d8=6000,+dc=3000,+e0=-1; store `[0x1462bc7c8]` at `0x141e7374f` | weather object ctor (ZJS, vtable `0x145208150`) | global store address |
| `0x141e73f10` | cosf/sinf; `clamp(sum,0.1,4)`; 2000 ms blend records | live wind → `W+0x28/+0x2c/+0x30`, snowdrift blend W+0x34..+0x48 | constants 0x14550d580 (0.1), 0x14550dbec (4) |
| `0x141d8ba60` (last) / `0x141e74050` | `0x141e741b5 t2=...`; `0x141e74216..` | weather blend of ambient/diffuse/horizon/zenith/sun/cloud/fog (§d.2) | constants 0.9/0.55/0.85/0.8/0.01/3.5/0.1/0.2 |
| `0x141e74d10` | uses `W+0xd4..+0x1c4` (not W+0xd0), RNG `0x1443f7aac` | lightning state machine (storm stage) | defaults 300/6000/3000/-1; `W+0x1c4` **[WRONG, 2026-12-30, `checks`: the lightning needs no script; it runs by itself as soon as the rain density is 1 (`0x141e74d2c`), see the mark under "Job 224"]** |
| `0x141e965f0` | `0x141e96644..94`: copies A+0x4d14→W+8, +4d18→W+0xc, +4d1c→W+0x10, +4d20→W+0x14, +4d24→W+0x18 and `[0x1462bc6b8]+0x40` | activation copy ambient weather runtime fields into weather object | reads `[0x1462bc7c8]`, `+0x4d60` |
| `0x141e678a0` | `0x141e6801a..45` cWetness; `0x141e68067..91` cRainDensity; `0x141e67fe1..0x141e68003` wind | cbPerFrame fill: `cWetness`, `cRainDensity`, `cWind*`, `cSkyCloudDensity`, `cLgtAmbient/Diffuse`, `cAirQuality` | offsets `[rdi+110h/114h]`, `[rax+0BA0h/0BA4h]` |
| `0x141da2ef0` | `0x141da3339` reads `A+0xba4/w+0xc` and `A+0xbac/w+8` | cbScattering fill (weather part of fog/scattering) | `mov rax,[r8+4D60h]` |
| `0x1420baa60` | strings `RainRtpc` at `0x1420bbb13`, `SnowRtpc` at `0x1420bbb29` | parses audio name table into `+0xc64/+0xc68` | strings |
| `0x14076adb0` | reads `i[r2+0xc64]`, calls `0x144020180` | INFERRED Wwise RTPC setter using RainRtpc id | asset 9899004, +0xc64 |
| `0x142129050` | `0x1421291d0/1e7` fade denominators → +0x310/+0x314; `0x142129234` path → +0x318 | WeatherFeature parser (fade + wind decal path); confirms old lead | tag strings `RainFadeOut/InDenominator`, `WindIndicatorDecalCfg` |
| `0x14028e470`, `0x14028ebe0` | asset 140832 via `0x1462da330`; `0x142015e90`; `tick 0x14028c950` | weather scheduler: reads preset/config fields, random walk update (224A's formula) | GUID 140832, RNG `0x1402667e0` |
| `0x141e739e0` vs `0x141ec3510` | `0x141ec377a` lea `rainsplash2_bump.dds` | water texture setup loads `rainsplash2_bump.dds` (cWaterRippleBumpMap), not weather pass | path string `data/graphics/effects/environment/rainsplash2_bump.dds` |
| `0x1408ed370` | uses asset 140832 + `0x142015e90`; `0x1408ed9ef` reads `q[r24+0x318]` WindIndicatorDecalCfg, passes path to `0x141c587d0` at `0x1408edbfb` | area/site effect logic: resolves WeatherFeature 140832 and feeds the decal cfg path to effect start (consumer in (e)); called from table entry `0x1408e4840` at `0x1408e4865` | GUID 140832; `0x1408ed9ef/0x1408edbfb`; table `0x1450e9348` |

Shipped shader source rows (all PROVEN, extracted to scratch `data/shaders/...`): `environment.fx` lines 14 (RAIN_SPLASHES_ENABLED), 20-79 (cbuffers/textures), 109-312 (Snow), 381-700 (RainParticle/Rain), 704-870 (Debris), 1765-1844 (state blocks), 1850-1999 (techniques); `constants.fxh` 117-120 (`cWetness`, `cRainDensity`, comment "used for size of water puddles"), 323 (`cWaterRippleBumpMap : register(t16)`); `functions_snow.fxh` 5-179 (`mSnow`, `ApplySnow`); `functions_wetness.fxh` 10-41 (`ApplyPuddles`); `functions_water.fxh` 247-280 (`ApplyRainRipples`); `functions_environment.fxh` 10-22 (`GetAirQuality`, `TintRain`).

---

## Viewer today (read-only, lines cited)

- **No weather drawing at all in `rust/render` or `rust/files`**: search for `rainstreak|rainsplash|snow.png|cloud_layer|environment.fx|cWeather|vsRain|gsSnow|psSnow|cSnowTex` matches include non-comment code (`rust/render/src/wind_text.rs:143` loads `functions_environment.fxh`; `rust/files/src/surface_shader.rs:11` `const AIR: &str = "functions_environment.fxh"`; `rust/files/src/clouds_117.rs:115` string `cWeathermapScale`, Anno 117 only; comments at `atmosphere_117.rs:13`, `wind_text.rs:3`), but none is an Anno 1800 weather pass; no rain, snow, wetness, weather fog or lightning drawing exists. So for job 224 (c), (d) viewer status is **MISSING**; (e) **MISSING** and target unknown.
- `rust/files/src/daylight_1800.rs` (559 lines): reads local/global ambient documents and day curves (`0x141e77c20` clock, `0x141c719f0` sun, `0x141e79570`), no weather tags (0 matches for `rain|snow|weather|cloud|SkyCloud|Wetness|fog`); it reads `wind_strength: own.number("windstrength")`, `wind: own.numbers("winddirection", ["x","y"])` at lines 438-439 (base ambient wind only). So the `Wetness/Rain/RainGust/Snow` ambient tags and `WeatherFogDensity/Color` are not read by it.
- `rust/files/src/cloud_shadow_1800.rs` (148 lines): lines 5-9 comment that each frame `0x141e9e5c6..` adds `seconds * speed * wind(strength +28, x +2c, z +30) * four exe numbers` to `cCloudShadowsDeltas`; lines 39-79 read the per-strength pictures (`drift` line 39, `moved` lines 64-68, `of_frame` line 72, `picture` line 79) and `0x141e9e554` numbers. So the viewer's cloud shadows already use the wind fields, not weather density.
- `rust/files/src/regions.rs:172`: `WeatherFeature` asset only feeds the wind turning (`Turning::of_1800(text)`), consistent with `particles-and-effects.md:2883`.
- `rust/files/src/wind.rs`: lines 36-47 parse only `Default > Wind` of the WeatherFeature asset; lines 65-76 define the `Gust::Anno1800` / `Gust::Anno117` exe numbers (gust `0x141e73e00`, strength `0x141e73f10`, clock/circle addresses in `rules_1800` lines 116-135), used for cloth/plants/clouds; no density field read.

---

## Leads: old facts re-read or marked

- `0x141e32a60 "rain/snow constants"`: **confirmed 2026-12-30** — it is the environment.fx shader-parameter resolver (binds named textures + cbEnvironment/cbFogBank slots; called from `0x14f979b70` → `0x141d8bd40` table `0x1451fcff8`), not a value table; writes state `+0x18..+0x108`, `+0x2130`.
- `0x141e32a60 called by 0x14004f950` lead: **confirmed** (string init `0x14004f950(&s, "cSnowTex")` then lookup `0x141e676e0`).
- `0x141de8470` / `0x141d9f4c0` (terrain snow readers): **not read** in this piece.
- files read at `0x141e739e0` / `0x141ec3510`: **confirmed with correction** — `0x141e739e0` loads `snow.png`, `rainstreak.dds`, `rainsplash.dds`, `cloud_layer.png`, `fog.png`, `debris.psd`; `0x141ec3510` loads `rainsplash2_bump.dds` (water `cWaterRippleBumpMap`), **not** `snow.png`.
- `ANNO1800-LIGHTING-MAP.md` J.5/J.6 (weather blend, cWetness/cRainDensity, storm stage): **confirmed 2026-12-30** by re-reading `0x141e74050`, `0x141e965f0`, `0x141e678a0`, `0x141e74d10`, `0x141e73f10` (`0x141e74621` cloud param is `old*(1-0.6*t2)`, matches "× 1−0.6 t2").
- `particles-and-effects.md:2908-2912` (environment.fx descriptions): **confirmed 2026-12-30** (lines and technique names); `particles-and-effects.md:2894-2895` "RainFadeIn/Out 35, WindIndicatorDecalCfg arrow on water": values **confirmed** (both 35, `assets.xml:737925/737926`), "arrow on the water that shows the wind" is **INFERRED** (the cfg is a particle decal with `icon_wind_direction.psd`; when shown not found).
- `particles-and-effects.md:2948` "lightning not found as weather": **partly WRONG/refined** — 1800 has a lightning state machine `0x141e74d10` driven by `W+0xd4..+0xe0` (defaults 300/6000/3000/-1; `W+0xd0=15` read by caller `0x141e74050` at `0x141e747e1` for flash strength) and rain density; no shipped WeatherFeature tag read for it in `0x142129050`, so whether normal play raises it was not found (UNKNOWN). **[WRONG, 2026-12-30, `checks`: the lightning needs no script; it runs by itself as soon as the rain density is 1 (`0x141e74d2c`), see the mark under "Job 224"]**
- `ANNO1800-WATER-ENGINE-MAP.md` §10.3 / job 69 wind: heading `W+0x24`, strength/gust formulas **confirmed 2026-12-30** in `0x141e73f10`; the wind scheduler's asset lookup confirmed in `0x14028e470`; the full preset-selection formula is 224A's.

## What was not read

- `RegisterPass` `0x141c3d9f0` body (why two records share pass 6/sub 21; their order in the frame).
- Rain simulation target texture formats/sizes beyond technique declarations; `0x141db3080` body; parity/SRV rebinding semantics of `cRainPositions`/`cRainVelocities` (previous vs current frame).
- `0x141e34820` full cell/gate details (only the scroll/gust formulas read); `0x141e33860`/`0x141e34290` exact loop step/signs beyond `short` formulas (marked INFERRED).
- `0x141d8bc10`/`0x141d8a4d0` scattering/fog-bank parts other than defines/rain targets; `0x141e34c10` fog-bank cbuffer fill (fog-bank instance data writer not read).
- Sound: Wwise engine calls behind `0x144020180`, RTPC values, weather ambient events; `0x1420baa60` field readers in audio code.
- `0x1408ed370` (third 140832 user) read 2026-12-30: reads +0x318 WindIndicatorDecalCfg and passes it to `0x141c587d0` (consumer in (e)); exact play state of that effect not traced. `0x14028e470`/`0x14028ebe0` density-update formula belongs to 224A.
- When the `WindIndicatorDecalCfg` effect starts (consumer `0x1408ed370` known); lightning activation in normal play; writers of `cbMaterialSnow.cSnowDensity`. **[WRONG, 2026-12-30, `checks`: the lightning needs no script; it runs by itself as soon as the rain density is 1 (`0x141e74d2c`), see the mark under "Job 224"]**
- Anno 117 entirely.

## Formulas whole (summary of F1-F6, d.2, d.4, d.6)

All formulas above are in the sections named; numeric checks were given for F1 (t4=0.9 → weights 1/1/1/0.6), F2 (cam 100,50,100 → cell (90,27,90)), F4 (step 0.00024/frame), F5 (48000×0.3=14400), d.4 (cWetness 0.5 puddle 0 vs 0.7 → gloss 1; ripple intensity 1.5), d.6 (strength 1.03, direction (1,0)).

## Job 249 — what happens when a ship is destroyed (both games: proven start paths; ship sink state machines UNKNOWN) (subagent 249; merged 2026-12-31)

**Read again by `checks`, confirmed 2026-12-31:** Anno 1800: bit 3 of the flags leads to 0x140c156f0 (0x140c14a99, 0x140c14abb), but only when the object also has component 338 (0x140c14aaf); there object 1001521, 0.3 m lower (0x140c158d9), and with bit 2 and
without component 367 the state 5 for 3000 ms (0x140c159e0). Anno 117: the same with component 403 (0x14337ff81, 0x14337ff97, 0x14338091e, 0x143380abd, 0x143380bac to 0x143380bcd). **Still open, as the answer says itself:** how deep and how tilted a ship sinks, how long the wreck
stays, and who starts it for a ship. Nothing about sinking ships can be built from this answer.

Date: 2026-12-31. Time-box 15 min hit before both ship-specific state machines were read. What follows is proven today
from the exes; the ship-only parts (wreck lifetime, depth/tilt of a sinking hull, effect/sound timeline) are stated as
NOT FOUND / not read, not guessed.

## Front summary

- **Anno 1800.** `death01` is SequenceID **1005** (properties.xml GlobalBalancing asset 2001270, datasets SequenceType
  `death01`; exe string 0x1452c9a38, no code references it directly). The code that carries it is the destroy helper
  `0x140c14650` (called once, from `CGameObject::Destruct 0x140c160f0` at `0x140c16487`): **only when destroy flags
  bit 3 is set** does it call `0x140c156f0` (`0x140c14abb`). `0x140c156f0` creates the `Dying Object` visual asset
  **1001521** at the object's position (comp 315 position minus 0.3 m in Y when available), spawns the object's
  `Dying` effect via `0x141c586b0`, and — only if flags bit **2** is set and component 367 is absent — queues a
  timed state **type 5, length 3000 ms** via `0x141c59870` (the collapse/sink-ghost record). It then resets the
  object's mesh-property state (`0x1410661c0`, `0x14106bff0`). Player demolish flags (`0x37ff0`/`0x37fd0`) have bit 3
  clear and never reach `0x140c156f0` (old note, re-confirmed from the same code today). Which caller passes bit 3
  for a *ship killed in combat* was not found: **refute fix:** at least three bit-3 Destruct caller sites exist — `0x1402956b0` at `0x140295af1` passes literal `0x33ffc`, plus area-wide `CConstructionArea::DestroyAllBuildings 0x140b11ad0` (`0x37ffc`/`0x33ffc`) and `DestroyAllBlueprintBuildings 0x140b12470` (`0x37ffc`). **`0x37fbc` is NOT an 1800 immediate:** bytes `BC 7F 03 00` at `0x142669016` are displacement bytes of `80 3d ee bc 7f 03 00` (`cmp byte [0x145e64d08],0`); the 0x142668d20/0x37fbc health-destruction lead is removed. 1800 ship/health bit2+3 caller NOT FOUND.
- **Anno 117.** No `death01` name in 117 settings or exe. The analogous destroy-flag dispatch is `0x14337fdb0`
  (caller `0x1433814e0`), which today shows: bit 5 → sound event **6** (arg2==1) or **50** (arg2==2), proven from below-boundary call site `0x14337ff16/23/3d`, passed to **protected `0x14f1be8b0`** (>=0x1478ed000; body NOT read/UNKNOWN; refute fix — drop protected byte test/call details); bit 4 → `0x14337fef9` `0x143380230` (BlueprintStateChanged
  event); bit 12/kind 2 + `b[obj+0xb4]&1` → `0x143703830`/`0x1434efb10` (affordability bookkeeping); bit 7 with
  comp `q[obj+0x20]` → `0x1429f8cd0` health ruin-state query; bit 3 → `0x143380820` (`0x14337ff9e`), which creates the
  same `Dying Object` **1001521** via protected `0x14e92ad90`, builds the effect position (component 386 direction,
  normalised, plus offset; Y − 0.3 m), and sends the state-5 record through `0x1422d43a0` to protected `0x14a27b610` (body NOT read/UNKNOWN). **Refute fix:** state 5 (`r9b=5` at `0x143380bbe`) and 3000 ms (`[rsp+28h]=0xBB8` at `0x143380bac`) are PROVEN at the below-boundary call site, not an old-note guess; gated by `i[r6+0x10]!=-1`, `(arg2>>2)&1`, `0x14337d450(arg1)==0`. The ship sink animation itself
  (`ship_02_sink.fbx` / `flagship_01_sink.fbx`, 117 `.cfg` Models/Animations, 8+28 references) and the ship's own
  "Combat 106" sequence were **not read today**; the 117 destroy path shown is the generic object path, not yet proven
  to be the ship's combat death path.
- **Old docs:** the 1800 `0x140c156f0` and `0x14106bba0`/type-5 notes in ANNO1800-OBJECT-STATE-MAP.md (lines
  3773, 3898, 3922) match today's code and are **confirmed 2026-12-31** as far as the code read goes. The 117
  sink/tilt/alpha formula in ANNO117-OBJECT-CONDITION-BITS.md (`0x1424bb7b0`) was **not re-read today** — still a
  lead, not confirmed here.

## Evidence table — Anno 1800

| Address / bytes (today's exe) | What the code does in the engine | Viewer use / finds again |
|---|---|---|
| `death01` text `0x1452c9a38`; asset 2001270 `GlobalBalancing` → `SequenceIDs/death01 = 1005`; datasets `SequenceType/death01` | Name-to-id mapping only; **no code references the string** (`both about death01`) | our show side reads 1005; finder: string `death01`, assets.xml line 740735, datasets.xml line 2292 |
| `0x140c160f0` (993 B), `0x140c16487 E8 C4 E1 FF FF` | `CGameObject::Destruct`: logs, calls `0x140c14650(obj, u16 kind, flags, …, u16 look/variant)`, then removes from area/container | not used; bytes at `0x140c16487`; callers `0x140c16b80`/`0x1414ed750`/… (32 direct callers) |
| `0x140c14650` (2013 B), call at `0x140c14abb`; bit3 test `(arg3>>3)&1` around `0x140c14a99` | Flag dispatch for destruction: bit 5 → `DestroySounds` event 7 (`0x140db8630`, `0x140c14892`); bit 14 + kind 2 → collapse starter `0x14106bba0`; **bit 3 → `0x140c156f0`** (death01/Dying path); bit 4 → ObjectDestroyed events | not used; finder: call at `0x140c14abb`, byte test order in old table |
| `0x140c156f0` (1480 B), entry reads `b[b[thread+88]+0x1570]`, saves & clears it | **Destroy helper**: guards on `q[0x1462bc260]-8` and `i16(vt2)` vs `w[obj+0x2c]&0x3f`; calls factory `0x14088ae60(…, 1001521, 0, w[obj+0xc], obj+0x40, i[obj+0x4c], 2, 0)` → **Dying Object** asset 1001521 at object position; requires comps 328/338; position from comp 315 (`0x140ceffb0`) with **Y − 0.3** (`0x14550e0ec = -0.3f`), else raw `obj+0x40`; `0x141c586b0(renderMgr, u16(fxId), i[comp338+0x10], &pos)` spawns the Dying effect; if `(arg3>>2)&1` set and comp 367 absent → `0x141c59870(renderMgr, u16(id), len, type 5, payload, 3000, 0, 0xffffffff)`; then `0x14106c340`, clears state bits from `[0x1462da328]+0x80c..0x818`, copies moment transform, `0x1410661c0`/`0x14106bff0` (mesh state reset), writes thread byte back | **not used** (show waits: sinking of a ship). Finder: immediate `0xF4831` (1001521) at `0x140c157c8` region, literal `0xBB8` (3000) at `0x140c159c6`, call at `0x140c14abb` |
| `0x141c586b0` (called at `0x140c1592c`), `0x141c59870` (called at `0x140c159e0`) | Render-manager queue entries (twice proven call pattern; details in STATE map Job 181/213 notes, not re-read separately today) | render queue |
| `0x140b11ad0` (1906 B) / `0x140b12470` (2400 B) / `0x1402956b0` | DestroyAllBuildings / DestroyAllBlueprintBuildings and third caller `0x140295b0` at `0x140295af1` passing literal `0x33ffc` (bit 3+2), 3 bit-3 caller sites total (refute fix) | not a ship path |
| `0x142669016` | **Refute fix (WRONG corrected):** `BC 7F 03 00` here is displacement bytes of `80 3d ee bc 7f 03 00` (`cmp byte [0x145e64d08],0`), NOT `0x37fbc`; 1800 exe has no `0x37fbc` immediate; delete health-destruction caller lead | NOT FOUND: 1800 ship/health bit2+3 Destruct calleres bit 3 |

## Evidence table — Anno 117

| Address / bytes (today's exe) | What the code does in the engine | Viewer use / finds again |
|---|---|---|
| `0x14337fdb0` (1151 B), called from `0x1433814e0` at `0x143381569` | Destroy-flag dispatch (mirrors 1800 `0x140c14650`): among others bits 12/4/5/7/3 (also 13->0x1433810a0, 14->0x143759c40, 1->0x14375fa70, 0->0x143760880, 8->0x142d16300, 17->0x14340f9c0, 9->protected 0x14e366410, 11->0x142cde880, 16->0x143801b90; refute fix): bit 12 + kind 2 + `b[obj+0xb4]&1` → `0x143703830`/`0x1434efb10`; bit 4 → `0x143380230` BlueprintStateChanged; **bit 5 → sound event 6 (arg2==1) / 50 (arg2==2)** passed to **protected `0x14f1be8b0`** (body NOT read; below-boundary call site `0x14337ff16/23/3d`; refute fix)(sound helper `0x14f1be8ea test b[arg1+0xb4],0x21`); bit 7 → `0x1429f8cd0(q[obj+0x20])` health ruin state; bit 3 → `0x143380820` at `0x14337ff9e` | not used; finder: call at `0x14337ff9e`, byte tests listed in notes |
| `0x143380820` (2173 B), `0x14338091e` factory, `0x143380a60..abd` position, `0x143380bcd` protected call | Creates `Dying Object` 1001521 through protected `0x14e92ad90`; position from comp 403 / object `+0x9c/+0xa4`, comp 386 direction normalised (`t4 = x²+z²; if t4>0.01 unit length else 0`) added to comp's offset, **Y − 0.3** (`-0.3f`); comp 400 → `0x14373e740(r7,1)`; state-5 sender into `0x14a27b610` (protected, body ≥ `0x1478ed000`, **not read**; old note: 3000 ms) and events | not used; finder: immediate `0xF4831`, call at `0x14337ff9e` |
| `0x1432efb60` (196 B) | Small function called from `0x1432e8dc0` (0), `0x1432ef1f0` and `0x1432ef670` — **refute fix:** callers pass `0x17fbc`, not `0x37fbc`; old note calls it health destruction; body NOT read today | keep as lead UNKNOWN |
| `0x140c156b0` (560 B) | Not the ship path: used 4× in `0x140c15310`; 1800 `0x140c156f0` analog by address only, not to be confused | — |
| Shipped: `ship_02_sink.fbx`, `flagship_01_sink.fbx` (117 `.cfg` Models>Animations; `flagship_01_sink` 28 refs/14 cfg, `ship_02_sink` 8 refs/7 cfg) | The sink animation clips exist on the ship models; 21 `.cfg` total per show-effects-polish lead (not recounted) | show of rust/effects |

## Formulas proven today

1. **1800 Dying-object placement** (`0x140c156f0`, `0x140c1588d..0x140c158e3`):
   `pos = (comp315 position x, y − 0.3 m, z)` when comp 315 exists after `0x140ceffb0`, else `(obj.x, obj.y, obj.z)` from
   `obj+0x40` (double) / `obj+0x48` (dword); **refute fix:** no "type=6 payload" — timed state type is `r9b=5`, payload pointer is `&[rbp-39h]` (`0x140c159ce lea rax,[rbp-39h]`), and the 6.0f at `[rbp-3Dh]` (`0x14550dc2c`) is one dword BELOW the struct start, not inside the passed payload (117 same: payload `[rsp+70h]`, 6.0f at `[rbp-74h]`). Range: one object position. Source: instruction literals `0x14550e0ec` (-0.3f). **Refute fix: timing fields** — `obj+0x50` duration 3000 ms, `obj+0x58` state 5; gate `b[obj+0x108] & 4`.
2. **117 Dying-object placement** (`0x143380820`, `0x143380a60..0x143380ac2`): `dx,dz` = comp 386 `+0x70/+0x74`;
   `L2 = dx²+dz²`; if `L2 > 0.01` then `(dx,dz)/sqrt(L2)` else `(0,0)`; `x = comp.x + ux`, `z = comp.z + uz`,
   `y = comp.y − 0.3 m` (`s_254 + -0.3f`). Same structure as 1800, thresholds differ (`0.01` in 117 vs none in 1800).
3. **1800 type-5 timed state length** (`0x140c156f0` at `0x140c159c6..0x140c159e0`): literal `3000 ms`, type `5`,
   delay `0`, colour `0xffffffff`, only when `(flags bit 2)` set and `obj.vt3(367,1) == 0` and effect id lookup gave a
   u16. **Not** proven today: how depth/tilt over that 3000 ms are computed on the ship model (collapses in old notes
   are building collapse kinds 11/12; ship wreck lifetime unknown).

## Shipped checks

- 1800 `death01` = 1005: assets.xml line 740735 (asset 2001270 GlobalBalancing > GlobalConfig > SequenceIDs), datasets line
  2292 (SequenceType). `Dying Object` asset 1001521 at assets.xml line 630094.
- 1800 `death_01.rdm` named by 30 `.cfg`; `clipper_destruct.rdm` by 5 `.cfg` (example `data/graphics/vehicle/clipper/…`).
- **Refute fix:** "`0x37fbc` byte pattern `BC 7F 03 00`: 1 occurrence at 0x142669016" is a false positive (displacement bytes of `cmp byte [0x145e64d08],0`, not a flags immediate); 1800 has no `0x37fbc` flag constant.
- 117 no `death01`; `ship_02_sink` 7 cfg / 8 refs; `flagship_01_sink` 14 cfg / 28 refs (examples: `twitch_drop_01`,
  `skin_01_caeso` ship_02 / flagship_01 cfgs).

## Old-note marks (for parent to place; do not edit old text)

- `docs/anno1800/engine/runtime/ANNO1800-OBJECT-STATE-MAP.md` line 3773 statement that `0x140c156f0` is only run when
  destroy flags bit 3 set: **confirmed 2026-12-31** (code `0x140c14a99..abb`, call at `0x140c14abb`; helper reads
  `shl 2`/bit 2 for the 3000 ms type-5 record).
- Same doc line 3898 (`0x140c156f0` creates 1001521, `0x141c59870(...,5,...,3000)`): **confirmed 2026-12-31**; add that
  the 3000 ms record is gated by destroy flags bit 2 and comp 367 absent (`0x140c15939..53`), and Y offset −0.3 m via
  comp 315.
- `docs/shared/fixes/sound.md` line 3629 (WRONG for normal demolish): **confirmed 2026-12-31** (player demolish flags in
  callers `0x14027e880` → `0x37ff0`/`0x37fd0`, no bit 3).
- `docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md` lines 4876/4891/4995 (117 collapse sink
  `−0.1·pow2(min(t/0.05,1))−3t³`, tilt `clamp((t−0.1)/0.9,0,1)·π/2·0.05·0.5`, alpha `1−clamp((t−0.7)/0.3,0,1)`):
  **not re-read today** — remains an unconfirmed lead for the parent (job 182 source `0x1424bb7b0`).
- Same doc line 4876/4936 (`0x37fbc` from health destruction `0x1432efb60`): **refute fix:** `0x1432efb60` exists (196 B,
  3 callers) and its callers pass `0x17fbc`, not `0x37fbc`; body unread; mark placed at line 4936 too.
- `show-effects-polish.md` lines 950/967 are file/asset leads only, unitemised; their exact counts not recounted here.

## Counts

**Refute fix counts:** PROVEN (today): 9 facts/groups (1800 death01→1005; Destruct→0x140c14650; bit3→0x140c156f0; helper creates 1001521, −0.3 Y; bit2+comp367 gate for 3000 ms type 5; reset/cleanup; 117 dispatch call-site events 6/50 and other bits; 117 Dying-object placement; 117 factory call/state-5 3000 ms at call site/protected sender existence). Protected `0x14f1be8b0` body, 0x37fbc/0x142668d20 lead removed, and type-6 payload removed are NOT counted.
INFERRED: 3 (117 destroy path is the one a sinking ship uses; 117 ship combat death path generic; wreck stays from ship `death_01.rdm`/`ship_02_sink` clip length).
UNKNOWN / NOT READ: wreck lifetime; depth-over-time and tilt formulas for a sinking ship (both games); full effect and
sound timeline of the sink; **refute fix:** 0x142668d20/0x37fbc lead removed (false positive — RIP displacement bytes); 117 `0x1432efb60` body and protected `0x14a27b610`/`0x14f1be8b0` bodies; 117 ship state machine ("Combat 106") and who starts it; 1800 `0x141c586b0`/`0x141c59870` internals (not re-read today).
NOT FOUND: 117 `death01`; **refute fix:** 1800 ship/health bit-2+3 Destruct caller (0x37fbc not an 1800 immediate; three bit-3 callers are `0x1402956b0`@`0x140295af1` with `0x33ffc`, `0x140b11ad0`, `0x140b12470`).


## Job 251 — Both games, each on its own: the course of a fire (subagent 251; merged 2026-12-31)

**Read again by `checks`, 2026-12-31. WRONG for Anno 1800: growing and healing are swapped, here and in the names of the formulas.** The settings of the fire begin at +0x20 of `cfg` (0x142276793 hands `t9 + 0x20` to the reader 0x142274390), so
`cfg+0x30` = IntensityLimit, `+0x34` = IntensityIncreaseRate, `+0x38` = IntensitySelfHealRate, `+0x48` = DefaultIntensity, `+0x4c` = IntensitySelfHealBaseChance, `+0x50` = IntensityIncreaseBaseChance, `+0x54` = IntensitySelfHealBlockingTicks. Therefore:
- **G is the chance to HEAL**: `(1 - A / 100) * IntensitySelfHealBaseChance * factor(+0xd0)`, plus `IntensitySelfHealBaseChance / F` where F < 1, and 0 until more than IntensitySelfHealBlockingTicks steps passed without anything (0x140abf675, 0x140abf6e8).
- **H is the chance to GROW**: `(A + IntensityIncreaseBaseChance - intensity) * factor(+0xd4)`, times F where F < 1, kept in 0 to 100 - G (0x140abf7b1).
- **Action 3 (roll below G): the fire begins to heal.** `f[comp+0x1d8] = IntensitySelfHealRate` (0x140abf850), and from then on each step takes that off the intensity without a roll (0x140abf5dc, 0x140abf60a). It is no timer and blocks nothing.
- **Action 1 (roll below G + H): the fire grows** by `f[comp+0x1d4]` = IntensityIncreaseRate up to IntensityLimit (0x140abf8a8); a new fire begins with DefaultIntensity (0x140aba7fc, 0x14103f8a6, 0x14103f8ae). Action 2: nothing, the step is counted.
**confirmed 2026-12-31:** the time of the next step (0x140ac2b09); Anno 117's size of a fire, 0x143738510: up in 3000 ms from 1 to 255, down in 2000 ms after the stop. (The row in the evidence table that still says `stop - now` is WRONG; it is `now - stop`.)
Not read again: the damage, the openings (built and tested already in `burnt_1800.rs`), sounds, ruin and the start and stop functions of Anno 117.

Time-boxed extraction (~15 min): only what is below was re-read today with `anno_research.exe` (installed exes,
`short/code/bytes/about`); everything else in the two old docs is marked as **not re-read today** (AGENTS §3 lead).
No repo file edited; scratch only. All Anno 117 addresses cited are below 0x1478ed000.

---

## Front summary

### Anno 1800
- Fire = incident kind 0 (`FireIncident` asset 2001025, `IIncident` object `SEM` 0x200 B). Effects stand at the
  building's `FireDummy` dummies (art asset cfg lists from old doc, not re-read today). Burn damage grows/flames
  through intensity 0..100 → effect damage byte `int(intensity/100*255)`.
- **One step of `TickInfectedBuildings` 0x140abf3d0** (per infected building, next time `q[comp+0x1e8]`):
  - skipped while `now < q[comp+0x1e8]` (protected) or kind config missing;
  - if debuff timer `f[comp+0x1d8] > 0`: `intensity -= f[comp+0x1d8]` (no roll this tick);
  - else roll `r = U[0,100)` (0x141fa9690):
    - grow term `G = (1 - A/100) * f[cfg+0x4c] * f[region + idx*48 + 0xd0]` where `A = f[comp+0x18+kind*88]`
      (NOT intensity); factor `F = 0x140ac2b20(inc)` = `entry+0x70 chance / max(1, i[inc+0x15c])` (0 if no area
      manager); if `F < 1` then `G += f[cfg+0x4c] / F`; zero while `i[comp+0x1dc] <= i[cfg+0x54]`;
    - heal/bonus term `H = (A + f[cfg+0x50] - intensity) * f[region + idx*48 + 0xd4]`; if `F < 1` then `H *= F`;
      clamp `H = max(H,0)`; clamp `H = min(H, 100 - G)`;
    - `if G > r` → **action 3**; else `if G + H > r` → **action 1**; else **action 2** (tick counter++);
      action stored in `b[comp+0x214]` (if active incident matches).
    - next tick: `next = now + int((q[cfg+0x28] - q[cfg+0x20]) * U[0,1)) + q[cfg+0x20])` (0x140ac2a50, ms).
    - **action 1**: `intensity = max(min(f[cfg+0x30], intensity + f[comp+0x1d4]), 0)` (this is the growth);
    - **action 3**: `f[comp+0x1d8] = f[cfg+0x38]`, `b[comp+0x1e0] |= 2` (self-heal block timer; old doc called this "grow" — WRONG);
    - update effects/proximity (`0x140ac2700`, `0x140ac28c0`), remove if intensity ≤ 0 (`0x140abb310`); if the
      list becomes empty the manager stops the incident next tick.
- **Burn damage**: `0x140cea3b0` applies `DamagePerFireTick` (asset 2001025: 20) through `0x140cec030` when the
  building passes comp347 bit2 + obj+0x58 bit0 and is not debuffed/off; caller `0x14150d880`; `FireTickRateMs` (3000)
  is at config `+0x2c`, timing consumer NOT traced today (UNKNOWN).
- **Openings burn** (PROVEN today, code 0x141ca637e..0x141ca63d1): only models with `RenderPropertyFlags` bit 16
  (`0x10000`, switch 0x141cc6176, `bt eax,0x10`) and a `.bfg`: in the MODEL draw `0x141ca61d0` each frame:
  `m = ((min(N,4)+1)*B) >> 8`; `s = ((obj_addr>>6)&31) % N` (addr = state-0x50); mask = N-bit rotation of
  `(1<<m)-1` left by `s`; debug bit 24 of renderer `[0x1462D7748]+0x310` forces `0xFF`; stored in `state+0x3C`
  bits 1..8. (`debug bit24` wording from plan job 53, code at 0x141ca6363-77 re-read today.) B = state damage byte.
- **Brigade**: shipped: building `institution_02 (Fire Department)` asset 1010463 has `IncidentResolver`:
  `ResolverUnit 100579`, `SpecialUnit 100580`, `ResolvableIncidents Fire` (both about IncidentResolver today).
  Story cfg list `ci_fire_story_01..03.cfg` (asset 2001025, old doc). When the brigade starts / travel / water
  rate is in `CAreaIncidentManager` resolver code (0x14079e4d0, 0x1407a04b0) **NOT decoded** (UNKNOWN, out of box).
  The only mechanical extinguish in the incident model re-read today is the debuff `f[comp+0x1d8]` subtraction above;
  writer of that field besides action 3/reset was not found today (UNKNOWN).
- **Ruin**: when HP reaches 0 (from repeated 20-damage fires), 1800 Job 239 / sound.md (confirmed 2026-12-30, not
  re-read today): `HasRuinState` (Attackable+0x50) → `DeactivateToRuinState 0x140cf0090`, event 22 `BuildingRuined`
  at 0x140cf075a, same cfg under Ruin condition bit 0x02000000, collapse 0x141caaf31; without `HasRuinState` →
  Destruct 0x140c164e0 (`DestroySounds`, event 7).
- **Sounds**: `IIncident` event mapping 0x140ac1770: kind 0 → event 19 `IncidentSounds/InfectedFire` (+0x250),
  told in AddBuilding 0x140aba9c6, stopped RemoveBuilding 0x140abb9ed (sound.md, not re-read today); Murmur
  `IncidentFire` → MurmurEvent 239956 Priority 10 WeightFactor 3 (SessionSoundConfig 9899004, `both about` today);
  ruin sound see above.

### Anno 117
- Fire = infection kind (`IncidentInfection` asset 23870 "Infection Fire"): `DamagePerTick 8` (Percental 0),
  `MinDamagerTimerMS 1000`, `MaxDamageTimerMS 5000`, `CanBeCured 1`, `MaximumInfectionsPerBurst 4`,
  `RemovalInterval Min 720000 Max 960000` (ms), `IncidentMurmur IncidentFire`, `IncidentSoundEmitter BLDIncidentFire`,
  `BurstEffects` (both about IncidentInfection today: assets.xml lines 14792-14808).
- **Start** `CPropertyIncidentInfectable::TryStartInfection 0x1437348d0` (installed exe, bytes `48 8b c4 48 89 58 10 44 89 40 18 55 56 57 41 54`):
  gates: host flag `b32 at [obj+0xb4]>>5` clear, `q[+0x68]==0`, check 0x143735f50 unless force; stores target asset
  guid `q[+0x68]=arg2`, kind/guid `i[+0x70]=arg3`; start time `q[+0x78]=now` (session clock via
  `[thread+88]+0x1c0` or `[0x1472e6600]+0x98+0x64`); stop time `q[+0x80]=0x7fffffffffffffff`; **refute fix:** clears bit 2 of `b[+0x108]` at `0x1437349fd & 0xfb` then ORs 4 (`0x143734a04`) when force arg4 or `b[asset+0x6e]!=0`; calls 0x1437370e0 (placing at 0x1437371ce/0x143737337), 0x1437374d0, 0x143737c30, starts incident
  sound `0x143737f70(arg1,1)` at 0x143734b82.
- **Effect placement** helper 0x1437370e0 (996 B; installed equivalent of old 0x143733860): computes damage byte
  `r3 = 0x143738510(infection)` then calls placing `0x143c2abd0(obj, i[+0x70] guid, 0, u8(damage), &out, ...)` at
  0x1437371ce (and 0x143737337 for spread target). 0x143c2abd0 is the dummy-placing function (position/direction;
  vertical test 0.707 per its notes).
- **Burn size curve** `0x143738510` (220 B; bytes `65 48 8b 04 25 58 00 00 00 ...`; called from 0x1437370e0 at
  0x143737191, 0x143736230, 0x143041c30):
  - before stop (`q[+0x80] == 0x7fffffffffffffff`): `t = clamp((now - q[+0x78]) / 3000 * 255, 1, 255)` (PROVEN; returns eax=int(t))
    (clamp min is 1, not 0; 3000 ms at 0x146324610, 255 at 0x146324540);
  - **refute fix:** after stop: `t = clamp((now - q[+0x80]) / 2000 * 255, 0, 255)` (`0x143738589 sub rax,rcx` = now−stop; 2000 at 0x1463245f4); returns `al = ~u8(int(t))` while xmm0 = un-inverted t (byte starts 255 at stop, falls 0 by stop+2000 ms). `now` = session clock (same as above, at 0x143738533-567).
- **Stop** `StopInfection 0x143734ec0` (2085 B; bytes `40 55 53 56 57 41 54 41 55 41 56 41 57`): logs, sets
  stop time `q[+0x80] = now` (0x1437351f7/0x14373529b→0x143735202), clears active `q[+0x68]=0, i[+0x70]=0`
  (0x14373530b/0x143735301), ends incident sound `0x143737f70(arg1,0)` at 0x14373521e, calls **refute fix:** `0x1437383f0(arg1,0)`
  at 0x143735463, sends area-incident resolution notifications 0x143784160/0x1437841a0 at 0x143735294/0x1437352ba.
- **Sound**: `IncidentSoundEmitter BLDIncidentFire` (+0x4a, reader 0x142969ad0; sound.md Job 78: type 16
  `IncidentSounds/BLD_IncidentFire` +0x4e8, loop; starts/stops through 0x143737f70→0x143783cc0, which also sets
  SessionSoundConfig switch `ObjectInfectedSwitch`). Today's short confirms start at 0x143734b82 and stop at
  0x14373521e. Asset 24161 "Infection Inferno" also uses `BLDIncidentFire` (both about today).
- **Damage / cure / spread / removal**: shipped values above; the code that consumes DamagePerTick every
  1000..5000 ms, MaximumInfectionsPerBurst, RemovalInterval, CanBeCured and the resolver that sends firefighters
  (`CPropertyIncidentResolver::SendResolverToTarget 0x143768470`; `DistributeResolvers 0x143046890/0x143095db0`)
  were NOT decoded today (UNKNOWN). Reader `0x142969ad0` stores DamagePerTick at struct +0x18, CanBeCured +0x28,
  MaximumInfectionsPerBurst +0x2c (both about today); RemovalInterval sub-reader 0x14233f7a0 stores Min/Max.
- **Ruin**: HP 0 → 117 `RuinStateHelper::EnterRuinState 0x1437b09a0`; sounds OBJ_RuinedByCombat 51 / OBJ_RuinedOwned
  19 / OBJ_RuinedNotOwned 63 (sound.md, confirmed 2026-12-30, not re-read today); ruin cfgs given by asset
  (`RuinStateConfig`/`RuinCfgs`; show-effects-polish.md, not re-read today).
- **Openings**: Anno 117 has no burnt-hole mask (burnt_1800.rs `Burnt::read` returns None for 117; plan job 53/239).

---

## Evidence tables (what was read today, 2026-12-31)

### Anno 1800 (installed Anno1800.exe)

| Address | Bytes (first) / constants | What the code does in the engine | Viewer use / finder |
|---|---|---|---|
| `0x140abf3d0` TickInfectedBuildings (2455 B) | `48 8b c4 48 89 48 08 55 53 56 57 41 54` | One tick of all infected buildings of an incident: debuff subtraction, grow/heal chance roll, intensity change, effect/proximity update, remove at ≤0. Called from base tick 0x140ab9120 at 0x140ab9136. | Not used (viewer has no incident manager; old doc 22.7). Finder: bytes. |
| `0x140abf6e8` (inside) | code: `call 0x140ac2b20; comiss xmm12,xmm0; jbe; movss xmm1,[r14+4Ch]; divss xmm1,xmm0; addss xmm6,xmm1` | Grow chance: if `0x140ac2b20` result < 1, adds `f[kindCfg+0x4c]/result` to `(1-A/100)*f[cfg+0x4c]*f[region+idx*48+0xd0]`. | Not used. Finder: bytes around 0x140abf6ed. |
| `0x140abf7a2..7d6` (inside) | code: `mulss xmm7,[rdx+rcx*8+0D4h]; call 0x140ac2b20; comiss xmm12,xmm0; jbe; mulss xmm7,xmm0` | Heal/bonus chance: `(A + f[cfg+0x50] - intensity) * f[region+idx*48+0xd4]`, multiplied by factor only when factor < 1, clamps ≥0 and ≤100-G. | Not used. Finder: bytes. |
| `0x140abf84e..8a8` (inside) | short: action 3 writes `f[comp+0x1d8]=f[cfg+0x38]`, `b[comp+0x1e0]|=u8(v35-1)` (=2); action 1 writes `f[comp+0x1d0]=max(min(f[cfg+0x30], comp+0x1d4 + old),0)` | Action 1 = intensity growth by `comp+0x1d4` up to `cfg+0x30`; action 3 = set self-heal block timer (`cfg+0x38`) and flag bit 2. | Not used. Finder: bytes at 0x140abf850 (`f[r6+1d8]`), 0x140abf858 (`or`). |
| `0x140ac2a50` (208 B) | `48 89 5c 24 08 48 89 74 24 10 57 48 83 ec 20` | Schedules next tick: `next = now + int((q[cfg+0x28]-q[cfg+0x20])*U[0,1)) + q[cfg+0x20])` (U = 0x141fa9690(rng,0,1)); stores `q[comp+0x1e8]` if comp active IID matches incident. | Not used. Finder: bytes; called at 0x140aba9d1 and 0x140abf826. |
| `0x140ac2b20` (233 B) | `48 89 5c 24 08 48 89 74 24 10 57 48 83 ec 40` | Area chance factor for incident kind: `0x1407a0190(areaMgr entry, kind) / max(1, i[incident+0x15c])`; returns 0 when `[thread+88]+0x15a8`/`+0xb0` missing; refreshes thread cache from 0x14025fd30. | Not used. Finder: bytes; called 0x140abf6e8/72a/7b1. |
| `0x140ac1bc0` (89 B) | `r1 = [0x1462da330].vt3(asset 2001023); r4 = 0x14202c290(2001025 for kind)` | Kind config getter: general asset 2001023 → kind GUID (kind 0 = 2001025) → `0x14202c290` property struct (`+0x20/+0x28` qword next-tick min/max ms, `+0x30` limit, `+0x38` block time, `+0x4c/+0x50` chance terms, `+0x54` int tick threshold). | Not used. Finder: bytes. |
| `0x14089f230` (83 B) | `48 83 ec 28 48 8b 0d f5 b0 a3 05 ba 7f 88 1e 00` | Getter for the FireIncident property struct: general 2001023 → kind 0 asset (2001025) → `0x14202c890`; returns `+0x28` = DamagePerFireTick (old reader 0x14227d2f0: +0x28 DamagePerFireTick, +0x2c FireTickRateMs). Referenced at 0x140cea445/0x140cee02a/0x140cf3922. | Not used. Finder: bytes `ba 7f 88 1e 00`. |
| `0x140cea3b0` (338 B) | `40 56 48 83 ec 40 48 8b f1 ba 5b 01 00 00` | Applies fire tick damage: requires comp347 `b[+0x10]&4`, obj `b[+0x58]&1`, incident exists (`b[inc+0x23]==0`) unless debuff branch; `v2 = i[r5+0x28]` (DamagePerFireTick 20); if `v6>0` calls damage `0x140cec030(healthComp, float(v6), pos, owner, 0)`. Called from 0x14150d880 at 0x14150da52. | Not used. Finder: bytes; getter call at 0x140cea445. |
| `0x141cc6176` | `41 8b 44 24 38 0f ba e0 10 0f 83 46 07 00 00` | `bt eax,0x10` on RenderPropertyFlags: gates burnt-hole path (`.bfg`, voxel, damage effect) when bit 16 (0x10000) clear. | Used: `rust/files/src/burnt_1800.rs` SWITCH pattern; test asserts bit 0x10000. Finder: bytes `418b4424380fbae0??`. |
| `0x141ca61d0` MODEL draw (1389 B, 5 parts) → `0x141ca637e..0x141ca63d1` | `0f b6 44 24 60 b9 04 00 00 00 44 3b d9 41 b9 01 00 00 00...`; `c1 e9 08`; `83 e0 1f`; `41 f7 f3` (div N) | Computes burnt-hole mask each frame: `m=((min(N,4)+1)*B)>>8`; `s=((state-0x50)>>6 & 0x1F) % N`; `mask = (((1<<m)-1)<<s | >>N) & ((1<<N)-1)`; stored `state+0x3C` bits 1..8 (`& 0xFFFFFE01`, `mask<<1`). Debug bit 24 of `[0x1462D7748]+0x310` (`shr 0x18; test 1`) → 0xFF; N=0 → 0. | Used: `burnt_1800.rs` `Opening::open` (formula identical; constant extraction most=4, shift=8, starts=32) and `rust/render` shader path. Finder: bytes `0fb6442460b9??...`. |
| `0x140ed2b10` placement, `0x140ac2de0` AddEffect, `0x140ac28c0` damage message, `0x140ac2700`/`0x140ac1c20` proximity, `0x140ed32f0` damage byte `int(intensity/100*255)`, `0x140ac1770` sound event map | (not re-read today) | Old doc 1800 fire-incident.md 22.x: placement at FireDummy, direction select, damage byte, effect damage update, sounds. | Leads only today. |

### Anno 117 (installed Anno117.exe; all < 0x1478ed000)

| Address | Bytes (first) / constants | What the code does | Viewer use / finder |
|---|---|---|---|
| `0x1437348d0` `CPropertyIncidentInfectable::TryStartInfection` (1509 B) | `48 8b c4 48 89 58 10 44 89 40 18 55 56 57 41 54` | Starts an infection on a game object: gates, sets `q[+0x68]=arg2`, `i[+0x70]=arg3`, start time `q[+0x78]=now`, stop time `q[+0x80]=0x7fffffffffffffff`, clears flag bit2, calls effects helper 0x1437370e0 at 0x143734a36, starts incident sound `0x143737f70(arg1,1)` at 0x143734b82, logs "Started incident infection {} on object {}". | Not used (no incident code in rust). Finder: name in NAMES-FUNCTIONS, bytes. |
| `0x143734ec0` `StopInfection` (2085 B) | `40 55 53 56 57 41 54 41 55 41 56 41 57` | Ends infection: logs, sets stop time `q[+0x80]=now`, clears `q[+0x68]/i[+0x70]`, ends sound `0x143737f70(arg1,0)` at 0x14373521e, **refute fix:** calls `0x1437383f0(arg1,0)` at `0x143735463` (start path calls it with 1 at `0x143734c47`), area resolution 0x143784160/0x1437841a0. | Not used. Finder: bytes; name. |
| `0x143738510` damage ramp (220 B) | `65 48 8b 04 25 58 00 00 00 4c 8b c9`; constants 3000 @0x146324610, 2000 @0x1463245f4, 255 @0x146324540, 1 @0x146323cb0 | Burn size 0..255: rise `clamp((now-q[+0x78])/3000*255, 1,255)`; after stop `clamp((q[+0x80]-now)/2000*255, 0,255)`, return low byte `~u8(int(v))` on stop branch. | Not used (old viewer burn_fire not read this job). Finder: constants/bytes. |
| `0x1437370e0` effects helper (996 B) | `48 89 4c 24 08 55 53 56 57 41 54 41 55 41 56 41 57` | Called from TryStartInfection 0x143734a36; gets damage r3 = 0x143738510(arg1) at 0x143737191; places first effect `0x143c2abd0(obj, i[+0x70], 0, u8(r3), &out, ...)` at 0x1437371ce; **refute fix:** no −128 sentinel test exists; `q[q[arg1+8]+0x80]` is a lookup key passed to `0x140bdbb20(r4+0x48,&key)`; related-building loop via `0x142d16f90` runs when session area/manager lookup returns non-null and places second `0x143c2abd0` at `0x143737337`; also called from `0x14ff8cc50` at `0x14ff8cc60`. | Not used. Finder: call sites in TryStartInfection. |
| `0x143c2abd0` effect placement (1430 B) | `48 8b c4 48 89 58 10 44 89 40 18 55 56 57 41 54` | Places one infection effect on an object: looks up asset guid (arg2) → 0x142a1f3d0, reads its effects; mode arg3 0; damage arg4; orientation 0.707 vertical test (notes); called at 0x1437371ce/0x143737337. | Not used. Finder: calls from 0x1437370e0. |
| `0x142969ad0` IncidentInfection reader | (from `both about DamagePerTick/CanBeCured/...` today) | Reads IncidentInfection tags: DamagePerTick → struct +0x18 (0x1427a00d0 Value/Percental), IncidentSoundEmitter → +0x4a (sound.md), CanBeCured → +0x28, MaximumInfectionsPerBurst → +0x2c, RemovalInterval by 0x14042b7a0 (Min/Max sub-reader 0x14233f7a0). | Not used. Finder: tag names. |
| `0x143768470` `CPropertyIncidentResolver::SendResolverToTarget` (1149 B) | (not read beyond `about`) | Name only: resolver unit sent to target; called from 0x14373aae0 at 0x14373ab7e/0x14373aef2. Body NOT read today (UNKNOWN). | Not used. |

`0x143c26f80` (1578 B) = movement tick of session/area feedback units (calls the session getter); old doc's
`0x143c27560` lies inside it, not a placement function today.

---

## Old-note marks (for parent to place; quote + correction, 2026-12-31)

### `docs/anno1800/engine/fire-incident.md`
- Doc has **no `confirmed` dates anywhere**; all of it is unconfirmed in today's exe unless re-read above. Only
  these were re-read today PROVEN: 0x140abf3d0 TickInfectedBuildings (partial formula corrections below),
  0x140ac2a50, 0x140ac2b20, 0x140ac1bc0, 0x14089f230, 0x140cea3b0 (first part), 0x141cc6176, 0x141ca637e.
  Every other address/claim in the doc (0x140ed2b10 placement, 0x140ac2de0 AddEffect, 0x140ac33d0 RemoveEffect,
  0x140ac28c0, 0x140ac2700/0x140ac1c20, readers 0x142274390/0x142276430/0x14227d2f0, manager/area manager
  tables, start path 0x14089f980/0x14089fd30/0x1408a3340, Riot/Illness/Explosion code, shipped counts) is
  **not re-read today** (lead).
- **WRONG (2026-12-31)** line 459: "`t6 = (1 - intensity/100) * f[config+0x4c] * f[regionAsset2002450 + stage*48 + 0xd0]`"
  — intensity is not in `t6`; code reads `t4 = f[comp + 0x18 + kind*88]` and uses `(1 - t4/100)`. Also old text
  omits the `+ f[cfg+0x4c] / F` addition when factor `F = 0x140ac2b20` < 1 and the skip while
  `i[comp+0x1dc] <= i[cfg+0x54]`.
- **WRONG (2026-12-31)** line 463-464: "if grow > roll action 3 (grow); else if sum+bonus > roll action 1 (heal)"
  — code: action 1 (`v35=1`) raises intensity `f[comp+0x1d0] = max(min(f[cfg+0x30], old + f[comp+0x1d4]),0)`;
  action 3 (`v35=3`) writes `f[comp+0x1d8] = f[cfg+0x38]` and sets flag. Labels are swapped.
- **WRONG (2026-12-31)** line 469: "sets `comp+0x1e0 |= 1` (`v35-1`)" — `v35-1` for v35=3 is **2** (mask 0x2),
  proven at 0x140abf858.
- **REFINED (2026-12-31)** line 460-461: self-heal term is `(t4 + f[cfg+0x50] - intensity) * f[region+idx*48+0xd4]`,
  multiplied by `0x140ac2b20` result only when that result < 1 (i.e. × min(1, F)), then clamped ≥0 and
  ≤ 100 - grow (0x140abf7a2..7d6). `F` itself = `0x1407a0190(entry, kind) / max(1, i[incident+0x15c])`, 0 if no
  area manager.
- **CONFIRMED (2026-12-31)** line 466-468 schedule formula in 0x140ac2a50: `next = now + int((q[r1+0x28]-q[r1+0x20])*U[0,1)) + q[r1+0x20])`; `r1` is
  kind config from 0x140ac1bc0 (qwords at +0x20/+0x28), U = 0x141fa9690(rng,0,1), now at `[0x1462bc248]+0x78+0x64`
  or session+0x1580+0x518.
- **CONFIRMED (2026-12-31)** line 366-368 debuff branch: if `f[comp+0x1d8] > 0`, `comp+0x1d0 -= f[comp+0x1d8]`
  (and ticks skip the roll).
- **CONFIRMED (2026-12-31)** line 452-478: TickInfectedBuildings entry/exit structure, logs, RemoveBuilding at ≤0,
  effect/proximity updates 0x140ac2700/0x140ac28c0.

### `docs/anno117/engine/fire-incident.md`
- Whole doc decoded 2026-12-24 in an older build; no `confirmed` mark in installed exe. Re-read today:
  0x1437348d0 (TryStartInfection), 0x143734ec0 (StopInfection), 0x1437370e0 (old 0x143733860),
  0x143738510 (damage ramp; old 0x143734c90), 0x143c2abd0 (placement).
- **WRONG (2026-12-31)** line 9 "`TryStartInfection` 0x143731050": installed exe `CPropertyIncidentInfectable::TryStartInfection`
  is **0x1437348d0** (1509 B; NAMES-FUNCTIONS and `about`), bytes `48 8b c4 48 89 58 10 44 89 40 18...`.
- **STALE (2026-12-31)** line 9 "-> 0x143733860": installed equivalent is **0x1437370e0** (996 B), called by
  0x143734a36; calls damage ramp 0x143738510 and placement 0x143c2abd0.
- **WRONG (2026-12-31)** line 9 "placing 0x143c27560 (object, guid, mode, damage)": in installed exe 0x143c27560
  lies inside 0x143c26f80 (1578 B, movement tick of session/area feedback units, called from 0x143da8f80 and
  0x143db5410), not placement. The placing call is to **0x143c2abd0** (1430 B) with args (object, guid `i[+0x70]`,
  mode 0, `u8(damage)` from 0x143738510, &out, ...) at 0x1437371ce and 0x143737337.
- **WRONG/REFINED (2026-12-31)** line 26: "`0x143734c90`: the damage rises evenly from 0 to 255 in the 3000 ms
  after the start and falls to 0 in the 2000 ms after the stop" — installed function **0x143738510** (220 B);
  rise formula clamps **minimum 1** (`clamp((now-q[+0x78])/3000*255, 1, 255)`), fall `clamp((q[+0x80]-now)/2000*255,
  0, 255)`; start time `q[+0x78]=now` set in TryStartInfection 0x1437349d7, stop sentinel 0x7fffffffffffffff at
  0x1437349e5 and stop time now at StopInfection 0x143735202. Constants 3000@0x146324610, 2000@0x1463245f4,
  255@0x146324540.
- **STALE (2026-12-31)** line 27 "`StopInfection` 0x143731640": installed **0x143734ec0** (2085 B).
- **NOT RE-READ TODAY** lines 10-22 (EffectsToSpawn counting 0.3/0.5/0.75/0.85/1.0, dummy functions
  0x143c27b00/0x143c28130, reader 0x142965320, enum 0x145653ac8, 0.707 test address, MinDummyHeight, PickRandomCFG
  0x143c28a60, shipped dummy counts, asset 23870 list) — leads only. Today's shipped check `both about EffectsToSpawn`
  confirms asset 23870 lines 14723+ (CFGs fire_roof_damage_01/fire_mid_damage_01, PickRandomCFG 1, Amount Min 2
  Max 8 ScaleWithObjectSize 1, DummyData FireDummy ScaleWithDummySize 1).
- **ADDED today (shipped, not code)**: IncidentInfection asset 23870 values: DamagePerTick 8 (Percental 0),
  MinDamagerTimerMS 1000, MaxDamageTimerMS 5000, CanBeCured 1, MaximumInfectionsPerBurst 4, RemovalInterval
  720000..960000, IncidentMurmur IncidentFire, IncidentSoundEmitter BLDIncidentFire, BurstEffects; asset 24161
  "Infection Inferno" also IncidentSoundEmitter BLDIncidentFire.

---

## Formulas (whole, as proven today)

### Anno 1800 fire tick (`0x140abf3d0`, `0x140ac2a50`, `0x140ac2b20`)
Units: times in ms of session clock (`now`); intensity 0..100 (`f[comp+0x1d0]`); chances in percent (0..100).
```
now      = session clock; **refute fix:** if t1!=0 and mode not in {4,5} → q[t1+0x518] else q[[0x1462bc248]+0x78]+0x64 (mode 7 uses t1 path)
skip tick if now < q[comp+0x1e8]  (protection deadline)  or kind config missing
if intensity(active kind) and f[comp+0x1d8] > 0:
    f[comp+0x1d0] = intensity - f[comp+0x1d8]      (clamped only at the removal check <= 0)
else:
    A   = f[comp + 0x18 + kind*88]
    idx = i16(w[q[regionObj+0x38] + 0x1a])         (region/stage index)
    reg = 0x142019d90(asset 2002450)               (DifficultySettings-ish block)
    G   = 0                                     if i[comp+0x1dc] <= i[cfg+0x54] or cfg missing
        = (1 - A/100) * f[cfg+0x4c] * f[reg + idx*48 + 0xd0]   otherwise
    F   = 0x140ac2b20(incident) = 0x1407a0190(areaEntry, kind) / max(1, i[incident+0x15c])   (0 if no area mgr)
    if F < 1: G = G + f[cfg+0x4c] / F
    H   = (A + f[cfg+0x50] - intensity) * f[reg + idx*48 + 0xd4]
    if F < 1: H = H * F
    H   = max(H, 0)
    H   = min(H, 100 - G)
    r   = U[0,100)   (0x141fa9690(rng,0,100))
    action = 3 if G > r else (1 if G + H > r else 2)
    if action == 2: i[comp+0x1dc] += 1
    store action b[comp+0x214], r f[comp+0x218], G f[comp+0x21c], H f[comp+0x220] (if active IID matches)
    (0x140ac2a50) next = now + int((q[cfg+0x28] - q[cfg+0x20]) * U[0,1)) + q[cfg+0x20]   -> q[comp+0x1e8]
    if action == 1: f[comp+0x1d0] = max(min(f[cfg+0x30], intensity + f[comp+0x1d4]), 0)
    if action == 3: f[comp+0x1d8] = f[cfg+0x38]; b[comp+0x1e0] |= 2
    update proximity 0x140ac2700(inc, obj, old, new) and effect damage 0x140ac28c0(inc, oid, old, new)
    if active kind matches and new intensity <= 0: RemoveBuilding 0x140abb310(inc, &tmp, building, 0)
```
Shipped values (properties.xml defaults + asset 2001025, old doc; values not re-read today): IntensityBaseInterval
5000..15000 ms default, asset 2001025 InfectionBaseIntervalMax 40000; IntensityLimit 100; IntensityIncreaseRate 5;
DefaultIntensity 25; IntensityIncreaseBaseChance 50; IntensitySelfHealBaseChance 5 (+10 additional); IntensitySelfHealRate
0.025; ProtectedTime 60000; IntensitySelfHealBlockingTicks 5. DamagePerFireTick 20 / FireTickRateMs 3000.

### Anno 1800 burnt-hole mask (`0x141ca637e..0x141ca63d1`, MODEL draw `0x141ca61d0`)
Units: N = number of DamageImpacts (byte[cfg+0x138], 0..8); B = damage byte 0..255 of the object's state;
addr = state pointer - 0x50 (object address in memory, usize).
```
if N == 0: mask = 0
else:
  m    = ((min(N,4) + 1) * B) >> 8          ; 0..min(N,4) (refute fix; not 0..N)
  s    = ((addr >> 6) & 0x1F) % N           ; which hole is first
  row  = ((1 << m) - 1) << s                ; opens m consecutive holes from s
  mask = (row | (row >> N)) & ((1 << N) - 1) ; wraps around N bits
if debug bit 24 of renderer [0x1462d7748]+0x310 set: mask = 0xFF
store mask at state+0x3C bits 1..8 (word: (old & 0xFFFFFE01) | (mask << 1))
```
When bit 16 of RenderPropertyFlags is 0, or no `.bfg`/NumDamageImpacts 0, nothing is opened. Geometry of each hole:
.bfg `Config/DamageImpacts` N×16 bytes float4 (centre xyz, radius) object-space metres mapped into each MODEL by
reversing `ORIENTATION_TRANSFORM` chain `p' = R(q_conj)(p - pos)/scale`, `r' = r/scale` (burnt_1800.rs in_model,
exe 0x141cb1770 per old doc; not re-read today); solidity per MODEL from `.bfg` VoxelVolume gated by MODEL slot 8
0x141cb0540 (old doc).

### Anno 117 burn size (`0x143738510`)
Units: ms session clock `now`; result 0..255 (effect damage byte).
```
start = q[arg1+0x78] (set to now in TryStartInfection 0x1437349d7)
stop  = q[arg1+0x80] (0x7fffffffffffffff until StopInfection sets now at 0x143735202)
if stop == 0x7fffffffffffffff:
    t = clamp((now - start) / 3000 * 255, 1, 255)     ; rise, lower bound 1
else:
    t = clamp((now - stop) / 2000 * 255, 0, 255)      ; fall (refute fix; byte returns ~u8(t), starts 255 at stop, 0 by stop+2000 ms)
    return byte ~u8(int(t)) and xmm0 = t
```
Constants: 3000 @0x146324610, 2000 @0x1463245f4, 255 @0x146324540, 1 @0x146323cb0.

---

## Shipped checks (today, `both about` / `both index` style queries)
- 1800 `FireIncident` 2001025 (assets.xml 699275 etc), template line 40186; `IncidentFire` property holds
  BombardmentFireChance (HP 50..90→10, 30..50→25, 20..30→50, <=20→75), DamagePerFireTick, FireTickRateMs;
  Murmur `IncidentFire` → MurmurEvent 239956 Priority 10 WeightFactor 3 (SessionSoundConfig 9899004).
- 1800 `IncidentResolver`: asset 1010463 `institution_02 (Fire Department)`: ResolverUnit 100579, SpecialUnit
  100580, ResolvableIncidents Fire; asset 1010462 Police: 100581/100582 Riot.
- 1800 `FireDummy`: 685 `.fc` files name a `FireDummy`; `FireDummy_1` 665 `.fc` / 71 `.ifo`.
- 117 `IncidentInfection` 23870 "Infection Fire" values listed above; `IncidentSoundEmitter` default OBJActive,
  3 assets use BLDIncidentFire (23870, 24161 Infection Inferno, 145114 Infection Mines); `DamagePerTick` 8 assets
  (Value 8 only in 23870); `CanBeCured` 1 in 3; `MaximumInfectionsPerBurst` 4 in 23870; `RemovalInterval`
  720000..960000 in 3 (23870, 24200, 24207); `EffectsToSpawn` 38 assets; `IncidentFire` property in 117 only
  holds `TriggersWildfire` (asset 145233 Fire RockImpact, 2 assets set 1).
- 117 `both about BLDIncidentFire`: datasets SoundEmitterTypes BLDIncidentFire; used by 3 assets.

---

## What in the two docs is NOT confirmed (today)
- **1800 fire-incident.md**: the entire document lacks `confirmed <date>` marks. Unconfirmed today: lines 8-35
  (placing 0x140ed2b10, intensity/damage steps & RemoveBuilding, shipped fire dummy counts 86 ifo/200, asset
  2001025 list, viewer use), all of §22.1-22.8 except what was re-read above: manager vtables/tables, structs,
  shipped tables, lifecycle start/spread/stop 0x14089f980/0x14089fd30/0x1408a3340/0x1408a41e0/0x14089b10,
  AddBuilding 0x140aba110, AddEffect 0x140ac2de0/0x140ed2b10, RemoveEffect 0x140ac33d0, TickInfectedBuildings
  old details (see corrections), proximity 0x140ac2700/0x140ac1c20, RemoveBuilding 0x140abb310, OnStop
  0x140ab9890, Explosion/Riot/Illness sections, icons/communications, counts.
- **117 fire-incident.md**: entire doc from older exe build; only DoT was looked for before. Confirmed today:
  TryStartInfection 0x1437348d0, StopInfection 0x143734ec0, helper 0x1437370e0, ramp 0x143738510, placing
  0x143c2abd0 call sites + sound calls. Unconfirmed today: EffectsToSpawn counts / quality factor 0.3..1.0,
  dummy placement functions and 0.707 address, MinDummyHeight/Max, ScaleWithDummySize, PickRandomCFG 0x143c28a60,
  shipped dummy counts (867 ifo ~4400, turned 0.73 vs upright 0.61, 1142 out/305 in), asset 23870 fire/smoke
  file list, DAMAGE_TRANSFORM claim, viewer use.

---

## UNKNOWN / INFERRED / NOT FOUND (this box)
- **UNKNOWN (1800)**: resolver/brigade trigger and travel/water application (`TickResolverDistribution` 0x14079e4d0,
  `CalculatePossibleNewFighters` 0x1407a04b0, story cfgs ci_fire_story_*); writer of `f[comp+0x1d8]` besides
  action 3/reset; where `FireTickRateMs 3000` schedules the 0x140cea3b0 calls (caller 0x14150d880 not read);
  meaning/tag of `f[comp+0x18+kind*88]`; exact tag->offset map of kind config +0x20/+0x28/+0x30/+0x38/+0x4c/+0x50/+0x54;
  whether fire spreads house to house via area incident manager and how; who triggers ruin vs destroyed sound for
  fire specifically (Job 239 general path is a 2026-12-30 lead, not re-read today); all effects/sounds details not
  re-read today.
- **UNKNOWN (117)**: consumer of DamagePerTick 8 / MinDamagerTimerMS 1000 / MaxDamageTimerMS 5000; cure path
  (CanBeCured 1); burst/spread path (MaximumInfectionsPerBurst 4, BurstEffects); RemovalInterval 720000..960000
  consumer; resolver/firefighters (`SendResolverToTarget` 0x143768470, `DistributeResolvers` 0x143046890 — names
  only); `Inferno` crisis (asset 24161) mechanics; EffectsToSpawn count formula and dummy placement details
  (not re-read today); exact sound emitter type id 16/17 discrepancy (sound.md says 16 in one line, "Id 17" in
  table line 3919 — not checked today).
- **INFERRED**: `f[comp+0x18+kind*88]` is a per-kind config value (not named tag); region block `+0xd0/+0xd4`
  are grow/heal schedule factors (old doc names region asset 2002450); F<1 branch arithmetic read from `short` +
  raw code at 0x140abf6e8..701/0x140abf7b1..c0; `0x1437348d0 → 0x1437370e0 → 0x143c2abd0` place/spread chain
  matches old doc roles by call graph (not every line read); 117 `u8(~u8(int(t)))` return byte meaning.
- **NOT FOUND**: in installed exe at old 117 addresses: TryStartInfection 0x143731050, 0x143733860, 0x143734c90,
  StopInfection 0x143731640, placing 0x14327560? no — 0x143c27560 is not a function start (inside 0x143c26f80
  feedback movement tick) → equivalent code found at new addresses above (so "moved", not missing). No fire
  brigade trigger code found in the 1800 incident tick read today.

## Counts (this answer)
**Refute fix counts:** PROVEN today: 20 items in the enumeration (1800 13 + 117 7; the old "14" was arithmetically wrong); old-note marks placed 3 in 1800 fire-incident (lines 459,464,469) and 3 in 117 fire-incident (9,26,27) (old "7/4" wrong). **Refute fix:** `0x140cea3b0` also has comp359 fallback path (`f[r2+0x1d8]>0 && (b[r2+0x1e0]&2)==0`, or incident lookup fails → comp359 `obj.vt3(359)`, v6 from `i[r7+0x18]`); action 1/3 stores guarded by active IID match; ramp call sites `0x143737191`/`0x14373661c`/`0x143041d5e`; helper second caller `0x14ff8cc50`.
- INFERRED: 4.
- UNKNOWN: 12.
- NOT FOUND: 5 old 117 addresses (code found moved/renamed; 1800 no brigade trigger found today).

## Not read (time-box)
- 1800: 0x140ed2b10, 0x140ac2de0, 0x140ac33d0, 0x140ac2700/0x140ac1c20 bodies, 0x140ac1770 sound map,
  0x14150d880 caller, 0x14079e4d0 resolver distribution, 0x14089f980 start roll, readers 0x142274390/0x14227d2f0;
  cfg files fire_vert_01/fire_01/fire_smoke_01 not opened today; ruin code not re-read.
- 117: 0x143c2abd0 body beyond notes, dummy functions 0x143c27b00/0x143c28130, 0x142965320 DummyData reader,
  0x143c28a60 PickRandomCFG, 0x143c2cec0; DamagePerTick/RemovalInterval/burst consumers; resolver bodies
  0x143768470 / 0x143046890 / 0x143095db0; Inferno asset 24161; ruin code not re-read.


## Job 250 — Anno 117 fade numbers after ctor, material creation order/numbering, Anno 1800 war-flag yaw (subagent 250; merged 2026-12-31)

**Read again by `checks`, 2026-12-31.** (a) **confirmed:** the numbers in the constructor (0x14259e481 and following) and the fade in 0x1424c67e0, with the angle of the camera at +0x694 of its record. That nobody writes the numbers later was not
searched again. (b) **confirmed:** Anno 1800's DX12 pool (0x141d577d3 fills upwards by 0xd8, 0x141d577f4 takes the last, 0x141d5783e numbers in the order of creation) and Anno 117's (0x14258f7b8, 0x14258f7df). Who calls them for a `MATERIAL` was not read again.
(c) **confirmed:** no wind in 0x140cf1bb0; quarter turns from the middle of the box to the flag (0x140cf1df6 to 0x140cf1e43). **The open point is answered:** 0x14022f0c0 (slot 22) gives the island on which the building stands, found by the building's island number
among the islands of the session (0x14022f0f1, 0x14022f0fe). So the box is the island's, and without an island the flag keeps the turn of its dummy (0x140cf1d88). A building opened alone in our program has no island: the dummy's turn is the engine's own answer there.

## Front summary

**(a) Anno 117, numbers that thin effects out with distance (`[0x1472e7288]+0x4d0/+0x4d4/+0x4d8/+0x4e8..+0x4ec`).**
Read today (`short 0x14259de60`, `bytes 0x14259e481`, `short 0x1424c67e0`, `slots 0x1455978f8`, `refs 0x1472e7288`, `field 0x4d0 0x4f8`): the constructor `0x14259de60` writes `+4d0=0.1f`, `+4d4=0.85f`, `+4d8=200f`, `+4dc=0`, `+4e0=0.98f`, `+4e4=2.5f`, `+4e8=0x01010101` (bytes `+4e8..+4eb=1`), `+4ec=0`, `+4f0=0`, `+4f8=0`, then `[0x1472e7288]=this` at `0x14259e4d9`. **No later writer of `+4d0..+4ec` was found** in the installed 117 exe below `0x1478ed000`: **refute fix:** vtable `0x1455978f8` has 29 slots / 19 distinct non-default targets; `refs 0x1472e7288` = 42 sites in 31 functions; slot 22 `0x14259fb00` calls `0x1425a5360` which writes `+4f8` (`0x1425a53da`=0, `0x1425a5934`=r7; slot 3 calls same at `0x14259f207`) — so "no later writer" is restricted to fade fields **+4d0..+4ec** (no writer found; field scan 0 hits for +4d4..+4ec, +4d0 hits unrelated); `+4f0` written/zeroed by `0x14259f228`/`0x14259f3bd`; shutdown `0x14259e68a` in `0x14259e610` clears `q[0x1472e7288]=0` (they read `+4d0/+4d4/+4d8/+4e8/+4e9/+4ea/+4eb/+4ec`, `+4dc`, `+4f0`, `+4f8`). A whole-exe `field` scan finds writes to the same numeric offsets in unrelated objects (e.g. `0x144a223d0`, vtable `0x145878670`, writes byte `+4e9=0`), but no writer through the particle manager; `+4ea/+4eb` have no writer in range. **So the manager's own numbers/switches stay at their constructor values after construction (PROVEN for code read below the threshold).** What still changes with settings is only `ObjectViewDistance` (`[0x1472e71b0]+0xd0`), read fresh on each call of `0x1424c67e0` (shipped values 375/425/450/525/600 in `default.xml`, 450/525/650/800/1000 in `extended.xml`; `about ObjectViewDistance`). Caveat: code at/above `0x1478ed000` was not read per rule; no runtime watch was made.

**(b) Both games, order/numbering of `.cfg` materials.**
- **117 (PROVEN today from `short`):** one material is created inside the reader of its own `MATERIAL` entry `0x14ab326b0` (`0x14ab327bc` checks cfg flag `[arg2+0x91]!=0`, calls `0x1424b1460` at `0x14ab327c1`; `0x1424b1460` calls `0x14258f630` at `0x1424b1514` and stores the material at `arg1+0x60`). Thus creation follows the `.cfg` entry/document order. Materials are taken from a pool of **64 records × 0x98 B** (`0x142692fb0`, called from `0x14258f630` at `0x14258f7a8` when the free vector `[manager+0x210..0x218]` is empty): one `alloc(9736)` = 8-byte header + 64×0x98, pointers pushed in **ascending address order** (`i=0..63`, `v3+=0x98`, at `0x142693060..0x14269313b`), and the **last** pointer is popped (`q[+0x218]-8` at `0x14258f7b8`) — so the first material made on a fresh block gets the **highest address** of that block (2nd next lower, … 64th the lowest). After pop it is inserted into live vector `manager+0x228` (`0x1403f38e0`) and **numbered** `material+0x90 = ((end-begin)>>3)-1` (`0x14258f7df`): creation order 0,1,2,…, independent of address. Same-block/one-fresh-block order is PROVEN; ordering of addresses **between** different 64-blocks after refills was not traced (INFERRED/UNKNOWN).
- **1800 (PROVEN today for pool, numbering and creator link — refute fix):** pool API in `CMaterialManager` slot 24 (DX12 `0x141d57740`, DX11 `0x141d2d780`, base stub `0x1443d7da0`). On empty free vector `[manager+0x90..0x98]`, DX12 calls pool object `ZET.vt1` = `0x141d72a20`: `alloc(0x3608)` = 8 + **64×0xD8 (216 B)** material records, constructs 64 with `0x141d7c940`, pushes pointers in ascending order (`v1 += 0xD8`, loop `0x141d577d3`); pop takes last (`q[+0x98]-8`, `0x141d577f4`, highest address first). Then pushes live vector `[manager+0xA8..0xB0]` and writes **live index** `material+0xD0 = ((end-begin)>>3)-1` (`0x141d5783e`) (DX11: 64×0x98, index `+0x90`). So first material made on a fresh block has highest address and number 0, in creation order 0,1,2…
  `MATERIAL` entry reader `0x141ca8e70` calls `0x141ca86b0` at `0x141ca8f18` (when cfg flag `ctx+0x91 != 0`); `0x141ca86b0` maps ShaderID to an effect path and calls `0x141e7ba20` at `0x141ca8733`. **Refute fix:** `0x141e7ba20` DOES show `0x141e7bc27 r2 = t1.vt24(t1, v77, v79, v80, v5)` today (short) — old doc `ANNO1800-MATERIALS-SHADERS-MAP.md:1541` confirmed 2026-12-31 (no longer INFERRED).

**(c) Anno 1800 war flag standing alone — wind or building?**
From today's `short 0x140cf1bb0` (no wind call in this function at all): the flag's placement **yaw** is:
1. if dummy `"warflag"` exists on the building (`0x140cf1d04..d19`): start with dummy's yaw `s_8c`; if no dummy (`0x140cf1d26..d71`): building/anchor position, yaw `0` (`v5=0`).
2. `r6 = arg1.vt22(arg1)` at `0x140cf1d7c` (slot 22 of component vtable `0x145123e70` = `0x14022f0c0`); if `r6==0` goto spawn with the dummy/building yaw (`0x140cf1d88`).
3. `r7 = 0x140c1d550(q[arg1+8],0)` (owner/participant id; mode 0 returns `w[obj+0xc]`, per old note and function's switch; branch itself not raw-read today); switch = `b[table[0x1462da320] + 0x1112 + (u16(r7) <= 168 ? u16(r7) : 8)]` (`0x140cf1dbd`; refute fix: owner>168 uses slot 8, not 168); if switch != 0 goto spawn with dummy yaw.
4. **refute fix:** otherwise `theta = atan2(z_flag - z_centre, x_flag - x_centre)`; `yaw = wrap(floorf((theta + 0.785398185)/1.57079637) * 1.57079637, 6.28318548)` (`0x140cf1e33` calls `0x144c0af48` = floorf; NOT frac; ties at 45° round up to next quarter) — direction from box centre `((i[r6+0x7c]+i[r6+0x74])/2, (i[r6+0x78]+i[r6+0x70])/2)` to flag snapped to nearest quarter turn mod 2π, spawn call `0x14088ae60(..., yaw, ...)` at `0x140cf1eba`.
So the flag has **no wind term** in the spawn/yaw function: it uses dummy yaw, else 45°-quantised box-centre→flag direction when `vt22` returns a non-null box and the per-owner switch byte is 0, else dummy yaw. **What `vt22` (`0x14022f0c0`) returns is NOT read today** (old note says "the island's box" — still INFERRED); therefore whether a flag "standing alone" (no island box) keeps the building's dummy yaw stays **INFERRED**, not newly proven. What the switch byte at `[0x1462da320]+0x1112+id` means is **UNKNOWN** (not traced).

---

## Evidence table (what the code does, bytes/addresses, viewer use/finder)

| # | Address / bytes | What the code does in the engine | Viewer use / finder |
|---|---|---|---|
| A1 | `0x14259e481` `C7 86 D0 04 00 00 CD CC CC 3D`; `0x14259e48b` `C7 86 D4 04 00 00 9A 99 59 3F`; `0x14259e495` `C7 86 D8 04 00 00 00 00 48 43`; `0x14259e49f` `C6 86 DC 04 00 00 00`; `0x14259e4a6` `C7 86 E0 04 00 00 48 E1 7A 3F`; `0x14259e4b0` `C7 86 E4 04 00 00 00 00 20 40`; `0x14259e4ba` `C7 86 E8 04 00 00 01 01 01 01`; `0x14259e4c4` `C6 86 EC 04 00 00 00`; `0x14259e4d9` `mov qword ptr [1472E7288h],rsi` | `CParticleManager` constructor `0x14259de60` (called once from factory `0x1422b5600` case 7 at `0x1422b5a07`) sets fade defaults +4d0=0.1, +4d4=0.85, +4d8=200, +4dc=0, +4e0=0.98, +4e4=2.5, +4e8 dword `0x01010101`, +4ec=0, +4f0=0, +4f8=0, publishes itself at global `[0x1472e7288]` | `rust/files/src/effect_afar_117.rs`/`app/src/smoke.rs` currently hard-code fade; finder: bytes at `0x14259e481` or `mov qword [1472E7288h]` at `0x14259e4d9` |
| A2 | global `0x1472e7288` refs: **refute fix:** 42 sites in 31 functions; vtable `0x1455978f8` 29 slots / 19 distinct non-default targets; fade fields `+4d0..+4ec` no later writer; `+4f8` written by manager slot 22 via `0x1425a5360`; shutdown `0x14259e68a` clears global | Every manager vtable method and every function that reads global `0x1472e7288` was read in `short`: only `0x14259de60` writes `+4d0..+4ec`; `0x1424c67e0` reads them; `0x1424c65b0` reads `+4ea`; `0x1425a2c10` reads `+4e9`; `0x142564bd0` reads `+4dc`; `+4f0` written/zeroed by `0x14259f228`/`0x14259f3bd`; `+4f8` read by `0x1424ff0d9`, `0x14263471e`, `0x1426349b6`. Whole-exe field scan: only unrelated same-offset writers (e.g. `0x144a2242c`? no: `0x144a22544` writes `+4e9` in `0x144a223d0`, vtable `0x145878670`); writer above `0x1478ed000` not read | no viewer use for the fields themselves; finder: scan for `[r??+4D0h]` writes and intersect with manager users; keep `0x14259e481` bytes |
| A3 | `0x1424c67e0` (806 B, 5 parts) and caller `0x1424c65b0` (`0x1424c669f`, `0x1424c66c9..f7`) | Computes distance/size fade factor `f2` (formula below); caller uses `f2<=1e-6` none, `f2==1` drop, else alpha byte `record+0x2c>>24` multiplied by `(1-f2)^2`; skipped if `AlwaysVisible [config+0x100]` and `b[manager+0x4ea]!=0`, or record flags `+0x44 & 0x2000000` | `effar` / `effect_afar_117.rs`; finder: call at `0x1424c669f`, constants `0x146323b40` (0.6f), `0x146324018` (2), `0x14632417c` (3) |
| A4 | `0x1422f72d0` (`about`: takes `ObjectViewDistance` -> `[arg1+0x8]` by `0x14042e8e0`); `0x1424c6a00..a15` | Fade reads `f[q[0x1472e71b0]+0xd0]` live as `OVD`; quality files ship 375/425/450/525/600 (default.xml) and 450/525/650/800/1000 (extended.xml) | `files/src/quality/mod.rs` reads it; finder: `about ObjectViewDistance`, caller `0x14042e8e0` |
| A5 | `0x1424c67e0` `0x1424c69ab` reads `Alpha [config+0xe8]`, `0x1424c69ce` `vmulss xmm6,xmm6,[0x14632417c];3` | `DelayFadeOut [config+0xff]` triples size only if `b[manager+0x4eb]!=0` (default 1); byte `[manager+0x4ec]` squares size (default 0); `b[arg3+0x10]` halves size | same as A3; finder: `0x14632417c` 3.0f at `0x1424c69ce` |
| B1 | 117 `0x142692fb0` `0x142692fdb r1=0x144f1cbf0(9736)`; `0x142693037` pushes pointers; `0x14258f7b8` `home_8 = q[q[t1+0x218]-8]`; `0x14258f7df` `i[home_8+0x90]=((q[t1+0x230]-q[t1+0x228])>>3)-1` | 117 material pool: 64×0x98 records per block; pushed ascending; popped last (highest address first); numbered by creation order at +0x90 | `rust/files/src/material.rs` (`Turn`/material order); finder: `mov qword [t1+218h]` pop at `0x14258f7b8`, index store at `0x14258f7df` |
| B2 | 117 `0x14ab327c1` call `0x1424b1460`; `0x1424b1514` call `0x14258f630`; `0x1424b1519` store `q[arg1+0x60]=r3` | Each `MATERIAL` entry reader (`0x14ab326b0`, Name/ShaderID/ShaderIndex/VertexFormat/NumBonesPerVertex) calls material creation during parsing, so creation order follows `.cfg` order | finder: `49 8B ...`? use caller `0x14ab326b0 -> 0x1424b1460 -> 0x14258f630` addresses |
| B3 | 1800 `0x141d72a20` `q[arg1+0x10]` push loop; `0x141d57740` `0x141d577d3` `v1=v1+0xD8`; `0x141d577f4` pop `q[q[arg1+0x98]-8]`; `0x141d5783e` `i[v3+0xD0]=((q[arg1+0xb0]-q[arg1+0xa8])>>3)-1` | 1800 DX12 material pool: 64×0xD8 per block (DX11 64×0x98, index +0x90); push ascending, pop last (highest address first); live index at +0xD0 assigned in creation order | `files/src/material.rs`; finder: `mov qword [arg1+98h]` pop `0x141d577f4`, index store `0x141d5783e` |
| B4 | 1800 `0x141ca8e70` vtable slot `0x1451ee568`; `0x141ca8f18` call `0x141ca86b0`; `0x141ca8733` call `0x141e7ba20`; **refute fix:** `0x141e7bc27` `t1.vt24` seen in today's short | `MATERIAL` reader `0x141ca8e70` reads Name/ShaderID/VertexFormat/NumBones and (cfg flag `ctx+0x91`) calls `0x141ca86b0`; `0x141ca86b0` gets effect path by ShaderID and calls shader/material lookup `0x141e7ba20` (which calls manager vt24) | finder: `0x141ca8f18`, `0x141ca8733`; old doc line 1541 confirmed 2026-12-31 (refute fix) |
| C1 | 1800 `0x140cf1bb0` short: `0x140cf1cb2` `if i[v3+0x4c]==0`; `0x140cf1ced` dummy lookup `"warflag"`; `0x140cf1d26..d71` fallback; `0x140cf1d88` `if r6==0`; `0x140cf1dbd` switch; `0x140cf1df6..e5a` yaw; `0x140cf1eba` spawn | War-flag component: guard `IslandWarFlag !=0`, dummy `"warflag"` pos+yaw else building pos + yaw 0; yaw overwritten only if `vt22` returns non-null AND owner switch byte==0, by quarter-snapped direction box centre→flag; no wind call | `rust/files/src/war_flag_1800.rs`; finder: dummy string `"warflag"` at `0x14511bfb0`, spawn call `0x140cf1eba` |
| C2 | vtable `0x145123e70` slot 22 `+0xb0` = `0x14022f0c0` | Slot 22 candidate box getter — **not read today** | keep as UNKNOWN lead; finder slot table `0x145123e70+0xb0` |

---

## Formulas (whole, with units/sources/range)

### (a) Fade of Anno 117 (`0x1424c67e0`, called from `0x1424c65b0` at `0x1424c669f`)
Inputs: `mgr=[0x1472e7288]`, `view=[0x1472e7218]`, `settings=[0x1472e71b0]`, `config=[particle+0x10]`, `arg2` = effect transform record, `arg3` = optional object/box record (else 0).
Constants (constructor only, unchanged): `M_on = b[mgr+0x4e8]=1`, `M_sorted = b[mgr+0x4e9]=1`, `M_always = b[mgr+0x4ea]=1`, `M_delay = b[mgr+0x4eb]=1`, `M_square = b[mgr+0x4ec]=0`, `K_near = f[mgr+0x4d0]=0.1`, `K_ratio = f[mgr+0x4d4]=0.85`, `D_outer = f[mgr+0x4d8]=200 m`.
1. If `M_on==0`: result factor `f2=0`.
2. Outer ground ramp (unit: factor 0..1): only if `VolumeBlended [config+0xfb]==0`, else `outer=0`.
   `dx = f[view+0x40/+0x48 row +8] - f[arg2]`, `dz = f[view+...] - f[arg2+8]` (metres); `d_h = sqrt(dx² + dz²)`; `outer = clamp((d_h - 0.6·D_outer)/(D_outer - 0.6·D_outer), 0, 1)` = 0 until 120 m, 1 from 200 m horizontally (0.6 = constant `0x146323b40`, 200 m fixed). `VolumeBlended` skips the ramp (`outer=0`).
3. Size term (metres): `t10 = max(f[arg2+0x1c], f[arg2+0x20], f[arg2+0x24]) · v17`, where `v17 = 2` if `arg3==0`, else `2·max(f[arg3+0x24], f[arg3+0x28], f[arg3+0x2c]) + f[arg3+0x14]`; `t11 = t10 · f[config+0xe8]` (`Alpha`, unitless); `v18 = M_square ? t11·t10 : t11`; if `DelayFadeOut [config+0xff]!=0 && M_delay!=0`: `v18 *= 3` (constant `0x14632417c`); if `arg3!=0 && b[arg3+0x10]!=0`: `v18 *= 0.5`.
4. Inner ramp: `OVD = f[settings+0xd0]` (metres, live per quality); `near = K_near·OVD·K_ratio = 0.085·OVD`, `far = K_near·OVD = 0.1·OVD` (note code passes `v23=far`, `v24=near` and divides `(X - near)/(far - near) = (X - 0.085·OVD)/(0.015·OVD)`); `d = sqrt((f[particle/effect+0xc?]... ) )` — exact short: `t12 = f[v8.y] - f[arg2+4]`, `t13 = t12² + v5² + v6²`, `d = sqrt(t13)` (metres, 3-D distance from camera to effect); **refute fix:** `view=[0x1472e7218]`; `row = (i[view+0x20] <u (q[view+0x48]-q[view+0x40])/5088) ? q[view+0x40] + i[view+0x20]*5088 : 0` (`0x1424c68ad`); camera position/angle come from row: `f[row+8]`, `f[row+0x10]`, `f[row+0xc]` and `angle = f[row+0x694]` (`vmovss [rbx+694h]` at `0x1424c6a59`; NOT `view+0x694`; old §97.5 same wrong base); `inner = clamp((max(1, d - 0.5·t10)·(angle / v18) - near)/(far - near), 0, 1)` (unitless factor).
5. `f2 = min( max(0, min(max(0, inner), 1) + outer), 1 )` ∈ [0,1].
6. Caller `0x1424c65b0`: if `f2 <= 1e-6` no fade; if `f2 == 1` particle dropped (returns false); else output alpha byte = round(255-level `(record+0x2c>>24) · (1 - f2)²`), rounded to 8 bits. **refute fix:** skips only when `M_always [mgr+0x4ea] != 0` and any of: record flags `+0x44 & 0x2000000` (`0x1424c6679`), `AlwaysVisible [config+0x100]!=0` (`0x1424c6683`), or `0x142633f90(effect)!=0` (WaveParticle, `0x1424c668d`).

### (b) Material order/number
For each game: creation index `n = ((live_end - live_begin) >> 3) - 1` after append, stored at 117 `+0x90` / 1800 DX12 `+0xD0` (DX11 `+0x90`); first material created gets `n=0`, next `n=1`. Within each fresh block of 64 (`B=64`, stride `S_117=0x98=152 B`, `S_1800DX12=0xD8=216 B`, `S_1800DX11=0x98=152 B`), pointer pushed for entry `i` in order `i=0..63` at address `base + 8 + i·S`; pop takes `i=63` first, then `i=62`, …, `i=0`: on one fresh block, creation order `k` (`0-based`) has address `base + 8 + (63-k)·S`, i.e. **highest address for k=0**. Across refill blocks, address order between blocks is not read (dependent on allocator; INFERRED).

### (c) War-flag yaw (`0x140cf1bb0`, 1800)
`yaw_dummy = dummy("warflag").yaw` if dummy found, else `0`; pos = dummy pos else object component 338 position else building `(d[+0x40], i[+0x48])`. If `r6 = vt22(arg1)` is non-null and `switch = b[table[0x1462da320] + 0x1112 + (u16(owner) <= 168 ? u16(owner) : 8)] == 0` (owner from `0x140c1d550(q[arg1+8],0)`):
`c = ((i[r6+0x7c]+i[r6+0x74])/2, (i[r6+0x78]+i[r6+0x70])/2)` (centre), `theta = atan2(z_flag - c_z, x_flag - c_x)` wrapped to [0,2π) (`0x144999608`, `0x144b9bb0c` with 6.28318548); `yaw = wrap(floorf((theta + 0.785398185)/1.57079637) · 1.57079637, 2π)` (`0x144c0af48` floorf; refute fix not frac) = nearest multiple of π/2 in [0,2π); otherwise `yaw = yaw_dummy`. No wind term in `0x140cf1bb0`.

---

## Shipped checks

- `ObjectViewDistance` (117 `default.xml`/`extended.xml`): 375, 425, 450, 525, 600 / 450, 525, 650, 800, 1000 (`about ObjectViewDistance`, 5 uses each).
- `DelayFadeOut` (117): 12,723 occurrences in 1,545 `.cfg`: 11,145 = 0, 1,578 = 1 (`about DelayFadeOut`; reader `0x1424c7070` -> `[+0xff]`). 1800: 5,783 in 1,358 files: 5,128 = 0, 655 = 1 (reader `0x141cb6070` -> `[rbx+0xd7]`).
- `IslandWarFlag` (1800): 74 times in assets.xml (102303×49, 102307×24, 102308×1), 60 in assetspc (47/12/1); 117: none (`about IslandWarFlag`). War-flag `.ifo` dummy/count values are old 2026-12-27 counts in assets-and-packages lines 1990-1994 — **not re-counted today**.
- Material `.cfg` counts from old docs (27,591 materials in 7,927 1800 `.cfg`; 117 counts around 4,311 decals/65,306 materials) — not re-counted today.
- `0x14259de60` bytes re-read today at `0x14259e481..0x14259e4c4`; no data files were re-opened for particles.

## Old-note marks (for parent to place)

- **particles-and-effects.md line 1068-1071** ("Particle manager ... defaults written by constructor (`0x14259e481..0x14259e4d8`): `+0x4d0=0.1f`, ... `[0x1472e7288]=this`") — **confirmed 2026-12-31 + refute fix** (`short 0x14259de60`, `bytes 0x14259e481`, including `+4d0/+4d4/+4d8/+4dc/+4e0/+4e4/+4e8/+4ec/+4f0/+4f8`; note +4f8 is written later by manager vtable slot 22 `0x14259fb00`→`0x1425a5360`; shutdown `0x14259e68a` clears global).
- **particles-and-effects.md line 1072-1095** (fade formula two ramps, `DelayFadeOut` ×3, `VolumeBlended` skip, `(1-f2)^2`, `AlwaysVisible`, manager switches) — **confirmed 2026-12-31 with one correction (refute fix):** `short 0x1424c67e0` matches terms EXCEPT camera angle is `f[row+0x694]` (row = `i[view+0x20] <u (q[view+0x48]-q[view+0x40])/5088 ? q[view+0x40]+i[view+0x20]*5088 : 0`), not `view+0x694`; caller record-flag/AlwaysVisible skip is gated by `M_always!=0` and also skips WaveParticle `0x142633f90`.
- **particles-and-effects.md** did not say whether manager fields are changed later; **new: 2026-12-31 no later writer of fade fields `+4d0..+4ec` found below `0x1478ed000`** (vtable `0x1455978f8` 29 slots/19 distinct non-default targets, `refs 0x1472e7288` 42 sites/31 functions, field scan; `+4f8` written via slot 22 as above). Not a WRONG.
- **ANNO117-OPTIMIZATION-MAP.md lines 596-601** ("stack of 64, each 98h ... put on in rising order (0x142692fb0), last taken (0x14258f7b8) ... material made inside reader of its own MATERIAL entry (0x14ab326b0 ...)" ) — **confirmed 2026-12-31** for 64×0x98, ascending push, last pop, index `+0x90 = count-1`, and reader call chain `0x14ab327c1 -> 0x1424b1460 -> 0x14258f630`. Nuance: "first made highest address" is proven **within one fresh 64-block**; block-to-block address order after refills is **INFERRED/UNKNOWN** (not WRONG).
- **ANNO1800-DECAL-MAP.md lines 122-128** ("block of 64, each D8h ... rising order (0x141d72a20, 0x141d577d3), last taken (0x141d577f4) ... reader 0x141ca8e70 ... 0x141ca86b0") — **confirmed 2026-12-31** for pool 64×0xD8 (DX12; DX11 64×0x98), ascending push, last pop, live index `+0xD0`/`+0x90`, and `MATERIAL` reader -> `0x141ca86b0` at `0x141ca8f18`. **Refute fix:** link `0x141e7ba20 -> manager.vt24` (`0x141e7bc27`) IS shown by `short 0x141e7ba20` today — confirmed 2026-12-31, no longer lead.
- **ANNO1800-MATERIALS-SHADERS-MAP.md line 1541** (`0x141e7ba20` calls `t1.vt24` at `0x141e7bc27`) — **confirmed 2026-12-31** (`short 0x141e7ba20` shows `0x141e7bc27 r2 = t1.vt24(...)`; refute fix).
- **assets-and-packages.md lines 1961-1963 / 1969-1982** (`0x140cf1bb0`: guard `IslandWarFlag`, dummy `"warflag"`, fallback, yaw from dummy; when `vt22` non-null and switch not set, box-centre→flag direction in quarters) — **confirmed 2026-12-31** by `short 0x140cf1bb0` (all branch addresses constants `0.785398185`/`1.57079637`/`6.28318548` present). **Line 1963 "That the box is the island ... INFERRED" stays INFERRED**; slot 22 function `0x14022f0c0` not read today. No WRONG found in old notes.

## UNKNOWN / INFERRED / NOT FOUND

- **PROVEN (today, code read):** 11 table rows (A1–A5, B1–B4, C1–C2; refute fix counts/rows); A2 corrected: fade fields +4d0..+4ec no later writer, +4f8 written via slot 22; C2 yaw formula uses floorf; C1 switch index `(owner<=168?owner:8)`; B4 vt24 link confirmed today.
- **Refute fix INFERRED 4→3** (drop vt24 link: confirmed today by `short 0x141e7ba20` at `0x141e7bc27`).
- **INFERRED:** 3 (117 first-made-highest across multiple pool blocks; box returned by vt22 is island box per old note; "flag standing alone keeps dummy yaw" follows only if vt22 returns null without island).
- **UNKNOWN:** 5 (writer of `+4d0..+4ec` if any in code at/above `0x1478ed000` or via untraced pointer; what `0x14022f0c0` vt22 returns; meaning/writer of switch `[0x1462da320]+0x1112+owner`; 117 material cache-hit semantics at `0x14258f728..0x14258f810`; whether flag model itself animates in wind outside component yaw).
- **NOT FOUND:** 2 (any writer after constructor for particle manager `+4d0/+4d4/+4d8/+4e8/+4e9/+4ea/+4eb/+4ec` below `0x1478ed000`; any writer for `+4ea/+4eb` anywhere in scanned field output).
- **Not read:** raw `code` for all key branches (today used `short` and `bytes`; raw `code` only for `0x1424c67e0` excerpt regex), bytes for B/C instructions (addresses from `short`), Anno 117 code at/above `0x1478ed000` (explicitly skipped), `0x14022f0c0` body, `0x141e7ba20` body, runtime writes (no debugger/watch), shipped `.cfg` material counts not re-counted.

## Scratch
All work in `C:\Users\vadim\AppData\Local\Temp\opencode\ds\data\job250\` (`answer.md`, temp `w4*.txt`, `funcs_shorts.txt`, `mgr_shorts.txt`). No repo files edited.



## Job 276 — Anno 117: the construction flash (`ConstructionEffect` mesh-graph flash vs building placed/upgraded light) (subagents exe/ship/refute + parent 2026-12-31)

Scope: Anno 117 only; installed `Anno117.exe` (`anno_research 117 about/short/code/callers/refs/field/text/bytes`), shipped settings/shader sources (`ghost.fx`, `borderline.fx`, `misc.fx`, `functions*.fxh`, `constants*.fxh` extracted from shaders.rda); every address ≥`0x1478ed000` marked **(protected part)**; no game/viewer run.

### Main finding (what is what)

- **The six `ColorConfig/MeshGraphColors/ConstructionEffect` fields are NOT the building-placed effect.** They are used only by the **mesh-graph edge construction flash** (6 `MeshGraphType`s Street, Wall, Aqueduct, Canal, Hedge, Sewer; `both about PerGraphType`): newly changed/laid graph edges flash along the edge. **Shipped asset 140577 overrides defaults**: speed **12**, Min **1000**, Max **2000**, SecondFlashDuration **0** (second flash OFF), MovingFlashColor `0x32EBE9D5`, SecondFlashColor `0x00B2A374`; properties defaults speed 40, 200–1000, second 200, colours `0xFFF5D98E` (`−665202`); all five colour-blind modes identical.
- **Building placed/upgraded light is a separate system in `ghost.fx`:** visual state 2 (`GhostConstructionSolid`/`Shadow`, `psDiffuseHighlight`) and state 7 (`GhostUpgrade`, `psUpgrade`), fixed golden colour, vertical/flat sweep; durations `Mesh+0x28 ConstructionEffectDuration` (default 600 ms; 131 assets set 0) and `Mesh+0x40 ChangeGUIDEffectDuration` (default 850 ms); moved uses `DeconstructionEffectDuration` +0x30 / `MoveEffectDuration` +0x38 state 5 collapse / state 3 fade delay `trunc(30·d)` (`0x143759c40`). `ConstructionEffectScale` Mesh+0x50 only optional colour? not used for ConstructionEffect fields; `ConstructionEffectCfg` defined 0 assets; `GridHighlightEffect` only 113762 FishShoal Kraken; MultiMoveEffect defaults FlashDuration/FlashColor reader `0x142aa2080`/`0x142aa1d70` tags `FlashDuration 0x145694da0`, `FlashColor 0x145694d90`.
- **Mesh-graph flash reaches shader as visual state 10** → ghost kind 18 → `ghost.fx` technique **23 GhostMovingHighlight**, plus second state-2 spawn (`GhostConstructionSolid`) from SecondFlashColor/Duration when used. No other reader of the six fields found in whole exe (field scans on 0x2b58..0x2b9b).

### (a) Reader and stored layout

- **Reader `0x142aa1ae0` (254 B):** `ConstructionEffect` XML reader for ColorConfig/MeshGraphColors (`about ConstructionEffect`), called from MeshGraphColors reader `0x142aa2080` at `0x142aa2442` with `arg1+0x3c8` (ColorConfig runtime MeshGraphColors at +0x2790) and copy/re-reader `0x142aa29...`. Reads: `MovingFlashColor` (`0x145693c58`) → `0x1427a0240(arg2,&s_18,arg1+0x00)` 5 colour ints via `0x1427a1b10` (`0x140402180`) in order **None +0x00, Deuteranopia +0x04, Protanopia +0x08, Tritanopia +0x0c, HighContrast +0x10**; `MovingFlashSpeed_TilesPerSecond` (`0x145693c38`) via `0x14042e8e0` float → `+0x14`; `MovingFlashDurationMin` (`0x145693c88`) via `0x14042ead0` int → `+0x18` (stored/read qword ms); `MovingFlashDurationMax` (`0x145693c70`) → `+0x20`; `SecondFlashDuration` (`0x145694d50`) → `+0x28` qword; `SecondFlashColor` (`0x145694d38`) → `+0x30` five ints same mode order.
- **Runtime ColorConfig property 549 getter `0x142a05890` → `0x14c5fc950` (protected part)**; offsets `0x2790+0x3c8+field`: `0x2b58` MovingFlashColor[5], `0x2b6c` float speed, `0x2b70` Min qword, `0x2b78` Max qword, `0x2b80` SecondFlashDuration qword, `0x2b88` SecondFlashColor[5]; next `MultiMoveEffect` `0x2bb0` FlashDuration, `0x2bb8` FlashColor[5].
- **Who uses each field:** `MovingFlashSpeed` `f[+0x2b6c]` only `0x142ec95b0` at `0x142ec99d6` (`vmovss xmm0,[rax+2B6Ch]`): `msPerTile=1/(speed*0.001)` double (`0x142ec99de..9f2`); used `duration_i = L*0.5*msPerTile`. `MovingFlashDurationMin/Max` `q[+0x2b70]/[+0x2b78]` only `0x142ec95b0` at `0x142ec99fb/9a09` (`vcvtsi2sd qword`): clamp total flash time then scale every segment start/duration. `SecondFlashDuration` `q[+0x2b80]` `0x142ec95b0` at `0x142ec99ca`: written as dword to every flash record +0x10; if >0 writes `trunc(clampedTotal)` to +0x30 and byte 1 to +0x38; read back `0x142ef4a60` at `0x142ef4d3e` (`y[r3+0x10]=v12`) with `v[r3+0x30]=v13` to `q[thread+0x1c0...`. `MovingFlashColor` `i[+0x2b58+mode*4]` (mode `i[0x14746f640]`) only `0x142ecb0d0` at `0x142ecb16b` (`mov eax,[r8+rax*4+2B58h]`), passed arg8 to **`0x14a2965a0` (protected part)** via thunk `0x1422d5d10`, stream command 102 payload → `0x14a32b1d0` → `0x14248b0d0` → `0x1424d2030` stores visual-state record +0x30 (state 10). `SecondFlashColor` `i[+0x2b88+mode*4]` only `0x142ec9120` at `0x142ec9407/946b` (branch `i[rec+0x10]==1`): passed arg8 to `0x14a2965a0` stream kind 2; replay `0x1422c0ae0` case 102 → `0x14a32b1d0(arg3=2,arg4=0,arg5=dur,arg6=0,arg7=colour,arg8=0)` → branch arg8==0 spawns every child `q[obj+0x40..0x48]` `0x1424d2030`.
- **`ConstructionEffectDuration` reader `0x1429afa90` default 600 ms**; `ChangeGUIDEffectDuration` default 850 ms; 131 assets set `ConstructionEffectDuration 0` (129 PositionMarker, 154600 QuestObjectCollectibleWater, 159107 QuestObjectGeneric) + template HarborPropObject ×0 inheriting 2 assets; `ConstructionEffectScale` default 1 only, 0 overrides; `ConstructionEffectCfg` 0 assets.

### (b) Whole mesh-graph flash as formulas

- **Entry** `CMeshGraph<N>::ApplyVerifiedAtomicChanges` (6 copies: `0x142eece30` = CMeshGraph<1> per names, others `0x142efe3a0`, `0x142f11540`, `0x142f25c00`, `0x142f33d90`, `0x142f43a50`): if change descriptor arg5 `b[+0xB8]!=0 && i[+0xA0]!=0` calls `0x142eca090(&vec,graph,desc)`; if `i[desc+0xA0]==1` calls `0x142ec95b0`.
- **Collect segments `0x142ec9de0`** (called `0x142eca0fe`): takes graph vt9 list `q[r3+8]` entries 24 B at `q[r3+0x10]`; keeps entry with `b[entry+0x14]==0` and `0x14df149d0(desc,entry)!=0`; copies first 16 B = segment `(x0,z0,x1,z1)` ints into S; empty → no effect.
- **Order flash path `0x142ec95b0`:** start cursor = first 8 B of `q[desc+0x10]` `(x0,z0)`; desired angle `θ0 = wrap(atan2f(0.5*(z1−z0), 0.5*(x1−x0)), 2π)` into `[0,2π)` (`0x142ec9765..9794`; helper `0x140526cd0` atan2f, `0x1451e0328` fmodf; 0.5 `0x146323af0`, 2π `0x1463242b8`); output entries 20...? Pick next segment `0x142ecace0(out,S_remaining,cursor{x,z,valid+8},prevDirCode{int,bool},desiredAngle{float,bool})` (995 B): each remaining segment `dirCode = 0 if z0==z1 (horizontal), 1 if x0==x1 (vertical), 2 if diagonal z0<z1, 3 if z0>z1`; `d0=max(|x0−cx|,|z0−cz|)`, `d1=max(|x1−cx|,|z1−cz|)`, `d=min(d0,d1)` Chebyshev ints tile coords; chooses smallest d; tie accepted only when `d==best==0 && dirCode==prevDirCode` (if prev valid), else first; removes chosen segment from S memmove; `flag=(d0<d1)` initially; if `d!=0 && desiredAngle valid` `flag = |wrap(desiredAngle − segAngle8)| < π/2` where `segAngle8` = segment direction snapped to 8 multiples of π/4 (table `0x1463292c0`, signs of dx,dz, `0x142ecaf04..af5a`), wrap [-π,π] (fmodf, +2π if <0, −2π if ≥π); first pick cursor=start point prevDir invalid; subsequent picks previous exit point and previous dirCode, same θ0; loop stops after **3 non-contiguous breaks** (`esi` increment `0x142ec9bec..9bf3` if >2 break); continuity byte `cl=1` if previous exit == current entry.
- **Lengths/durations/clamp `0x142ec95b0` (`0x142ec99ca..9d18`):** per chosen segment `L = (x1−x0)+(z1−z0)` if x0==x1 or z0==z1 (signed axis length; one 0) else diagonal `L=|x1−x0|*1.41421354` (`0x146323d9c`); `msPerTile=1000/speed` double (`1/(f_speed*0.001)`); `dur_i = L*0.5*msPerTile = L*500/speed` ms; `start_i = Σ_{j<i} trunc(dur_j)` (64-bit, stored before adding); `rawTotal = Σ dur_i` double untruncated; `clampedTotal = clamp(rawTotal, Min, Max)` (if Min>rawTotal → Min; else if Max<rawTotal → Max; else rawTotal; `0x142ec9c97..9c9e`); `scale = clampedTotal/rawTotal`; every record `start=trunc(start*scale)`, `dur=trunc(dur*scale)` (`0x142ec9cc0..9ce9`); per record: `+0x10` dword SecondFlashDuration; `+0x18` qword start; `+0x20` qword duration; `+0x28` exitFlag; `+0x29` cl; if SecondFlashDuration>0: `+0x30 = trunc(clampedTotal)`, `+0x38 = 1` (`0x142ec9cef..9d06`). **So duration follows total length of changed mesh-graph edge segments in tiles at `speed` tiles/s, clamped [Min,Max] — NOT the building footprint** (job's "duration from building size" wording wrong; it is edge length, for the building placed effect the durations are the Mesh tags above).
- **Submit per changed edge `0x142eece30`→`0x142ef39c0`→`0x142ef4a60`:** looks up edge segment in flash vector binary search `0x142f84d80`; if found (`s_50=1`, base+0x80), `v12=q[el+0x10]` SecondFlashDuration, `v13=i[el+0x30]` clampedTotal, calls `q[thread+0x1c0].vt1(..., with_low(v9,1), v12, v13)`; `duration=q[struct+0x10]` (element+0x20 scaled segment duration), skip if ≤0; `payload16={u8 1,u8 b[perGraphTypeCfg+0x5a],u32 i[struct+0x48],u32 i[struct+0x1c]}` 20-B slot; streams command id **102** into layer stream (`t2=q[RI+0x70+arg2*8]`, `t2.vt6(t2,102)`, payload via `0x142334440`, bytes `arg4=10` state, `arg5=(b[struct+0x18]==0)`, u32 `arg6=duration`, u32 `arg7=i[struct+8]` start, u32 `arg8=MovingFlashColor[mode]`, byte `arg9=1`); no layer stream → protected call. `0x14a32b1d0`: payload byte0==1 → target object by index `i[payload+8]` in `q[arg1+0x1c0]` with `(byte[i+0x1d8]&0x1f)==1` and `&0x20==0`; if `b[obj+0xc9]!=0` → protected `0x14a3b57d0`; else if arg8!=0 → `0x14248b0d0(obj,state=10,arg4=(exitFlag==0),dur=arg5,start=arg6,MovingFlashColor=arg7)`.
- **Visual state 10 → shader:** `0x1424d2030` (2584 B) fixed 0x60-B record on object list +0x30: state +0x18=10, start +0x1c=clock+delay, dir +0x20..+0x28 (3 floats), len +0x2c, colour +0x30; state 10 spawns no dust (state 2 spawn dust +0x2356; 5/6 collapse_smoke). `0x1424bb7b0` state 10 branch `0x1424bbd1f` (`C6 43 6C 12`): node ghost kind +0x6C=18, node+0x50 bit 0x200000. `0x14257adb0` kind 18 → technique **23 GhostMovingHighlight**. `0x1424b4700` reads state record start +0x1c, dir +0x20..+0x28, len +0x2c (`0x1424b5649..5655`) calls `0x14257a8d0(obj,kind,start,&dir,len)`. `0x14257aff0` writes 4-float GhostParams bindless buffer: `GhostParam0.w = GetCurrGhostTime`; technique 23 clamp off (`with_low(arg4, arg5!=18)` = 0 → `0x142326d10` returns raw `(clock+0x320−start)/duration`); `GhostParam1.xyz` = box half extents; `GhostParam2.xyz` = dir (from spawn (0,0,±1) rotated by object).
- **Shader `ghost.fx` technique `GhostMovingHighlight` (2816):** state `sbMovingHighlight` (`ZFunc GREATER_EQUAL`, no ZWrite, standard alpha blend, stencil `NO_TEMPORAL_RESOLUTION`); `vsGhost(0.0,0.1,0.0,VS_GHOST_MOVING_HIGHLIGHT=8)`; `psGhostMovingHighlight(true)` alpha test diffuse alpha >0.1; branches: **ENABLE_SPLINE_RENDERING** (layer bit 0x40000000, mesh-graph/street pieces spline-rendered, see ground-water-and-placement.md): `position = GammaToLinear(GetGhostColor)`; `distAlongEdge = UnpackSplineStep(modelInstanceData)*0.01 + PositionScaledOS.z`; `splineLength = |Start.xz−End.xz| * BezierCurveLen...`; **non-spline AABB** branch: `highlightWitdh = 0.5`; `extentDirAligned = dot(normalize(dir), extents*sign(normalize(dir)))`; `positionAlongDir = (dot(dir, PositionScaledOS−center)+extentDirAligned)/(2*extentDirAligned)`; `dist = |positionAlongDir − GetCurrGhostTime|`; `alpha = clamp((0.5−dist)/0.5,0,...)`. `cTEFTWidth`, `cTEFTNoiseScale/Speed/GlowFactor` global cbuffer floats (`constants.fxh:252-256`), writer/default NOT TRACED (UNKNOWN); no width field in ConstructionEffect. `vsGhost` applies ConstructionDeform only flag 1 (not here); state 10 zBiasPS=0, zBiasPSScaledWithDistance=0.1, zBiasWS=0.
- **Second flash (two uses, gated SecondFlashDuration>0; shipped asset 140577 = 0 → NO second flash as shipped):** (1) per flash record marker +0x30=trunc(clampedTotal), +0x38=1 (`0x142ec9cef..9d06`); read `0x142ef4a60` as v13 with v12=SecondFlashDuration passed `q[thread+0x1c0].vt1(...,v12,v13)` (semantics vt1 UNKNOWN) and into fade60; fade60 ignores +0x30 for `0x142ecb0d0` call (uses segment start/duration only). (2) pending-record emitter `0x142ec9120` (1162 B, called each frame from `0x14e978db0` at `0x14e978f28`): per 40-B record of `q[arg1+0xf0]` with matching area, if `i[rec+0x10]==1` uses SecondFlashColor[mode] (+0x2b88) and duration `i[+0x2b80]` low32; else MultiMoveEffect colour +0x2bb8 and duration.
- **Building placed/upgraded/moved (visible light on buildings; separate):** Placed `0x14375f470` Mesh 403 reads `+0x28 ConstructionEffectDuration` (`0x14375f4f4`, reader `0x1429afa90`, default 600 ms) at `0x14375f4f4`; if 0 no record; sends visual **state 2** via thunk `0x1422d43a0` (**protected part** `0x14a27b610`) at `0x14375f5d7`. Upgraded/ChangeGUID `0x14375f950` reads `+0x40 ChangeGUIDEffectDuration` (`0x14375f977`, default 850 ms), sends state **7** at `0x14375fa4d`; state 7 → ghost kind 14 → `ghost.fx GhostUpgrade` technique 16 `psUpgrade` (moving highlight base→top with ghostTime=clamp(t), progress=ghostTime+noise*0.05...). Moved `0x14375fa70`/`0x143760880`: arg2==0 Mesh +0x30 DeconstructionEffectDuration; arg2==1 +0x38 MoveEffectDuration; state 5 collapse or 3 fade, delay `trunc(30·d)` (`0x143759c40`). State 2 also spawns `construct_dust.cfg` (group 25, layer bit 0x1000) unless MeshRadius etc; state 10 does not. `0x1424d2030` state records; `0x14375f470`/`950`/`fa70`.
- **What starts mesh-graph flash:** callers of `CMeshGraph<N>::ApplyVerifiedAtomicChanges`: `0x142d57dc0` (via `0x142d57e19`), `0x142eec5d0` (via `0x142eec785`), `0x142ef3920` (via `0x142ef396d`); each passes change descriptor arg5 (`r13=[rbp+0x10E0h]` at `0x142eed568/561`); flash runs iff `b[desc+0xB8]!=0 && i[desc+0xA0]==1` (`0x142eed577..587`). So any mesh-graph change (street/wall/canal/etc. tool/commit or script) starts it; building placement uses Mesh tags/Ghost state 2/7 instead.
- **Shipped files/shader:** `ghost.fx` techniques/functions (GhostConstructionSolid/Shadow/Lines, `psDiffuseHighlight`, GhostUpgrade/`psUpgrade`, BluePrint*, GhostMovingHighlight spline paths, GhostFlash in functions.fxh, constants_ghost accessors); separate `borderline.fx`/`misc.fx` flash shaders; ConstructionEffect only in 3 XML files; defaults properties.xml L3241–3260; ColorConfig asset 140577 assets.xml L185555–185574; Mesh tags alongside `ConstructionEffectDuration`/Scale/Cfg/GridHighlightEffect defaults listed above; 119 .fx, 154 .fxh, 23 .fxm extracted; no shader/material mentions tag names.
- **Protected addresses marked:** `0x14c5fc950` (ColorConfig property 549 getter), `0x14a2965a0`, `0x14a32b1d0`, `0x14a27b610`, `0x14a3b57d0`, `0x1422d5d10` thunk, etc.
- **Gaps/UNKNOWN:** state-record +0x30 colour consumer details; `cTEFT*` global writer/values; change-descriptor flag writers; vt1 semantics; child timing helpers; refute pending (not in this section); no game/viewer run.


### Job 276 refute corrections (appended 2026-12-31; supersede the gaps above)

- **MovingFlashColor IS consumed — answers (b) shader value:** in GhostParams writer `0x14257aff0`: `0x14257b081 mov eax,[rsi+8Ch]; mov [rbp-80h],eax` loads node colour into GhostParam3.x; `0x14257b20b..22a` finds active state record r9 in node+0x30 tree (`cmp dword [r9+10h],0`); **`0x14257b467 41 8B 41 30 mov eax,[r9+30h]; 0x14257b470 mov [rbp-80h],eax` overwrite GhostParam3.x with state-record +0x30** (box branch gated `0x14257b1d8..1e6`: kind<=18 and mask `0x75C06` bits {1,2,10,11,12,14,16,17,18} includes kind 18); written GhostParams+0x30/Group3.x at `0x14257b4ea/512`. So state 10→kind18→technique23: `GhostParam3.x = i[state+0x30] = MovingFlashColor[mode]` (`0x142ecb16b`); node+0x8c only initial.
- **Second flash timing corrected:** `0x142ecb0d0` second block (`if b[ptr+0x28]`, SecondFlashDuration>0) pushes 40-B pending record into `q[tool+0xf0]` with **+0x08 = base clock + q[ptr+0x20]** (`0x142ecb22b/231`, `0x142ecb27c`), where q[ptr+0x20]=element+0x30=trunc(clampedTotal); `rbx` same area/global clock (`0x142ecb1c3..1f0`: area type 5/6/8 → q[area+0x618] else q[0x1472e6600]+0x98+0x64); `0x142ec9120` compares record+0x08 with same clock (`0x142ec91d9 mov rax,[r13+8]; cmp rax,rdi; jne 0x142ec924e`), future records (`sub rax,rdi; cmp rax,0EA60h; jl loop`) skipped/trimmed, past/equal processed. → **state-2 spawn with SecondFlashColor/Duration happens at clock+clampedTotal (after moving flash ran; 1000–2000 ms shipped asset, 200–1000 defaults), spawn delay 0, NOT immediate.** Shipped asset 140577 SecondFlashDuration=0 → no pending record, no second flash (confirmed).
- **Building state 2 ghostTime inversion corrected:** group table `0x14558f570` byte indexed by arg5; `cmp dil,2`/`vsubss xmm1,xmm2,xmm1` at `0x14257b150/154` is technique GROUP 2, not technique 1: techniques 2/3 (`GhostConstructionSolid/Shadow`, state 2) have group 1 and keep `t=clamp((clock+0x320−start)/len,0,1)`. Group 18 moving highlight (technique 23) is clamp-off case (`cmp dil,0x12` at `0x14257b0ca`, `setne r9b` for `0x142326d10`); group 11 (technique 13 collapse) is 1.5× branch (`cmp dil,0Bh`). Old "ghostTime=1−clamp(t)" WRONG.
- **State-10 direction record corrected:** `0x1424d2030` writes `0x1424d21fc vmovsd [rdi+20h],xmm0` from arg4[0..7] and `0x1424d2204 mov [rdi+28h],eax` from arg4+8; both callers arg4 `{f32 0, f32 0, i32 ±1}` (`0x14248b0d0`, `0x14a32b1d0`); so `+0x20..+0x27` two floats (0,0), **`+0x28` int32 ±1**, not 3 floats. `0x1424b5647` reads i[+0x28], i[+0x1c], i[+0x2c], d[+0x20] separately and passes to `0x14257a8d0`.
- **`0x142ef4d3e` copies aggregates:** `vmovups ymm2,[rax+10h]` copies 32 B element+0x10..0x2F (SecondFlashDuration low32, pad, start +0x18, duration +0x20, exitFlag +0x28, continuity +0x29, zeros) and `vmovups xmm3,[rax+30h]` 16 B element+0x30..0x3F (trunc(clampedTotal)+0x30, byte1 +0x38, pad) → stored `[rbp+0x10]`/`[rbp+0x30]`, passed as 48-B record to vt1 (`call [rax+8]` `0x142ef4e03`) and `0x142fade60`; not scalar v12/v13. Element base: `0x142ecb0d0` gets element+0x10 as ptr (its +8=element+0x18 start, +0x10=element+0x20 duration).
- **Minor:** `0x142aa1d70` MultiMoveEffect reader is real (102 B, 2nd pass called only `0x142aa2910` at `0x142aa2d46`; first pass reads inline in `0x142aa2080` at `0x142aa255f..25c7` +0x420/+0x428); `0x142fade60` constant kind 1 → `0x142ed8a10(1)=0x1456d48b0`, whether 1=Wall unverified UNCHECKED. Refute confirmed readers/offsets/field scans (only three functions read six fields) and formulas.
## Anno 117: the snow as the game draws it (D27 d), 2026-12-31

drawing (Opus 5.6, Medium), 2026-12-31, each address read in today's `Anno117.exe`; the shaders are `vsSnow`, `gsSnow`, `psSnow` of
the shipped `data/shaders/fx/environment.fx`. Our program does not use it yet; it waits for a `snow` pass in `rust/render`.

- **How much and how fast** (`0x142571f40`, each frame; found again by the tag `Snow` of the light document, which it adds up):
  s = clamp(`Snow` of the document + the weather's own, 0, 1); the four weights w_k = clamp((s - 0.25 k) 4, 0, 1), k = 0..3
  (`0x142572149` to `0x142572192`), go to `cWeatherVisibilities`; the timer t = fraction(t + seconds * wind strength * 0.01)
  (`0x142572111`) goes to `cSnowTimer`. Which of the four a flake takes goes by its number: each 30th the first, else each 8th
  the second, else each 3rd the third, all others the last. So little snow is few flakes, not pale ones.
- **Where** (`0x142500d20`, the pass; found again by its two loops from -3 to 3 and the draw of 1000 points at `0x142501232`): space is
  cut into cells of 30 units. Of the 7 x 7 x 7 cells around the camera's own each is drawn whose middle is not behind the camera
  (direction to it from the middle of the camera's cell, times the way it looks, above -0.1, `0x142501171`) and that the camera
  sees (`0x14227e150`). Cells at or below the height 0 are left out (`0x142501090`), and so are none of those in one row
  with the camera's cell. Each gets its corner as `cWeatherCellPosition`, 3 units lower (`0x1425011eb`), and 1000 flakes.
- **Nothing is drawn** when s is below 0.000001 (`0x142500d76`).
- **The cell's numbers** go to the shader as defines: `SNOW_CELL_SIZE` 10 (`0x142578803`), `SNOW_CELL_EXTENDS` 30 (`0x142578824`).
- **The looks** are `SnowInfo` of the light document (reader `0x1422f4720`, by name): Speed, Length, Thickness, Alpha, Downwards,
  WobbleAmplitude, WobbleSpeed, DistanceFade, Color, UseAsh, AshGlowBrightness, AshGlowChance.
- INFERRED: that `SnowInfo` goes unchanged into the `cSnow...` fields of the same names. UNKNOWN: the numbers taken where a document
  has no `SnowInfo`.

## Anno 117: the rain as the game draws it (D27 d), 2027-01-01

drawing (Opus 5.6, Medium), 2027-01-01, each address read in today's `Anno117.exe`; the shaders are `csRainParticle`, `vsRain`, `gsRain`,
`psRain` of the shipped `data/shaders/fx/environment.fx`. Our program does not use it yet; it waits for a `rain` pass in `rust/render`.

- **When** (`0x1425013a0`, the whole pass, called by `0x1422aed10`; found again by `mov ..., 1024` groups and 0x10000 points): the light's
  `RainParticles` is 1, or the weather's own density (`+0x38` of the environment) is not 0 (`0x1425013ce`, `0x1425013e0`). The byte asked is
  `+0x414` of the session's light: the light document's record lies at `+0x98` there (its `Snow` `+0x204` is asked at `+0x29c` in
  `0x142572149`), and `RainParticles` is `+0x37c` of it.
- **How many:** technique 1 (`RainParticle`) moves 1,024 groups of 64 = 65,536 drops (`0x142501610`), technique 2 (`Rain`) draws 65,536
  points (`0x1425016cc`). Each picture, in one buffer that stays on the card.
- **How strong, at each drop** (`gsRain`): strength = clamp(z + cRainAddDensity, 0, 1), z = the blue of the light's `WeatherMap` above the
  drop where its red is above 0, times (1 - linear step from 5 to 20 units above the lower edge of the clouds). Drawn is a drop whose
  number is below count * strength. The place above is moved against the wind by 20 * (1 - y / height of the clouds)^2 * wind strength.
  So it rains only under the clouds of a light whose weather map has blue, and everywhere when the weather adds to it.
- **How a drop moves** (`csRainParticle`): position += way * seconds * 25, way = (wind x * strength, -2, wind z * strength) * 0.12, and gusts from
  the three-dimensional noise (`cRainGustIntensity`); near ground that lies flat (normal y > 0.8, nearer than 0.8) it becomes a splash for
  a quarter of a second. Behind something, or out of the picture, it begins anew within 50 units before the camera.
- UNKNOWN: who writes `cRainAddDensity`, and who takes what technique 29 reads back: the shader says what it is, the rain at the listener's place
  (`csListenerPrecipitation`, one group, into `cPrecipitationReadback`); INFERRED: for the loudness of the rain (read 2027-01-01).
  NOT READ: which of the shipped weather maps have blue. Counted in the installed game, 2027-01-01: 25 of the 101 light documents say `RainParticles` 1, among them
  the usual light of both regions (`amb_roman_01`, `amb_egypt_01`); `RainGust` above 0 in 6, `Snow` above 0 in 11 (seven of the volcano, four of portraits).
