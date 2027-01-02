# App, UI and tools (Anno 1800 + Anno 117)

Asset list, search, viewer controls, scenes, dialogs, logs, launchers, audits, tests and refactoring steps.

Inside a section, entries are in the order they were written; a later one can correct an earlier one.

## Contents

- [Open issues](#open-issues)
- [Viewer controls and display](#viewer-controls-and-display)
- [Asset list, search and previews](#asset-list-search-and-previews)
- [Returning from a texture to the model](#returning-from-a-texture-to-the-model)
- [Selecting a row while the preview loads](#selecting-a-row-while-the-preview-loads)
- [Scenes with several assets](#scenes-with-several-assets)
- [Logs and the debug report](#logs-and-the-debug-report)
- [Refactoring, launchers and names](#refactoring-launchers-and-names)
- [Sweeps, audits and tests](#sweeps-audits-and-tests)
- [Continued audit fixes (2026-12-19)](#continued-audit-fixes-2026-12-19)
- [Log-driven fixes (2026-12-19)](#log-driven-fixes-2026-12-19)
- [UI polish (Assets drawer, viewer, dialogs, theming) (2026-12-19)](#ui-polish-assets-drawer-viewer-dialogs-theming-2026-12-19)
- [Debugger traceability rewrite (all diagnostics share one trace id) (2026-12-19)](#debugger-traceability-rewrite-all-diagnostics-share-one-trace-id-2026-12-19)
- [Test suite repaired after the runtime-read rewrite; cloth wind (2026-12-20, fourteenth pass)](#test-suite-repaired-after-the-runtime-read-rewrite-cloth-wind-2026-12-20-fourteenth-pass)
- [Exe search scripts (2026-12-22)](#exe-search-scripts-2026-12-22)
- [Controls that did not work properly (2026-12-22)](#controls-that-did-not-work-properly-2026-12-22)
- [Wrong and unclear lines in the logs (2026-12-22)](#wrong-and-unclear-lines-in-the-logs-2026-12-22)
- [Guard: a change for one game must not change the other (2026-12-22)](#guard-a-change-for-one-game-must-not-change-the-other-2026-12-22)
- [Cleaner bars: one job per bar (2026-12-23)](#cleaner-bars-one-job-per-bar-2026-12-23)
- [Exploded view (2026-12-23)](#exploded-view-2026-12-23)
- [Objects open from their front (2026-12-27)](#objects-open-from-their-front-2026-12-27)
- [Full screen: the screen went black at every switch (2026-12-27, v0.0.13)](#full-screen-the-screen-went-black-at-every-switch-2026-12-27-v0013)
- [Blender from the Rust program (F14, 2026-12-28)](#blender-from-the-rust-program-f14-2026-12-28)
- ["Export GLB" against the Python program (F22, 2026-12-28)](#export-glb-against-the-python-program-f22-2026-12-28)
- [Finding the games on another computer (F27, 2026-12-28)](#finding-the-games-on-another-computer-f27-2026-12-28)
- [Find by the name on the screen (F29, 2026-12-28)](#find-by-the-name-on-the-screen-f29-2026-12-28)
- [Archives of Anno 2070 (F45, 2026-12-28)](#archives-of-anno-2070-f45-2026-12-28)

## Open issues

The Rust program:

- NOT CHECKED, from "Blender from the Rust program (F14, 2026-12-28)": the add-on's panels by hand, other versions of Blender than 5.3, a computer without Blender.
- NOT TRIED, from "Finding the games on another computer (F27, 2026-12-28)": a real installation of Ubisoft Connect or of Epic, a library on a second disk.
- NOT COMPARED, from ""Export GLB" against the Python program (F22, 2026-12-28)": the colours in the pictures one by one, normals and places on the pictures, how another program shows the files.

Written about the Python program; whether they hold for the Rust one was not looked up here:

- OPEN, from "Scenes with several assets" (limitation): a model two assets share (1800 plane.rdm, worker tools) is one GLB material. Its parts therefore list under the first asset that uses it, and hiding that asset hides them for both. Parts with no model path list under "(other)".
- OPEN, from "Scenes with several assets": dragging needs the GPU view (no software fallback). The preview is the extent rectangle; the mesh itself moves after the rebuild. Solved since: with the same asset twice, the copy under the mouse moves (`scene_layout.nearest_copy`). Tests: SceneDragTest.
- OPEN, from "Controls that did not work properly (2026-12-22)": preparing the first picture of a very large package still holds the window for a few seconds.
- OPEN, from "Guard: a change for one game must not change the other (2026-12-22)": seven crossings to resolve by moving what both games use into a neutral module: building_floor_1800, feedback_compile_117, feedback_sources_117, feedback_spawn_117, plant_wind_1800, water_gradients_1800, water_reflections_117.
- OPEN, from "Guard: a change for one game must not change the other (2026-12-22)": game checks inside shared modules (about 68 lines in `anno_asset_browser.py`) to move into one rule set per game, one subject at a time.
- OPEN, from "Wrong and unclear lines in the logs (2026-12-22)": gated meshes of Anno 1800 switch at half opacity, the game blends them.
- OPEN, from "Exploded view (2026-12-23)": `3rd_party07_door` turned white once; what did it is NOT FOUND.
- OPEN, from "Scenes with several assets": search for "OPEN: a harbour"

Solved since:

- SOLVED 2026-12-23: ANIMATION_TRANSFORM alignment mode 2 gets the weather heading in both games ("The wind" in `cloth-and-plants.md`). confirmed 2026-12-27 (job 64): 1800 `0x141c8ce80` jump table `0x141c8d824` tag 2 -> `0x141c8cfef` (weather `[0x1462bc7c8]+0x2c/+0x30` at `0x141c8d020/34`); 117 `0x142318f60` jump table `0x142319ad8` tag 2 -> `0x142319111` (`[0x1472e72e8]+0x54/+0x58` at `0x14231912d/132`); `<Alignment>` 2 in 46 .cfg files (1800) and 27 (117).

## Viewer controls and display

- Outliner/Properties panel added (N). Bug found while testing: Treeview selection echo loop hung the app (fixed); material indices are not always 0-based (fixed: use model.materials).
- Toolbar overflow fixed: Overlays / Face orientation / Back faces / DOF-AO moved into a "Display ▾" menu; Play moved to the timeline.
- Camera keys added (Blender numpad): 1/Ctrl+1 front/back, 3/Ctrl+3 right/left, 7/Ctrl+7 top/bottom, 5 persp/ortho, 4/6/8/2 orbit 15°, . frame selected; top-row digits and NumLock-off keys work too. Front = the entrance side (checked on workshop_07). Frame selected keeps the whole model's extent (scene_center/scene_radius) for the clip planes and shadows, so nearby parts are not cut off.
- F12 saves the current view as PNG to Pictures/Anno RDA Viewer/<model>_<time>.png (GL front buffer, or the last software frame); the toolbar hint shows the path, and the log line is "render saved". A failed save is logged and shown, not raised.
- LOD switcher added (viewer toolbar "LOD": Best / LOD 0..4, shown when the package's parts ship more than one LOD). Rebuilds the package with every part at the picked LOD (nearest existing level when a part lacks it; decals untouched), keeps the camera, and has its own memory/render cache keys. Log lines: "package LOD picked", "LOD applied" (swapped parts, levels). 1800 workshop_07: 9,348 / 6,880 / 5,296 / 4,711 tris; 117 Egypt residence_tier03_estate01: 24,453 / 17,720 / 10,473 / 5,608. MaterialLODInfos keeps materials right on lower LODs (checked visually in both games).
- Preview caveats were misleading (user report on workshop_07: "C4b ... mapping unknown", "55 PRP fields ... unknown"):
  - C4b streams are vertex data, not paint (anno-editor: terrain adaption blue/green pivots, cloth pin flags, 1800 plant two-colour wind layout). The summary now names the role ("note: C4b vertex data = plant wind weights") and only warns for streams whose role is unknown.
  - The "uninterpreted" PRP list was stale: the renderer already used cGlossinessFactor, DISABLE_PLANT_GLOSSINESS, cOpacity, SEPARATE_AO_TEXTURE/cSeparateAOTex, SPEC_OCCLUSION_* and NORMAL_ENABLED. New app/prp_fields.py sorts each setting into rendered / label / neutral (off or no-op value) / scene (terrain, shadows, SSR, wind, env probe) / unmapped. Only "unmapped" is a caveat, and it lists names. workshop_07: 55 -> 0 caveats (18 scene-only settings listed in the dependency report).
- Toolbar layout bugs: (1) the viewer toolbar clipped its end when it did not fit (Rendered, world, hint lost; worse after LOD was added) - it now wraps onto extra rows; (2) wrapped row frames stacked over their buttons and blanked the bar (the empty strip in the user's screenshot looked like this) - items are raised over their row; (3) the preview header squeezed Orbit/Static/Export GLB out of sight below ~1500 px - the preview bar moves to its own header row when the row cannot hold it ("preview header reflowed" log line). Checked at 1500x1000 and 1150x900.
- Viewer: the selected part was outlined in Blender's orange, hard to see on wood and earth textures. It is now drawn in a brighter blue of the wireframe colour, on top of the wireframe, so it also stays visible with Wireframe on (gl_viewer SELECTION_COLOR / WIREFRAME_COLOR).
- BUG FIXED - without Pillow the 3D preview said only "mesh_viewer module is unavailable". The GUI launcher (anno-rda-gui.cmd) now checks the same Python for Pillow and offers to pip-install it before starting; the app names the missing package and the install command instead of the bare module message (MESH_VIEWER_UNAVAILABLE). Both launcher branches dry-run in cmd.
- FIXED (user: "why do we have limited zoom in?"): the orbit camera stopped at 1.15 x the model's radius from its centre (mesh_viewer and gl_viewer), so zoom past ~2.7x did nothing and large packages could not be inspected up close; zoom was also capped at 6x. Now mesh_viewer.camera_distance lets the camera come to 2% of the radius and zoom runs 0.15..150x; the GL near plane already follows the distance (2%). The mouse wheel now zooms toward the cursor: MeshViewer._pan_toward rescales the pan by the change in pixels per metre at the orbit centre's depth, so the point under the cursor stays put (checked through gl_viewer's own camera matrices, perspective and orthographic); the +/- buttons and keys still zoom on the centre. Test: tests/test_mesh_viewer_controls.py.
- FIXED (user: "we have fireworks that flies far away and i cant zoom out enough"): zoom out stopped at 0.15x (camera 20 radii off; the 0.05 floor in the distance would have capped it at 62) and the far clip plane sat at the meshes' reach, so firework rockets (1800 firework_platform_04) left the view. MIN_ZOOM is now 0.01 (310 radii) and the clip planes keep gl_viewer.PARTICLE_REACH (500 m) past the meshes, perspective and ortho. Test: tests/test_mesh_viewer_controls.py.

## Asset list, search and previews

- BUG FIXED - with Group on (the default) the files inside an asset's group could not be reached by mouse: a collapsed group opens on double-click, but every click closed the asset drawer 60 ms after release, so the list vanished before the second click. A click on a collapsed group now waits GROUP_DOUBLE_CLICK_MS (550 ms, past the Windows double-click time) before closing; if the double-click opened the group the drawer stays. Also Return / double-click on a file inside an open group no longer collapses the group and jumps to its .cfg. Reproduced and verified in the live app (1800 barrels, 117 house). Tests: tests/test_group_pick.py (4).
- IMPROVED (user screenshot) - an empty CFG (1800 colony01_3rdparty04_01_fb_09.cfg: only <Sequences>, a feedback-unit anchor) showed "Mesh preview failed". It now says "Nothing to draw" and what the CFG holds; a CFG whose models failed still reports a failure and points to Debug. Package debug reports a failed light/particle scan instead of silently showing lights=0; the report window's Open buttons show and log a failure instead of swallowing it.
- IMPROVED (user request) - Assets search (app/asset_search.py): GUID search ("118239", "guid 118239"; every GUID of a CFG, 117 shared/ spellings too); a match on the in-game name lists the whole asset ("Stage Theater" listed 1 bare CFG, now its 78 files, same as "stage theatre"); relevance order (sections by their best match, exact name > phrase > scattered words: "3rd party 02 ship" now lists the ship first, opening OTHER FILES only for a unique exact match); British/American spellings match; search as you type (350 ms pause; never starts an index scan). Verified on the real 1800 and 117 indexes (~0.4-0.5 s per query). Tests: tests/test_asset_search.py.
- FIXED (117 list clutter) - searching sanctuary_temple_01 listed 56 rows: every data/ CFG had a 'Shared ·' twin row, the 117 low-detail maps (maps/lod4/pbr_x_lod4_diff_0.dds) were their own rows, and the two modular-kit temples read the same ('Sanctuary temple 01 (2) · modular level kit…'). asset_group_key now reads shared/ as data/ and drops lodN map folders and the pbr_ prefix, so these fold into the asset's row (56 -> 25 rows); clash_labels compares below the game root, so the temples read 'Caeso island ·' / 'Diana island ·', and the row's context no longer repeats the label. Test: tests/test_asset_list_folding.py.
- FIXED (wrong texture info line) - 117 type sweep (seed 3: 3 each of dds/ifo/fc/anim rdm/cfg): three different textures, one a 1024x1024 skin map, all read 'graphics_celtic.rda 12,102 bytes'. archive_line() described the selected list row, not the texture shown, so a texture opened from a CFG's materials or the package report carried the CFG row's archive and size. archive_line(browser, path) now takes the previewed file; both texture call sites pass it. Test: tests/test_archive_line.py. Rest of the sweep fine: ifo/fc text, anim clips resolve their mesh (kontor door, rigid mud wheel reported as rigid), naumachia roman_ship_01 clip opens its 36-part package with 8 animated crew.
- FIXED (scan §8): preview shows .rdp, .fc and every sniffed text type as readable text (`app/text_preview.py`; .fc through the vendored `fc_codec`); binary CDATA as size + hex. Measured over all game files.
- FIXED (scan §8): package status bar and Deps count diffuse textures the game does not ship (`MISSING texture` trace rows; drawn white).
- CHANGED (user: "keep the search empty. and not buildings pre filled"): the asset search box started with "buildings"; it now starts empty and lists everything.
- FIXED (117 asset list all "Other files" after a game switch, 2026-12-10): starting in 1800 and switching to 117 showed one section, "Other files", with all 125,534 assets. _filter_loaded only started the CFG -> template identity load when the map was empty, and a game switch never emptied it, so 117 paths were looked up in the 1800 map (log: no 117 "game identity" line after "game switched"). Now the map is dropped and reloaded when its (game, archive fingerprint) key is not the current one, before the filter-cache lookup (which could return early). Tests: test_asset_browser_filtering game-switch / keep-current. Real app driven both ways (1800 -> 117 and 117 -> 1800 -> 117): 1800 always 161 sections (10,990 CFGs), 117 always 104 (5,580 CFGs: Inhabitant, Prop, Ornamental Building, ...). The large "Other files" bucket (1800 89,958, 117 123,039) is the textures/models no asset template names, the same in both games. Full suite 1,104 OK.
- FIXED 2026-12-14: browser._asset_parents() was shadowed by the instance dict of the same name after the first call ("'dict' object is not callable" on every later feedback plan); the cache is now _asset_parent_cache.

- FIXED (Rust, 2026-12-26; every way to click, pull, scroll and type in the asset list read beside Python; `rust/app/src/desk/list.rs`, `mod.rs`,
  `used.rs`; unit tests in `list.rs`; click-through `--tour`: steps `wheel`, `sign`, `pull`):
  - The wheel over the 3D view scrolled the list too: Windows hands the wheel of an inner window on to the outer one, and there all that
    was over nothing known went to the list.
  - A press on a title or below the last row began a pull: one pixel further, rows were chosen that nobody meant. A pull past the edge
    stopped; it goes on now (timer `PULLS`).
  - Shutting something far down left an empty space below the last row; the last row could not always be reached with the bar.
  - An object opened from Recent, `Ctrl+K`, Back or a link left the old row chosen, and Extract selected took that one (`marks`).
  - An arrow at the first or last row read the same object again. After Shift and arrows the next arrow goes from their end.
  - Ctrl and a click: with one row left that one is shown; the only one can be taken away. A right click on one of several: its menu is
    about one of them.
  - An open thing listed its first file twice. Without sections one file of several counted as the whole thing, and the chosen row was lost.
  - The same file in the other game counted as shown already. A button let go outside the window left a bar or slider held.
  - NEW: one click on the small arrow opens and shuts a thing (Python: two clicks on its row, which still work).
  - The table of files (Textures, Materials ...): two quick clicks on its arrow opened and shut a group again; the same empty space below.

- FIXED (Rust, 2026-12-26; the whole window, `rust/app/src/desk/`):
  - A click was lost when the window was laid out anew between press and release (while an object loads): the part's number was compared,
    now what it does (`mod.rs` `pressed`). The light under the mouse went out with each new layout (`part_under_mouse`).
  - A touchpad or a fine wheel turns less than a line at a time: nothing scrolled, and a large picture zoomed the wrong way. What is left
    over counts for the next step (`wheel.rs`, with a test); main window, "Arrange" and "Shortcuts".
  - A large picture, the bar of the table of files and the sliders of "Light settings" stayed held when the button was let go elsewhere.
  - Small window, Extract page: "More options" covered "Start extraction". The choices scroll now, bars above and below stay (`extract_page.rs`).
  - Minimized, the program kept the tiny size as its own and laid itself out for nothing (`mod.rs` `closes`, `SIZE`).
  - "Light settings", "Arrange" and "Graphics settings" kept the old text size on a screen with another scale (`scales_*`). Not seen on a second screen yet.
  - Checked: compiled, 304 tests. The clicks by `--tour` are in `../plans/work-lists.md` until they have run.
- FIXED, counted again 2026-12-29 (was: counted 2026-12-27 on the whole list of both games as the window builds it; user: "we have multiple copys of assets";
  `rust/app/src/desk/leads.rs`, `title.rs`, `list.rs`; the job is with the window chat, mail of 16:06):
  - **2026-12-29: none.** Each of the seven filters, with and without the simpler copies, in both games (at most 166,054 rows in Anno 1800
    and 150,886 in Anno 117, under "Everything"; the names as the rows show them, sounds under their makers' names): 0 rows read like another
    of their section. `leads.rs` `tells_apart`; test `no_two_rows_read_the_same_whatever_is_listed` (needs the games). What it was:
  - Two thirds of the rows were written exactly like another row of their section: Anno 117 85,538 of 124,824 (6,990 groups), Anno 1800
    61,655 of 93,907 (3,422 groups), nearly all under "Other files". They are different files of one name (every island has its own
    `matalpha.dds` and `0x0.dds`, every ship skin its own `back_m_01.cfg`); the label names one folder for all files of that name
    (`title::labels`), which is "Base" for 83 islands.
  - "×N" counts every .cfg of a row, also the loose ones that `grouped` put there because they lie in the folder of the thing's .cfg
    and that thing comes first: `Celtic banner` ×70 has one look, the campaign's `Arena` ×10 (116) holds the files of the Colosseum.
    Loose .cfg in rows of things: Anno 117 297 files in 89 rows (44 would have no mark), Anno 1800 446 in 150 rows (103).
    MENDED 2026-12-27, handed in, not in a build yet: a file stands under the thing whose .cfg names it (`../plans/python-to-rust.md`,
    point 10). Loose .cfg that nothing names have rows of their own under "Other files".
  - The games' own doing, no fault: one asset with several looks (Anno 117: 334 rows, Anno 1800: 667); several assets of one name in
    one group, joined on purpose (140 and 237; `Depot` ×6 is three Roman and three Egyptian models); one model under several names
    (350 .cfg in Anno 117, 1,108 in Anno 1800: the stages of the Colosseum in `Monument` and in `Monument— Marvel`, `clipper.cfg`
    under 30 clippers); and Anno 117's second tree `shared/`, of which 183 .rdm show as two files in 111 opened rows.

## Scenes with several assets

- ADDED 2026-12-12 (multi-asset scene, step 1 of 4): right-click a .cfg > Add to Scene / Open Scene / Clear Scene. The scene is a virtual CFG (scene_layout.SCENE_CFG, served by _read_entry, never on disk) whose <Files> places each asset as a child FILE, so the package builder places, animates and attaches feedback to every asset. One game per scene. Assets stand in a row, edge to edge by their IFO outline extents with a 2 m gap. Scene builds are never cached.
  - Checked by render: 1800 coastal_01 + harbor_01 (27,481 tris); 117 coast_mackerels + harbor_pier (121,137 tris). Tests: tests/test_scene_layout.py.
  - Not yet: moving/turning assets in the view, outliner grouping per asset, saving scenes, sound limits, scene-wide sea.
- ADDED 2026-12-12 (multi-asset scene, step 2: move, turn, group): the scene keeps a scene_layout.SceneEntry (x, z, turn, viewer space) per asset. Add to Scene now puts a new asset GAP right of the rightmost one, and earlier assets keep their places. Arrange Scene… (list context menu, or the viewer's Arrange… button when a scene is open) opens app/scene_panel.py with one row per asset: X/Z spinboxes, a 0/90/180/270 turn (the game's quarter turns), up/down, Remove, Snap to 1 m tiles (on by default), Line Up (row by turned footprints) and Apply (rebuilds the scene). The outliner groups a scene's parts under one row per asset, from walk marks (_collect_cfg_package_nodes scene_marks: the first placement of each asset and of each asset's feedback actors).
  - FIXED in passing: viewer space is X-mirrored for both games, so scene_cfg_text writes -x and -turn when the game mirrors. Before this a footprint measured in viewer space was applied in raw CFG space, so the row could leave gaps or overlaps.
  - CHECKED by build (include_props, real data): with 1800 coastal_01 at (20, 5) the geometry reaches x 22.28 and z 7.7, against a footprint of 11..22. At turns of 90/180/270 the geometry matches the turned footprint (-2.5..2.5, -2..9, -2.5..2.5). 117 coast_mackerels gives the same result.
  - CHECKED: the parts left near the origin in a moved scene are skinned workers, fish and seagulls in their bind pose. The viewer poses them through feedback_frame, which is taken from the placement node and so includes the scene offset. (Since 2026-12-21 the owner's matrix is stored instead, node extra `annoActorOwner`; the scene offset is in it.)
  - DONE (solved 2026-12-13, see "drag in the 3D view"), was OPEN: there is no dragging in the 3D view yet; moves are typed or stepped in the panel. Each Apply rebuilds the whole package. Tests: SceneArrangeTest, SceneOutlinerTest.
- ADDED 2026-12-13 (multi-asset scene, step 3: save and load): Save Scene… and Load Scene… are in the list's context menu. A scene file (*.annoscene.json; format "anno-asset-browser-scene", version 1) holds the game and, for each asset, its cfg, x, z and turn in viewer space. Loading refuses a file for another game and a file with a newer version. Assets missing from the open game's archives are left out with a warning. Checked against real 1800 data: a save/load round trip, a missing asset warned and dropped, a 117 file refused while 1800 is open. Tests: SceneFileTest.
- ADDED 2026-12-13 (multi-asset scene, step 4: sounds, one sea, budget):
  - FIXED: a scene played no building ambience. Ambient comes from the top CFG, and for a scene that is the virtual CFG. Sounds now resolve per asset (the asset's CFG plus its animated parts' CFGs, via model.scene_assets) and are mixed (sequence_sounds.viewer_loader / scene_loader, used by both sounds_1800 and sounds_117). The first MAX_SCENE_SOUND_ASSETS = 4 assets are heard; later ones are silent and named in the sound notes. The limit is a viewer choice because the viewer mixes loops flat, without distance; it is not a game rule. Checked: 1800 coastal_01 + harbor_01 gives 0 ambient before, 2 after (the harbour's). 117 coast_mackerels + harbor_pier gives 3 (1 + 2).
  - One sea: _package_ifo_markers(SCENE_CFG) merges every asset's IFO outlines and boxes, moved and turned to where the asset stands (scene_layout.placed_markers). The sea default, the coast mask and the IFO overlay therefore cover the whole scene. Checked: 1800 harbor_01 at (30, 10) turned 90° gives outlines reaching x 32 and z 7..17, matching its turned footprint, and the scene counts as a water asset. OPEN: a harbour without a WaterBlocker next to a building that has one now takes the coast side from the merged water polygons, not from the default direction.
  - Budget: after a scene loads, the status bar shows assets, triangles, parts (against PACKAGE_MAX_PLACEMENTS, 3000 then, no limit since 2026-12-24) and joints against GlbModel.PACKAGE_BONE_LIMIT (16384 then, 262144 since the twenty-third pass; GlbModel.package_joints is new). It warns at 80 % of a limit, because past a limit parts are left out or stand still. Real values: 1800 pair 141 parts, 284 joints; 117 pair 70 parts, 810 joints. Tests: SceneStep4Test, SceneSoundTest.
- ADDED 2026-12-13 (multi-asset scene: drag in the 3D view): in a scene, Shift+left-drag on a part moves its asset along the ground. A white rectangle (the asset's ground extent) follows the cursor. On release the asset moves by the cursor's ground travel, snapped to 1 m tiles, and the scene rebuilds with the camera kept. An open Arrange panel shows the new values. A plain drag still orbits, and a move under 0.25 m is ignored. gl_viewer.ground_point intersects the view ray with y = 0; MeshViewer.ground_at, _scene_asset_at (GPU pick, then outliner scene_groups) and on_scene_move connect it to AssetBrowser.move_scene_asset. The status bar shows the hint. Panel Apply now keeps the camera too.
  - CHECKED in a real GL view (1800 coastal_01 + harbor_01): ground points (0,0), (12,-3) and (-15,4) round-trip exactly through the camera. The pick finds harbor_01 under its centre. A drag of +120/+40 px gave a move of (-7.524, -1.092), equal to the ground difference. A drag without Shift still orbits.

## Logs and the debug report

- problems.log triage:
  - 250-joint ship_hull_slots_05 had animation turned off (mat4[240] uniform cap). Bone palette moved to an RGBA32F texture (texelFetch); now animates.
  - PRP props (Plant/Decal/Grass/Terrain/SimplePBR) logged "UNMAPPED": shader name now comes from the PRP <Type>. Rendering unchanged (already MASK + double-sided).
  - ~86 "fallback marked unverified" WARNs were the engine's own .psd/.tga -> <stem>_0.dds twin in the same folder: INFO now, no unverified mark.
  - 120 "texture field not used" lines predate the earlier fix (logged once at INFO now).
  - Still open: ANIM_STRETCH health warnings on ship-hull construction rigs (bone_01..03, 0.5% of edges); not proven to be a viewer bug.
- Log: "RDM X-mirror applied" said "Anno 1800" for 117 assets too; it now carries game=.
- Log noise: "untextured material" WARN fired while a standalone model's GLB was parsed, before its CFG diffuse was attached (117 whale_blue: WARN, yet the viewer renders it fully textured). Now INFO "no embedded diffuse in GLB"; the model health check (UNTEXTURED) still warns for real gaps once textures are final.
- BUG FIXED - logs/ grew without bound: every Blender round-trip check kept its saved .blend files (~70 MB per asset) in logs/blender-check/<stamp>-<game>; 7 runs in one day = 2.9 GB. The newest 3 runs keep their .blend files; older runs drop only blends/ (reports, Blender logs, exported CFGs stay). Only the app's own stamped run folders are touched, never a custom report folder. Tests: tests/test_blender_check_prune.py.
- Fixed: multi-Meta C4B colour recovery failures are logged (were silent; single-piece path already logged). 13 more silent fallbacks now log (theme highlighting, GUID cache rejection reason, shared-animation mesh candidates, broken clips, corrupt .anno-project.json also shown to the user, Blender pref sync, alpha mode, chmod after Blender extract, game-switch rescan, close-time trace). Tests: tests/test_logged_fallbacks.py.
- BUG FIXED - GUI start-up failures were invisible on Windows (pythonw drops stderr): import errors, missing tkinter, Python < 3.10 or an App() crash now write logs/startup-error.log and show a message box. Tests: tests/test_gui_startup_guard.py. README minimum Python corrected to 3.10 (said 3.9 in one place).
- BUG FIXED - logs/blender-check run folders were never removed (535 MB); only the newest 10 runs are kept now, and logs/diagnostics-*.txt are limited to 40 like traces. Log rotation failures were swallowed silently; they are now noted once on stderr. GUI tooltip for Open Reports Folder no longer claims it holds diagnostics. Tests: tests/test_log_pruning.py.
- IMPROVED (user request) - Package debug popup: it was a plain message box showing only the last 3500 characters. It is now a dark, resizable, scrollable window (app/report_dialog.py) with a verdict line (OK / NEEDS A LOOK with counts), problems first, repeated rows grouped with xN, a one-line plain explanation under each section, a new 'Hidden by the playing sequence' section, and Copy all / Open report / Open folder / Close buttons. The status for light/effect CFGs now says why they are skipped ('SKIPPED as mesh: light-only CFG; its light is drawn as a scene marker'). Checked: every 1800 (44) and 117 (13) CFG under /lights/ is light-only, so the skip itself is correct and the lights reach the scene (police station: 4 lamps = 4 lights).
- FIXED 2026-12-14: the Debug report crashed (TypeError, unhashable dict) on packages whose material overrides hold dicts, e.g. jp firework_platform_02 and cdlc15 residence_tier01_estate04 (package_debug spec_key now keys on repr).

## Refactoring, launchers and names

- Clean-code pass (docs/shared/rules/PYTHON_AGENT_CLEAN_CODE_STANDARD.md) over this session's changes: dead constants and an unreachable loop removed, implicit getattr state initialised in constructors, __import__ replaced by imports, type hints on the new modules' public functions, regression tests added. No linter/type checker is configured in the project, so none was run.
- Cleanup: stray files in the project root removed from the repo folder (sw1800.err / sw1800.jsonl from a sweep started in the wrong folder; p.xml, a decoded prop dump from debugging; moved to the session scratchpad, not deleted).
- Refactor step 1 (clean-code standard): 15 pure placement / GLB-merge helpers moved out of AssetBrowser into app/package_glb.py (anno_asset_browser.py 12,573 → 11,922 lines); merge_glb_instances (276 lines) split into named steps (read part, append part, rebase material/mesh, clone node, attach skins, place instance, encode, write). Tests point at package_glb directly. Verified: 120-CFG package baseline (60 per game, 10 built per game) — collected nodes, scene markers and dependency counts identical before/after.
- Architecture audit: docs/shared/audits/architecture-audit.md (import graph, AssetBrowser UI/domain split evidence, duplicates, proposed order of work).
- Refactor step 2 (clean-code standard): app/glb_io.py is the one GLB container reader/writer (was ~10 copies in 7 modules: package merge, material patch, decal writer, cache check, verify_glb, mesh viewer, C4B colour patch, glb_animation, rdm_multimesh). Writes are byte-identical (test), large packages are written chunk by chunk. app/external_tools.py is the one texconv / rdm4 / FileDBReader / AnnoFCConverter lookup and no-console flag (was in browser, core, GUI, blender_setup). Named external_tools, not tool_paths: the add-on's own tool_paths module is cached first during test discovery and would shadow it. Verified: 120-CFG package baseline identical; all 20 builds re-run with the converted-GLB cache bypassed (every part converted fresh through the new writers) are byte-identical to the old code's output; independent review on 17 malformed/edge GLBs found no behaviour change.
- BUG FIXED - launchers: the Linux console menu had drifted from Windows (different actions on options 1/3/7/8/11/12/15, 4 presets missing; verify lacked --report/--manifest). The Linux menu now calls presets like Windows, with the same numbering. GUI and CLI .cmd launchers now pick Python the same way (py first). Show profiles/Show sizes now return the exit code. Stray CR lines removed from .sh, .cmd made pure CRLF. Tests: tests/test_launchers.py.
- Refactor step 3a (clean-code standard): app/game_archive.py GameArchive owns the loaded game's entries, archive readers, read lock, LOD choice and CFG reference resolution (pick_ref; the 160-line fallback chain is now one method per rule: root alias, suffix companion, texture quality, LOD, skin base, basename, name token). AssetBrowser keeps its old attribute names as forwarders, so tools and the half-built browsers in tests keep working; invalidate / scan / cleanup call archive.unload / replace / close_readers instead of four hand-written reader-closing loops. Verified: old and new resolution compared on 24,000 real and mutated references per game: 0 differences (117 and 1800), LOD choice 0 differences; 120-CFG package baseline identical to the previous runs, all 20 GLBs byte-identical. Tests: tests/test_game_archive.py (22).
- BUG FIXED - the overwrite HTML report put the --html file name into its page links unescaped: a name with an apostrophe broke the links.
- Docs: hand-written reports moved from the git-ignored reports/ to docs/ (architecture-audit, bug-hunt-plan, root-audit, random-test-issues, shaders-117-1800); WORKPLAN.md marked historical; stale counts in WORKPLAN_REFINED.md fixed.
- Refactor step 3b (clean-code standard): three more stateless parts moved out of AssetBrowser (anno_asset_browser.py 11,571 -> about 10,500 lines). app/cfg_text.py: 16 CFG readers (model blocks, material records, animation entries, sequences, default plays). app/glb_materials.py: the 388-line GLB material patch, RDM material names, ShaderID and PRP shader tables, engine placeholder check. app/scene_markers.py: the lights/particles walk (a collector class instead of five nested closures); the 117 baked shared/ CFG rule (engine_cfg_path) moved onto GameArchive. The browser keeps every old method name as an alias, so callers, tools and tests are unchanged. Verified: 689+4 tests; package baseline run 7 and 8 identical to run 5 (120 CFGs, 20 GLBs byte-identical) with every part re-converted; old vs new marker walk on 3,000 CFGs per game (1,442 with markers): 0 differences; rig sweep 15/15 rigged packages per game; GUI harness: every Extract/Tools/Log button ran in both games.
- RENAMED (user decision, 2026-12-08) - the product is now "Anno Asset Browser" (unofficial fan tool): window/start-up titles, about and --help text, diagnostics header, HTML report titles, launcher banners, render folder (Pictures/Anno Asset Browser), README heading with a not-affiliated note. Kept on purpose: file and folder names (anno-rda-gui.cmd, launcher.cmd, app/anno_rda_extract.py, repo folder), the installed-Blender folder and cache/log/settings paths, so testers' shortcuts, caches and Blender installs keep working. User-test zip: Desktop/Anno-Asset-Browser-user-test.zip (top folder Anno-Asset-Browser/).
- FIXED (scan §8): the app's Tools panel entry "Locate AnnoFCConverter", its saved setting, `find_fc_converter` and the `ANNO_FC_CONVERTER` hand-off are removed. `blender_setup.py` and `open_project.py` still listed the add-on's removed `path_to_fc_converter` preference. On a machine with the converter installed, setting it would fail, and the reopen-project setup would skip the tool paths and data folder. Both checked in real Blender 5.3 with the current add-on.

## Sweeps, audits and tests

- Hunt 5 (resize while loading): 2 rounds × ~78 resizes during load (Egypt residence, Colosseum) — viewer survived, model rendered fully after load. Not reproduced; "viewer resized" + "frame drawn with nothing visible" logs now in place to catch it if it recurs.
- Hunt 1 (1800 sweep): 32/32 ok (rdm, dds, prp, cfg mix), no errors or tracebacks.
- Random sweep (seed 20261208, 1800 + 117, 16 buildings + files each): every preview ok. Found:
  - BUG FIXED - TK VARIABLE FREED OFF MAIN THREAD (3x, DoubleVar on _load_cfg_package_mesh/_load_mesh threads): the timeline scrub DoubleVar (_scrub_var) was missing from MeshViewer._TK_VARIABLE_ATTRS, so a destroyed animated viewer could free it on a worker thread (Tcl forbids that; can abort the process). Added; new test scans MeshViewer for every self.x = tk.*Var( and requires it in the retire list.
  - SPEED - 117 hippodrome_stage_3 (906k tris, 60 materials) took 118.5 s. (a) GlbModel._add_primitive transformed the whole shared vertex buffer for every primitive (rdm4 gives all primitives of a mesh one buffer): institution-01 did 666,395 vertex transforms for 58,824 indices. Buffers are now transformed once per (accessor, placement matrix); identical triangles/normals/skin on 3 packages + 2 skinned models (hash compare vs the previous build). Hippodrome mesh expand 39.7 s -> 1.9 s. (b) _render_fast re-entered itself through update_idletasks() while the GPU renderer was being built: 2-3 full renderers per viewer (model uploaded each time, earlier renderers leaked without destroy). Re-entry guard added: one "GPU renderer enabled" line per viewer. Hippodrome total 118.5 s -> 62.3 s (remaining: rdm4 conversion 33 s on first open, cached after).
- tools/ audit (user request "analyse it all"):
  - tools/dev/audit_mesh_coverage.py: the MODEL/CLOTH count regex stopped at the first nested material </Config>, before the model's FileName: 1800 reported {} and 117 {'MODEL': 10}. Now parsed as XML: 1800 MODEL 6,969 / CLOTH 341 / ANIMATION clips 1,108; 117 MODEL 20 + 2 by Name (117 models mostly name their mesh). Also flags mesh files under unhandled ConfigTypes (0 in both games).
  - tools/dev/verify_static_render.py read logs/debug.log while project_paths sends tool (and child Blender) logs to logs/tools/: the import/render log lines never printed. Uses debug_tools.LOG_PATH now. Its corrupt-GLB and PNG-validator checks no longer need files under reports/ (built in the temp folder). 9/9 checks pass.
  - tools/dev/audit_shader_coverage.py: checks each game against its own shader table (was the union of both games), imports project_paths (tool log redirect). 1800 and 117: no unknown ShaderIDs.
  - tools/audits/audit_package_rdm.py crashed (FileNotFoundError) without logs/rdm-audit-<game>.tsv: clear message + README order note. audit_all_rdm.py counted 1800 shared_animations clips as mesh conversion failures (token added) and rebuilt a set per model.
  - tools/dev/binja: every usage line, hint and README still said tools/binja (folder is tools/dev/binja); bnlib.ROOT pointed at tools/; `bn_job.py result` without an id raised IndexError. stage_blender_bundle.py: usage message without arguments, error for a CFG not in the archives. dev README lists the two audit scripts.
- Random sweep 2 (seed 4242, 117 + 1800, 18 buildings + files each): 117 0 problems; 1800 found:
  - BUG FIXED - 1800 jp firework_platform_01 never opened (TypeError: unhashable dict, then 120 s timeout): an earlier fix froze dict material overrides with _hashable where unique parts are keyed, but four other places built the same key unfrozen (placement roots, bone-link host lookup, placed count, component conversion status). One helper _instance_key builds it everywhere now. Firework platform: 19/19 placed, no errors, 6.9 s.
- Extract / Tools / Log tabs (user request "analyse these windows and features"): two code reviews + a harness that clicks every button of the three tabs in the real GUI (dialogs stubbed) for 117 and 1800, then a real extraction with conversion + verify.
  - BUG FIXED - "Verify extracted files" with DDS conversion always failed: conversion ran first, so every .png/.tga counted as extra (and with "Delete .dds" every .dds as missing). Verify runs before conversion now; the output folder opens after conversion.
  - BUG FIXED - DDS conversion walked the whole output folder: every run re-converted old textures and "Delete .dds" removed .dds of earlier extractions. Only the .dds this run selected (written or kept) are converted. Checked: a planted stale .dds stays untouched; 13/13 institution_01 textures converted.
  - BUG FIXED - Extensions / Skip ext only split on commas: "dds cfg" selected nothing (exit 0, 0 files). Same separators as Archives now (comma, semicolon, space).
  - BUG FIXED - missing texconv was reported after the whole extraction; checked before extracting now.
  - BUG FIXED - F5 / F6 and the Run-menu extract items ignored every Write & Post-processing option (overwrite/resume, DDS conversion, verify, .a7m). They use the tab's options now; F5 (full extract) asks first.
  - BUG FIXED - Tab, arrow keys or Ctrl+C inside a filter field switched the mode to Custom (KeyRelease), so stale filters ran. Only real edits switch now.
  - BUG FIXED - Extract-tab choices were not saved (only output + stream). Mode, write options, profile and all filters persist (settings "extract").
  - BUG FIXED - Copy CLI / Copy Command gave commands that did not run: pythonw.exe (no console output), relative script path, POSIX quotes (cmd cannot parse 'C:\...'; an apostrophe produced '"'"'), GUI progress flags. Now console python, absolute path, Windows quoting, no progress flags; Clear resets the copied command; Locate… refreshes the preview (--texconv / --filedb-reader).
  - BUG FIXED - Esc / F5-F9 were global: Esc in a search box or closing a combobox list stopped the running job; F8 opened its save dialog during a job. Keys typed in text fields are left to them; F-keys wait for a running job. Stop now ends the whole job tree (texconv/FileDBReader children kept running).
  - BUG FIXED - a rejected second job overwrote the running job's trace id (its finish was logged under the wrong trace).
  - BUG FIXED - Inspect Path default and presets (assets.xml, templates.xml, texts_english.xml) were a mix of both games and existed in neither: "Layers" failed. Per-game presets (117 data/base/config/export/..., 1800 data/config/export/main/asset/...) that follow a game switch.
  - BUG FIXED - Compare Two Folders ran without the selected game (failed without an auto-discoverable install; report said 117 for 1800 folders).
  - BUG FIXED - an install whose game was typed in (auto-detect failed) broke every job: the engine re-guessed and failed; an explicit --game is trusted now.
  - BUG FIXED - Launch Blender never installed/updated the add-on although the Tools status says "auto-updates on Launch Blender"; it now runs the add-on check/update first (the installed 5.3 copy was 16 files behind). Status texts that promised a Blender install corrected.
  - Fixed: add-on setup read a Tk variable on its worker thread; options that have no effect are greyed (Alpha / Delete .dds with keep .dds, Verify on dry run or patch changes); empty Output Folder uses the default the preview shows; a Browse-picked default folder follows a game switch; Blender profile description lists its real extensions; Diagnostics tooltip names the logs folder.
  - Harness: every button of Extract, Tools and Log ran with no exception or stuck state in both games (Load Order, Profiles, Folder Sizes, Index Diff, Find, Layers, Check Archives, Audit Descriptor Chains, Verify, Compare, Overwrite report, Blender check, SHA-1 write/verify, Locate…, folders, diagnostics, trace, Clear, Save Log, Find/Next). Tests: tests/test_extract_tab_fixes.py.
- Tests: tests/test_rda_format.py builds real RDA v2.0/v2.2 archives and a FileDB index (39 tests: compression, memory-resident blocks, XOR, tombstones, load order, merged view). No parser bug found.
- Audits: docs/shared/audits/architecture-audit.md (app/ internals), root-audit.md (scripts/tools, logs/reports, test coverage, launchers; taken out on 2026-12-25).
- BUG FIXED - tools/dev/verify_static_render.py exited 0 even when a check failed or a fixture GLB was missing; it now exits 1. Two audits fell back to a non-existent tools/rdm4-bin.exe; all audits now find rdm4 through external_tools and share one archive helper (tools/audits/audit_common.py). tests/test_tools_smoke.py fails if a tool uses a browser attribute that no longer exists.
- NOTE: the scratch assets1800.xml dump used for earlier counts was also cut at 64 MB.
- FIXED 2026-12-19 (problems.log + sweep audit across 117 & 1800):
  - **Anno 117 8K texture cap (`MAX_PIXELS`)**: whole-game DDS census found 51 Anno 117 textures above 40M pixels (50 at 8192x8192 = 67.1M px on `ceremonial_ground`, `food_wine`, `gambling_house_01`, `theatre_01`, `volcano_mesh_03`, `world_map`, plus one 8960x8960 = 80.3M px UI texture; 1800 has 0). Previously `MAX_PIXELS = 40_000_000` rejected them, leaving hills without normal/metal maps and ground decals untextured. Raised `MAX_PIXELS` to 85,000,000 (and `Image.MAX_IMAGE_PIXELS` around `Image.open`). Verified on `ceremonial_ground`, `food_wine`, `gambling_house_01`, and `theatre_01`: all 8K normal/metal maps and ground decals now decode and bind cleanly.
  - **Anno 117 half-float (`4xF16`) vertex color recovery (`rdm_glb_colors.py`)**: whole-game RDM descriptor census found 140 Anno 117 meshes with `COLOR` `storage=6, count=4, interpretation=0` (`roman_gate_wood_die_04_*`, `roman_gate_die_06_*`, `impact_ground_big_01`, etc.; 1800 has 0). `rdm_mesh` already quantized `4xF16` to 0..255 RGBA bytes, while `extract_rdm_c4b_channels` raised `RdmColorRecoveryError` on Export GLB / Blender conversion. Added `4xF16` quantization to `extract_rdm_c4b_channels`; verified on `roman_gate_wood_die_04_01_lod0.rdm` (75,340 verts), `roman_gate_die_06_01_lod0.rdm` (107,556 verts), and `impact_ground_big_01_lod0.rdm` (12,879 verts).
  - **Game-switch fingerprint race (`archive fingerprint unavailable`, 87 WARNs)**: `scan()` worker computed `fingerprint` from the game/install snapshot it scanned, but `scan_ok` discarded it and `_scan_done()` re-ran `Install.detect(self.app.game, self.app.install_path)` on the UI thread — failing with `ExtractError` whenever `self.app.game` or `install_path` had moved between scheduling and completion, leaving `_asset_cache_fingerprint == ""` and disabling the disk `asset-guid-v4` cache (forcing 12–20 s `assets.xml` re-parses). `scan_ok` now passes `fingerprint` straight to `_scan_done()`.
  - **Pure light/particle assembly CFGs (`package_debug.non_mesh_children_reason`)**: CFGs whose `<Files>` contain only light-only CFGs or particle `.rdp` references (e.g. Anno 1800 `data/jp/graphics/effects/buildings/fireworks/ship_fireworks.cfg`) previously failed with `"Mesh preview failed: CFG package contains no convertible .rdm models"`. They now display `Nothing to draw` with a clear count of light-only / particle children.
  - **Hunt 4 (`invalid command name "..._drain" / "..._poll" ("after" script)`)**: `App.destroy()` (when called directly without `on_close()`) and `AssetBrowser` destruction left recurring 80 ms `_drain` and `_poll` `after` timers active in Tcl, firing on destroyed commands. Overrode `App.destroy()` to cancel `_tick_id`, `_drain_id`, `_titlebar_after_id`, `_prewarm_after_id`, `_rescan_after_id`, and `AssetBrowser._cancel_timers()`, and tracked `_poll_after_id` on `<Destroy>`. Verified clean teardown + unit test `CleanDestroyTests`.
  - **Hunt 3 (Anno 1800 Game vs Forest lighting verified live)**: rendered real Anno 1800 `agriculture_01.cfg` on RTX 4090 OpenGL under `Game` (`panorama_noon_diffuse.dds` + `moderate_01.xml` warm sunlit noon, mean RGB `[55.36, 53.59, 49.02]`) vs `Forest` (`forest.exr` cool studio SH + AgX, mean RGB `[44.49, 46.62, 47.07]`) and visually verified both screenshots.
  - **Pillow 14 deprecation + multi-Python launcher fallback**: replaced `Image.getdata()` in `app/debug_tools.py` with `tobytes()` (0 warnings under `python -W error`), and updated `anno-rda-gui.cmd` so if the default `py -3` lacks `Pillow` (e.g. Python 3.14 alongside Python 3.15 with Pillow 13), it automatically selects the `python` on `PATH` that already has `PIL` before prompting to `pip install`.

### PNG transparency keys

In v0.0.20, `anno_bench compare` treated a transparent RGB color as opaque. In
`3bab6cc5`, the reader restores the filtered RGB rows before comparing each pixel
with the [PNG transparency key](https://www.w3.org/TR/png-3/#11tRNS). A match in
all three channels gets zero opacity. Every other pixel keeps full opacity. This
applies to supported 8-bit truecolor PNGs. Palette and grayscale PNGs remain
outside this reader's scope.

Main compared a 3 × 2 image with three matches and three near misses. The old
benchmark reported equality with opaque RGB. The new one reports three opacity
differences, a maximum of 255 and no RGB changes. It matches all six pixels of
the equivalent RGBA image. `--out` wrote four panels. The regression test and
command help are in `45e90968`.

Main compared the release viewer against a debug build with the new reader.
The Anno 1800 `heavy_04` and Anno 117 `field_wheat` single-model views each
matched all 9,216,000 pixels at 3840 × 2400. Both builds reported GL error zero
and logged 19 driver messages in Anno 1800 and 15 in Anno 117.
These two views check for regressions.
The synthetic image tests the key itself. No island run or Blender round trip.

Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-01.

## Continued audit fixes (2026-12-19)

- Depth-aware CFG parsing: `cfg_text.config_blocks()` now used for animation, sequence, transform, instancing, decal, file and model-animation block splitting; nested `<Transformer>` / `<Materials>` / `<Props>` configs stay inside their parent and trailing `<ConfigType>` (Anno 1800 underwater/fancy fence) is still recognized. Added `tests/test_config_blocks.py`.
- Decoder child processes now close `stdout` (and kill-wait correctly) in `sound_decode_worker._Worker.close`, removing the shutdown `ResourceWarning`. Added `tests/test_sound_decode_worker.py`.
- `app/shader_params.py` now parses Anno 117 `.fxm` and Anno 1800 `.fxh` layouts, searches all shipped shader folders, handles color/bool defaults, and is installed from `AssetBrowser._scan_done`. Added `tests/test_shader_params.py`.
- Full suite: 1434 tests pass with `python -W error`.

## Log-driven fixes (2026-12-19)

- Fixed `NameError: name 'rdm_meta_count' is not defined` in `_patch_converted_glb` by importing `rdm_multimesh.meta_count` locally.
- Fixed `NameError: name 'doc' is not defined` in `_convert_rdm_in_memory` path (stale generated-code path removed by current in-memory conversion).
- Fixed filter worker crash (`_files_of_named_assets` argument count / staticmethod) and restored the named-asset mesh/map expansion.
- Hardened game-identity lookup against a non-dict `entries` value instead of crashing.
- Hardened embedded-texture decoding against interpreter-shutdown `ThreadPoolExecutor` failures by falling back to sequential decode.
- Removed the `name=` keyword from the debug-log flusher thread so test-patched `threading.Thread` shims that do not accept it still work.
- Current code already raises the texture cap to 85M; old 40M log entries come from a pre-fix app process.

## UI polish (Assets drawer, viewer, dialogs, theming) (2026-12-19)

- Assets drawer: search box gained a clear (x) button, Esc clears the query, then closes an open drawer; Ctrl+F opens the drawer (or log Find) and selects the query. Search tooltip added; right-clicking a section header no longer toggles/preview the section, it offers Expand/Collapse Section.
- Preview header: statuses surface in the app status bar when idle, and copy/export/debug/save results write directly into the action hint; action hint/notes now share the themed tooltip registry (no stale palette after theme switch, tooltips clamp to the screen and hide on click/destroy).
- Asset list colours now follow Dark / Light / High-contrast themes (previously dark-only row colours were left on light backgrounds). Closing the drawer from the toolbar reflects its state; ToolTip no longer leaks an orphan popup when a widget is destroyed.
- 3D viewer: Outliner panel rebuilt with a theme-aware header, filter box (matches part file, material, shader or IFO rows), clear button and themed tree/properties, with hairline dividers; Display and Sound menus are themed and repainted on theme switch; the hint line names R (shading) and L (world), and F12 hint flashes restore safely; Project Changes window now has scroll, copy and Esc-close.
- Scene Arrange window (app/scene_panel.py): themed Toplevel, scrollable asset table, larger hit targets, status line, Ctrl+Enter applies, Esc closes, and it follows App theme switches.
- Report dialog: accepts theme colors, adds Find/Next (Ctrl+F, F3), copy/close and keeps line-column tag indices (no quadratic 1.0+Nc indices in dependency reports either). Fixed stale status.set call in Blender round-trip check and Ctrl+B now toggles the drawer.
- Log tab: command line inserted in soft colour, ERROR/Traceback lines in error red, WARN/warning lines in warning amber; queued UI callback exceptions are logged through debug_tools.
- Closing the app now stops the whole job tree (same as Stop), not only the parent process.
- Tests: tests/test_ui_polish.py (11). Full suite: 1456 tests pass with python -W error.
- Fixed a regression from the earlier `name=` removal: `debug_tools._ensure_flusher()` now starts its real daemon thread through a captured `threading.Thread` reference, so a test that patches `threading.Thread` with an inline runner no longer runs the endless log-flusher loop inline (isolated filtering tests hung; full suite hid it only when the flusher already existed).

## Debugger traceability rewrite (all diagnostics share one trace id) (2026-12-19)

- `debug_tools.begin_capture` now owns a trace id (normalised from `trace`/`trace_id`, generated when absent), records start/finish/duration, auto-attaches the active trace id to every log line in the capture, exposes `capture_trace_id()` / `update_capture(**meta)` for late artifacts, and writes trace headers with `Asset`, `Trace`, `Session`, `Started`, `Finished`, `Duration`, `Result` plus `== PROBLEMS` / `== TIMELINE` sections (format required by tools/dev/debug_summary.py).
- Every debugger report now carries the same schema: `schema=1`, `debugger`, `trace_id`, `generated_at`, `duration_ms`, `sources` (which game-data/viewer APIs produced which counts, with paths/status/elapsed), `issues` (each `{code, severity, message, evidence}`), `issue_count`, while keeping existing fields (`problems`, `missing`, `trace`, ...) for compatibility: package_debug (`package`), anim_debug (`animation`), package_motion (`motion`). Stable issue codes: `PACKAGE_SCENE_SCAN_FAILED`, `PACKAGE_MISSING_ENTRY`, `PACKAGE_BAD_TRANSFORM`, `PACKAGE_UNMAPPED_SHADER`, `PACKAGE_UNBOUND_TEXTURE`; `ANIM_NO_FC`, `ANIM_ACTOR_NO_MODEL`, `ANIM_STEP_NO_SEQUENCE`, `ANIM_WALK_STANDIN`, `ANIM_WALK_JUMP`, `ANIM_STEP_FLAG`; `MOTION_CFG_UNREADABLE`, `MOTION_MISSING_CLIP`, `MOTION_STILL_MODEL`, `MOTION_PROBLEM`. Text reports print `Trace`, `Generated`, `duration`, `Issues` and package `Sources`.
- `AssetBrowser.debug_selected_package` creates one `debug` trace id, starts a dedicated capture before the first debugger and passes the id through package + animation + motion (each in its own try/except, so one failing debugger no longer skips the next), attaches report paths to the trace header via `update_capture`, writes the trace file, records `trace_file`/`artifacts`/`debugger_errors` in JSON/text, logs begin/done/failure with the trace id, and opens the report window with txt + json + trace files. `tools/dev/debug_summary.py` reads the new trace headers (`trace_id`, `started`, `duration`).
- Tests: tests/test_debug_traceability.py (6: capture header + auto trace id, late metadata, package schema/sources/coded issues, animation/ motion coded issues + sources, trace summary metadata). Full suite: 1490 tests OK under `python -W error`.

## Test suite repaired after the runtime-read rewrite; cloth wind (2026-12-20, fourteenth pass)

- STATE FOUND: the full suite had 65 broken tests of 1,625 (46 errors, 19 failures). The earlier passes had run only the test files they touched.
- FIXED (`app/viewer_cloth.py`, 1800 sails/flags/banners): each cloth part copied the ambient wind once, when it was built. `set_ambient_wind` runs when the renderer draws, so a part built first kept zero wind for good. The wind is now read on every step.
- FIXED (`app/cfg_text.py::material_records`): `cMaterialBlendModifier` was looked up for every material. Only MATERIAL_BLEND_ENABLED shaders read it and 1800 does not declare it, which logged 1,687 false `NF-MATERIAL-DEFAULT` warnings.
- FIXED (Blender add-on): `glb_animation.py` and `rdm_animation.py` in `io_annocfg` had drifted from `app/`; copied again.
- VERIFIED (thirteenth pass, ground decals): 43 of 1,441 unique 1800 and 42 of 879 unique 117 decal materials built in memory from shipped CFGs: all keep BLEND and the terrain-decal path; normal map bound on 42/43 and 39/40 of those that name one; parallax bound on 19 and 30.
- MEASURED (joints a clip does not name): see `game-data-scan.md` section "Skeleton root renamed by the clip". The identity rule that replaced `root_fit` is better than the rest pose; it stays INFERRED until the exe's pose code is read.
- TESTS: `tests/shipped_fixtures.py` holds the shipped shader/schema excerpts (with file and line) the runtime readers parse, so the tests run without a game. `test_skin_root_fit` now covers the identity rule.
- RESULT: full suite 1,627 tests OK, twice; `test_feedback_actors` no longer leaves empty folders in %TEMP%. Not rendered in the viewer.

## Exe search scripts (2026-12-22)

User: "keep fixing bugs in the scripts".

- The offline searches in IslandEditor-Old (`tools/re-scan/pe`) read only
  Anno1800.exe and miss AVX instructions, so on 117 their "not found" means
  nothing. New `tools/dev/exe_search.py` (both games, about a second): strings
  and their users, references, structure offsets, constants. It finds every
  1800 write of +0x13c the old search found, and more. Tests:
  `tests/test_exe_search.py`.
- `bn_job.py` (both copies) counted the time other agents' jobs took as its
  own and gave up with "is Binary Ninja running". It now waits for its turn
  and says what holds the queue.
- IslandEditor-Old `string_addr.py` listed every string of the exe (about 30 s
  with the shared queue blocked); now under 2 s for four strings.
  `disasm_around.py` printed float constants as text ("2>333>"); now as numbers.
- **THE EXE SEARCH IN RUST (2026-12-25)**, user: "keep them in this project. but in rust"
  - `rust/research` builds `tools/dev/anno_research.exe`, a program of its own and no part of the app: `text`, `refs`, `field` and `floats` as in `exe_search.py`, and new `slots` (functions of a table, bare jumps followed), `bytes` and `sections`. No crate from the internet.
  - Sections go by the flags of the header, never by name: 117 has code in ".rdata", 1800 also in ".text1" and in small ones such as ".xdata".
  - CHECKED on both exes: 24 searches gave the same lines as `exe_search.py`; in one the order differs (the program goes by address). `slots` against `vtable_slots.py` on 24 tables of 1800 (117 has no old script: 12 tables of each game followed by hand), `bytes` and `sections` against the files.
  - TIMES beside other programs, whole run with start: `text SequenceID` 0.8 s instead of 4.6 s (117) and 1.0 s instead of 6.5 s (1800).
  - `addresses` (25 December) looks at every decoded address in the Rust sources: 299, of which 253 have their instructions compared (127 in 117, 126 in 1800); all fit the exes in `tools/`, none is missing or moved. The other 46 are in `occlusion_1800.rs` and are read with a check of their own.
  - SECOND PART, fields: `readers` (was `lgroup.py`), `storers` (`fgroup.py`), `writers` (`dispwrites.py`), `global` (`globalfieldwrites.py`), `tag` (`serializers/tagxref.py`). They also see AVX forms, so they work on 117, offsets below 0x80, and all parts of a function together.
    - CHECKED on 1800, the only game the old ones read: every function or write of the old ones is there, but for two faults of theirs. `lgroup.py` takes the byte 0x24 of an indexed address for an offset (4 of its 75 functions for 0x20 to 0x30), and `globalfieldwrites.py` runs over the end of a function (1 of 5 hits). `tag`: the same 321 places, fields and readers for 12 tags; where the function differs, the old one named a later part of it.
    - On 117 `tag` also tells the field since the fourth part below.
  - SECOND PART, archives: `index` (`rda_index.py`), `files` (`rda_files.py`), `census` (`rda_tag_census.py`), both games. No crate: it unpacks by itself.
    - CHECKED: the index is the same, byte for byte (496,123 entries of 117, 1,147,414 of 1800; 0.9 s instead of 2.7 s, 2.1 s instead of 7.1 s). The files and their archives are those the app sees (430,836 and 441,372), 251 files the same byte for byte. The order is by the archives' numbers and names; it gives the same files as the games' own list.
    - The old census also counted files that a later archive deletes (1,596 of 1800). Without them both have 11,879 tags with the same counts; for 459 the example is of another file. Census: 4.8 s (117), 4.7 s (1800).
  - THIRD PART, whole readers: `schema` (was `serializers/schema_extract.py`), `catalog` (`serializer_catalog.py`), `tables` (`name_tables.py`). `catalog` and `tables` take the tags from what `census` writes.
    - CHECKED on 1800: the 27 saved trees of the .cfg types and 3 more lack nothing; the same 33,436 places of tags; the same count of tags in each of the 8,568 functions; the same 339 name tables with the same entries and readers. In the catalog 596 readers have more classes inside and none has fewer, because all parts of a function count, and its last jump and bare jumps are followed. File kinds are ordered by distinct tags; the old one counted a tag each time it was read.
    - `schema` also tells what the old one left out in silence: classes shown before, deeper levels, readers with tags of their own. Calls through a table of functions are NOT followed; find those with `slots`.
    - 117: 8,104 functions take shipped tags, 5,657 of them outermost; 7 name tables.
    - Tests: `test_serializer_research`.
  - FOURTH PART, the fields of 117 (addresses of the analysed copy). 117 hands a tag over in its own way, so it has its own rule (`records.rs`); nothing of 1800 is used.
    - PROVEN: rcx = the file, rdx = the place of a record with the tag's name and length, r8 = the place of the value. Text files: {name, length}; 0x14042ddf0 finds the tag by length and `memcmp` and hands r8 on to 0x14042ac60, which writes the number there (0x14042acee). Binary files: {number, name, length}; 0x1403f78e0 writes through r8 at 0x1403f793e. The number (0xcea513b5 for `SequenceID`) is no CRC-32 of the name: UNKNOWN.
    - The program follows the values through the whole function (`decode.rs`, `flow.rs`). A call counts only if the length in the record is the one of the name. A field is told only if the reader really reads or writes at r8: 0x14042c0e0 has two arguments, and r8 then holds a leftover. Lengths and offsets that 117 hides (a number xor or minus one in the code) are worked out.
    - CHECKED: 4 functions with 25 fields against the raw disassembly, all the same, two hidden offsets fit the gaps. All 19,444 shipped .cfg: 3,282,481 values of tags with one kind of reader (decimal, whole number, yes/no) have the form that reader takes, but for 3 `-nan(ind)` that are shipped so. 1,438 neighbouring fields: 15 overlap; the 8 looked at are `x` and `xf`, two names for one value.
    - Of 11,844 shipped tags in the code 6,948 have a field. NOT TOLD: 17,679 of 39,984 places where a name is taken but not handed over in such a record (comparisons, tables, other calls), and functions reached through a table of functions. Most `0x140401f80` go to the stack: the text is turned into a number afterwards, and that step is not followed.
    - A tag can stand several times in the 117 tree: opening, reading and closing it are calls of their own.
    - FIXED: in 117 the next byte E8 was taken for the call, also inside another instruction (`ShaderID` got 0x14a9efe35).
    - 1800 is unchanged: the same 11,879 tags line for line, 35 trees the same.
  - FIXED in both searches: the `movq` that loads (F3 0F 7E) was told as a write.
  - NOT MOVED, because nothing in this project runs them: `bittests`, `sse_run`, `st`, `f0`, `fst`, and `fgroup32` and `hset`, which only an old note in the 1800 water map names. `storers` does what `fgroup32` did.
  - Tests: `test_archive_research`, `test_exe_research` (with the answers of `exe_search.py`, recorded before it was taken out).

- **WHAT WAS TAKEN OUT (2026-12-25)**, user: "what we dont need anymore remove it". Everything lies in the folder
  `anno-rda-extract-removed-2026-12-25` beside the project, in its old places, with `LIST.txt` (304 files, 769 MB).
  - Replaced by Rust: `tools/dev/exe_search.py` (now `anno_research.exe`), `tools/dev/binja/` `bn_job.py`, `bn_gui_bridge.py`, `bnlib.py`, `queries/` (now `bn.exe`), and their tests `test_exe_search`, `test_binja_job`. The small exe of the first one is now `tests/small_exe.py`.
  - Doubles: `audit_all_rdm.py` (part of `audit_rdm_categories.py`), `extract_studio_worlds.py` (nothing read its file), two older copies of the film recorder; `film2.py` is now `film.py`.
  - Outdated docs: `docs/shared/archive/`, `docs/shared/audits/root-audit.md`.
  - Old output: pictures and overwrite pages in `reports/`, Blender checks of 2026-12-07 (their two quoted summaries stay), package reports and tool logs in `logs/`.
  - Kept: every module of `app/` (each one is used), the four sample models of `verify_static_render.py`, the tables of the audits.

## Controls that did not work properly (2026-12-22)

User: "find similar bugs".

- FIXED: LOD, sequence, state and scene changes went through an empty page and lost the camera, pause, speed, hidden parts and display choices. The old view now stays in front until the new one has drawn (`app/view_state.py`), if there is memory for both, and in the exploded view until its pieces and its card are there too ("Fix the card" below). MEASURED in the running app (heavy_07, food_02, heavy_glass, base_station_neutral_01): 0 moments without a view, camera unchanged.
- FIXED: Static showed an old picture after a LOD, sequence, ground or scene change (cache key); Orbit and Static did nothing for an .rdm opened as a package or a scene; the active Orbit button built everything again; the 3D tab switched Static to Orbit; Textures, XML and Deps lost the camera.
- FIXED: a click on the open CFG's row loaded it again; the untouched asset got the project's compare buttons; a picked sequence could remove its own picker.
- FIXED: hidden parts kept their shadow; Pause and speed did not reach water; no Pause for models with smoke or cloth only; no lamp marks in Material mode; frame step jumped to another moment; "." framed animated parts at the package's middle; viewer keys were dead after a drop-down and in the outliner; wrong eye icons and properties in the outliner; Shift+drag moved the first of two copies.
- FIXED: a clip many people play was read once for each of them on the window's thread (Roman baths: 208 reads). It is read once, on the loader's thread.

TESTS: `test_terrain_adapt` (one class per game, decals, control), HeightTest in both `test_feedback_engine_*`.

NOT MOVED: skinned parts, and entries hung on a joint (the engines adapt their pose every frame).

## Wrong and unclear lines in the logs (2026-12-22)

User: "keep tracing all logs and fix all things".

Rule: WARN and ERROR name what the viewer gets wrong or misses. What the game ships that way is INFO.

- FIXED (`anno_asset_browser._collect_cfg_package_nodes`): a DECAL whose own steps hide it was still drawn. Models were
  already gated. PROVEN per game: 1800 `ZBE::vfunc11` 0x141c9d590 calls each step's slot 0xd0 with the mask and a zero
  hides the decal; 117 (analysed copy, not the newer installed exe) loop 0x142323ff0, slot 0xe8. Voada town hall drew a
  grey patch the game never shows. Counts are in `game-data-scan.md`.
- FIXED: a decal its sequence shows and hides is gated per frame like a MODEL, and takes the links of the FILE above it.
  CHECKED on 117 `impact_ground_big_01.cfg`, sequence 100690433: shown at 8 s, gone at 9.5 s of 13.3 s.
- FIXED 2026-12-23 (`debug_tools._log_dir`): a script outside `app/` that borrows the app's code wrote into the user's
  `logs/`. All 23 sessions left in the rotated logs were such scripts, with 932 warnings; no app session was left. They
  now log to `logs/tools/`, like the scripts in `tools/`. `ANNO_RDA_LOG_DIR` still wins. `python -c` keeps the app log,
  because the app starts its own helpers that way.
- FIXED 2026-12-23 (`effect_lookup.load_lookup`): "executable not found" was logged for every material; now once per game
  and install folder.
- FIXED 2026-12-23 (`rdm_skin.CompositeRig.fading_slots`): a gated decal fades by its exact alpha; it was switched off at
  half. PROVEN: COLOR_TRANSFORM blends linearly and multiplies the instance alpha (117 analysed copy `0x14231dbc0`; 1800
  `0x141c952b0`), and the shipped shaders multiply the blended alpha by it (117 `functions_pbr.fxh`, 1800
  `model_common.fxh` `psBaseOutput`). Decals blend, they are not dithered, so the fade needs no `DitheredClip` pattern.
  CHECKED on 117 `impact_ground_big_01.cfg` and `impact_sand_big_01.cfg` in captured frames: whole until 6.67 s, about
  half at 9.67 s, empty ground from 12.67 s. No 1800 decal is known to be toggled by its sequence, so 1800 was not seen.
- FIXED 2026-12-23, Anno 117 only (`shader_sources.fades_by_dither`): a gated mesh fades in the `DitheredClip` pattern;
  it switched at half opacity. PROVEN: `model_common.fxh` clips by the instance alpha in every effect that defines
  `ENABLE_USE_ALPHA_DITHERING`; the viewer reads that define from the material's own effect. A part whose materials
  do not all fade still switches. 24 shipped 117 CFGs have such a colour gate on a MODEL (sails, impacts, info icons).
  CHECKED in captured frames: at opacity 0.488 the clump of `impact_ground_big_01.cfg` keeps 48.9 % of its picture. The
  opacity of `caeso_sail_01.cfg` and `impact_earth_mid_01.cfg` falls evenly over the times in their CFGs.
- CLOSE: 117 models get their alpha in 16 steps (`UnpackModelAlpha`); the viewer fades them without steps.
- CLOSE: gated 117 cloth switches at half opacity. `cloth.fx` dithers only its reflection and shadow; its transparent
  pass blends, and when the game picks that pass is UNKNOWN.
- OPEN: gated Anno 1800 meshes switch at half opacity in the viewer; the game blends them. Rule, Anno1800.exe:
  - PROVEN: COLOR_TRANSFORM `0x141c952b0` multiplies the state's colour (`+0x24`, alpha in the top byte). The model's
    update `0x141caa610` keeps the top 4 bits of each byte in the instance's `+0x9c`, so alpha has 16 steps, rounded down.
  - PROVEN: every frame `0x141d94900` asks each instance which draw list each material goes to (vtable slot 4,
    `0x141cab7b0`). `0x141cab849`: `(+0x9c & 0xf000) != 0xf000`, so any alpha below 15/15, gives list 8 instead of list 1
    and the depth pre-pass (0x100). A material opacity below 1 (`0x141cab859`) and shader types 2, 6, 7, 14 and 15 do the
    same; later branches give type 6 list 4 and the cut-out types 4 and 5 list 0x40.
  - PROVEN: list 8 is drawn by "Transparent Models" `0x141ed5c60`, which passes 1 as render state index (`+0x1280`);
    the opaque pass passes 0. PROVEN (2026-12-26, job 34): that index is read by `0x141f1e215`/`0x141f1e51a` and passed through `0x141cdd240` to the draw call, which selects `SetStateBlock(..., 1)` of the shipped technique; see `ANNO1800-MATERIALS-SHADERS-MAP.md`, "Which state block a model material draws with".
  - PROVEN (`model_common.fxh`, `model_pbr.fx`): state 1 is `sbModelAlpha`: premultiplied blend, depth test LESS_EQUAL,
    depth writes ON. Colour alpha = cOpacity * instance alpha after the alpha test. No dithering, except in the shadow
    (`model_footer.fxh` `psShadow`, `DitheredClip`). Transparent models are not sorted by distance.
  - 73 shipped 1800 CFGs have a colour gate on a MODEL that a sequence toggles (151 gates), mostly ships and airships
    that sink (sequence 1005).
- FIXED (`plant_wind_1800.SHADOW_UNIFORMS`): both shadow passes asked for `u_ripple_normal_intensity`, which only the
  fragment shader's normal code reads.
- FIXED (`cfg_text`): `NF-MATERIAL-DEFAULT` was logged by callers that read only texture names and passed no schema, by
  alpha fades whose CFG states both heights, and for water values that belong to the other game.
- FIXED (`debug_tools.health_level`): DEGENERATE, LOW_RES_TEXTURE, PLAYER_DYE and SOURCE_PIECES are logged as "shipped as
  is". UNTEXTURED leaves out materials whose CFG states DIFFUSE_ENABLED 0.
- FIXED: a sampler that was read (`engine_sampler`) and an effect its sequence keeps off (`particle_assets`) are INFO.
- FIXED (`mesh_viewer`): an object that only cuts a hole (`terrain_cutout_sphere.cfg`) says so instead of a traceback.
- "partial package mesh not cached" now names its reason. `roman_ruins_group_level3_02` stops at the 3,000 part cap
  (`ANNO_PACKAGE_MAX_PLACEMENTS`): parts were missing there.
- FIXED 2026-12-24 (typed limits; both games):
  - `PACKAGE_MAX_PLACEMENTS` was 3,000 and has no limit now. `roman_ruins_group_level3_03.cfg` of 117 places 3,922 things, so
    922 were missing. MEASURED uncapped: 52 s to load, 6.2 GB, 14 ms a frame, no error. The environment variable still sets one.
  - The picture list of an object stopped at 60 pictures; it shows all of them (345 for the Egyptian apothecary). Each small
    picture is now unpacked from the smaller copy inside the file (`dds_mips.small_copy`), not from the full size. MEASURED on
    90 pictures per game: 3.3 to 0.5 s in 117, 0.8 to 0.3 s in 1800, mean difference at most 4 of 255. Test: `test_dds_mips`.
- FIXED 2026-12-24 (`mesh_viewer._fit_sized`): people and animals of 1800 stood with their heads outside the picture, and small
  3D icons were framed too far away. The camera was placed for the modelled size, worked out before there was a picture, while
  the game's `unit_scales.xml` draws them larger or smaller by the camera's distance (1800 people 1.3 times up close). They are
  framed again once there is a picture. CHECKED: 9 objects of 1800 and 6 of 117, at least two of nearly every size rule; each
  has 8 % or more room above and below. 117 has its own table and is 1.0 up close for people. Tests: `test_first_picture`.
- NOT AN APP FAULT: about 6,000 "executable not found" and "--game 1800 does not match" lines came from scripts that set
  `app.game` but left `app.install_path` on the other game, and wrote into `logs/`.
- FIXED (`debug_tools.model_health`): the ANIM_STRETCH warnings of `trader_caecilia` and Egyptian `residence_tier03_estate01`
  were false. The pose is the game's: PROVEN from the shipped 117 `shaders/fx/animation.fx` (whole key translation, times the
  parent, then the inverse bind; no length correction) and `functions_skinning.fxh` (linear blend of NumBonesPerVertex bones).
  MEASURED: the viewer's bones against that calculation on the raw keys, 8 moments per clip: at most 1.2e-06 units apart, in
  47 mesh and clip pairs (Caecilia 1, the estate 10, `chemical_egyptian_blue` and `food_khak` 36). Not covered: the
  half-float rounding of the game's compressed keys, and the crossfade between two clips.
- WHY IT STRETCHES: Caecilia's clips slide her sleeve bones off the elbow (`sleeve.L.001` by up to 2.8 units), and her mesh
  ships with 3 bones per vertex. At the estate it is the cloth between two walking knees.
- NOW: a few such edges are SKIN_STRETCH (INFO). ANIM_STRETCH (WARN) means an edge got longer though both ends follow the same
  bones alike, which rigid bones never do, or that 1% of the edges stretch. A wrong bone on a small part of a big building
  can stay under that 1% and is then only an INFO line.
- TESTS: `test_log_levels`, `test_sequence_visibility` (1 new).

## Guard: a change for one game must not change the other (2026-12-22)

User: "we need to keep separate both games code".

- ADDED: `tests/test_game_imports.py` (no new import of the other game's module) and `tools/audits/audit_games_apart.py` (`save` before a change, `compare --meant <game>` after it). How to use them: `tools/audits/README.md`.
- CHECKED on scratch copies, 80 objects per game: no change gives 0 differences in both games; the hammer rule undone in shared code and meant for 117 gives LEAK (1800: 8 objects, 117: 4); a change in `feedback_random_117.py` gives 117: 34, 1800: 0.

## Cleaner bars: one job per bar (2026-12-23)

User: "we need to polish our UI", clean, user friendly, easy to use.

- Top bar: menus, workspaces, status, Game, Output. The two icon buttons beside the game list are one "…" menu.
- Asset header: title, views (3D, Images, Dependencies, XML), model list, Orbit/Static, then More (Export GLB, Debug report), Blender 3D and Extract Bundle.
- Viewer bar, in groups: Reset view, View menu, Outliner | scene, compare, LOD | shading, world, lighting | play, ground, sound. The View menu (`app/viewer_menu.py`) holds the display switches, zoom and part actions with their keys, in place of the hint line.
- Timeline: the sequence list is labelled Animation; Bones moved to the View menu; clip facts are the time's tooltip.
- A clicked part is written once, at the bottom right: name, file, picture. All other material facts are its tooltip (`OneLineLabel` `detail`).
- Bottom left leaves out "0 missing", "0 unsupported" and the GUID link count; the tooltip keeps the full text.
- `ToolTip` moved to `app/tooltip.py`, so the viewer uses it too.
- Bar buttons are as wide as their text (the clam theme forced 11 characters); at 1366 px the game list was crushed and the viewer bar took two rows. The drawer button is now "Asset list", because "Assets" is also a workspace.
- CHECKED in the running app on one Anno 117 asset (kandis_ship_02), 3840 and 1366 px wide, dark and light; tests in `test_ui_polish.CleanBarTests`.
- Second pass, user: "needs to feel its real viewer and not some kind of a toolbars debugger". It replaces the viewer bar, timeline and header described above:
  - One player bar: play, position, time, animation, then Sound, Light, View and full screen. LOD, speed, frame steps, ground height and the inspection switches are in the View menu; shading, worlds and light settings in the Light menu (`viewer_menu.fill_view`, `fill_light`).
  - Full screen (F11, Esc leaves) shows only the 3D view and the player bar (`App.toggle_full_view`, `AssetBrowser.set_full_view`).
  - The bottom bar with counts and notes is off by default: More > Details bar, kept in the settings. Without it a clicked part is named in the top bar.
  - Dependencies, Source XML and the Blender still picture open from More; Orbit/Static shows only while the still picture is on.
  - New keys: Space plays or pauses, Left/Right step one frame. Viewer messages lie over the picture.
- Third pass, user: "keep polishing":
  - The selected part gets a line around it (`gl_outline.py`: mask and full-screen pass) instead of its triangles drawn as lines; that stays as the fallback. A click beside the asset deselects.
  - The position slider is a thin line with a knob (`scrub_bar.py`). The grid's red and green axes show only with the markers on; View > Ground grid (or G) hides it.
  - The title is the in-game name when the game data has one ("Aba (Nile Galley)", not "Ship 02"). "PARTIAL Package" in it is now "some parts missing"; "Complete Package" in the list is "Whole object".
  - FIXED: the start screen was wiped by the first list load and stayed blank. The close button of the asset list was cut off by the counts.
  - Asset list: normal font, section names as written, sideways scroll bar only when needed.
  - Dimmed menu entries use a colour, because Windows draws disabled ones embossed.
- Fourth pass, user: "user friendly and not cluttered with everything". Rule used (Nielsen Norman Group on progressive disclosure, Microsoft on command bars): only what is needed often is visible; the rest sits behind one visible button.
  - App bar: one menu button (Alt+F) instead of File, Run, View, Help; Assets, Extract, Tools; the game. The Log button appears once the log was opened. The output folder is on the Extract tab and in the menu.
  - Asset bar: list, name, 3D/Images, More, Extract. "Blender 3D" is now More > Open in Blender. More > Show one model replaces the model picker, which is on the bar only while a single model shows, as the way back. Dependencies, Source XML, Debug report and Details bar are in More > Inspect.
  - Full screen: the player bar lies over the picture and goes away while the mouse rests on it (`auto_hide_bar.py`).
  - FIXED: the command box on the Extract tab was white with unreadable text in the dark theme (clam's own read-only colour).
- Fifth pass, user: "Simplify Extract tab":
  - Always there: the folder, four choices and Start. The filters show only for "My own selection". Existing files, texture conversion, the check boxes, the command and the size reports are under More options (remembered as `extract_more_options`).
  - While More options is closed, the options in force are named beside it (`extract_options.py`), so a hidden "deletes .dds" cannot surprise.
  - FIXED: after starting maximized, the start screen text stood where the small window's middle was, for about 3 seconds. The archive scan's timer ran before the new size was handled. `App.open_window` now opens at the final size and settles the layout before any timer runs.
- Sixth pass, user: "keep polishing all":
  - Tools: three cards with the usual tasks in plain words; the archive tools, checksums, audits, logs and caches are under More tools (remembered as `show_expert_tools`).
  - Log: the pages are Messages and Files; Copy command and Open output are only in the menu now.
  - Asset list: hint in the empty search box (`entry_hint.py`), no Search button (it filters while typing, Enter searches at once), quiet section rows instead of gold ones, and "Use in Extract tab" only in the right-click menu. "Nothing found" names the search and offers "Show all assets".
  - Loading cards show a moving bar. The mouse controls are shown over the first model in the first three app starts (`controls_hint_shown`), because the details bar that held them is hidden.
  - Thin scroll bars without arrows, invisible while everything fits.
  - The ground grid was drawn in the dark theme's colours on the light background (now `ground_grid.STEPS`).
  - "Orbit" and "Static" are now "Live 3D" and "Still picture"; "PARTIAL package" on screen is "some parts are missing" (logs and exports keep the term).
- Seventh pass, user: "keep polishing":
  - FIXED: in Filters, Group (now "Sections"), Reset (now "Clear filters") and Thumbnails lay outside the drawer and could not be reached. While Filters is closed its check box counts the folder and archive filters in force.
  - FIXED: `("TkDefaultFont", 9, "bold")` is read by Tk as a font family of that name, so headings, captions and the dependency text were drawn in Arial; `ui_fonts.sized` asks for the real family. Fixed-width text is Consolas.
  - FIXED: the last column of the Images page was cut off (cells have a least width; the column count ignored it). Kinds are words (Color, Normal, Metal).
  - Dependencies: one font, white headings, grey details; colours only for problems and results. Paths break at the edge.
  - Keyboard shortcuts have their own window (`shortcuts_dialog.py`) instead of a message box with uneven columns.
  - Extract, own selection: "Folders", "Leave out", "File types"; examples stand in the empty boxes. With large text the Clear button was cut off.
  - FIXED: names from the game's text file were shown as XML writes them ("Food &amp;amp; Drink Venue" in 1800).
- Eighth pass, user: "keep polishing" (the asset list keeps closing after a pick or a tab change: the user decided so on 2026-12-23):
  - Sound menu: Play sounds, Loudness (the eight gains), Play once (event sounds) and the note. Notes are dimmed by colour, because Windows draws disabled entries embossed.
  - Light menu: the game's own light and the studio pictures are separate groups.
  - Parts panel (N): "Parts" and "Details", a hint in the search box. FIXED: triangle counts of five digits were cut off; row height and text follow Larger text.
  - A single texture's way back names the asset ("← Bakery"), not the .cfg.
  - Log: a running job is named once, and the exit code only shows when it is not 0.
- Ninth pass, user: "keep polishing":
  - The app has its own icon (`app_icon.py`, drawn at start) on every window and on the taskbar; before, Tk's feather and Python's icon.
  - Extra windows get the theme's title bar and first open over the app (`_on_window_shown`); Windows put them beside it.
  - FIXED: Arrange scene showed neither Apply nor Close: the list took all the height. It names the assets and never shows "-0".
  - No game found: the start screen says so and offers to choose the folder; so does every action that needs a game.
  - The menu uses the names of the Extract and Tools tabs, in groups. Right-click: extracting first, scene commands in their own submenu.
  - The scene's status line gives assets and triangles; the viewer's limits only from 80 % on.

## Returning from a texture to the model

Main, Shows and Checks (Codex desktop, GPT-6 family, effort unknown,
user label Astra Extra High), 2027-01-02.

Two separate problems affected the **Images** gallery in both games.

- Opening a texture while thumbnails were loading stopped the rest of
  the queue. A late reply could also fill the wrong view. Shows reproduced
  a blank card in a test. In `2cdcf35c` the worker resumes the same grid
  after an enlargement and distinguishes the two image sizes. Switching
  sources replaces the grid. Opening a standalone file still delivers
  the grid request and its full-size request in order.
- The first **Esc** returns keyboard focus to the card. The next **Esc**
  used to clear that focus without leaving the gallery. Main reproduced
  this on Heavy Weapons Factory in Anno 1800 and Replica Sphinx Shrine
  in Anno 117. In `1c8cf7af` the card releases focus and passes the key
  to the existing gallery command. Toolbar buttons retain their usual
  focus behavior.

Main replayed both cases in the unpacked preview. The right arrow opened
the normal map after the color map. The first **Esc** restored all eight
cards in Anno 1800 and all eleven in Anno 117. Each gallery matched its
earlier fully loaded view in all 1,307,404 window pixels. After the second
**Esc**, both models showed **3D**. Both had stayed on **Images** before.
Back and Forward still returned to the expected asset in each game.
The blank-card timing case was reproduced in the test only. No island
or Blender run was involved.

**An opaque texture could appear white.** In the same review, Shows
found that switching images kept the alpha channel active after the
**A** control disappeared. The copy test returned white for a pixel
whose RGB values were 19, 32 and 86. In `b399b242` a new full image
or still clears an unavailable alpha selection on arrival. A thumbnail
or a late reply for another file cannot change the current selection.
Checks reviewed tests for both games, including the copied pixel data.
The Windows clipboard and a live Blender render remain untested.

Main stepped through the same 19 textures in the unpacked browser.
In Anno 1800 all eight textures kept **A** selected. In Anno 117,
the fifth and eleventh textures have no **A** button. Previously neither
had a selected channel. Both now switch to **All**. Selecting **A** again
on the sixth texture carried the choice through the tenth. Both galleries
returned to **3D** after two presses of **Esc**.

## Selecting a row while the preview loads

Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-02.

In Anno 117, opening **Wet Mud** in Azure 1.1.0 moved the visible list while
the mouse button was down. The viewer treated the row under the pointer on
release as the end of a drag. It selected 71 files across three groups.

After `c1f6b664`, a stationary click and a one-pixel movement each selected the
21 files in **Wet Mud**. Deliberately dragging from row 29 to row 27 still
selected 71 files. A click on **Noria (Floodplains)** selected its three files.
The hidden-window tour used the original ZIP. Row numbers depend on window
size, so reproduce with the asset names and check the extraction count.

## Portrait parts in the Rust viewer

Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-02.

**Symptom.** In Anno 117, **Advisor Character (Ben Baalion) Campaign Act 2 Portrait**
opened with horizontal cuts through the face, sleeves and tunic. Setting the direction
to **Outward** still left the cuts. The viewer had treated parts of a person as floors.

**What changed.** Drawing preserved the mesh records in `6cc32fe2`. Shows uses the
catalogue's `Portrait` template in `79be3c95` to keep those boundaries, including where
two records touch or one record uses several materials. Within each record the largest
connected section carries the smaller details. A single-record portrait uses connected
regions without floor cuts. The explosion moves the pieces with their attached details
and skips the extra stone fractures. This is a viewer effect. The archived model is unchanged.

| Installed control | Main pieces | Attached details | Triangles |
|---|---:|---:|---:|
| Anno 117 · [Ben Baalion, Act 2](../../anno117/engine/resources/ANNO117-MODEL-RESOLVER.md#explode-survey--ben-baalion-and-three-other-narrative-portraits) | 8 | 6 | 28,755 |
| Anno 1800 · `portraits/narrative/advisor_01/advisor_01.cfg` | 15 | 56 | 22,312 |

**Checks.** Shows tested opening, isolation, closing and 300 explosion samples per
portrait. All main pieces moved. Checks reviewed both changes. Main compared three
3840 × 2400 views of each intact model before and after integration. All Anno 1800
pixels matched. On Ben, 59 of 27,648,000 pixels differed, by at most 8 of 255.
All six opened views also rendered. The head and tunic now stay whole.

**Limits.** The count describes mesh boundaries, not anatomical parts. Separate eye
geometry can still move away from the head. The Anno 1800 control still reports seven
triangles with invalid bone references. A police flag support also receives a floor
cut outside the portrait path. Those cases need separate checks.

**Survey.** Main counted 76,549 RDM files in both installations and Azure 1.1.0.
Of those, 71,922 contained geometry, 4,624 contained animation only and three failed
to parse. The survey counted levels of detail separately. It found 1,524 files with
multiple mesh records. In 44,688 files, connected sections outnumbered the large
pieces in the older single-placement test with floor cuts disabled. Those sections
can include seams and tiny details. The counts cannot predict how many useful parts
an assembled building has.

## Lighting profiles and ground grid

Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-02. Shows implemented
`35e41ed4`, reviewed by Checks. Files reported input and grid edge cases.

**Lighting.** In `rust/app/src/wishes.rs`, `R` chooses a slot for the light source
and asset lights. Both slots use the same clock, sky choice and studio settings.
The old *Game materials* and *Plain materials* labels implied that this replaced
materials. *Lighting profile A* and *Lighting profile B* now show the actual
source. The shortcut appears on the other profile. Placement still uses `R`
to rotate. The settings panel explains how to enable studio controls.

**Input.** The clock field records the minute displayed when editing begins.
Leaving it alone no longer commits an older minute over a running clock.
A missing clock step disables advance and removes its Tab stop. The user can
still set a time when the game supplies the clock. Strength adjustments use
saturating arithmetic at the integer limit. Reset affects only studio controls.

**Grid.** The earlier Windows tour selected the angled grid on the Anno 117
Replica Sphinx Shrine, then opened the Anno 1800 Weapon Factory. Two presses of
`G` restored the unsupported angled grid in Anno 1800. Now the display uses
the standard game grid there, keeps the angled preference for the return to
Anno 117 and suppresses the ordinary grid while either placement tool is active.

**Verification.** Main ran 69 and 55 steps in two hidden Windows tours of
those assets. Both finished with zero failed steps. Logs show the expected
game, angled, subtle and high-contrast grids, the two profile changes and the
legacy command aliases. On the shrine, pressing Esc closed the settings panel.
Entering 13:05 stopped the advancing clock and double-clicking it returned to
12:00. Reset changed direction from −153° to 0° and strength from 300% to
100%. Main inspected both panel modes at normal and larger text size. The
339 automated checks covered input and placement, with 34 ignored. No physical
mouse, separate Windows scaling setting, full island or engine lighting match
was tested here.

**Reading the lighting log.** Main (Codex desktop, GPT-6.3 Astra, Extra High),
2027-01-02. The Anno 1800 test window showed 13:00 for *Time of day*.
The old `panel tells` log paired it with *Background blur* and put 0° next to
the clock. The panel drew the clock first while the log read its handle last.
Shows `5c62743a` and `d996d828`, reviewed by Checks, use the display order
for both. Existing tours can still write fields 1–4 for the studio sliders
and field 5 for the clock. A disabled clock in studio mode has a blank value.

**Anti-aliasing.** Both games have a quality level and a separate viewer switch.
With *Lighting → Anti-aliasing* off, changing the level still updates the saved
selection. The graphics log identifies the selected levels before viewer
overrides. In Anno 117, selecting TAA also requires game lighting for temporal
smoothing. Wireframe and face highlighting can still change which method runs.

**Replay on `88761b67`.** Main compared 17 readings from a 53-step Anno 1800
tour. All 85 values matched the earlier inputs after accounting for the old
field order. Right moved direction to 1°, Ctrl+Right to 11°, Home to −180°
and End to 180°. An 82-step tour switched from the shrine to the factory
and back with both text sizes. The factory kept the chosen 4× and then 2×
levels with anti-aliasing off. Lighting quality changed to Low and back to
Very High. The switch returned to on and the shrine recovered its angled
grid. Both tours finished with zero failed steps. The tests checked settings
and labels. They did not measure edge smoothing on the GPU.

On the Anno 117 shrine, a separate 78-step tour made 33 level selections
across the preset, anti-aliasing, texture, lighting, shadow and view distance
rows. It returned each row to its earlier level. TAA and 2×, 4× and 8× MSAA
remained selectable with the viewer switch off. The log recorded the switch
turning on again. All steps passed. The [Anno 117 settings notes](../../anno117/engine/runtime/ANNO117-ENGINE-SETTINGS.md)
explain the remaining High shadow quality issue with game lighting.
The log also recorded seven skipped decals for `impact_ground_big_01.cfg`.

## Framing and naming isolated parts

Main (Codex desktop, GPT-6.3 Astra, Extra High), 2027-01-02.
At full separation, zooming the camera changed the view after the browser had
saved its reference distance. An isolated part could advance past the near
plane. Drawing changed the framing in `ba61c17c` to fit the moving selection
using the current view. **Esc** restores the saved view. The tests use projected
bounds. Bounds for articulated details are approximate.

Drawing and Checks counted 79 clipped selections out of 85 at 12 wheel steps,
including 29 near-plane crossings. After the change both portraits passed at
8 and 12 steps, 170 selections with 60 samples each. The maximum absolute
projected coordinate was 0.940. Main used the unpacked application to open Ben,
zoom eight steps, double-click the head, return with **Esc** and close with **E**.
The old isolation cropped the head and neck. The new isolation showed both.
Two additional attempts failed to isolate a part despite a successful tour exit.
Check the isolation message and the actual image before accepting a tour.

Files changed the labels in `22d46e4c`. The short title comes from a single
identified mesh record. When triangles refer to several records or a record
is missing, the name falls back to the available evidence. Details keep numbers
where no specific name is available. The list and selection card agreed on 72
rows for the Anno 1800 advisor and 14 for Ben. All 14 Ben copies retained the
original mesh names. The counts include groups and details.

Drawing repeated the projection and return check for both Outward and Layers.
All 340 cases passed across the two portraits and two zoom levels, with the
original camera restored. Main counted 340 returns in the comparison log.
The label check covered 174 rows across these layouts, 72 and 72 in Anno 1800
and 14 and 16 in Anno 117. This test exercises the camera after selection.
Whether two mouse releases actually reach isolation is a separate check.

**Following up the two misses.** Drawing replayed the coordinates and found
the clicks hit the background after the labels moved. The correct position
hit piece 6. A separate timing problem could lose a valid double-click when
drawing the first selection took too long. In `23108170`, the window thread
timestamps releases before sending them to the renderer. A second label
click is suppressed only for the same label. A new scene clears the history.
With an artificial delay the window received two releases 32.7 microseconds
apart and the renderer handled them 864.1454 milliseconds apart. The old
counter returned one click, the new one returned two and opened the selected
part. Drawing ran the instrumented Anno 117 test and 15 focused tests.
Checks verified the logs. Main did not repeat the temporary instrumentation.

**Unpacked preview.** Main checked both portraits at full Outward separation
after eight zoom steps. In a 1600 × 1000 window, the picture was 1584 × 857
with the asset list hidden and 1140 × 857 with it open. The same fractional
coordinate missed Ben's head after the width changed. Targeting the visible head
in each layout produced the isolation hint and a framed head. The second tour
after the mod closed also captured the full model again after Esc.

On Hannah Goode in Anno 1800, selecting the head opened a group containing
the shoulders. The full group fit the view and Esc returned to the portrait.
An eye and hair were visibly separated. Drawing traced the isolated detail
handling and Main checked `rust/crowd/src/motion/alone.rs`. When there is one
host, `ways_off` moves disconnected details by 0.2 times its diagonal. This is
a viewer choice. The tour does not identify the clicked triangle. The seven
triangles with invalid bone references still appear in the Anno 1800 log.

**Changing floors during isolation.** Main (Codex desktop, GPT-6.3 Astra,
Extra High), 2027-01-02. Checks isolated the Anno 1800 Heavy Weapons Factory's
ground and then its top floor with Page Down and Page Up. Ctrl+Page Down
reported zero of four floors removed and advised pressing the same keys
again. Isolation prevented the action, and the base could never be removed.
Positive requests could also stop a show before the floor check.

Shows `788e4534`, reviewed by Checks, tests availability in `picture/opened.rs`
before stopping a show. In `opening.rs` the test distinguishes isolation,
model support, direction and both limits. Five focused tests passed. Main's
29-step tour of `1a16e7f5` saw the Esc hint for both isolated selections,
then counted one, two and three floors removed after leaving isolation.
The next shortcut kept the base. Restoring all three and trying once more
reported no floors to restore. No tour step failed.

On Ben Baalion in Anno 117, Main played Whirlwind assembly in Outward mode.
Ctrl+Page Down displayed the Layers hint. Four renderer images showed the
initial portrait, the camera moving back after the shortcut, separated pieces
in the dust and the whole portrait after Esc. Ordinary window captures showed
the controls with an old loading message behind them. Use the tour's `picture`
command to verify the 3D content. No physical keyboard or island was tested.

## Exploded view (2026-12-23)

User: "Exploded 3D view", modern, both games. E or View > Exploded view; off by default. It is a viewer's tool, not a game rule: every number in it is the viewer's choice, and nothing is worked out before it is switched on.

- Layers, the default (user: "Build Layers", after the picture in Vectary's article): a building opens straight up by floors, the roof first, with small even gaps; trims, doors and pillars stay with their floor. The files mark no floors (none was looked for in the exe: this is a viewer's tool). `app/exploded_layers.py` finds them: a floor starts where a wide piece starts and no other wide piece goes through; a base or roof may reach into the walls. A roof also comes off when gable walls reach up into it. Parts under 30% of the model's diagonal go with the floor beside them.
  - 117 residence_tier04_02: base, three floors, roof. residence_tier02_01: base, ground floor, upper floor, roof. horse_market: base, room, two straw roofs. 1800 residence_tier03_01: ground floor, upper floor, roof. 1800 residence_tier04_07: three houses apart, each in three or four stories. Without any floors or parts it opens Outward.
  - Floors may still overlap where a small thing, like an inner court, is higher than its floor; the other directions stay clear of all overlaps.
  - Walls in one mesh are cut into stories (`app/story_cuts.py`). A look at about 120 building families of both games showed why: in about half of them the main building is one mesh from the ground to the roof. The rule follows Niederauer et al. 2003 (exploded views of buildings): under a ceiling or ledge that goes all round, over a floor, and where the roof starts; no story under 15% of the height, at most 4 cuts, and only between the floors that the pieces already show. Trees, rocks and statues have too few upright walls and stay whole.
  - The mesh is not changed. The card draws such a wall once for each story and clips it at the story's ends (`gl_exploded.PieceMoves.each_story`, `gl_ClipDistance` 4 and 5 in `live_ground.GLSL`; 0 to 3 are Anno 117's lamp shadows). Small things like windows go whole with the story their middle is in. Shadows, occlusion and clicks use the same way.
  - Places with several parts, after Li et al. 2008 (few directions, short ways): flat ground stays, whole buildings move level only, and a part that stands on another's ground area is one building with it.
- User: "analize all assets and think hard what user needs". 314 assets of all kinds tried (153 of 117, 161 of 1800; 120 and 240 folders), none made the split fail; 40 were left out because their package is over 120 MB, 13 have nothing to draw. What it led to:
  - Only what lies in a folder `buildings` starts in Layers, and scenes. Ships, carts, people and props start outward: they were cut into "floors". Layers can still be chosen.
  - The yard stays: a part under 30% of the largest building's ground area that stands on the ground (trees, flag poles, piers) neither moves nor opens; one that hangs higher goes with the floor it is on.
  - Heights count from the ground, not from the bottom of the foundation, which reaches 0.4 to 2 units below it: roofs of 0.2 counted as too flat. A piece is compared with what is beside and above it, so towers have floors of their own. Of 148 buildings kept from the survey, 57 stayed one lump before and 46 after.
  - The spaces between the floors together are at least half the building's height. 1800 service_01 (the pub) opened by 0.34 units, which nobody could see.
- Ideas of ChatGPT, asked by the user, each checked against the code first. Built:
  - An orange edge where this view cut a wall (`app/cut_edges.py`). Floors that are meshes of their own have none, so the colour tells the viewer's cut from the game's model. It is the line where the wall's triangles meet the height of the cut, so open meshes work too. The card says the same in its line "Walls". It is left out while an effect of the Show menu moves the pieces (`Explosion.flies`), as the lines to the names are: it was drawn on walls in mid-flight.
  - A frame around the part or floor that was clicked: the blue of a click marks its material, which often covers other floors too.
  - Esc goes back one step: from a floor to its part, then to the whole model, or lets go of what was clicked. Only then does Esc reach the window (full screen, stop a job).
  - Found on the way: beside a yard that stays, a click or a hand took the whole building instead of a floor, because the view waited for parts to move that never do (`Explosion.held_with`).
  - Not built: filled or hatched cut faces (they would show an inside that the games do not have), confidence numbers (they would be made up), a tree beside the model (the names and the outliner exist).
- User: "fix the pub frame, polish namings and lines based on gamedata, and what it needs to show for a modder":
  - The frame and the lines to the names go round the walls of a floor (`Explosion.box_of`), not round what hangs on it: the pub's line of flags made its frame as wide as the garden.
  - A click tells about the very thing under the mouse (`app/clicked_facts.py`), a barrel and not only its floor: model file, the CFG that places it (which can be a nested one, as `pub_flag_01.cfg`), how often it is used here, triangles, material, shader with the ShaderID of the CFG, vertex format, textures. For props the shipped `.dds` is shown, for CFG materials the `.psd` that the CFG names. The games' neutral textures are left out.
  - The object's card also has GUID, template, asset name, the GUIDs of other assets with the same CFG, and the CFG. Every asset with a CFG has these, also one without costs or a description.
  - A click on a line copies it, for a file its whole path.
  - Floors are called after their material; where a modelling program named that ("Material #0", "11 - Default"), after the texture. What stays around a building and is of several files is the "yard". The floors have names at once when there is only one building.
- User passed on a design review of the picture (2026-12-23). Built from it:
  - Only the clicked part or floor is outlined, not everything with its material (`PieceMoves.only`: a second table of the pieces, bound for the outline alone).
  - The mouse shows a thin pale frame around what a click would tell about (`app/exploded_hover.py`; not while a button is held, 40 ms after the mouse stops).
  - The camera makes the open model fill `FILLS` of the picture; closed again it is where it was.
  - The card's text is a point larger; the card may take most of a small window's height before it stays away.
  - Not built: fixed side panels and a parts tree (the parts list of the viewer does that), labels "inferred" on every floor (the "Walls" line of the card says it where a wall was cut), dashed guides (the thin lines to the original place were there already).
- User: "fix the remaining floor names" (2026-12-23):
  - A floor is called after what one sees of it from the four sides and from above (`app/seen_surface.py`, a small depth picture of `CELLS` cells), not after the material with the most triangles' surface: thin beams, floorboards and inner walls won there. 117 residence_tier02_01's ground floor was "residence set" and is "walls".
  - Out of the names: words for the shader (`FOR_THE_SHADER`), a word said twice, and the object's own names at the start (file, name in the game, asset name). Floors whose name then says nothing are "bottom", "middle", "top".
  - The open model stands between the card and the column of names (`ExplodedTool._taken`) and fills that room; closed, it is back where it was.
  - Only what stands on a ground has a "ground": a flat part of a ship or another unit has its file's name.
  - A roof is looked for a second time above the cuts where more than half of a part is still whole there (`story_cuts._roof_above`): the sloped seats before 117 music_hall_01 counted as its roof, so the hall only left its base.
- Floors on sunken ground (`story_cuts.heights(ground=...)`): only what is above the ground counts as
  a place to cut. Before, sheds near a sunken foundation won, that cut was thrown away, and 1800
  food_01, heavy_01 and heavy_02 flew apart as 16, 20 and 30 "floors". A building that still has no
  floors opens by its pieces with the ground lying still (`exploded_layers.without_floors`,
  `Plan.floors`), and its pieces are not numbered. A tower beside a lower hall is a building, not yard.
- (Replaced 2026-12-24.) A top floor was called "roof" by its shape; the viewer makes up no names now, see
  "Names come from the files only".
- For modders (from the anno-mods modding guide, the Blender CFG add-on and the mod loader's pages):
  the card says which variation of the asset the CFG is, and a click copies the ModOp that replaces
  it (`asset_variations`; only for a list that the entry has itself, a patch does not reach an
  inherited one). "Build area" is around the `.ifo`'s BuildBlockers (`ifo_markers.build_area`), a click
  copies the `.ifo` path. Counted over 1,087 building `.ifo` files of both games: 578 have such an
  outline, 568 of them in whole tiles.
- Where a clicked part stands: the CFG walk keeps each entry's Name and Position as the file writes
  them (`cfg_entry`), the package carries them per placement (node extra `annoEntry`), and the click
  finds the placement at the clicked point (`clicked_place`), since equal barrels share a mesh and
  a material. The card shows the position to three places; a click copies the file's own three
  lines, which can be searched for in the CFG of the "Placed by" line. For 117 that is the baked
  shared/ copy the engine opens, not the data/ source. In 1800 a PROPCONTAINER often holds the
  position and its PROP is at 0, 0, 0: then the container's is shown. No position is shown for an
  entry without one, for one that several transforms place, and for equal parts in the same place
  with different entries.
- Large buildings opened late: 117 coliseum (365,000 triangles) after 8.1 s and temple_mars after 5.7 s,
  now 3.0 and 3.7 s (one app running, animations on). The animation took two thirds of the time that
  the worker thread needs: while it runs (`ExplodedTool.finding`) a frame comes every
  `FINDING_FRAME_MS` (replaced 2026-12-24: the picture keeps its full rate). `seen_surface.seen` passes over triangles that cover no cell's middle before it
  works out anything else; the result is the same. After half a second the view says that it is
  finding the parts.
- Plants (materials with plant wind) name a floor only where nothing else shows: 1800
  residence_colony02_tier02_estate04 had the floors "bushes moderate" and "grass moderate". Two or more
  words at the start of a name that the object's names have too are left out ("residence tier2 roof").
- The lowest floor carries the others (`exploded_layers._lies_about`): when none of its pieces is wide
  (`CARRIES_SHARE`) and all are low (`LOW_SHARE`), they are bushes, benches and barrels and go with the
  floor above. The same 1800 house had two floors of them, and opened differently with each choice of
  random props. A name with "atlas" (one texture for many props) says nothing.
- A tree is no building (`Split.plants`: most of its triangles have a material with plant wind): it stays
  with the ground, or goes with the roof it stands on. 1800 residence_colony02_tier02_estate01 sometimes
  got a random pine that was large enough to count as one and opened into a trunk and a crown.
- Opening the 117 Amphitheatre (coliseum_large_02, 2 million triangles) held the window for 9.0 and
  7.0 s; now under 1 and 3 to 4 s, the rest being the graphics card's setup. The loading thread works out what
  the first picture needs (`app/first_picture.py`: texture bounds, the ground's reach, how far the camera
  stands with the clip playing, and the corners for the card) and leaves it on the model. The viewer
  does itself what is not there. A pose that fails there is left to the viewer: swallowed, it framed 1800 gorilla
  and wolf by their shape at rest. Camera numbers equal the old code's on buildings, animals and ships.
- 117 flagship_01 did not open: one small mesh that it has twice kept the whole ship in one piece. A
  repeated mesh is now one whole bit among the others (`model_parts.split`). 117 gate_stone_empty had the
  size 0: all its guards were put away at that moment; such a model is measured as it lies in its file.
- Names leave out the leading letter for a texture or a material ("T_Public_Library_Trim", "m_airship")
  and the word "cropped".
- User: "keep googling what info they need to see" (2026-12-23). Asset inspectors (Unity's mesh inspector,
  Epic's Fab, Kaedim's and Modo's texel density tools) show LODs, texture sizes and texel density; the
  anno-mods guide names LOD files and texture sizes `_0` to `_3`. The card of a clicked part now has
  "LODs" (the files that are there; a click copies their paths), "Texture size" (as shipped; none for a
  converted picture) and "Sharpness", the diffuse texture's pixels along one tile of the grid
  (`app/texture_facts.py`: the texture's area over the mesh's, averaged over its first mesh with that
  material, with the joint's scale). Not built: vertex counts, which the viewer does not keep.
- User: "keep researching the modding community" (2026-12-23). The Blender CFG add-on's README: a new
  material must be a copy of an imported one, else its XML entries are missing and it breaks in the
  game; a mesh made static needs its animation entries gone. So the card of a clicked part has "CFG
  block" (a click copies the material's whole `<Config>`, `app/cfg_blocks.py`; none when the file has
  two of that name that differ, and none for props and ground decals) and "Animations" (their files).
  The textures are the card's last group and at most four are named; a low picture
  has them in one line (`exploded_card._in_brief`) and drops groups only after that.
  Checked on 117 residence_tier02_01, elephant, kontor_03 and 1800 food_01, gorilla, watchtower.
- A name beside the model goes only when its line would cross another part (`across_the_model`'s
  *others*), not whenever its part is on the left half: 1800 coastal_ice_factory showed 1 floor of 4.
- The number at the end of 117's material names is hexadecimal without zeros in front: 7,738 have 8
  digits, 380 have 7 and 26 have 6 (every third building CFG). All are taken off now ("walls a113f2f").
- The rest of the anno-mods guide (`documentation/ifo-file.md`, `guides/fc-files-guide.md`,
  `rdm_animations.md`, `variations.md`): the `.ifo` needs an entry for each sequence of the CFG, and
  without an `.fc` animations do not show in the game. The object's card has "Goes with" (the files of the
  same name; a click copies all paths, the CFG's too), "Sequences" and "Effects" (`.rdp`),
  `app/object_files.py`. Counted: 117 has `.ifo` and `.bfg` for all 294 building CFGs and `.fc` for 165;
  1800 has `.bfg` for all 872, `.ifo` for 871, `.fc` for 677. In 117 only the shared/ copy of a CFG
  names `.rdp` files, and the other files stand beside the data/ one: both folders are looked in. An
  object that assets.xml does not name and that is one piece (117 elephant) has a card too.
- User: "when I'm moving the camera it's badly flickering" (2026-12-24). Three causes.
  1. The names beside an open model were windows over the picture. Where one moves away, Windows has the window below paint, and that was
  the tk.Canvas: it painted its background over the model, across the whole area around the names that
  moved, until the next frame. OpenGL now draws into a Frame without a background over the canvas
  (`app/gl_surface.py`), which paints nothing; its events run the canvas's bindings. Seen by copying the
  screen while the camera turns and looking for pictures with far more plain background than the ones
  before and after. The card, the sides of the names and the depth of the surfaces were not the cause.
  2. Being windows, the names came to the screen after the picture with their lines and wobbled against
  them. They are drawn into the picture now: `app/name_tag.py` has Windows draw the text in the theme's
  font, `app/gl_name_tags.py` puts it over the finished frame, `PartLabels.at` says which name the mouse
  is on. Saved and copied pictures therefore contain the names while they are shown.
  3. The borders between the parts of the sun's shadow map jumped; they glide as in both games, see
  "Sun shadow map" in [rendering-and-materials.md](rendering-and-materials.md).
  Checked by recording fast turns that also go up and down, with the open model (1800 food_01 and
  town_hall, 117 kontor_03 and residence_tier02_01): 8 of 894 pictures were flagged. Six of them were
  looked at: the model is whole in each, only the ground grid is seen edge-on for one picture.
- User: "Build the slicing plane" (2026-12-24). A flat cut through what is shown, to look inside; View menu
  or C, off by default. Slider, Flip, and four directions: from above, side to side, front to back (these
  two open the side that faces the camera when chosen) and facing you (the camera's direction then).
  - `app/slice_plane.py`: where it lies and what it leaves out. `app/slice_tool.py`: the control.
    `app/gl_slice.py`: the card cuts the triangles (clip distance 6, `live_ground.GLSL`) at the one place
    where all meshes are drawn (`GLViewer._draw_geometry`), so picture, shadows, depth and clicks agree.
  - The orange line is where the plane meets a wall: the walls are drawn once more, only the two pixels
    beside the plane. No surface is made up for the cut: the games' walls are thin shells.
  - Lamps and effects go when the place they stand on is cut off; names and lines of the exploded view end
    at the plane. LOD, state and sequence changes keep the cut (`view_state`).
  - LEFT OUT: flowing lava, the ground grid, bones, markers and blended materials' orange line; a cone of
    smoke from below the plane rises through it whole. The drawing without a graphics card says it cannot.
  - Checked on 1800 town_hall and food_01, 117 residence_tier02_01 and kontor_03: slider at 0 changes no
    pixel (town_hall, residence); switched off again, food_01 is the same, kontor_03 differs in 23 pixels by
    at most 15 of 255 once the shadows rest (cause UNKNOWN); no OpenGL error; a frame takes 9.1 instead of
    7.9 ms (town_hall) and 5.9 instead of 5.8 ms (residence).
- User: "Build the round hole" (2026-12-24). A fifth choice of the slicing tool: a ball cut out of the model.
  The first click after choosing it places it, Ctrl+click moves it later, any other click chooses a part
  through the hole. The click takes the place on the whole model, not what is seen through the hole. The
  slider is its size (radius = the square of the slider * the closed model's diagonal), Flip shows only
  what is in it.
  - `app/slice_hole.py`: the ball; `slice_plane.Plane` and `slice_hole.Hole` answer the same questions
    (`left`, `crossings`, `box_left`, `outline`). A ball does not cut a triangle straight, so the three
    fragment programs that draw meshes (scene, shadow, Anno 1800's normals) ask for each pixel whether it
    is in the hole (`gl_slice.HOLE_GLSL`); a new one has to do so too.
  - The hole stays where it is in the world while the exploded view moves the parts.
  - LEFT OUT: the same as for the plane. The burning edge came after it, see the next entry.
  - Checked on 1800 town_hall and 117 residence_tier02_01.
- User: "Add the burning edge" (2026-12-24). "Burning hole" in the slicing tool: the round hole with a ragged,
  charred and glowing edge, which burns open in 1.6 s where it is placed. A look of the viewer, not something
  the games have: shape, colours and speed are made up (`app/burn_edge.py`), and it is off by default.
  - The edge goes in and out with noise that lies in the world, so walls, beams and roof tiles share it. It is
    part of `gl_slice.HOLE_GLSL` (`burn_edge.SHAPE_GLSL`): shadows and clicks have the same ragged edge.
  - Char and embers are laid over the finished picture in the pass that draws the orange line
    (`GLViewer._draw_slice_edges`), so no tone mapping, exposure or light of a game is touched. They breathe on
    the playback clock and stand still while paused.
  - LEFT OUT: flying sparks (built next, see below), bloom of the embers and light from them; glass, water and decals are cut but
    get no char of their own. Names and lines of the exploded view end at the smooth ball.
  - Checked on 1800 town_hall and 117 residence_tier02_01: switched off again no pixel differs; a frame takes
    7.7 instead of 8.0 ms and 7.1 instead of 6.3 ms.
- User: "Build step 1" (2026-12-24), flames and sparks on the burning hole; then "don't keep flames on when it's done".
  - `app/burn_points.py` finds the places on the still walls: on the ragged edge, and on what burns away. `app/burn_fire.py`
    lights them, `gl_viewer._hole_fire` draws them with a second `ParticlePass`. The search takes 6 ms a frame at most.
  - The effects, their colour, speed and particles are each game's own, read from its files. 1800: `ci_fire_02` from
    `city_incidents/fire/fire_vert_01.cfg`, `ship_smoke_sparks_01` from `pyro_ship_02.cfg`. 117: `fire_small_01` and
    `sparks_small_01` from `effects/fire/fire_small_01.cfg`. Where, when, how many and how small are the viewer's.
  - 0.4 s after the hole is open the flames die down, 1.1 s later the last one is out and nothing is drawn any more.
  - The char is now drawn into the HDR picture before smoke and flames, so it lies under them.
  - Measured on `town_hall` (1800) and `residence_tier02_01` (117): 52 flames and 10 sparks, at most 1.5% of the radius
    off the edge; slowest frame while opening 18 ms; 0 flames and 0 frames afterwards; no GL error. Also tried with Flip,
    the slider while it burns, the exploded view and switching off while it burns.
  - FOUND on the way, older than the fire: no click hit the model in the exploded view while its names were shown.
    `NameTags.draw` left its own vertex array bound and `pick` draws without a new frame. `_draw_name_tags` binds the
    model's again (`test_a_click_after_the_names_still_finds_the_model`).
  - LEFT OUT: light from the flames, smoke, heat shimmer; what a joint moves (people, flags) gets no flames.
- User: "trace the fire incidents to get it right", then "burning the hole is not realistic, feels like a fake"
  (2026-12-24). This replaces the look, the speed and the effects of the two entries before it.
  - The fire is now each game's fire incident, traced per game (`docs/anno1800/engine/fire-incident.md`,
    `docs/anno117/engine/fire-incident.md`): its own files for roofs and for walls, its smoke, walls of 117 burn
    outwards, and flames grow by DAMAGE_TRANSFORM as the damage goes from 0 to 255 and back. Sparks are borrowed
    (1800 the burning ship, 117 its small fire): neither incident has any.
  - Why it looked false: a nearly round edge, flames of one size with gaps between them, a wall that did not change
    before it burned, no light, all in 1.6 s. Sources: real-time VFX articles on mixed flame sizes, uneven burning,
    light on the surroundings, and wood that chars before it opens.
  - Now (`burn_edge`): the wall scorches for 0.8 s, the hole is open after 4.4 s, slow at first and at the end; the
    edge has large and small bays; brown scorch, cracked black char, ash, and embers whose heat wanders. The last
    flame is out 1.5 s later, then the embers cool for 2.5 s to a dull rest and nothing is drawn any more.
  - Now (`burn_fire`): flames stand where the edge is at that moment, overlap, few large and many small; smoke
    only from the upper edge. The 117 wall fires bring smoke of their own.
  - `burn_edge.Glow` (heat, light, reach, clock) goes to `u_glow` in the pass of the char: flickering firelight on
    the walls near the hole, of the viewer's making.
  - Measured on `town_hall` (1800) and `residence_tier02_01` (117): frames while burning mostly under 26 ms, single ones
    of 40 to 52 ms in 117 at changing moments (cause not looked for); 0 flames and 0 frames afterwards; switched off
    again at most 2 pixels differ. Also tried in the exploded view and while it closes.
  - LEFT OUT: the lights in the incident's own effect files; heat shimmer and falling bits (built next, see below); ground, glass and what a
    joint moves get no flames.
- User: "Build both" (2026-12-24): bits that fall off the burning hole, and hot air that shimmers over it.
  - Bits (`app/burn_bits.py`, `app/gl_burn_bits.py`): five-cornered slabs of the model's own triangles with their own
    texture, one at each place that burns away. They come loose when the edge gets there, tumble, land on the highest
    surface below that is not burned away (else the ground), hop once and crumble; all are gone before the embers are
    cold. The layout goes on in the same 6 ms a frame as the flames' (`BurnFire._breaks_off`). The card moves them:
    nothing is computed per frame. Shape, speed and char are the viewer's. The games' own planks (`debris_planks01`)
    fly as from a cannon hit and are wood only, so they are not used.
  - Hot air: each game's own haze, `heat_fire_large_01_loop` (1800, from its steelworks `heavy_04.cfg`) and
    `heat_distortion_mid_01` (117, from its fires), drawn by that game's refraction rule (`gl_refraction`) before
    the flames. The rule moves the picture by up to 3% of the screen however small the haze is, which made speckles
    of the roof tiles; `HAZE_BENDS` keeps a quarter of it (the viewer's). 1800's `ci_disturb_01` lies among the
    incident's particles, but no effect file uses it.
  - FOUND: a pass that builds its program early must hand the vertex array back even when it draws nothing. The bits
    did not, and 1800 crashed in the next pass (`test_the_scene_gets_its_layout_back_also_without_bits`).
  - Slow frames of 50 to 78 ms came from textures and programs at the first flame and the first smoke. They are
    loaded one a frame while the wall still darkens (`ParticlePass.prepare`): now 19 ms (1800) and 34 ms (117).
  - LEFT OUT: the bits cast no shadow; the haze does not bend the flames in front of it, as in the games.
- User: "keep polishing the burning hole" (2026-12-24). Three things gave it away in the pictures:
  - The town hall's statue burned away and its spear stayed in the air. `app/burn_loose.py` joins what is left into
    pieces (union-find on shared corners); one that reaches neither the ground nor a piece that does, and did
    before, burns from its foot up (`u_loose`, at most `MOST` capsules in every pass that uses `beside_hole`).
    FOUND on the real spear: its triangles are as long as the shaft, so a piece must be measured up to where the
    fire cuts its edges, not by the corners that are left; and what is too small to see must not hold others up.
    Flames on such a piece go out with it (`gone_at`). Not searched for in the exploded view, where all hangs.
  - The fire dipped after 3.5 s: the first flames died before those of the edge had grown (`LATER`, earlier edge).
  - The char was as wide below as above. Heat and soot go up: `SOOT_RISES`, with upright tongues above the hole.
  - Seen by turning the camera while it burns, also on random buildings (user's idea). A flag and its pole hung in
    the air: joints place them, and a flag hangs by its side, so everything that is drawn counts
    (`triangles_near(moving=True)`) and any contact holds. A tent did not burn: the middle of the picture was empty
    air; the first hole goes to the nearest place on the model (`SliceTool._near_middle`).
  - Speed (town hall): 1,037 to about 230 ms of work, no step over 10 ms. The model is read once for the flames, the
    bits and what hangs (`burn_points.kept`); a piece known to stand is not looked at again.
  - What joints move gets char but no flames of its own.
- User: "fix the three open burning problems" (2026-12-24).
  - 117's `kontor_03` (222,680 triangles): the crane, cut in two, stayed up. FOUND: its ropes still touched the paving,
    and what touches something firm stood. A rope (thin and leaning, `ROPE`, `LEANS`) now holds nothing and goes with
    what it is tied to; small parts beside a larger one burn as one with it (`_joined`), so `MOST` is enough.
  - Its search was dropped when the fire went out, so nothing fell. The fire now stays until the search is over
    (`BurnFire.lasts`), and what is found late burns then: here from 8.8 s on. Reading and searching take about 2.3 s
    of work instead of 3.5 s: `app/triangle_blocks.py` leaves out blocks of triangles that are far away.
  - Another view of the same asset (LOD, state, the crowd that comes later) goes on with the fire and the burned
    pieces (`SliceTool.state`); before, the hole was simply open and what had hung was back.
  - 1800's flames were separate balls: its fire is a round cloud, and the files set it 0.2 to 0.4 m beside the middle,
    for a whole roof. For 1800 alone (`LOOKS`) the same fire now stands on the edge three times, smaller the higher it is.
  - OPEN: `3rd_party07_door` turned white once. FOUND: its glow map, empty in the file, must have read as full: a
    white map in its place gives the same picture. NOT FOUND: what did it. In 9 burns in 3 programs at once (4,300
    frames, map read back every third) the map never changed, and no texture was deleted wrongly.
- User: "use archers to shoot burning arrows when we do a burning slice" (2026-12-24). Shift+click while placing a
  burning hole in Anno 117: five of the Roman tower's archers line up and shoot, and the hole is lit when the first
  arrow hits. An easter egg: no hint in the app names it.
  - The game's: the archer with his bow and "Ranged Attack 1", the second the arrow leaves his hand, the burning arrow
    with its flame and trail, speed, angle and curve (`docs/anno117/engine/arrow-flight.md`). Read when they are first
    called (0.3 to 2 s, `app/troop_117.py`); what is NOT FOUND is told in the log and nobody comes.
  - The viewer's (`app/volley.py`): how many, that they stand before the wall that was clicked and in the picture (it
    moves away by up to 40% where no side has them all), which spots the others hit. Drawn by `app/gl_figures.py`.
  - Anno 1800 has no archers in its files; Shift changes nothing there. They shoot at nothing lower than
    themselves: a random trial had put a person in front of them.
  - LEFT OUT: their shadows, the sounds of bow and hit, the game's puff of dust where an arrow hits. The arrow in the
    hand does not burn, as in the game's file. Trees and walls in between do not stop an arrow.
- What is a part: one placement of the object's file (`GlbModel.part_runs`), with all that hangs on its joints (`part_hosts`, from `annoBoneLink`). A part under 5% of the model's diagonal goes with the piece next to it. `app/model_parts.py`.
- What is a piece: triangles joined corner to corner (equal positions). Pieces under 22% of the part's diagonal go with the nearest large one, at most 24 per part; pieces that fill the same box are one. The people of a crowd each go with what is under their feet, see "test it on the hippodrome" below.
- Where they go (`app/exploded_layout.py`): the parts are set down from the middle outwards, each moved until its box is clear of all before it. Outward is straight away from the low large part, or along one axis when that is much shorter. Upward and Sideways use one axis.
- User: "we need more options for effects.. currently we have 4. research internet" (2026-12-24). Seven more directions,
  eleven in all. The viewer's own, no rule of the games. Creo has spherical, cylindrical and along an axis, SolidWorks a
  radial step, Autodesk's viewer an explode by levels; the spiral and the rows on the ground are our own ideas.
  - Around (level, from the upright axis), Every way (from the middle, down too), Spiral (`app/exploded_ways.py`),
    Lengthways (across Sideways) and Diagonal (up and to the right) go through `exploded_layout.spread`, so no two
    pieces overlap, but for trees in their ground.
  - Floor plans and Laid out (`app/exploded_trays.py`) set things down in one stage (`Plan.beside`). Floor plans: the
    lowest floor stays, the upper ones stand in a row beside all of the model; without floors it is Laid out. Laid out:
    every piece in rows, over the ground.
  - Floor plans and Diagonal go to the right of the picture as the camera stands when they are chosen (`Plans.look_from`).
  - A direction is worked out when it is first chosen (`exploded_motion.Plans`), not all of them before the view opens.
  - Checked with the boxes of 5 buildings of 117 and 5 of 1800; pictures of 117 residence_tier04_02 and temple_mars and
    1800 residence_tier03_01. A first choice takes up to 8 ms on those.
- User: "test it on the hippodrome" (2026-12-25; 117 hippodrome.cfg, 3.6 million triangles, 37 parts, 48 pieces, 6,000
  people). All eleven directions opened and closed in the viewer, with textures of 512 pixels at most to save memory.
  What came out, and was fixed; all of it is the viewer's own:
  - The picture stood still while a direction was worked out, up to 1.5 s. `exploded_layout.travel` leaves out what can
    never be in the way and passes the rest in its order (`_past`): Lengthways 1,501 to 66 ms, Sideways 1,131 to 45,
    Upward 213 to 39, Outward 192 to 105. 69 scenes get the same places; two differ in their last digits.
  - Parts of the model left the picture or stood under the card, for three reasons. The camera steps aside for the card
    and the names, and what is nearer goes further across then (`ExplodedTool._steps_aside`). It reckoned without the
    small things: the rocks of a floor go with the only large one there, up to 44 units away (`Split.reaches`). And the
    card comes after the first opening, when there was no room for it (`_card_has_come`). MEASURED by calculation on
    16 buildings: 49 of 704 views had small things outside, by up to 296 pixels; now none of 1,408.
  - The same for a floor, a piece or a house that is open alone, with what comes off it: 203 of 423 before, now none.
    It takes less of the picture for that.
  - The names stood over those rocks too; they stand beside all small things now (`Explosion.reach_named`).
  - A long model seen from its end stood up to 230 pixels beside the middle: the camera went there in two steps, and
    each went too far for what is nearer than half its distance. It is calculated now (`exploded_tool.picture_middle`).
  - In Laid out pieces have room for the small things that go with them: 38 lay in other pieces, now none. The rows are
    6 % larger. In the other directions all would be 11 to 47 % larger for hardly anything, so they are as before.
  - A search for the parts that failed said nothing in the log.
  - All copies of a figure went with one piece, so the people left the stands. Where there are more than 24, everybody
    goes with the piece under their own feet (`app/spectators.py`): the highest surface that is not above them
    (`app/standing_on.py`), for the nearest box is mostly that of another piece. They are no parts of their own, the
    names and areas of a piece are told without them, and a click means those of one group on one piece.
  - The paving that a building lays on the ground carries nobody where the game cuts the ground away
    (`GlbModel.terrain_cutouts`): it is not drawn there, and 1,013 people hung in the hole.
  - Who walks by a timetable (`GlbModel.part_ways`) goes with what is under them too, like a parade's horses and
    chariots. Who is not there yet goes with what they will stand on (`app/timetables.py`): the parade comes minutes
    later. MEASURED at eight moments of the loop: 98 to 99.7 % of all who walk are on the piece that they go with.
  - A tool that is put away has its joints in the middle of the model, and the box of its owner reached to there: riders
    looked like large parts, with names in the empty air (`model_parts._around`).
  - A click on a person took 0.6 s, as all triangles were asked for their material; now 0.11 (`clicked_place.placements`).
  - LEFT: Layers takes 23 to 27 s to open there. A frame takes 0.15 s and may go on by `LONGEST_STEP` at most, or it
    would jump. The flat layers of the ground move apart too, so in Upward trees and lamp posts hang beside the lawn.
- Motion (`app/exploded_motion.py`): 0 to 50% parts, 50 to 100% pieces; a model with one part has the pieces stage only. The outer ones leave first. The slider sets a target and a damped spring follows it.
- Drawing (`app/gl_exploded.py`): each corner has its piece number in the third value of attribute 9, and a small RGBA32F texture (unit 35) holds the way of each piece. `live_ground.GLSL` adds it after skinning and wind, so animations play on, and shadows, occlusion, lamp shadows, outline and picking follow without code of their own. Patterns laid out in the world (`v_home` in the scene shader: terrain hole, ground tiling, ripples, waves) stay on their part.
- Lamps, smoke and fire go with the piece they stand on, or with the placement whose joint carries them (`Explosion.carry`).
- The camera backs off with the opening, just far enough for the nearest corner to stay in the picture. Reset, zoom to the selected part and a change of LOD, state or sequence keep the model open (`view_state`).
- `app/exploded_tool.py` holds the slider and finds the parts on a worker thread. Python's thread switch is shortened meanwhile: each call to the card waited up to 5 ms, and the picture stood still for 0.65 s on 117 horse_market.
- Not moved: the bone lines, the .ifo markers and flowing lava rivers, which are not part of the mesh. The simple drawing without a graphics card cannot show it and says so.
- Checked closed: the loader gives the same model with the old and the new code (117 seashells and horse_market, 1800 residence_tier04_07 and coastal_colony01_02); the games-apart comparison finds 0 of 160 objects changed; the pictures are the same to the pixel where no people are drawn by chance (two runs of the old code differ as much as old and new).
- Checked open: no two parts and no two pieces overlap in any of the three directions (7 buildings of both games; boxes at the pose the split was made from). 
- Measured: parts found in 0.05 to 0.2 s for houses, 1.0 s for 117 horse_market, 1.6 s for 1800 monument_01_03. Houses stay between 58 and 126 frames/s; horse_market falls from about 80 to 41-56 and the monument from 39-50 to 32-43 while the parts glide, as shadows and lamp lists are made again.
- One part or floor alone: a double click, or a click on its name, opens first the part, then the floor in it, and there its pieces; the rest goes back to its place and fades, and clicks go through it. A double click beside it goes one step back. Faded pieces look like thin glass, without edge smoothing like a fixed pattern of dots (`live_ground.GHOST_GLSL`, its share is the fourth value of the moves texture), cast no shadow and darken nothing. Their lamps and smoke stay.
- Names and guide lines (`app/exploded_labels.py`, `Explosion.guides`): on by default, switched in the View menu. The names stand in a column on each side of the model, each with a line to what it names, and do not cover it while the picture has room. A part is called after its model file, a floor or piece after the material that covers most of it; floors are counted from the ground, floors that all share one material (common in 1800) are called bottom, middle and top, and pieces with the same name are named once, on the largest. At most 24, the largest first. They are widgets over the picture, so saved pictures do not have them.
- The card in the lower left corner (`app/exploded_card.py`; user: "keep reading game files what needs to be shown when user in explosion mode or clicking on each object"): what the game says about the object, or about the part or floor that was clicked or opened alone. The View menu switches it off; it stays away when it would cover over 70% of the picture's height or width.
  - The object: `app/asset_facts.py` reads assets.xml, templates.xml, properties.xml and the English texts once per version of the files (1 to 2 s, on a thread of its own, then kept in the browser cache). A value goes from the entry to its BaseAssetGUID, its template, then the shipped DefaultValues, and those only for a property the object has: without that check every 1800 object, statues too, had the reach of a pub. An item with an InheritedIndex goes on from that item of the level below (INFERRED from the shipped files, not decoded in either exe).
  - Which fields make a line is each game's own list: `asset_facts_1800.py` (cost, upkeep, needs, makes, fertility, residents, services and their reach, attractiveness, modules, storage) and `asset_facts_117.py` (cost, upkeep, needs, makes, fertility, residents, effects and their reach, modules, aqueduct water, storage). INFERRED: CycleTime is in seconds.
  - A skin has no such fields; it gets the lines of the building whose SkinList has it (134 building files in 117, 151 in 1800).
  - Of the CFGs under a buildings folder 893 of 1,006 (117) and 2,273 of 3,371 (1800) have facts. The others are props, scenery, work areas and quest objects, about which assets.xml says nothing a player would read. 117 residence_tier02_01 (Roman) is named by no entry at all. The card then shows what is measured on the model.
  - Not shown: 117 AttributeProvider (its numbers can be the number of another asset, as in `<Population>1499</Population>`, the Liberti), the needs of residents, regions, incidents, health and sounds.
  - A part or floor (`app/part_facts.py`): material and texture from its CFG, wind, cloth or ground decal, size and height in model units, triangles and pieces.
  - A second click on the same thing brings the object's card back. A click on another floor of the same material now selects that floor; before, it only took the selection away.
  - Names are plain words (`app/part_titles.py`): the object's own file has the object's in-game name ("Brick Factory"), a numbered one its number ("Engineer Residence 2"), flat parts on the ground are "ground", and other files lose their numbers ("tree moderate"). The exact file name is in the card. Each name stands beside the model once.
- FIXED, user: "fix flickering on explode 3D mode" (2026-12-23). Measured on 117 base_station_vulcanos_01 frame by frame; the picture itself was steady once open (paused: 0 pixels differ between frames, also after picks), so the drawing was not changed:
  - Names and their lines swapped sides and places again and again while the pieces glided, because each frame laid them out anew for where the parts were just then. Their sides and order now come from where the parts arrive (`Explosion.goal`, `exploded_labels.layout_of`). Turning the camera can still move a name to the other side.
  - A double click on a name opened the part and closed it again (65 to 165 ms apart in the user's log). A second press within `DOUBLE_MS` is left out.
  - A third quick click on the model closed again what the second had opened (`MeshViewer._press_more`).
  - While the camera turns, a name changes sides only once its part is `STAYS` of the model's width past the middle, and places only once it is `SWAPS` pixels under the next. In 100 steps of 0.03 rad, names jumped 7 times before and 2 after (117 residence_tier04_02, Outward), 23 and 10 (1800 residence_tier04_07).
  - Faded parts look like thin glass: each pixel gives them the same few of its edge-smoothing samples (`live_ground.GHOST_GLSL`, `gl_SampleMask`). Before, they were hard dots that shimmered as the view turned. With edge smoothing off, or without `GL_ARB_sample_shading`, they are still dots. Closed view, old and new code: 0 pixels differ in 117, 1 pixel by 1 of 255 in 1800; the time for a frame is the same.
- User: "keep polishing the explode 3D view keep googling" (2026-12-23). From work on names beside 3D models ("Temporally Stable Boundary Labeling", 2020; Vaaraniemi 2012; boundary labeling), in `app/exploded_labels.py`:
  - Lines to the names do not cross at rest. A name is now as high as the end of its part where its line starts, not as the part's middle, so most lines are level; what still crosses in a column is swapped (`uncrossed`). While names glide, lines can cross for a moment.
  - A name that changes sides or order glides there in `GLIDE` seconds (`PartLabels._gliding`).
  - The sides and order are worked out again only when something moved (`PartLabels._arranged`): the rule for a close call and the one against crossings could overrule each other for ever.
  - The mouse on a name frames its part, and the mouse on a part, or a click, makes its name stand out in turned colours (`Hover.named`, `PartLabels.show`).
- User sent a picture of the card of 117 residence_tier04_02, "we need polishing think hard" (2026-12-23):
  - assets.xml does not name that CFG: residence_tier04_estate02.cfg places it, and assets.xml names that one (GUID 3145). `app/cfg_hosts.py` finds such objects in the `<FileName>` of every CFG that assets.xml names. The card says "Part of" with the host's name, file, cost and entry; the title stays the object's own. Read once per version of the files, and only for a CFG without an entry. It follows CFGs inside CFGs and keeps the nearest named ones: found for 771 of the 4,652 building CFGs without an entry in 117 and 501 of 960 in 1800 (382 and 458 when only looking one level deep), in 1.2 and 0.5 s. For the others the card says that assets.xml does not name the file.
  - Three groups with a space between them (`exploded_card.GAP`): the game's facts, the entry and files, the measures. Values are bright, labels quiet. In a picture too low for all, the last groups go first; before, the whole card went.
  - "plaster walls, foundation and 22 more" is "24, mostly plaster walls", and a click copies all names. The height above the ground is shown only for what does not stand on it.
- User: "keep polishing the explode 3D view", "use different assets" (2026-12-23):
  - Outward sent the ground up over the roof, as it was one part among the others: 9.5 units on 1800 factory_01, which is 3.2 high; also on institution_colony03_01, stall_big and cultural_02_module_08_a, and on 117 temple. Flat, wide parts at the bottom (`exploded_layers.ground_of`) now stay, and what stands on them is lifted clear (`exploded_layout.above_ground`).
  - Where the card is in the way of the names on the left, those that would stand behind it go to the right (`exploded_labels.beside_the_card`). They were squeezed in above the card, with long steep lines (117 temple and sanctuary_thoth, 1800 institution_colony03_01).
  - The card of a clicked part has the same groups as the object's: where it is, its mesh, its look. It gave the triangles of the whole model for one roof; now "1,157 of the model's 10,337".
- User sent a picture of the card of 1800 heavy_06, "we need to improve it" (2026-12-24). It was 19 rows of equal weight, with prices as running text and a modder's details among the facts of the game:
  - Build cost, upkeep, needs and makes show the picture of each good with its amount (`app/goods_line.py`). The picture is the good's own `Standard/IconFilename`, read per game (`GOODS` in `asset_facts_1800.py` and `asset_facts_117.py`, kept in `Facts.goods`). Up to two goods are named too; of more, the pointer on one tells its name. A good without a picture in the files is named. A click still copies the whole line in words.
  - "Asset", "Model" and "Files" fold (`exploded_card.Section`). Shut, each shows its first line: the GUID, the size, the CFG. What was opened stays open for the next object, and after a restart (see "continue" below).
  - In a low picture, opened sections are shut before anything is left out, and a click that can open nothing says so.
  - An object without facts of the game shows its size and build area instead, above the sections; at first it had no sections at all, see "Fix both" below.
- User: the card of a clicked piece "we need to improve it too" (2026-12-24). It was up to 17 equal rows, the textures only as file names, and copying the material looked like a fact:
  - The textures of its material are shown as pictures (`app/texture_strip.py`), each under what its file's name has that the others' have not ("diff", "norm", "metal", "mask"); the pointer tells the path. One that the archives do not have says so. They are made as on the Images tab (`_decode_thumbnail`): see-through where the game's colours are, without what other maps keep in their alpha.
  - A picture is of the very file that the model shows (`AssetBrowser._texture_file`, with the CFG that names it). Measured over all CFGs: the same file for the 20,624 texture references of 1800 and the 111,701 of 117.
  - Below them texture size with sharpness, size, triangles, and "Copy this material for a CFG" as a link (`exploded_card.Action`). "Model", "Material" and "Placement" fold (`app/piece_card.py` puts it in order).
  - A part or floor that a double click opens alone has the same card (`piece_card.lines_alone`), with the first texture of each of its materials, the one with the most surface first: two rows at most, then "and 14 more" (117 heavy_bronze has 22).
  - In a low picture the textures are one line of text again.
  - Where the files' names say little ("heavy_06"), the line below the title names the object: "part of Heavy Weapons Factory".
  - User: "what else you need to work on on polishing it?" (2026-12-24). All pictures so far were taken at 100 % screen scale; at the user's 150 % the letters grew and the textures did not, and their names were cut to "…01_diff". Lengths on the card are in points now, as the letters are (`exploded_card.WRAP`). Names take two lines, and start with "…" only when they are too long for that. A look at houses, public buildings, ornaments, ships and farms of both games also led to these:
    - Of a part alone, what only people have on comes last; clothes had taken 6 of the 8 places on 1800 heavy_06.
    - Its colours are named without what tells the kind of a map ("floortile_01", not "floortile_01_diff"; `part_titles.MAP`). Over the colours of all CFGs, 11,003 names ended so, 10 do now, and no two files of a CFG look alike. A single texture has its whole name, both at the left edge.
    - A ground plate, whose material has no name in the CFG, was called "anno_decal", which is this app's own word (`glb_materials`). It has the name of its texture now, as other nameless materials do (`part_titles.AUTOMATIC`). No name in the 27,371 CFGs of both games begins with "anno_".
    - A clicked part tells its size, unless it is put together from several files. What has no height is "flat". Parts of objects that the game does not name are "part of Residence tier 2".
  - User: "Fix both" (2026-12-24), about two points left over from that look:
    - A click names the surface, "wall plaster" and below it "on 5 · roof shingles" (`PartLabels.title_of_surface`). The heading was that of the whole floor, while the textures and the outline are those of the one material. Its triangles are its own too (`part_facts.surface_triangles`); no size is given, as that of the floor is not its own.
    - What has a file of its own keeps that name where most of it was clicked, or a surface called "prop_atlas_4k": a cage, a broom. A man always does.
    - A floor chosen in the parts tree is outlined as a whole, so its card is the one of a part open alone, with the first texture of each of its materials. It had shown those of its largest material only.
    - A material that the files call only "01" has the name of its texture (`part_titles.as_in_the_file`): 1800 food_02.
    - MEASURED on random objects of both games (140 with 2,304 surfaces, and 109 with 1,836 on the finished code): the heading is another one on 6 % of the surface in 1800 and on 25 % in 117, none is empty. The triangles of the surfaces add up to those of the floor on each of the 1,118 floors and parts compared.
    - An object without facts of the game was one long list: 10 equal rows for 117 residence_tier02_01, 12 for flagship_01. It shows its size and build area, and the rest folds like that of the others. One that assets.xml does not name says so below its name.
    - `audit_games_apart` on 80 objects of each game, with and without this change: none differs.
  - User: "continue" (2026-12-25), the last two points of that list:
    - A click on a texture shows it large over the 3D view (`app/large_texture.py`, in the `ImageView` of the Images tab). A click on its name copies the path; at first one on the picture did. The arrows go through all textures of the material, also those behind "and 14 more", and keep the zoom and the place. For a part alone, whose card has one texture of each material, each is shown whole. One that the archives do not have is passed over.
    - Under it the 3D view draws nothing (`MeshViewer.cover`, as on a hidden tab), and goes on at once after it. When the view is replaced, by another LOD or the second stage of loading, the texture stays open with the same part of it (`ViewState.texture`). The old view goes only once the texture lies over the new one (`view_state.swap`); it waited for the first frame of the new view alone. One that is closed in that moment does not come back.
    - The card is raised only above the picture (`exploded_card._build`), and the hint and the player bar are not raised at all: what is opened later lies over them. The card of a replaced view had come out on top of the texture, and in full screen the player bar raised itself above all when the mouse moved.
    - In full screen the player bar hid the last row of the card, and it comes with the mouse: that row could not be clicked. The card stands above it now (`AutoHideBar.covers`).
    - What was opened on the card is saved with the app's settings (`Card.remember_in`, "card_sections").
    - A narrow window cuts the help below a picture (`image_view`); it had cut the size and the buttons beside it.
    - MEASURED in a real window at 150 %: 0.2 s from the click to the picture (117 thatch_roof_02, 1024 × 2048) and 0.6 s (1800 heavy_06, 4096 × 4096). 0 frames in a second under it, 60 after it. In 1,037 looks while the view was replaced, the texture was there each time. `audit_games_apart` on 80 objects of each game, with and without this change: none differs.
  - User: "Fix the card" (2026-12-25). After a click on a piece, another LOD brought the card of the whole object back, while everything of the piece's material stayed outlined:
    - What is clicked, chosen in the parts tree or open alone is found again in the next view (`app/same_piece.py`): in another LOD, animation or state, and after the first stage of loading. Every view numbers its pieces anew. What they share is the part that the CFG places, with its entry, the name of the material and where on the object it is. A small thing or piece is the one whose box is most alike; a surface is what is at the clicked point, and of what touches there the most alike.
    - `clicked_place.hit` tells which part was clicked from the number of the piece, and takes the point back to before the joints moved it. MEASURED on 2,100 clicks on 14 objects with people and machines, 7 of each game: the CFG entry of what the joints move was known for 626 of 881 clicks before, now for all; that of the rest for all, as before.
    - The old view stays in front until the pieces and the card of the new one are there, and plays on (`view_state.swap`). The new one takes over at once what is open and clicked, with nothing gliding or turning (`ExplodedTool.restore`, `Explosion.open_to`), and what the user did in the old one meanwhile (`ViewState.catch_up`).
    - A LOD that does not have the piece says so, and the next one that has it picks it again.
    - A view that is uncovered goes on playing (`MeshViewer.cover`): it drew one picture, and only a moving exploded view started its clock again.
    - MEASURED in the real window on 1800 heavy_06 and 117 heavy_bronze, there and back, for a small thing, a surface, what is open alone, a floor of that, a row of the parts tree, and a closed model: one look only of the new view, with the card and the outline. Before, on heavy_06, the model was closed for 1.6 and 2.3 s, the card was that of the object, and the camera turned for 2 s more. The new view is there after 2.0 to 3.7 s; the old one stands still for 0.5 s at most, once for 0.9 s, where it was 1.1 s. 117 library_01 (335,453 triangles): 4.9 and 8.8 s. Also with another animation and state (heavy_06), with a second LOD chosen before the first was there, and with the crowd of coliseum_naumachia still loading.
    - MEASURED on the 1,950 of those clicks whose object has a LOD 1: 12 pieces do not exist there. The others were found, all but one within a tenth of their size of the click; 58 are cut into other pieces there, more than twice or less than half as large. A floor may have another number there.
    - LEFT: while the crowd of a building is loading, the exploded view hardly opens, as the first picture stands still on purpose (`first_stage`). It is open once the crowd is there.
    - LEFT: what was moved by hand, hidden in the parts tree or taken off as a floor does not go along.
  - A click on a very large building (2026-12-25, 117 coliseum_naumachia, 2 million triangles): the card counted how often the mesh is used in all 5,200 placed parts at every click, 18 ms; now once for a model (`clicked_facts._all_uses`, 4 ms). `GLMeshRenderer.pick` draws only into the clicked pixel (scissor). MEASURED against the old code: the same answers for 60 meshes of that building and all of three others, and in 1,440 lookups on 2 objects of each game, closed, open and near.
    - LEFT: `pick` takes 8 ms there for its 635 draws, and about 40 ms while the model plays: `glReadPixels` waits for the picture that the card has not finished. Fewer uniform calls saved 0.7 ms and were left out.
  - Checked by clicks and double clicks on 1800 heavy_06 and 117 heavy_bronze, in a low window too. `audit_games_apart` on 80 objects of each game, with and without these changes: none differs.
- User: "keep polishing, fix the crowded lines on small objects" (2026-12-23). 1800 institution_colony03_01 had nine names for a building a fifth of the picture wide, and their lines fanned out from one spot:
  - A name is shown only where it can stand almost level with its part (`app/exploded_names.py`, `chosen`): the largest parts first, up to `LEVEL` name heights away, `KEPT` for one that is there already. A line that would cross the whole model to the right is left out too. The mouse on a part, or a click, always brings its name, and of equal parts that very one.
  - Names that want the same place stand as far above it as below it (`exploded_names.tops`); they were only pushed down.
  - Names over `LONGEST` characters are cut beside the model, which leaves it more room. Lines to names are grey, those between the parts stay blue.
  - The ground was not found beside a deep foundation, as its height was taken from the foot of that: 117 temple_epona still had it over its roof. It is measured from the height 0 now.
- User: "keep decoding the performances for Explode 3d", "make it open faster" (2026-12-23). The wait was the work of finding the parts, and the drawing that took its time meanwhile:
  - A mesh that an object places many times is measured once (`model_parts._Posed`, from `shared_runs`): 117 shipyard has 634,650 corners at 40,411 different points. Names, areas and roof shapes come from one look at each triangle (`exploded_labels.names_of`), and so do the views from outside (`seen_surface.seen`). Parts, boxes, stories and triangle counts are identical to before on 117 shipyard, temple_mars and board_games and 1800 logistic_colony02_02 and perfume_factory.
  - 2026-12-24, user: "make the explode 3D view open faster too". Copies of a crowd's mesh are counted once for the names and skipped in the views from outside, where they hide nothing (`exploded_labels._Mesh`). What hangs on one joint as a whole, like a wall, is measured without looking at the joint of each corner (`model_parts._only`). The search for free places is written out (`exploded_layout._travel`, 5 times faster on 600 random boxes, same places). Python's search for unused objects rests meanwhile (`quick_load`).
  - MEASURED on the hippodrome, old and new in turns in one process, that search resting for both: 13.8 and 14.2 s to 10.6, 13.5 and 10.3 s; the names alone 4.3 to 5.7 s to 2.7 to 3.3 s. Without a pose, as an object without joints has it, the places took 3.7 s; they are the part that gains most there. Coliseum: 1.5 s, no difference; with the sea battle and its crowd 6.8 to 3.9 s (one run each, the search for unused objects not resting for the old code). Pieces, places, names, areas and cut edges are identical on the first two; the third was compared without the cut edges. Left on the hippodrome: finding what is joined corner to corner (2.6 s), the boxes (1.6 s) and the heights to cut at (1.8 s).
  - (Replaced 2026-12-24: the picture keeps its full rate; the hippodrome's parts take 11 s alone and 35 s beside it.) While one waits, the drawing gets one part in `FINDING_SHARE` of the time. Before, a frame every 120 ms still took a third of it on temple_mars.
  - The work begins when the View menu opens (`ExplodedTool.expect`); the picture and its frame rate do not change by that.
  - Open and turning: the edges of cut walls are only sent anew when something moved (`_draw_lines`, *kept*), and the camera's matrices are joined once per frame for all names (`exploded_labels.on_screen`).
- User: "continue polishing all Explode Mode 3D" (2026-12-24). Found on 21 random buildings of both games:
  - A field, bush or tree went into up to 24 clumps of leaves. A part that sways like a plant now stays whole
    (`model_parts.split`), unless it is all there is; a field is lifted off its ground.
  - A tall, thin model (1800 `bridge_road_high_element_02`) opened by 3% of its height, which nobody saw: its
    pieces now go at least a tenth of the part's diagonal (`exploded_motion.LEAST_WAY`).
  - Lines to the names ended in the air beside gables, trees and scattered pieces: at the side of a box. They now
    touch the surface (`app/surface_points.py`), looked up only when something moved.
  - Two floors with one name (117 `kontor_03_main_building`: "harbor warehouse roma...") are "bottom", "middle".
  - 117 `meadow_beehives`: the orange line of cut walls went round every leaf of the bushes in the same mesh (1,020
    of 3,089 lines). Leaves have none now (`cut_edges.of`).
- User: "when im tryin to select one thing why it doesnt xplode for one tthing but shows instead whole wall?"
  (2026-12-24, 117 Tabulus, a basket). Bits under 22% of a part went with the wall beside them and had its number; the
  outline showed all of one material there. Now each small thing has a number after those of the pieces
  (`app/small_things.py`; bits that share their room are one), which the card gets (`gl_exploded.numbers`).
  - A click, the hover frame, the outline (all its materials) and the info card mean that one thing.
  - A double click on it shows it alone, once the pieces are apart (not on floors: those open first).
  - A piece that is alone lets its things come off (`ways_off`), all equally far, so they keep their order. Shift+drag
    moves a single one. Esc goes back step by step: thing, wall, building.
  - A thing beside a cut wall is no longer cut with it, unless the cut goes far through it.
  - LEFT OUT: names beside the model for small things; the files have none, the card shows the material's.
- User: "fix the names of the people" and "keep googling on Xplosion, maybe we missing gaps" (2026-12-24):
  - People are called after who they are: "Artisans, male, large", "Waders, female, lean" (`app/people_names.py`). The
    houses in assets.xml prove it: each names its CFG and its population (1800 `Residence7/PopulationLevel7`, 117
    `Residence7/PopulationLevel`), and the people's files name the same tier (`asset_facts_1800`, `_117`: `home`,
    `person`; in 117 the folder tells Roman, Celtic and Egyptian apart). Found: 13 tiers of 1800, 14 of 117. Which
    houses the walkers come out of (`SpawnBuildings`) is no proof: artisans also come out of the engineers' houses.
    LEFT OUT: tourists, workers and other special people keep the words of their file.
  - Compared with the manuals of Onshape, CAD Exchanger, Unity's Asset Transformer and Ansys. Missing were hiding what
    is in the way and going from part to part (`app/exploded_focus.py`). H hid the whole material, also on other
    floors; now only what was clicked. Alt+H shows all, / shows the clicked thing alone, Page Up and Page Down go
    from floor to floor or part to part and leave out what is hidden.
  - The camera goes to what is alone, and back (`Explosion.arranged_boxes`, `looks_close`); around a tiny thing it
    shows at least `LEAST_LOOK` of the model.
  - Smoke stops with a chimney that is hidden or faded, and belongs to what is below it rather than beside
    (`Split.piece_at`, *rises*): in 1800 residence_tier03_estate01 it flew off with the neighbour's roof.
  - Names stand clear of all of the model, also of parts without a name (117 heavy_silica, a palm). The lowest floor
    is not called after a hut's roof. The house's own model has the game's name also when its file is numbered.
  - NOT BUILT: moving centres of the explosion, turning parts, saved steps (Onshape, Unity).
- User: "keep polishing the explosion 3d naming selections, get all info from the game files" (2026-12-24), both games:
  - The label under the mouse and the card use the same words. A thing of several materials is named by the one under the mouse (`exploded_hand.drawn_at`, `exploded_labels`), not by the one that covers most of it.
  - Checked with 123 clicks on four buildings (117 warehouse_tier02, heavy_bronze; 1800 residence_colony01_tier03_estate01, kontor_03): label and card agreed every time.
  - Where names come from: only assets.xml ties a model to a name (all XML files of the config archives were searched). A prop's name is therefore made from its file and material names, which can be as odd as the files are ("residence tier03 buildingc").
  - Open: a white door on `3rd_party07_door`, cause unknown; the rock top of the 117 gold mine is called "roof".
- User: "keep polishing the explosion 3d, test more random buildings" (2026-12-24). 32 random files of both games:
  - A crash: `Explosion.guides` failed (KeyError in `_inner_way`) when a piece or small thing was alone on a floor of
    several pieces. A piece that is alone has no lines now. 289,280 random steps without a window found no other fault;
    the same check finds this one at once in the old code.
  - From one small thing alone to the next nothing was sent to the card, as no piece moved: the new thing stayed dark.
    `open_alone` counts that as a change now.
  - Tiny things alone are seen from closer (`exploded_motion.CLOSEST_LOOK`, `AROUND`) and have a thin frame: a violin's
    bow is a dark line in a dark picture.
  - Frames of 0.35 to 0.56 s were Python's full garbage collection over the app's file lists (2.6 million objects).
    `quick_load.before_view` collects before a view opens and sets them aside: about 0.37 s the first time, 7 to 21 ms
    after that, no collection over 20 ms while looking; closed views are freed as before.
  - Names that fit anything ("props", "unique", "complete") name neither a floor nor a thing (`part_titles.fits_anything`);
    "base" or "socket" name no upper floor. Long names keep their last word.
  - Label and card called a thing differently where a part has several files (14 of 31 clicks on
    monument_crane_small_05, now 0): both ask `PartLabels.title_of_small`.
  - Turntable (`app/turntable.py`): the button Turn, or T, turns the camera once in 45 s (24 s until 2026-12-25) (the viewer's own choice) and
    waits while one drags. Tried on two 1800 buildings and one of 117: 14.7 to 14.9 degrees a second, no GL error.
  - Not a fault: sandpile_01 is one piece. Known: "woodend" is the file's own spelling.
  - Second round, the same day, 18 more random files. All faults were names:
    - Low things beside a wide field were all called "ground" (1800 agriculture_04_fence_system: 16 fences and plants, and
      no name at all in Outward). Only what is also at most half as high as the model is (`exploded_layers.is_ground`).
    - The top of a rock was a "roof" (117 mountain_coal_workarea). It is one only where the lowest floor has no roof's shape.
    - A material called only after a colour or a map ("yellow_01", "diff02") gives way to its texture's name
      (`part_titles.ONLY_LOOKS`): the beach of beach_house_01 is "ground".
    - A file that has the object's name without its number is called after the rest: "cloth" of the shipwreck.
- User: "we need improvements on the lines and namings" (2026-12-24, picture of the Nandu Farm
  opened Sideways). The sizes and rules here are the viewer's own, not game rules.
  - Names follow the outline of the model (`app/name_outline.py`, convex, so that they do not
    jump while the camera turns) instead of standing in one column beside its far end: lines
    of 135 px became 62 px on average for that farm.
  - More than 12 way lines are too many (`exploded_motion.MOST_LINES`): then only what has a
    name, is under the mouse or was clicked keeps one, 54 -> 7 there. They are fainter than
    the frame around what was clicked (`gl_viewer.WAY_COLOR`).
  - Sideways goes along the short side, one side for all parts (`exploded_layout.row_side`):
    farm 45 -> 28 tiles, harbor_08_moderate 62 -> 38, 117 fashion_soap 22 -> 13.
  - The ground stays at the bottom in every direction (Upward had lifted it: post office 1.5),
    and trees that stand on it stay standing (`above_ground(rooted=...)`; a palm had gone up
    3.5). At 100 % no two pieces' boxes overlap in nine buildings, but for trees in their ground.
  - Once the pieces are apart, those of the largest building have names of their own.
  - Names leave out the words that all of a building's materials start with (temple_vulcanos:
    "epona ..."), the folder of the file (`part_titles.without_folder`) and "tier", "parts".
  - The card: "On a slope" (`app/part_ground.py`, from terrain_adapt per game), and for the
    whole object "Bounding box" and "Points in .ifo" (`app/ifo_facts.py`).
- User: "Fix those three" (2026-12-24): floor names out of order, repeated floor names, white
  sheets (those are in rendering-and-materials.md, "Anno 1800 materials whose colour texture is
  not shipped"). The words are the viewer's own, not game text.
  - Floors of one part keep their order from top to bottom among the names (`app/floor_order.py`,
    `above`): `exploded_labels.uncrossed` had swapped two of them to save a crossing of lines.
    The yard is under them, a foundation that lies deeper than the yard is under that.
  - A floor keeps its name also where the line crosses the model (`_arranged`, *floors*): from some
    sides "2" was missing between "1" and "3". Measured on six buildings from eight sides: 3 of 176
    names were gone, all by `across_the_model`, none by the height limit `exploded_names.LEVEL`.
  - No two floors of a part have the same name (`each_its_own`, `by_place`): a name that fits
    two of them gives way to "bottom", "lower middle", "upper middle", "top"; "middle 1", "middle
    2" where there are more than three. "ground" and "yard" name no floor (`part_titles.suits_floor`).
  - From three pasted reviews of the code, checked against it. Real and fixed: the kept goal did
    not know which piece is alone (`exploded_motion.goal`); `gl_exploded.PieceMoves.forget` kept
    the last selection; "Starts at" counted from a deep foundation, now from the ground
    (`part_facts`); a click searched the placements twice; a click on no piece gave piece -1.
  - Not faults: siblings opened together share a name on purpose, and the bone matrices are made
    new for each pose, so comparing them by identity is right.
- User: "we need to look into enhancements layers explosion", "why layers explosion looks so
  boring?" (2026-12-24). All of it is the viewer's own, no rule of the games.
  - What goes through the line where a floor or the roof starts is cut there too
    (`model_parts._cuts`), and a small bit goes with a piece of its own floor
    (`model_parts._Floors`): wall panels had hung down under the roof of 1800 town_hall, whose
    third floor hung 0.21 of the building's height into the second.
    Posts of a front that pass two lines had no piece cut at both and stayed with the roof; those
    that pass the same lines are now one piece of their own (`_Numbers._cut_alike`).
  - Opened by E or the menu, the roof lifts off first and the floors follow one by one, each
    a little too far and back (`app/floors_rise.py`), while the camera goes slowly around and
    up until the user takes it (`app/opening_shot.py`). The slider does not play it.
  - More room between the floors, by how wide they are, so that one sees into them
    (`exploded_layers.stack`, `LOOK_IN`, at most `MOST_LIFT`); dashed lines from corner to
    corner (`app/plumb_lines.py`); Ctrl+PgDn takes the top floor off, Ctrl+PgUp puts it back
    (`app/peeled_floors.py`).
- User: "do we need some kind of dust [...] it will give us that feedback its heavy" (2026-12-24):
  - (The files and shapes named here were replaced on 2026-12-25, see "THE DUST IS MADE ANEW".)
  - Dust where a floor breaks loose and where a floor or a large flying piece lands
    (`app/floor_dust.py`). The files are the games' own for a building that is set down:
    1800 `data/graphics/effects/feedback/construct_dust.cfg` and `construct_dust_rect.cfg`, 117 the
    same names in `data/base/graphics/engine/feedback/`; their reach is read from the file
    (`Extent`, `Center`). When it comes and how large it is drawn are the viewer's.
  - Closed by itself, the floors fall on each other, the lowest first, faster and faster, with a
    hard stop and one small jump (`floors_rise.Fall`, `falls`). The picture bumps a little then
    (`app/thud.py`).
  - User: "the dust effect looks green and nasty": the 1800 file's tint is 1.278, 1.233, 0.645 in
    linear light, as much green as red, and `particle.fx` applies it as the app does (line 203).
    On the viewer's dark ground that is olive. Now the viewer colours the dust itself
    (`app/dust_colour.py`): the mean texture colour of what lands, mixed with dry earth, never
    greener than halfway between its red and blue. How bright it is stays the file's. Anno 117's
    tint is grey because its picture is sandy itself: there only the difference to earth is
    applied, or the dust turns mustard yellow.
  - The dust bursts with the hit (the file's first moments, where nothing is seen yet, are left
    out), spreads fast and is braked. It lasts two thirds of its time in the game, and less when
    many pieces land one after another: what hangs for long looks like smoke.
  - User: "get real chips from the games files". What flies off the seam is the games' own:
    117 the models `engine/debris/debris01.cfg` to `debris05.cfg`, ruins, roof beams and planks
    (`app/debris.py`); 1800 single stones, a broken piece of wall, planks and girders, taken out
    of its models of ruins and building material by what is joined corner to corner
    (`app/rubble_1800.py`, 2026-12-25). Before, 1800 had the particle bits of the shots
    `impact_brick`, `impact_wood` and `impact_concrete`; user: "looks more confetti than
    something else". Not used: 1800's own debris models are nearly black scraps of machines
    (material CarbonFactoryTech).
  - Fire, smoke and lamps fade with the piece they are on while an effect plays, and are gone
    under the ground (`Explosion.shows`, `thins`; `frame_draws`). Before, a fire burned at full
    strength until its piece was 85 % gone, and in "Swallowed" and "Growing" under the ground.
  - The lowest storey stood still in every effect where its floor is flat and wide: `ground_in`
    took it for ground with all walls on it (117 theatre_01: 58,343 triangles, celtic_townhall:
    101,785). What starts higher than `RAISED` over the ground is a floor now.
  - People on the ground are pushed by what takes the building apart (user: "people doesn't
    getting effected or the main ground"): `swept_away.py` says how, `app/pushed_people.py` asks it
    for all who stand on the ground, pieces and small things alike; with the tilt of the ground.
    Worked out for 1,747 people on the ground: 1 to 7 ms a picture.
  - The dust rises 0.4 times as high as it is wide in the game, or it hides the roof of a wide
    house. Each puff goes when its own time is over.
  - Hard outlines of crates and awnings in the dust: the records of the viewer's own effects
    lacked `SoftParticlesEnabled` and the depth bits (`burn_fire._fire`), so fire and dust had
    no soft edges.
  - People stay in sight in every effect (2026-12-25; user: "why all people getting disabled and
    hidden when animations are doing its thing"). Before, they appeared at the end of an assembly
    and went first when the building was taken apart. Who stands on the ground stays there; who
    stands on a piece goes with it: a crowd by its host (`standing_on`), the few people of a small
    building, pieces of their own, by the floor under their feet (`app/riders.py`).
  - User: "we need more cool assemblies effects" (2026-12-24): eight more in the Show menu, the
    viewer's own looks. `assembly.STYLES` has the order and times of each, `app/assembly_ways.py`
    the way of a piece. Pieces can turn in flight: `Assembly.at` gives the turns that
    `Explosion.turns` hands to the card; a flight that is broken off rights them again.
  - User: "fix the small flat models too" (2026-12-24): their pieces flew out of the picture or into
    the camera. It stands 1.19 diagonals from a tall house but 0.76 from a flat ruin, so the ways
    are now as long as the camera's distance allows (`exploded_shows.Shows._room`). A flat piece
    at the bottom is ground too, also where the model is one part (117 `roman_residence_ruin_01`).
  - User: "add more hologram effects too" (2026-12-24): seven more, the viewer's own looks.
    `hologram.STYLES` has the way of each front (up, down, aside, a ball, or in cubes) and its
    times, `app/hologram_looks.py` the picture. `Scan.along` finds the same place on that way as
    `scan_along` on the card, so smoke and lamps wait for their own cube.
  - User: "can you start polishing SHOW all things inside show" (2026-12-25), the holograms: roof and
    walls melted into one colour, so all looks get a soft light from one side (`scan_form`). Forged
    metal is hot where it is new and keeps its windows (`Scanned.below`); the signs of the falling
    code are larger, fade sooner far away and are faint on floors (`Scanned.lies`); the sparks of
    the dust are round; a pulse runs up the blue one while it stands. Blueprint, cubes and the
    faulty signal are calmer. Compared on `residence_tier04_07` (1800) and `fashion_mirrors` (117).
  - User: "people on destructions walking in the air" (2026-12-25): who is off the ground in a show
    keeps the pose of the moment they left it and walks on from there once they stand again
    (`app/held_people.py`, called by `exploded_shows`). Torches and the sounds of steps do not know
    of the wait yet, and pausing the picture meanwhile can make them jump once.
  - The theatre stood still for up to 0.9 s when a hologram began (2026-12-25). It turns the lamps
    off, and `gl_viewer._update_lamp_shadows` went back to the programs without lamp shadows: all
    were built anew in the middle of the show, and again at its end. They stay now once a model
    has had a map; a lamp without a map shines everywhere in them, so the picture is the same
    (`test_lamp_shadows_117`). What a hologram needs is made ready before it (`app/gl_ahead.py`).
    MEASURED full screen on 117 `theatre_01`, first two seconds: first picture 325 to 11 ms, the
    longest 874 to 14 ms.
  - The building vanished from one picture to the next when a hologram began (2026-12-25). Now the
    front of the style first runs back over the real one (`hologram.LEAVE`, 0.8 s) with its light,
    cubes or dust; lamps and smoke go with their place. Looked at on 117 `theatre_01`, all eight.
  - User: "add more disassemble effects too" (2026-12-24): nine that take a building apart, the
    viewer's own looks (`app/disassembly.py`, the ways in `app/disassembly_ways.py`). What falls lies there for a moment and raises dust where it hits
    (`Disassembly.landings`, `FloorDust._fall`); then the building is back. The Show menu has
    menus of its own now: Hologram, Assemble, Take apart, Camera.
  - User: "IF ITS ASSEMBLY THINK HARD ITS HEAVY WEIGHTS [...] MAKE IT FEEL HEAVY" (2026-12-24):
    all assembly and take-apart effects, the viewer's own looks. What a piece weighs and what
    carries it follows from its box (`app/piece_weights.py`): nothing lands before what it stands
    on, nothing goes while something stands on it. All things fall alike, and slowly, as large
    ones do (`assembly_ways.PULL`); what is carried is let go over its place and stops dead, only
    light pieces hop. After a heavy one the next waits longer, and what stands gives way under
    the blow (`GivesWay`). What comes down turns over, lies on its broad side and makes a heap
    (`app/falling.py`), with all that goes with it (`exploded_shows.reaches`): a small piece of
    residence_tier05_01 carries columns as high as the house, which stayed upright when only its
    own box was laid down. Dust, debris and the bump go by the weight (`falling.Landing`,
    `FloorDust._blow`, `Thud.slam`).
  - Before that the lower floors of a house that grows out of the ground or sinks into it showed
    under the ground plate. The card cuts what has moved at the height of the ground
    (`live_ground.FLOOR_UNIFORM`, `gl_slice.Slice.floor`), as it does for the slice.
  - What lies in the ground under a house, its foundation, stays there like the ground itself
    (`assembly.scene_of`). Before, 117 residence_tier03_01 came out of the ground with it.
  - Dust of a wide piece: one cloud over its middle was higher than the building. Now there are
    several low ones along its edges, uneven in size and place, or they look like rows
    (`FloorDust`, `LOW`, `CLOUDS`, `UNEVEN`).
  - User: "reserch google. on things that might be cool to have on effects from mopvies"
    (2026-12-24): six more. Only the idea comes from the films; no article gives times or sizes,
    those are the viewer's own. Folding up: the streets of "Inception"; clockwork: the titles of
    "Game of Thrones" (`app/mechanical_ways.py`); explosion backwards: "Doctor Strange"; in slow
    motion: "Inception" and "The Matrix" (`app/slow_motion.py`: ways run in played seconds, all
    else in shown ones); earthquake: "2012" and "San Andreas", where the ground floors give in
    first; lifted and slammed: "Man of Steel" (`app/shaken_ways.py`).
  - User: "i noticed people doesnt getting effected or the main ground", "think like an animation
    director" (2026-12-25), plan in `docs/shared/plans/show-effects-polish.md`:
    - The ground takes part (`app/moving_ground.py`; who does what: `app/taking_part.py`): it jolts,
      quakes, sags, is lifted or goes last. What stands on it goes along. It is not cut at its own
      height: its pieces are `flight.uncut`, a minus in the row of `gl_exploded._texels`.
    - `Disassembly.pushes(seconds)` says what is done to somebody on the ground (`app/swept_away.py`).
    - What was taken apart runs back and shuts with a blow; before, it faded in where it stood.
    - What falls lies on what is under it (`app/heaps.py`). A storey stood on its thin poles,
      because the box with all that goes with it was laid down; now it is its own
      (`assembly_ways.body`), and the poles go into the ground.
    - Felled: the upper part stays behind and whips down. Black hole: pieces go nearly all the way in.
    - The camera frames what is over the ground (`Stage.over_ground`), not the hidden foundation. At
      the end of what leaves a ruin it rises: from low down a heap was a line.
    - Time slows down before the one large hit and stands for a blink after it; what repeats itself
      runs faster (`app/effect_pace.py` finds the moment from the ways, `slow_motion.Clock`). A large
      building takes longer by the root of its size, at most 1.5 times.
    - The theatre's round wall (117 `theatre_01`) came to stand on its edge: its box had the
      foundation in it, and was "high". What decides the broad side is now the box over the ground
      (`disassembly_ways.over_ground`). The foundation is cut away in 0.6 s, not at once.
    - "too much shake on the destructions" (2026-12-25): bump, rumble and moving ground added up.
      The ground moves half as far, feels the two hardest hits alone and does not tremble; the
      picture shakes a third as much (`thud.SOFTER`).
    - Speed, 117 `coliseum_large_02`, full screen 4K: 44 to 47 ms a picture before all this, 42 to 51
      after. The first numbers (33 and 55) were wrong: tests ran beside the viewer.
  - User: "reserch internet on camara positions and angles" (2026-12-25): a film camera goes along
    with the effects (`app/film_camera.py`, each effect's shot in `app/film_shots.py`), or plays
    alone (Show > Camera). A look of the viewer; no source gives degrees or speeds.
    - Low, at the height of somebody's eyes, a house gets big ("Citizen Kane", "Godzilla" 2014);
      0 to -0.1 radians do it. From -0.2 one looks at the ground from below, so the camera stops at
      0.14 of the model's height. What is flat needs 0.1 to 0.2 from above, or one sees a line.
    - One slow move with a beginning and an end for each effect. The camera is there before
      something breaks (`FilmCamera.there`), turns around the blast while time stands still, and
      goes home when all is calm (`Assembly.calm`).
    - It frames the model's own box, not the smoke over it: the chimney smoke of
      residence_tier05_01 leaves the house 30 % of the picture's height in the usual view.
    - The user's view comes back exactly, and whoever moves the camera has it at once. The bump
      (`Thud`) and the room for the card move the picture too, so it only adds to that.
    - User: "the fly by feels too fast", "360 spin feels too fast", "turns of camera are too sharp and
      fast" (2026-12-25). A shot took 8 s and a round 16 s for a hut and a coliseum alike, and its
      curve was nearly twice as fast in the middle as on the whole. Now 15 s and 40 s, longer for what
      is large, and even between a soft start and a soft end (`film_camera._glide`); the way home
      takes 2.6 s for each radian. The look never turns faster than 37 degrees a second in any shot
      (`test_it_turns_calmly`; the house of the tests).
    - Bullet time ("The Matrix", 2026-12-25), the last three of Take apart. "once around it": a full
      circle while the blast stands. "flown through": the camera goes between the hanging pieces and out
      on the other side; `app/flown_through.py` finds the way beside the picture (cells, the widest gap
      under something, the shortest way that keeps away from all); where there is none it goes around.
      "under fire": slugs come in, rings and a line of vapour behind them (`app/shots.py`,
      `app/gl_shots.py`: the rings show the picture behind them a little off its place).
      User: the first rings were springs that melted the house; there are six thin ones now, and none
      where they would fill the picture. Filmed on 1800 residence_tier05_01 and 117 theatre_01, no
      others.
    - Not done: a dolly zoom (the angle of view is fixed), depth of field (what is blurred looks
      small).
  - A building of plants alone has one floor. Thin posts are cut with their floor. What hangs
    down from a floor and is under 0.08 of its area stays with it (`HANGS_SHARE`).
  - The floor lies still for 30 ms after the hit. The picture goes down first, slower for heavy
    things; small pieces that fly in do not move it.
  - TRIED, no good: ten small puffs along the walls. The game's effect is a ring by itself, so
    they looked like flowers.
  - Fire and dust share one drawer (`app/gl_own_effects.py`). Off: View > Exploded view shows >
    Dust and weight.
- User: "Build the parts tree" (2026-12-24): the button "Parts" beside the Explode slider, or
  View > Exploded view shows > Parts tree. The viewer's own, no rule of the games.
  - Rows (`app/part_rows.py`): parts, their floors from the top down or their pieces, then the
    small things on them, with the names of the picture. The key of a row is what
    `Explosion.open_alone` takes; rows are read when they are opened.
  - The window (`app/parts_tree.py`): a click chooses a row like a click on all of it, a
    double-click or Enter opens it alone, the dot or Space hides it, the mouse on a row frames
    it. A click in the picture finds its row. What is hidden there comes back one by one
    (`Explosion.unhide`), a floor that was taken off with those below it.
  - The object's name is left out of its parts' names also with a plural s: "governor villa left
    wing" of governors_villa is "left wing" (`part_titles.without_object`).
- Strips (`app/strips.py`): long, thin bits like the board at a roof's edge go with what they
  lie on instead of flying alone.
- User: "update archers. they look doesnt belong in the scheen" (2026-12-24), Anno 117 only:
  - They stood at the lowest point of the building, which is its foundation: 1.9 under the
    ground at governors_villa. Now they stand on the ground (`volley.GROUND`).
  - They get the scene's own sky, sun and building shadow (`app/scene_light.py`) instead of a
    shade of their own, throw shadows (`app/gl_figure_shadows.py`) and stand on a patch of
    the game's earth, dirt_01 (`app/gl_figure_ground.py`). Their arrows throw no shadow.
- By hand (`app/exploded_hand.py`): Shift+drag moves the whole part until the parts open, then the floor or piece. It stays under the mouse. The percent button beside the slider, or closing the view, puts everything back. The camera does not follow what a hand moves.
- Picking: the click now reads the piece from the picture itself (`GLMeshRenderer.picked_piece`). Every point tried on 1800 residence_tier04_07 (98) and 117 seashells (69) gave the right piece. Pieces count from 1 on the card, so the grid (0) never moves with one.
- How many parts there are depends on the moment the view is opened: people who are hidden then have no size and stay with the piece next to them (117 seashells: 1 to 4 parts); in a crowd they go with what they will stand on.
- Names, one part alone and moving by hand leave the closed view as it was: 0 pixels differ with and without them (117 residence_tier04_02, 1800 residence_tier04_07 and fortress_curved_03). They were tried with real mouse events on 117 horse_market and residence_tier04_02 and 1800 residence_tier04_07 and monument_01_03, without errors.
- A change of LOD, state or sequence keeps the amount, the direction, the part opened alone and what was clicked ("Fix the card" above), but not what was moved by hand.
- Tenth pass, user: "keep polishing", with current (2026) guidance:
  - Ctrl+K, "Find anything…": one box for every named object of the game and every command of the menu (`quick_find.py`). It reads the menu itself, so it has no list of its own. It also opens while typing in a field, where Tk would delete the rest of the line.
  - The start screen lists the last objects looked at, per game (`recent_assets.py`, saved in the settings on close). An object counts once it is loaded and has been selected for 5 s.
  - Both open an object through the list (`open_asset`), so the selection and Extract are about it too.
  - The text preview says where it stops; before, 1.5 of the 46 MB of `assets.xml` looked like the whole file.
  - "Extract selected (3)" gives the number of rows picked; cut rows of unnamed files end in "…"; "1 asset · 1 file".
- Eleventh pass, user: "keep polishing":
  - An extraction leaves the user where they are, for example in the 3D view; before, it switched to the log. Checks and lists still open the log, because their answer is there.
  - The line at the bottom (`job_bar.py`) reads "Extract Bakery · 13 of 18 files · 72 % · 5 s left". It was two cut texts, and the time was shown again at the top.
  - After an extraction it stays, with Open folder, Details (the log) and ×.
  - FIXED: a stopped job said "Ended with exit code 1". Now "Stopped", "Done" or "Ended with problems".
  - The taskbar button flashes when a job of more than 10 s ends while another program is in front.
- Twelfth pass, user: "keep polishing":
  - Ctrl+K and the start screen show the game's own icon of an object (`asset_icons.py`). `assets.xml` names it (Standard/IconFilename of the asset that also gives the name); the asset index keeps it, so its cache is version 8 and is rebuilt once per game. An object without an icon stays without.
  - 1800: the archives hold the named file as `<name>_0.dds` (PROVEN in the shipped files). 117: `assets.xml` says `data/ui/fhd/...`, the archives have the same path under another resolution folder (`4k`). The folder is found in the archives, not typed; INFERRED, the reader in Anno117.exe is not decoded.
  - Ctrl+K also has the commands of the 3D view on show (View, Light, Sound), says whether a switch is on, and shows the shortcut keys.
- Thirteenth pass, user: "keep polishing":
  - The asset list has the game's icons in a column at its left (`list_icons.py`; a Tk Listbox itself shows only text), and the title has the icon of the object on show.
  - Searching "tree" listed 1,516 unnamed files before every named tree, because one file has exactly that name. "Other files" now comes last while a named object matches.
  - All cut rows end in "…", also groups and the files inside them.
  - Ctrl+K once closed "by itself": another window had taken the focus. That is intended, like a click elsewhere.
- Fourteenth pass, user: "keep polishing DONT STOP":
  - A clicked picture opens in a view of its own (`image_view.py`): the wheel zooms at the pointer, dragging moves, Fit and 1:1, and R, G, B and A can be seen alone. It was one fixed size, reduced to the window. Pictures over 4096 pixels a side are reduced to that.
  - ‹ and › (or the arrow keys) go to the picture before or after, in the order of the Images view.
  - FIXED: normal, metal and other data maps were blended with the background by their alpha, which holds data (gloss, AO). They came out too dark, and washed out in the light theme. Now their colours show as they are and alpha has its own button; colour maps are still blended, since their alpha is see-through.
  - Images: the maps of one surface stand side by side, colour first; names are cut only when they do not fit.
  - Objects without an in-game text show their internal name as words ("Tree beech 02 light"). The search still finds the internal name.
  - The number of files of a group stands at the end of its row and is never cut.
- Fifteenth pass, user: "keep polishing":
  - FIXED: "Find in the list" on a picture only answered "that file is outside the current search/type filter" when the list was searched for something else. It now opens the list at that file, whatever was filtered.
  - FIXED: a recent file of a rare type (a sound, a shader) was not found again, because opening it set the usual file types. Every file is listed when the usual types would hide it.
  - Messages at the top right are sentences and go away after 8 s, except those about work in progress (`status_line.py`). They stayed until the next one, also on other tabs.
  - What Extract saves (object or only pictures, texture size, picture format) is in the More menu beside the Extract button. It was among the filters of the list, and "Clear filters" reset it.
  - Nothing found: Extract is off, a long search is shortened, and when only some file types were searched the button searches them all. "Extract selected" is off while nothing is selected.
  - Ctrl+K also has the commands of the More menu.
- Sixteenth pass, user: "keep polishing":
  - Menus are drawn by the app (`popup_menu.py`). Windows drew their frame white and the arrows and ticks black, on dark menus nearly invisible; its own dark mode (uxtheme ordinals 135/136, undocumented) was tried and changes nothing for Tk menus. The `tk.Menu` objects stay and hold the commands, so Ctrl+K and all code that fills them work as before. Keys: arrows, Home, End, Enter, Escape, first letters. Known loss: screen readers read Windows menus, not these.
  - A sound file (.wem) opens as a player (`sound_view.py`) with the decoder the 3D view already used; it was a page of bytes.
  - Other files without a preview say so, and show their bytes on request.
  - A text on show has a search bar (`text_find.py`), Ctrl+F. Of a file over the preview limit only the beginning is searched, and it says so.
  - Tabs in texts are two characters wide, not eight: deep XML wrapped nearly every line.
- Seventeenth pass, user: "keep polishing":
  - Questions and notices are windows of the app (`ask.py`) in its colours, with buttons that say what they do ("Locate Blender…", "Open the download page"). They were white Windows boxes with Yes, No and Cancel explained in the text.
  - Notes that need no answer (a job is running, the log is empty, caches cleared) are a line at the top right, not a box.
  - A missing output folder can be chosen on the spot; before Extract the folder can be changed; a finished GLB export offers its folder; an unknown game folder asks for the game with buttons.
  - Extract names the selected row: with the Bakery alone selected it spoke of "13 objects", the places its files are read from. What is extracted is the same.
- Eighteenth pass, user: "keep polishing" (side panels, scenes, larger text):
  - Long section titles in the list end in "…" and keep their count.
  - Thumbnails: "First 24 of 41 pictures"; no "(diff)" left in the name of a low-detail map, its kind stands below it.
  - Lighting window: plain names, and it says why the sliders are off (the game's own light is on).
- Nineteenth pass, user: "analyze it fully and keep polishing". Every text the app shows was listed and read; a script went over every button at two window sizes and two text sizes (cut off, outside the window, under 24 px, not reached with Tab):
  - Search takes about a quarter of the time (Anno 117: 927 to 255 ms, Anno 1800: 909 to 196 ms per search over all files). The files of the chosen types stay ready between searches, and only joined words that hold a searched word are tried. 18 searches over a third of each game's files gave the same hits as before.
  - Texts: no hints about controls that are gone ("use Show, Extensions, Archive"), none about "resolvable non-placeholder images", FileDB or package diagnostics; they say "Loading…", "This object has no images", "Select an object first".
  - Tools tab: nothing is cut off in the smallest window with larger text. It names what each program is for; hover "Ready" for its place on the disk. "Set up add-on" was "Install or repair add-on", "Patched files…" was "What patches replaced…".
- Twentieth pass, user: "keep polishing all":
  - `focus_ring.py`: a frame around the control that has the keyboard. Before, 8 of 12 kinds of controls looked the same with and without it. It shows only after Tab, never for the mouse.
  - Parts panel: files and materials in plain words ("walls", not "pbr_ut_walls_248b7a7e_5": what all materials of a file share is left out), a file with one part is one row, Details lists the usual fields and More all of them. The selection line at the top uses the same names.
  - Arrange scene: the view follows 0.7 s after the last change (no Apply), then rebuilds in about 4 s for two houses. The window opens small in the corner of the view, not over the scene. "Line up" takes the objects from left to right as they stand; the up and down buttons are gone, they only served it.
  - Not done: moving an object without rebuilding the scene. The time is spread over the whole package build, so it needs a viewer that moves the parts it already holds.
- Twenty-first pass, user: "keep polishing" (the app's start was filmed, then the text pages):
  - Start: the window shows once, finished, after about 1.4 s. Before, a small half-built window with a white title bar came first (1.1 s), jumped to full size and stayed empty until 2.3 s. It is built unseen (`App(hidden=True)`, `open_window`), and the stored file index is unpacked after the start screen stands, not before: that one step holds everything up for half a second.
  - Clearing a search that found nothing shows the start screen again; the page went on saying "Nothing found" beside the full list.
  - `xml_indent.py`: XML that ships without indentation is indented for reading; what is extracted is the file itself. 1,000 random files of both games: 598 were indented, none changed beyond white space, at most 0.04 s.
  - Dependencies shows sizes as KiB and MiB.
- Twenty-second pass, user: "keep polishing" (the first seconds after the start, light theme, Anno 1800):
  - The window stood still for 5.6 s in total after the start (117, pauses over 80 ms, longest 1.1 to 1.5 s); now 0.8 s, longest 0.23 s (three runs). `index_store.py` stores and reads the file index in pieces (an index stored whole is read and stored again once); the list by game names and the labels of equal names are made in the filter thread (`_by_game_name`, `_label_clashes`); threads take turns every 0.5 ms instead of 5 (`main`). The full list is the same as before in both games.
  - Anno 1800, `ships_1800.py`: PROVEN in assets.xml: VisualObject "ship_static" (GUID 101574) names the ship files as its variations before the ships' own assets do. Clipper, Frigate, Gunboat, Ship-of-the-line and three more were one row "Ship static", and their names found nothing. They now go by the asset under "Vehicles" (templates.xml) that has the file as variation 0 and an icon. Seven files change, none in 117. `fishing_boat.cfg` reads "Tourism Ship": that is the text the game gives its asset.
  - Images: the space around a wide picture follows the theme; it stayed dark after a change to light.
- Twenty-third pass, user: "keep polishing" (searches without a result; guidance on empty search pages looked up):
  - `near_names.py`: a misspelled name is guessed. The empty list page asks "Did you mean:" with up to three names to click; Ctrl+K offers them 0.25 s after the last key. Tried in both games: "bakrey", "cliper", "brewry", "warehose" and "lighthose" lead to the right names (117 has no clipper or frigate and offers other names or none). At most 0.01 s, and only when nothing was found.
  - Closing the app 0.3 to 4.5 s after its start: gone in under a second each time, no thread fails.
- Twenty-fourth pass, user: "keep polishing" (every text the app can show was listed and read): file sizes read KiB and MiB instead of bytes, "Dry run" is "Trial run" (saves nothing), "decoding…" is "loading…", and messages that pointed to "diagnostics" name Tools > Write a report. The command line keeps `--dry-run`.
- Twenty-fifth pass, user: "keep polishing" (colours measured, keyboard, smallest window with large text):
  - Every text colour of all three themes has a contrast of 4.5 or more (a test keeps it so; the light theme's warnings had 4.29). The high-contrast theme's selected row stands out (3.6 to 1; it was 1.6).
  - Tab reaches the timeline and the Log. On the timeline ← → move a second (a twentieth of a short clip), Page Up and Down a tenth, Home and End to the ends; the camera keeps still. Its far right end no longer jumps back to the start.
  - 1080 x 680 with large text: nothing is cut or outside the window.
- Twenty-sixth pass, user: "keep polishing" (117 Bakery really extracted, and into a place that cannot be written):
  - `result_folder.py`: Open folder, and the folder that opens at the end, is the object's own instead of the top of the output folder. With several objects it is that of the first; with several files the one that holds them all.
  - Progress counts a file once. A file that a patch replaces is written twice, and the bar read "313 of 309 files". Only with a list of files (`Progress.seen`); a whole game is planned by all writes and counts all writes.
  - A job that fails says why in the bar: "Extract Bakery did not finish: … exists and is not a folder". It said "Ended with problems".
- Twenty-seventh pass, user: "keep polishing" (tried as a new user: no settings, no stored index, no game found):
  - With a game the list stands within seconds of the first start and has its in-game names after 14 s.
  - Without one nothing is read until a folder is chosen (`scan`); the app looked for a game on its own behind the page "No game found". Then the list loads by itself.
  - "Reading the game's files: 12 of 44…" and "Finishing the asset list…" instead of "indexing archives" and "saving index cache". Extract selected is grey until a row is selected, Show more is there only when there is more.
  - `save_settings` writes beside the settings file and swaps it in. A crash while saving left a broken file, and every setting was back at its default.
- Twenty-eighth pass, user: "keep polishing all" (README, menu words, pages of single files):
  - The README's "Graphical UI" section describes the app as it is: first start, find, look, extract, the keys. It also says that the app goes online only to download Blender on request.
  - The View menu says "Zoom to / Hide / Show only the selected part", the words of the shortcut list.
  - A sound names its language ("German · Mono · 48 kHz · Vorbis") from its folder; both games keep speech in one folder a language (`de_de`). The name comes from Windows.
  - The title is "No asset selected" everywhere; after a change of game it read "Select an asset to preview".
- Twenty-ninth pass, user: "keep polishing keep googling" (asset browsers of Unreal and Adobe have favorites and back/forward):
  - Favorites (`favorite_assets.py`): Ctrl+D, More, or a right-click in the list; kept per game, saved at once, on the start screen beside Recent and at the top of Ctrl+K. A favorite is not listed under Recent too. The path kept is the listed one (`_shown_object`), not the shared file behind it.
  - Alt+Left and Alt+Right (also in More) open the previous and next object, per game (`open_history.py`). An object counts after 1.2 s on show, so rows passed by while typing do not. The 3D view, the timeline and the picture page have arrow keys of their own: `let_through` gives them back with Alt.
- Thirtieth pass, user: "keep polishing keep googling" (Baymard: filters in force must be visible and removable one by one; Substance 3D Viewer and MeshInspector copy the view to the clipboard):
  - With the filters folded away, a tag under the type box names each one in force ("Folder: …/roman/buildings/production ×"); a click ends it (`_show_filter_tags`). `filter_tag` cuts between folders only.
  - Ctrl+C copies the 3D view or the picture on show (`clip_image.py`): as PNG with its transparency, and as a plain bitmap on white for programs without it. Also in the View menu. In text it copies the text, as before.
  - Favorites and Alt+Left/Right were tried in Anno 1800 too.
- Thirty-first pass, user: "keep polishing keep googling" and "icons are loading slow investigate it why":
  - Icons: reading one takes 3 ms (117) or 0.5 ms (1800), and the list fills its rows in 0.04 s, also beside a playing 3D view. The start screen waited: which icon an object has comes from the game's object index, read 6 to 7 s after the start. `kept_icons.py` keeps the start screen's icons as small files (`browser-cache/icons`), shows them with the window (1.5 s) and replaces them once the game data is read.
  - A long load names its step after 2 s ("Step 2 of 5 · Preparing models: 34 of 161") with a bar that fills (`load_steps.py`; Nielsen Norman: no endless animation over 10 s). Measured: the Amphitheatre of 117 takes about 50 s, of which 14 to 25 s are the 3D viewer's own set-up on the window's thread (OPEN; that code was being worked on elsewhere).
  - The list of shortcuts had grown out of a 768 pixel high window; its groups are spread anew ("Objects") and it fits.
- Thirty-second pass, user: "keep polishing keep googling" (WCAG 2.2 target size; undo rather than "are you sure?"):
  - Ctrl+Z undoes the last change to a scene (`_before_scene_change`, `undo_scene_change`; 50 steps, each game its own): add, move, arrange, remove, load, clear. The Scene menu names the step. A scene that cannot be saved says why; the error went unseen.
  - Buttons, boxes and check boxes were 21 to 23 pixels high (at 100 % scale); `target_size.ensure` measures each style and pads it to 24, also with larger text. Measured after it: none below 24 on the start, list, Extract, Tools, Log, 3D, Images and picture pages.
- Thirty-third pass, user: "keep polishing keep googling" (Microsoft on taskbar progress and SetThreadExecutionState; WAI-ARIA tree view keys):
  - `long_job.py`: while a job runs Windows does not go to sleep by itself and the taskbar button shows the progress; red after a job that failed while another window was in use. Tried with the Bakery (309 files): every call was taken and sleep allowed again at the end.
  - Closing the app stopped a running job without a word; it asks now, "Keep it running" first.
  - The arrow keys opened or closed each section heading they passed in the asset list, and no key did it on purpose. They only pass over it now; Enter, Right and Left open, close and step in or out (`_list_sideways`), for groups too.
  - No shortcut worked while the asset list had the keyboard (Ctrl+D, Ctrl+Z, Alt+Left, F11, Esc to stop a job): `_is_text_input` counted every list as a text field, for the lists of the drop-down boxes. It names those only now.
  - Each redraw of the asset list put its keyboard row on the last one (Tk moves the active row when an empty list is filled), so the next Down went to the end. `_refresh_list_labels` keeps the row, a new list starts at the first.
- Thirty-fourth pass, user: "keep polishing keep googling" (WCAG 2.2, 1.4.13 content on hover or focus), `tooltip.py`:
  - Hints came up the moment the pointer crossed a control, never for the keyboard, and were placed by the main screen's size, so on a second screen they landed on the first. Now: after half a second at rest (a neighbour's at once), also where Tab went, on the control's own screen, and they stay while the pointer is on them.
  - Esc puts a hint away before it leaves full screen or stops a job.
- Thirty-fifth pass, user: "keep polishing keep googling" (Nielsen Norman on error messages; Windows' text size):
  - Dialogs, the status line and the job bar showed Python's and Windows' raw errors ("[Errno 13] Permission denied: 'C:\\\\x'"). `plain_error.words` says what happened and what to do; an unknown error keeps its text and number, the log keeps the original.
  - Without a choice of its own yet, the app takes its larger text from Windows' "Make text bigger" (`larger_text_wanted`).
  - The hints of the pass before made Tab stops of labels: Tk stops at every widget with a key or focus binding. Only controls get those bindings now.
- Thirty-sixth pass, user: "keep polishing keep googling" (Nielsen Norman on empty states: a direct way into the main tasks; Smashing Magazine on hidden and disabled controls: hide what cannot apply at all):
  - The start screen showed "No asset selected", More and a grey Extract. The object's name, More and Extract are there only with an object (`_show_object_bar`), also not on "Nothing found".
  - Favorites and Recent are rows of up to four pictures instead of a column of names. The picture is the object's own 3D view, taken once it counts as looked at (5 s; about 20 ms) and kept as a small file (`kept_icons.VIEWS`, 60 at most). An object without one shows its game icon.
  - "Clear caches" left the start screen's icons behind; it removes them and the pictures too.
- Thirty-seventh pass, user: "keep polishing keep googling" (Algolia and Baymard on filters: counts beside each choice, the one in force visible; WAI-ARIA grid pattern), the Images page:
  - The last rows could not be scrolled to: when the scroll bar came, `_canvas_size` cut the page to the window's height. It keeps the height of its rows now, measured instead of estimated (the estimate cut the last captions off at 150 % screen scale).
  - The pictures are laid out again when the window's width changes, at the same place (`_lay_out_again`); cards were cut off at the right.
  - "All 28" beside Images chooses one kind of picture, with counts ("Color · 8 of 28"); there with more than eight pictures of at least two kinds. The choice stays for the next object, and stepping through single pictures keeps to it.
  - `picture_grid.py`: the pictures were for the mouse only. One Tab stop, arrows, Home and End inside, Enter opens; a frame under the pointer. Esc or Backspace leaves a single picture, and the page comes back at that picture instead of its top.
- Thirty-eighth pass, user: "keep polishing keep googling" (Unreal's Reference Viewer and Size Map: find a dependency by name, by type, with its size), the Dependencies page:
  - It showed the whole build report as text (5,256 lines for the 42 files of the Bakery of 117). It is a table now (`used_files.py`): files not found first, then models, textures, effects, settings, each with number and size; Ctrl+F narrows it, Ctrl+C copies the paths of the chosen rows. "Full report" shows the text as before, the Dependencies tab goes back to the table.
  - Double-click or Enter opens a file: a picture (Esc returns to its row), one of the object's models as with "Show one model", anything else in the list.
- Thirty-ninth pass, user: "keep polishing keep googling" (GitHub: "?" opens the shortcut list; Microsoft's dialog guidance: the buttons stay visible), `shortcuts_dialog.py`:
  - The list had outgrown a small window again. It takes fewer columns where three do not fit, scrolls when it is too high, and Close stays in view.
  - A search over keys and words ("ctrl k", "picture"); Esc empties it, then closes the window. "?" opens the list outside text fields; a second call brings the open window forward.
- Fortieth pass, user: "keep polishing keep googling" (Adobe: a panel lets the user edit the canvas while it is open), Arrange scene (`scene_panel.py`):
  - FIXED: an object added while the panel was open was dropped again by the panel's next change; the panel follows `add_to_scene` now.
  - FIXED: the camera stayed on the first object, so the ones added later stood outside the picture. Adding and loading frame the whole scene again from the same side (`ViewState.framed_anew`); moving, turning and removing leave the camera.
  - "Add object…" opens the Ctrl+K box with objects only (`pick_for_scene`). "×" instead of "Remove", with the name in its hint; long names are cut; the scroll bar comes only with more than 8 objects; the stray line above the list is gone; the Shift+drag tip stands under the buttons.
- Forty-first pass, user: "keep polishing keep googling" (KDE's Spectacle: a saved file is named with "Show Containing Folder"; Microsoft's settings card: name, what it does, button at the right):
  - Saved files: `App.file_saved` names the file in the bottom line with "Show in folder" (`JobBar.saved`, `result_folder.show_file`, the file selected in Explorer): scene, GLB, log, report. The GLB dialog comes only when parts are missing. F12 follows once `mesh_viewer.save_render` calls `on_saved` (asked of the session that owns the file).
  - Tools page: each usual tool has a line that says what it does. The page scrolls when it is too high (`scroll_page.py`, Tab follows); "More tools…" stays in sight.
  - FIXED: "Test the app" warned about PyOpenGL, which the app does not use (the viewer has its own WGL). Its answer went to a hidden Log page; that page opens now.
- Forty-second pass, user: "why when assets loads. its loads material view and then switching quickly to the game view", "keep polishing keep googling", "use random building" (Mozilla: a wait indicator that comes and goes at once looks like a fault):
  - FIXED (both games): the first frame of a 3D view was drawn without look, light and world (`renderer.render` with its defaults in `mesh_viewer._render_fast`); it goes through `_render_gpu_frame` like every other. Change from frame 1 to 2: 9.2 -> 0.0 (117), 11.5 -> 0.0 (1800).
  - One loading page per object, with its name from the click on (`_show_loading`); it was built twice with two layouts. It stays over the new 3D view until the first picture is drawn (`_uncover`): before, an empty view stood there for up to 0.6 s.
  - FIXED: `ScrollPage` did not see its content grow. FIXED: the end of a failed job removed every FocusIn binding of the window (`_job_seen`).
  - Trials open random named buildings of both games; the pick number is printed and repeats a run.
- Forty-third pass, user: "find out why slow buildings take so long" (measured in the app by sampling every thread, files already in the Windows file cache):
  - Loading threads read archives one at a time: `GameArchive.read_bytes` read and inflated under `read_lock`. `core.Reader` now lends each thread its own file handle and only finding the reader is locked. Waiting, summed over threads: Hippodrome 74 -> 9 s, Libertus Residence 57 -> 4 s; 1,200 files read by 1 and by 12 threads are byte-identical.
  - It did NOT shorten opening: the threads then wait for the Python calculations. Eight buildings, old/new alternating: 117 20.1 and 22.5 s against 20.8 s (repeats 15.8 and 22.0 s), 1800 12.5 and 11.1 s against 12.1 and 10.2 s; within the spread. A cold disk was not measured.
  - What the time is: the amount of model data. Hippodrome: package of 1.8 GB, collecting 1,609 instances 6.9 s, joining 17.4 s, checking 4.1 s, 6,913 reads of 1,248 files. Small buildings open in 1-4 s with no single costly step.
  - Not the cause: the log (22,000 lines cost about 0.25 s); drawing programs (0.03 s a start; about 8 s once after a shader change, until the driver has kept them).
- Forty-fourth pass, user: "keep polishing keep googling" (W3C's media seek slider: positions as minutes and seconds; Video.js pauses while the knob is held), framing and player bar:
  - FIXED (both games): objects were cut off when they opened (117 Hemp Farm, Bardic Hearth at the bottom). The zoom was worked out without perspective, and people who walk past counted as part of the building. `framing.Outline` solves the camera's place from the outermost points: the same room left and right, above and below (8 % of the height where that is the tighter side). Who walks (`actor_slots`) no longer shrinks the picture; the box of the whole scene for depth, shadows and the slicing tool is unchanged. Looked at on 13 random objects. Not counted: smoke and flames, which may pass the edge; ground decals count with their see-through rim.
  - The player bar reads "0:34 / 2:20" (tenths under 10 s); pointing at the bar shows the time a click goes to; a playing clip plays on after the knob is let go; a speed other than 1x stands beside the time.
  - Trials no longer take the keyboard (`-disabled` window): what the user typed elsewhere had landed in them.
- Forty-fifth pass, user: "keep polishing keep googling" (SAP Fiori and Microsoft: when room runs out the important controls stay usable, the rest gives way), `bar_rows.py`:
  - FIXED: with the pickers of Anno 1800 the position bar under the 3D view was 14 px long in the smallest window, and with Explode open pickers were cut off or missing (1080 px) and the time covered (1366 px). The bar takes two rows when the position bar would get under 220 px: play, position and time above, pickers and menus below. The animation picker gets narrower before anything is cut off. Measured on 8 random objects of both games, 1080 to 1700 px, and with larger text in Anno 117: nothing cut off, the position bar at least 239 px.
  - The checks of passes 39 to 44 ran a fixed list of test files that lacked 35 newer ones (440 tests with their imports). Those pass; the list now follows `tests/`.
- Forty-sixth pass, user: "keep polishing keep googling" (Apple and GNOME: groups of two to five related entries, submenus one level deep; Microsoft: groups of seven at most):
  - Light menu: the studio pictures are in one submenu, "Studio light", which names the one in use. "Game" reads "Game day"; the name kept in the settings is still "Game". "Depth of field and ambient occlusion" reads "Depth blur and contact shadows".
  - Sound menu: "Loudness" in dB is "Volume" 1 to 8; the gains are the same. "Play once" shows only for an object with event sounds. The notes are plain sentences of 60 letters at most.
  - View menu: camera, animation and scene are separate groups; the two switches of the exploded view are in "Exploded view shows".
  - Animation picker, Anno 1800 only: the names of the game's own `<SequenceIDs>` in assets.xml. "Sequence 1000 · flag_horizontal_var01_anim_02" reads "Idle 1 · 1000", 1030 "Cheer 1", 3000 "Work 1". An id that block leaves out, and 0 (named "default" there), keep "Sequence N" and the clip's name. Anno 117 keeps its Lua names.
- Forty-seventh pass, user: "keep polishing keep googling" (Apple: show a slider's value and let it be typed; Adobe Spectrum: units, a double click goes back to the usual value; Rhino and Trimble: search, sort and hide in the list of layers):
  - `check_marks.py`: check boxes show a tick (clam drew a cross), radio buttons a dot, sliders a thin line with a round knob in the accent colour (clam drew it grey). Images per look, so themes and text sizes each get their own. The light grey dots at the corners of switched-off entries are gone.
  - Light settings: "Direction" in degrees, "Strength", "Background" and "Background blur" in per cent; the stored values are the same. A double click on a slider sets that one back, and Reset is dimmed when nothing differs from the usual.
  - Parts and materials: the heading counts the parts, or says that none matches the search. A click on "Part" or "Triangles" sorts, a second one goes back. Files that read the same get what their names differ in, or a number; the decal of the .cfg is "ground". Long names are cut in their middle, whole in Details. Hidden parts are dimmed, Space hides or shows the chosen row, "Show only" a second time shows all, and both buttons are dimmed when they would do nothing.
  - FIXED while trying: the indent of the list is a Tcl object, not a number, in the real app.
- Forty-eighth pass, user: "continue" (Apple and Microsoft: a shortcut menu holds the few commands that fit the thing under the pointer, never the only way to them; Microsoft: what matters only while the app is in use belongs in its status line):
  - A right click in the 3D view that does not move opens a menu: the part's name as the list has it, zoom, hide, show only, parts and materials, copy and save the picture; beside the object the camera instead. All of it is in the View menu too. Right-drag still moves the picture.
  - Status line: a problem has the warning colour. "Some parts are missing" is a click away from the list of them. No exit codes, trace ids or texture counts in messages.
  - ☰ menu: the four log entries of Help, "Log" and "Copy last command" are in one submenu "Logs"; the Blender check is with the other checks; "Open README" reads "Read the manual".
  - FIXED while trying (Apple Tree, Newsstand, Capitoline Wolf): every still object was shown by the simple drawing without the graphics card. The shadow pass sets `u_places` (`model_places`), and only the list of names for moving models had it. Both now use `gl_viewer._SHADOW_UNIFORMS`. The simple drawing covered its own warning; that now stays on top. A click beside the simple drawing deselects.
- Forty-ninth pass, user: "keep polishing keep googling" (Windows: a letter brings the matching choice into view, arrow keys alone choose nothing; Nielsen Norman: a long narrow list is hard to use, let people type; bug reports of many programs: the wheel over a closed list changes it unseen):
  - `drop_lists.py`: every drop-down list one cannot type into opens as the app's own menu (`popup_menu`), on the choice in use, which has the dot. Space, Enter, ↓ or a letter open it too. The arrow is a chevron inside the field; Tk's was a block of its own that turned white under the pointer.
  - The mouse wheel no longer changes a closed list or a number field; it scrolls the page.
  - Folder and Archive (one can type there): typed words narrow the list, it is wide enough for the ends of the paths and shows 16 rows. Enter with a part of a folder's name works. Archives are in number order.
  - Profiles say what they hold, in the list.
  - FIXED while trying: `popup_menu` read a menu's variable without `::`, so it failed when a Tcl procedure opened the menu, as on a click.
  - FIXED: without Pillow the app did not start since the forty-seventh pass (`check_marks`). It and `drop_lists` then keep Tk's own look; the test now imports the main window too.
- Fiftieth pass, user: "keep polishing keep googling" (Supabase design system: line numbers for code that is read line by line, the copy never holds them; studies of syntax colouring: few colours, so that each keeps its meaning):
  - `text_page.py`, for every text on show: line numbers (a wrapped line has one; only the lines on show are drawn, so 1.5 MB of assets.xml scrolls as before), and a right-click menu with copy and copy all.
  - A file name in a text is underlined under the pointer and opens with a click; Alt+Left goes back. Meant are the shipped file itself, the compiled `_0.dds` of a source picture and paths from the file's own folder (`#include "../include/global.fxh"`); a guess by name alone is no link.
  - Shaders (.fx, .fxh), .lua and .py have the colours of the XML for comments, strings, directives and the language's words.
  - .prp files are indented like the other XML; `xml_indent` knows the games' closing tag without a name, `</>`.
  - The search bar and the numbers follow a change of theme.
- Fifty-first pass, user: "keep polishing keep googling" (Microsoft, Elastic: buttons name the action, the text says what is needed to decide; accessibility guides: the keyboard goes back to where it was):
  - Question boxes (`ask.py`): paths break behind a slash instead of inside a word, the width follows the screen scale, "Find" and "Show" are dimmed until something is typed, the keyboard goes back to the control it came from, and a box stays on the app's screen, also on one left of the main screen.
  - "Extract everything?" says that it is very large and how much is free on the drive.
  - Report window: over the app and as large as fits there, the app's own fonts, and the search bar of the text page. "Changes to the original" is the same window.
  - Objects missing from a loaded scene are listed by name.
  - Removed: the "Installing Blender" progress window, which nothing opened any more.
- Fifty-second pass, user (picture of the Inspect menu): "are these even functioning properly on clicks":
  - Measured: each entry clicked on and off in the menu itself, with the pictures before and after compared, on seven random objects of both games; N, W and O by key. All seven switch and switch back.
  - FIXED: light and effect markers stopped after 32 lights and 48 effects without a word; now all are drawn.
  - FIXED: the front and back view painted flat floors and decals red. That plane is made by this app and drawn from both sides, so it is grey now.
  - Bones, markers, .ifo lines, front and back, and walls say over the picture what they show and in which colour; some change little that is seen at once (walls: up to 0.5 % from outside, 37 % from inside a building).
  - "Face orientation" is now "Front and back of surfaces", "Back faces" is "Walls seen from inside".
  - 117 shows its own production time as `{Static.Factory.GetCycleTime(RefGuid) ~Time}` (`data/infotips/export.bin`), beside other times kept in ms (`GlobalAudioTimerDayCycleTime` 480000). That CycleTime is in seconds stays INFERRED until its reader is decoded.
- Fifty-third pass, user: "KEEP READING GAME ARCHIVES AND ENGINE":
  - New: About, a button beside More (key I), opens a panel at the right of the view (`app/about_panel.py`) with what assets.xml says about the object. Before, that was seen in the exploded view only. It stays open from object to object and gives way in full screen and in a window too narrow for both.
  - New: "Gets goods from" and "Sends goods to" (`app/product_links.py`), each building a click away. From FactoryInputs and FactoryOutputs; only buildings that a ProductionChain or ConstructionCategory of the game lists (else test buildings such as "Grain Farm (GASOLINE TEST)" show up); those of a shared region first. 243 objects of 117 and 336 of 1800 have them.
  - New lines, each game's own fields. 117: BaseHealth, AssociatedRegions. 1800: MaximumHitPoints, AssociatedRegions, NextGUID, RecipeList, BaseDamage and AttackRange, DLCDependency. A region's name is that of the Region asset with this RegionID; the one without gets it from properties.xml. INFERRED from the tags and values; no reader decoded in either exe.
  - Not shown: 117 AttributeProvider/Attributes (FireSafety, Health, Happiness): where the game takes their names from is NOT FOUND yet.
  - FIXED (`scroll_page.py`): a scrolling page whose content was short the first time it was shown stayed empty. It is fitted after the layout now, not in the middle of it.
- Fifty-fourth pass, an outside review of the app (another agent, 10 points), each checked in the code or by a trial first:
  - FIXED: Extract > My own selection kept its folders when the game was changed, and "+ graphics", "+ config", "+ shared" added 117 folders for 1800 too, which has 0 files in them (counted in both games' archives). Folders, Leave out and Archives are kept for each game, and each has its own buttons (`app/extract_folders.py`). Anno 2070 has none: NOT looked at.
  - The panel's button About is now Info (☰ > Help > About is about the app). An open panel's button is tinted (`CompactOn.TButton`); blue is left for Extract.
  - New: More > "Compare with another…" puts the object on show and a second one side by side. Scenes could be started only by a right click in the asset list.
  - New: "?" at the end of the player bar opens the list of mouse and keys. An object moved past the edge of the picture brings the hint "Press F to bring the object back".
  - The start screen has no object bar; only Asset list stood in it, which Browse assets does too. The animation list has its name beside it. The hint of Extract names the folder it saves in.
  - Not taken: names twice in the list (40 of 2,932 in 1800, 15 of 1,304 in 117; their sections and pictures differ); file types, Source XML, Debug report, Details bar and the inspection entries out of the menus (they are one step down already, off by default, and people who make mods need them); arrows for previous and next beside the name (one more thing in the bar; Alt+Left and Alt+Right).
- User: "on some buildings on layer explosion not enough pieces" (2026-12-24). Old rule, kinds of buildings
  looked at: 1800 387, of them 172 with one or two layers; 117 229, of them 93 (108 more not looked at,
  over 230 MB). Now (`story_cuts._seams`, `_sizes`, `_level_edges`):
  - A part with fewer than `WANTED` cuts is also cut along its longest level edges that go round it,
    measured against the width at that height, so a tower on a wide base counts too. High plain stories
    are cut in their middle. Open frames are cut at level edges only.
  - On 403 stored building shapes: one or two layers 273 before, 116 after; five or more 1 and 194.
  - Small bits and strips lost their floor when it had no piece of its own, and fell to the bottom
    (roofs of 117 school_of_rhetoric missing). `model_parts._Floors.fill` makes a piece of them, strips
    follow the bit they lie on. A statue that stands free stays with its small base (`_on_a_base`).
  - 18 random buildings pictured, 9 a game: all open. NOT DONE: the count over all buildings with the
    new rule; the largest (over 420 MB) one by one. Thin columns can be cut in their middle.
- User: "everything on layers became boring and only few things getting on pieces", "layer need to be like
  a firework going up and explode on pieces", "some pieces still attached" (2026-12-24):
  - Cause: more floor cuts shared the same total height, so each gap got smaller, and what stood on a floor
    never left it. `story_cuts.WANTED` is 3 now, not 4.
  - New `app/floor_fronts.py`: the floors shoot up (`floors_rise`, quicker than before), and up there each
    bursts into its pieces: outside ones fly out, inside ones rather up, what sits on a flying wall flies
    on from it. Only the largest piece of each floor stays.
    The order is a firework's, with the building's own pieces and no sparks (the user wants none): the
    roof shoots up first and only slows down, hangs still for 0.14 s, goes off with a bang (more than half
    of the way in the first fifth of the time) and its pieces drift on; the lower floors follow one by one.
    The higher the floor, the further up its pieces go too, so all of it opens as a ball.
    On the slider the floors go up from 0 to 45 %, the roof bursts from there, the lowest floor from 65 %,
    and all fly until 100 %.
    User: "the camera is too far away when it's exploded fully": it left room for the empty corners of a
    box around each floor's cloud. It now looks at the outermost pieces themselves (`Fronts.clouds`,
    26 directions), puts their middle in the picture's middle (`off_middle`) and fills 88 % of its height.
    User: "why did you add confetti": those were the building's own leaves, trims and tiles. What is under
    6 % of the building's diagonal now stays on what it is on (`floor_fronts.CONFETTI`).
    User: "anno 1800 need polishing": houses side by side stand closer (`ROOM`), or each blast looked small;
    long buildings fly as far as a square one of the same size, and the roof's inner parts fly out too
    (`ROOF_OUT`), not only up.
    User: "does the dust still feel heavy, what are we forgetting": nothing marked the burst itself. Each
    floor now blows out a short puff of the game's own building dust from its middle as its pieces fly
    (`floor_dust.POPS`), and the picture gets a small kick (`exploded_tool.KICK`). No sparks, no flames.
    User: "what effects are we missing" (2026-12-24): the pieces slid out like drawers. They tip over as
    they fly, their top first, small ones further than heavy ones, and are nearly upright again where they end
    (`app/tumbling.py`; turned on the graphics card, normals, shadows and picking with them; lights, smoke
    and cut edges follow). Tried and left out: dust trails behind the largest pieces. The game's dust is a
    ring around a house; made small it looked like smoke rings, drawn closer together like flat coins.
    Smoke of 1800 heavy_01 hung in the air beside it: in a piece cut into stories it went with the top
    story, which is at the other end; now with the nearest one (`Split.piece_at`).
    User: "completely dead and boring, what movies feel alive": everything stopped after the bang. As in
    Inception (its effects supervisor: the blasts start in real time and ramp down to slow motion, the
    debris hangs in "a strange weightless fluid medium"): the bang takes 64 % of the way, the rest is slow
    motion over four seconds (`floors_rise.BURST`, `BRAKED`, `DRIFTS`), the dust hangs longer
    (`floor_dust.POPS`), the camera goes further round (`opening_shot.AROUND`), and after that the pieces
    never stand still (`app/adrift.py`): the same slow waves go through all of them, light ones turn on.
    The floors, the names and the camera do not move with it. The pause button stops it; no clock runs
    while the building is closed.
    User: "when I hold the mouse and drag it doesn't rotate": two faults. While pieces hung in the air each
    frame started its successor twice, and each of those did too, so no mouse move got its turn; now one
    tick waits at a time (`mesh_viewer._tick_after`). And a press on a name took the mouse at once; it now
    counts as a click only when it is let go without a drag.
    User: "if a user clicks a piece, what does it show; they might grab pieces and move them out of the way,
    as Quicksilver does" (`app/picked_up.py`): a click takes that one piece out, not its whole floor. It
    stops drifting, comes along the line of sight (so it stays under the mouse), stands upright with its broad side to it, and the card tells
    of it alone; Esc or another click lets it float back. Shift and drag holds one piece too; let go on the
    move it glides on, heavy ones less far, and stays there. The effects supervisor of X-Men: Apocalypse:
    what Quicksilver moves "inherit his velocity but then they slow down very quickly".
    The CFG entry of a clicked piece was looked up without its turn; now with it (`Explosion.home_point`),
    and since 2026-12-25 without what its joints did (`clicked_place.hit`).
    Names come from the files only (user: "remove handwritten piece names and get real namings from the game
    data"). Gone: "ground", "yard", "bottom", "lower middle", "top", "roof" and "walls" told by shape, and
    "part of X" (`shape_names.py`, `roof_shape.py`). A piece is called after its own file or its CFG
    material; where those words say nothing, by the exact material name, or the texture's where a modelling
    program gave it (`part_titles.as_in_the_file`). Floors keep a number: the files do not name them.
    Measured on 130 random building CFGs each: 117 names 2,270 of 2,389 materials, 1800 119 of 254. The
    material names in the `.rdm` files add nothing (117 none, 1800 9 texture paths), nor does the mesh's
    own name: the walls of an 1800 building are one mesh with one material. So many of its pieces share
    one name, as in the files.
    NOT DONE: sound of the burst and the landing.
    The floors stand further from each other too (`exploded_layers.LIFT_SHARE`, `MOST_LIFT`).
  - The pieces are the package's own: each placed model, and in a model each group of triangles joined
    corner to corner. The files mark no floors; floors, ways and speeds are the viewer's choice.
  - Still attached before, own pieces now: small posts and grilles that a floor cut went through
    (`model_parts.add_part`, `flies`), large bits that overlap (`small_things.WOVEN`), bits of 0.5 to 1 % of
    the part (`LEAST`). Lights and flames go with the piece they are on.
  - Counted, groups that fly of all groups: 117 residence_tier04_02 463 of 478, residence_tier03_07_01
    140 of 152, theatre_01 1445 of 1506 (before the rule against confetti). Leaves of a plant stay one plant.
- 2026-12-25, SMALL THINGS ROUND THE BIG MOMENT OF A SHOW EFFECT (`small_feedback.py`; when, where and how large is the viewer's own, what is drawn is the open game's):
  - LAMPS flicker from 1.1 s before the first piece goes until 0.5 s after, each by itself, under three times a second and never dark.
  - THE DUST IS MADE ANEW, EACH GAME ITS OWN (user: "the dust effects need a bad polishing", "why are you using same effects for both games", "it feels unnatural"). What was wrong, measured: `construct_dust.cfg` of both games is a RING round a new building, so side by side it was a pattern of rings; the dense dots were the spot from which the game's churning dust comes; dust that lay with its middle on the ground was half cut off and thinned out there (soft particles), so it was only seen beyond the paving; each cloud had its own shade; 117 `impact_ground_big_01` is 36 clouds of smoke that fly out in a ring of radius 4.9 and fall 8.5 below the ground.
    Now: `dust_cloud.py` takes the game's filled churning cloud (117 `dust_production_01`, 1800 `fog_vehicle_track_dust_01_loop`) without its small particles; `billows.py` moves single clouds of it in five stages: out of the break, from under a hit, a wave round the foot, out of doors and windows, a haze over the ruin. How they shoot out, rise, grow and thin out, and in what time, is measured while loading in the open game's own effects (`billows.course`): the impact (117 `dust_construction_small_01`, 1800 the smoke of `impact_brick`) and the collapse (117 `smoke_collapsing_small_01`, 1800 `dust_building_crumble_01`). Sizes, numbers and density are the viewer's.
  - THE DUST FLOWS (user report: "everything on dust looks jerky"). The cause, measured: the course of a cloud was 32 moments joined by straight lines, with steps where particles of the measured effect are born or die: its speed changed by up to 87 % of its top speed from one picture to the next (160 a second). Now the moments are evened out, the way out is only ever braked, and a cubic B-spline joins them: 3 % at most (`billows.Course.at`, `_even`, `_braked`). A cloud comes in 0.3 s and goes in the last third of its time. Besides, soft clouds are drawn in a picture of half the width and height and laid over the scene by distance (`gl_thin_layer.py`, off-screen particles): with some 100 draws and 4,000 quads on school_of_rhetoric_01, full screen on the 4K screen, a picture takes 18.9 ms instead of 20.9; without any dust 18.3.
  - NO DUST BEFORE ANYTHING HITS (user report: "why dust comes up first before even something happening"). In every assembly the foundation comes up out of the ground first and arrives with a hit of hardness 0.5 (school_of_rhetoric_01: 1.1 s, 0.09 diagonals a second), and that raised the wave round a house that was not there yet. Now what comes from below raises only a little dust of its own and no wave (`floor_dust._follow`, RISEN), and the wave comes from under what stands by then (`_standing`).
  - DUST ON THE GROUND (user report: "dust only have middle and the top, not the ground"). When the slider shuts the house, each floor raises dust where it lands, but the lowest never moves. Now the house shakes dust out at its foot too (`_rolls`, SHUT), and what is raised high up sinks towards the ground (`Billow.sinks`).
  - WHAT REAL DUST DOES BESIDES, from photographs of collapses and from gravity currents: a cloud takes more and more room, sinks from a high head to a low bank, goes with the wind of the game's session, settles, and turns more slowly the larger it is. 117's is paler, for lime plaster (`dust_colour.PALER`), 1800's thinner, for bricks and timber (`floor_dust.THICK`); both the viewer's own.
  - LAMPS flicker by game: 1800's drop out shortly, the open flames of 117 duck for longer (`small_feedback.DIPS`, the viewer's own).
  - THE PICTURE SHAKES AS THE GAME DOES. Anno 117 has CameraShakeConfig assets: time and swings of its rock impact and of its tremor are read at run time (`camera_shakes_117.py`; that OscillationSpeed counts swings in a millisecond is INFERRED). Anno 1800 has no such tag in its config files (NOT PRESENT): its picture sinks once, softly (`thud.py`).
  - DEBRIS: 117's stones are heavy, turn slowly and do not jump; 1800's planks and bricks fly high, tumble and jump (`debris.FEELS`, the viewer's own).
  - From 0.6 of the hardest hit on 1800 also throws up the stones of `dust_explosion_stone.cfg`.
  - ONE COLOUR (user report: two colours of dust, in one spot only). Anno 117's construct dust is brown by its albedo ramp, the smoke of its impacts has no ramp and a grey picture; both were tinted as if the picture were brown, so the smoke came out white, in 1800 blue. `dust_colour.picture` takes the mean colour of the texture or the ramp, and all is tinted to look like the floors' dust. A piece's own colour counts a quarter, the whole building's the rest.
  - ON ALL SIDES (user report: one cloud on theatre_01, at the rear left). Floors land inside the walls, which hid their dust: nine landings, one cloud each, only one near an edge. Now a hit of at least half of the show's hardest one lets dust roll out along the whole foot of the walls (`floor_dust._roll`), and the size from which a floor raises several clouds along its edges is counted from the ground, not from the bottom of the foundation (theatre_01: 3.2 instead of 5.3).
  - FLAMES GO WITH THEIR POTS. On heavy_06 the flames of the fire pots stayed in the air as a level row when the pots tipped over: they hang on the joints of the pots, but the exploded view gave them to the piece that was nearest. Now what hangs on a joint, a flame or a lamp, goes with the part whose corners that joint moves (`joint_carriers.of`); all ten joints there move one pot each. Tests: `test_joint_carriers`.
  - THE PICTURE DOES NOT JUMP (user report: "it wasnt smooth at all"). `thud.Thud` put the picture at its full height, up to 27 pixels in 4K, in the very picture of the hit and trembled 11 times a second. It is a spring now: a hit gives it speed, not a place; it swings 3 to 5.5 times a second and settles. All flights were gone through in steps of 1/160 s for sudden changes of speed: in take-aparts nearly all lie on the way back, where the show ran backwards 3 to 4 times as fast, and time stopped within one picture after hard hits (`slow_motion.stop`).
  - NOTHING TRICKLES. Sand and rubble from the joints were tried (117 `sand_falling`, 1800 `excavator_rubble_falling`) and taken out: they pour like a waterfall and stood in the air after the building had gone.
  - DUST SINKS with the floor it lies on (`floor_dust.sunk`), so none hangs where a roof was.
  - NOBODY COMES TO LIE BEYOND THE GROUND (`pushed_people.held`): the way is cut 13 % of the ground's width before its edge, because many a ground fades away there.
  - Tests: tests/test_small_feedback.py, tests/test_pushed_people.py, tests/test_floor_dust.py.
- 2026-12-25, WHAT ELSE TAKES PART IN THE SHOW EFFECTS (built and tested, not yet seen in films; the viewer's own rules, not the games'):
  - WIND: a storm, a whirlwind and the black hole blow on plants, flags, cloth and smoke (`effect_wind.py`, through `weather.Session.gale`).
  - SOUNDS: the whole mix gets quieter by the share of the building that is gone (`viewer_sound.ViewerSound.hush`, `exploded_shows.there_of`).
  - SLOW MOTION: walkers, smoke and flags slow down with the pieces (`Shows._brake` moves the start of the animation clock by `flight.runs`). Constant sounds keep their speed.
  - LAMPS: a beam turns with its piece (`Explosion._turn_of`, `carried`); what lights the air uses the same records.
  - SHADOWS of what fades get thinner with it (`gl_viewer._SHADOW_FRAGMENT_SHADER`, a pattern of holes).
  - LAVA goes with the ground it lies on (`Explosion.ground_pose`).
  - SHAKE (user report: too much): only the hardest hit counts while pieces fly, a third as far, and it stands still in the stop of slow motion (`thud.py`). At most 28 to 10 pixels, rumble 9 to 3.
  - Tests: `test_effect_wind`, `test_viewer_sound`, `test_exploded_shows`, `test_floor_dust`, `test_lamp_shadows_117`.
- **DOOR LEAVES STAYED STANDING (2026-12-25)**: 117 `residence_tier03_01` and its heron variant have four sheets that reach 0.73 into the ground and 0.8 over it. They were given to the ground, so they stayed when the house went.
  - A small thing of the ground now goes with the wall beside it when it is a thin sheet that stands deep in the ground (`model_parts._Numbers.take_off_the_ground`; a rule of the viewer, for both games). Fences, lamps and plants stay.
  - Checked old against new on the same loaded models, 11 of 117 and 11 of 1800: only these eight sheets changed. Not looked at in the viewer yet.
  - Tests: `test_doors`.
- **EFFECTS THAT BREAK A BUILDING, AND EACH GAME ITS OWN WAY (2026-12-25)**
  - The pieces and their chunks hit each other now: position based dynamics on the graphics card (`rigid_bodies.py`, `collisions.py`), worked out at the start of an effect and read back as a film. Dust, sound and the shaking of the picture are at the real hits. A card without compute shaders keeps the old ways.
  - The way back is no longer the film backwards: each piece goes home softly, the lowest and heaviest first (`way_home.py`). A blow slows time down softly instead of stopping it.
  - A foundation stays in the ground, in assemblies too (`assembly._is_foundation`).
  - PROVEN (files), Anno 1800: properties.xml, FloorStackOwner, DestructionDelayPerFloor 100: a house comes down floor by floor. INFERRED: from the top down; the reader in the exe was not looked at. DestructionDurationPerFloor -75 is not used: its meaning is UNKNOWN. How debris is thrown comes from shared_destruction_object_01_death01.rdm (19 pieces).
  - PROVEN (files), Anno 117: no such number. How debris is thrown comes from collapsing_building_small_01.cfg and its two pictures (79 pieces, 54 frames): all go within 0.1 s. The rdm above lies in 117's folder too, byte for byte the same; it is not used there.
  - Both are read at run time (`manner_117.py`, `manner_1800.py`, asked through `manners.py`). VIEWER'S CHOICE, named so in the code: size and shape of the chunks, how easily they let go, rubbing, the swinging on a rope (1800), no hop and a slower beat (117).
  - No difference between the games: ConstructionEffectDuration 600 and DeconstructionEffectDuration 3000 are the default of both.
  - Not done: 117's flash that moves over a building when it is placed (assets.xml, ColorConfig, ConstructionEffect).
  - Tests: `test_manner`, `test_collisions`, `test_rigid_bodies`, `test_way_home`.
  - `loose_things.find` (lamps that swing, crates that fall) ran beside the first effect and halved the picture rate: it now looks only at what is near, waits while an effect plays and starts when the Show menu opens. First play of an assembly at 3840x2160: 18 and 19 ms a picture (1800 and 117 `residence_tier03_01`), as the second one.
  - Filmed: `residence_tier03_01` of both games (From the middle outwards, Blown up, Collapsing, Felled, closing with the slider) and, before the dust and the ways of each game were new, 117 `theatre_01`. Not filmed: the other effects, bullet time, shelling, lamps and cloth, the Coliseum.
  - Open: one stop of 210 to 260 ms at the first effect that takes a building apart.
- **DUST, RUBBLE, MARKS AND BANNERS OF THE EFFECTS (2026-12-25)**
  - JERKY DUST: the air waves of the blast pushed the dust out and drew it in again. Dust now gets one push and is then only braked (`billows.py`).
  - LIGHT: dust takes the sun, shades itself and the ground, and has soft edges at walls (`dust_shade.py`, `gl_dust_shade.py`).
  - A LID IN THE AIR: each cloud climbed as far as the game's small puff does, times its size. Clouds of the wave now stay at the ground (`billows.HUGS`). VIEWER'S CHOICE.
  - VIEW: dust between the camera and what breaks is thinner (`floor_dust._clear_view`). VIEWER'S CHOICE.
  - BLACK COMBS: `debris01`, `02` and `05` of Anno 117 are grids of charred beams. They fly as single beams now (`rubble_117.beams`), through `single_things.py`, which belongs to neither game.
  - RUBBLE of each game from its own files (`rubble_1800.py`, `rubble_117.py`); it stays until the way home. Dents, cracks and settled dust on the ground (`ground_marks.py`).
  - GUNS: smoke and fire of each game's own effect files (`gun_smoke.py`), for the guns of `shelling.py`.
  - BANNERS: stiff banners, which the game only ripples in the picture, swing in blasts and storms (`banner_flaps.py`). VIEWER'S CHOICE, not from the game.
  - No blue frame around what is under the mouse while an effect plays.
  - Tests: `test_dust_shade`, `test_dust_view`, `test_floor_dust`, `test_ground_marks`, `test_gun_smoke`, `test_banner_flaps`.

## Objects open from their front (2026-12-27)

Rust program, from version nine (`rust/app/src/front.rs`, `rust/files/src/facing.rs`). Before, every object opened from one fixed
angle (217 degrees in `camera.rs`), so many buildings showed their back or side.

- **Neither game calls anything a front.** What their files do say stands in `rust/files/src/facing.rs`.
- **What goes somewhere by itself** (ships, wagons, people, animals; `templates.xml` says which) goes along +x of its own space in both
  games: it is seen from its long side and before its bow. Seen in pictures of 7 of them in each game; for the others INFERRED.
- **Anno 1800:** the computer player lets the main building of a zoo, a museum and a garden look at the middle of the city
  (`0x141b90ce0`) and turns it further by `BuildingRotationOffset` of the building (read at `0x14225fb50`). So a building without an
  entry looks to -x: it is seen from before the two sides at -x that the sun shines on.
  **WRONG for all other buildings (user, 2026-12-27, v0.0.9: `heavy_06` opened from its back).** The rule is proven only for those
  three; that every building without an entry looks to -x was INFERRED by us. The exe of Anno 1800 asks a building for the same
  marks as Anno 117: `feedback_door` (`0x141875d40`, text at `0x14519a2e0`) and `transporter_spawn` (`0x1410fd4c0`); heavy_06 has
  three doors and one cart mark. From v0.0.10 its buildings go the way of Anno 117 below (written, not built yet).
- **Anno 117:** the same list exists and is empty (`0x14294fe50`, `0x143eed39e`); its buildings look to all sides. Who comes out of a
  building does so at any of its marks `feedback_door` (`0x143d52593`). The view that shows the most wins, and the side that most doors
  look to and where the carts go out counts a little. VIEWER'S CHOICE: the weights are ours.
- The journal says each time "it is seen from N degrees" and why.
- Proof: the real code over objects whose front was named by eye from pictures of four corners: Anno 117 46 of 52 right (before 31),
  Anno 1800 54 of 59 (`the_fronts_of_a_list` says it anew). The count of Anno 1800 does not stand: it was judged by eye and
  heavy_06 was among the wrong ones; it is counted anew with the new rule.
- The Python rule (`app/front_side.py`) is replaced by this; `rust/effects/src/front_side.rs` is gone.

## Full screen: the screen went black at every switch (2026-12-27, v0.0.13)

- User, 16:32: "why when im switching from full screen to window and from window to full its go into black screen?"
- Cause, INFERRED (no driver code was read): in full screen the window is a popup without a frame of exactly the monitor's rectangle
  (`fills_screen`, `rust/app/src/desk/mod.rs`), and the picture, an OpenGL child window, covered all of it. A graphics driver takes an
  OpenGL window that covers a screen exactly as exclusive full screen: it takes the screen away from Windows and gives it back at each
  change (into full screen, out of it, the bar that comes and goes), and the screen is black for that moment. It fits what the renderer
  chat measured before the mend: in full screen 36 of 62 pictures came unevenly (the longest after 751 ms), maximized 1 of 263.
- Mend: in full screen the picture leaves the lowest row of dots of the screen free (`FREE_ROWS` and `picture_of` in
  `rust/app/src/desk/rests.rs`, one line in `lay_out` of `desk/mod.rs`). It is the window's own doing, no rule of a game. Test
  `the_picture_never_covers_the_whole_screen`.
- NOT SEEN on a screen yet: a window on no screen cannot show it; the user tries it with F11. Not measured: the three choices of V-sync
  in full screen with the free row (the renderer chat measures with and without it).

## Blender from the Rust program (F14, 2026-12-28)

- **Where it looks.** The add-on is `tools/blender-addons/io_annocfg`, the scripts are `tools/blender-scripts`. The program looks for the
  two folders in its own folder and in every folder above it. Who copies only `tools/bin` elsewhere loses Blender; with the two folders in
  a folder `tools` beside the program it works again.
- **Mended:** it said "the scripts for Blender are missing". Now the message says which folders to copy, into which folder, and where they
  were looked for (`beside` in `rust/app/src/blender.rs`). Setting up the add-on asks only for the add-on, the check and the still picture
  for both. Test `what_is_missing_for_blender_is_told_with_its_places`.
- **Proof, by v0.0.15 as installed with Blender 5.3.1, no window of ours on a screen, settings of its own for Blender:**

| what | Theatre (117, `theatre_01.cfg`) | Heavy Weapons Factory (1800, `heavy_06.cfg`) |
|---|---|---|
| "Check the object in Blender": opened, saved, opened again, exported | 118 of 118 parts, 126.1 s | 63 of 63 parts, 26.0 s |
| what Blender itself counts | 1,417 objects, 166,393 surfaces, 142 of 142 pictures | 199 objects, 45,014 surfaces, 11 of 11 pictures |
| the saved file | 213 materials, 527.1 MiB | 24 materials, 196.8 MiB |
| "Still picture (Blender)" | 2560 x 1440, looked at: walls, roofs, people, trees | 2560 x 1440, looked at: walls, chimneys, crane, guns |
| Launch Blender | started, answers, add-on set up | not tried apart |

- What is not in the file is listed by the program itself (effects of particles, ways that people walk, the movement of crowds, and more).
- The user's own Blender folder has the same files, sizes and times as before the runs.
- NOT checked: the add-on's own panels in the open Blender by hand; other versions of Blender than 5.3; a computer without Blender.

## "Export GLB" against the Python program (F22, 2026-12-28)

Ten objects of each game written by both programs, without a window, and compared part by part: triangles, box and area of each surface where it stands in the first pose of its bones,
its material with the size of each picture, tracks, names. A row counts surfaces (a mesh has one for each material).

| object | surfaces, Python | ours | the same in both | materials, Python / ours | pictures, Python / ours | movement, ours (Python: none) | MB, Python / ours |
|---|---|---|---|---|---|---|---|
| 1800 `heavy_06` | 63 | 63 | 63 | 31 / 24 | 34 / 28 | 600 joints and parts, 29.7 s | 359 / 206 |
| 1800 `heavy_02` | 44 | 43 | 42 | 30 / 22 | 37 / 25 | 130 joints and parts, 40.8 s | 163 / 100 |
| 1800 `strongman` | 17 | 18 | 12 | 15 / 16 | 37 / 30 | 243 joints and parts, 12.0 s | 106 / 62 |
| 1800 `harbor_14_01` | 121 | 208 | 120 | 30 / 31 | 61 / 62 | 363 joints and parts, 76.3 s | 198 / 121 |
| 1800 `stage_theatre` | 83 | 75 | 43 | 67 / 43 | 85 / 72 | 610 joints and parts, 295.7 s | 289 / 133 |
| 1800 `airship_agile_small` | 3 | 3 | 3 | 3 / 3 | 17 / 9 | 12 joints and parts, 10.0 s | 47 / 21 |
| 1800 `flak_cannon_tower_platform_moderate` | 16 | 61 | 16 | 14 / 18 | 25 / 39 | 102 joints and parts, 9.6 s | 127 / 73 |
| 1800 `residence_colony_01_tier01_normal_m_02` | 2 | 2 | 2 | 2 / 2 | 2 / 2 | 32 joints and parts, 1.5 s | 0.4 / 0.3 |
| 1800 `residence_tier02_01` | 2 | 2 | 2 | 2 / 2 | 12 / 7 | none | 105 / 46 |
| 1800 `battle_cruiser_2070_01` | 6 | 9 | 6 | 5 / 6 | 15 / 13 | 21 joints and parts, 1.7 s | 162 / 85 |
| 117 `harbor_repair_crane` | 63 | 59 | 51 | 34 / 29 | 86 / 63 | 431 joints and parts, 50.3 s | 246 / 116 |
| 117 `coliseum_naumachia` | 4637 | 20336 | 1994 | 633 / 443 | 687 / 614 | 28,839 joints and parts, 166.6 s | 2,135 / 1,066 |
| 117 `onager` | 25 | 25 | 25 | 15 / 12 | 42 / 30 | 145 joints and parts, 5.7 s | 66 / 33 |
| 117 `scorpion_large_01` | 14 | 14 | 14 | 8 / 9 | 35 / 23 | 82 joints and parts, 4.3 s | 11 / 6 |
| 117 `volcano_main_performance_01` | 5 | 5 | 5 | 3 / 3 | 13 / 9 | none | 390 / 208 |
| 117 `quadriga_front_01` | 17 | 25 | 17 | 13 / 18 | 21 / 29 | 260 joints and parts, 13.2 s | 33 / 19 |
| 117 `marsh_drainage_pump` | 91 | 94 | 81 | 59 / 59 | 179 / 121 | 200 joints and parts, 20.9 s | 512 / 239 |
| 117 `voada_ship_03` | 10 | 9 | 9 | 10 / 8 | 43 / 24 | 61 joints and parts, 3.8 s | 208 / 96 |
| 117 `theatre_01` | 438 | 1483 | 214 | 240 / 213 | 385 / 361 | 2,336 joints and parts, 16.6 s | 1,092 / 553 |
| 117 `tavern_01` | 380 | 406 | 136 | 262 / 192 | 415 / 357 | 2,772 joints and parts, 28.4 s | 935 / 472 |

**Nothing that stands still is lost.** Every model that is not drawn by lot is in both files, as often and at the same place (furthest 0.002, areas alike). What is only in one of them:

| what | in | why |
|---|---|---|
| people, animals and what they carry | both, others | drawn by lot at each start, in Python too: the theatre stage of Anno 1800 has 19 to 30 people from one start to the next. Ours takes the same lot for the same object, so a file made again is the same |
| crowds (theatre 291, naumachia 4,161 figures) | ours | Python leaves the figures out that Anno 117 draws in one go |
| flags of war, the quay under a harbour building, turrets, the second half of a chariot | ours | F18 and F20: the game mounts them |
| the hole that a building cuts into ground or water | Python, as a surface with alpha 0 | nothing of it is ever seen; ours says it under "Not in the file" |
| 19 pictures of glow | Python | each is black in every pixel |
| a spoon in the hand of 4 priests (theatre) | Python | their script shows it for a thousandth of a second |
| small kettles of `heavy_02`: 760 triangles for 1,824 | other | the .cfg names the model without a level: the game takes `_lod1` and never `_lod0` (`rust/files/src/game.rs`) |
| a bush of the naumachia, 5 cm lower | other | ours is right: it goes down to the ground by its own height, 0.149. Python lowers it inside its own matrix, which is scaled by 0.64, and so by 0.095 only |

What ours says more, or in another way:
- the movement of the first sequence, lamps (`KHR_lights_punctual`), the strength of what glows (`KHR_materials_emissive_strength`);
- the names of the nodes and materials as the game's files have them; Python calls them "armature" and "anno_default";
- roughness, metal and shade in one picture for each material that has a normal picture, where Python writes one number for the material;
- a colour brighter than 1 is in the picture, because glTF allows no factor above 1 (Python writes 1.2 to 3.5, which is not valid);
- which materials show both sides: as the game draws them. Python has flat pictures on the ground on both sides, and flags, sails and cloth on one;
- each picture once: together 3.7 GB for Python's 7.2.

**Mended:** an object with such a hole was told as "39 of 40 parts", with a warning in the window and code 1 for `--ask glb`, although nothing had failed: 5 of these 20 objects. It counts no more.
All 20 written again after that: code 0, every file the same in every byte.

NOT compared: the colours in the pictures one by one, normals and places on the pictures, how another program shows the files.

## Finding the games on another computer (F27, 2026-12-28)

`rust/app/src/installs.rs`. The start page, the menu of games, `--list-installs` and `--ask ... 1800` all take their games from
`installs::all()`. A folder is a game when `maindata` in it holds the index of that game (`which`: `file_h.db` Anno 117,
`file.db` Anno 1800); its name does not matter. What is looked at, in this order:

| Place | Before | Now |
|---|---|---|
| `ANNO117_DIR`, `ANNO117_PATH`, `ANNO1800_DIR` | yes, each for its game | the same |
| Steam: its folder in the registry and the usual one, all libraries in `libraryfolders.vdf` | yes; a list with one letter that is not UTF-8 was dropped whole | read also then |
| Ubisoft Connect: the folder of each game in `Ubisoft\Launcher\Installs` and the usual one | yes | also `games` beside the launcher, when the launcher itself was installed elsewhere |
| Epic: `InstallLocation` in its manifests | yes, by looking for the word; letters written as `\u00fc` stayed so | read as JSON, also in two bytes a letter |
| The key of each game: `Ubisoft\Anno 1800` and `Ubisoft\Anno 117 - Pax Romana`, `installdir` | no | yes, each only where the folder is that game |
| "Installed apps" of Windows, for everybody and for the user: programs with "Anno" in the name | no | yes |
| All built-in disks: the top folder, `Games`, `SteamLibrary` and other usual folders | no | only when nothing before names a game |

The names of the games' own keys come from the scripts in the folders of the games (`anno1800_install_script.vdf`,
`anno8_install_script.vdf`); on this computer both are under `SOFTWARE\WOW6432Node`.

A folder that somebody chooses need not be exact: `installs::near` takes the folder above the game, `maindata`'s neighbour `Bin`
or anything in it. With two games below the chosen folder it takes none.

Proof: tests with made-up computers in a temp folder (a library on another disk with a letter that is not English, a manifest in
two bytes a letter, games that no launcher names, a folder near the game); on this computer the same two games as before.
NOT TRIED: this computer has Steam only and one library, so Ubisoft Connect, Epic and a second disk were never seen for real.
A game on a network disk or a USB disk that Windows calls removable is not looked for; it can be chosen.

## Find by the name on the screen (F29, 2026-12-28)

`--ask find` and "Find an asset" of the page Tools looked only into the names of files, so "World's Fair" found nothing; the search
of the list looks into the names in the game's language. Now both answers come: first the objects by the search of the list
(`Shelf::called`), with their group, GUIDs and `.cfg` files, then the files. With a choice of files (`--type` and so on) only
files are told, as before. A search that finds neither ends with 1, as before.

By it: the World's Fair of Anno 1800 is `data/graphics/buildings/public/monument_01/monument_01_04/monument_01_04.cfg`, its shows
are in `monument_01_05`. The skyscrapers are `data/dlc09/graphics/buildings/residence/residence_tier04_*` (engineers, 3 levels) and
`residence_tier05_*` (investors, 5 levels): all levels name the same `..._01.cfg`, which the viewer opens with the most floors.
The Skyline Tower is `data/dlc09/graphics/buildings/public/monument_05/monument_05_04.cfg`.

## Archives of Anno 2070 (F45, 2026-12-28)

`rust/files/src/archive.rs` reads both versions of the archives: V2.2 (Anno 1800, Anno 117) and V2.0 (Anno 2070). The two differ in the bytes of a number, of a block's
header and of a file's entry (`Shape`), and in V2.0 lists and files can be encrypted (`decrypt`). The numbers are those of `app/anno_rda_extract.py`; no game says them.

- CHECKED: 28 archives of V2.0 that a script built (all kinds of blocks and their mixtures, empty files, odd sizes, names with an umlaut): all 591 files and deletions as the
  Python program reads them, with place, sizes, time and bytes; 3 damaged ones are refused by both (test `an_old_archive_is_read_as_python_reads_it`).
- CHECKED: Anno 1800 (38 archives) and Anno 117 (44): `--ask check` says the same, letter for letter, as the program before.
- NOT CHECKED with archives of the game itself: Anno 2070 is not on this computer; the Python program was never checked with them either.
- NOT DONE: the program does not open the folder of Anno 2070 yet. What it asks of a game (`Which`) knows two games.
- NOT THE SAME: of a file that one archive both has and deletes Python keeps nothing, ours keeps the file, as proven for the other two games. What Anno 2070 does is not known.
