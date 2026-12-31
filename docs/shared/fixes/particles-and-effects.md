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
- PROVEN, mesh and passes: strip builder `0x142512560`; flow picture (strips, ExpandFlow, Dilate) `0x142513c40`; draw
  `0x1425156c0`. The shaders are the shipped `LavaRiverDefault` of `water_inland_water.fx`, translated at run time.
- When it flows: with "Work Attack 1" (Eruption 144837) the lava breaks out FadeStartTime 3 s into the phase, 5 s before
  the sequence, and spreads on. Under other sequences only the lasting river shows, by the shader's own rule.
- Models are mirrored along X in the viewer, so the island is too. Measured against the volcano mesh: mirrored, the river
  points lie 0.87 m above it (median, 163 of 228 over the mesh); unmirrored 5.63 m.
- PROVEN (Anno117.exe): cLavaTimer = max(0, scene time - start) / 1000, negated while the switch is off (0x142565df8 to
  0x142565e52). Start and switch are +0x248 and +0x324 of the object at [0x1472e72a0], set only by 0x1422e9cc0, which the
  queue function 0x142d32fc0 calls for. A volcano's phase (0x142d30cd8 to 0x142d30d51; LavaConfig read at 0x142bcb990):
  HasLava off: a running lava is stopped, 300 s ago; FadesOutLava: running since 300 s; FadesInLava: stopped since 300 s;
  at FadeStartTime the switch becomes what FadesInLava says, from now on (0x142d2eea9). Shipped: phase 144837 fades in at
  3 s, phase 145212 fades out at 600 s and plays no sequence. In `rust/files/src/lava_117/mod.rs` since 2026-12-26.
- INFERRED: cIWHeightOffset is 0.
- VIEWER CHOICE: the River asset shows all rivers of that island fully flowed out, its splash on the lowest inner point of
  the longest river.
- APPROXIMATE: one flow picture for all rivers instead of one per group; the grain is averaged over the edge smoothing's
  samples instead of the game's TAA; lit by the viewer's own 117 sun and sky.
- MISSING: shadows and lamps on the lava; the island's terrain, so rivers beyond the volcano model hang free and end where
  the terrain hides them; splashes thrown up at random along the rivers (SpawnPercentage, TickTime); the lava fading out
  after 600 s of Winter (145212), which names no sequence; volcanoes that stand turned (none ships; logged).
- TESTS: `test_lava_rivers_117` (22).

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

- **Trigger:** `CPropertyAttackable::DeactivateToRuinState` (`0x140cf0090`) calls `0x140cf4440(property, 1)` at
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

- **Particle manager (`MT_PARTICLE`, id `0x0e`, ctor `0x14259de60`, global `[0x1472e7288]`)** defaults
  written by the constructor (`0x14259e481..0x14259e4d8`): `+0x4d0 = 0.1f`, `+0x4d4 = 0.85f`,
  `+0x4d8 = 200.0f`, dword `+0x4e8 = 0x01010101` (so bytes `+4e8..+4eb = 1`), byte `+0x4ec = 0`,
  qword `+0x4f0 = 0`, then `[0x1472e7288] = this` (`0x14259e4d9`).
- `0x1424c680f`: if byte `[manager+0x4e8] == 0` the function returns **0** (no fade). Otherwise:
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

## The Anniversary Rocket's firework stands high above its platform: shipped so (Anno 1800, 2026-12-28) **[Job 188, 2026-12-29: confirmed with corrections below; full emitter-place formula in animation-and-feedback.md "Job 188".]**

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
  `Rain`, `SnowRain`, and with `Wind`. Each config: `MinDensity`, `MaxDensity`, `MinDensityChange`, `MaxDensityChange`,
  `MinTimeUntilNextDensityUpdate`, `MaxTimeUntilNextDensityUpdate` (ms). Default: Rain change 0.03 to 0.07, at most 0.3, next update in
  150,000 to 300,000 ms; Snow 0.9 to 0.9, next in 10,000 to 15,000 ms. Storm: Rain change 0.06 to 0.09, 0.3 to 0.5, next in 50,000 to
  70,000 ms; Snow change -0.05 to 0.05, 0.3 to 0.5.
- `RainFadeInDenominator` 35 (line 737926), `RainFadeOutDenominator`, `WindIndicatorDecalCfg`
  `data/graphics/effects/feedback/wind_direction_decal.cfg` (line 737927; the arrow on the water that shows the wind).
- Readers named by the tool: `0x142129050` (takes `WindIndicatorDecalCfg`, `RainFadeInDenominator`), `0x1421285c0` (takes the six
  density tags into `[rbx+0x0..0x10]`).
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

Anno 117 **has weather**; the word `weather` only does not stand in its settings (first guess of main on 2026-12-30 was wrong).
**1. Seasons:** assets of the kind `Season` in a `SeasonPool`: 150490 "DrySeason" (`SeasonDuration` 10,800,000 ms), 150491
  "FloodSeason" (`SeasonType FloodSeason`, 7,200,000 ms), four in all; `SeasonType` is `DrySeason` or `FloodSeason`. Each has
  `SeasonEffects` and a `VisualEffectConfiguration`: an array by `EnvironmentEffectType` (`SnowDensity`, `RainDensity`, `RainGusts`,
  `AirQuality`, `SoilQuality`, `WaterQuality`, `Wetness`) with `ActivateVisualEffect`, `EffectStrengthSeasonEnter`,
  `EffectStrengthSeasonExit`, `AdditionalEffectStrengths`. Readers named by the tool: `0x1427f94e0`, `0x1427fa170`.
**2. The volcano's phases** (DLC 1): `VolcanoPhase > EnvironmentSettings > EnvironmentEffect`, by `EnvironmentEffectType2`
  (`FoliageDensity`, `AshDensity`, `RainDensity`) with `IsActive`, `FadeStartEffectStrength`, `FadeEndEffectStrength`, `MaximumValue`
  and points in time (`AdditionalStrengthPoints`: `Strength`, `AtPhaseTime` ms): 144837 "Phase 2 - Eruption" (ash to 0.4), 145212
  "Phase 3 - Winter", 145213 "Phase 4 - Bloom". Reader: `0x1439b9ad0`.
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
  menu picture and a statue's mesh; Anno 1800 not searched for these two yet).

