# Anno Asset Browser: agent principles

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [2.1 Game data is the source of truth](#21-game-data-is-the-source-of-truth)
- [2.2 A working feature is not proof](#22-a-working-feature-is-not-proof)
- [2.3 Fix the shared cause, not one example](#23-fix-the-shared-cause-not-one-example)
- [2.4 Keep the original game information](#24-keep-the-original-game-information)
- [2.5 Accuracy before visual approximation](#25-accuracy-before-visual-approximation)
- [2.6 Readers, not hand-written tables (the hard rule)](#26-readers-not-hand-written-tables-the-hard-rule)
- [2.7 Read from the archives; extract only for Blender or the user](#27-read-from-the-archives-extract-only-for-blender-or-the-user)
- [4.1 Keep the original load order](#41-keep-the-original-load-order)
- [4.2 Two separate workflows](#42-two-separate-workflows)
- [4.3 Archive access](#43-archive-access)
<!-- contents: end -->

Project-wide rules for any agent that investigates, changes, tests or documents this project. They apply to features, bug fixes, refactoring, rendering, data parsing, performance work and reverse engineering. Section 0 holds the working rules specific to this folder. Sections 1 to 25 are the general principles, drafted with ChatGPT from a summary of the project and adjusted to match it.

**Project:** unofficial Anno Asset Browser (not affiliated with Ubisoft).
**Games:** Anno 1800 and Anno 117: Pax Romana; Anno 2070 for archive extraction only.
**Technology:** Python 3.10+, Tkinter, OpenGL, GLB/glTF, Blender integration.

---

# 0. WORKING RULES FOR THIS FOLDER

- **The app runs live.** The user runs the app from this work folder while agents edit it. Every saved file must stay importable and runnable; never leave a half-finished edit on disk between tool calls.
- **Git.** Do not commit, stash, reset or switch branches unless the user asks. Several sessions often share this folder: touch only the files your task needs, and re-read a file before editing it.
- **Logging.** Log through the project's `_dbg` / `debug_tools` logger, which writes `logs/debug.log` with a trace ID per package build. Do not use ad-hoc prints.
- **Tests.** Put new tests in `tests/`. The full suite (`python -m unittest discover -s tests`) must pass before a task is reported done.
- **Docs.** Record fixes and open issues in the matching topic file of `docs/shared/fixes/` (LF line endings); `docs/README.md` says which file holds what. Record numbers measured from game files in `docs/shared/engine/game-data-scan.md` (CRLF line endings). Keep each file's line endings.
- **Clean code.** After the tests pass, apply `docs/shared/rules/PYTHON_AGENT_CLEAN_CODE_STANDARD.md` to the code you changed.
- **Where engine evidence lives.** Check these before guessing engine behaviour:
  - The engine maps of both games: `docs/anno1800/engine` and `docs/anno117/engine` (brought here from IslandEditor-Old on 2026-12-25; add findings here, not there).
  - The anno-editor project in Rust: only a fresh clone of it, never the copy on the Desktop, which the user has changed. Learn from it, copy no code.
  - The reverse-engineering notes in the user's `Downloads/docs/docs` folder.
  - The exes `tools/Anno1800.exe` and `tools/Anno117.exe` in Binary Ninja, with the databases made from them beside them; never the older copies in other folders (AGENTS.md, section 7). If the Binary Ninja server is down, read the functions the docs name.
  - The game's own shader source under `data/shaders` in the archives.
- **Reports.** Name the user report a fix answers, and quote the game file and values behind it (for example: Clipper flags need condition 64; its death sequence 1005 raises 69632).

---

# 1. UNDERSTAND THE ACTUAL PROJECT

This application is not just an RDA extractor and not just a 3D model viewer. It is a system for understanding how Anno assets are stored, connected, assembled, animated and rendered.

Its responsibilities:

1. Read the games' original archive databases.
2. Resolve the correct archive load order.
3. Read individual assets directly from archives.
4. Parse game asset formats.
5. Resolve relationships and dependencies.
6. Reconstruct complete game objects.
7. Reproduce game-specific transforms and animation behaviour.
8. Reproduce materials, lighting and particle effects.
9. Export selected assets and dependency bundles.
10. Provide an interactive 3D inspection environment.
11. Support a Blender round trip.
12. Diagnose missing, unsupported, malformed or misread data.

**The objective is to reproduce the behaviour the game data represents as faithfully as possible.** Do not reduce the application to a simple file converter.

# 2. FUNDAMENTAL PRINCIPLES

## 2.1 Game data is the source of truth

Never invent game data, missing fields, transforms, material settings, animation rules, dependencies or rendering parameters. Use the actual files and structures from the installed game and its archives. When something cannot be verified, label it unknown or inferred. Every important behaviour needs an evidence trail.

## 2.2 A working feature is not proof

- A feature working in the viewer does not prove it works like the game.
- A model that looks right does not prove its transforms are right.
- A shader with a similar look does not prove its formulas are right.
- A valid GLB does not prove the export holds every dependency.

Verify the behaviour underneath, not just the final picture.

## 2.3 Fix the shared cause, not one example

Do not fix one visible example and leave the shared behaviour behind it broken. When a problem appears, find out:

- Which format holds the information?
- Which parser reads it?
- Which resolver interprets it?
- Which component consumes it?
- Which rendering or export stage uses it?
- Which other asset types depend on the same behaviour?
- Does the same issue exist in both games?

Fix the responsible shared behaviour when the evidence supports it.

## 2.4 Keep the original game information

The original game data stays authoritative. Do not discard fields just because the application does not understand them yet. Do not quietly normalise unknown information into guessed defaults. Where the application rewrites or round-trips data, keep what it cannot interpret whenever the format and the operation allow.

## 2.5 Accuracy before visual approximation

Correct parsing, dependency resolution, transforms, animation, materials and rendering come before visual shortcuts. Label any approximation as one. Never claim 1:1 game parity without evidence.

## 2.6 Readers, not hand-written tables (the hard rule)

The browser must get its game knowledge from the game's own files, through a reader in `app/`, the same way for every asset. A table typed into the code works for the examples it was written from and is wrong everywhere else.

- **What counts as hand-written.** Any template, property, shader or sequence name list; any default, speed, timing, colour, scale, threshold or fallback number; any word list that sorts assets by their file names. A comment like INFERRED does not make it acceptable.
- **Where the value comes from instead.**
  - Asset rules: `assets.xml`, `properties.xml` (DefaultValues), `templates.xml` (the properties a template has), read through the browser's cached readers (`_asset_xml_text`, the asset GUID index, game identity). Decide by what the data says an asset IS (its template's properties, its values), never by its template or file name.
  - Model, material and animation values: the CFG, PRP, IFO and FC beside the asset.
  - Shader defaults and switches: the shipped shader sources (`#define`, material defaults).
  - 117 names and ids: the shipped Lua tables.
- **Values that exist only in the exe.** Decode them in Binary Ninja and cite the address and the instruction on the line that uses them (`# PROVEN: 0x14402c010 ...`). 1800 and 117 are decoded separately; an 1800 address never stands for 117.
- **Missing values are reported, not invented.** When the reader finds nothing, log it with `_dbg`, show it in the Debug report, and use the engine's own fallback only when that fallback is decoded. Otherwise show the asset as it is (for example no sea, no motion), never a plausible number.
- **Every rule is checked against all shipped files of both games.** Run a sweep over the archives and write the agreement count in the code comment and in the topic file of `docs/shared/fixes/` ("32/32 quay ornaments"). A rule that fits one screenshot is not a rule.
- **Stand-ins still in the code are listed.** `docs/shared/engine/hand-written-values.md` keeps the list of every remaining hand-written value with its file and line, until a reader replaces it.

## 2.7 Read from the archives; extract only for Blender or the user

The browser reads every game file straight from the `.rda` archives into memory. Nothing is written to disk to view, inspect, debug or sweep an asset.

- **Disk writes are allowed only** when the user asks (the Extract tab, Export GLB, Extract Bundle) or for Blender (Blender 3D, Blender project), and then only to the folder the user chose or the Blender hand-off folder.
- **Viewing converts in memory.** Part GLBs come from `rdm_mesh` + `rdm_glb` and textures from Pillow / `dds_packed`; neither `rdm4` nor `texconv` runs to view an asset. A step that would need files on disk is a known gap: it uses a temporary folder that is deleted before the step returns, and the gap is listed in `docs/shared/fixes/assets-and-packages.md` until an in-memory reader replaces it.
- **Agents never extract to check something.** Scripts read through the browser (`_read_entry`, `_read_bytes`, `_asset_xml_text`). A script that builds packages deletes each build folder right after the check (`tempfile.TemporaryDirectory`), and leaves nothing in `%TEMP%`.
# 3. GAME SEPARATION

Anno 1800 and Anno 117 must each be understood on their own terms. Matching file extensions do not mean matching internal formats or behaviour.

For every relevant system, establish:

- What is shared?
- What is different?
- What is confirmed identical?
- What needs a separate implementation?
- What is still unknown?

Keep game-specific parsing, archive behaviour, configuration rules and rendering differences apart. Shared code is fine where common behaviour has been shown. Do not force both games through one interpretation just to cut duplicated code.

Anno 2070 is in scope for archive extraction only. Do not claim asset-browser or viewer support for it without implementing and verifying it separately.

# 4. ARCHIVE AND DATA ACCESS

## 4.1 Keep the original load order

The archive database decides how archives merge:

- Anno 1800: `maindata\file.db`.
- Anno 117: `maindata\file_h.db` and its archive list.

Never replace the game's order with alphabetical sorting or guesses from archive file names. A later archive entry overwrites an earlier one, and tombstones remove files that patches deleted. The resulting asset set must match the final game state.

## 4.2 Two separate workflows

**CLI extractor:**

- Supports full extraction, dry runs and verification.
- Reports archive order and extraction results.
- Never writes into the game install.
- Respects overwrite and tombstone rules.

**GUI browser:**

- Reads archives directly; no full extraction is needed.
- Browses and searches assets from the archive index.
- Extracts only the selected asset, or the dependency bundle the user asked for, when exporting.
- Avoids needless disk use and processing.

Do not turn ordinary GUI browsing into a full extraction.

## 4.3 Archive access

Cover: indexing, file lookup, duplicate entries, archive precedence, tombstones, missing archives, decompression, size checks, read failures, and corrupt or incomplete entries.

A file that cannot be read must not just disappear. The user should be able to see why an asset was unavailable.

# 5. ASSET FORMATS

Treat each format as a structured source of information.

| Format | Main responsibility |
|---|---|
| CFG | Object definitions, components, transforms, sequences and relationships |
| RDM | Geometry, mesh data, skeletons and animation |
| DDS | Textures |
| PRP | Props and their data |
| RDP | Baked particle effects |
| Other game config files | Configuration and runtime asset information |

Reading a file header is not the same as understanding the format. Investigate: header and version, record boundaries, field types, nested structures, references and identifiers, optional fields, unknown fields, alignment and size limits, compression, and links to other assets.

When a parser meets an unknown structure, record it; do not quietly skip important information. Keep parsing separate from interpretation and rendering.

# 6. DEPENDENCY RESOLUTION

Dependency resolution is one of the most important parts of the app. A CFG object is often not a complete object by itself: it can reference many other assets, and the resolver must follow the real relationships between them.

Cover: direct, indirect and recursive dependencies; shared resources; missing, duplicate and circular references; conditional dependencies; optional components; and game-specific behaviour. One level of dependencies is never assumed to be enough.

A ship, for example, can need its hull, masts, sails, flags, lamps, effects, materials, textures and animation resources. The package builder must assemble the object from the relationships and transforms in its game data.

**Complete Package** means the selected object and every component needed to represent it. It does not mean every file in the game.

- Every included component has a known source and a reason to be there.
- When a dependency is missing, report exactly which one could not be resolved.
- Never silently swap a missing dependency for an unrelated asset.

# 7. CFG INTERPRETATION AND TRANSFORM RULES

CFG interpretation must reproduce what the game data says. The known transform families:

- **ORIENTATION_TRANSFORM:** placement and orientation, including stacked transforms (they compose outer-first). Each step runs only while its Conditions gate passes.
- **BONELINK_TRANSFORM:** hangs a component on a joint of another model, under the same gate. It overwrites the position and rotation of the steps before it.
- **ANIMATION_TRANSFORM:** moving parts (turning or bobbing). It advances only while its Conditions gate passes: Conditions 0, or a bit shared with the object's state (engine gate `sub_141cca420`, PROVEN); otherwise it keeps the angle it reached.
- **VISIBILITY_TRANSFORM:** shows or hides a component under particular condition bits or sequences.
- **COLOR_TRANSFORM:** colour changes and fades that follow the sequence.
- **DAMAGE_TRANSFORM:** damage-dependent components and effects (smoke, fire, lights). The viewer shows objects undamaged, at damage 0.

Do not reduce these rules to static offsets or permanent visibility flags. Take into account: parent-child relationships, the transform hierarchy, stacked transforms, bone references, object state, condition masks, sequence timing, visibility, animation state and damage state.

If an interpretation is simplified, document what it leaves out.

# 8. COMPLETE OBJECT ASSEMBLY

The package builder reconstructs objects from their real component relationships. Assembly keeps:

- component identity, hierarchy, placement, orientation and scale
- parent references and bone attachments
- material assignments and animation references
- visibility conditions and damage-dependent parts
- effects and scene markers

Never hardcode positions for individual examples when the CFG supplies the placement. Never nudge components by hand to make a screenshot look right. If a model is assembled wrongly, investigate the source data and the transform chain.

# 9. ANIMATION

Animation is not just playing an RDM animation file: the app must understand how RDM clips relate to CFG sequences.

Cover: skeleton and bone hierarchy, bone references, animation tracks, keyframes, frame timing, clip length, looping, sequence choice, conditional activation, component animation, death and destruction states, and object-specific behaviour.

The CFG sequence decides how an object uses its animation resources (idle, work, death, destruction and so on).

**Game default.** The "Game default" option currently picks:

1. a looped work sequence that moves an animated model;
2. otherwise an idle sequence;
3. otherwise the first looped sequence;
4. with no such sequence, the first animated model plays its first clip.

This follows anno-editor's `default_plays` (INFERRED: from the Rust port, not yet proven from the executable). Do not invent other default rules without evidence.

Animation must stay consistent with the component transforms and visibility rules.

# 10. MATERIALS AND TEXTURES

Rebuild materials from the real shader and asset data. Known shader families include `model_pbr`, cloth, decal and other game-specific types.

Keep: diffuse, normal, metalness, roughness, glow and emissive, dye masks, alpha cutout, alpha blending, texture channels, UVs, shader parameters and material-specific behaviour.

- Not every DDS texture is a plain colour texture.
- Do not assign textures by file name when the material names its textures.
- Alpha cutout and alpha blending are not interchangeable.
- Use the game's shader formulas and parameters wherever they are available.
- If the viewer cannot reproduce a shader feature yet, document the gap.

# 11. LIGHTING AND RENDERING

The viewer should match the game's look as closely as the evidence allows. Relevant systems: sun and ambient light, shadows, HDR, material response, tone mapping, exposure, alpha, face orientation, back faces, wireframe, outlines, LOD choice, and scene lights and markers.

Do not tweak lighting to hide problems in materials or geometry. Keep these stages distinguishable:

1. asset data
2. material interpretation
3. lighting
4. camera
5. render state
6. post-processing
7. final display

When something looks wrong, find which stage caused it. Visual comparisons use reproducible settings and comparable scenes, and a similar picture is still not proof of mathematical equivalence.

# 12. PARTICLE EFFECTS

Anno 1800 `.rdp` effects are structured game effects, not generic particle presets. The viewer plays baked effects such as smoke, fire, steam, sparks and water splashes.

Relevant behaviour: timing, flipbooks, colours, alpha and additive blending, lighting, the shader formulas, self-occlusion, and GPU playback.

Never replace the effect data with arbitrary particle values. When a particle looks wrong, check its data, coordinate transforms, timing, textures, shader maths and blend state one at a time. An effect that loads but renders wrongly is not done.

# 13. SCENE LIGHTS AND MARKERS

CFG lights and scene markers are part of the object. Do not drop them just because they are not ordinary mesh geometry.

Cover their positions, orientations, types, colours, ranges, conditions, parents, and any animation or sequence they depend on. Keep each one tied to the right object and component.

# 14. BLENDER AND EXPORT

Exports must represent the selected asset correctly. Workflows: GLB/glTF export, Extract Bundle, and the Blender round trip.

Keep geometry, transforms, hierarchy, materials, textures, skeletons, animation and, where supported, component relationships.

- Do not claim a full round trip where the export format or Blender cannot keep a game-specific feature; name the unsupported features and conversion limits.
- The external rdm4 converter is part of the Blender and Export workflows; the viewer uses `rdm_glb`, which lays out the GLB as rdm4 does (measured equal on both games, `docs/shared/fixes/assets-and-packages.md`). Do not change either casually: first understand its responsibilities, inputs, outputs, limits and integration.
- Check the converted output instead of assuming that a successful converter run means a correct conversion.

# 15. PERFORMANCE AND RESOURCES

Performance work must keep results correct.

Observed baselines, measured on the development machine for specific packages (not targets or guarantees):

- Parallel package builds.
- A content-addressed part cache with shared images stored once.
- Reused texture conversions.
- Reopening a large package: about 5–7 s cold down to 1–2 s with the cache warm.
- About 6 ms per frame on heavy packages.

**Caching.** A cached result must match the inputs that produced it: source data, conversion settings and converter version. Watch for stale entries and shared resources, and never serve a cached output after its source or settings changed. Avoid redundant conversions and duplicate texture storage.

**Parallelism** must not bring race conditions, corrupted cache entries, duplicate resources, runaway memory use, unhandled worker failures or packages that differ between runs. Bound the work where it makes sense. Measure before and after an optimisation. Never drop correctness checks to gain speed.

**GPU and memory.** Watch resource creation, reuse, updates and disposal. Avoid needless texture uploads, duplicate buffers, repeated conversions and leaks. A package that loads but keeps consuming more memory is not healthy.

# 16. DEBUGGING AND OBSERVABILITY

Debugging must explain what happened, not just that something failed. Every package build has a trace ID that follows it through the pipeline.

The logs should answer:

- Which archive and file were used, was the file found, and which archive supplied the final version?
- Did it decompress, which parser read it, and did parsing finish?
- Which dependencies were found, resolved or missing?
- Which components were included, and which transforms were applied?
- Which materials, textures, animations and effects were chosen?
- Was a resource served from cache?
- Was anything skipped, why, and where did a failure happen?

Keep these outcomes distinct:

- not requested
- not present
- not indexed
- not readable
- unsupported format
- parse failure
- dependency missing
- invalid reference
- condition not met
- deliberately excluded
- conversion failed
- rendering failed
- cache failure

Never collapse them into "asset not found". Errors carry enough context to reproduce and investigate the problem. Do not swallow exceptions silently.

# 17. TESTING AND AUDITS

The roughly 1,000 unit tests and the data-audit scripts are project assets. Never weaken, delete or bypass a test to make a change pass.

Before changing behaviour:

1. Understand the existing implementation.
2. Find the existing tests.
3. Identify the affected formats and systems.
4. Work out what could regress.
5. Make the smallest suitable change.
6. Add tests for the corrected behaviour.
7. Run the relevant tests.
8. Run the wider suite when shared behaviour changed.

**Full-data audits.** Use `tools/dev/anno_research.exe` (`sweep`, `apart`, `crosscheck`, `lacks`) to check behaviour against the whole game. One hand-picked object passing does not prove the implementation works across the game.

Test both typical and unusual cases:

- missing optional fields and empty records
- nested transforms
- multiple and shared dependencies
- unusual animation sequences
- conditional visibility and damage states
- missing textures and different shader types
- particle effects
- invalid or incomplete data

Never fabricate results. Report exactly which tests ran and which did not.

# 18. CODE QUALITY AND ARCHITECTURE

Understand the existing architecture before making structural changes. Main modules in `app/`:

- `anno_rda_extract.py`: archive reading and extraction.
- `anno_asset_browser.py`, `anno_rda_gui.py`: the GUI.
- `package_glb.py`, `cfg_text.py`, `prop_assets.py`, `prp_fields.py`: CFG and prop parsing, and package assembly.
- `glb_materials.py`, `rdm_skin.py`, `rdm_animation.py`, `glb_animation.py`: materials, skinning and animation.
- `gl_viewer.py`, `mesh_viewer.py`, `gl_hdr.py`, `game_lighting.py`: rendering.
- `particle_rdp.py`, `particle_playback.py`, `gl_particles.py`, `particle_assets.py`, `scene_markers.py`: particle effects, lights and markers.
- `cloth.py`, `cloth_1800.py`, `cloth_117.py`, `cloth_colliders.py`, `cloth_sharing_117.py`, `sail_steps_117.py`, `cloth_ropes.py`, `viewer_cloth.py`: cloth simulation of both games.
- `rdm_mesh.py`, `rdm_glb.py`: in-memory RDM reading and part GLBs for the viewer.
- `rdm4_textures.py`: rdm4 texture reuse (Blender / Export conversions).
- `blender_*.py`: the Blender round trip.

This list maps existing responsibilities; it is not an instruction to add files. Before adding an abstraction, check whether one already exists.

Coding rules:

- Python 3.10+; follow `docs/shared/rules/PYTHON_AGENT_CLEAN_CODE_STANDARD.md`.
- Keep responsibilities clear and separate, and avoid needless duplication.
- Handle malformed input safely; avoid hidden global state that couples modules unsafely.
- Keep public behaviour unless a change is intentional.
- Make error handling explicit, use clear names, and keep interfaces consistent.
- Avoid new dependencies, hardcoded game data that stands in for a missing reader, and unrelated refactoring in a feature task.

Do not rewrite a working subsystem because another design looks nicer. Do not replace Tkinter/OpenGL or add a framework without a demonstrated technical reason and the user's go-ahead.

# 19. USER INTERFACE

The GUI is an asset inspection and development environment, and it should make the data understandable. A user should be able to see:

- the selected asset, its game, its source archive and its format
- its dependencies and components
- what loaded, what failed, and what is unsupported
- what can be exported

Do not hide errors behind generic notices. Keep long work off the UI thread, show progress for expensive operations, and make failures visible. Keep useful existing workflows when redesigning. Do not add decoration at the cost of inspection, responsiveness or correctness.

# 20. DOCUMENTATION

Documentation must match the implementation. Update it when changing: format understanding, parser behaviour, archive rules, dependency resolution, transform rules, animation, shader interpretation, particle playback, export limits, performance or known issues.

Label every claim:

- **PROVEN:** verified directly against game data, shader source, executable behaviour or reproducible tests.
- **INFERRED:** supported by evidence but not yet confirmed.
- **UNKNOWN:** not investigated enough, or not settled by the evidence.

Implementing something does not turn an inference into a proven fact. Keep the bug-hunt records, game-data scan results and known limits current.

# 21. FEATURES IN PROGRESS

Do not present these as finished without verification:

- **Cloth and sail wind simulation.** The game uses a CPU cloth solver (`CClothManager`) and the `cloth.fx` shader. A first implementation exists (`cloth_1800.py`, `viewer_cloth.py`) and has not yet been checked by eye against the game. Investigate both the deformation and the shader, and do not swap the real cloth behaviour for a canned animation and call it equivalent.
- **Projected mesh decals** (ShaderID 6, `model_decal`; for example the airship's player logo). They are drawn as plain blended meshes for now. Investigate projection, interaction with geometry, material and rendering. Do not confuse ordinary textured meshes with projected decals.

Verify either feature on real game assets against the evidence about the game's implementation.

# 22. HOW TO APPROACH EVERY TASK

1. **Understand.** Read the relevant docs and the existing code: its source files, callers, consumers, tests and related systems. Do not start coding from the task description alone.
2. **Trace.** Follow the whole data path, for example: archive → file reader → decompressor → parser → dependency resolver → package builder → material, animation and effect systems → GLB → viewer. Find where the information starts, where it changes and where it is used.
3. **Gather evidence.** Inspect the game data and any shader or reverse-engineering evidence. Separate proven behaviour from assumptions, and find what is missing before designing around it.
4. **Find the real problem.** It can sit in archive access, decompression, parsing, field interpretation, dependency resolution, transform evaluation, material assignment, animation, particle playback, resource management, export conversion, viewer rendering or UI integration. Fix that stage instead of adding a visual workaround.
5. **Implement.** Make the smallest complete change that corrects the behaviour, and keep working systems intact. Account for both Anno 1800 and Anno 117 where relevant, without assuming they behave the same.
6. **Verify.** Add or update tests, run the relevant tests and audits, and check real assets, not only synthetic examples. Check other asset types for regressions, and measure performance when loading, caching, conversion or rendering changed.
7. **Report:**
   1. what was wrong
   2. the evidence that found the cause
   3. the files and systems changed
   4. the behaviour corrected
   5. the tests and audits run
   6. what is still unsupported or uncertain
   7. any known regressions or limits

Never claim completion without verification.

# 23. NEVER

- Invent game formats, fields, dependencies or behaviour.
- Replace real game rules with arbitrary defaults without documenting the approximation.
- Assume both games behave the same.
- Silently skip missing dependencies or discard unknown data.
- Sort archives alphabetically instead of using the game's load order, or ignore tombstones.
- Extract the whole game to show one asset in the GUI.
- Modify the installed game files.
- Hardcode component positions when the game data defines them.
- Claim visual similarity proves engine equivalence.
- Claim a feature works across the game after testing one object.
- Remove tests to hide regressions.
- Suppress exceptions that carry diagnostic information.
- Trade correctness for superficial speed.
- Replace a major subsystem before understanding its responsibilities.
- Report inferred behaviour as proven, or a test as passing when it was not run.

# 24. DEFINITION OF DONE

A feature or fix is done only when:

- its cause is understood
- it follows the real game data
- game-specific behaviour is accounted for
- dependencies and relationships are handled correctly
- existing features are not needlessly damaged
- the relevant tests pass and the relevant audits were considered
- real assets were checked where applicable
- errors and limits are visible
- performance has not regressed without a reason
- the docs match the implementation
- the final report separates verified results from remaining assumptions

# 25. THE GOAL

The long-term goal is a reliable environment for understanding and inspecting Anno assets. A user should be able to:

- browse the original game archives
- pick an object and see every component and dependency it has
- reconstruct the object and inspect its materials and behaviour
- play its animations and effects
- export it for editing elsewhere

The application should understand the game data rather than rely on hand-prepared assets or hardcoded examples.

**Guiding principle:** understand the original data first, follow its real relationships, reproduce its behaviour, verify the result against the game, and make every failure explainable. Do not build something that merely looks like Anno; build a tool that understands how Anno assets are defined and assembled.
