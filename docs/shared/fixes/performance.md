# Performance (Anno 1800 + Anno 117)

Load time, caches, workers, memory and frame time.

Inside a section, entries are in the order they were written; a later one can correct an earlier one.

## Contents

- [Open issues](#open-issues)
- [Loading, conversion and caches](#loading-conversion-and-caches)
- [Frame rate and animation speed](#frame-rate-and-animation-speed)
- [Speed (2026-12-20, twenty-fifth pass)](#speed-2026-12-20-twenty-fifth-pass)
- [ARCHIVES AND MESHES IN RUST (2026-12-25)](#archives-and-meshes-in-rust-2026-12-25)
- [THE PICTURE IN RUST: ALL MATERIALS IN ONE TABLE (2026-12-25)](#the-picture-in-rust-all-materials-in-one-table-2026-12-25)
- [`discard` AND `pow` IN THE SCENE SHADER, READ THROUGH (2026-12-25)](#discard-and-pow-in-the-scene-shader-read-through-2026-12-25)
- [The Rust picture: finished once a pixel, shaders built by several threads (2026-12-25)](#the-rust-picture-finished-once-a-pixel-shaders-built-by-several-threads-2026-12-25)
- [Loading in Rust, timed step by step (2026-12-26)](#loading-in-rust-timed-step-by-step-2026-12-26)
- [Opening a big model: what can run beside what (2026-12-26, by reading the code)](#opening-a-big-model-what-can-run-beside-what-2026-12-26-by-reading-the-code)
- [Opening: what to change next (2026-12-27, from timings and both exes)](#opening-what-to-change-next-2026-12-27-from-timings-and-both-exes)
- [The Rust shadow no longer waits for the card (2026-12-26)](#the-rust-shadow-no-longer-waits-for-the-card-2026-12-26)
- [Simpler meshes of far people in the Rust program, Anno 117 (2026-12-26)](#simpler-meshes-of-far-people-in-the-rust-program-anno-117-2026-12-26)
- [The long first picture, and Hippodrome, Coliseum and theatre run through (2026-12-26)](#the-long-first-picture-and-hippodrome-coliseum-and-theatre-run-through-2026-12-26)
- [Simpler meshes, ground holes, depth first and the earthquake's stops (2026-12-26)](#simpler-meshes-ground-holes-depth-first-and-the-earthquakes-stops-2026-12-26)
- [One depth, smaller pictures and shared work (Rust, 2026-12-26)](#one-depth-smaller-pictures-and-shared-work-rust-2026-12-26)
- [The Hippodrome: what to change next (2026-12-27, from timings)](#the-hippodrome-what-to-change-next-2026-12-27-from-timings)
- [Opening, told by the program itself (2026-12-27, D2)](#opening-told-by-the-program-itself-2026-12-27-d2)
- [From the start to a list one can use (F21, F23, 2026-12-28)](#from-the-start-to-a-list-one-can-use-f21-f23-2026-12-28)
- [Where v0.0.19 is slow (C13, 2026-12-30)](#where-v0019-is-slow-c13-2026-12-30)

## Open issues

The Rust program:

- SOLVED 2026-12-28 in the installed v0.0.16 (drawing 53bb55f): checks measured +0.79 MB an opening on the mend alone, main +2.81 and -2.68 beside other runs. Was: v0.0.16 (not installed) keeps 3 to 4 MB more with each object that is opened; see "Opening, told by the program itself".
- MOSTLY SOLVED 2026-12-29: a driver that has none of our shaders in its store: they are built behind the start page (`rust/app/src/ahead.rs`). Who opens an object at once still waits for those that are missing; same section, "Shaders ahead".
- **OPEN: in one session of v0.0.19 (2026-12-30, 20:56 to 21:29) every opening built all shaders anew, 3 to 11 s each; in the next session it did not, and why is UNKNOWN; see "Where v0.0.19 is slow".**
- OPEN: the Hippodrome takes longer than 6.25 ms a picture (21.2 ms on 2026-12-26); see "The Hippodrome: what to change next". The 31 ms in "The long first picture" are older.
- OPEN: why movement in the pass of the normals costs the program 1 to 2 ms more (seen in one start only); see "One depth, smaller pictures and shared work".
- OPEN: two textures of a gun were told as NOT DRAWN (`onager_height_0.dds`, `default_height_0.dds`, 2026-12-26); not looked at again; see "The long first picture".
- OPEN: once the window gave no answer for 0.37 s while the Hippodrome was made; why is UNKNOWN; see "Opening, told by the program itself".
- OPEN: effects on joints and on people are not left out when they are too small, and whether those of Anno 117 fade is UNKNOWN; the size of nested files and the fade of the whole object (Anno 117); see "Simpler meshes, ground holes".
- NOT CHECKED in any section: a graphics card that is not NVIDIA's, and a run of an hour with Anno 117 or with large objects (seven small ones of Anno 1800: nothing grows).

The Python program, and what is still to be traced:

- OPEN, from "Speed (2026-12-20, twenty-fifth pass)": the Coliseum's drawing time has to be measured again (needs 10-12 GB free); it was about 48 ms for 400 blocks. The cause named then, uniforms set again for every block, is gone since 2026-12-22 (`gl_material_states.py`).
- OPEN, from "Speed (2026-12-20, twenty-fifth pass)" (confirmed, not fixed): `_model_animation_clip` and `cfg_default_plays` re-parse the owner CFG per call; `_preview_selected_row` walks a whole package on the UI thread to label an .rdm; `read_bytes` holds one archive lock during inflate; `clash_labels` and `_rank_leads` per-lead work on the UI thread; per-skin node scan (not checked again) at model load; IFO overlay rebuilt every frame. Solved since (2026-12-23 check): `_posed_points` groups the corners by bone record, and the untextured report counts the triangles once. The animation blocks of a CFG are cached per text now, so the re-parsing costs less.
- OPEN, from "Speed (2026-12-20, twenty-fifth pass)": which loader flag drives the 1800 one-level skip (`sub_141dba550`) and the 117 skip is still not traced (it is about the largest size of a texture, not about a mesh; PROVEN 2026-12-26 for 1800: bit 0 of +0x9c of the description that the texture was asked for with, 0x141db9664 to 0x141db966a, and only when byte +0xcc & 5 is 1; who sets the bit: E48 of `engine-work-plan.md`); the viewer keeps every level (the highest quality). SOLVED 2026-12-23: the code that applies the quality settings of both games is traced, and the 1800 Texture setting picks the file `<name>_<n>.dds` instead of skipping levels, while 117 skips the largest mips inside one file (0x142606f20); see "Quality settings and limits" in the two `data-loading-speed.md` files.

## Loading, conversion and caches

- SOLVED 2026-12-26: what the 117 settings EnableAnimationPruning (frees blocks of animations that `animations.db` does not name) and OptimizeOutInactiveMeshes (off as shipped; leaves out what is in a session that is not shown) do: `docs/anno117/engine/data-loading-speed.md`, points 19 and 20. The viewer needs neither: the first saves memory, the second is about several sessions.
- Speed (hunt 10): three full scans of the ~441k-entry index per model (_owner_cfg_for_rdm, _model_diffuses, _local_material_diffuses, animation owner lookup) replaced by a per-suffix folder index. Colosseum: str.startswith 50,874,395 -> 25,102 calls, identical output (784 parts, 420,408 tris). Project compare open 21.3 s -> 9.9 s. Remaining time is rdm4 subprocesses, texture decode and the pure-Python mesh build.
- SPEED - GLB texture decode: distinct images are decoded in a thread pool (PNG decode/resample release the GIL). Same pixels, maps and surfaces (hash compare). Total GlbModel load with the shared-buffer fix: institution 0.97 -> 0.18 s, marsh-aurochs 0.83 -> 0.19 s, 117 residence project 3.85 -> 1.28 s.
- BUG FIXED (from the module moves) - the converted-GLB cache was invalidated only when anno_asset_browser.py (plus the colour/multimesh modules) changed. After the material patch, CFG parsing, archive lookup and GLB writer moved to their own files, a fix in any of them would have kept serving old cached GLBs. Their modification times are now part of the cache key (CONVERSION_MODULES). Existing caches convert once more. Test: test_cache_lifecycle.test_rdm_glb_key_changes_when_any_conversion_module_changes.
- BUG FIXED - the XML tab froze the app for ~3 minutes on big package CFGs (117 Garden Temple: 640 KB, 115k tag ranges). Highlight tags used '1.0+Nc' indices, which Tk resolves by walking N characters each time (quadratic). Indices are now line.column from a line-start table (_text_offset_indexer): 0.46 s for the same CFG. Tests: tests/test_xml_tag_indices.py (3, incl. a real Tk equality check against the old indices).
- BUG FIXED - a package build failed when another build or app window pruned a cached part GLB between the cache check and the merge (117 Garden Temple Static: 'No such file ... rdm-glb-v2/....glb'). Cache hits are now hard-linked (or copied) into the build folder first; a part that vanished is converted again. Tests: tests/test_package_cache_pinning.py (2).
- FIXED (double conversion) - every search auto-previews its first row; clicking that row while it loaded or after converted the same mesh/package again (log: two 'preview start' for one RDM 0.6-1.2 s apart). _on_select now skips a re-select when the row's own preview is still the current one (_select_token == preview_token) and did not fail (_failed_preview_token, set on a mesh error or render failure); logged as select/'already showing'. A failed preview, or a row whose view was replaced by a CFG part or Static mode, still re-previews on click. Selection body split into _preview_selected_row.
- FIXED (perf: package load): packages stored one copy of each shared texture per part (Heavy 06: 72 images, 12 distinct; the dam: 309, 101), and the viewer decoded and uploaded every copy, one GL texture per material. merge_glb_instances now keeps one image per (mimeType, sha1 of bytes) and the renderer uploads one texture per image object (_upload_shared); the vertex interleave (interleave_vertices), UV bounds (mesh_viewer.uv_bounds), block centroids and _fit (unique points) no longer loop per corner in Python on the Tk thread. Real MeshViewer, warm, before -> after: Heavy 06 parse 0.87 -> 0.59 s, viewer open 1.50 -> 0.77 s; dam_construction_state_combined_03 (105k tris) parse 1.99 -> 1.13 s, open 3.51 -> 1.78 s; monument_01_05 open 1.93 -> 1.48 s. Heavy 06 rendered from old and new GLB: 0 channels differ. Generated glow / ORM maps save at PNG level 1 (lossless; ~40% faster to write). Frame time on every bench package is the 6.25 ms display refresh.
- FIXED (perf: cold package build): rdm4 spent nearly all of a textured conversion encoding the -t DDS as PNG (Heavy 06 part 1: 2058 ms with its 4096x4096 diffuse, 73 ms without), once per part that shares the texture. rdm4_textures keeps rdm4's own PNG bytes by texture sha1 and, when every texture of a call is known, runs rdm4 without -t and appends them by rdm4's rules (first min(textures, materials); image/texture/sampler i; material i baseColorTexture). Material maps (_load_material_texture_png) and derived maps (glb_materials gltf_normal_png / gltf_orm_png / normal_glow_png, memoised by input bytes) are decoded once while concurrent workers wait for the first. Cold builds, fresh process: Heavy 06 9.0 -> 5.9 s, dam_construction_state_combined_03 13.0 -> 6.8 s; both packages' merged GLB document and binary are identical to before.
- FIXED (perf: package parse): GlbModel._material_surfaces measured every material's normal / metal / occlusion map (64x64 resample + ImageStat) although package materials share their images; it now measures each image once per call (dam: 111 -> 34 measurements). Parse: dam 1.37 -> 0.93 s, Heavy 06 0.72 -> 0.52 s; surfaces identical to measuring per-material copies. Texture upload measured at 0.26 s of the dam's 1.1 s viewer open (67 uploads) and is no longer the largest part.
- FIXED (perf: package workers): package builds ran at most 6 part conversions at once on a 16-CPU machine. PACKAGE_WORKERS = 12, capped at CPUs - 2 (8 CPUs still get 6): dam cold build 6.2 -> 5.4 s, Heavy 06 6.0 -> 4.9 s, same peak memory (2.2 GB) and an identical package. Checked and rejected: decoding the -t DDS with Pillow instead of rdm4 gives identical pixels (28/28 BC7 textures) but its PNGs decode slower in the viewer (4096²: 307 vs 171 ms), so every open would pay for a one-time build saving. Note for benches: rdm4 runs texconv in TEMP, so parallel rdm4 calls need their own TEMP (as _rdm_env sets) or their PNGs clobber each other.
- FIXED (perf: part cache never warm for big packages): a converted part is ~99% embedded PNG (Heavy 06: 13 parts 376 MB for 59 MB of distinct images; dam: 55 parts 749 MB for 206 MB), so one big package overflowed the 512 MB rdm-glb-v2 cache and its own trim evicted it: every reopen converted again (log: cache_hits=0 on back-to-back builds). part_cache stores a part as a .slim file (GLB bytes minus image bytes, plus the cut list) and each image once under rdm-glb-v2/images/<sha1>; a hit splices the original bytes back into the build folder and verifies them there. Trim keeps the most recent parts whose files plus referenced images fit, drops older parts and unreferenced images (10 min grace for parallel stores); legacy whole .glb entries are still read and trimmed. Parallel stores of one image tolerate Windows' rename refusal (WinError 5) when the file is already there. Repeat open with the cache warm: dam build 4.7 -> 1.8 s, Heavy 06 4.3 -> 1.1 s; both packages identical to cold builds. Clear-cache also removes .slim files and images.
- FIXED 2026-12-12 (user: "look into performance to load faster ... in general"): first-time package builds spent their time encoding textures one at a time. Measured on a cold 117 residence_tier03_estate01 main part (headless _convert_rdm_to_glb): 17.6 s, of which rdm4 6.6 s and material patching 8.5 s. rdm4's own mesh work takes 0.02 s; the rest is it PNG-encoding its 33 `-t` diffuse textures in series. Patching decoded 53 normal/metal/dye maps in series.
  - rdm4_textures._encode_missing: textures not yet cached are encoded by one rdm4 run each, in parallel (up to 6), and attached as for a cached call. The real 33-texture output is byte-identical to a plain rdm4 run (images, textures, samplers, materials). rdm4: 6.6 s -> 2.9 s.
  - glb_materials._prefetch_textures: the material maps are decoded in parallel (up to 6 threads; Pillow releases the GIL) into the loader's per-file cache before the binding loop. Patching: 8.5 s -> 5.4 s.
  - The part as a whole: 17.6 s -> 11.1 s cold. With warm caches (a second part sharing textures) it takes 1.1 s. Converted parts were already cached on disk between sessions.
  - Tests: test_new_textures_are_encoded_one_per_run_with_the_same_bytes.
- FIXED 2026-12-12 (performance hunt, continued): merged package GLBs carried every part's full buffer, duplicate textures included. The image entries were already shared by content, but the bytes were not, so 1800 logistic_01_02 wrote a 1.2 GB package.glb (merge 2.3 s, then read back by the viewer). package_glb._append_part now copies each buffer view on its own, and a texture an earlier part carries points at that copy. Same package: 112 MB, the same 101 images and 529 textures; the viewer loads it in 0.6 s.
  - Measured, not changed: logging costs ~0.17 ms a line (~700 lines, ~0.1 s per package load). The trace file write after load is a plain file write.
  - Note: the converted-part disk cache key includes the mtimes of the conversion modules (CONVERSION_MODULES), so any edit to them makes the next open of every package reconvert. Today's log has 0 cache hits for that reason. Headless scripts whose game differs from the app's configured install run with the cache off ("archive fingerprint unavailable").
- FIXED 2026-12-12 (performance): debug_tools.log opened debug.log per line under LOCK; ~570 sampled worker-thread ticks of a cold 1800 package build were in log(). Lines now flush in batches (64 lines / 0.25 s, warnings and errors immediately, atexit flush).
- FIXED 2026-12-15 (perf, startup list): the first asset-list fill after a scan ran group_asset_paths' per-path caches (asset_group_key, _group_member_rank; 1800: 195,865 paths) cold on the UI thread while the asset-XML parse competed for the GIL: 12.8 s, then 2.8 s for the second fill. The filter worker now warms them before handing rows to the UI (log: "group keys warmed"). Measured at startup: first fill 3.8-4.2 s, second 2.6-2.9 s (contention with the background XML parse remains). With the app idle: cold fill 2.41 s -> warm 0.97 s (group_asset_paths 1.79 -> 0.37 s; clash_labels 0.22, _section_of 0.07-0.08, shared_variation_cfgs 0.07, _grouped_view 0.06). The result is the same function's, only cached earlier. Viewer open on the dam (238 MB package): GlbModel 4.2 s (walk 2.6, _add_primitive 2.2, skin_corner 1.1 over 189,777 corners, package rig 1.0), first draw ~1.3 s.
- DONE (2026-12-23, the part cache on disk is gone, see "Disk writes while viewing" in `assets-and-packages.md`, so an edit no longer makes packages convert cold; the module list now only dates static pictures. The times named here are from before the loading changes of 2026-12-22 and were not measured again), was OPEN (perf): any edit to anno_asset_browser.py or a CONVERSION_MODULES file restamps the part cache, so during development every package converts cold. Remaining viewer-open costs are spread out: vertex interleave 0.2 s, first shadow draw 0.2 s, texture upload 0.26 s, _fit / uv_bounds 0.15 / 0.13 s (dam).
- FIXED 2026-12-24 (user: "make the hippodrome and colosseum open faster"; both games):
  - The timelines of the people (`feedback_timeline.EngineTimeline`) went into the package as text, once for every node and every effect that carries them, and were read back twice: 200 of the 220 MB of the hippodrome's document, for 716 timelines. A package that the viewer opens in memory now holds their numbers, and `GlbModel` gets the timelines themselves (`KeptTimelines`, handed over by `_load_cfg_package_mesh`). A package written to a file holds them as before; each is written out once (`WrittenTimelines`).
  - Python's search for unused objects rests while an object opens (`quick_load.undisturbed`, counted over all threads): about 9 s of the hippodrome with its Explode view.
  - The asset list (assets.xml, once per session): the plain name of each tag is kept, and an asset's texts are read in one pass instead of five.
  - MEASURED (117, old and new code one after the other): hippodrome build and unpacking 52.1 to 25.8 s, package 1,813 to 1,603 MB, asset list 8.9 to 2.4 s. Coliseum (`coliseum.cfg`): 7.2 to 7.0 s, no real difference, only its first opening in a session gains by the asset list (8.4 to 2.7 s).
  - MEASURED: Coliseum with the sea battle and its crowd (`coliseum_naumachia.cfg`) 29.1 to 24.6 s, one run each.
  - CHECKED: all 44 parts of the opened model and of its Explode view are equal on all three, and so is the asset list of Anno 117. 80 objects of each game (74 whole models of 117, 71 of 1800, the audit's sample): placement, movement, lights, effects and the package byte for byte equal, old code against new. Tests: `test_kept_timelines`, `test_quick_load`. Full suite 3,042 OK.
  - The old code for the last two was the current app with these changes undone, not an older copy.
  - How anno-editor (Rust) opens quickly, from its source: a model's own parts are shown first and its props follow in the background, four at a time; each prop is built once and each texture is loaded once, at the size it needs; no package in between; many threads. No crowd was found in it. Showing the building first: next entry.
- BUILT 2026-12-24, THE BUILDING BEFORE ITS PEOPLE (user: "Build it"; both games): a package with at least 200 people (`first_stage.LEAST_LATER`, the viewer's choice, not a game rule) shows what stands still as soon as its parts are converted, props included. The whole package then takes its place through `view_state.swap`, with the camera and choices as they are by then; the people begin their loop when they are first seen.
  - Later come with the people: everything that moves, is carried or has a skeleton, lights, effects and sounds. The status line says "Its people are being added". If that fails, the building stays and the status line says so.
  - Placements keep their numbers: what is left out has no part, so nothing is renumbered. The first stage goes into no cache and no report. A scene, a view that is already open and an object without memory for both stages (`FirstStage.fits`) open in one go as before.
  - The loading waits until the building is drawn, and its wind stands still until the people are there: beside the loading the first picture took 16 s instead of 2.
  - BUG FIXED on the way: `GlbModel` kept the whole file and every number read from it until the loading ended, because its two walks call themselves and `quick_load` rests the search that would find them. coliseum_naumachia holds 3.2 instead of 4.5 GB after reading. Both stages share one copy of each texture.
  - MEASURED in the app from the click to the picture (117, one run each, the old code from a copy): hippodrome 67 s before; now the building after 30 s, all after 71 s. coliseum_naumachia 37 s before; now the building after 19 s, all after about 43 s. The 25.8 s of the entry before this one are building and unpacking only: working out the first picture and drawing it come on top.
  - The price: the whole comes 4 to 6 s later, the hippodrome's peak memory is 13.5 instead of 9.8 GB, and the window still stands still while the whole is first drawn (hippodrome about 8 s; it did before, behind the loading page).
  - 1800 has few objects with such a crowd: among the 70 scripts looked at the largest had 55 people. Tried there with the limit lowered (coastal_02_01: building 4.9 s, all 7.7 s).
  - CHECKED: the whole package is byte for byte the same with and without a first stage (coliseum_naumachia, coliseum, 1800 coastal_02_01); 80 objects of each game (74 and 71 whole models) equal, old code against old code with this change. Tried in the app: the same camera in both stages, a view turned meanwhile, a second stage made to fail, another object chosen meanwhile. Tests: `test_first_stage`. Full suite 3,142 OK.
  - Preparing the first picture was the longest step left: see "PREPARING THE FIRST PICTURE".
- FIXED 2026-12-24, PREPARING THE FIRST PICTURE (user: "speed up preparing the first picture"; both games). Results equal to the last bit:
  - Corner data (`gl_viewer._corner_rows`): filled column by column instead of corner by corner; a bone record that thousands of corners share is turned into bytes once. Plant wind the same way, a triangle at a time.
  - Camera (`posed_extent.py`, new): a person whose box, with the box of every joint in it, stays inside what the building and the others fill cannot change the picture and is not posed vertex by vertex. Who sticks out is.
  - Camera (`framing.py`): the points were measured twice, for the size and for the framing. `Outline.rim` keeps the few outermost ones, which give the same size; points that a nearer one outdoes on every side are dropped before sorting.
  - MEASURED, old and new code on the same model in one process: hippodrome 15 to 9.5 s (camera 7.1 to 4.6, corners 8.0 to 5.0). In the app, one run each, on a busy machine: preparing 11.3 to 6.7 s for the building and 20.0 to 11.2 for the whole; everything shown after 86.0 and 69.6 s.
  - CHECKED: camera and every buffer for the card equal on 158 objects (80 of 117, 78 of 1800, 88 of them moving), the hippodrome and coliseum_naumachia. Tests: `test_posed_extent`. A record needs four joints, which `GlbModel` always gives; a test model had one.
  - LEFT: reading the package (hippodrome about 8 s) is now as long as preparing it. What remains here is a million points handled one by one in Python.
- BUILT 2026-12-25, FASTER LOADING OF PEOPLE (user: "Build it", "do like a game does"; both games, each rule checked in its own files). How the games load: `docs/anno117/engine/data-loading-speed.md`, `docs/anno1800/engine/data-loading-speed.md`.
  - Shapes are read by whole columns (`columns.py`, `model_triangles.py`), a package for the viewer stays in its pieces and is not joined into one file (`package_parts.py`), and corners lie in one copy.
  - Clips are read by whole tracks (`rdm_animation.py`, both copies): 655 files of 117 and 340 of 1800 equal.
  - The walk through the people remembers its answers: 2.3 to 0.6 s, equal rows in 197 files. Lamps and effects are looked up once per kind of person (`actor_effects`, `actor_lamps`): 4.2 to 1.1 s over 70 files of 117, equal in 138 files. One reader is kept per game program.
  - Camera (`crowd_reach.py`): the length of its limbs tells how far a person can reach; only who could touch the edge of the picture is posed. Camera step of hippodrome_stage_2 1,398 to 856 ms alone. CHECKED on 45 buildings a game: the same numbers up to rounding (3e-16 of the size). The tables for posing on the card are made on the loading thread and handed over (`GlbModel.pose_tables_made`).
  - Corners: wind numbers are written only for materials with wind, and joints beyond four are looked for per block, not per corner. CHECKED: equal data for the card on 70 models of 117.
  - The game's big tables are read in the background once the list is there (`first_tables.py`), and ground pictures get no Blender-only maps while viewing.
  - BUGS FIXED on the way: a cloth got its places rounded and split along another edge (117 celtic_townhall); a clip that cannot be posed is told as before, though the posing now happens later (`MeshViewer._posed_extent`).
  - MEASURED in the app before the camera, corner, lamp and table steps (117 hippodrome_stage_2, 624 people): building after 5.0 s (15.1 at the start of this work), people after 13.9 s (27.7).
  - MEASURED in the app with every step in (2026-12-25, from the click): 117 hippodrome_stage_2 building 3.4 s, its 621 people 9.7 s, longest standstill 0.21 s (1.34 s before), 7.9 GB at most; the first run after a change of the shaders 4.8 and 12.3 s, because the driver builds them once. 117 coliseum_large_02 (917 people) 4.5 and 13.6 s, 0.29 s, 7.8 GB. 1800 heavy_06 2.1 s, its 36 people 4.1 s, 0.02 s, 5.3 GB. Between the last picture preparation and the people on the screen lie about 2 s: the view is set up a second time.
  - Tests: `test_crowd_reach`, `test_kept_answers`, `test_first_tables`, `test_first_picture`, `test_actor_lamps`, `test_rdm_animation`, `test_cloth_1800`.
- **FIRST LOAD IN RUST, PIECES 1 AND 2 (2026-12-25)** (`rust/files`, library `anno_files`; without it, or with another version, Python does the work as before)
  - Where the first load of a session goes, without a window: converting the parts takes only 0.3 to 0.5 s, a second load of the same model 0.05 to 0.15 s. The rest is work done once: the pass over assets.xml, the asset keys of the file list, 1800's .fx sources.
  - 1, assets.xml (`rust/files/src/assets.rs`, `asset_entries.py`): all cores look for the tags in one pass. It also says which of the tags that a table looks for are in an asset (`tags` of `feedback_state_*.StateTable`, `region_ambients.Regions`, `night_people.Table`), so an asset without any is not cut out for that table. A table that looks for a new tag must add it to its `tags`.
  - 2, the files of an asset (`names.rs`, `rust_names.py`, `group_asset_paths`): a whole list at once; the word lists stay in Python. The keys are kept in `_GROUP_KEYS`.
  - A letter, digit or space outside ASCII where a pattern would have to judge it, or a path with one: the library says so and Python does it.
  - Same answers as Python on the whole assets.xml of both games (117: 42,424 assets, 1800: 96,102), with all tables, and for all paths (430,836 and 441,372). None of them had to go back to Python.
  - Times, three rounds in turn, seconds: first load of 117 `aldermen_group_01` 3.4 to 4.1 before, 2.1 to 2.2 now; 1800 `museum_module_03_ground` 4.7 to 4.9 before, 2.5 to 3.0 now. Grouping all paths, one run: 117 3.2 to 1.4, 1800 5.4 to 1.5.
  - Tests: `test_asset_entries`, `test_rust_names`, and `cargo test -p anno_files --offline` in `rust`.
- **FIRST LOAD IN RUST, PIECES 3 AND 4 (2026-12-25)**
  - 3, assets.xml stays bytes (`asset_entries.Document`): only what is cut out becomes text. 1800's file has 289 million characters, two bytes each in Python; the text of the whole is made no more. What only a few assets say (sequence numbers, owner colour, wind, clock) comes from an `Excerpt` of them, 67,000 characters. Anno 117 (46 MB) still makes the whole text: its camera shakes, variants and owner colour look through all of it.
  - 4, the material blocks of 1800's 89 effects (`effects.rs`, `rust_effects.py`, `material_params._fx_materials_of`): preprocessor, words and parser on all cores. One run beside other programs: 0.59 s in Python, 0.05 s in Rust.
  - Same answers on the real files: all tables of the assets.xml pass of both games, the four answers from the excerpt against the whole text, and all materials and templates of the 89 effects. 600 made-up effects as well.
  - TIMES of the whole first load without a window, all pieces on or off by turns, three rounds beside other programs: 117 `aldermen_group_01` 3.5 to 3.6 s without, 2.0 to 2.1 s with Rust; 1800 `museum_module_03_ground` 5.1 to 5.3 s without, 1.8 to 1.9 s with. The second load (0.1 s) did not change.
  - Library version 4 installed after 403 of 403 test modules passed; two-game check 0 of 160 objects changed. Not opened in the app window yet.
  - NOT DONE, on purpose: reading and unpacking archives in Rust. In a profile of the first load of 117 `aldermen_group_01` all reading together was about 0.3 of 3.8 s, and unpacking was not among the costs. Both already run outside Python's lock.
  - Tests: `test_rust_effects`, `test_asset_entries`, `test_first_tables`.
- **TEXTURES AND PNG FILES IN RUST (2026-12-25)**
  - BC7 blocks (`rust/files`, library version 5, `rust_textures.py`): the same bytes as Pillow for 1,139 shipped textures of 117 and 7,345 of 1800, and for all block modes. 2.61 against 16.96 s and 3.59 against 16.18 s. 31 textures of 1800 have blocks of zeros only, which are reserved: opaque black, as in Pillow.
  - Pictures as PNG (`png.rs`, library version 6, `rust_png.py`): packed on all cores. 1,500 made-up pictures, 457 shipped textures of 117 and 1,508 of 1800 have the same pixels. 1.70 against 10.66 s and 2.46 against 11.66 s; the files are 319 instead of 426 MB and 464 instead of 601 MB.
  - An export is about 0.25 to 0.4 s faster. The previews of 117 did not change and one of 1800 gained a little: these parts were a small share of their time.
  - Reading fields of a .cfg (`cfg_text.py`) and comparing values (`package_glb._hashable`): 24,025 shipped .cfg files of both games, 7.6 million fields, no difference. `look_for` 2.67 to 1.24 s and merging 2.4 to 1.3 s of about 24 s for 150 buildings, measured in a profile; the clock on the wall was not conclusive beside other programs.
  - TRIED AND TAKEN BACK, no gain that could be measured: writing the log on one thread; looking at the exe only every 2 s.
  - Checked by the comparisons above, `cargo test` and the tests of these modules. No full suite of the Python program was run (user's rule since this day).

## Frame rate and animation speed

- **THE RENDERER IN RUST, FIRST PARTS (2026-12-25)** (`rust/render`, crate `anno_render`; for the program without Python, `rust/app`. The Python program does not use it)
  - Draws one model into the OpenGL context that is current. `versions.rs` the scene shader in its versions, `mesh.rs` corners and copies, `bones.rs` the matrices of the bones, `textures.rs` and `dds.rs` the shipped textures with all their sizes, `gather.rs` which parts and in which order, `light.rs` camera and light of a picture as settings, `usual.rs` the texture units and what a setting is when a material does not name it, `renderer.rs` the draws: solid parts, then blended ones from far to near, with a call before the first water.
  - The shader texts are in `rust/render/shaders`, the same as `gl_viewer` puts together. After a change of the shader in Python they have to be written anew: `test_rust_render` fails until then.
  - CHECKED with made-up models of 240 to 280 triangles in a window that is not shown, three kinds of light: every pixel equal to `gl_viewer`, for solid, cut out, blended, glass and decal materials, moving textures, moved ground, copies, and bones (up to 9 of a corner). Textures: every size and setting equal, DXT1, DXT5, ATI2 and a plain picture. Planted faults (a bone, a shift, further bones, the order, the sharpness) were all noticed.
  - The sun's shadow in one map (`sun.rs`, `sun_box.rs`, `matrix.rs`; `Renderer::cast`), as `gl_viewer` has it for the studio worlds: the map is drawn anew only when what it covers, the sun, the model, its pose or what is hidden changes, or after `moved`. Walls that lie next to each other are one draw. Its numbers come from the caller (`shadow_rules.py` reads them from the game). CHECKED like the rest, still and with bones, spiral and rows; eight planted faults noticed. NOT CHECKED: grass that casts none, wind, ripples and flying pieces in the shadow.
  - `rust/app` has drawn two real buildings with the solid pass (1800 `residence_tier05_01_lod0`, 117 `theatre_01_lod0`; report of the effects chat), without shadow and not compared with `gl_viewer`.
  - Materials from the .cfg (`looks.rs`): colour, main texture, holes, see-through, both sides, kind, normal map (gloss in alpha, glow by day in blue), metal map (metal in red, shade in alpha), gloss factor, highlights, mirrored sky, plant shade, glass, turned normals. `Looks` puts each texture on the card once and lists what it left out. CHECKED: the maps gave the effects chat the same pictures of three buildings as its own code before (its report); the shader still equals `gl_viewer`'s in `tests/test_rust_render.py`. NOT CHECKED in a picture: gloss factor, glow, plant shade, glass, turned normals; nothing against `gl_viewer` on a real building. The glow is read from the normal map in the shader (`versions.rs`, GLOW), where Python makes a picture of it first. MISSING: separate ambient maps (second texture places), glow at night, dye, opacity of terrain decals, edges of soft alpha. CLOSE: a plant without highlights gets a gloss of 0. OPEN: `gl_viewer` leaves out a normal map that is black all over, Rust does not look at that.
  - The sun shadow cut over the view (`Renderer::cast_parts`; `measure.rs` the distances and bounds measured on the card, `split.rs` the calculation, `sun_parts.rs` the map, `targets.rs`). Every number and the noise picture come from the game: `sun_parts::Cut::read` with `rust/files/src/shadow_parts.rs`; an instruction that an update moved is looked for in all code and has to be there once. CHECKED: settings and noise of both installed games equal Python's; 4,000 random views a game equal `shadow_partitions*.py` and `shadow_glide.py` (`tests/test_rust_split.py`); pictures equal in every pixel with made-up rules of both games, with and without see-through parts, a camera ahead and one that looks down, Anno 117's also with bones (`tests/test_rust_render.py`); 16 wrong numbers were each noticed by a picture, look_power only by the 4,000 views. NOT CHECKED: a real building, the glide in pictures, how long it takes. MISSING: each measure waits for the card (Python's `MOVES` uses the last one's numbers while a view moves). When something of it is NOT FOUND, `cast` draws one map.
  - Light into colours, once for the whole picture (`finish.rs`, shader `finish.frag`): the scene is drawn into half floats, each of 0, 2, 4 or 8 samples a pixel is tone mapped by the rule of its game and then averaged; Anno 1800's noise against steps of colour, its strength from posteffect_aa_bloom.fx (`rust/files/src/banding.rs`, 1/128 in the installed game). CHECKED: every pixel equals `gl_hdr` with `gl_antialias`' way of averaging, for studio, Anno 117 and Anno 1800 light with 0, 4 and 8 samples; four wrong values noticed. NOT CHECKED: a real building, time. MISSING: particles' glow (the shader has them, nothing gives them). FIXED on the way: `light::Model` had the numbers of the two games swapped (the shader's 1 is Anno 117); nothing used it yet, and a test now holds the names to the shaders.
  - What a game does with its finished light (`Finish::take` with `finish::Extras`; `grade.rs`, `bloom.rs`, `bloom_117.rs`, `bloom_1800.rs`, `sharpen.rs`; tests/test_rust_extras.py). Numbers from the installed games by `rust/files`: `color_table::read`, `bloom_117::read`, `bloom_1800::read`, `sharpen_117::read`. CHECKED: the numbers of every light document of both games (Anno 1800: 95 equal, 13 tables not shipped; Anno 117: 110 equal, 9 tables not shipped, 7 packed ones for portraits refused by both programs); 48 made-up pictures with and without each step, 0, 4 and 8 samples, equal Python in every pixel; four wrong numbers planted, each noticed. NOT CHECKED: a real building, time, the mark of water that stops the sharpening as the scene itself writes it, how the eye follows a moving picture. Anno 117's eye adaptation is `Finish::look` (`eye.rs`, numbers `eye_117::read`): it looks at 96 x 60 pixels and, while the picture moves, asks the card without waiting; for an hour of the day only, as in Python. INFERRED as there: that the game has it on. UNKNOWN: whether Anno 1800 takes the shipped .png where a document names colony03_lut_02.psd or fpp_south_america_01.psd; both programs leave the table out there.
  - In the program itself (2026-12-25, `rust/app/src/daylight.rs`, `picture.rs`, `shown.rs`): `--light <document> [part of the day, 0 to 1]` puts the building into its game's light, with colour table, bloom, sharpening and eye; without it the light is that of a studio. Edges are smooth, with as many samples as the card has up to 8, and the lines on the ground are those of `ground.rs`. CHECKED: celtic_townhall (Anno 117, amb_celtic_01) and cultural_02_main (Anno 1800, moderate_01_day_night) by day and at 0.95, one hidden picture each, no error; the town hall also through all shows, 0.67 ms a picture at 512 x 512. NOT CHECKED: those pictures against Python's. MISSING there: the plot of the building, the soft edge of particles (`Finish::copy_depth` is ready), their light at night. Added the same day: (1) the light of the building's own region (`rust/files/src/regions.rs`, `clock.rs`, `app/src/shelf.rs`); `--light` still goes before it. CHECKED: celtic_townhall, cultural_02_main and heavy_06 get the right one, two pictures byte for byte those with the light named. (2) The sun's shadow, also of pieces that move (`Shown::shine`). (3) A show whose pieces break draws the model once for each table; the later rounds draw only the blocks that show something in them (`rounds.rs`, `Moves::shown`): 1 to 8 of them instead of 86 to 218. CHECKED by counting on the card what the left-out blocks would have coloured: 0 points in 120 rounds on those three buildings. Two pictures of one second of a show cannot be compared: they differ from run to run also without any change. (4) A camera that is nowhere (a view without a way back) gets no shadow instead of ending the program. All shows of celtic_townhall and cultural_02_main ran without an error. NOT CHECKED: the shadow in the app against Python's.
  - The shade in corners (ambient occlusion) of both games: `rust/files/src/occlusion.rs`, `occlusion_117.rs`, `occlusion_1800.rs` (settings, numbers and turns from the exe and the shipped files), `gbuffer_117.rs` (which effects write normals), `rust/render/src/hlsl.rs` (respells each game's own ambient_ssao.fx for OpenGL), `corner_shade.rs` (the passes). CHECKED against Python, each game with its own data: 18 constants and 16 turns; the five shader steps, which differ only in spelling; who takes part for 119 effects of Anno 117 and 89 of Anno 1800; the finished shade in every pixel of 16 made-up views (640 x 404, 8 a game). All shows of celtic_townhall and cultural_02_main without an error. NOT CHECKED: a real building against Python's picture, how long it takes. MISSING: the parallel view, cutouts of the terrain, soft edges of plants (`u_edge_alpha`) and their wind; a piece that flies uses the middle it had at rest. The sun and mirrored models: both games' sun directions are those of Python, for models turned round in x. OPEN: Python turns lamps round with the model (`light_volumes._mirrored`) but not the sun; whether the sun comes from the right side is not proven for either game.
  - The switches of the menus Light and View: `rust/app/src/wishes.rs` (what the user chose, for all models), `saved.rs` (a picture of the window as a .png), `rust/render/src/plain.rs` (a picture without the game's light, with the grid behind it) and `Renderer::draw_wires`. In: in-game look or plain materials, each with its own light; game day; the studio worlds; smooth edges; ground grid; perspective; wireframe; saving a picture. Compared with Python's source line by line; seen as one picture of each switch on celtic_townhall and cultural_02_main, `--sees` in `check.rs`. NOT CHECKED: numbers against Python's picture; saving was never run. MISSING: game dawn, dusk and night, Light settings, depth blur and contact shadows, copying a picture, Anno 1800's shade in corners without perspective, water in the wireframe.
  - What is behind the model (`behind.rs`, `ground.rs`, `studio.rs`, `studio_worlds.rs`; tests/test_rust_behind.py): the light and the pictures of Blender's eight studio worlds with rotation, strength, opacity and blur, and the ground grid with the plot of the building. `Finish::end` takes the ground's `Floor`. CHECKED: 40 made-up views (all worlds, turned, faded, blurred, parallel and in perspective, plots, axes, 0 and 4 samples) equal Python in every pixel. NOT CHECKED: a real building, time. MISSING: the outlines of the plot are not read from the .ifo in Rust yet; a frame without a light buffer (wireframe) has no grid.
  - Anno 1800's own light (`rust/files/src/daylight_1800.rs`, given to the renderer with `Light::of`): the local document, the curves of the global one it names, the way of the sun, the day and night values, the sky pictures. The numbers of the sun's way and of the clock that `game_lighting.py` had typed (0.2, 0.6, 0.4, 1440, pi/20, pi/8, 1/12) are read from the exe now: 0x141e77d67, 0x141c71e3e, 0x141c71ebd, 0x141c71aab, 0x14f9a7a92. CHECKED: all 89 shipped local documents, each at its own hour and at 8 others: 594 lights equal (colours to 1e-15, directions to 7.3e-8, because the exe's numbers have 32 bits), 207 refused by both, because their global document or a number is not shipped. MISSING: EnvironmentRotation (Python leaves it out as well), bloom and cloud shadows, which ambient a building gets (region_ambients), the clock hours by name.
  - Anno 117's own light (`daylight_117.rs`, `atmosphere_117.rs`, same `Light::of`): the sun, moon, day and night of a document, and its sky worked out from the air with the passes of the shipped sky.fx, for any document and hour in about 21 ms. `app/sky_117.json` and `tools/bake_sky_117.py` are not needed by Rust. CHECKED against the 20 stored skies (5 places, 4 hours): with the assumptions of the Python tool the sun is equal to 1.1 %, the sky to 1.7 % (4.5 % and 3.7 % at two dawns); doubling all table sizes moves the sun by 0.03 % and the sky by at most 2 %. DIFFERENT from Python on purpose: the `Scale` of a document counts (cbAtmosphere fill), which makes the sky straight above up to 11 % brighter. INFERRED: cSkyStrength 1, MoonLight as the moon's strength. MISSING: the filtered reflection of the sky (three terms stand for it), clouds in it, bloom, eye adaptation. No building was seen in it yet.
  - A material names only what differs from `usual.rs`, except numbers of a game (how much glass reflects, ripples of cloth, where a decal fades): the renderer has none of those, they are 0 until the material brings them.
  - NOT CHECKED: a real building beside `gl_viewer`, the colour of the highlights (`u_spec_col`: a wrong one was not noticed in the made-up scene), the shader versions WATER, GROUND and STONE, BC7 textures, movement pictures, speed.
  - MISSING: rocks of the landscape (`@STONE_FUNCTIONS@` in the shader is filled by `terrain_stone_1800` from the game's shader), wind of plants (its numbers can be given as a `Stream`, nothing makes them), mesh levels of people and their places, exploded view and slicing, and all other passes: lamp shadows, occlusion, sky, water's copy and mirror, particles, bloom, tone map.
  - Tests: `cargo test -p anno_render --offline`, `test_rust_render` (for the pictures first `cargo build --release --offline -p anno_render --example beside_python`).
- **ALL BITS OF DEBRIS OF ONE KIND ARE DRAWN AT ONCE (2026-12-25)** (`gl_figures._paint_at_once`)
  - The matrices that Rust works out (`rust_debris.Stands`) go to the card as they are, 64 bits of debris a call. Before, each one had its own three calls. Archers and guns, each in a pose of its own, are drawn one by one as before.
  - The driver builds both programs (checked with a window that was not shown). Neither speed nor picture was checked in the program yet.
  - Test: `test_gl_figure_surface`.
- **THE SOLID PARTS ARE GATHERED ONCE, NOT FOR EVERY PICTURE (2026-12-25)** (`gl_viewer._looks_of_blocks`)
  - Factor, mode, texture and alpha limit of every part were looked up again for each picture. They are kept until the model, its blocks, the textures, what is hidden or the edge smoothing changes; each picture works out only the depth and order of the blended parts.
  - Measured without a window and without a graphics card, ms a picture: 117 `hippodrome` (846 parts, 14 of them blended) 0.54 to 0.02, `coliseum_large_02` (591, 6 blended) 0.37 to 0.01. Left in Python: 14 parts to sort are not worth a call to Rust.
  - Test: `test_frame_blocks`.
- **LAMPS OF A PICTURE IN RUST (2026-12-25)** (library version 10; `lamp_steps.py`, `rust/picture/src/lamps.rs`, `lamp_calls.rs`)
  - Place, colour and cone of all shining lamps are worked out once a picture, in one call. Before, the scene's cells, the smoke and (Anno 117) the glow in the air each did it again. A second call finds the two strongest lamps for all smokes together. `scene_markers` and `particle_lamps_117.strongest` stay the rule, and the way without the library.
  - Compared over 200 pictures without a window, no difference. Rows of the lamps, ms a picture: 117 `hippodrome` (169 lamps) 0.68 to 0.32, `coliseum_large_02` (186) 0.80 to 0.36; 1800 `heavy_06` (13) and `christmas_carousel` (10) 0.04 to 0.02. 60 made-up smoke places: 0.82 to 0.09 and 0.96 to 0.10. Not measured in the program.
  - Not moved: placing the lamps of what moves (`actor_lamps`, 0.15 to 0.3 ms) and switching them (`_faded_lights`, 0.1 to 0.4 ms). On the `hippodrome` the first picture of moving lamps takes 325 ms once in a run without a window; cause not looked into.
  - Tests: `test_lamp_steps`, `test_lamp_grid`, `test_particle_scene`.
- **EFFECTS OF A PICTURE AND ALL BONES AT ONCE IN RUST (2026-12-25)** (library version 9; `particle_steps.py`, `rust/picture/src/sprites.rs`, `sprite_calls.rs`; `pose_steps.Now.__iter__`, `Figures::bones`)
  - Which effects run, where they stand, their colour, their order and the rows for the card. `particle_playback.frame_draws` stays the rule. It still works out streams, effects that leave their particles behind, those whose owner the library does not know, lists made anew for every picture (dust, fire), and everything without the library.
  - Python and Rust compared over 240 pictures without a window (camera, night, wind, moved ground, moved and faded effects), the rows equal to the last bit, one run each: 117 `hippodrome` 311 of 319 effects 4.35 to 1.28 ms a picture, `coliseum_large_02` 367 of 367 3.67 to 1.00, `theatre_01` 1.04 to 0.33, `celtic_townhall` 0.65 to 0.26; 1800 `heavy_06` 27 of 30 0.50 to 0.17, `heavy_04` 0.14 to 0.07.
  - Opening the exploded view asked for the matrix of every bone by itself. On the 117 `hippodrome` the main thread spent about 0.35 s of the first stop on it. 38,620 bones without a window: 108 to about 50 ms, the same numbers. Not measured in the program yet.
  - Tests: `test_particle_steps`, `test_figure_steps`.
- **LAMP GRID IN RUST, NO WAIT FOR THE CARD IN `make_current`, THE NAMES' SHADER IN GOOD TIME (2026-12-25)** (library version 8; `lamp_grid.py`, `rust/picture/src/lamp_cells.rs`; `gl_viewer.make_current`, `gl_name_tags.py`)
  - The cells that list the lamps near a point, 126 lamps: 2.40 to 0.14 ms while they fly, 6.91 to 0.22 ms at rest. Without the library Python works them out as before.
  - `wglMakeCurrent` also waits for the card when the context is current already. 117 `hippodrome` whole, old and new by turns in one window: 9.5 to 10.5 ms a picture to 0.01 ms. The picture itself stays at about 33 ms, for there the card is the limit (90 % busy); the main thread is free for 8 ms of it. Taken apart it was only 0.3 ms.
  - The first name built its shader in the middle of the opening. It is begun with the first picture now. That did not take away the stop at the start of the opening (788 ms before, 802 ms after): see the bones above.
  - Tests: `test_lamp_grid`, `test_gl_programs`.
- **MESH LEVELS OF PEOPLE AND SEARCHES THROUGH ALL TRIANGLES IN RUST (2026-12-25)** (library version 7; `crowd_levels_117.Rows`, `rust/picture/src/people_levels.rs`; `triangle_census.py`, `census.rs`). Without the library Python does both as before.
  - Which mesh each person of Anno 117 is drawn with is asked once for all: 448 people 3.19 to 0.013 ms, in every picture while the camera moves. `Chooser.level` stays the rule. 117 only.
  - The model check that runs beside the pictures after loading: 500,000 triangles 1,758 to 5.7 ms. With its rests (a quarter of the time) it held one thread for some seconds after a large building was there, and the pictures waited for the interpreter meanwhile.
  - The front side and the open middle of a building (`front_side.py`, `open_middle.py`) went through all triangles beside the pictures, for a long time on a large building. A mesh goes to the library as it is now (`compiled_mesh.py`, `mesh.rs`, `from_above.rs`, `steps_down.rs`). 117 `coliseum_large_02`, 2,031,467 triangles: 10,600 to 57 ms and 4,480 to 36 ms, the census 1,886 to 19 ms; `celtic_townhall` 1,205 to 5, 351 to 1.1 and 299 to 1.7 ms; 1800 `heavy_06` 807 to 3.8, 111 to 0.7 and 78 to 1.0 ms. Same maps, rooms and counts; the steps differ in the last digit.
  - Fires and smoke of a building that is put together looked their number up in a list of all things for every effect; it is kept now (`exploded_motion._places`).
  - Tests: `test_crowd_levels.ManyTests`, `test_triangle_census.CompiledTests`, `test_passing_triangles` (made-up people and meshes, the same answers with and without the library).
- **OWNERS OF EFFECTS AND LAMPS IN RUST (2026-12-25)** (`owner_steps.py`, `rust/picture/src/owners.rs`; library version 6): whether an effect or a lamp is there, how far its owner has walked, swung or grown, is asked once for all of a picture; `actor_effects.seen_at` stays the rule, and does it for those with springs, alignment, switches or a motion with a gate, and without the library.
  - Compared over 500 moments each, with a moving camera, a day and a night: 117 `hippodrome` 319 effects and 94 moving lamps, 4.43 to 0.56 ms a picture, largest difference 1.1e-14; 1800 `christmas_carousel` 9 lamps 0.18 to 0.01 ms; 117 `theatre_01`, `celtic_townhall` and 1800 `heavy_06` the same answers, no time to gain.
  - Tests: `test_owner_steps` (made-up owners by the rules of each game).
- **SHARED CORNERS (2026-12-25)** (`gl_corners.py`, `rust/picture/src/corners.rs`; without the library every corner names itself, as before): the vertex buffer keeps every corner, and an index list names the first corner that is equal in every buffer, so the card works it out once for the triangles that meet there. Draws are `glDrawElements*`; a command of `gl_bundles` has 5 numbers (corners, instances, first in the list, 0, first instance).
  - The numbers of the exploded view divide the list again (`Corners.divide`); cloth that moves lets its corners name themselves (`Corners.loosen`).
  - 117 `hippodrome`: 5,577,009 corners, 2,052,493 different, about 2.43 million worked out with a memory of 32. Finding them 32 ms while loading, dividing them 23 ms.
  - Old and new by turns in one window, clock stopped, card time: `hippodrome` 43.7 to 26.7 ms whole, 32.1 to 19.0 ms taken apart. A picture while playing: `hippodrome` whole 41-44 to 33 ms, taken apart 31 to 31.5 ms (Python is the limit there); `coliseum_large_02` 27 to 22-24 ms and 23 to 18 ms; 1800 `heavy_06` as before (6.7 and about 10 ms). At most 1 pixel differs, as between two old pictures.
  - Moving cloth, after some seconds of wind: 117 `temple_epona` 0 pixels differ whole and apart; 1800 `man_of_war_vasco_01` 7 pixels by at most 3 of 255, as many as between two pictures drawn the same way.
  - Not covered: drivers without `glDrawElementsInstancedBaseInstance`.
  - Tests: `test_gl_corners`.
- **PEOPLE AND THINGS OF A PICTURE IN RUST (2026-12-25)** (`rust/picture`, library `anno_picture` version 5, `figure_steps.py`; without it `pose_steps.py` does the work as before). Installed 2026-12-25; full test suite and two-game check passed.
  - Taken over: one skeleton that nothing carries, with or without a timeline; the things on its bones with their gates (script, layers, fade, colour, day and night); things by themselves that turn, swing or are driven about by the clock; the matrix of a single joint or thing, which lamps and effects ask for.
  - Left with Python: springs, alignment, switches, motion with a gate, sizes in a chain, figures of several parts, and a package whose main object the camera sizes (`_object_size`).
  - The card's tables are the same numbers (largest difference 0, 900 pictures with camera, night and holding): 117 `theatre_01` all 83 units, 0.29 to 0.02 ms a picture; 1800 `heavy_06` all 40 units, 0.19 to 0.01 ms. A joint 33.7 to 5.4 us and 24.8 to 3.5 us, at most 3e-5 apart in 117. All without a window.
  - 117 `hippodrome`: 1,222 of 1,239 units in Rust, 6.3 to 0.85 ms a picture; `coliseum_large_02` 2.70 to 0.53 ms. The tables are the same but for the start moment noted for places nobody sees (540 on the Hippodrome); joints at most 1.1e-4 apart.
  - Two rules that only the comparison showed: a mesh that cannot be half shown stops asking its gates at the first shut one, so the later ones stand still; and somebody who fades while a thing of his is put away does not go straight on.
  - Tests: `test_figure_steps` (made-up people, motions and gates by the rules of each game; skipped without the library).
- **PARTICLES AS ROWS OF A TABLE (2026-12-25)** (`gl_particle_rows.py`; streams and heat haze too): what a draw needs goes to the card once for a picture and each draw names its row (`glBindBufferRange`), where about 20 uniforms were compared and sent before. The shaders are the same: `source` puts the block in place of the declarations.
  - Same bytes in both attachments before and after, 960x600 without a visible window: 117 `theatre_01` at night, 1800 `heavy_06` (3 streams) and `heavy_04`, the first two also with every effect made to leave a trail. Not in that check: shadows on particles, the waves of a blast, the thin layer.
  - Drawing them, one run each beside other programs: 2.72 to 1.78 ms, 1.16 to 0.73 ms, 0.37 to 0.31 ms. What is left is mostly `particle_playback.frame_draws` in Python, about 16 us for each draw.
  - What no picture changes of a batch (`particle_playback._drawn_materials`) and of what stands around its emitter (`particle_scene.Scene.around`) is kept on the emitter, and an emitter that only bends the scene is worked out once for a picture, not twice. `frame_draws` without a window, three rounds beside other programs: 117 `theatre_01` 0.97 to 0.80 ms, 1800 `heavy_06` 0.33 to 0.32 ms. Every field of 12,960, 5,120 and 1,032 batches (`heavy_04`) as before, but for the fades of day and night, which go by the real clock.
  - Tests: `test_particle_rows` (the driver tells where it reads each value).
- BUG FIXED - fans stayed loud on the 117 Garden Temple while nobody touched it: water materials redrew the whole scene 20 times a second for as long as the model was open, even on a hidden tab or a minimised window. The viewer now only polls (every 0.5 s) while hidden, and water ripples stop after 20 s without mouse/key input over the viewer and restart on the next mouse move (mesh_viewer HIDDEN_POLL_MS / WATER_IDLE_SECONDS, _note_input, _viewer_visible). Clips the user plays keep playing while visible. Tests: tests/test_viewer_idle_loop.py (4).
- FIXED (perf: animation lag): per-frame bone pose of animated packages ran in Python on the Tk thread, 23.8 ms per frame for a 19-resident package (83% in rdm_skin.mat_mul). Unrolled mat_mul, cached still-part bind pose, written-out sample_track slerp: 2.4 ms, same poses within 4.4e-16. Test: tests/test_skin_fast_paths.py. Audit of every 1800 sequence: tools/audits/audit_sequences.py.
- FIXED (perf: gl_viewer.set_bones): the bone palette texture was reallocated with glTexImage2D (and its filters reset) on every animation frame; it is now allocated once per size and refilled with glTexSubImage2D. Real GL context, 826 bones (1024x4 RGBA32F): 0.90 -> 0.71 ms per upload, readback matches every bone, no GL errors. Test: tests/test_bone_texture_upload.py.
- FIXED (perf: animation tick pacing): mesh_viewer waited a full 33 ms after each tick's work, so 20 ms of pose+render ran at 16.5 fps. Ticks now aim at a fixed frame grid (_next_tick_delay; Windows rounds Tk timers to ~15.6 ms, which the grid absorbs), with a 4 ms minimum gap so input still runs. Real Tk timers: 30.7 fps with 5-20 ms of work. Test: tests/test_animation_tick_pacing.py.
- FIXED (perf: 100+ fps target): animation ticks run on an 8 ms grid (ANIM_FRAME_MS; since 2026-12-24 the screen's own rate, `screen_pace.py`) and the viewer raises Windows timer resolution to 1 ms once (timeBeginPeriod; Tk after() was capped near 64 fps by the ~15.6 ms timer step). Real Tk timers with the viewer's own code: 125 fps at 2-4 ms of work per frame, 121 at 6 ms, 99 at 8 ms, 82 at 10 ms. Water ripples stay at 50 ms (fan-noise fix). Engine reference: IslandEditor-Old has no frame cap (Present every frame, vsync 0/1); its viewer perf gate passes at >= 100 fps.
- MEASURED (perf: heavy_06 with effects, real MeshViewer, RTX 4090, 1280x800): 35 fps (26.6 ms tick, particles 25.2 ms, all Python) -> 60 fps after instanced sprites (particles 13.0 ms) -> 125 fps, the 8 ms tick-grid cap, after GPU particle sampling (tick 2.27 ms, particles 0.83 ms, meshes 0.54, pose 0.15, bones 0.12; GPU wait 0.00 ms).
- FIXED 2026-12-12 (performance hunt, round 3):
  - The standard glTF normal and ORM maps, which only exports read (the viewer uses the Anno maps), were built one after another in the material loop: ~100 ms per 1024 px normal and ~80 ms per ORM. glb_materials._prefetch_textures now builds them in parallel into their existing memo, keyed by the same bytes. The output GLB is byte-identical with and without (same doc and binary sha1, 138 images). 117 residence_tier03_estate01 main part, cold: 11.1 s -> 6.2 s (17.6 s before this hunt).
  - Asset list rebuild (UI thread, every filter change; 117: 178,490 rows). Under cProfile it took 7.3 s. asset_group_key and _group_member_rank are pure in the path and now lru_cached; the folder dropdown expands each distinct folder once instead of once per file. Profiled: 2.3 s; wall time without the profiler: 0.86 s.
- FIXED 2026-12-24 (user: "did you googled for performances for all our features to make it high rewresh rate? and no lags or low fps?"): what each frame did on the main thread in the exploded view while the pieces float. Measured with real windows at 3836x2016 (RTX 4090, Python 3.14); the table is at the end of this entry. Nothing of it is a game rule; both games go the same way.
  - The cloth is stepped by an interpreter of its own on another core (`cloth_worker.py`, `InterpreterPoolExecutor`; an older Python and cloths with ropes step it in the viewer as before). It took 6 to 8 ms of the museum's frame. The corners are the same numbers, one picture later; a picture never waits (tests/test_cloth_worker.py).
  - `Explosion.stands` counts like `version` but not what only hangs in the air. The names, their lines and the cut edges are laid out again only when that changes; before, every frame.
  - The texture with the pieces' moves is kept, and only the rows of the floating ones are written (`gl_exploded._Rows`). Cut edges that turn are worked out per story, not per point.
  - The sizes of the sun shadow's parts are measured again after 0.1 s while the view stands and only floating pieces move, and while the parts' borders glide they are read back a frame later (`gl_readback`) instead of waiting for the card.
  - Depth passes draw all shared meshes of a group in one call (`gl_bundles.py`, glMultiDrawArraysIndirect, OpenGL 4.3; else one by one).
  - At night the cells that list the lamps near a point have half a metre to spare while the lamps are carried, so they are not made anew in each frame.
  - Turning with the mouse waited 16 ms per picture, which is 60 a second at best; it now follows the grid of the animations, and that grid is the screen's own rate (`screen_pace.py`; it was 8 ms, 125 a second).
  - Checked: museum and theatre closed, and the theatre open and standing still, are pixel for pixel the same as before (old methods against new; single draws against bundled ones).
  - Not done: a context without error checks (KHR_no_error) saves the driver little here and would hide errors the viewer looks for. The Khronos wiki could not be read (it blocks programs).
  - Shadows of Anno 117 (`gl_least_alpha.py`): all 91 materials of the theatre may have holes, so each was drawn alone with its own picture, 697 draws for the sun shadow. The card now looks through each texture once, in all its sizes (a compute shader; without OpenGL 4.3 nothing changes). One whose smallest alpha passes the test everywhere is drawn like a solid wall, together with all the others: 217 draws, 30 groups instead of 87. The picture is pixel for pixel the same, closed and open. The rule is the same for both games; it reads the textures and assumes nothing about them.
  - People were posed twice in each picture while the exploded view moved the camera: their size depends on where it stands, so the pose just made did not count (`MeshViewer._posed_for`). In the theatre about 5 ms a frame, taken from profiled runs, which count too high.
  - Fitting the camera to the pieces (`exploded_tool._seen`, `distance_for`, `off_middle`) is written out: half the time, the same numbers.
  - TRACE SLOW FRAMES now gives the answer itself. Its report begins with whether Python, the graphics card or a wait is the limit, the dearest pass, how much time goes outside the picture, and hitches; when other programs took over 20 % of the processor it says to measure again (`processor_load.py`). By turns a frame is watched by the profiler, drawn plain, or timed pass by pass with the card's own clock and the number of draws (`frame_passes.py`). It found the three faults above within one run each.
  - THE MATERIAL TABLE (`gl_material_table.py`, `GLMeshRenderer._draw_tabled`): the settings and texture handles of all materials stand in one buffer on the card, and the solid parts are drawn from it in 2 or 3 calls a pass (theatre: 260 before), in the ambient shading pass and in the main picture. One place says what a setting is: `_set_material` runs once into a `Noted`, and the shader is the scene's own text with those uniforms turned into look-ups.
    - Drawn one by one as before: glass, water, ground, stone, scrolling textures, walls cut into stories, and everything on a card or driver without ARB_bindless_texture, NV_gpu_shader5 (needed because neighbouring pixels of one call read different textures) or OpenGL 4.6. The log then says "no material table" with the reason.
    - Checked against single draws: theatre_01 (117) closed and open pixel for pixel the same; cultural_02_main (1800) closed 1 pixel of 8 million off by 2 of 255.
  - What the games' own benchmarks say on the same computer (2026-12-24 for 117, 2026-11-07 for 1800; 4K; a whole city, so not a comparison with one building): Anno 117 105 fps on average with DLSS Quality, the card was the limit in 19 % of the frames and the processor waited 0.3 ms a frame for it; Anno 1800 172 fps.

    Frames a second at 3836x2016, table on against off, the same minute (exploded view "Layers", 100 %):

    | building | closed | opening | floating | turning |
    |---|---|---|---|---|
    | theatre_01 (117) | 71 / 51 | 45 / 40 | 50 / 41 | 59 / 51 |
    | cultural_02_main (1800) | 112 / 100 | 69 / 54 | 89 / 67 | 94 / 70 |

- FIXED 2026-12-25, "TEARING" (user: "i see tear screen.  v sync we need it"; tested on both screens as asked, 159.975 and 59.997 Hz, RTX 4090, Windows 11). A look of the viewer, no game rule; both games go the same way.
  - No picture was torn: 0 of about 9,000 recorded with desktop duplication. They were uneven: a picture needed 7 to 10 ms, a refresh is 6.25 ms, so pictures stayed 1, 2, 1, 2 refreshes. Half of them stayed longer or shorter than most.
  - `screen_pace.py`: all pictures stay as many refreshes as the slower ones need, and each is handed over while Windows waits for it. `screen_refresh.py`: when that is, from the line the screen draws at the moment (D3DKMTGetScanLine, right within 11 us) and the exact rates of all screens (QueryDisplayConfig). Windows' own figure (DwmGetCompositionTimingInfo) was 3.35 instead of 6.25 ms at times.
  - `screen_beat.py`: Windows dozes when no picture comes for a refresh, and then takes the next one now at once and now a refresh later. A window of one pixel gets a new picture for every refresh from a thread of its own while something moves (Direct3D 11, 0.2 s once per start). Handing over at fixed moments without it: 0 % uneven in a small window, 30 % at 3700x1980.
  - The switch: Light > "V-sync, every picture equally long", on by default. Off, or without Direct3D, the driver shows them as they come.
    Seen in a window on no screen (D6, 2026-12-28, `food_bakery` of Anno 117 turning, 3840 x 2008, screen of 160 Hz), the switch pressed twice, seconds without other events: on 160.0 pictures a second, each refresh one
    picture (1x320 in 2 s); off 180 to 182, longest 6 to 23 ms; on again 160.0. The switch is called "V-sync" now and there is one of it. NOT seen: the change on a real screen, one of another rate.
  - MEASURED in the real viewer at 3776x1836, turning, share of pictures that stay longer or shorter than most:

    | screen, model | before | now | pictures a second |
    |---|---|---|---|
    | 160 Hz, residence_tier05_01 (1800) | 51 % | 0 % of 265 | 122 before, 53 now |
    | 60 Hz, residence_tier03_01 (117) | 50 % | 0 % of 296 | 60 and 60 |

  - FASTER, same day: Python began a picture only when the card had drawn the one before. Now they work side by side where that gives more pictures (`Pace.ahead`): Python waits for the picture before the last one asked for, so it is never more than one ahead. `card_clock.py` tells by the card's own clock when a picture was done. Quick pictures are still made one after the other, they are newest then. "Age": from the beginning of a picture until it was on the glass. Old and new by turns in one program, near 4K:

    | screen, model, movement | a second before | now | age before | now |
    |---|---|---|---|---|
    | 160 Hz, heavy_06 (1800), turning | 53 | 78 | 23 ms | 21 ms |
    | 160 Hz, heavy_06 (1800), playing | 71 and 79 | 79 | 20 ms | 20 ms |
    | 160 Hz, residence_tier05_01 (1800), turning | 80 | 80 | 20 ms | 20 ms |
    | 160 Hz, coliseum_large_02 (117), playing | 16 to 17 | 19 to 21 | 65 to 70 ms | 67 ms |
    | 160 Hz, coliseum_large_02 (117), turning | 14 | 19 to 20 | 75 ms | 73 ms |
    | 60 Hz, coliseum_large_02 (117), turning | 14 | 19 | 79 ms | 77 ms |
    | 60 Hz, residence_tier05_01, turning and two assemblies | 56 to 60 | 55 to 60 | 26 ms | 26 ms |

  - FIXED with it: the turntable stood still for good when anything drew a single picture in between (`_schedule_drag_render`; the fault came with the even pictures).
  - LEFT: the Coliseum's pictures are 16 to 66 % uneven, before and now: they take 46 to 55 ms and are shown when they are ready. Very light pictures, one a refresh, are uneven in 3 to 4 % of the cases. The first half second of a movement is uneven while the time is learned. Measured on this computer only.
  - Tests: `test_screen_pace`, `test_card_clock`, `test_screen_refresh`, `test_screen_beat`, `test_viewer_idle_loop`, `test_frame_passes`.

- MEASURED 2026-12-27, 18:43 to 18:48 (Rust, v0.0.12 with the packed shadow draws, 160 Hz screen, Hippodrome by day, camera turning 8 degrees a second with
  `--turns 8`; the program's own clock, nothing else looked at the screen). Pictures a second, and how many refreshes they stayed:

    | window | V-sync off | on, the driver waits | our own, "every picture equally long" |
    |---|---|---|---|
    | maximized, 3840x1914 | 37 to 47, 3 or 4 refreshes | 36 to 46, 3 or 4 | 28 to 39 (once 16 to 20); 5x53 6x6 4x4, at best 4x74 5x3 3x3 |
    | whole screen, old way, 3840x2160 | 39 to 46 | 40 to 47 | 21 to 39 |
    | whole screen, free row, 3840x2159 | 40 to 47 | 40 to 43 (then the window was closed) | not measured |

  - **So our own way was slower here and not more even, and it is taken out** (`rust/app/src/pace/`, last hand-in of the renderer chat): the switch is now off or on, and on is what
    both games do (Present gets 0 or 1 and nobody waits beside it). It waited in the program before it handed a picture over, so program and card no longer
    worked side by side, and its number of refreshes jumped between 1, 4, 5 and 7. It had been good for pictures of 7 to 10 ms (the table of 2026-12-25 under "TEARING", Python).
  - **"Pauses up to a second, 56 % uneven over the whole screen" (the measurement of 16:33 the same day) came from desktop duplication** (`anno_screen.exe`) and not from the program. Do
    not measure the whole screen with it.
  - What makes the turning camera stutter is the speed: a picture takes 21 to 25 ms, between 3 and 4 refreshes of 6.25 ms. Under 18.75 ms all would stay 3, under 12.5 ms 2.
  - NOT measured: the 60 Hz screen; `anno_screen` in a normal window with the driver's wait; the new version; light things of 6 to 12 ms (theatre_01), where the driver's
    wait may give 1, 2, 1, 2 refreshes. If those are seen as uneven: let the DRIVER hold each picture for n refreshes (`wglSwapIntervalEXT(n)`) and measure that against interval 1, with and without
    the window of one pixel that kept Windows awake (`beat.rs`, in the source of v0.0.14).
- ADDED 2026-12-26 (Rust, `rust/app/src/pace/`; taken out again on 2026-12-27, see "MEASURED 2026-12-27, 18:43 to 18:48"): the even picture pace of the Python viewer (screen_pace, screen_refresh, screen_beat, card_clock). Every picture stays the same number of screen refreshes. Measured once each on the 160 Hz screen, Theatre of Anno 117 opened in Layers and turning, 6 s, with `anno_screen.exe`: pictures that did not stay one refresh 4.5 % before and 3.1 % after, the longest 4 refreshes before and 3 after. One run each, so the difference is not certain. Not measured: a show, a large building, the second screen.

## Speed (2026-12-20, twenty-fifth pass)

- 2026-12-21, coliseum_naumachia (117): 71 s to 35 s (build 26.8, read back 8.5), peak memory 13.6 to 9.8 GB, package 3.0 to 2.5 GB.
  - mesh_viewer._build_package_rig: the parent map and the skin holders are made once for the document, not once for each of 919 skins (rdm_skin.parents_of).
  - glb_materials `standard_maps`: a package only the viewer reads carries no glTF normal and ORM maps; Export and Blender still get them.
  - glb_io.join_glb_pieces: the package buffer is copied once instead of three times.
  - Checked old against new on 117 residence_tier02_estate05 and 1800 institution_advanced_colony01_01: every GlbModel field equal except the label and two texture numbers. Such a comparison must remove app/ from sys.path AFTER importing audit_common, which puts it back.
  - DONE 2026-12-22 (see "PNG COPIES ONLY ON EXPORT"): 1.4 GB of PNG copies next to 1.0 GB of shipped DDS, encoded and decoded again for the viewer.
- 2026-12-21, logs written every frame: "particles drawing" was logged on each frame without a particle, and the motion warnings on each pose. Both now log a change once. Files the game hides are INFO, not a warning: 1,312 lines, each opening two files, for one opening of institution_advanced_colony01_01. Tests: tests/test_repeated_logs.py.
- RUN-TIME PERFORMANCE DECODED 2026-12-21, each game in its own exe (analysed copies), checked by a second reader. Corrected claims only:
  - 117 poses on the GPU (shipped animation.fx: two keys per bone, blend, parent chain, one shared bone buffer); the CPU sends 32 bytes per skeleton and 16 per bone and clip (0x142526970). NOT FOUND: a lower animation rate by distance.
  - 117 drops an entity when distance^2 * zoom^2 * (1 + 0.1 * hash(position)) > ObjectViewDistance^2 (box distance; 375/425/450/525/600), or below MinimumObjectSizeInPixels (16/15/14/13/12); 0x14234f580. zoom = tan(fov/2) / tan(0.375). Whole tree nodes first (0x142350280). UNKNOWN: whether a dropped figure also saves its pose.
  - 117 Coliseum and Hippodrome, all parts: 'How the Coliseum and the Hippodrome are handled' in `docs/anno117/engine/data-loading-speed.md`.
  - 117 visible work runs in jobs of 120 to 500 (0x1425d6483); new GPU objects get 7 ms per frame (0x1422ab0f6); only changed instances are uploaded (model_data_updater.fx). An area out of view pauses its groups but keeps the units (0x143c32feb).
  - 1800 poses most models from a table per mesh and clip, one entry each 0.1 s, blending two ready matrices; RenderPropertyFlags bit 26 selects the live path (312 of 1,814 animated CFGs). Only models that passed culling are posed, in min(12, n / 50 + 1) jobs; the vertex shader skins.
  - 1800 draws one instanced call per material, mesh LOD and submesh (16 bytes per instance); culls by octree on one thread, then in jobs of 300; parts below 12/12/10/8/6 pixels are dropped, fading from 1.3 times that size.
  - Both: people have their own clip distance (50-60 at High, 100-110 at the top level) and count factors 0.3/0.6/1/1.2/1.5; shadow casters are culled per cascade on the GPU. The 1800 spread comes from a memory address, so it cannot be reproduced. NOT FOUND in 1800: occlusion culling.
  - MEASURED in our viewer (900x600 window): coliseum_naumachia 370 ms a frame, 290 of them posing 919 skeletons (29,363 joints) in Python, 79 drawing 400 blocks; coast_sea_shells 25 ms; institution_advanced_colony01_01 14.5 ms. (These figures count the upload of the bones as drawing.) A benchmark must set viewer._posed_key, or render() poses a second time.
- 2026-12-22, POSES ON THE GRAPHICS CARD: `gl_pose.py` (shader pass into the bone texture) and `pose_tables.py` (keys, skeletons, per frame each part's clips, moments, shares and placement), after 117's animation.fx. The rules (live, baked, cross-fade, carriers, sizes, fades) are still rdm_skin's, for both games; `CompositeRig.sample` stays as the fallback and as the reference of the tests. For Anno 1800 the place is the viewer's choice: that game poses on the CPU, partly from a 0.1 s table.
  - coliseum_naumachia: 370 to 65 ms a frame (posing 290 to 15), 3 to 15 fps, RTX 4090.
  - Checked: bones of 116 random objects of both games and of the Coliseum equal to 6e-6; pictures and shadow maps of 3 objects, at most 4 pixels off by more than 8 of 255. Tests: tests/test_gpu_poses.py.
  - Found by review, fixed: the pass left no mesh bound, so the sun shadow map came out empty. A comparison of bones cannot see that: compare pictures too.
- 2026-12-22, DRAWING SENDS ONLY CHANGES: `gl_material_states.py` writes down the uniforms and textures a material sets the first time and later sends only the differences to the block drawn before (picture, sun shadow, water depth, Anno 1800's ambient occlusion). A setting that changes with time must stay outside `_set_material`; whatever else a material depends on belongs in the stamp of `_begin_blocks` or calls `_forget_materials`.
  - MEASURED before: coliseum_naumachia 81,398 GL calls a frame, 61,946 of them setting what was already set; the card itself needed 4 ms.
  - MEASURED drawing, old and new run at the same time: coast_sea_shells 14.4 to 4.4 ms, residence_tier02_estate05 10.0 to 5.3, institution_advanced_colony01_01 13.4 to 8.0, bathhouse (1800) 10.8 to 4.3. Coliseum after the change: not measured yet (needs 10-12 GB free).
  - Checked: 84 frames of 8 objects of both games, old file against new file: 80 identical, 4 of forum_fountain_01 off by 1 of 255 in at most 3 pixels. A second reader compared the state of a simulated card at every draw of 60 random scenes: no difference. Not in the 8 objects: glass, splat ground. Tests: tests/test_material_states.py.
- 2026-12-24, TRACE SLOW FRAMES: View > Inspect > Trace slow frames (`app/frame_trace.py`, off by default). While it is on, Python's profiler watches every frame; switched off it writes `slow_frames.txt` into the log folder: which functions cost the most, for all and for the slow frames, and the worst frames one by one. Its milliseconds are too high, and it sees the work of the loading threads too.
- 2026-12-25, FIND WHAT SLOWS IT DOWN: View > Inspect > Find what slows it down (`app/bottleneck.py`). It takes about 25 s while the model plays or turns, and shows and saves `bottleneck.txt` (and `.json`, for comparing) in the log folder.
  - It watches four seconds as they are: which threads work, where Python is, how busy the card is and which pictures came late and why (`thread_watch.py`, `card_load.py`, `hitches.py`). Then it leaves one thing out at a time (people, shadows, effects, cloth, edges, pixels), in random order and three rounds, and measures the gain (`what_if.py`).
  - The card's time is its work alone now, also in "Trace slow frames": the card gets empty work first and draws the whole picture in one go (`card_busy.py`). Before, the time held the waits for Python too, and the card was blamed wrongly.
  - Python's time is counted in processor cycles of its thread. Waits hidden within calls of the driver had looked like Python's own work.
  - Tests: `test_bottleneck`, `test_frame_passes`, `test_frame_trace`, `test_inspect_menu`.
- 2026-12-25, A STOP WHEN MANY THINGS FIRST COME APART: the version of the scene shader that takes its materials from a table (`gl_material_table`) was built in the middle of a picture. The driver makes it beside the drawing now (`gl_programs.py`, `gl_viewer._version_made`), and until it is done the parts are drawn one by one, as they are where there is no table.
  - With a text that the driver had never seen, without a window, three rounds: 596 to 659 ms at once; now 5 to 6 ms to begin and 79 to 96 ms to take it. What is left is nearly all one wait inside the driver when the program is first used; not solved. Not measured in the app window yet.
  - A driver without `GL_KHR_parallel_shader_compile` builds it at once, as before. The other versions (stone, water, lamp shadows) still are built at once: without them there is no other way to draw the same picture.
  - Tests: `test_gl_programs`.
- 2026-12-25, TIMES OVER THE PICTURE: View > Inspect > Times over the picture (`app/speed_line.py`, off by default, carried on to the next model's view). A line at the upper right, new every half second: pictures a second, how long each stays, Python's work for one (all of its main thread, up to 0.7 ms of it may be the exact wait for the screen's moment), the card's share by Windows' count, and what each Rust part took on all threads.
  - Every Rust part counts by itself: `guarded` in `rust/bridge` adds up the time of its calls while `anno_spent(true)` is set (`spent.rs`). A new part has it as soon as it goes through `guarded`; a library that was built before 2026-12-25, 18:00, is not in the line until it is built again.
  - It is left out of saved and copied pictures and of the tiles on the start screen (`speed_line.without`).
  - Cost, 117 `theatre_01`, three rounds on and off by turns: 79.3 against 79.9 pictures a second.
  - The bottleneck finder tells two more things. Python works 2 ms longer for a while: what the pictures come later is what less work for Python would win (`what_if.slower`; the idea is that of the profiler Coz). And how far the movement and the screen are apart from picture to picture (`hitches.unevenness`; PresentMon calls it animation error).
  - Tests: `test_speed_line`, `test_bottleneck`.
- 2026-12-25, FREEZES OF THE COLISEUM (coliseum_large_02, 917 people): the search for unused memory after loading runs when a picture has just been shown and what it kept is set aside after a long search (`quick_load.py`); the shared meshes are walked through once for all materials, not once for each (`shared_geometry.places_by_material`, 1.1 s before); the lamps get their pieces beside the drawing (`Explosion.place`). The stop of 317 ms that was left was the ropes of the cloth, see the next entry.
- 2026-12-25, PEOPLE WHO WALK, AND ONE LOOK AT EACH MESH (coliseum_large_02, 930 figures, 3836 x 2156):
  - WORKED OUT IN STEPS (`pose_steps.py`): each person about every 0.1 s, as in both games, who only goes straight on up to 0.4 s; the card fills in the pictures between (`gl_pose.py`). Python 11.2 to 2.8 ms a picture. Of 450,660 bones compared with the exact ones 322 were off by 0.01 to 0.05, none by more. Exact in every picture as before: turns too sharp for a straight way, springs, colour gates, sizes that follow the camera. The limits (TURN, WAY, RUSH, LONG_STEP) are the viewer's own. Tests: tests/test_pose_steps.py.
  - SIMPLER MESHES FROM A DISTANCE, Anno 117 only (`gl_place_levels.py`, rule in `crowd_levels_117.py`): one level per person, by the ball around that person; while it plays an eighth of the people is asked in each picture (the viewer's own share). The draw lists stay, only their counts change (`gl_bundles.Following`): to make them anew for each change cost more than it saved. As opened 1.59 to 0.35 million triangles of people, the card 26.4 to 20.8 ms by the finder; 0.08 % of the pixels differ by more than 24 of 255. NOT DONE: Anno 1800, whose rule for people who walk is not decoded.
  - OPEN MODEL: `_draw_tabled` compared a pair that is made anew at every question, so its draw lists were made anew in every picture (1.4 times a picture, now 0.1).
  - NO LIST OF ALL TRIANGLES ANY MORE: the ropes of the cloth wrote out all 2 million in the first picture and kept them (173 ms, now 3, and a stop of the search for unused memory), and so did the check after loading. That one now looks at each mesh once and rests three quarters of the time (`triangle_census.py`); the answers are the same on three buildings.
  - CLICKS: the line about slopes, the triangles that are meant and the sharpness of the texture no longer go through every triangle of a part one by one. Open 10 to 67 ms (up to 452 before), closed 44 to 120 and one of 244 (up to 660).
  - ALL 40 ENTRIES OF THE SHOW MENU, by day, 2.6 s each: Coliseum 20 to 32 pictures a second, longest stop 214 ms; heavy_06 (1800) 41 to 82 but for "Rebuilt from its ruin" with 31.
  - LEFT: stops of 0.1 to 0.5 s in the first seconds after E is pressed; lamp and sun shadows, smooth edges and darker corners cost the card most; nights, the other stages and slicing are not measured since.
- 2026-12-24, DEPTH AND SHADOW PASSES DRAW WALLS TOGETHER, found with that trace: `depth_groups.py` puts solid walls with the same settings behind one setting and neighbours in the buffer into one draw. Before, two passes of a frame shared one memory of settings and cleared each other's, so 512 materials were set up anew in every frame of the Theatre (117).
  - MEASURED in full screen (3836 x 2156), old and new in turn: theatre_01 closed 27 to 44 ms before and 20 to 21 after, open 32 to 35 and 24 to 27; heavy_gold open 15 to 21 and 13 to 16.
  - Checked: theatre_01, heavy_gold and town_hall, closed and open, old against new: every pixel the same. Tests: tests/test_depth_groups.py.
- 2026-12-24, ALSO FROM THE TRACE: the lamps' grid had to be made anew in every frame while the exploded view moves; its cells are twice as large then (`lamp_grid.MOVING`, any grid gives the same light). The particle tables of dust and fire are worked out beside the drawing (`Rdp.make_ready`; 48 of the 77 ms of the worst landing), and so are the triangles of each piece (`dust_colour`).
- 2026-12-24, SMOOTHER, MOST OF ALL WITH THE EXPLODED VIEW AND AT NIGHT:
  - Masked walls are drawn together like the solid ones (one scene: 259 settings to 84). The water's depth is shared, solid depth is copied and not drawn again.
  - `gl_uniforms.Sent` sends only the values that changed; effects and particles bind only what changed.
  - The night's eye adaptation reads its value back without waiting for the card (`gl_readback.py`). kontor_04 (117): 31 ms by night, 30 by day.
  - `quick_load.Rest` keeps Python's memory clean-up out of the moments when something moves. Finding the parts is faster (`model_parts._crosses`, `_far`; `small_things.joined`), only pieces that moved are sent (`gl_exploded.PieceMoves._moved`), and the search no longer slows the picture down.
  - The debris is prepared early. Dust colours are worked out with rests, and only from the triangles looked at (`dust_colour.Some`).
  - Tests: `test_gl_uniforms`, `test_gl_readback`, `test_quick_load`, `test_exploded_view`. NOT DONE: night pictures old against new after the light has settled, and the longest pauses measured on a quiet machine.
- 2026-12-22, PICTURES GO TO THE CARD AS SHIPPED: loading spent most of its unpacking time on PNG copies of textures whose original DDS is what the card gets. `shipped_picture.ShippedPicture` now stands in for them: size and DDS at once, pixels only when asked for, never kept. Bone records are read in ranges (`shared_geometry.corner_skins`) instead of corner by corner.
  - MEASURED before (coliseum_naumachia, 117): build 25 to 29 s, unpacking 8.8 to 9.5 s (picture statistics 4.0 to 4.4, waiting for PNG decoding 2.5, geometry the rest), viewer 10.0 to 10.4 s. So the geometry was NOT the slow part, unlike first reported.
  - MEASURED after, final code: unpacking coast_sea_shells (117) 1.55 to 0.53 s, institution_advanced_colony01_01 (1800) 1.06 to 0.36 s; 2,040 tests pass.
  - MEASURED after: Coliseum unpacking 4.7 s (before the review fixes, on a busier machine; the final code is not timed on it, memory ran out). Its mesh steps old against new in one process: 4.0 to 3.5 s, same results.
  - FIXED on the way: Pillow blackens texels of alpha 0 when it resizes RGBA, so a matt normal map (gloss 0) passed for a black one and lost its bumps: coast_sea_shells material 13 (117), institution_advanced_colony01_01 material 6 (1800). Colour and alpha are now measured apart, for occlusion maps and foreign metal maps too.
  - SWEPT: the small shipped level decides "not black" for 3,409 of 3,456 top-size normal maps (1800) and 6,883 of 6,951 (117), none wrong; the rest are measured in full.
  - Checked: 24 pictures of one object a game, old code (with the matt-map fix) against new: all identical. Review found a load that failed on a damaged PNG, a cache that counted too little, a wrong header length for files with extra bytes, and missing tests: all fixed, 13 deliberate faults caught by the tests.
  - DONE (see "PNG COPIES ONLY ON EXPORT"): the build is now the longest part. About 80 thread-seconds of the Coliseum's go into decoding textures, mostly to write PNG copies that only Blender and other programs need.
- 2026-12-22, PNG COPIES ONLY ON EXPORT: a preview package holds each texture as the DDS the game ships (`image/vnd-ms.dds`), with no PNG beside it. A PNG is made only for a texture the card does not take unchanged (uncompressed, sides that are no multiple of 4, not a DDS) and for the day glow taken from the normal map. Every build with a folder (Export, Blender, disk render, compare) makes PNG copies as before.
  - Code: `AssetBrowser._load_material_texture` / `_preview_texture` for previews, `_load_material_texture_png` / `_diffuse_png` for exports; `shipped_picture.goes_as_shipped` decides. Removed: `embed_dds`, `dds_loader`, `dds_payloads`, `extras.annoRdaDdsView`. `PngCache.fetch` lets parts built at the same time share one read; both texture caches are emptied when the archives change.
  - MEASURED: coast_sea_shells (117) build 6.9 to 4.2 s, model in memory 457 to 233 MB; institution_advanced_colony01_01 (1800) build 24.5 to 17.7 s, mostly the asset index, which varies from run to run. coliseum_naumachia not measured: too little free memory.
  - CHECKED: the exported GLB of both scenes is byte-identical to the old code's (347 and 147 MB); 24 preview pictures are identical (12 per game). An old copy of app/ used for such a comparison needs `sky_117.json` and `studio_pictures` too, or its lighting differs.
  - FORMATS: one in six `_0.dds` files of both games (10,104): every format that goes as shipped is readable by Pillow. BC1 to BC3 sRGB (DXGI 72, 75, 78), which Pillow cannot read, were not found.
  - Review found and fixed: textures kept after an archive change, an unreadable texture read again for every part, parallel parts reading the same file, and the app not starting without Pillow. LEFT: a texture that needs a PNG is read twice.
  - TESTS: `test_shipped_picture`, `test_dds_mips`; 12 deliberate faults all caught. Full suite 2,048 tests OK.
- MEASURED (Processing 08, 1800, before): build 21 s and viewer open 47 s in the user's log. Profiled: the open spent 181 of 187 profiled seconds in `shader_sources.effect_path_for_basename`, which scanned all ~441k archive entries per call, 1,378 calls per open (the back-face rule added in the twenty-fourth pass made it worse; the gloss and switch checks already called it). The build spent ~60 s in `_asset_movement_values`: six movement fields, each rescanning all 96,086 assets.xml blocks with a tempered regex (2.8 M searches).
- FIXED: `shader_sources._name_index` builds {file name: first path} once per installed index (first match wins as before), and `back_face_turn` answers are cached per effect. `_movement_assets` splits assets.xml once for all fields and `_section_value_reader` reads each `<prop>` section up to its `</prop>`. CHECKED equal: all 12 movement tables (6 fields x 2 games) match the old regex exactly (1800 96,086 assets, 117 42,423); the six tables now take ~2 s instead of ~60 s.
- MEASURED (after, same machine, no profiler): Processing 08 open 1.0 s (was 47 s); build ~15 s for the first package of a session (63 s wall clock minus a 48 s memory pause), 5.1 s for the next.
- CHECKED, not a bug: the package is 321 MB, but its images are already shared at merge: 39 distinct images, 199 MB, no duplicates. The three prop atlases (`prop_atlas_4k_diff/norm/metal`) are shipped 4096x4096 and kept full size on purpose (sharpness). The 168 MB per prop in the convert log is each prop's own GLB before the merge removes the copies.
- PROVEN (texture loader, Anno1800.exe): `ZFE::vfunc14` 0x141db9090 checks the "DDS " magic, maps FourCC DXT1/DXT3/DXT5/BC4U/BC5U and the DX10 DXGI list to engine formats (table 0x1451ec120 / jump table 0x141db99d8) and passes the block stream on unchanged; nothing is decoded on the CPU. `sub_141dba550` is the quality step: it skips at most one top mip level (data pointer past mip 0, width/height/depth halved, mip count - 1), only when a loader flag is set ((loader+0xcc & 5) == 1 plus a descriptor bit). `ZFE::vfunc16` 0x141d67d10 creates the GPU texture with `rd3d::CCommandContext12::CreateTexture` using the file's own mip count (desc +0x24 & 0x3ff) and copies the shipped levels in (`sub_141d3fbf0`); only a file without mips gets a full chain, generated on the GPU (flag 0x1000).
- PROVEN (Anno117.exe): `sub_1424729e0` reads DDS the same way; width, height and depth are shifted right by a loader skip (loader+0x54) and the mip count is the file's minus that skip. `sub_1422591d0` is a separate CPU RGBA image path, not the model texture loader.
- CHECKED (viewer vs engine, Processing 08): 25 of 39 package images carry their shipped DDS (24 BC7, 1 BC1) and go to the GPU compressed with the file's mips, as the engine does. The other 14 are glTF copies for Blender (Z-rebuilt normal, packed ORM) and 3 small glow masks; the viewer binds the Anno originals instead, so no big texture is decoded for the GPU.
- FIXED: 3 of those BC7 files ship a short chain (7-8 of 13 levels). The viewer marked them "not mipmapped" and sampled only the 4096 level at every distance (shimmer, slow when zoomed out). Now, like `CreateTexture` with the file's mip count, they keep their mips and GL_TEXTURE_MAX_LEVEL ends the chain at the last shipped level. Tests: `test_dds_mips.test_short_shipped_chain_keeps_its_mips`; `test_texture_detail` now expects the engine rule.
- SWEPT (whole app, static, 7 readers + 7 skeptics): 37 findings, 26 confirmed. FIXED here, each checked by an independent reviewer for unchanged results (6/6 none found): `assets.xml` read once per game for both the SequenceIDs table (now per game) and the movement split (`_assets_xml_pass`), `properties.xml`/`templates.xml` kept per session; an animation frame is posed once (`_pose_key`: clock, night, camera angles, lighting) instead of twice for dynamic-motion packages; child CFG text read once per package walk; each decal GLB built once per key (the merge kept only one); image SHA-1 once per part and the in-memory package encoded once (`glb_io.join_glb_chunks`, add-on copy synced); file list filter: folders expanded once per distinct parent, archive glob once per archive name, and `_populate` reuses the worker's grouping for the same rows.
- MEASURED after: Processing 08 build 13.1 s first / 4.2 s next (was ~15 / 5.1), open 1.1 s, package unchanged at 321 MB.
- FIXED (material schema): `_fx_tokenize` is a regex scanner (the old per-character loop kept as `_fx_tokenize_chars`, tested equal), and `_fx_preprocess` strips comments and joins lines once per file per schema load (`prepared`). CHECKED identical: schema fingerprint cb43d3bbebe4b24e and preprocess/token fingerprint cb53dc85b0ac3bed before and after, saved schemas byte-equal (89 effects, 22 materials). MEASURED without the profiler: the schema was never 15 s (profiler overhead on the character loop); 0.9 s -> 0.6 s.
- MEASURED (first package of a session, real time): exe shader keywords 1.6 s, material schema 0.95 s, sequence table 0.8 s, movement tables 0.04 s, then Processing 08 build 8.3 s of which part conversion 5.8 s, node collection 0.7 s. Part conversion is the remaining first-build cost (texture share fixed below).
- FIXED (user report: clicking a part flickers and the view "fights back"): two causes. (1) The selection summary went into `action_hint`, a label with `wraplength`: a long summary wrapped to two lines, the bar grew, the 3D view shrank and was resized and redrawn, and the next click's text changed it again. Now `one_line_label.OneLineLabel` keeps it one line (cut with an ellipsis to the same width, newlines collapsed, full text in the tooltip); checked in Tk: height 19 px for long, short and wide text. (2) `_drag` turned the camera on every motion event from the first pixel and `_release` compared against the last motion point, so a click whose hand moved a pixel or two turned the view and also selected. Now nothing turns until the pointer leaves `CLICK_SLOP` (the 4 px `_release` already used) of the press point, and only a press that never dragged selects. (3) Found by review: a second click within the double-click time went only to `<Double-Button-1>`, which called `reset()`, so clicking a part twice (select, then deselect) threw the camera back to the default framing and lost the second click. Now the double-click runs `_press` like any click; Reset is the button. (4) FIXED: the top-bar status chip mirrored the selection text and its width followed the text, shifting the Out chip and game selector. It is now a `OneLineLabel` in `follow_width()` mode: it fills the bar's free space, asks for one character of width, cuts its text to its own width less padding (re-cut on every resize and on View > Larger text), full text in `cget`/`["text"]` and the tooltip; the 88-character cut is gone. MEASURED at 1100 and 2000 px: Out chip and game selector x unchanged across short and long texts, bar height 38 px. Tests: `test_click_stability` (8). Full suite 1,759 OK.
- FIXED (first-package texture conversion, `glb_materials`): measured by a per-thread timeline, the glTF-only copies (normal with Z rebuilt, ORM, glow mask) cost the first build about 5.6 s; the critical path was one large normal map (DDS decode, PNG save, then the glTF normal 1.6 s) with ~20 threads waiting on it. Changes: (1) the memo key's SHA-1 of the input PNG is remembered per bytes object (`_bytes_digest`; was ~6 s thread time per build, the second build too); (2) each input map is decoded once and shared (`_decoded_rgba`), seeded with the picture the PNG was just saved from (`remember_decoded`, in `_decode_material_texture_png`; 20/20 seeded maps equal their decoded PNG across 4 packages in 1800 and 117); (3) the normal Z rebuild goes through a table of all 65,536 (R, G) pairs built by the same ImageMath expression (`_normal_z_table`; 4096 map 0.68 s -> 0.07 s, identical on every pair). CHECKED: Processing 08 whole GLB SHA-256 39dff93623f8 before and after (321 MB). MEASURED first build 10.0 s -> 7.2-8.7 s (run to run); second build 4.4 s. Review fixes: the new caches clear with the browser's (`clear_derived_caches` on game switch and asset-cache clear), a decoded map over half the cache is not kept (an 8192 map would flush the rest), RGBA seeds are not copied, and the derived-map key now names the game (pre-existing: the ORM floor and glow threshold are per-game shader constants). Remaining first-build time is mesh conversion on 12 threads sharing the interpreter lock, not textures. Full suite 1,765 OK.
- FIXED (first-package part conversion): a serial profile showed the "mesh" time was byte copying and hashing, not geometry (Python mesh work < 0.5 s). (1) `patch_glb_document` appended every texture into one growing bytearray (1.4 s for 156 appends on Processing 08); now the pieces are padded and joined once. (2) `PartStore._intern` hashed every view of every part whole (437 views, ~1.2 GB of SHA-1); now a payload is grouped by length and a hash of its first and last `SAMPLE` bytes and matched by whole-bytes equality (copied to bytes first: memoryview == bytes compares item by item at ~0.5 GB/s), compared outside the lock; a group past `MAX_SCAN` switches to full hashes (review: 200 equal-ended 4 MiB payloads 1.27 s quadratic -> 0.44 s, full hashing 0.34 s). (3) the merge's `_image_key` hashes each interned image object once (`_MergedPackage.digest_by_id`). CHECKED identical whole-GLB SHA-256 in A/B runs: Processing 08 (39dff93623f8), Heavy 02 (81b0f1cfdeb9), 117 mosaic ground (2ec3fc9bb31b). MEASURED Processing 08 first build: 10.0 s at the start of this pass -> 4.7-5.5 s; second build 4.4 s -> 1.8 s; serial build 12.2 s -> 8.7 s. Left: PNG encoding of the embedded textures (3.4 s across threads, already compress level 1). Full suite 1,769 OK.
- TESTS: new `test_lookup_speed` (section reader against the old regex, name index). Full suite 1,751 OK (after the sweep and schema fixes).
- 2026-12-25, SHOW EFFECTS ON THE BIG MONUMENTS:
  - WHO GOES STRAIGHT ON OR NEVER MOVES (`pose_steps.py`): each step may be twice as long as the last, up to 2 s, while the camera rests (`LONGEST_STEP`, `RESTS`); when it moves, those whose size follows it are looked at soon. What a clip swings and the card cannot hang on its bone keeps short steps (`Unit.swings`). Measured playing, 4K, main screen: coliseum_large_02 9.4 to 7.0 ms a picture for the people, hippodrome 19.8 to 13.4.
  - NOT ALL AT ONCE (`_shorten`): when the camera moves again, who had long steps gets a short one. All of them were then due in the same picture, and together again after each step: pairs of pictures of 110 to 144 ms every 0.6 s in the first "Blown up" on coliseum_large_02 (found with every stack of the main thread, 4 ms apart). They are now spread over 0.1 to 0.4 s.
  - SUN SHADOWS WITHOUT WAITING FOR THE CARD (`gl_shadow_partitions.MOVES`): while the view moves a little, the boxes measured one or two pictures ago are used, drawn on by how they moved (`AHEAD`) and 1 % wider (`SLACK`). Checked against the exact boxes in 386 pictures of coliseum_large_02 (storm and swallowed, with and without film camera): none too small; without `SLACK` 1 to 19 % were, by 1.7 m of 712 at most.
  - `gl_exploded._texels` made the rows of all small things (people too) again for every storey, though only the first draws them. Now storeys after the first hold the cut walls alone and the small things are written column by column. Made-up data of the size of the hippodrome (7 storeys, 1,747 things): 4.1 to 0.4 ms a picture, with all people thrown 8.6 to 1.2; of the coliseum 2.6 to 0.8. 150 random cases: what draws is the same.
  - `pose_tables.some` went through the carriers of the whole package for each figure (`rdm_skin.carriers_of` now), `pose_steps._rows` through all that fades (`opacity_of_part`, `opacity_behind`).
  - Who has no timeline (stands and plays one clip) gets steps of up to 0.4 s while that clip runs with the clock (`pose_steps.evenly`); it was 0.1 s for all of them.
  - Profile of coliseum_large_02, 4K, effects playing, 22 pictures a second: about 7,800 `_look_ahead` a second whatever the picture rate; people cost the most by far.
  - A figure whose clip begins again was worked out picture by picture until its next step, about 0.1 s of every 2 to 3 s: with 1,220 figures some 100 at any time. The step now ends where the clip begins again and the next one starts there (`PoseSteps._up_to_the_jump`); it is taken only if the way there is straight. Test with made-up people, 5 s: 36 single poses to 0.
- **TAKING A MODEL APART IN RUST (2026-12-25)** (`rust/crowd`, library `anno_crowd` version 10; without it, or with another version, Python does the work as before)
  - What is joined corner to corner (`joined.rs`, `joined_triangles.of`).
  - What `story_cuts` and `model_parts` ask about all triangles of a part (`faces.rs`, `triangle_faces.py`).
  - The boxes of what each kind of joints and weights moves (`boxes.rs`, `joined_triangles.boxes`).
  - Which small things are one (`woven.rs`, `small_things.joined`) and what people stand on (`ground.rs`, `standing_on.under`).
  - What the pieces are called after: the surface of each material and what shows of it (`names.rs`, `named_surface.of`). The surface of strips, the cut edges, the texture areas and the points for the names' lines are questions to `faces.rs` too.
  - Rust only looks at the triangles; the rules and their numbers stay in Python. The vertices are read where the model has them. Finer cloth has no mesh: its corners are kept as 32-bit floats, as the card has them, and go over as they are. A place with more digits, or that is no number, is left to Python.
  - With the library `model_parts.split` no longer writes out all triangles, and none of the steps after it does.
  - CHECKED against the Python of before on the same loaded models, 7 of 117 and 7 of 1800: the same pieces, numbers, stories and small things.
  - MEASURED, all of `model_parts.split` (other programs were running): 117 `forum_01` 2.4 to 0.45 s, `theatre_01` 1.30 to 0.37, `celtic_townhall` 1.39 to 0.34 to 0.60, `siege_workshop_01` 0.90 to 0.32 to 0.55, `tavern_01` 0.77 to 0.31, `residence_tier03_01` 0.14 to 0.03; 1800 `heavy_06` 0.27 to 0.11, `airship_hangar` 0.58 to 0.17 to 0.48.
  - The later steps were CHECKED the same way on 14 buildings: the same numbers for the card, names, points and cut edges; texture areas within 1e-12 (`hypot` became a square root).
  - Things of the same size can swap their numbers where a building has cloth (`siege_workshop_01`), because its corners are rounded now.
  - MEASURED, all steps together and the memory they add, before and after the last four steps (other programs were running): `forum_01` 1.18 s and 222 MB to 0.54 s and 27 MB; `coliseum_large_02` (2 million triangles) 3.52 s and 190 MB to 2.21 s and 46 MB.
  - A mesh that is placed many times has its boxes put together once for each joint (`_Posed._measured`), not again for each figure: `split` of `coliseum_large_02` 1.60 to 1.15 s (six runs of each in turn), others as before.
  - Not measured yet: the Hippodrome, `parts_worker`, the longest picture while E works.
  - Where each piece, chunk and small thing is in a picture, for the card (`rows.rs`, `piece_rows.py`): one call writes the textures of all drawings. Python wrote each of them from the beginning, also the turns and chunks that all of them have. `gl_exploded._texels` says what the rows mean and writes them without the library.
  - CHECKED bit for bit in every twelfth of a second of all effects without shots, 2 buildings of 117 and 2 of 1800: 13,943 pictures, none different.
  - MEASURED for one picture of "Blown up", middle and worst, Python to Rust: 117 `theatre_01` 1.7 (3.2) to 0.19 (0.9) ms, `fashion_mirrors` 3.5 (6.7) to 0.38 (0.9); 1800 `airship_hangar` 3.0 (5.7) to 0.13 (1.6), `residence_tier05_01` 7.1 (9.7) to 0.52 (1.3).
  - The motion of the exploded view as a whole (`motion.rs`, `floors.rs`, `turning.rs`; `moving_pieces.MovingPieces`): opening and closing, the floors that rise and fall, what bursts off them and hangs in the air, what is pulled, pushed, lifted, peeled or hidden. The state stays in Rust and one call moves all of it for a picture; the lists are fetched only when somebody asks. The rows for the card are written straight from that state.
  - What the user does follows `exploded_motion.Explosion` as before: for a command the state comes back to Python and goes over again with the next picture. An effect of the Show menu runs in Rust too, see below.
  - CHECKED with random commands in both side by side, 2 buildings of 1800 and 3 of 117, 43,200 pictures: the greatest difference is 2e-16, `version` and `stands` count alike.
  - MEASURED for one step while something moves, middle and 99 of 100, Python to Rust: 1800 `residence_tier05_01` 0.14 (0.72) to 0.013 (0.16) ms, 117 `fashion_mirrors` 0.21 (1.19) to 0.021 (0.27); its rows 0.04 ms.
  - The names beside the exploded view (`labels.rs`, `columns.rs`, `outline.rs`, `seen_box.rs`; `label_places.LabelPlaces`): where the parts are in the picture, the side, order and height of each name, lines that must not cross, the gliding, and where each line touches. What can have a name is told when that changes, a picture is one call. The looks of the theme are asked for once a picture, not once a name.
  - Parts that are equally large to six digits are now named in the order of their numbers; before, the last digit decided.
  - CHECKED, 2 buildings of each game, 8,400 pictures with a turning camera, cuts, parts alone and pulls: every name on the same pixel. MEASURED, middle and 99 of 100, Python to Rust: 1800 `residence_tier05_01` 0.96 (4.8) to 0.09 (0.59) ms, 117 theatre 1.25 (3.0) to 0.07 (0.65) ms.
  - What hangs on a building and swings during an effect (`sway.rs`; `swaying.Swaying`), one call a picture. The ways of the closed model under an effect are no longer worked out anew for each picture, they never change.
  - CHECKED through all effects of the Show menu, 1800 `residence_tier05_01` and 117 theatre, 27,007 pictures: greatest difference 1.3e-14. MEASURED for the whole step, middle and 99 of 100: 0.35 (0.74) to 0.20 (0.50) ms and 0.47 (1.17) to 0.25 (0.80) ms.
  - The step of the open view during an effect (`flying.rs`, `breaking.rs`, `effect_calls.rs`; `moving_pieces.MovingPieces`): the pieces on their way, what is in chunks, collisions, who rides on a chunk, pushed people and crates, lamps, people who stay behind in the air. The ways come from `anno_effects`; Python makes one call a picture and is not called back.
  - On the way home, pieces of the same height and weight start in the order of their numbers, and their chunks with them. Before, the chunks took their time from `way_home.py`, which breaks such ties otherwise: 13 of 116 pieces of 1800 `residence_tier05_02` started at another moment than their chunks.
  - CHECKED through all effects, with the times of `home.rs` on both sides, 1800 `residence_tier05_02` and `food_01`, 117 `theatre_01` and `roman_residence_ruin_01`: greatest difference 4.3e-14. On the first three the rows for the card are bit for bit those that Python writes from the same state. NOT CHECKED: a film of collisions from the card (a made-up one was used), and nothing was seen on the screen.
  - MEASURED for that step, middle and 99 of 100, all in Python to all in Rust: `residence_tier05_02` 0.27 (0.70) to 0.04 (0.12) ms, 117 theatre 0.23 (0.96) to 0.04 (0.11) ms. The version before this one was in Rust in part already.
  - The numbers of the hologram build-ups (`hologram.rs`) are for `rust/app`; the Python program does not use them.
  - Cutting a model into its pieces as plain Rust, for `rust/app` (`rust/crowd/src/cutting`, begins in `split.rs`): parts, pieces, strips, stories, floors, small things, ground, people in a crowd. It is `model_parts.split` with `story_cuts`, `strips`, `small_things`, `spectators` and the parts of `exploded_layers` that these use. The Python program does not call it.
  - CHECKED against Python with every joint at rest: 40 random buildings of each game without crowds and 40 with people strewn all over them (19 of these 80 got a crowd on several pieces), 117 `theatre_01` and `forum_01`: the same number for every triangle, the same boxes, cuts, spots, things and ground. NOT in it: things that joints have moved; the caller gives the triangles where they are, and says who is a crowd and where each of them stands.
  - MEASURED there, Python (with its library) to Rust: 1800 `residence_tier05_02` 30 to 4 ms, 117 `theatre_01` with people about 140 to 31 ms, `forum_01` 194 to 67 ms.
  - Breaking and collisions as plain Rust, for `rust/app`: `rust/effects/src` `breaks.rs` (which pieces break), `cells.rs` (into which chunks), `stone.rs` (what a game's walls stand), `collisions.rs` (the bodies and their hits), `rigid_bodies.rs` and `.glsl` (what the card is told; the calls of OpenGL are not in it), `ruins.rs` (where all chunks, whole falling pieces and who stands on them are in a picture, the way home included); `rust/crowd/src/drawings.rs` (the drawings and small things for `rows::Shown`). They are `shards.py`, `collisions.py` and the parts of `rigid_bodies.py` that need no card. The Python program does not call them.
  - CHECKED against Python, all 29 shows each, with made-up films of the card: 1800 `residence_tier05_02`, `food_01` and 2 random residences, 117 `theatre_01`, `roman_residence_ruin_01` and 4 random residences: the same chunks, bodies, hits and, at 8 to 12 seconds of each show, the same places to 6e-9. The text of the compute shader is the same. DIFFERENT only where the last digit chooses: of pieces of the same size Rust takes the first number; a chunk that stands upright may tip the other way; a film may have one picture or one key more. In "Shelled from far away" of 4 buildings some pieces begin up to 0.05 s earlier or a little faster: the shell takes another one of four points that are equally near to the middle of the wall. NOT checked: a film that the card really made, and anything on the screen.
  - MEASURED for that, breaking and bodies of one show: `residence_tier05_02` 34 to 0.6 ms, 117 `theatre_01` 11 to 0.2 ms.
  - Tests: `test_held_people`, `test_shards`, `test_joined_triangles`, `test_triangle_faces`, `test_named_surface`, `test_piece_rows`, `test_moving_pieces`, `test_label_places`, `test_swaying`, and `cargo test -p anno_crowd --offline` in `rust`.
- **THE CLOTH OF BOTH GAMES IN RUST (2026-12-25)** (`rust/cloth`, library `anno_cloth` version 2, `cloth_solver.py`; without it, or with another version, Python does the work as before)
  - In Rust: the step of one cloth (new place, tether, passes over the edges, pins, colliders, normals) and writing its corners for the card. Its buffers stay in the library. In Python: the numbers and passes of each game, the wind, `Felt`, when it begins anew.
  - MEASURED, advance and all corners of a picture, Python to Rust (other programs were running): 1800 clipper 10.2 to 0.39 ms, frigate 8.1 to 0.22, one flag 3.8 to 0.07; 117 `coliseum_large_02` 4.6 to 0.11, trireme 5.0 to 0.08, the Celtic ship 7.2 to 0.16.
  - So the viewer steps its cloth itself again, in the very picture that shows it. `cloth_worker` (another core, one picture late) is only for where the library is missing.
  - The calls keep Python's lock (`ctypes.PyDLL`): they take microseconds, and letting go of it at each would let another thread hold up the picture.
  - CHECKED on the same loaded models, 40 pictures long, 4 of 1800 and 3 of 117: Rust, Python and the code of before write the same corners. In `test_cloth_solver` the positions, normals and residuals are the same to the last bit, with every kind of collider and a cloth that breaks.
  - `math.hypot` and `sum` round in a way of their own: what Rust does too is written out in Python.
  - All cloths of a picture are stepped in one call, on up to four cores where there are enough particles (`together.rs`, `cloth_solver.step_all`). 1800 clipper, 15 cloths with 6,115 particles, middle and 99 of 100 of a picture: 1.08 (1.80) to 0.86 (1.05) ms, 500 steps bit for bit the same. A 117 trireme with 413 particles stays on one core and takes as long as before.
  - Tests: `test_cloth_solver`, and `cargo test -p anno_cloth --offline` in `rust`.

## ARCHIVES AND MESHES IN RUST (2026-12-25)

The way from an archive to a model begins to exist without Python, in the library crate `rust/files`:

- `archive.rs` and `inflate.rs` (they were in `rust/research`, which now uses them from there): all archives of a
  game, the files as the game sees them, their bytes. All cores work.
- `rdm.rs`, the twin of `app/rdm_mesh.py`: every mesh record with its vertices, material ranges and up to sixteen
  joints a vertex, the material slots, the skeleton, and what broken pieces fly by.

Checked on 2026-12-25. Rust read every .rdm that the games see, from the archives of the installation, with Binary
Ninja working beside it:

| Game | Models | Animations | Not a model | Time |
|---|---|---|---|---|
| Anno 117 | 50,209 | 2,286 | 1 | 9.9 s |
| Anno 1800 | 21,450 | 2,338 | 2 | 3.8 s |

Python read one file in thirty of those, and the three that are no model: 1,669 of Anno 117 and 792 of Anno 1800.
Every number was the same to the last bit, tangents and joints too, and the same three were refused:
`reed_02.rdm` (117) ends before its vertices do, `weaving_machine_simple_idle_01.rdm` and `stadium_fence_lod4.rdm`
(1800) hold neither a mesh nor an animation. That was `parse` with its tangents, as files get them. The viewer's
way without them (`tangents=False`) rounds in single floats and was not compared.

The app does not use `rdm.rs` yet: `rdm_mesh.py` stays until the Rust program loads models with it. 
`cfg.rs` reads the text of a .cfg as a tree and says for each MODEL, CLOTH, FILE, DECAL, PROPCONTAINER and PROP which
file it names, where it stands and which joint it hangs on, under any condition bits. All .cfg files are read in 2 s
for each game (19,444 of Anno 117, 7,927 of Anno 1800). Compared with `cfg_text.py`, `package_glb.py` and
`transform_steps.py` under five states of the bits (0, 1, 64, 4096, all): 846 files of Anno 117 with 23,045 answers
and 345 files of Anno 1800 with 20,395, no difference (places to a millionth of their size).

NOT in it yet: animations, the other steps (ANIMATION, DISTANCESCALE, RENDERFLAG), and an uneven parent of a turned child in
Anno 1800, which Python takes by the matrix product.

`game.rs` opens the archives of an installed game once (0.4 s for Anno 117, 1.5 s for Anno 1800) and then gives any file
by name. `Game::pick` finds the shipped file for a path that a .cfg names. `program.rs` reads single places of the exe
from the disk, and `shaders.rs` the ShaderID tables there and, from the shipped shaders, the alpha limits, the exponent
of the colours and the switches of the textures (about 40 ms, once). `material.rs` gives the materials of a mesh in the
order of its slots: diffuse, normal and metal texture as shipped files, colour, transparency, both sides, owner's colour
or palette.

Compared on 2026-12-25 with `material_records`, `patch_glb_document` and `pick_ref`, with the defaults of the effects:
846 .cfg of Anno 117 with 3,764 materials and 881 of Anno 1800 with 2,963. All fields are the same except seven textures
that Python takes by a like file name from elsewhere in the game. Rust does not guess: it lists them in
`Material::missing`.

`layers.rs` has what lies in or over the surface (height map and parallax, fading edges, splats, second textures,
scrolling, ripples, water, the rooms behind windows, broken pieces that fly apart), `plants.rs` the wind, the tint map and
the alpha tests of Anno 1800's props. Compared on 2026-12-25 with the records of `cfg_text.py`, `prop_alpha_1800.py`,
`plant_wind_*.py`: 2,083 materials of 1,267 files (1800) and 7,197 of 1,621 (117). The same but for: 5 materials whose height
map the game does not have and 6 with the shaders' plain default one (none in Rust), 7 props that are drawn without
their diffuse texture (Python cuts by its alpha, prop_simple_pbr.fx does not read it) and one of the type Arctic. The deflections
of trunk and leaves, typed in `plant_wind_1800.py`, are read from the shaders here. The first owner's colour
(`Catalogue::owner`, `Shaders::owner`) and the random numbers of a model (`Shaders::randoms`) are the same as Python's in both
games. The terrain adaption of materials, the stone and frost of the terrain and the colours that a .prp lists are in
`ground.rs` and `prop_colors.rs`. Compared on 2026-12-25 with 769 files (117) and 301 (1800): heights above the ground to
0.000005, modes, 221 stones and 334 lists of colours the same (Python names the usual picture default_model_diffuse.png,
Rust the shipped .dds). Python's `absolute_lift` looks only in model_base.fxh and so finds nothing for Anno 117, whose
number stands in functions_terrain.fxh; Rust reads it there.

`gate.rs` says when each part is seen while a sequence plays (`Part::gates`). The sequence that an object starts with
(`Catalogue::starts`, `People::orders`) was compared for all files of both games, 7,927 and 19,444: no difference.

`facts/` gives the Info panel its lines, `quality/` the settings of both games. The facts were compared for the same
27,371 files. An asset that has its template from its base counts as one that names the file, which Python left out;
with that rule in Python too, 1800 has no difference and 117 nine (more GUIDs under "Same CFG", and a path with a doubled
slash).

`extract/` writes the files of the archives into a folder. Compared on 2026-12-25 with `anno_rda_extract.py`: eight
choices (all, the profiles blender, islands and ui, newest changes, patches, single archives, a mix) give the same number
of files and bytes in both games; the folders data/config, data/base/config and data/shaders written out are the same
byte for byte (117: 35,069 files in 31 s, 1800: 57,417 in 84 s). A second run writes nothing, a stop leaves whole files
only, and the folder of the game is refused. NOT in it: .dds to other pictures, unpacked .a7m, the check afterwards.

`rust/export` writes a whole model as a GLB file, the twin of `package_glb.py`, `glb_materials.py` and
`glb_animation.py`. Compared on 2026-12-25 by loading both files into Blender 5.3: 9 models of both games. Where nobody
is on the model, triangles, bounds and areas are the same; people differ by the chance that picks them. The pose of two
animated models at two moments is that of `Skeleton::pose` to 0.001. What differs on purpose: the clip is in the file as
an animation, a crowd of Anno 117 sits on all its places, day glow takes the colour of the diffuse map, equal pictures
are stored once (theatre_01: 154 MB, Python 817 MB; 2.0 s, Python 14.3 s). What is not in the file stands in the head
of `rust/export/src/lib.rs`; what of it a model has is told in `Report::left_out`.

`parts.rs` gives all parts of a .cfg in one list, with the files in it, props and ground decals: mesh, place, materials,
the joints it hangs on. What the playing sequence does not show is left out (`sequence.rs`); `links.rs` follows
OBJECTLINK_TRANSFORM by the rule of each game; the flat ground can have a height.

Compared on 2026-12-25 with `_collect_cfg_package_nodes`: same meshes in the same order, places to two millionths of
their size, hosts of the joints, whether a part comes and goes, and the materials of the props.

| Game | Ground | Files | Parts | Files with a mesh that Python guesses by name | Other differences |
|---|---|---|---|---|---|
| Anno 1800 | 0 | 188 | 2,015 | 1 | 1 |
| Anno 1800 | 2.5 | 577 | 6,277 | 1 | 2 |
| Anno 117 | 0 | 214 | 1,108 | 1 | 0 |
| Anno 117 | 2.5 | 663 | 2,760 | 4 | 1 |

Parts of the files in the fifth column are not among those compared. The other differences:

- 1800 husky_sled_lod0.rdm, twice: a prop of the type Arctic. The exe draws it with prop_simple_pbr.fx, which defines
  USE_ALPHA_REF unless FORCE_ALPHA_BLEND is set. Rust takes that limit; Python knows only the type SimplePbr by name and
  draws the sled opaque.
- 1800 iron_bar_02_lod0.rdm: its diffuse texture is off, so the limit that only Python notes cuts nothing.
- 117 harbor_repair_crane_animated_top.cfg: a worker who is there only while his clip runs (`clip_gate`). `comes_and_goes`
  does not say so yet.

For both sides the comparison took no asset default sequence, one variant bit and one random number. It switched off in
Python what Rust does not have: turrets, ship pieces, crowds, the people of a .fc, sails that are taken in, and the ground
of a slot. Lights and particle effects are not in the list either. OPEN: the bit that every placed object of Anno 1800
has up (`Play::placed`) comes from the caller; Python has it as a typed number, and its place in the game's files or exe
is NOT FOUND yet.

`templates.rs` reads what a material has in the fields that its file leaves out: the effects of Anno 1800 (the words of
their grammar come from the exe) and the .fxm classes of Anno 117. `surface.rs` has how the light sees a material: gloss,
sky, glow, shade of plants, glass, turned back faces, places on the textures. Compared on 2026-12-25 with
`material_records` and `mesh_viewer` over 418 .cfg / 1,147 materials (1800) and 1,024 / 4,355 (117): all the same but the
textures that Python guesses by a like name and the first of these faults of the Python app, which stay in it (OPEN there):

- Glass without a normal map has the gloss cGlossinessFactor (model_glass.fx, both games) **[Job 187, confirmed 2026-12-29: 1800 `model_glass.fx:181`; 117 `model_glass.fx:160`; see "Job 187".]**; Python gives it none. It says
  so only for cloth.fx. In the sample: 5 materials of Anno 1800.
- decal_pbr.fx multiplies the gloss by cGlossinessFactor in both games through model_common.fxh (1800: no
  DISABLE_GLOSS_FACTOR; 117: ENABLE_GLOSS_FACTOR_MATERIAL_PARAMETERS). **[Job 187, confirmed 2026-12-29: 1800 `decal_pbr.fx:18,67,70,428,511` + `model_common.fxh:530-533`; 117 `decal_pbr.fx:61,531` + `model_common.fxh:931-934`; see "Job 187".]** Python looks for the name in decal_pbr.fx itself,
  does not find it and leaves the factor out. Decals were not in this comparison.

`catalogue.rs` is the list of assets with its search: all assets of one name in one group are one thing with the .cfg files
of its looks; .cfg files that no asset names come beside them. `Catalogue::read` takes about 0.4 s for Anno 1800 (289 MB
of assets.xml) and 0.15 s for Anno 117, a search at most 8 ms. Compared on 2026-12-25 with `_asset_guid_index_from_xml` and
`game_identity_map`: names, groups and files of all 4,836 assets of Anno 1800 (7,891 files) and 2,153 of Anno 117 (3,714)
are the same, but for double spaces in two inner names. More than Python has: assets that take their template or their .cfg
from their BaseAssetGUID (280 of Anno 1800, 108 of Anno 117). Python files the Town Hall, the Arctic Lodge, the
Harbourmaster's Office and the Timber Yard of Anno 1800 under other names or under "Other files". INFERRED from the files
(the Timber Yard names FreeAreaBuilding, the template of its base, in its InheritanceMapV2); not looked up in the exe.

`Catalogue::search` against the start list of Python (`_by_game_name`, `_rank_leads`, `asset_query_matcher`), 23 searches and
the whole list for each game: everything that Python finds is found, and in the same order but for two searches ("street
lamp" in 1800, "celtic" in 117), where a group comes earlier because of an asset that Python does not show. Differences:
- A .cfg of several assets is found under each of their names; Python has the first one only.
- The 5,254 .cfg files that Anno 117 has a second time under shared/ come once.
- Python puts scenery last by a typed list (`_LOW_PRIORITY_TEMPLATES`); here only the groups of the two games decide. The
  order was compared without that list.
- Python's typed table of joined words ("pirateoutpost") is not there: two words of a search may be one in a name.

NOT in it: the slot. What an asset puts on its object (`mounts.rs`) and its people (`people/`) are below.

`clip.rs`, `skeleton.rs` and `animation.rs` move the joints of a model: the keys of a clip (Anno 117 makes its own, one every
100 ms), the matrices of the joints with clips that are mixed, and the files, Scale and LoopCount of a model's animations.
The numbers of the games come from the two programs. Compared with `rdm_animation`, `clip_resample_117`, `SkinRig.sample` and
`animation_entries` on 2026-12-25: 150 pairs of mesh and clip of each game, 7 moments, both rules for joints that no track
names: 4,200 poses, largest difference 4.1e-8; 373 lists of animations the same. Mixed clips have a unit test only. Not
compared: where a clip was moved to another folder (17 of 10,376 named animations are not shipped, by our search).

`Parts::effects` (`emitter.rs`, `gate.rs`, `effect_pictures.rs`) has the particle effects of an object: the .rdp, the place,
the joints, the look, when it runs, what it waits for (bits of the sequence, colours, time of day), and the shipped
pictures of each material. Compared on 2026-12-25 with `collect_scene_markers`, `plan_runs`, `hang_on_joints`, `live_tint`,
`effect_time` and the rules of `particle_assets`, `particle_normal` and `particle_117`: 733 .cfg files of Anno 1800 (1,713
effects, 177 materials) and 518 of Anno 117 (6,900 effects, 89 materials), each effect at 60 moments of 22 seconds at
night; largest difference of a place 5e-7. One file differs: in heavy_07.cfg two effects name joints that the model does not
have. Python leaves them out; here whoever poses the joints has to (`Emitter::hung`). What an entry leaves out is read
from Anno1800.exe (`Unsaid`: DarkenAtNight, UseVeryHighDepthBias, the smallest scale of a fade). That smallest scale counts
for the scale of the entry times the share (0x141ccb17d); Python holds the share alone above it (OPEN there).
NOT in it: the steps that move an entry in the running picture, uneven
ground. The 19 fires of `burn_fire.records` are the same (`fires`). Not compared: the fade of the time of day.

`mounts.rs` and `ships.rs` have what an asset puts on its object from outside of the .cfg: turrets (Anno 1800), the pieces
of modular ships and the crowds of the race track (Anno 117). `Mounts::read` takes 0.3 s for Anno 1800 and 0.1 s for
Anno 117; `parts::with_mounts` places them with their parts and effects. Compared on 2026-12-25 with
`_package_turret_mounts`, `ship_modules_117.assemble` and `_package_audience` over all objects that have any: 39 of Anno
1800 (1,412 parts, 29 effects) and 73 of Anno 117, every ship and skin of each hull (5,325 parts, 1,729 effects): all the
same. The words of the reports are not.

`people/` has the people, animals and carts of the .fc files: who is there, what they do (`Timeline`), and who stays at
home at night (`People::night`). `parts::whole` puts them on the object with their own parts and effects (`Parts::people`,
a `Person` each). `People::read` takes 0.6 s for Anno 1800 and 0.2 s for Anno 117. Compared on 2026-12-25 with
`_feedback_plan`, all states of every .fc that has a .cfg, the same start of the random generator, the ground at 0.3:
- Anno 117: 1,283 files, 35,408 actors, 24 moments of each: all the same (largest difference 5e-7).
- Anno 1800: 2,015 files, 25,519 actors: 170 records differ, by milliseconds or by the number of points on an arc. The
  last digit of `math.dist` and `math.hypot` decides them: with the distances of the C library in Python 32 are left, and
  no clip or place differs. Those 32 were not followed further (the ones looked at: 1 ms).
- Parts and effects, every 4th file of Anno 117 (6,804 people) and every 6th of Anno 1800 (3,328): the same but for those
  milliseconds, a mesh that Python guesses by its name, and the sled of this section.
- Night: 44,356 questions of both games, all the same.
Typed, because the exe's list of names is not decoded: which properties of Anno 1800 can work (`WORKING` in
`people/assets.rs`, `_WORKING` in Python), and the names of the night rules. NOT in it: the lamps and sounds of people,
and the size of small figures seen from far (`unit_scale.py`).

`audience.rs` and `filedb.rs` read the places of a crowd's figures from the .bfg (Anno 117, `Part::places`): 27,354 files
of both games, 26,092 places, all as in Python. The colours of single figures are counted (`Parts::tinted`), not read.

## THE PICTURE IN RUST: ALL MATERIALS IN ONE TABLE (2026-12-25)

`rust/render`, both games. The Hippodrome of Anno 117 took 46 ms a picture at 3840x2160, and the processor used most of it
to set textures and numbers for each of about 4,300 blocks. Now (`render/src/table.rs`):
- the numbers of all materials lie in one buffer on the card, and their textures in it as handles
  (ARB_bindless_texture); a card without those functions draws material by material as before (not tried on one);
- what has the same program and states is drawn with one call (glMultiDrawElementsIndirect), in the same order;
- the edges of the holograms (`Renderer::draw_edges`) and the outline of a building on the grid (`files/src/markers.rs`,
  menu "Building plot", `--sees no-plot`) came in with it; the wireframe leaves out hidden materials.

Hippodrome, 200 pictures without a window, each waited for with glFinish: 11.7 to 12.3 ms in the middle.
Compared with a build of the same day without it, 512x512, `--sees no-grid`: Hippodrome in three views, all of 262,144
pixels the same; the other eight pictures (celtic_townhall, cultural_02_main, heavy_06, with a show, without perspective,
as wireframe) differ where things move or are blown up, mostly by one step of brightness, as two runs of the same program
do. Picking (`renderer/marks.rs`): the material at 3,249 places on one building of each game, all the same.
All shows ran on one building of each game without an error.

Not checked: a card without those functions; versions for water, ground and stone.

## `discard` AND `pow` IN THE SCENE SHADER, READ THROUGH (2026-12-25)

Read, not changed and not measured; `rust/render` is the renderer helper's. The reason: the developers' notes (Anno 117
`managers/ANNO117-OPTIMIZATION-MAP.md` section 7, Anno 1800 `managers/ANNO1800-OPTIMIZATION-MAP.md` section 5).

**The 19 `discard` of `scene.frag`.** The word alone, also when it is never reached, can keep a card from writing the depth early.

| Lines | For what | In a plain picture of a closed model |
| --- | --- | --- |
| 1268, 1269, 1271, 1272 | broken or faded pieces, hole, hologram | never reached |
| 1274 | half shown mesh | only while its opacity is below 1 |
| 1277 | hole in the ground | only with that mask on |
| 1405, 1442, 1446 | leaves, and materials with holes (`u_mode` 1) | needed, also in the games |
| 1408, 1409 | clicking | never |
| 1415, 1419, 1430, 1433, 1437 | laid-over drawings: hologram, burning edge, line of a cut (`u_flat`) | never |
| 1584 | test picture of the ground layers (`ANNO_VIEWER_DEBUG`) | never |
| 1929 | water that is nearly clear | water only |
| 2380 | test picture of the alpha fade (`ANNO_VIEWER_DEBUG`) | never |

So a solid wall (`u_mode` 0) without a show, cut or click can do without all of them. The same holds for the four of `depth.frag`:
without a story and holes that shader has nothing to do. Two ways, for the renderer helper to choose and time:

1. A version "whole" of both shaders, as `versions.rs` makes versions already, without these places, used while nothing of
   the first six rows is on; `depth.frag` is then empty.
2. With the depth pass first and colours where the depth is EQUAL, nothing writes depth in the second pass. There
   `layout(early_fragment_tests) in;` is allowed even with `discard`, if the depth pass leaves out exactly the same dots.

**The `pow`.** In light that every dot of a model needs, a fixed whole power stands in 554, 725, 2100, 2124 and 2352 (5), for water
in 2287, 2317 (2), 2323 (8) and 2324 (4). As multiplications: `x2 = x*x`, then `x2*x2*x`. Our compiler is the driver, not the one the
note speaks of, and may do it already. The last digits can change, so pictures are compared by the largest step and not byte for byte.
The other whole powers (1118, 1189, 1202) are in holograms and fire only. The powers of 2.2 belong to the look and stay;
507 is the game's own formula. `finish.frag` runs once for each dot of the picture and is not worth it.
Expected gain: small. Do the versions and the depth first.

## The Rust picture: finished once a pixel, shaders built by several threads (2026-12-25)

- **The last step ran once for each sample.** `finish.frag` wrote `gl_FragDepth`, so with 8 samples it ran 8 times a
  pixel; for Anno 1800 each run averaged all 8 samples again (64 colour calculations for one pixel). Now
  `Finish::end` averages in one run and leaves the depth alone (`ONCE_A_PIXEL`); samples equal to the one before are
  worked out once. `Finish::colors` and `leave`, for what is drawn into the picture later, still keep the depth.
  Mean time of a picture at 3840x2160, two runs each: heavy_06 6.2/6.3 -> 3.7/3.5 ms, celtic_townhall 5.8/5.8 ->
  4.6/4.7, hippodrome 13.2/13.9 -> 12.8/11.8. Four models in eight kinds of view: in the light of the game what stands
  still is the same in every pixel; in the light of a studio at most one step of 255 differs.
- **Shaders:** `render/src/early.rs` begins all programs of a model at once, and `glMaxShaderCompilerThreadsKHR` allows
  the driver its threads; without that call beginning them early gained nothing. First opening with new texts, four
  rounds beside other programs: hippodrome 8.7/10.2/27.3/9.3 -> 6.6/7.2/6.1/7.2 s; for celtic_townhall and heavy_06
  the times differ too much from run to run to say.
- **Tried and dropped:** reading the depth range for the sun's shadow one picture later (no waiting for the card). In a
  camera flight the shadow edges differed in nearly every picture (hippodrome 2,800 of 518,400 pixels in the mean,
  heavy_06 up to 15,000), and the hippodrome was not faster.
- NOT CHECKED: a card without that extension; two cards of another maker.

## Loading in Rust, timed step by step (2026-12-26)

Three runs each, milliseconds until the model is made (the start of the game and the card not counted): palace tower (1800) 103 to 119,
Coliseum 205 to 334, Hippodrome 1,238 to 1,331. Of the Hippodrome: parts 370 to 440 (274 of it the shader texts, which the window reads
beforehand), what moves on joints (`Figure::of_parts`) about 400, textures about 200, joining it (`Living::join`) about 90, `Plays::of` about 90.

- TRIED AND LEFT OUT: all meshes read at once on all cores. Hippodrome about 25 ms less, the other two nothing.
- Far particles of Anno 117 are left out as in the game (its map, 7.5): Anno 1800 the same picture to the last byte. NOT faster: a show with a
  gun at the Hippodrome 9.4 to 9.7 ms before, 9.6 to 9.9 after. It is there because the game does it.

## Opening a big model: what can run beside what (2026-12-26, by reading the code)

What waits for what in `Shelf::model` and `Model::made` (`rust/app/src/shelf.rs`, `model.rs`):

| Step | Needs | Today |
| --- | --- | --- |
| Shader texts, regions, catalogue | the game | beside each other, at the start of the program |
| Light of the region; how buildings break | the name of the file | beside the model |
| Finding the parts (`gathered`) | the .cfg files; one file names the next | one thread |
| Meshes, simpler meshes, animations | the parts found | one after the other, each when it is first asked for |
| What moves on joints (`Figure::of_parts`) | meshes and animations | one thread |
| Putting the parts together (`Model::add`, `Living::join`) | all above, in order: the numbers of corners go on from part to part | one thread |
| Pictures (`read_pictures`) | only the materials of the parts found | all cores, but after everything above |
| Work on the card (`Shown::new`) | all of it | the thread of the window |

- So the pictures need not wait: `early_pictures.rs` reads them beside the putting together.
- Every part that has simpler meshes read, unpacked and took apart its files twice (`Stills::of`, `Stills::add`), also when many parts share one
  mesh. Now they are read once.
- MEASURED and LEFT OUT (2026-12-26): reading meshes and animations ahead on all cores. To know which animations are wanted took 225 to 302 ms on the
  Hippodrome (95 files, 90 of them used later), about what it saved. Four Celtic buildings, opened for the first time since Windows started (two with it, two
  without) and again the other way round: 0.8 to 1.5 s at first, 0.7 to 1.2 s then; no gain that can be told apart. Whether another program had
  read their files before is not known.
- The putting together has to stay in order, or needs the place of each part worked out before.
- DONE in rust/ (2026-12-26, not in `tools/bin`): whose each part is comes from a list instead of a search (`figure.rs`), each effect file is read once
  (`fading.rs`), the joining makes its room at once and works out the resting places on all cores (`living.rs`). Hippodrome, files in memory, four openings
  each, a build that also had reading ahead in it: people 282 to 366 ms before, 141 to 159 after; joining 184 to 254, then 95 to 112. The model
  was the same (one number over what was built, crowd made the same). NOT CHECKED: other objects.

- DONE in rust/ (2026-12-26 evening, not in `tools/bin`): a `.cfg` remembers where its lists are instead of looking for them for each person (`parts.rs`,
  `cfg.rs`), numbers of a mesh are read whole and not byte by byte (`rdm.rs`). Same result: 27,371 `.cfg` and 6,487 `.rdm` of both games, 400 objects
  of each game (`anno_research both apart`). Meshes: 1,730 and 623 ms before, 1,655 and 401 after (117, 1800). NOT MEASURED yet: a whole opening.
- `--check` has the same people in every run: before, they came by the clock, and two pictures of one object differed by chance.

**Where the time goes, version eight (2026-12-27).** `--check` at 1024 x 1024 with timers, the program started anew for each run, files read by Windows
before, beside other work of the project (so single steps swing by a third). Three runs each, in ms:

| Object | In all | The three longest steps |
| --- | --- | --- |
| Palace of Anno 1800 (`palace_main_building`) | 2,144; 2,027; 1,963 | finding the parts 738, 575, 623; pictures 338, 301, 316; explosions and rest of reading 226, 260, 235 |
| Colosseum of Anno 117 (`coliseum`) | 3,931; 2,659; 2,539 | first picture 775, 628, 595; still parts with their simpler meshes 541, 478, 479; pictures 465, 314, 281 |

**Before and after the first bundle of faster opening (2026-12-27; its program is only in a scratch folder, not in the project yet).** `--check --live 0` at 2160 x 2160, the
program started anew for each run, old and new in turn, in ms. The first run of each is left out of the comparison: the old program came first and had
to build shaders and read files that the new one then found ready (7,263 against 3,526; 4,024 against 1,654; 18,172 against 14,723).

| Object | Before, runs 2 and 3 | After, runs 2 and 3 | The step "first picture", before; after |
| --- | --- | --- | --- |
| House of Anno 117 (`residence_tier01_01`) | 1,419; 1,497 | 1,149; 1,158 | 157, 143; 45, 50 |
| House of Anno 1800 (`residence_tier02_estate05`) | 1,407; 1,432 | 1,002; 1,126 | 35, 34; 52, 65 |
| Hippodrome of Anno 117 | 11,334; 11,890 | 10,500; 9,418 | 814, 839; 127, 114, then 742 and 691 until it rests |

The pictures of both houses are the same in every pixel. That of the Hippodrome differs in 67,007 of 4,665,600 pixels, 12,347 of them by more than 12 of 255, all on
people, the same in every run. The cause: people of Anno 117 take their simpler mesh by their own place and box, as its exe does (0x142597921), no longer by the box of their
file. Proof: with the finest mesh for everybody (a switch built in for this test only) before and after differ in 23 pixels, by at most 2. The rule for small parts has no
part in it (without it the same 67,007). Longest steps of the Hippodrome after it: corners and shaders onto the card 1,783 to 2,322, still parts and
their simpler meshes 1,102 to 1,137, pieces for our own shows 897 to 1,190.

**The next saving, chosen by it: the text of the shader still names the number of looks.** `Table::shader` (`render/src/table.rs`) writes how many looks the
people of a model have into the vertex shader of everything that is copied. So a model with another number of them is a new text, and the driver
builds four large programs anew. The first opening of a model in a program whose other texts the driver knew, old and with the number in a buffer:
`governors_villa_02` 4,849 and 1,904 ms, `residence_tier02_estate05` 3,993 and 1,196, `heavy_04` 2,394 and 1,336. A single program costs up to 1,660 ms.
`theatre_01`: 9,510 ms when the driver knows nothing at all, 5,026 when only the new texts are new to it, 1,844 when it knows all.
After it come, in all objects: files read anew for each object (finding the parts: the second time in one run the palace needs 163 to 246 ms and not
514 to 541), and a new context of the card for each object (124 to 214 ms).

**What an object costs that is opened after another one (2026-12-27).** The second opening in one run, with the number of looks in a buffer already, in
ms; the steps are sorted by what all six cost together:

| Step | theatre_01 | governors_villa_02 | residence_tier02_estate05 | heavy_04 | palace | Colosseum |
| --- | --- | --- | --- | --- | --- | --- |
| in all | 1,769 | 1,897 | 1,143 | 878 | 941 | 2,880 |
| textures onto the card | 262 | 227 | 135 | 38 | 65 | 457 |
| making the renderer | 183 | 249 | 180 | 194 | 178 | 193 |
| pictures (read and unpacked) | 161 | 208 | 230 | 123 | 114 | 298 |
| pictures until it rests | 104 | 177 | 124 | 1 | 0 | 507 |
| finding the parts | 170 | 211 | 50 | 84 | 172 | 127 |
| corners and shaders onto the card | 138 | 140 | 60 | 31 | 51 | 125 |
| what moves | 171 | 140 | 40 | 5 | 92 | 16 |
| still parts and their simpler meshes | 49 | 35 | 10 | 12 | 18 | 292 |
| simpler meshes joined, streams | 61 | 53 | 8 | 3 | 11 | 117 |

- **Making the renderer is one call to the driver:** `glMaxShaderCompilerThreads` (0.19 s for each further call in one context, told earlier in this section). Each object has a
  context of its own, so each one told the driver again, and the call waits for the threads that built the shaders of the object before. In all 14
  later openings that were timed it took 178 to 250 ms, in the first ones 0 to 1. MEASURED with a small program (NVIDIA 621.47, 32 new shaders in each
  of four contexts, one after the other): told once for the whole run, the driver goes on building beside each other in the later contexts;
  never told, it builds one after the other; told each time, each further call takes 0.13 to 0.33 s. So it is told once now (`render/src/early.rs`).


## Opening: what to change next (2026-12-27, from timings and both exes)

State on 2026-12-28, looked up in the source: the next object is made beside the one that is shown (section "Opening, told by the program itself", D3). `ready.rs` and `coarse_first.rs`, named in
this section as written, are not in the project, nor is drawing without the shaders that are not ready.

**The Hippodrome**, version eight, two runs of 2026-12-27 (15,371 and 14,438 ms; the third is missing), the program started anew, `--check` at 1024 x 1024. By cost, ms:

| Step | Run 1 | Run 2 | What it is |
| --- | --- | --- | --- |
| corners and shaders onto the card | 3,529 | 2,116 | nearly all of it the driver building programs |
| first picture | 2,636 | 754 | programs that are only built when first used |
| simpler meshes joined, streams | 1,388 | 1,516 | one thread |
| pieces | 1,081 | 1,593 | for our own shows (breaking), no step of the game |
| pictures (read and unpacked) | 1,319 | 1,032 | all cores, full size |
| still parts and their simpler meshes | 1,019 | 1,298 | one thread, all levels |
| finding the parts | 694 | 1,146 | one thread |
| textures onto the card | 671 | 1,056 | all before the first picture |
| colours, names, cuts, ways in | 599 | 891 | beside each other already |
| who follows whom, opening shots | 406 | 581 | for our own shows and camera |
| what moves | 387 | 593 | |
| explosions, rest of reading | 445 | 410 | for our own shows |

All others are below 330 each. The two runs differ by up to 1.9 s in one step, so the order inside the list is not certain; the three groups below are the longest in both.

**A villa is another matter** (`governors_villa_02`, the first opening of a run, a newer program, the driver knows all programs: 1,904 ms): pictures 224 and onto the card 206, what moves 218,
finding the parts 179, pictures until it rests 158, a context of the card 129, corners and shaders 118, meshes 37 + 54. There textures come first and meshes nearly last.

**The three, and how each game does them.** Addresses are of the installed exes and were read again today, except where NOTES stands (`data-loading-speed.md` of each game).

1. **Shaders and first picture: 6.2 and 2.9 s.** *Neither game builds them before the first picture.*
   - Anno 1800: a pipeline that is missing is made at once (0x141d51b53) or as a job (0x141d51b61 to 0x141d51b7f); all are kept on disk in `pso_cache.xml` (NOTES).
   - Anno 117: 0x142385220 starts at most 16 jobs a call (0x1423853bd) and has at most 3 x [0x14746f0c8 +0x7c] under way (0x142385335, 0x1423853ac; 192, NOTES). The step that sets a shader says no when
     its pipeline is not there (0x14237c3c4 to 0x14237c3df), and the draw is left out for that picture. Kept on disk too (NOTES).
   - Anno 1800 leaves the draw out too while the job is not done (0x141d4b4e0 to 0x141d4b5d4, end of its optimization map).
   - For us: (a) the number of looks out of the text of the shader: written, in the first bundle, 1.1 to 2.9 s less in three objects of 117 (above). (b) As in both games: draw what is ready and leave out
     what is not, instead of waiting in the first picture. Written 2026-12-27, not built; it goes in after the renderer chat's version, onto its code: the shade in corners, the contact shadows and the smoothing over time come when the driver has
     them (`GL_COMPLETION_STATUS`; `Renderer::waits`). Pictures for a file (`--check`) go on waiting. Still waited for: the light, the depth and the shadow of the model itself (without them there is nothing
     to see), the lamps' shadows, the brightness and colours. Limit: the driver does up to 0.8 s of its work only when a new program is first asked for (`render/src/early.rs`), and that still stops a picture.
2. **Meshes: 2.4 and 2.8 s** (still parts, simpler meshes joined). *Anno 117 loads the coarsest level alone; Anno 1800 loads all.*
   - Anno 1800: 0x141e7ee70 asks for every level from the finest allowed (setting +0x80) to the coarsest, each a request of its own (0x141e7f039 to 0x141f78490); at most 3 finished models are taken
     over a call (0x141e377b6).
   - Anno 117: 0x14ae68680 loads only the coarsest level while byte +0xda6 of the model manager is set (0x14ae686d4; the constructor sets it, 0x142594b3b, no write of 0 found). 0x1424b6290 asks for the
     next finer one, one level a call, without waiting (0x1424b6428).
   - For us: first the meshes read by several cores (written, second bundle, not timed on the whole Hippodrome). Then, for Anno 117 only, what is seen first with the coarsest level and the finer ones after it.
     Anno 1800 stays as it is: its engine loads all levels.
3. **Textures: 2.0 and 2.1 s** (read, then onto the card). *Anno 117 does not wait for them; Anno 1800 begins with small ones too (PROVEN 2026-12-27), but reads all levels of a mesh at once: `ANNO1800-OPTIMIZATION-MAP.md`, "How a texture and a mesh begin".*
   - Anno 1800: starts with the coarsest file that is there, up to `_2` (0x141ec1891 to 0x141ec18b9), and asks for finer ones later, fewer than 5 at a time (0x141decead) and only within its memory
     (0x141decee8). On as shipped, unless `DisableTMMU` is set (PROVEN 2026-12-27).
   - Anno 117: at most 150 MiB under way (0x142392972), then onto the card in rounds that leave 20 MiB of the buffer free (0x142394387).
   - For us: the small steps of each texture first, the first picture, then the full ones in rounds. The file already holds the small steps, so nothing is read twice in Anno 117; Anno 1800 has them as files
     of their own (`_1`, `_2`).
   - Looked at 2026-12-27 in our code: rounds alone gain little. The thread that draws makes the whole next object in one go (`Scene::new`), and nothing moves meanwhile. Of the Hippodrome's steps there, pieces, colours
     and names, and who follows whom take 3.1 s, textures 1.1 s. So first those three go to the thread that reads (`app/src/ready.rs`, `Model::readies`; written in the second bundle, not built): the small first object
     stays alive until the whole one is ready. Then the textures in rounds. Two things stand in the way: each object gets a new context of the card (`shows`: `Card::new`), and textures belong to one; and a texture
     that the table of materials holds by its handle can no longer be told where its sizes begin. So its room is made whole, filled in rounds, and only then shown.

   What the coarsest level first can give, reckoned from the table above, not measured: a first picture of the coarsest meshes alone needs none of the steps "simpler meshes joined", "pieces", "colours,
   names, cuts", "who follows whom" and "explosions": 3.9 and 5.0 s of the Hippodrome's 15.4 and 14.4 s. All of them follow behind it, and the whole object is there later than today by what is done twice.
   Written 2026-12-27 in the second bundle, not built (`app/src/model/coarse_first.rs`): beside the whole object, the coarsest mesh of each part that stands still, with its textures as the game begins them,
   5 sizes below the largest (`files/src/fewer_sizes_117.rs`, `Begins`; the exe's proof is in the optimization map of 117). Only those bytes are read. The window shows nothing of it yet: that needs a few lines
   in `desk/mod.rs`. A villa has 91 of 1,904 ms in meshes, so one sees no difference there. The second bundle works on two of the same steps with several cores. So it is measured first, and the rest decides.

**Threads.** Each game reads files with ONE thread: Anno 1800 started at 0x141f76ded, its loop 0x140087900; Anno 117 `CFileIO`, 0x14223f545 to 0x14223f553. The work after it goes to jobs: at most 3 on the
general queue (1800 0x1400c9098 to 0x1400c90a6; 117 0x14041fd73 to 0x14041fd7c) and 4 in the background (0x1400c90f0; 0x14041fdc9). So the games do not open an object faster by more cores: they do not wait for
the whole of it. We read with all cores, which stays.

**In this order:** 1a and the reading of meshes by several cores are written and wait for their test; 1b is written and waits for the renderer chat's version. Then the coarsest level first in Anno 117 (word of the main chat), then textures in two rounds. How much each gives
is UNKNOWN until it is measured. NOT CHECKED: Anno 1800 objects in the first table; that list is of one object of Anno 117.

## The Rust shadow no longer waits for the card (2026-12-26)

The sun's shadow map is cut over what the picture shows. Its depth was measured on the card and read back twice for each
picture; the processor waited 3.6 ms on the hippodrome, 1.1 ms on heavy_06. Now `render/src/sun_fit.rs` does it as the
games do: `sun_ends.frag` works out where the parts end (with the glide from the last picture), `sun_fit.frag` puts a box
around each, and the result is copied on the card into the block `SunFound`, which the scene, particle and depth shaders
read. Only for a view that stands still is it asked, a picture later, whether the ends have arrived.

- `--times` now also tells pictures in a row. The older number waits for the card after each picture; the window does not.
- 3840x2160, three runs each, in a row: hippodrome 11.7-11.8 -> 9.1-9.2 ms, heavy_06 3.1-3.2 -> 2.6.
- Five buildings, day and dusk, 512x512: at most 30 pixels of 262,144 differ, by at most 5 of 255 (rounding on the card);
  heavy_06, where things move by chance, differs as much between two runs of the old program.
- NOT CHECKED: a flight of the camera, a cut model, a model in pieces, a card of another maker.
- Measured and left out: a depth pass before the colours (EQUAL; 0 to 0.7 ms, up to 596 pixels change), depth shaders
  without clip distances (0.01 ms). Not built: leaving casters out per part (the whole map costs 1.55 ms on the
  hippodrome and at most 0.16 ms on three others).
- DONE: the list of animations of a model is looked up once for each file and not for every person (`Reads::list` in `app/src/figure.rs`;
  Hippodrome: 3,958 look-ups, 330 to 416 ms). Three runs each before and after: `Figure::of_parts` 464 to 488 ms, now 240 to 268; all
  1,245 to 1,260 ms, now 1,012 to 1,158. Tower and Coliseum the same as before, within what two runs differ. All three pictures the same bytes.
- OPEN, the next to look at (`Scene::new` in `app/src/picture.rs`, Hippodrome, ONE run with timers and a new program, so the card's
  driver had probably no finished shaders yet): `Shown::new` 3,725 ms of 4,234, `Pieces::new` 357. With shaders known the whole step
  took 1,627 and 1,824 ms. What of `Shown::new` is shaders and what is textures and corners: not measured.
- The step `Scene::new` timed on its own (2026-12-26, Hippodrome, shaders known to the driver, three runs): textures 465 to 482 ms (1.3 GB), corners
  and shaders 300 to 400, `Pieces::new` 285 to 370. Shaders the driver does not know yet cost 1.4 to 2.4 seconds, once after each new program.
- TRIED AND LEFT OUT: textures laid into the driver's own memory by 8 helpers (pixel unpack buffers, 128 MB at a time). Same pictures, but
  SLOWER: Hippodrome 837 to 1,377 ms, Coliseum 264 to 351 (before 192 to 289). The driver's own copy is the faster one.
- WRITTEN, NOT IN THE PROJECT: `split::split` with the parts of a building on several cores. The same pieces to the last number on five objects
  (1800: palace tower, heavy_06; 117: theatre_01, valeria_theatre_01, statue_theatre_01), 7 times each way in turn, but hardly faster there:
  theatre_01 30.7 ms before, 27.0 after; valeria_theatre_01 16.5 and 18.1; heavy_06 8.2 and 6.8; the tower 1.2 and 1.6. It goes in only if the
  Hippodrome, with many large parts, gains (there 250 to 325 ms), which needs free memory to measure.
- `Renderer::model` step by step on theatre_01 (three runs): shaders 2,446 ms when the driver does not know them, 47 and 30 when it does; the
  rest 14 to 27 (looks compared 5 to 6, corners 5 to 18, table 1 to 2, the sorting of the blocks under 1: not worth a change there).
- ONE SHADER TEXT FOR ALL MODELS (2026-12-26; in the source since 02:48). The text of the scene shader was made from the
  settings that the materials of the model have, so another kind of building was another text and the driver built it anew. Shown with a mark in
  all texts that the driver had not seen: palace tower 665 ms, statue_theatre_01 806, theatre_01 1,331, valeria_theatre_01 741, heavy_06 14 (the
  tower's texts). Now every material says all 25 settings that it can have (`usual::complete`), and the stand-in house has the texts begun
  (`Renderer::prepares`: surface and water, with bones or not, light and normals, depth). After it: 13, 22, 41, 20 and 13 ms. Pictures: four the
  same bytes; heavy_06, which lives, differs by 153 and 176 dots of 262,144 old against new, 131 between two runs of the old one. Time of a picture
  on heavy_06 at 3840 x 2160, three runs in turn: 2.98, 7.20, 6.56 ms before, 2.96, 6.94, 6.73 after (the PC was busy). Not measured: the
  Hippodrome, a card without bindless textures, the start of the window itself.

## Simpler meshes of far people in the Rust program, Anno 117 (2026-12-26)

`rust/app/src/simpler.rs`; the rule and its addresses are in `docs/anno117/engine/managers/ANNO117-OPTIMIZATION-MAP.md`. The
simpler meshes lie behind the usual corners on the card, and `Renderer::takes` gives a block the corners of another level. The
first picture looks at everybody, each later one at an eighth of them (the viewer's own share).
Anno 1800 since 2026-12-26, by its own rule (distance only, `ANNO1800-OPTIMIZATION-MAP.md` 2.1): christmas_stand_01, 6 people:
all level 1 at 51 units, level 2 beyond; near the same picture to the pixel, far 152 pixels differ, 7 by more than 32 of 255.
Two faults mended on the way: simpler meshes with helper joints of their own were refused (no corner is on them), and in a small
object one person was several loose things, which a breaking show could tear apart (`Figure::is_body`, both games).

The same program with it off and on, 3840 x 2160, no window, the middle of the pictures while it lives:

| | off | on |
|---|---|---|
| Coliseum (`coliseum_large.cfg`) | 21.3 ms | 9.0 ms |
| Hippodrome | 55.9 ms | 27.2 ms |

The Hippodrome is made up a little differently each time (1943 to 2005 parts), so its two numbers are not of exactly the same
scene. Lamps that turn by themselves, put in right after that, brought it from 27 to 36 ms: each lamp that moved was tested in
every pixel. FIXED in `rust/render/src/lamps.rs` (one that only trembles stays in the table): 28.5 and 28.1 ms, the Coliseum 9.2.

The picture of the Coliseum at 1024 x 1024: from the usual camera 0.08 % of the pixels differ by more than 32 of 255, at 12
times the zoom 0.23 %, at 40 times none at all; two runs with it off are the same in every pixel.

People who hang on something (riders) take simpler ones too, and a camera without perspective chooses by the size in the picture (both
since 2026-12-26). Not looked at in a window: whether one sees a mesh change while the camera moves.

## The long first picture, and Hippodrome, Coliseum and theatre run through (2026-12-26)

**Cause.** Each `Renderer::new` told the driver to build with all threads (`glMaxShaderCompilerThreads`). With NVIDIA 621.47 each further call
in the same context took about 0.19 s. The rubble and the guns have a renderer of their own, so the picture in which they came waited for it.
Now `Renderer::beside` (rubble, guns) leaves the call out: 187 ms before, 0.2 ms after.

**Read again by shows, 2026-12-31** (told to drawing; `--check --times 6`, 4K, release build, no window, three runs each): the longest turn of
the rubble is 14.8, 13.1, 14.0 ms at theatre_01 (Anno 117; its picture 24.6 to 25.7 ms, about 13 are usual) and 22.2, 15.2, 15.1 ms at
residence_tier02_01 (Anno 1800; its picture 28.0 at most). So the picture of 182 ms seen once in a window is not explained by the rubble.
NOT measured: a window, and a first opening with an empty store of shaders.

**Also changed.** The rubble comes to the card in steps (`debris.rs` `Making`): one material after the other, at most about 3 ms are begun in
one picture; then the driver builds its shaders beside (`Renderer::begins`, `is_built`, `ends`), and the first two pictures with rubble and
scars are drawn without anything to see, so that their first real use costs nothing.

**Measured**, Anno 117, 3840 x 2160, without a window, release builds; "old" is the program of 08:11, 2026-12-26:

| | First picture, old | new | Middle, old | new |
| --- | --- | --- | --- | --- |
| Hippodrome, 8 s, twice each | 429, 378 ms | 92, 103 ms | 30.5, 30.9 ms | 30.7, 31.0 ms |
| Coliseum, 4 s | 365 ms | 75 ms | 6.0 ms | 5.8 ms |
| Theatre, 4 s | 558 ms (8 s run) | 89 ms | 7.2 ms (15 s run) | 7.2 ms |

- On the Hippodrome the slowest of 100 pictures went up from 34 and 36 to 49 ms: pictures 3, 6 and 8 each take a large texture (15 to 18 ms).
- 8 film shots, all 29 shows and the recorded collapse ran on all three without an error. In the collapse the slowest picture was 48 ms
  (Hippodrome), 47 ms (Coliseum, at 1.10 s in "movement, dust and collisions") and 8 ms (theatre).
- Earthquake on the Hippodrome: no pause in "guns" any more (73 ms at 6.15 s before, seen by the main chat with a quick build).
- Without a window the Hippodrome takes about 4.5 GB, the Coliseum 1.5 GB, the theatre 2.2 GB (fall of the free memory).
- Small parts left out (`tiny.rs`) gain nothing on any of the three: 30.4 against 30.7, 5.8 against 6.2, 7.2 against 7.3 ms.
- Simpler meshes would: triangles of what stands still by level 0 to 4, all parts at the same level: Hippodrome 1,446,713 / 1,201,773 /
  733,722 / 370,468 / 119,737; Coliseum 353,241 / 264,444 / 197,350 / 113,223 / 47,986; theatre 130,521 / 88,252 / 58,891 / 24,019 / 12,328.

**Not checked:** Anno 1800, the window itself, a driver that is not NVIDIA's.

**BUG FIXED, crash on the Hippodrome.** `Figure::hung_at` (new on 2026-12-26) posed all members between a part and its host; one of them hung on
something outside that stretch (index out of bounds). It poses only the chain now. Test: `a_rider_is_found_with_a_stranger_in_between`.

- OPEN: the Hippodrome is as slow as before (31 ms): lamp shadows 10 ms of the card, model 8 ms, sun shadow 5 ms.
- OPEN: two textures of a gun are told as NOT DRAWN (`onager_height_0.dds`, `default_height_0.dds`).

## Simpler meshes, ground holes, depth first and the earthquake's stops (2026-12-26)

**What is new.** Each part can be switched off for a comparison (`--still <word>`). `--as-from <metres>` decides as if the camera stood so
far away.

| Part | Game | Off with |
| --- | --- | --- |
| What stands still takes simpler meshes with the distance (`stills.rs`) | both | `simpler` |
| Each level of a mesh has the files and materials that its own list names (`files/src/level_materials.rs`, `mesh_levels.rs`) | both | `covers` |
| A whole object is gone beyond `ObjectViewDistance` (`whole_object_117.rs`, `whole_object_1800.rs`) | both | `whole` |
| Small parts vanish; their shadow gets holes before (`tiny.rs`, `holes.rs`) | both; the shadow's holes in Anno 1800 | `small`, `thin` |
| A hole in the ground closes with the distance (`tiny.rs`, `cutouts.rs`) | Anno 1800 | `holes` |
| The depth of the model is drawn first, then only what is equal gets its light (`renderer.rs`) | both | `undepth` |
| The joints are made on the card (`poses.rs`, `blend_bones.comp`) | Anno 117 | off; on with `--poses` |

**Measured**
- Depth first, Hippodrome, 3840 x 2160, two runs each: the model on the card 8.49 and 8.18 ms, without it 12.37 and 12.22; the whole
  picture 47.0 and 45.0 ms against 51.7 and 49.8. Whether Binary Ninja was analysing then was not noted. Pictures of 512 x 512 with and without: Anno 1800's
  house 22 of 1 million values differ, largest 23 of 255; Anno 117's beech 53, largest 7.
- Earthquake of `statue_theatre_01`: two stops are gone. The map of the dust's shadow was made in the middle of the show (87 ms), and the guns were
  brought to the card although the show has none (44 to 78 ms). The longest picture after the first: 107 ms before, 9.6 after (one run each,
  the second a `quick` build beside other programs).
- Ground holes, by eye, at 150, 350, 600 and 1000 m: the holes of `toilet2_01`, two 2x2 fountains and parks are closed at 600 m, `subway_01`
  at 350, the pool of `cultural_01_module_03` is still there at 1000 m. With `--still holes` the first four are black holes at 1000 m.
- Together with the sorting of the sun's shadow (`sun_sort.rs`), on and off, 512 x 512: Anno 1800's house (as from 1, 1200, 1500 m) and Anno 117's
  beech (1, 200, 600 m): no value differs. `subway_01` changes by itself between equal runs and says nothing.
- **Materials of each level (2026-12-27, 4096 x 4096, the old rule against the new one, each object as from so far that all takes its simplest mesh).** Anno 117 as from 1500 m: `theatre_01` 20.96 % of all dots differ, `governors_villa_02` 8.33 %, the Celtic `residence_tier01_01` 18.63 %, `chemical_celtic_green` 13.92 %; Anno 1800 as from 550 m: `residence_colony01_tier02_estate02` 9.25 %; the largest difference is 236 of 255. Looked at beside the finest mesh: the old rule put leaves, wood and carpets where each level has a picture baked for it, one roof was red and one white, and 4, 1, 1, 0 and 1 meshes were not drawn at all; now each looks like its finest mesh. Two whose levels share one material, `heavy_04` and `main_castle`, are the same in every dot. How many files it is about: 2.1 of the two maps of the managers.
- From near, the same villa and the program of the project: 0.21 % of the dots differ (at most 142). `governor_villa_02_small_gate` has a name without `_lod0`; such a file had no simpler mesh here, in the games it has (0x14ae67bc0, 0x141e7ec80). `main_castle` of Anno 1800: 1.60 % (at most 194). Its trim is named `wall_top_trim_01.rdm`, and only `_lod0`, `_lod1` and `_lod2` are shipped: the game asks for the name as it stands and then for `_lod1` (0x141e7ed5e), so its finest is level 1; the program had guessed `_lod0`. `theatre_01`, the Celtic house, the palace and `heavy_04`: the same in every dot, as are two runs of one program.
- Light patches on the straw of the small hut of `chemical_celtic_green`, as from 1500 m: single faces of the shipped mesh are turned inside out (`--sees sides` shows them red). They stay as shipped.
- **A whole object of Anno 1800, `heavy_04`:** as from 500 m the rule changes no dot, as from 560 m shadow and smoke are thinner (4.13 % of the dots, at most 144), as from 610 m only the ground is left, the same dots as from 3,000 m (before, the light of its moving presses stayed in the glow, because the glow does not ask how thin a thing is). `governors_villa_02` of Anno 117 as from 1,500 m: the same dots as from 3,000 m, only ground.
- Coarser shadow of Anno 117's plants (`plant_shadows_117.rs`): the level was chosen after the shadow was drawn, so it came one picture late; now it is
  chosen before (`Shown::chooses`). Oak from near, with and without: 12,833 of 1 million values differ, largest 59 of 255; two equal runs: none.
- Joints on the card gained nothing on the Hippodrome, and the sorting has to know where the joints are: so they are off.

**The first picture.** The 32 to 38 ms of `statue_theatre_01` in "bloom, colours, smooth edges" are the first allocation of large pictures on the card
(two of them 12 ms each at 4K). Building the shaders beforehand gained nothing and is not in. Each model has a card context of its own,
so it happens only while a model opens.

**The first picture of `theatre_01`.** 95 to 136 ms of it are in "shade in corners" (five runs): `CornerShade::begin` when it makes its large pictures on the
card. The Coliseum needs 2 to 8 ms there; why is UNKNOWN. Nothing was changed: it is part of the opening, once for each model.

**The rubble (`debris.rs`).** By chance it was missing for a whole model ("no debris: the parts of the model do not fit together"): the card was asked twice
whether it is done, and when it ended its work between the two, the rubble was built with only some of its materials. It is asked once now. Six runs
(theatre and Coliseum, three each): it came in all. It comes one texture at a time and not in the first picture any more, which cost 21 and 22 ms there.
Later pictures take up to 25 ms more while it comes. Once, on the Hippodrome, the driver built its programs anew: one picture of 387 ms (else about 1 ms).

**The Hippodrome by night (2026-12-26, 3840 x 2160, `--sees game-night`, one run that ended itself for memory afterwards, Binary Ninja 1.7 cores).** On the card:
sun's or moon's shadow 9.1 ms, model 7.6, bloom and edges 4.8, shade in corners 4.3, lamps' shadows 3.5 (10 in the morning of that day, before the fading of
casters and other changes). In the light of the region 22 lamps there cast shadows as well (counted), and yet their step took 0 ms: probably their maps are kept, NOT CHECKED. The middle of all pictures: 33 ms.

**Open**
- Two ground holes that overlap (Anno 1800): what they share belongs to the larger one, as all holes of an object are seen from the same distance and the
  larger one closes later (`Model::sorts_holes`, `holes::inside`). Test: `what_two_holes_share_belongs_to_one`. No shipped object that shows it was
  found so far: 14 of 387 files with holes have more than one; the two basins of the irrigation channel do not close with the distance.
- Smoke, water and fire that are too small are left out as in both games (2026-12-26, `files/src/effect_size.rs`, `Smoke::thins`, off with
  `--still effects`). Seen with one fountain and one zoo module of Anno 1800 and two fountains of Anno 117 from 1 to 5000 m. Open: effects on joints and
  on people; whether those of Anno 117 fade.
- Models of Anno 117 have their own rule (2026-12-26, `app/src/models_117.rs`, `files/src/least_area_117.rs`, off with `--still small`): one goes when the whole
  object is too small, or when it covers too few dots. Compared with the rule off, at 8 distances from 1 to 2500 m, 512 and 2160 dots wide
  (`--dots <n>`, new for `--check`): two 2x2 fountains lose parts from 100 and 200 m on and are gone from 450 m on at both sizes (by hand: 320 m for the first);
  the theatre loses 3 to 14 small models from 300 m on at 512 dots, 13 at 2500 m at 2160 dots. Largest difference 234 of 255. Up close the fountains
  do not differ; the theatre does also there (198), which was not explained. Open: the size of nested files, the fade of the whole object.
- The lamps' shadows fade with a part that vanishes, as the sun's do (in rust/ since 2026-12-26 14:12; not seen in a picture yet).
- Not compared: the Hippodrome with and without the sorting (memory ran out), the window itself, a card that is not NVIDIA's.
- MEASURED 2026-12-26, the first picture of `theatre_01` (quick build): the shade in corners took 121 ms the first time that a new exe ran and 14 ms
  the second time. 75 ms of it are the first draw with the shader for the normals: the driver finishes a shader when it is first used and keeps it for the
  next start. So it comes once after each new version. The large pictures at 3840x2160 take 0.4 to 6 ms each, about 80 ms for all 40 together.
- FIXED 2026-12-26, a change of light in Anno 117: 0.65 to 1.0 s before, 0.16 to 0.18 s after. An address was one byte off (`0x1425b41e8` is right), so the
  whole exe was searched for the instruction each time. An `eprintln` where `Program::search` begins its search shows such addresses.
- MEASURED 2026-12-26, the shadow of the bits that fly in the shows (Rust, food_bakery at 3840x2160, two runs each): 4.70 and 4.99 ms a picture with it,
  4.82 and 5.07 ms without. No cost that can be measured, so it stays.

## One depth, smaller pictures and shared work (Rust, 2026-12-26)

- One depth of the models for the corners, the light and the sun's parts in Anno 117, as the game has it (ANNO117-OPTIMIZATION-MAP.md 3.5); `--still twice`
  is the old way. theatre_01, 3840x2160, in a row: 9.6 and 7.7 ms before, 7.4 and 7.4 after. The pictures differ by 0.04 % of the dots, two runs of the same by 0.02 %.
  Hippodrome by night: about 3.5 ms of the card less (measured 2026-12-27, see "The Hippodrome: what to change next").
- The second picture of the scene has one byte a dot instead of eight, the glow of 117 four instead of eight. Not measured yet.
- MEASURED 2026-12-27: the first picture of the scene with 4 bytes a dot, as Anno 117 has it, instead of 8: `theatre_01` by day at 3840x2160 in a
  row 8.38 and 8.47 ms, with 8 bytes 8.64. No gain, so it is not built.
- MEASURED 2026-12-27: the shimmering air over Egypt (Anno 117) costs 0.07 ms on the card (`temple_sobek`, 3840x2160).
- MEASURED 2026-12-27: the reader of the sides of all materials (`files/src/sides.rs`) takes 8 ms at the start, shared among the cores
  (`files/src/cores.rs`); 63 on one.
- The driver's message that a shader is "recompiled based on GL state" comes once for each shader, at its first draw. Later pictures cost
  nothing more, so there is nothing to mend.
- `Reach::stand` shared among up to four cores: 0.28 ms instead of 0.29 for 43,200 boxes, so it was left out.
- The map of cells for the sun's shadow of 117 is in, but off (`--still cells`): nobody has measured yet whether it saves time.
- MENDED 2026-12-29: the sun's shadow cost twice as much during an Assemble show (`heavy_06`, Anno 1800, 3840x2160, without a window, alone; ms on the card, means of three runs of each by turns).
  At rest it takes 1.07.

  | show | sun's shadow | whole picture |
  |---|---|---|
  | Lifted off piece by piece | 1.27 -> 1.13 | 2.86 -> 2.68 |
  | Raining down, tumbling | 2.38 -> 1.63 | 4.80 -> 3.86 |
  | Whirlwind | 2.92 -> 2.02 | 6.88 -> 5.73 |

  - Cause: a show draws the model in up to 22 rounds and the sun's map has 4 parts, and each round of each part filled the buffer of the draws anew (`glBufferData`). Leaving out one thing at a time showed it:
    without the later rounds "Raining down" took 1.45, without any painting still 1.9, without the clipping planes no less.
  - Now all rounds are given to the card at once and the other parts of the map draw from the same buffer (`Given` in `render/src/renderer.rs`). The draws and their order are the same.
  - Tried first and taken out again (measured: no gain on the card, 0.1 ms more for the program): of each block only the triangles of the pieces that a round shows. The number of triangles was never the cause.
  - Not done: the picture itself still fills its buffer once a round (`Renderer::draw_with`, 1.2 ms in "Raining down" and 0.7 at "Lifted off").

## The Hippodrome: what to change next (2026-12-27, from timings)

State on 2026-12-28, looked up in the source: the sorting of the sun's shadow (`sun_sort.comp`) and leaving out what lies beside the picture (`Reach::is_in`) are in the project.

One run of 2026-12-26, 15:43, by day, 3840 x 2160: 21.2 ms a picture in a row. That program did not have the one depth for corners, light and sun yet. ms of the program and of the card:

| Step | Program | Card | What Anno 117 does there |
| --- | --- | --- | --- |
| shadow of the sun | 3.1 | 7.9 | the card sorts the objects into the parts and leaves out what no visible dot asks for (32 x 32 cells); all parts in one pass into one map (ANNO117-OPTIMIZATION-MAP.md 3.5) |
| model | 3.5 | 6.7 | each model is drawn once from the camera; depth, normals, colour, gloss and movement go out together, the light comes after (same map, section 4) |
| people and moving parts | 4.3 | 0.2 | the card works out the bones (3.4); a walking person is tested with the box of its model file, not joint by joint (3.2) |
| bloom, colours, smooth edges | 2.8 | 3.5 | not compared pass by pass |
| shade in corners | 1.6 | 3.2 | takes depth and normals of the one model pass |
| brightness, dust and smoke | 1.6 | 0.5 | |
| rubble | 0.9 | 0 | |
| lamps | 0.05 | 0 | by day |

By night the card needs 9.1 ms for the sun's or moon's shadow, 7.6 for the model, 4.8 for bloom and edges, 4.3 for the corners, 3.5 for the lamps (above).

**The next three, in this order:**
1. **The sun's shadow.** First measure the cells, which are built and off (`--still cells`). If they gain, they go on. Then all parts in one pass into one map, as the game: today
   each part is drawn on its own. Coarser meshes are no way here: the game does that for plants only, never for a building.
2. **Model and corners.** First measure the one depth, which is in the project since then but was never timed here (`--still twice` is the old way; it took theatre_01 from 9.6 and 7.7 ms to 7.4).
   Then the pass that already writes depth and normals writes the movement too, as the game does, and `Renderer::movement` no longer draws what moves another time.
   Written on 2026-12-27, not compiled, not timed (`--still velocity` is the old way). It still draws panes and what has no normal; what is drawn later (rubble, guns) hides what moved
   behind it by its distance. It writes 8 bytes more for each dot, so it may also gain nothing: then it stays off.
3. **People and moving parts.** Bones on the card gained nothing here because our sorting needs to know where the joints are. The game asks the box of the model file, so the program
   does not need them: with that box in the sorting, `--poses` can be tried again. NOT CHECKED: whether this holds for people that belong to a building.

**BUILT 2026-12-27 (renderer, in its last hand-in on v0.0.14, `chats/renderer/handin/last`; in the project since; the times that follow are not in 4K, that is NOT MEASURED):**
- The sun's shadow: `sun_sort.comp` packs what is left of each run of draws, and the card reads their number (`glMultiDrawElementsIndirectCount`), as Anno 117
  packs its instances (ANNO117-OPTIMIZATION-MAP.md, `cModelGPUCulledInstanceData`). Before, about 96,000 mostly empty draws went out with every picture here (24,000 things x 4 parts).
- `Reach::is_in`: a part whose box lies outside the picture is not drawn in any pass for the camera. Both games leave out whole objects beside the picture; asking each part
  of the one object is ours. Not asked where nobody knows the places: the exploded view, what is being built (it sinks in the shader), clouds of the world map, plants in the wind.
- Same picture, proven by `card_test::what_no_picture_shows_is_left_out_unseen`: nine objects of both games, day and night, four views, 512 x 512, each of the two on its own:
  no dot differs where nothing moves; water and people differ as much as between two runs of the old way. `--still beside`, `--still sorts` are the old ways.
- **Both act in Anno 1800 too, and for objects of Anno 117 without lamps, only since 18:50 (`Renderer::knows_places`, old way `--still places`):** before, the program knew where the
  things stand only for objects whose lamps cast shadows, so the first run of that test had compared the old way with itself. How much is left out is counted now
  (`card_test::what_is_left_out_is_counted`: the triangles that the card is given for one picture by day, all passes and the sun's map together, share of the old way at the best of four views;
  sun's map sorted / what lies beside the picture left out): Hippodrome 52 % / 76 %, small bathhouse 55 / 90, bakery 95 / 90, field of barley 89 / 92, a single beech 100 / 100 (one piece that sways);
  Anno 1800's `heavy_06` 78 / 93: it is made of few large pieces, and a piece is drawn whole or not at all, so there the gain is small. The Hippodrome gives the card 44 to 85 million triangles a picture.
- Times (`card_test::what_leaving_out_saves`, Hippodrome, 512 x 512, the camera turning; ms of the program / until the card is done): close by 11.72 / 24.76 to 9.89 / 13.22; halfway
  10.58 / 23.48 to 9.56 / 18.32; all of it in view 7.49 / 14.02 to 7.44 / 14.49: there is nothing to leave out there, and it costs nothing to ask.

How much each gives is UNKNOWN until it is measured; 6.25 ms needs all three and more. Why "bloom" costs the program 2.8 ms is UNKNOWN too: the driver may be waiting there.

**MEASURED 2026-12-27, by night** (version eleven, 3840 x 2160, `--sees game-night`, seven starts one after the other, one each). ms, program / card:

| Start | in a row | corners | sun | model | bloom, edges |
| --- | --- | --- | --- | --- | --- |
| as it is, first | 19.07 | 7.65 / 4.33 | 2.34 / 5.96 | 1.66 / 4.12 | 1.66 / 2.24 |
| as it is, last | 20.97 | 3.66 / 4.40 | 2.73 / 6.11 | 1.61 / 3.46 | 2.01 / 2.21 |
| movement drawn by itself (`velocity`, old way) | 19.36 | 1.67 / 3.78 | 2.25 / 6.04 | 1.39 / 3.46 | 2.30 / 3.54 |
| shadow cells on (`cells`) | 18.83 | 3.30 / 4.42 | 2.57 / 6.22 | 1.54 / 3.46 | 1.91 / 2.24 |
| depth laid again for each step (`twice`, old way) | 24.69 (disturbed) | 3.74 / 4.26 | 3.55 / 7.70 | 2.59 / 5.25 | 2.35 / 2.35 |
| back sides drawn (`backs`, old way) | 21.98 | 4.03 / 4.40 | 2.96 / 6.12 | 1.81 / 3.41 | 2.26 / 2.23 |
| ground pictures the old way (`ground`) | 18.42 | 3.71 / 4.42 | 2.84 / 6.13 | 1.62 / 3.45 | 2.21 / 2.24 |

- Two equal starts are 1.9 ms apart, so a difference in a row below about 2 ms says nothing. The start `twice` was disturbed (people 13.5 ms of the
  program, else 3.4 to 6.8): only its card times can be used.
- One depth: the model takes 3.5 to 4.1 ms of the card instead of 5.3, the sun 6.0 to 6.1 instead of 7.7. It stays on.
- Movement in the pass of the normals: corners and edges together 6.6 instead of 7.3 ms of the card, but about 1 to 2 ms more of the program (one
  start of the old way only). No difference in a row. It stays on, as it is the way of Anno 117; OPEN: why the program needs longer.
- Shadow cells: no gain (6.2 against 6.0 to 6.1). They stay off. Back sides and the new ground pictures: no difference that can be seen here.
- Pauses in the first start: 994 ms at 1.75 s in "shade in corners" and 851 ms at 5.65 s in "rubble comes to the card"; in the six later starts the
  longest picture was 87 to 161 ms. The first start had a new program, for which the driver had nothing stored (INFERRED as the reason).
- Dearest on the card now: sun 6.0, corners 4.4, model 3.5, bloom and edges 2.2, lamps 1.3. The next step stays point 1: all parts of the sun's shadow in one pass.

**MEASURED 2026-12-28: where the time of the sun's shadow goes (D5).** `card_test::what_the_suns_map_costs`, Hippodrome, by day, 3840 x 2160, the camera
turning, 40 pictures a row and each way twice; ms of the card for that step. "Nothing painted": the card works out the corners and stops there. "One triangle":
the same with one triangle of each draw, so what is left is the draws themselves and sorting them.

| View | as it is | nothing painted | one triangle of each draw |
| --- | --- | --- | --- |
| close by | 5.40 / 5.39 | 5.11 / 4.88 | 2.13 / 2.09 |
| halfway | 6.19 / 6.11 | 5.31 / 5.28 | 1.86 / 1.87 |
| all of it in view | 3.44 / 3.37 | 2.91 / 2.91 | 1.42 / 1.40 |

- So corners cost most (1.5 to 3.4 ms), then the draws (1.4 to 2.1), painting least (0.4 to 0.9). In 512 x 512 the same order, less even.
- What follows from it: fewer or cheaper corners come first. All parts of the shadow in one pass spares draws at most, not corners.

**MEASURED 2026-12-28, small and in 4K: every step of a Hippodrome picture (D5).** `card_test::what_leaving_out_saves`, by day, the camera turning, alone on the PC, one run; ms of the program /
of the card. The test's last line, "bones and the chosen part", is no work: the test waits there for the card.

| Step | close by, 512 x 512 | 3840 x 2160 | halfway, 512 | 4K | all in view, 512 | 4K |
| --- | --- | --- | --- | --- | --- | --- |
| people and moving parts | 4.0 / 0.2 | 3.7 / 0.2 | 4.0 / 0.2 | 4.0 / 0.2 | 3.9 / 0.2 | 4.1 / 0.2 |
| shade in corners (with the one depth) | 2.1 / 2.7 | 1.8 / 3.7 | 2.3 / 3.8 | 2.1 / 9.4 | 2.1 / 3.8 | 2.2 / 7.5 |
| shadow of the sun | 1.7 / 6.8 | 1.3 / 6.0 | 1.8 / 9.1 | 1.4 / 9.1 | 1.7 / 9.3 | 1.5 / 10.0 |
| shadows of the lamps | 1.0 / 0 | 0.8 / 0 | 3.0 / 1.2 | 4.0 / 2.4 | 4.5 / 2.5 | 4.1 / 2.6 |
| model | 0.7 / 3.0 | 0.6 / 3.5 | 1.3 / 6.3 | 0.8 / 8.8 | 1.1 / 6.2 | 0.9 / 7.6 |
| glass, water, shots | 0.7 / 0.3 | 0.6 / 0.7 | 0.9 / 0.2 | 0.7 / 0.9 | 0.9 / 0.2 | 0.7 / 0.8 |
| bloom, colours, edges | 1.0 / 0.2 | 0.8 / 2.3 | 1.1 / 0.2 | 1.0 / 2.9 | 0.9 / 0.2 | 1.1 / 2.5 |
| until the card is done, as it is | 14.8 | 19.3 | 22.8 | 36.6 | 23.9 | 33.8 |

- Three steps go over nearly the same corners and take most of the card's time: sun, corners, model. From 512 x 512 to 4K, 66 times as many dots, they grow by nothing (sun) to 2.5 times: so it is the
  corners, and in 4K finer meshes are taken too (`simpler.rs` goes by the size on the screen).
- What the sun's shadow and the picture leave out (parts that nobody sees, and parts too small to be seen) counts in 4K too. Until the card is done, 4K, with everything drawn and as it is now: close
  by 19.3 and 18.3 ms, halfway 36.6 and 34.5, all in view 33.8 and 22.5 (a second run on 2026-12-28: 19.7 and 19.7, 37.5 and 38.9, 34.6 and 26.2). So it saves a quarter to a third with all of it in
  view, and nothing one can measure close by and halfway.

**What "shade in corners" is made of, 4K, the same test with the card waited for after each part (2026-12-28), close by / halfway / all in view:** drawing all solid parts once for their depth and
normals 3.9 / 6.9 / 4.1 ms, the shade itself 0.4 / 2.8 / 2.7, the mirrors on walls 0.8 / 1.6 / 0.8, the short shadows 0.2 / 0.3 / 0.2. In 512 x 512 the first is 3.1 / 4.1 / 3.2. So most of this step
is corners again. The model needs that depth: without it every covered dot would be lit as well.

**TRIED 2026-12-28, no gain, left out (D5): the bones of a corner read once in the sun's shadow** and not three times (`depth_skinned.vert`). The sun's shadow, whole step on the card, mean of four:
close by 5.7 and 5.7 ms, halfway 7.0 and 6.4, all in view 3.6 and 3.6 (once, three times): the driver does it itself already, and the rest is chance. With no bones at all it would be 4.3 / 4.6 / 3.7.

**What stays after D5.** No single part stands out any more: the sun, the corner shade and the model go over the same corners, about 6 to 10 ms each. Less time only comes from fewer corners (coarser
meshes sooner, which one can see) or a coarser shadow of the sun (a setting of the game).

**MEASURED 2026-12-31: the same again with finer clocks, 4K, all in view, alone on the PC.** In the middle 24 to 27 ms (three runs), 17.4 to 18.0 with the pictures drawn in a row.

- The card is the limit: it works about 19 ms for a picture, at full clock (2745 MHz), with little coming from main memory. The program waits 9 to 11 ms of each picture for it.
- Counted: one pass over the model is about 8 million triangles, 5.0 of them people (20,236 copies in 1,368 orders, about 824 triangles each, in the levels that the game's own rule gives) and 3.0 the building. It is gone
  over for the normals, for the parts of the sun's shadow and for the picture.
- **The step "rubble comes to the card" is no work of a standing picture**, though the table of the trace gives it 0.8 to 6 ms of the program and as much of the card. In it `Debris::comes` brings the rubble to the card, in small turns during
  the first pictures, and the table is the mean of all pictures with those in it. On the theatre of Anno 117 it is 5.9 / 5.9 ms in that mean, and the slowest of 100 pictures took 182 ms, 272 at most. INFERRED: those are the same pictures; the clock does not say
  which turn was the long one. Who reads the table: compare it with "each in a row".
- Others for comparison, in the middle / in a row: charcoal burner 7.9 / 6.8, residence of tier 1 7.6 / 5.0, theatre 18.1 / 8.4, large Colosseum (4,161 people) 12.9 / 10.5.
- So for the Hippodrome what is left is the people on the program's side (3.8 to 5.1 ms, files of `shows`) and fewer triangles, which the game's own rule does not give.
- **Tried and taken back, 2026-12-31, by drawing (Opus 5.6, Medium):** the table of own times as a list instead of a map, and nothing worked out for people who are out of sight and whom nobody hangs on. Every movement stayed the same (11 openings of 10 files of both games, three runs each, the same people in both versions, at rest and with some of them held), but the gain is within the noise: where everybody on the Hippodrome is took 2.64, 2.74 and 3.89 ms before and 2.33, 2.58 and 4.74 ms after, of a picture of 24 ms. Alone on the PC, 1,080 walkers, without drawing. Not measured: a whole picture, and a picture in the middle of a show. Left to try: threads that stay, and one pose for people with the same clip at the same time.

## Opening, told by the program itself (2026-12-27, D2)

Every opening writes one line into the journal, `OPENED <file> in N ms`, with its parts in ms: they do not overlap and add up to N, from the click until the first
picture is on the screen (`rust/app/src/opening_times.rs`). Each picture that took 50 ms or more, and at least twice the usual, writes `LATE picture` with what it waited for
(`pace/late.rs`; at most 40 an object); a window that gives no answer for 50 ms or more while an object opens writes `LATE window`. `--check <file> --steps N --short` prints all steps.

Measured with a tour of the window on no screen (`quietly.exe unseen`), each object twice in one run, 3 s between two. The column "shaders" is the driver building programs; it is
taken out of the other columns. "waited" is the reader's model waiting for the thread that draws, and the object before going.

**The driver knows the shaders already (the usual case), Anno 1800.** No late picture and no late window in all 14. A compiler of another chat ran beside it in 44 of 67 looks,
so single figures can be too high.

| Object | In all | Files read | People, joints | Waited | Scene made | Shaders | First picture |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `agriculture_colony01_06`, first | 1095 | 829 | 42 | 4 | 102 | 82 | 36 |
| `agriculture_colony01_07`, first | 587 | 245 | 127 | 39 | 68 | 78 | 30 |
| `agriculture_colony01_08`, first | 386 | 132 | 23 | 35 | 86 | 67 | 44 |
| `agriculture_colony01_10`, first | 512 | 214 | 64 | 41 | 86 | 70 | 35 |
| `food_colony01_03`, first | 518 | 163 | 126 | 32 | 96 | 70 | 30 |
| `food_colony01_04`, first | 369 | 123 | 60 | 30 | 59 | 63 | 34 |
| `food_colony01_05`, first | 481 | 124 | 105 | 29 | 98 | 90 | 36 |
| `agriculture_colony01_06`, again | 333 | 98 | 39 | 31 | 74 | 59 | 33 |
| `agriculture_colony01_07`, again | 396 | 123 | 74 | 33 | 62 | 75 | 29 |
| `agriculture_colony01_08`, again | 492 | 136 | 22 | 45 | 112 | 137 | 40 |
| `agriculture_colony01_10`, again | 399 | 127 | 62 | 37 | 76 | 62 | 36 |
| `food_colony01_03`, again | 486 | 155 | 110 | 31 | 99 | 62 | 29 |
| `food_colony01_04`, again | 342 | 114 | 46 | 31 | 54 | 65 | 33 |
| `food_colony01_05`, again | 493 | 128 | 96 | 31 | 104 | 94 | 40 |

**The driver knows the shaders already, Anno 117.** A compiler ran beside it in all 72 looks: the figures are too high, the order of the parts is what counts.

| Object | In all | Files read | People, joints | Waited | Scene made | Shaders | First picture |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `theatre_01`, first | 3228 | 1193 | 268 | 9 | 1277 | 389 | 91 |
| `hippodrome`, first | 9620 | 2195 | 804 | 99 | 6348 | 83 | 92 |
| `theatre_01`, again | 1474 | 325 | 142 | 255 | 605 | 88 | 60 |
| `hippodrome`, again | 8307 | 2074 | 712 | 122 | 5221 | 83 | 95 |

The longest steps of the Hippodrome, first and second opening:

| Step | First | Again | Which thread, today |
| --- | --- | --- | --- |
| corners and shaders onto the card (building the shaders taken out) | 1,867 | 1,520 | draws |
| pieces | 1,186 | 1,164 | draws; needs no card |
| still parts and their simpler meshes | 1,034 | 1,012 | reads |
| textures onto the card | 1,015 | 660 | draws |
| colours, names, cuts, ways in | 973 | 885 | draws; needs no card |
| finding the parts | 625 | 621 | reads |
| what moves | 420 | 371 | reads |

**Why opening an object freezes, then:**

1. Shaders the driver does not know: 4 to 10 s with any object, also the smallest (next table).
2. Otherwise only with big objects: "scene made" runs on the thread that draws, and nothing moves on the screen meanwhile: 5.2 and 6.3 s with the Hippodrome, 0.6 and 1.3 s with `theatre_01`, 0.05 to 0.11 s with the
   seven small ones. "Files read" and "people" (0.15 to 3.0 s) run on the reader's thread, and the object before goes on moving.
3. The window itself gave its answer all the time, but for once 51 ms (`theatre_01`).

After the opening the Hippodrome had 32 and 34 more pictures of 50 to 119 ms in the 50 s or so that each opening was shown (usual 15 to 40), 59 of the 66 mostly "movement"; `theatre_01`
two the first time (70 and 91 ms), none the second. With the compiler beside it; D5 looks at it.

**The driver knows none of them.** The same openings with the driver's store of built programs out of reach (`USERPROFILE` led elsewhere, by mistake at first). INFERRED: so it is at the first start of a
version whose shader texts are new. A compiler ran beside it in 104 of 170 looks.

| Object | In all | Files read | People, joints | Waited | Scene made | Shaders | First picture |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `agriculture_colony01_06`, first | 7513 | 791 | 53 | 9 | 616 | 5347 | 697 |
| `agriculture_colony01_07`, first | 6152 | 132 | 74 | 47 | 463 | 4657 | 778 |
| `agriculture_colony01_08`, first | 6580 | 124 | 29 | 40 | 459 | 5179 | 749 |
| `agriculture_colony01_10`, first | 7026 | 139 | 74 | 38 | 482 | 4793 | 1500 |
| `food_colony01_03`, first | 6906 | 173 | 309 | 37 | 562 | 5116 | 709 |
| `food_colony01_04`, first | 6299 | 177 | 108 | 58 | 630 | 4899 | 427 |
| `food_colony01_05`, first | 8465 | 154 | 104 | 40 | 500 | 6886 | 782 |
| `agriculture_colony01_06`, again | 5833 | 98 | 49 | 45 | 467 | 4434 | 741 |
| `agriculture_colony01_07`, again | 6394 | 125 | 80 | 42 | 483 | 4843 | 821 |
| `agriculture_colony01_08`, again | 6216 | 138 | 78 | 57 | 483 | 4618 | 842 |
| `agriculture_colony01_10`, again | 5877 | 118 | 67 | 51 | 455 | 4511 | 675 |
| `food_colony01_03`, again | 6459 | 149 | 137 | 38 | 500 | 4926 | 710 |
| `food_colony01_04`, again | 6209 | 114 | 62 | 42 | 446 | 5124 | 421 |
| `food_colony01_05`, again | 9391 | 145 | 121 | 45 | 659 | 7400 | 1021 |
| `theatre_01`, first | 13056 | 757 | 263 | 50 | 1171 | 9754 | 1060 |
| `hippodrome`, first | 17607 | 2191 | 838 | 103 | 5616 | 4567 | 4290 |
| `theatre_01`, again | 9659 | 299 | 129 | 271 | 948 | 7168 | 844 |
| `hippodrome`, again | 14777 | 1818 | 609 | 114 | 5112 | 4093 | 3031 |

- There shaders are 26 to 82 of 100 parts of an opening. A little after the first picture (that build still counted the time from too early) the picture stands still once more: 1.1 to 1.6 s with small objects, up to 2.3 s with `theatre_01` and the
  Hippodrome. With small objects it is one single program, built in "movement" (which one is UNKNOWN). `LATE window` never came: the window answers, the picture stands still.
- With the store within reach that second halt was not there in any of the 14 openings of Anno 1800.

**A hundred openings, one after the other** (measured by `checks`, 2026-12-27; program of main `cf04ac9`, `anno_bench leaks`, a window on no screen; ten objects of both games ten times over, `theatre_01`
and the Hippodrome among them, 1.1 s each; means of each round, just before the next object is asked for). This is the "before" for the mends of D3.

| Round | Memory, MB | Card, MB | Handles | Threads | Middle opening, ms |
| --- | --- | --- | --- | --- | --- |
| 1 | 3,998 | 2,000 | 550 | 34.4 | 354 |
| 2 | 4,530 | 1,903 | 546 | 31.4 | 375 |
| 3 | 4,534 | 1,903 | 535 | 25.1 | 381 |
| 4 | 4,614 | 1,953 | 535 | 25.0 | 390 |
| 5 | 4,750 | 1,891 | 535 | 25.6 | 279 |
| 6 | 4,811 | 2,017 | 535 | 27.1 | 309 |
| 7 | 4,829 | 2,008 | 535 | 25.7 | 272 |
| 8 | 4,829 | 2,017 | 535 | 25.1 | 257 |
| 9 | 4,829 | 2,024 | 535 | 25.1 | 268 |
| 10 | 4,946 | 2,014 | 535 | 25.4 | 240 |

- From round 2 on one opening adds 5.1 MB of memory, in steps and not evenly; card +1.75 MB (within what one object varies by itself), handles and threads nothing. Highest before a next object: 6,962 MB (Hippodrome).
- No leak in opening objects (`checks`, 2026-12-27, same program): the ten objects without shows, 118 openings in 13.5 minutes: memory 5,053 to 5,257 MB from round 4 to 11 with no rise, card 2,412 to 2,448 MB (the last
  round, only partly run: 2,142), handles 535 to 537, threads 25 to 27, middle opening 297 ms in round 2 and 231 in the last. The run of 100 openings before it played a random show with each opening; most likely files are kept for each
  kind of show (INFERRED; which ones was not measured). A run of an hour: below, 2026-12-29.
- The times are a hint only: the queue held the job back for 124 s.

**First mend (D3, 2026-12-27): the next object is made beside the one that is shown.** `Card::new` and `Scene::new` run on a thread of their own with a context of their own
(`rust/app/src/next_scene.rs`); the object before goes on moving, then the two are exchanged. OURS: the games leave out what is not there yet and never make a whole scene at once.
It makes no opening shorter. The same tour as for D2, on no screen; a compiler ran beside 2 of 126 looks, so "in all" cannot be compared with the tables of D2:

| Object | In all, ms | Its scene made in, s | The picture stood still before, s | Longest halt of the object before now, ms |
| --- | --- | --- | --- | --- |
| `theatre_01`, first | 1,891 | 1.0 | 1.3 | none of 50 or more |
| `hippodrome`, first | 7,923 | 5.4 | 6.3 | 372 (3 late pictures) |
| `theatre_01`, again | 1,534 | 1.1 | 0.6 | 160 (5) |
| `hippodrome`, again | 7,567 | 5.4 | 5.2 | 280 (4) |

- Another object asked for meanwhile: only the last one is shown; the one that is being made is made to its end first and then thrown away (a bakery asked for after the Hippodrome waited 3.8 s for it).
- Orders for the new object (a show, a film, parts) wait for it; mouse and keys move the old one; light, V-sync and names go to whoever is shown. Seen in a tour (2026-12-28): two orders for a show and six for a picture, given while the Hippodrome was made, were all carried out on it; an assembling show played there (that it was the one asked for and not the random one is not told by the journal).
- When there is no room for both, the one before goes first, as it was until now. The journal says it (`MADE BESIDE`, `MADE ALONE`) with the numbers. Measured on the card, window of 3840 x 2000: bakery 2.5 GB with
  220 MB of pictures and corners, `theatre_01` 3.4 with 506, Hippodrome 5.7 with 1,611. Memory of the program (working set) at most 5.2 GB in that tour.
- OPEN: a driver that knows none of the shaders holds the thread that draws too, whatever thread asks it: single halts of 0.3 to 2.9 s (three objects, a compiler beside 62 of 64 looks), up to 5.0 s in a run of `checks`, and once more 1.1 to 1.2 s for
  one program some 3 s after the first picture. Before, the picture stood still for all of it, 4 to 10 s.
  WRONG, 2026-12-28, that this is a first start: in those runs the driver had no store at all, for the folder it lies in (`AppData/Local/NVIDIA` below USERPROFILE) was missing. With an empty
  store (`agriculture_colony01_06`, then `_07`, Anno 1800) only the first object of all pays: 6.8 s in all, the next one 0.6 s without a late picture. A second run: 6.4 and 0.5 s; the house at the start halts
  for up to 0.8 and 1.0 s while the driver ends its shaders. Meanwhile a second process of ours built shaders for 6 s: no picture of the first was late. NOT BUILT: a process that fills the store ahead. It would save
  time only once for each new version, and only when the user waits 6 s before the first object.
- **Shaders ahead, 2026-12-29** (`rust/app/src/ahead.rs`): once a game's list is read, a thread with a context of its own draws the small house of the start page as that game would, on 256 x 256 dots that nobody sees, and lets the driver
  build what other objects ask for (`Renderer::prepares`): the texts go by the game, not by the object. It ends when an object is opened, another game is chosen or the program is closed; the journal says `AHEAD <game>: N shader programs in S s`. A file
  (`browser-cache/shaders-<game>.list`) tells for which driver and which build of the program it came to its end: then it is left out. It says so for good: when the driver throws our shaders out again (its store is full), the first object is as slow as before.
  It ends with the first object that is opened after the game was read, also when that click came before the list was complete (`begins`, *opened*).
  Cause of the old wait: the house of the start page had begun shaders for the next object before, but without the texts that are read from the games' files since; no object ever asked for those.
  Tour `ahead` on no screen, one run each, each with an EMPTY store of the driver (NVIDIA 621.47); ms from the click to the first picture, of which shaders. Other chats' jobs ran beside.

  | Object | Before | Now |
  | --- | --- | --- |
  | `agriculture_05` (1800, first object; the thread had built 34 of 47) | 12,021 / 7,735 | 5,423 / 430 |
  | `heavy_06` (1800, second) | 1,487 | 1,603 |
  | `pasture_wool` (117, first) | 10,486 / 8,064 | 4,423 / 236 (two trials: 2,428 and 2,755) |

  Pictures of 100 ms and more in that tour: 23 before (14.4 s together, longest 2.9), 4 now (1.6 s together, longest 0.5).
  With a store that knows the shaders (each program with a store of its own, runs by turns), first object of each game opened 3 s after its list was there: before 2,382 and 1,641, then 2,186 and 1,481 ms;
  now 1,634 and 1,530, then 2,549 and 1,593: no difference that stands out of the scatter.
  Who clicks while it still builds (tour `ahead_hurry`, `pasture_wool` 6 s after the program began, an empty store): 9,613 ms now, 1,089 of it waiting for the thread to let go; 15,961 before.
  Closed while it builds (tour `ahead_shut`): it ends with code 0 within a second.
  Memory on the start page, nobody clicking, a known store (tour `ahead_idle`, working set at the end, MB, new and old program by turns): in a start that builds 601, 599, 594 against 556, 550, 554 before: about 45 MB
  stay until the program ends. WHAT IS KNOWN OF THEM, measured 2026-12-29 step by step in a test (working set, two runs a game): it is taken once and does not grow. The first round of building adds 313 to 339 MB to the empty
  test program, most of it while the scene is made; a second whole round adds 7 to 15, and squeezing our own heaps together gives back 0 to 5. So it is no leak, and nothing was found to free. INFERRED: the driver's own
  compiler and store; the test does not separate them from what our reader of the game keeps. The memory promised to the program (private) does rise with a second round, by 84 to 225 MB; in the program there is at most
  one round for each game in a run. From the second start on, where it is left out: 527, 523, 528 against 556, 531, 554: nothing more. The first run of each row (744 against 1,096; 641 against 823) is
  left out, it stands out in both programs. One Anno 1800 start page only; not measured: Anno 117's.
  **Found with it:** the store of this PC is full (1,025 MB, its limit), so the driver throws out what is oldest: the program before paid 8.5 to 9.2 s for `pasture_wool` in two of three runs with the usual store. Each test program of ours
  fills it too, so a measurement takes a store of its own (USERPROFILE to an empty folder with `AppData/Local/NVIDIA` in it).
  **How to measure it:** the store lies in `AppData/Local/NVIDIA` below USERPROFILE. Where that folder is missing the driver has none at all, and EACH object pays anew: that is no first start (I took it for one again
  for some hours). It is also kept per name of the program file.
  **TRIED, no gain, left out:** keeping the built programs ourselves (`glGetProgramBinary`) and handing them to the next context: 4,666, 1,518 and 2,755 ms with it, 5,495, 1,717 and 2,428 without. It helps only where there is no store.
- **SOLVED in v0.0.16 (it was OPEN on 2026-12-28; the mend stands below, "The threads of this mend"): with D3 the program kept memory with each opening** (`checks` and `drawing`; `anno_bench leaks`, seven farm buildings of Anno 1800, 14 rounds, 2 s each, a random show with each, on no screen).
  Private memory, MB, means of a round; card, handles and threads stay level in all:

  | Program | One opening adds | Round 2 | Round 8 | Round 14 |
  | --- | --- | --- | --- | --- |
  | v0.0.15 | +1.16 | 2,444 | 2,508 | 2,547 |
  | 75b45e9, `main` just before D3 | +0.54 | 2,759 | 2,795 | 2,834 |
  | 8a7114a, with D3 (measured by `drawing`) | +3.31 | 2,478 | 2,644 | 2,828 |
  | v0.0.16, with D3 | +3.90 | 2,845 | 3,154 | 3,218 |
  | a trial with two lasting threads, and other work in it (by `drawing`) | +0.26 | 2,866 | 2,921 | 2,919 |

  So it comes in with D3. That it is the new thread with a new context for each object is INFERRED from the last row.
- Once the window gave no answer for 0.37 s (`theatre_01` beside the Hippodrome, with a compiler running); not in the two tours after it. Why is UNKNOWN.
- Measured again by `checks` (2026-12-28, Anno 117, no shows, a full store of the driver, two rounds; a compiler beside a third of the time): longest halt while the next one is made, Hippodrome 473 and 265 ms (before, it
  stood still for about 5.2 and 4.2 s), `theatre_01` 111 and 118 ms (0.9 s). In all, before and after: Hippodrome 7.9 / 6.6 and 7.4 / 7.4 s, `theatre_01` 1.31 / 1.28 and 1.26 / 1.24 s: no slower. The 5.0 s above stand only
  for a driver without its store.

- **The threads of this mend made the memory grow (found by the lead in v0.0.16, mended 2026-12-28).** Each opening began two new threads that had a context of the card for a moment. Now two threads stay as long as the program
  (`Lasting` in `next_scene.rs`). `anno_bench leaks`, seven small objects of Anno 1800 with shows, 98 openings, 14 rounds, a window on no screen; only the threads differ between the last two:

| Program | One opening adds, MB | Memory in round 2, MB | in round 8 | in round 14 |
| --- | --- | --- | --- | --- |
| before D3 (`75b45e9`, measured by `checks`) | 0.54 | 2,759 | 2,795 | 2,834 |
| new threads each time (`8a7114a`) | 3.31 | 2,478 | 2,644 | 2,828 |
| two threads that stay | 1.23 | 2,463 | 2,529 | 2,617 |

  Shows are picked at random, which moves a round by some 40 MB; that alone makes the growth uncertain by about 0.4 MB an opening, so whether 1.23 is really more than the 0.54 from before D3 is UNKNOWN. The level says nothing:
  the same v0.0.16 stood at 2,378 MB in round 2 in one run and at 2,845 in another (why is UNKNOWN). That the driver keeps the memory for each thread is INFERRED: our own code keeps nothing for a thread that ends (scene and
  context go, no store of a thread is filled there), and with lasting threads most of the growth is gone. Card, handles and threads are level in all three.

  **Before v0.0.17 nothing grows** (`checks`, 2026-12-29; `main` 50fedc3 with window to 992c77d and shows to 5b66e6d, a quick build; the same seven objects, 14 rounds, 98 openings, builds and a hidden run of others beside it).
  One opening adds, from round 2 on: memory -0.03 MB, card -0.10 MB, handles -0.06, threads -0.02. **A run of four rounds cannot tell:** any three rounds in a row of this table give between -9.6 and +9.2 MB an opening, so the
  +5.01 of such a short run was noise. The gate needs `anno_bench leaks <exe> <folder> --rounds 14 --stay 2 --minutes 14`.
  **The level of v0.0.17 against v0.0.16** (`checks`, 2026-12-29, 04:59 to 05:21; both programs as installed, one after the other through `quietly unseen`, 14 rounds each, each with an empty shader store of its own).
  Mean of rounds 2 to 14: memory 2,804 MB and 2,906 MB, card 1,140 and 1,146 MB, handles 578 and 594, threads 28.6 and 31.2, middle opening 83 and 87 ms. One opening adds +0.79 and +1.21 MB (5 allowed): nothing grows in either.
  So v0.0.17 showed about 100 MB (4 %) more, but that is NOT proven to be the program: other chats drew beside almost the whole second run and only the last third of the first, and drawing beside can move the level by 130 to 200 MB.
- **An hour with shows: nothing grows** (`checks`, 2026-12-29, 03:29 to 04:29; the program of the lines above; `anno_bench leaks <exe> <folder> --rounds 60 --stay 8 --minutes 60`, the same seven small farm buildings of Anno 1800, a random show with each
  opening, on no screen; other chats built and drew beside it). 155 objects, 22 whole rounds. One opening adds, from round 2 on: memory -0.11 MB (5 allowed), card memory +0.07 MB (5), handles -0.00 (1), threads -0.00 (0.3). Means of round 2 and
  22: memory 2,767 and 2,883 MB (highest 2,964 in round 8), card 1,132 and 1,127 MB, handles 594 and 592, threads 30.6 and 29.9. Memory rises until about round 8 and stays there. The middle opening took 77 to 105 ms, the last round 83.
  NOT CHECKED: an hour with Anno 117, with large objects, or with a scene of many buildings. (Large objects and Anno 117: the next part.)

**v0.0.18 with large objects, building and a mod: nothing grows** (`checks`, 2026-12-30, 04:41 to 06:10; the installed program, copied; Anno 117; each run at most 14 minutes, on no screen, with settings of its own; other chats
built, tested and drew beside all of them, up to four at a time). Private memory and card in MB, means of a round:

| What was repeated | Rounds | Memory | Card | Handles | Threads |
| --- | --- | --- | --- | --- | --- |
| Six objects with shows: `coliseum_large_02`, `tavern_01`, the Hippodrome, `theatre_01`, `residence_tier02_01`, `forum_01` | 12, 75 openings | 7,069 in round 2, 7,324 in 12 | 3,989 and 3,996 | 604 and 599 | 34.7 and 30.7 |
| The chain Porridge with its carts (25 objects), "Build on one ground", a Bakery placed eight times (six in a pulled row), one taken away, Undo | 9 | 5,403 in round 2, 5,442 in 9 (highest mean 5,540) | 2,908 and 2,819 | 596 and 595 | 31.6 and 31.1 |
| A mod's folder (`large_winery`, by its author) opened, closed, the Sheep Farm between | 23 | 5,062 in round 2, 5,213 in 23 (between 5,062 and 5,461) | 2,942 and 3,053 | 604 and 592 | 37.4 and 30.1 |
| All of that in one round, with longer waits | 4 | 5,457 to 5,465 with the mod open, 5,341 to 5,397 with it closed | 3,034 and 3,025 | 593 | 30 |

- First row: from round 2 on one opening adds 1.64 MB of memory (5 allowed), card +0.62 (5), handles -0.04 (1), threads -0.03 (0.3). Rounds 3 and 11, 7,243 and 7,183 MB, show how much of that is chance.
- In the third row the memory is no higher in round 20 (5,121 MB) than in round 4 (5,098).
- The Hippodrome needs up to 11.2 GB of private memory and 6.2 GB of the card, and opens in 1.9 to 3.1 s; the Amphitheatre up to 8.3 and 4.2 GB, in 1.1 to 2.6 s.
- **v0.0.17 with the same six objects, for comparison** (2026-12-30, 16:41 to 16:55; 72 openings, 12 rounds; other chats drew beside it, which alone moves the level by 130 to 200 MB): memory 6,913 MB in round 2 and 7,086 in
  round 12 (between 6,891 and 7,959), card 3,852 in round 3 and 3,979 in 12 (between 3,852 and 3,993), handles 589 and 582, threads 33.2 and 27.5. One opening adds 0.74 MB of memory, about 1.2 of the card, and no handle or
  thread. So neither version grows, and the level of v0.0.18 (7,069 and 7,324 MB) is 156 to 238 MB higher, about as much as chance explains: no difference is claimed. The run itself ended with `card MB grow by NaN`: Windows
  did not tell the card's memory once, at the end of one object in round 2, and the tool made no mean of that round. It now takes the mean of what was told and says how often nothing was (`rust/bench/src/leaks.rs`).
- NOT CHECKED: Anno 1800 with large objects, and an hour in one go.

**Both games by turns, before v0.0.20: nothing grows but perhaps the private memory, and three rounds are too few to say** (`checks`, 2026-12-31, 22:11 to 22:26; main with the branches of all helpers that wait for a merge; on no
screen, with settings of its own; other chats built beside it). One round: in Anno 1800 three large objects (`heavy_04`, the palace, `heavy_10`), then the chain Bread as a scene and "Build on one ground"; in Anno 117 the
Hippodrome, `theatre_01`, `forest_wood`, then the same with Porridge. The queue ended the run after 15 minutes, in round 4. No step went wrong, nothing stopped. In MB, always at the same moment, the end of the half:

| | Round | Private | In use | Card | Handles | Threads |
| --- | --- | --- | --- | --- | --- | --- |
| Porridge, Anno 117 | 1 | 5,936 | 3,058 | 2,596 | 618 | 32 |
| | 2 | 6,049 | 2,666 | 2,596 | 618 | 31 |
| | 3 | 6,139 | 2,363 | 2,827 | 618 | 31 |
| Bread, Anno 1800 | 2 | 4,752 | 3,298 | 1,227 | 618 | 31 |
| | 3 | 4,829 | 2,863 | 1,249 | 618 | 31 |

- Private memory is 77 to 113 MB higher in each round. OPEN: whether it goes on. In the hour of 2026-12-29 it rose until about round 8 and stayed there; at the third large object of Anno 1800 it did not rise (4,378, 4,508 and
  4,484 MB in rounds 2 to 4). The hour on the program that becomes v0.0.20 decides it: 12 rounds.
- The highest moment is the Hippodrome opened after the scene of Anno 1800: 12.0 GB private, 6.1 GB in use, 6.0 GB of the card, for about 20 s.
- How: `quietly unseen --long` with the tour `hour_both.txt` (the chat folder of `checks`), Windows asked every 10 s from outside. The first four minutes were not measured.

**Second mend (D3, 2026-12-28): which corners each block of a model has is found by all cores.** `Reach::new` (`rust/render/src/reach.rs`) sorted the corners of every block; now a list of who was seen last does it
without sorting, and the blocks are shared out among the cores (`rust/render/src/cores.rs`, from 100,000 corners on; below that one core does it). `Alike::new` (`gather.rs`) goes the same way, without a gain that shows.

| Object | Corners used by its blocks | Before, ms | After, ms |
| --- | --- | --- | --- |
| `hippodrome` (117), two runs | 7,136,563 | 890 and 1,129 | 52 and 58 |
| `theatre_01` (117) | 512,140 | 60.6 | 5.4 |
| coal | 41,474 | 4.6 | 1.1 |
| estate | 8,812 | 1.2 | 0.4 |
| fountain | 313 | 0.21 | 0.06 |

- Old and new ran one after the other in the same program and gave the same answer in all six runs. Other runs of the old way alone took 720 to 734 ms for the Hippodrome.
- `Alike::new`, Hippodrome: 137 to 141 ms before, 175 to 219 after, in different runs with other work beside: no gain is claimed. NOT CHECKED: a whole opening in the window, before and after.

**TRIED 2026-12-28, no gain, left out (D5): the copies of a block as one draw in the sun's shadow, as both games do it** (`InstanceCount` in `model_culler.fx`; ours has one draw for each copy).
Hippodrome, 3840x2160, alone on the card, old and new by turns, six measurements each, the middle one in ms of the card:

| View | whole step, a draw for each copy | copies joined | the draws alone (one triangle each) | joined |
| --- | --- | --- | --- | --- |
| close | 5.52 | 5.42 | 2.16 | 1.42 |
| halfway | 6.26 | 6.24 | 1.90 | 1.36 |
| all in view | 3.49 | 3.65 | 1.46 | 1.33 |

The draws get cheaper by themselves, but the card does them while it is still busy with the corners, so the step does not get shorter. The pictures were the same in 72 views of both games.
So the "draws" of the D5 table are no part that can be saved: only fewer or cheaper corners help. A pixel stage without holes would save 0.3 to 0.7 ms (measured, not built).

**TRIED 2026-12-28, never used, left out (D5): a pixel stage that asks nothing, for what casts a shadow and has no holes.** Built, and by its settings
nothing of the Hippodrome is without holes: all 24,450 draws of a part have a limit above 0. Anno 117 tests every caster against the alpha of its texture, walls too
(`rust/files/src/casters.rs`, `limits`: its own limit or the usual one). So old and new took the same time (3840x2160, by turns: 5.8 and 5.9 ms close, 6.3 and 6.6 halfway, 3.8 and 3.7
with all in view), which says nothing about the shader itself. To know which textures really have no hole, the alpha of each would have to be read while the object opens; the
most that can come of it are the 0.3 to 0.7 ms above, measured with no holes at all. Not worth it while the corners cost 5 ms.

**TRIED 2026-12-28, no gain, left out (D3): all meshes of an object read ahead by all cores.** Three openings each way by turns, `--check`, the same picture:
the step "still parts and their simpler meshes" of the Hippodrome took 784, 961 and 935 ms with it and 783, 922 and 941 without, and the reading itself 43 to 46 ms more.
Reading the finest meshes is not what that step waits for. `theatre_01` and `heavy_06`: no difference either.

**Third mend (D3, 2026-12-28): the simpler meshes of what stands still are made by all cores.** `Stills::add` only notes what a part needs;
`Stills::makes` (`rust/app/src/stills.rs`) makes all of them at once when the object is whole. What puts a mesh into its place moved from `model.rs`
to `rust/app/src/putting.rs`: it reads the looks and writes only its own lists, so two cores never touch the same thing. Hippodrome, `--check --steps`, five
openings each way by turns, profile `quick`, the step "still parts and their simpler meshes" in ms: before 824, 738, 734, 772, 782 (middle 772),
after 564, 521, 590, 770, 532 (middle 564). The whole opening varies by 3 s from run to run, so no gain can be told from it.
**TRIED the same day, no gain, left out:** writing the corners into room that is made before (772 to 949 ms against 787 to 1,105).

**A whole production chain** (`checks`, 2026-12-29, about 18:07, `main` 9b61069 without the carts, a quick build, `--check --chain <guid>
--steps 2 --times` through `quietly look`, two starts of each; the figures are of the second start). Anno 1800, the two Cigars chains
(500018 and 500914, 768 objects on one ground, most of them fields):

| Chain | First opening | Second opening | Memory at most, first / second opening | A picture in 4K, the middle one | The slowest of 100 |
|---|---|---|---|---|---|
| 500018 | 3.3 s | 2.6 s | 3,015 / 3,557 MB | 7.3 ms | 44 ms |
| 500914 | 3.6 s | 3.0 s | 3,206 / 3,657 MB | 8.1 ms | 51 ms |

The longest step is finding the parts (1.3 s of the first opening). The memory is the highest since the start of the program, so
the second figure also holds what drawing the first model took; the first model is gone before the second is opened. **Nothing stays taken**
(18:13 to 18:23, `--steps 8`, chain 500018 opened eight times in a row in one program, looked at four times a second): while it stands the
program holds 2,627 MB in the first round and 2,650 to 2,830 in the others, without a rise; between two openings it falls to 1,030 to 1,630 MB;
the highest is 3,053 MB after the first opening and 3,353 from the fourth to the eighth; 315 to 319 handles while it stands (up to 334 for a moment while it opens). NOT proven: that the slow pictures (20 to 35 ms in "people and moving parts") are the program's own; builds of
other chats took the processor beside it. NOT measured: the same with the carts, and Anno 117.

## From the start to a list one can use (F21, F23, 2026-12-28)

From the start of the program until the asset list is filled, told by its journal; window on no screen, 1900 x 1000. "cold": the archives thrown out of Windows' memory
before each start; "warm": as they are. The program before and the one after ran in turns, 3 rounds; the average, and in brackets the slowest.

| | before, cold | after, cold | before, warm | after, warm | most memory, before | after |
|---|---|---|---|---|---|---|
| Anno 1800, 25,149 rows | 2.55 s (2.92) | 1.95 s (2.22) | 2.09 s (2.29) | 1.89 s (2.01) | 1,081 MB | 1,197 MB |
| Anno 117, 38,079 rows | 2.98 s (3.15) | 1.82 s (2.07) | 2.29 s (2.37) | 1.53 s (1.59) | 827 MB | 865 MB |

Other chats' jobs ran beside it, so single starts differ by up to 0.4 s; old and new ran in turns.

**The largest part that could go** was the question which files each object names (`extract/named.rs`): 0.5 s and 1.2 s, and it began only when the catalogue was read.
- It is read beside the catalogue now (`Shelf::read_told`, `extract::said`). That nobody knows the objects yet costs little: they reach 9,928 of the 11,332 .cfg and
  .prp of Anno 1800 and all 19,444 of Anno 117.
- The file names are taken from the text without a tree of its elements (`extract/needs.rs`, `named`): 148,547 and 403,229 names, the same as by the tree in every file.

- An archive stays open for the thread that reads from it (`in_open` in `archive.rs`): it was opened anew for each of the 19,444 files. Whoever reads many files gains by it:
  taking out all of Anno 117's buildings (11,018 files, 18.1 GB) 13.6 -> 12.7 s and the production folder of Anno 1800 (8,429 files, 2.7 GB) 5.7 -> 4.8 s, the second run of
  each; "Check archives" 1.9 -> 1.1 s and 1.8 -> 1.4 s. What was taken out is the same in every byte.

Proof that the list is the same: the whole list of each game written out before and after (section, name, label, number, all files of each row): equal in every byte.
Who asks without the window (`--ask`, `--check`, `--extract`) does not read this. NOT measured: another computer, a slower disk; "cold" does not empty the disk's own memory.

**The memory it cost, and most of it back (F23).** Same measure, F21 against F23, 3 rounds in turns in the same run as the table before:

| | F21, cold / warm | F23, cold / warm | most memory: before F21 | F21 | F23 |
|---|---|---|---|---|---|
| Anno 1800 | 1.95 / 1.89 s | 1.84 / 1.77 s | 1,081 MB | 1,197 MB | 1,107 MB |
| Anno 117 | 1.82 / 1.53 s | 1.70 / 1.62 s | 827 MB | 865 MB | 814 MB |

The times of the two are the same within what single starts differ by; the memory is not.

- An archive can hold many files in one piece. Where the piece is packed it has to be read whole. Four pieces of data8.rda are not packed, and one of them holds 1,866 .cfg in 41.8 MB: it
  was in memory whole while they were read. A file of such a piece is read alone now (`archive.rs`).
- The names that the files say (148,547 and 403,229) were kept as a text each; each different name is kept once now (`extract/named.rs`).
- Why Anno 1800 stays about 25 MB over the old peak: the files are read while the catalogue is in the making, by all cores at once. The 16 largest of its files are 11 MB (Anno 117: 21 MB); the
  rest is the names. Not taken apart further.
- What is left of the time in Anno 117: 19,444 .cfg and .prp (706 MB) are read and searched, 0.5 to 1.0 s on a busy machine; the catalogue is 0.26 s (texts 0.08, assets 0.07). Mended there:
  sorting the files by their place in the archives copied two texts for each comparison. What that brings is not in the table.

Taking out files uses the same reader: 8,429 files of Anno 1800's production folder, 416 of them out of such pieces, are the same in every byte, and "Check archives" of Anno 1800 tells the same.

## Where v0.0.19 is slow (C13, 2026-12-30)

**Measured by `checks` in the journal of the program that the user used himself** (`logs/debug.log` of the main folder; lines `OPENED`, `LATE picture`, `AHEAD`), 2026-12-30, 20:57 to 21:29, on the real
screen, RTX 4090, driver 621.47. Builds of other chats ran beside it on half of the cores, so the seconds are too high by an unknown share. The measurement without a window, alone, follows below when it has run.

| What one feels, the worst first | How often in 32 minutes | How long | Owner |
| --- | --- | --- | --- |
| An object or scene takes long to open | 37 of 37 openings | 3.2 to 11.4 s, 5.1 in the middle, 233 s together; 60 % of it is "shaders" (42 to 63 programs, 1.7 to 7.5 s each time) | drawing |
| The picture before stands still while the next one is made | 81 late pictures | 91 s together, the longest 5.3 s ("drawing" or "to the screen": the driver holds the thread that draws) | drawing |
| One more stop 1 to 6 s after the first picture | 35 late pictures | 26 s together, 0.6 to 1.1 s for nearly every object; `movement`, wanted at `render/src/early.rs:52` (`Early::begin`) | drawing |
| All other stops of 50 ms and more | 28 | 4.4 s together, the longest 1.9 s (`early.rs:52` once more) | drawing |

- **PROVEN, by the same journal: nothing that was built is used again.** Four scenes opened one after the other (21:19:18, 21:19:25, 21:19:29, 21:19:33) paid 3,144, 3,162, 3,589 and 3,051 ms for the same number of programs,
  60. The program before (v0.0.18, 19:17, Anno 1800) paid 83 ms for 31. So "only the first object of all pays" ("Opening, told by the program itself", correction of 2026-12-28) holds for an empty store and NOT here.
- **PROVEN: Anno 117's shaders were not built ahead** in this version: the only line is `AHEAD Anno1800: 48 shader programs in 19.0 s` (20:57:11). He came to Anno 117 through a mod ("From outside the game", 20:57:18) and opened an
  object at once; with the first object `ahead.rs` stops for good.
- **INFERRED: the driver's store takes nothing new, because it is full.** `AppData/Local/NVIDIA/GLCache` holds 1,025 MB, its limit as found on 2026-12-29; its newest file is of 21:00, while programs were built until 21:29. The
  trial that decides it (the same three objects with a copy of the full store and with an empty one, twice each) waits for its turn.
  **WRONG, 2026-12-30, 21:43: the full store is not the cause.** The trial ran at 21:31 to 21:38 (v0.0.19, Anno 117, no window on a screen, no mods; ms of shaders for the five openings of one start:
  `coast_sardines`, `forest_coal`, `coast_mackerels`, then the first two again; other chats' jobs ran beside in the second round):
  | store | first start | second start |
  |---|---|---|
  | copy of the user's, 1,020 MiB | 4,654 · 77 · 66 · 137 · 59 | 107 · 70 · 123 · 272 · 229 |
  | empty | 9,843 · 105 · 97 · 157 · 57 | 798 · 781 · 382 · 340 · 689 |
  So with the full store only the first object pays, as "Opening, told by the program itself" says. The user's `forest_coal` paid 3,227 ms at 21:05. PROVEN too, from the user's journal: started anew at 21:41, the same program with
  the same store (1,020 MiB) paid 1,821 ms for the first tree and then 154, 146, 79 and 136.
  What is left: in the ONE session from 20:56 to 21:29 nothing built was found again, not even 4 s later in the same process, and the store's newest file was of 21:00. UNKNOWN why. NOT tried: the mods that were laid over in
  that session (Temple of Jupiter, 117 Immersive Flagship, Roman Quay), and a second program of the same name running beside it.
- (It is not so, see WRONG above; this holds only for a session in which the driver finds nothing again.) What follows if it is so: "TRIED, no gain, left out" (keeping the built programs ourselves with `glGetProgramBinary`) was measured with a store that worked. Its last sentence, "it helps only where there is no store", names
  the state in which this PC is.
- NOT checked: Anno 1800 in v0.0.19 (two openings only, 20:09 and 20:11, 4.1 and 2.6 s of shaders); how much of the time the builds beside it cost.

### The mend: a store of our own for what the driver builds (D24, 2026-12-30, by `drawing`)

**The cause: INFERRED, and one trial speaks against it.** NVIDIA's driver (621.47) keeps what it built for all OpenGL programs in one store of at most 1,025 MB. My reading: when the store reaches that while a program runs, nothing that this program builds from then on is found again, not even
by its next object; at the next start the driver throws out old files, and it works until it is full once more. That is the session of 20:56 to 21:29. Seen in one trial, not proven in the driver: a copy of the user's store filled up to
1,292 MB (first start: cut down to 1,025; from then on `agriculture_colony01_06` and `_07`, one after the other, 4,999 and 4,341 ms of shaders, first pictures 2,585 and 2,177; second start, 1,021 MB: 155 and 82 ms). The trial above that
said "the full store is not the cause" had a copy of 1,020 MiB, which was not yet at the limit.
**Against it (`checks`, 2026-12-31):** a store that v0.0.19 had filled itself to its limit (1,024 and 1,025 MB) lost nothing: 64 to 164 ms of shaders in the first start, 59 to 132 in the second. And the program with the mend built the 30 programs of
`agriculture_colony01_06` once more after 52 s, 2,681 ms, with 14 MB in its store. So WHY the driver finds nothing again in some sessions is UNKNOWN, and whether the mend cures the user's case is not proven. What it does for sure: our
shaders no longer share a store with other programs.
**Four rounds more (`checks`, 2026-12-31):** two objects by turns, six openings, an empty store each time. With the mend 1,988 to 2,625 ms for the first and then 50 to 113; without it 3,332 to 4,308 (always the second program of a round) and then 48 to
146, once 554. So within one start the shaders are found again with and without the mend, and nobody could bring back the session of 20:56.

**The mend** (`rust/app/src/card/driver_store.rs`): the driver looks for its store in `AppData/Local/NVIDIA` below USERPROFILE when the first context of a program is made. For that moment USERPROFILE leads to `AppData/Local/anno-rda-extract/driver`,
then it is what it was. That first context is made at the very start, in a window never shown, before the program has a second thread: otherwise the window could ask for the folder of the user in that moment and get ours (found by `checks`). With it (2026-12-31, the usual store closed to the driver, tour `kept`): first start 2,985 ms of shaders for the first object of Anno 117
and 2,248 for that of Anno 1800, second and third start 51 to 87 ms for all seven openings; the store has 17 MB after three starts. Above 400 MB the store begins anew at a start. Other makers' drivers: not looked at, nothing changes for them.

Same trial, the same store of 1,292 MB beside it (which the new program leaves as it is), ms in all / shaders / first picture; other chats' jobs ran beside, no window on a screen:

| Object | Before, 1st start | Before, 2nd | Now, 1st start | Now, 2nd |
| --- | --- | --- | --- | --- |
| `food_bakery` (117) | 8,588 / 2,402 / 1,310 | 1,973 / 71 / 90 | 9,938 / 2,767 / 1,895 | 3,629 / 163 / 108 |
| `tavern_01` (117) | 9,018 / 5,281 / 1,765 | 5,656 / 4,439 / 156 | 7,525 / 5,684 / 442 | 1,215 / 104 / 133 |
| `forest_coal` (117) | 1,260 / 147 / 260 | 770 / 203 / 70 | 1,605 / 295 / 678 | 611 / 134 / 69 |
| `food_bakery` again | 2,728 / 261 / 173 | 815 / 128 / 75 | 699 / 56 / 121 | 1,066 / 89 / 211 |
| `agriculture_colony01_06` (1800) | 13,681 / 4,999 / 2,585 | 5,203 / 3,317 / 84 | 6,622 / 4,174 / 956 | 2,005 / 70 / 106 |
| `agriculture_colony01_07` (1800) | 7,790 / 4,341 / 2,177 | 537 / 155 / 94 | 633 / 153 / 68 | 696 / 90 / 83 |

- The store has 14 MB after both starts. The stop 1 to 6 s after the first picture (`early.rs:52`) is one more program that is built once; it is gone with the second object that asks for it.
- Still so: the first object of a new kind after the first start of a version pays 2.4 to 5.7 s of shaders, when it is opened before `ahead.rs` is through (15 to 26 s a game).
- **TRIED, HALF A MEND, left out:** keeping the built programs ourselves (`glGetProgramBinary`, files of our own). With a driver that keeps nothing: shaders 126, 79 and 315 ms instead of 7,745, 5,478 and 6,645, but the first picture still
  takes 3 to 4 s and stops of 1 to 1.6 s stay: the driver ends a program only when it is first drawn, and what it hands out does not have that part, also when it is asked again after 400 pictures (first picture 3,137 and 3,266 ms).

### The ground of a work area was made anew at each opening (D24, 2026-12-31, by `drawing`)

The "still parts and their simpler meshes" of 800 to 1,051 ms for an object with trees were not the trees: that step waits for the ground of the region (`app/src/land.rs`). Each opening looked through 12 islands (0.3 to 0.9 s), painted
the piece (0.3 to 0.9 s) and cut it to the area on one core (0.3 s). Now `land::Pieces` keeps the last two of each: the island's land by region, the painted pieces, and the finished ground of single buildings; the cut runs on all cores.
Tour `area`, no window on a screen, other chats' jobs beside; ms in all / of that "still parts":

| Opened | Before | Now |
| --- | --- | --- |
| `forest_coal` (117), its region known already | 4,345 / 1,661 | 2,351 / 890 |
| `forest_wood` (117), again | 1,905 / 358 | 4,866 / 72 (the rest is not this step; the next time 1,275 / 98) |
| `agriculture_colony01_06` (1800), again | 2,250 / 1,360 | 922 / 19 (the run before: 652 / 23) |
| the first of a region: `agriculture_05` (1800) | 3,263 / 1,758 | 3,141 / 1,108 |

- It costs memory: two grounds of about 47 MB each and two lands (not measured). The first object of a region still waits 0.9 to 1.7 s.
- Pictures: 14 views of 7 objects compared pixel by pixel, 13 the same; `forest_wood` of Egypt has two pictures that differ in 298 pixels, and the program before gives both of them, too (UNKNOWN what moves there).

### The first object of a region waited for its ground (2026-12-31, by `drawing`)

FASTER: behind the start page the program gets the grounds ready that the list of the game needs (`ahead.rs` begins it, `Shelf::readies_grounds` says for which regions, `land.rs` `gets_ready` does it).
The regions come in the order of how many entries of the list belong to them. For each the island and the place on it are chosen (300 to 970 ms a region), and for the first two the piece of 20 metres is painted
too. It ends when an object is opened. `Kept` holds its lock only for a moment now: who wants a ground that is just being made waits for that one alone, who wants another one does not wait.
All of this is OURS; the games load a whole island.

MEASURED 2026-12-31, tours without a window, before and after by turns, ms for the first object that is opened 3 s after the choice of the game:

| object | before | after |
|---|---|---|
| `agriculture_05` (Anno 1800) | 2829, 2933 | 1893, 1936 |
| `pasture_wool` (Anno 117) | 2810, 2718 | 1480, 1427 |
| `residence_tier04_02` (Anno 1800) | 2713 | 2198 |
| `food_bakery` (Anno 117) | 2601 | 1815 |

The later objects of the same run are as fast as before (within what differs from run to run). Memory at its most: 2.36 to 2.43 GB before, 2.58 to 2.60 GB after.
NOT helped: an object that is opened while its ground is still being made, a region beyond the first two (its island is chosen, its piece is not painted), a ground wider than 20 metres.

### What the grass and small plants cost (D26, 2026-12-31, by `drawing`)

MEASURED in 4K without a window (`--check --times`), the same program with and without them, two rounds; ms a picture in the middle, second round:

| object | plants | without | with |
|---|---|---|---|
| `meadow_beehives` with its area (Anno 117) | 195 | 6.59 | 8.20 |
| `pasture_wool` (Anno 117) | 40 | 9.86 | 12.19 |
| `agriculture_05` with its area (Anno 1800) | 138 | 3.33 | 3.86 |

It is the card: for `pasture_wool` 1.3 ms more in the pass of the normals and 0.85 ms in that of the models, for leaves that cover much of the picture; the program takes 0.1 to 0.2 ms more.
The meshes are the game's own, with their simpler ones. NOT measured: a large scene.

TRIED, no gain (2026-12-31): leaves last, first their depth alone and then their normals only where that depth is, so that no leaf behind another one is worked out. The picture
stays the same to the last byte (`pasture_wool`, 4K), and so does the time, ms a picture in a row, two rounds alone on the card, before and then after: `meadow_beehives` 7.48, 7.42 and 7.44, 7.56;
`agriculture_05` 3.34, 3.36 and 3.31, 3.31; `pasture_wool` 11.19, 11.22 and 11.14, 11.15. So leaves behind leaves are not what costs; it is
how much of the picture they cover. Taken out again. Where a picture of `pasture_wool` with its ground goes, ms of the card: shade in corners with its normals 4.2, bloom to smooth edges 2.9,
models 2.1, shadow of the sun 1.5, rubble 1.0, glass and water 0.8: what would help is in the steps that every object of Anno 117 has.

### The stop in "shade in corners" when an object is there: no mend (2026-12-31, by `drawing`)

MEASURED with clocks in the steps (`pasture_wool`, `theatre_01`, `heavy_06`, two runs each, 4K): 5 to 14 ms in that step, of them 1.6 to 2.9 ms to make its pictures, 2 to 10 ms for the
first draw with one or two shaders (1.6 to 7 ms each), and under 0.5 ms for all else. The later steps of the same picture have such first draws too. The step only is the first to draw
the object. INFERRED: the driver finishes a shader for its state at the first draw with it. It comes once for an object that brings a new shader.

### Scenes: "corners and shaders onto the card" of 1.0 to 1.1 s (D24, 2026-12-31, by `drawing`): no mend found

In the user's journal two scenes (22:24 and 22:25, 3.1 million triangles) had that step at 1,001 and 1,083 ms. Reproduced alone, the olive farm with its fields (Anno 117, `--fields`): 251 ms, of which 173 are `Mesh::new`, the plain copy of the corners to the
card; a town of 592 MB: 52 ms alone, 70 to 84 in the window beside the running picture. What made it four times as long at the user's is UNKNOWN (INFERRED: the builds of other chats at that time). The journal now names three steps instead of one:
"corners onto the card", "waiting for shaders", "what is drawn together". A town opened again takes 1.4 s, 0.35 to 0.4 of it its textures; the first scene of a region waits 2.3 s for its ground of 64 metres, later ones 0.03 s.

### A session in which the store works (2026-12-30, 21:41 to 21:56)

The user's own journal, v0.0.19, Anno 117, no mod. Builds of the chats ran beside it on half of the cores (one of mine, 21:45 to 21:56), a second window of the program was open from 21:42 on.
20 openings: 0.7 to 6.5 s, median 1.7. 96 late pictures, 15.3 s together, of 14 minutes. Sorted by what one feels most:

| What one feels | Numbers | What ran then | Owner |
|---|---|---|---|
| The picture stands still while an object of a new kind is made | 2,601, 2,017 and 1,593 ms, one each | the first objects whose shaders the store did not have: `mountain_copper_ore_workarea` (3,192 ms of shaders), `gold_ore_workarea` (2,115), `river_flour_workarea` (2,044); the picture waits in "to the screen" or in "drawing" | drawing |
| It stutters while nothing is opened | 38 pictures in the minute of 21:51, 4,687 ms, the worst 353; 4,514 of it "to the screen" | ANSWERED 2026-12-31: another program drew on the card, see "Measured without a window" | our tests |
| An object with trees on its ground takes 1.7 to 2.8 s, each time again | "still parts and their simpler meshes" 800 to 1,051 ms in all 6 such openings; `forest_wood` (dlc03) three times: 812, 800, 840 | the same meshes are read anew for each opening. `forest_coal` twice within 8 s: 0.9 s without this step, 2.5 s with it. INFERRED that the trees do it | drawing |
| The first 6 s after an object is there stutter | 36 pictures, 2,709 ms; 2,207 of it "movement" | as in the first table (`Early::begin`) | drawing |
| The window gives no answer | twice: 1,031 and 121 ms, 1 to 2 s after an opening began | UNKNOWN | window |

### Measured without a window (2026-12-30 and 31, by `checks`)

3840 x 2160, the first 6 s of the object, one run each, no other picture beside (`quietly look`; `--check --times 6`). ms a picture; a screen of 160 Hz asks for 6.25.

| v0.0.19 | in the middle | slowest of 100 | longest | ready after |
| --- | --- | --- | --- | --- |
| Hippodrome (117) | 26.57 | 68.5 | 118.8 | 5,246 |
| theatre (117) | 9.79 | 21.9 | 76 | 948 |
| `residence_tier04_02` (117) | 7.11 | 15.0 | 66 | 474 |
| ship (117) | 5.66 | 14.6 | 105 | 288 |
| chain 3304 (117) | 8.09 | 29.3 | 69 | 864 |
| `heavy_06` (1800) | 3.17 | 5.8 | 35 | 446 |
| a farm (1800) | 2.63 | 15.6 | 70 | 711 |
| ship (1800) | 2.07 | 14.4 | 43 | 378 |
| chain 500091 (1800) | 2.43 | 3.2 | 38 | 352 |
| `residence_tier02_01` (1800) | 1.56 | 7.2 | 48 | 293 |
| shows of 1800 | 3.1 to 4.9 ("Blown up in slow motion" 10.3) | up to 21.4 | | |
| shows of 117 | 9.5 to 12.8 | up to 23.0 (the black hole) | | |

What the user feels most, and whose it is:

1. **The first stop after opening, 35 to 82 ms in nearly every object: "rubble comes to the card".** shows and drawing; shows hands it over in pieces since S30: about half as long, see "The mends measured".
2. **Anno 117 stays above 6.25 ms a picture** in all but the ship; the Hippodrome four times, its longest stops are "people and moving parts" (80 ms). drawing.
3. **"waits for the card"**, 11 to 31 ms, a few times in the first second. drawing.
4. A building in the hand: at most 19 ms (1800) and 28 ms (117). window.

- Mods cost nothing: the theatre 9.2 to 9.4 ms with and without them, ready after 1,424 and 723 ms without, 1,134 and 688 with.
- Main of 2026-12-30, evening (4b116a9 with drawing's 18ad93c): Hippodrome 24.85 / 58.8 / 85, ready after 3,731; small ones 1.50 (1800) and 7.02 (117). The chains with their ground, which v0.0.19 cannot draw: 4.03 / 12.8 / 46 and 9.47 / 41.6 / 109.

**"It stutters while nothing is opened" is no fault of an opened object: it comes only while another program draws on the card.** v0.0.19, an own window on no screen, one object, nothing touched, all pictures of 50 ms and more against the
times of `logs/quietly.log`. Anno 1800: 23 of them (51 to 183 ms, nearly all "to the screen") while a test of another chat drew, none in the 3 minutes after it, though builds ran. Anno 117 (`coast_sardines`), second run: 13 between
01:01:18 and 01:03:37, while a test of window drew (until 01:04:24), none in the 3 minutes alone until 01:07:24. For the user: our own tests are the cause; on his screen INFERRED, for my window was on none.
Before that, in the first 9 s after the object was there: 23 stops of 55 to 124 ms, nearly all "movement". Same as the row above ("The first 6 s after an object is there stutter"); what of it is `Early::begin` was not read again.

NOT measured: card and processor apart, memory at start and end, a pulled row, a farm of Anno 117 (`pasture_wool` has no shipped arrangement), chain 1010257 (not in the build menu), taking buildings away (the run follows).

### The mends measured (2026-12-31, by `checks`)

Two runs each, no window on a screen, other chats' builds beside; a run that `quietly` held back meanwhile is named.

**Rubble in pieces (S30, shows f047c2d): the longest picture with "rubble comes to the card", ms.**

| Object | Before | Now |
| --- | --- | --- |
| `residence_tier02_01` (1800) | 39.5 / 29.0 | 20.9 / 25.0 |
| a farm (1800) | 32.1 / 30.0 | 21.9 / 25.3 |
| `residence_tier04_02` (117) | 45.3 / 61.7 | 25.3 / 27.9 |
| `coast_sardines` (117) | 49.4 / 46.7 | 25.2 / 26.0 |
| chain 3304 (117) | 50.5 / 54.7 | 26.3 / 26.3 |

It is still the longest there; the next one is "shade in corners", 14 to 22 ms (drawing). Taking a building away: longest picture 8.4 / 15.1 ms (before 8.3 / 16.0), memory 1,993 / 2,498 MB (2,036 / 2,525).

**A store of our own for shaders (D24, drawing 9bb2722): three starts on one store, twice, six openings each (`agriculture_colony01_06` and `_07` by turns).** Shaders of the first opening of each start: 3,605 / 110 / 102 ms and
2,469 / 80 / 60 ms; all later ones 52 to 198 ms, but one of 21,056 ms in the very first start (the job was held back during this run; whether that is the reason was not looked at). The store has 9 and 10 MB after three starts.
Two windows at once, the second clears the store while the first lives (that one with cbd669b): both end well, and the start after it works. Why the driver found nothing again in the user's session stays UNKNOWN.

**The kept ground of a work area (D24, drawing 291f5f6), two rounds; "now" has shows' f047c2d and other commits too, so not all of the gain is the ground's.**

| Opened again | Before, ms in all | Now |
| --- | --- | --- |
| `forest_wood` (117) | 2,077 / 1,918 | 1,348 / 1,372 |
| the same after `forest_coal` | 2,284 / 1,468 | 1,160 / 1,100 |
| `forest_wood` of Egypt | 2,273 / 1,587 | 1,186 / 1,237 |
| `agriculture_colony01_06` (1800) | 2,721 / 3,502 | 524 / 653 |

First openings are about as before. Memory of the program (private): typically 5.3 to 5.9 GB before and 5.6 to 6.3 now in Anno 117, 3.7 to 4.2 and 4.0 to 4.5 in Anno 1800: 0.3 to 0.4 GB more, and no growth from one opening to the next.

### Many people at once: what other programs do (web, 2026-12-31) and what it means for the Hippodrome

The Hippodrome has 6,092 people: 7.4 ms of the processor for them, 5.9 ms for the shade in corners (measured before this note). Anno 117 itself leaves people out by quality (chance 0.2, 0.6 or 1), fades them by distance and has five levels
of mesh; no slower update far away was found in it (`docs/anno117/engine/data-loading-speed.md`, lines 525 to 529 and 583). Those rules come first and are built.

- NVIDIA, GPU Gems 3, chapter 2 (https://developer.nvidia.com/gpugems/GPUGems3/gpugems3_ch02.html): all frames of all clips lie in one texture; a person is a place, a clip and a frame, and the card finds the bones. 9,547 people on a card of 2007 at 34 pictures a
  second. Anno 117 does the same (`csSampleCurves`, `csBlendBones`), and we have it behind `--poses`; it won nothing when it was built, so the time is not in the posing alone: measure its parts first.
- A forum post on three.js (https://discourse.threejs.org/t/one-draw-call-massive-crowd-performance-engineering-in-three-js/89928): people far away get a new pose less often, spread over the pictures. Own statement, no measurement. It would be ours, not the game's.
- Ideas to measure, in this order: the table of own times made once a picture and not three times; threads that stay instead of new ones for each picture; one pose for people with the same clip at the same time; the corners moved once for depth and colour.
