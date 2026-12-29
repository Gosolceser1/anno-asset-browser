# Anno Asset Browser: the manual

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [Quick start](#quick-start)
- [Commands](#commands)
- [The load order](#the-load-order)
- [Profiles](#profiles)
- [Extract options](#extract-options)
- [Recipes](#recipes)
- [Seeing what patches overwrite](#seeing-what-patches-overwrite)
- [What is big](#what-is-big)
- [Verifying an extraction](#verifying-an-extraction)
- [Anno 1800 specifics](#anno-1800-specifics)
- [Anno 2070 / RDA v2.0](#anno-2070--rda-v20)
- [Manifest, log and exit codes](#manifest-log-and-exit-codes)
- [Troubleshooting](#troubleshooting)
- [Evidence](#evidence)
- [Graphical UI](#graphical-ui)
- [Linux / macOS](#linux--macos)
- [The move to Rust](#the-move-to-rust)
- [Layout](#layout)
<!-- contents: end -->

Every command, option and recipe. The short front page is `README.md` at the top of the project.

*Unofficial fan tool. Not affiliated with or endorsed by Ubisoft; Anno is a trademark of Ubisoft.*

Browse, preview, search and export the assets of **Anno 117: Pax Romana** and **Anno 1800** (and
extract **Anno 2070**), in a desktop GUI with 3D package previews, GUID/name search, GLB export and a
Blender round trip. It started as an RDA extractor, and the command-line extractor is still here
(`app/anno_rda_extract.py`, the folder keeps its `anno-rda-extract` name).

Command-line extractor for **Anno 117: Pax Romana**, **Anno 1800** and **Anno 2070** `.rda`
archives that follows the game's **own load order** instead of guessing from file names.

This is the tool the "I didn't extract patchfiles last" problem needs: it reads
`maindata\file_h.db` (117) or `maindata\file.db` (1800), takes the `ArchiveFiles` list from it,
extracts every archive in exactly that sequence, lets a later copy overwrite an earlier one, and
applies the tombstone entries that delete files a patch removed.

Nothing under the game install is ever written to. Python 3.10+; the command-line extractor needs only the standard
library, the 3D preview needs Pillow (see Requirements).

**The app is being moved to Rust.** What you start today is still the Python app; on Windows its slow parts already run
as compiled libraries (`tools\bin\anno_*.dll`). The new program without Python (`tools\bin\anno_asset_browser.exe`, made
from `rust\app`) can be started already. Its window is laid out like the one of the Python app: list with search and
filters, favorites and recent objects, the Info panel, `Ctrl+K`, menus and hints. It shows the objects of both games and
plays the shows. It extracts, converts textures, exports GLB files and hands objects to Blender. Every command of the
Python window has its place there; not each of them was clicked through yet. See [The move to Rust](#the-move-to-rust).

Dimensions on the two installs here: 117 is 43 archives / 190 GiB on disk / 472,664 entries,
merging to 430,926 paths (155.9 GiB). 1800 is 38 archives / 93 GiB / 540,433 entries, merging to
441,372 paths.

---

## Quick start

```bat
scripts\windows\rda-extract.cmd order --game 117 --counts

scripts\windows\rda-extract.cmd --game 117 --out C:\Anno117

scripts\windows\rda-extract.cmd verify --game 117 --dir C:\Anno117
```

Extract the ZIP **completely** before running a launcher. Running `launcher.cmd` or
`anno-rda-gui.cmd` from inside the ZIP viewer cannot find `app\` and will show an extraction
reminder.

Or double-click **`launcher.cmd`** on Windows, or run **`./launcher.sh`** on Linux/macOS. It
first asks whether to open the **Graphical UI** or the **Console menu**; use
`launcher.cmd --gui` / `--console` (or `./launcher.sh --gui` / `--console`) to skip that
choice. The console menu starts on Anno 117; press **`G`** and pick `1`/`2`/`3` to switch to 117,
1800 or 2070, and every entry follows that choice. Its entry **0** opens the graphical UI. The
presets read the `ANNO_GAME` environment variable, so scripts can do the same:

```bat
set ANNO_GAME=1800
"presets\windows\Show load order.cmd"
```

The extraction presets (menu `1`, `3` and `15`, and the matching files in `presets\windows` /
`presets/linux`) **ask for an output folder** before they start. Press Enter to keep the default
(`out\Anno117`, `out\Anno1800`, ... in this folder, or the `-Blender` / `-PatchChanges` variant);
type or paste any path, spaces included. Command-line runs with an explicit `--out` never prompt.

Both console menus (`scripts\windows\console-menu.cmd`, `scripts/linux/console-menu.sh`) use the
same numbers and call the presets, so each action is defined once per platform: menu `1` runs
`Extract this game.cmd` / `extract-this-game.sh`, menu `12` runs `Verify extraction.cmd` /
`verify-extraction.sh`, and so on. Only `4` (dry run) and `13` (README) are inline.

The default command is `extract`:

```bat
scripts\windows\rda-extract.cmd --game 117 --out D:\Anno117
```

With no `--out`, the target is `out\<game>` in the current folder, and a console run asks first
(`-y` skips the question). Every command takes `--game {117,1800,2070}`; `--game-dir` points at an
install anywhere. If its index is missing, v2.2 archives alone cannot distinguish 117 from 1800, so
specify `--game` explicitly.

---

## Commands

| Command | What it does |
|---|---|
| `extract` | Extract archives into a folder. **Default command.** |
| `order` / `list` | Print the archive load order from the index: sizes, container version, blocks, live entries, tombstones. |
| `info` | Install, index and filter summary; `--estimate` sizes the current filters; `--list-installs`; `--list-profiles`. |
| `profiles` | Named selection presets, optionally with file counts and bytes (`--estimate`). |
| `find` | Search virtual paths across every archive; `--layers` shows every archive a path lives in. |
| `stat` | Every archive layer of one path: offsets, sizes, timestamps, winner, extracted copy. |
| `check` | Validate archives without extracting; `--deep N` reads N members per archive back, `--chain` audits the 32-byte descriptor chain and its byte budget. |
| `blendercheck` | Validate that every `.cfg` in an extraction (or a game profile) has the `.rdm/.dds/.ifo/.fc` it references. |
| `extract --convert-to` | Convert every extracted `.dds` to png/jpg/bmp with texconv; optional `--delete-dds`. |
| `overwrites` | What later archives replace and delete, per archive, folder and file. Console table plus a self-contained HTML report. |
| `sizes` / `du` | Folder sizes and largest files of the merged view, for deciding what to extract. |
| `verify` | Compare an extracted folder with the game's own view, with another folder (`--against`), or with the run's own manifest (`--manifest`). |
| `diff` | Compare the layered archive view against the engine index, path by path. |
| `hash` | Write or check checksums for an extracted folder (`md5`, `sha1`, `sha256`). |
| `--help` | Full option reference; `--version` prints the version. |

Exit codes: `0` success/clean, `1` file I/O error (read/write),
`2` verify/diff/check/hash found differences or unreadable inputs,
`3` unsupported input (XOR-encrypted v2.2 block).

---

## The load order

`order` reads the list the engine uses:

```
 #  archive                      listed        size  ver    blocks     live   deleted
33  zz_patchfiles_150.rda        yes        2.5 GiB  v2.2      251     6480       208
34  zz_patchfiles_151.rda        yes       37.4 MiB  v2.2       62       55         0
...
40  zz_patchfiles_300.rda        yes       16.8 GiB  v2.2     2698    21028      2603
41  zz_patchfiles_301.rda        yes        3.4 GiB  v2.2      236     6261       122
42  file_browse_patterns.rda     yes       10.4 MiB  v2.2        1      542         0
```

* The order is **not alphabetical**. `graphics_roman_celtic` loads before `graphics_roman`, and
  `file_browse_patterns` loads last although it sorts fifth.
* `zz_` archives are patches. Each is incremental, so you need **all** of them, not just `_301`.
* An archive on disk that the index does not list is extracted **last**, with a warning.
* `--order index` (default) reads the index; `--order numeric` sorts `data2 < data10` with
  `zz_patchfiles_*` last; `--order name` is plain alphabetical. Both fallbacks work without an index.
* `--from-archive NAME` / `--to-archive NAME` cut a range out of the load order (e.g. one patch).

---

## Profiles

`--profile NAME` replaces hand-written filters with a curated set. Repeat it to take the union;
`--include`/`--ext` still narrow the result.

| Profile | Contents | 117 files / size |
|---|---|---|
| `all` | everything | 430,926 / 155.9 GiB |
| `blender` | **all** object assets for the add-on (large) | 129,718 / 82.1 GiB |
| `models` | `.rdm .bfg .cfg .ifo .fc .prp .dds` under graphics/props/shared | 129,639 / 82.1 GiB |
| `blender-islands` | blender + `.a7m` payloads, map images, terrain meshes, asset XML | 252,388 / 107.8 GiB |
| `textures` | dds, png, tga, exr, hdr | 14,558 / 8.8 GiB |
| `shaders` | `data/shaders` | 34,895 / 13.3 GiB |
| `ui` | `data/ui`, cache excluded | 19,627 / 29.4 GiB |
| `islands` | province bundles, terrain, map images | 173,644 / 27.6 GiB |
| `audio` | `data/sound`, wem/bnk/json | 69,085 / 2.6 GiB |
| `config` | config XML/CSV/INI/JSON | 144 / 159 MiB |
| `scripts` | lua, py, a8s, json | 2,547 / 21.1 MiB |
| `video` | bk2, bik, srt | 155 / 20.5 GiB |
| `patches` | only `zz_patchfiles*` (117) | 40,755 / 23.5 GiB |
| `new` | only files a patch added or replaced | 36,395 / 18.7 GiB |

`scripts\windows\rda-extract.cmd profiles --game 117 --estimate` prints the same table for your install, and
`--long` adds the full include/ext selection behind each preset. The counts above are 117;
Anno 1800 measures 441,372 files / 69.7 GiB for `all`, 108,112 / 27.2 GiB for `blender` and
163,490 / 34.8 GiB for `blender-islands`.
The `patches` preset is 117-only (1800 has no `zz_patchfiles` archives; use `--changed-only`
or `--profile new` there).

---

## Extract options

| Option | Meaning |
|---|---|
| `-o`, `--out DIR` | Output folder. Default: `out\<game>` in the current folder. |
| `--game {117,1800,2070}` | Which game. Default: whatever `--game-dir` points at, else auto-detect. |
| `--game-dir DIR` | Install folder or its `maindata` folder. |
| `--per-archive DIR` | Write every archive to `DIR/<archive>/` instead of merging. |
| `--strategy {layered,index}` | `layered` = load order + overwrites + tombstones (default). `index` = the engine's own winner per path. |
| `--changed-only` | Only files a patch archive added or replaced, at their final content. |
| `--changed-by GLOB` | Restrict `--changed-only` to files whose final copy is in a matching archive. |
| `--strip-prefix PATH` | Drop a leading folder from output paths (`--strip-prefix data/base`). |
| `--from-archive NAME` | Start after this archive in the load order. |
| `--to-archive NAME` | Stop after this archive. |
| `--dry-run` | Parse and report, write nothing. |
| `--limit N` | Stop after N files. |
| `--sample PCT` | Write a stable PCT% sample (same files every run). |
| `--jobs N` | Parallel writers. Default 8; `1` is serial. |
| `--buffer N` | Read/write chunk size (default `1m`). |
| `--overwrite {always,never,newer}` | Existing files: rewrite (default), skip, or skip when same size/newer. |
| `--resume` | Alias for `--overwrite never`. |
| `--tombstones {delete,report,ignore}` | Patch deletions: remove extracted copies (default), report them, ignore. |
| `--keep-empty` | Keep folders whose last file a patch deleted. |
| `--preserve-mtime` | Set the timestamp recorded in the archive. |
| `--unpack-a7m [DIR]` | Unpack nested `.a7m` islands into `DIR` (default `<out>\_a7m`). |
| `--manifest TSV` / `--no-manifest` | Manifest of every write/skip/delete (default `<out>\_manifest.tsv`). |
| `--log FILE` / `--no-log` | Run log (default `<out>\_extract.log`). |
| `--progress {auto,bar,plain,none,json}` | Progress output; `json` streams one JSON object per update (used by the GUI, handy for other front-ends). `--progress-files` adds one `file` event per processed file (a few hundred thousand lines on a full extraction). |
| `--max-errors N` / `--fail-fast` | Stop after N failed writes, or at the first. |
| `--no-space-check` / `--force` | Free-space guard. |
| `--open` | Open the output folder when finished. |
| `--color {auto,always,never}` | Coloured output. |
| `-v`, `--verbose` | Report archive anomalies and extra detail. |
| `-y`, `--yes` | No prompt for the default output folder. |
| `--list-profiles` | Print the profiles and exit. |
| `--verify-after` | Run `verify` on the result. |

### Selection filters

| Option | Meaning |
|---|---|
| `--profile NAME` | Preset selection; repeatable. |
| `--include PATTERN` | Only paths with this prefix or glob; repeatable. |
| `--exclude PATTERN` | Skip paths with this prefix or glob; repeatable. |
| `--ext LIST` | Only these extensions, `--ext dds,rdm,cfg`. |
| `--skip-ext LIST` | Skip these extensions. |
| `--min-size N` / `--max-size N` | Size limits; `512k`, `2m`, `1g`. |
| `--newer-than WHEN` | Files stamped after `2025-01-31`, `2025-01`, `2025`, `30d`, `12h`. |
| `--older-than WHEN` | Files stamped before that. |
| `--files-from FILE` | Only the exact virtual paths listed in FILE, one per line. |
| `--pattern-file FILE` | Extra `--include` patterns, one per line. |
| `--archives GLOB` | Only these archives; `ui` matches `ui.rda`, `zz_patchfiles*` matches all patches, `config,ui` takes a comma list. |
| `--skip-archives GLOB` | Skip these archives. |
| `--no-cache` | Shorthand for `--exclude filebrowsercache`. |

---

## Recipes

Everything (156 GiB / 430k files for 117, 75 GiB for 1800):

```bat
scripts\windows\rda-extract.cmd --game 117 --out D:\Anno117
scripts\windows\rda-extract.cmd --game 1800 --out D:\Anno1800
```

Blender add-on (buildings, props, models, decals, particles). Do **not** start by extracting the
whole game: pick the object you want and extract only its dependency closure.

In the GUI, open the **Asset Browser** tab (or press **Ctrl+B**). It reads the
archives directly. Select a building's `.cfg` (or any file in its folder), preview its 3D models
and textures, choose the texture quality, then press **Extract**.

The preview covers:

- **textures** `.dds/.png/.tga/.bmp/.jpg` — Pillow first, bundled `tools/bin/texconv.exe` for BC6H, float,
  cube/array DDS; small or `lod4` sources are shown from the best available LOD, and the source
  resolution is printed;
- **models** `.rdm` — **Live 3D** (the default) converts them in memory and draws them in the app's own
  3D viewer with full textures and alpha cutouts. **Still picture** (in *More*) converts them with
  `tools/bin/rdm4-bin.exe` and shows a still picture rendered by Blender EEVEE; **More → Open
  in Blender** opens the object in Blender. Every Blender preview PNG is re-read before display
  and rejected if it is truncated, blank, fully transparent or the wrong size;
- **animation clips** `.rdm` — about 18% of the installed `.rdm` files (all of `anims/`, plus
  scattered per-asset clips) hold animation records and **no mesh**; rdm4 refuses those with
  *"the input file is not a rdm mesh"*. The app reads the RDM root first, resolves the mesh the clip
  belongs to (per-model CFG `<Animations>` list → sequence `AnimationID`/`ModelID`, then the clip's
  own record name, then skeleton-joint matching against candidate meshes) and previews that mesh
  **with the clip playing**: the RDM skeleton is read from the file, the clip's tracks are matched to
  the joint nodes by name, and the GL viewer skins the mesh on the GPU, with
  every bone the file gives a vertex (up to 16). The
  play button (Space) pauses it and the summary keeps the `animation clip x.rdm → showing y.rdm
  (…, playing N tracks)` note. Character rigs open (and **Reset** returns) framed from the **front**:
  the default orbit camera sits behind them, which made every animated character look like it was
  turning its back to you. Shared clips that belong to no single asset
  (`shared_animations/`) resolve to a rig-compatible mesh when one exists, and otherwise show an
  **Animation clip** panel with duration/tracks instead of an error;
- **terrain decals** — CFG `<Decals>` terrain/ground planes are generated as textured
  quads in the package, so the viewer shows the same ground patch Blender's add-on imports;
  IFO helper boxes, particle/light markers, and Blender's preview camera/lights stay out of
  the visible model geometry;
- **shader IDs** — CFG materials are mapped to the same `ShaderID` names as io_annocfg
  (cloth, decal, glass, mine-cutout, cutout, destruct, liquid, default, mockup, plant).
  Game `.fxo/.fxb` files are compiled DirectX binaries and are not portable shader sources;
  the package carries the add-on's Python shader definitions, not those binaries;
- **More → Inspect → Debug report** — writes `logs/package-debug-<cfg>-<time>.txt` and `.json`
  with unresolved refs, shader IDs, raw PRP fields, unbound normal/metallic textures,
  C4b-preservation warnings and world placement rows;
- **project-wide shader audit** — `tools\dev\anno_research.exe both sweep materials
  "<game folder>" <out.tsv>` lists every ShaderID with the effect that draws it (2026-12-26: none without one);
- **cfg lights and particles** — follows the CFG tree (for Anno 117 through the baked `shared/`
  copy the engine loads) and collects its `<Lights>`/`<Particles>` placements into the package
  GLB's `annoRdaScene` extras. Orbit draws marker gizmos for them and lights the model
  with the authored point-light colors and ranges;
- **studio worlds** — the world menu uses Blender 5.3's eight LookDev studio lights; the selected
  world lights the asset with its sky and one shadowed sun, and **Game** is the game's own light.
  **Lighting…** has Blender's viewport controls: Scene Lights, Scene World, World Space Lighting,
  Rotation, Strength, World Opacity and Blur;
- **material maps** — the normal and metallic textures the GLB carries are sampled with the engine's
  own channel layout: normal XY in RG with Z rebuilt and **glossiness in the normal alpha**, metallic
  **luma** with **ambient occlusion in the metallic alpha** (the layout documented by the bundled
  io_annocfg add-on and `helpstrings.py`). Tangent frames come from the UV derivatives, so no
  tangent attribute is needed; a fully black/placeholder normal map is ignored instead of bending
  every normal;
- **Edge smoothing and v-sync** — both in the viewer's **Light** menu; v-sync shows every picture equally long, without
  tearing. In the Rust program, Anno 117 with Anti-Aliasing at its lowest level gets the game's own smoothing over several
  pictures;
- **Depth blur and contact shadows** — in the viewer's **Light** menu (off by default), renders the scene into a colour+depth
  target and composites it with a depth-of-field gather (auto-focused on the model) and screen-space
  ambient occlusion. It is a depth cue, not a blur filter: the focus band keeps the model sharp and
  the effect appears on silhouettes, contacts and the far background. It is applied to the shaded
  scene only; wireframe (`W`) bypasses it;
- **Info** — `I`, or **Info** beside **More**, says what the game's files tell about the object:
  build cost, upkeep, goods, region, and the buildings its goods come from and go to. Click one
  to open it.
- **Compare** — **More** → **Compare with another…** asks for a second object and shows both
  side by side, as a scene;
- **Ground grid** — `G`, or **Ground grid** in the viewer's **View** menu (Off, Quiet or Clear), shows
  the floor the model stands on. A cell is one tile of the game and lines up with the building's own plot,
  each fifth line is a little stronger, and all of it stays behind the model. **Building plot** in the same
  menu marks the corners of the ground that the building takes, with a soft shade;
- **Exploded view** — `E`, or **Exploded view** in the viewer's **View** menu, takes the model apart:
  a building goes straight up by its floors, the roof first, while its yard stays; ships, carts and
  other things open outward. A slider sets how far; the list beside it
  has other directions (outward, upward, sideways) that show every larger piece. A card in
  the corner says what the game's files know about the object (build cost, upkeep, what it needs and
  makes, residents, reach) and where to find it (GUID, template, CFG). Click anything to see its own
  files instead: model, the CFG that places it, material, shader, textures. A click on a line of the
  card copies it, for a file the whole path; a click on a texture shows it large, where the wheel zooms,
  the arrow keys go to the material's other textures and `Esc` goes back. Groups like **Files** open
  with a click on their title and stay open, also the next time you start the app. Double-click a part
  or floor to open it alone and press `Esc` to go back, `Shift`+drag to move one by hand; the
  percent button puts everything back. `Ctrl`+`PgDn` takes the top floor off, `Ctrl`+`PgUp` puts it
  back. Another LOD keeps the piece you clicked, or opened alone, and its card. **Parts** lists the
  building, its floors, pieces and small things beside the picture: a click
  finds one, a double-click opens it alone, the dot hides it. **Show** plays an effect: the model appears as a hologram, a
  blueprint, glass cubes, an energy shield, falling code, a faulty signal, glowing metal or golden dust and
  becomes real, or stands there as the game itself draws a planned, growing or upgraded building, or its pieces come together in one of 13 ways: from the middle, from outside, floor by floor
  from the sky, as tumbling rain, out of the ground, in a wave, a whirlwind or an orbit, from a floating cloud,
  out of its own ruin, folded up like a pop-up card, screwed out of the ground like clockwork, or as an
  explosion that runs backwards; or it is taken apart in one of 16: blown up, also in slow motion, or in bullet
  time while the camera goes once around it, flies through it, or shots come in; shelled from guns far away, with
  the camera behind the shell; bombed from an airship; shaken down by an earthquake, lifted and slammed by gravity, collapsing, felled like a tree, torn away by a storm or
  a whirlwind, losing its weight and crashing down, into a black hole, into the ground or up into the sky, and
  is back a moment later. The pieces are as heavy as they look: nothing comes before what carries it stands,
  large ones get going slowly, slam down and shake what is there, only small ones hop. A film camera goes
  along, low and slowly, and at the end it is back at your view; move the view and it is yours again at once.
  **Show** → **Camera** has eight shots of the model without an effect, and there the film camera can be
  switched off for the effects. Each object that you open begins with a random one of these shows, another one each
  time; `Esc` skips the one that plays, and **Show** or **☰** → **Appearance** → **A random show for each object I open**
  switches them off. What
  breaks loose or lands raises dust in the colour of its own walls, the game's own bits of
  brick, wood and stone or debris fly off, and the picture bumps when something
  heavy hits, the harder the heavier it is (**View** → **Exploded view shows** → **Dust and weight**). An orange edge shows where the app itself cut a wall that is
  one mesh in the game. Names and lines, and the card, can be switched off in the **View** menu, where **Slicing plane
  and round hole** (`C`) cuts the model open;
- **What slows it down** — **View** → **Inspect** shows the times over the picture, traces slow frames, and **Find what
  slows it down** names the slow part. Wireframe, bones, markers and the sides of surfaces are there too;
- **cfg** — follows nested cfg subfiles and shows textures, 3D models, and raw XML;
- **text/config** `.cfg/.fc/.ifo/.xml/.json/.txt`;
- **props** `.prp` — decoded to XML with FileDBReader when available.

A Blender **complete package** is staged under the game's virtual paths before launch, because
io_annocfg resolves every dependency relative to its RDA folder. The bundle carries the engine CFG
(Anno 117: the baked `shared/` copy) plus every recursive `Files` CFG, `.ifo`/`.fc`/`.cf7` (and SAFE
`.xml`) sidecars, every model and animation `.rdm`/`.fbx`, every shipped texture LOD and map
(diff/norm/metal/height/mask), `.prp` props with their decoded textures, and `.rdp` particle
definitions. Relocated legacy references are mirrored at the exact path the CFG names, and
`_staging_missing.txt` is written if anything cannot be resolved. Blender is forced to High texture
quality and skips its SubFile cache so the staged bundle is what actually loads. Island
`gamedata.xml` import additionally needs `assets.xml`; that is separate from a CFG package.

CFG `<Animations>` clips are imported into Blender as armature actions. rdm4 is tried first
because it is fast when it accepts the file; for Anno 117 animation RDMs that rdm4 rejects, the app
reads the animation container itself and merges its joint tracks onto rdm4's skinned GLB, then lets
Blender's glTF importer create the action. A model path stored as `.fbx` is resolved to its shipped
`.rdm` companion. The app's own viewer plays these clips too, together with the CFG's
`<Sequences>` (the **Sequence** list) and `.rdp` particles.

File → **Locate texconv / Blender / rdm4 / FileDBReader** overrides auto-detection. Binary geometry
(`.bfg`) and terrain pages (`.tmc`, `.ctt`) are listed but not rendered.

The Asset Browser's **Dependencies** view (*More* > *Inspect*) lists every file an object uses, those
missing from the game first; a double-click opens one. Its **Full report** preserves component outcomes, source CFGs, winning
archives, and recorded placement transforms. Package results with failed parts remain visible as
**PARTIAL**. GUID/name/variation links come only from the selected game's `assets.xml`; unrelated
IDs such as LineID and PickingAsset are labeled separately, and path fallbacks remain marked
unverified.

The app **never downloads, installs, upgrades, or modifies Blender automatically**. It uses the
Blender you already have, wherever you installed it; **☰ → Games and programs → Locate Blender…** can point at any
version. The bundled add-on requires Blender **4.2 or newer**; an older Blender is left completely
untouched rather than upgraded. If no Blender is found, the app offers to locate your existing
`blender.exe` or opens the Blender download page for you — it never starts a download itself.

**Open in Blender** runs the preview with a throwaway Blender config and its own copy of the add-on,
so your Blender preferences, startup file, installed add-ons, and profile are not changed. Only the
explicit **Install / Repair Add-on** button copies the add-on into the selected Blender profile, and
it asks first.

DDS previews use Pillow first and fall back to the bundled **`tools/bin/texconv.exe`** for formats
Pillow cannot decode (BC6H, float, cube/array), the same utility the Blender add-on uses. Use
**☰ → Games and programs → Locate texconv…** to point at another copy; `TEXCONV` and `PATH` are also detected.

```bat
scripts\windows\rda-extract.cmd --game 1800 --out D:\Anno1800-Blender --deps "data/graphics/buildings/3rd_party/3rd_party_01/3rd_party_01.cfg"
```

That writes the cfg, its `.rdm` models, the chosen `_0.dds` textures, and available CFG sidecars
such as `.ifo` blockers, `.fc` feedback, `.bfg` geometry, and `.prp` props, instead of tens of
thousands of unrelated files. `--deps` also accepts a folder:

```bat
scripts\windows\rda-extract.cmd --game 1800 --out D:\Anno1800-Blender --deps "data/graphics/buildings/3rd_party/3rd_party_01" --deps-quality low
```

`--deps-quality` is `high` (`_0.dds`), `medium` (`_1.dds`), `low` (`_2.dds`) or `all`.
Use `--profile blender` only when you deliberately want the complete object asset set; it is
**129,718 files / 82.1 GiB** for 117 and **108,112 / 27.2 GiB** for 1800. In the **Extract** tab,
choose **Everything for Blender**.

The full profile includes the object dependency chain:

| included | used for |
|---|---|
| `.cfg` | the scene/object hierarchy you import or edit |
| `.rdm`, `.bfg` | models and geometry helpers |
| `.dds` | textures, **all `_0/_1/_2` quality levels** |
| `.ifo` | blocking boxes/planes |
| `.fc` | feedback/animation definitions (add-on converts to `.cf7`) |
| `.prp` | 1800 prop assets; FileDBReader converts them to `.xml` for the asset library |
| `.pfx` | particles |

DLC folders are included (`data/*/graphics`, `data/*/props`, `data/grand_gallery`), so imported
buildings do not lose DLC-only models or textures.

In Blender, set the add-on's **rda path** to the extracted folder and point it at `rdm4`, `texconv`,
`FileDBReader`. Feedback (`.fc`) files are read and written by the add-on itself;
`AnnoFCConverter` is no longer needed.

The browser also has a **Folder** dropdown built from the archive's real folders;
type a part of a name and press ↓ to see only what fits. Choosing
`data/.../maps`, picking **More > What Extract saves > Only its images** and pressing **Export images** writes only that DDS tree and converts it:

```bat
scripts\windows\rda-extract.cmd --game 117 --out D:\Anno117-Textures --include "data/base/graphics/celtic/buildings/ornaments/fields/celtic_garden_01/maps/" --ext dds --convert-to png --delete-dds
```

Image export options are PNG/JPG/BMP, alpha `none`/`separate`/`premultiply`, and optional
`.dds` deletion. Conversion uses `tools/bin/texconv.exe` with `--ignore-mips`, so it reads only the
top mip. This mode does not carry Blender dependencies; use **Extract dependencies** for that.

Before importing, run the preflight so a broken reference doesn't stop Blender halfway:

```bat
scripts\windows\rda-extract.cmd blendercheck --game 1800 --dir D:\Anno1800-Blender
```

It reads every `.cfg`, counts the `.prp` prop assets, and checks the referenced
`.rdm/.dds/.ifo/.fc/.pfx` files, accepting the engine's `.tga/.png` -> `_0.dds` texture naming. It
distinguishes **files missing from the selected profile** (an extraction bug) from **references the
shipped game never provides** (dev/dummy/source names, which no extraction can fix). Exit code 2
only for the former.

Islands are optional and separate — the default Blender profile has no island payloads:

```bat
scripts\windows\rda-extract.cmd --game 1800 --out D:\Anno1800-Blender --profile blender-islands --unpack-a7m --filedb-reader auto
```

That adds `.a7m/.a7minfo/.a7t/.a7te/.tmc`, map images and `assets.xml`/`properties.xml`/`templates.xml`;
`--filedb-reader auto` converts `gamedata.data`/`rd3d.data` to the `gamedata.xml`/`rd3d.xml` the
island importer expects. This is separate from normal object editing.

Only what the patches touched, into an existing extraction:

```bat
scripts\windows\rda-extract.cmd --game 117 --out D:\Anno117 --changed-only
scripts\windows\rda-extract.cmd --game 117 --out D:\Anno117 --changed-by "zz_patchfiles_301" --dry-run
```

One archive, or a range of patches, side by side without merging:

```bat
scripts\windows\rda-extract.cmd --game 117 --per-archive D:\raw117 --archives "zz_patchfiles*"
scripts\windows\rda-extract.cmd --game 117 --out D:\Anno117 --from-archive zz_patchfiles_150 --to-archive zz_patchfiles_161
```

Dates, sizes and samples:

```bat
scripts\windows\rda-extract.cmd --game 117 --out D:\Anno117 --profile models --newer-than 2026-09-01
scripts\windows\rda-extract.cmd --game 117 --out D:\Anno117 --min-size 1m --max-size 50m
scripts\windows\rda-extract.cmd --game 117 --out D:\Anno117 --sample 10 --dry-run
```

An exact list of paths:

```bat
scripts\windows\rda-extract.cmd --game 117 --out D:\Anno117 --files-from wanted.txt
```

Search and inspect without extracting:

```bat
scripts\windows\rda-extract.cmd find --game 117 island_deco --limit 5 --layers
scripts\windows\rda-extract.cmd stat --game 117 data/base/config/export/main/asset/assets.xml
scripts\windows\rda-extract.cmd check --game 117 --deep 3
scripts\windows\rda-extract.cmd check --game 117 --chain
```

See what a filter costs first:

```bat
scripts\windows\rda-extract.cmd info --game 117 --profile blender --estimate
scripts\windows\rda-extract.cmd --game 117 --out D:\Anno117 --profile blender --dry-run
```

---

## Seeing what patches overwrite

`overwrites` replays the load order and measures each archive's effect: how much it adds, how much
it replaces, and what it deletes. It prints a table and writes an HTML report (no JavaScript, no
assets, opens anywhere):

```bat
scripts\windows\rda-extract.cmd overwrites --game 117
scripts\windows\rda-extract.cmd overwrites --game 1800 --html D:\reports\1800.html --open
scripts\windows\rda-extract.cmd overwrites --game 117 --focus zz_patchfiles_301
scripts\windows\rda-extract.cmd overwrites --game 1800 --focus latest --top 40
scripts\windows\rda-extract.cmd overwrites --game 1800 --focus data33 --trace data/config/export/main/asset/assets.xml
scripts\windows\rda-extract.cmd overwrites --game 117 --focus zz_patchfiles_301 --content-diffs --visual-diffs
```

The report has:

* cards for final files, overwritten files, replacement events, replaced bytes and deletions;
* a per-archive chart of new vs replaced bytes, plus a second chart scaled to replacements only;
  archive names in the charts link to that archive's detail section;
* a line of live file count after every archive;
* replaced bytes by folder;
* the most overwritten files with their first and last archive;
* with `--focus ARCHIVE`, every file that one archive replaced (old size, new size, delta, source
  archive) and everything it deleted (focus and trace replay the whole load order; `--archives`
  only scopes the report);
* a section per archive with **all** its replacements and deletions, collapsed until you click
  it; clicking a chart row or a "jump to" chip opens that archive's table in an overlay with a
  path filter, a live row counter and a CSV download (Escape, the backdrop, or × closes it). `expand all` / `collapse all` buttons remain;
  `--html-limit N` caps rows only if a report gets too large; paths are never cut;
* a floating **top** button for long reports;
* with `--trace PATH`, that file's whole version history: archive, state, bytes and timestamp;
* with `--csv [FILE]`, every replacement and deletion as CSV for spreadsheets
  (default `overwrites-<game>.csv`); the menu presets write reports into `reports/`;
* with `--content-diffs`, a companion `overwrites-<game>-diffs.html` with **unified diffs of the
  replaced text files** (XML, JSON, txt, cfg, ifo, …), largest first, linked from the report's
  "content diffs" chip. `--diff-files N` (default 40), `--diff-lines N` (200) and
  `--diff-max BYTES` (1 MB) control it;
* with `--visual-diffs`, a companion `overwrites-<game>-images.html` with **old-vs-new thumbnails**
  of replaced DDS/PNG/TGA/TIFF/WebP textures, decoded with Pillow and linked as "visual diffs".
  Each card shows old, new with **numbered red circles around changed regions**, and a
  pixel-difference panel; whole-image changes get a red outline and label instead of meaningless
  circles. Localized changes are listed first, then whole-image, then visually unchanged files.
  The header reports **full coverage**, not just what rendered: replaced-image counts by extension,
  shown / not attempted (`--image-files` limit) / too large / decode failures / not decodable.
  `.ctt` terrain height pages, `.exr` and `.hdr` are counted but not decoded (they need decoders
  this tool does not embed), and **new images and deleted images are counted but not rendered**
  because this page compares replacements only. `--image-files N` (24, `0` = every decodable
  candidate) and `--image-max BYTES` (24 MB) bound the work;
* other binary formats (BK2 video, BNK audio) remain size-only, because a pixel diff is meaningless.

On the installs here, 117 has 36,469 overwritten files (39,343 replacement events, 27.4 GiB) and
1800 has 61,874 overwritten files (96,518 events, 22.0 GiB). `zz_patchfiles_301` alone replaces
4,604 files and deletes 93; `data33` replaces 36 files, and it carries the 25th version of
`assets.xml`. `--json` prints the same numbers without the report, `--no-html` skips the file,
`--top N` sets list lengths.

## What is big

`sizes` (alias `du`) groups the merged view by folder, so you can see where the bytes are before
extracting anything:

```bat
scripts\windows\rda-extract.cmd sizes --game 117 --depth 2 --top 15
scripts\windows\rda-extract.cmd sizes --game 1800 --depth 1
scripts\windows\rda-extract.cmd sizes --game 117 --include data/graphics --depth 3 --top 0
```

It prints folder, file count, size, share of the selection and a bar, then the largest files.
On the installs here: 117 is 155.9 GiB (data/base 59.8, data/dlc03 36.0, data/ui 29.4,
data/shaders 13.3); 1800 is 69.7 GiB at `data/`.

Options: `--depth N` (default 2), `--top N` (0 = every folder), `--strip-prefix PATH`, the usual
filters, and `--json`.

## Verifying an extraction

`verify` compares a folder with the game's own view (index by default, or replayed archives with
`--compare layered`).

```bat
scripts\windows\rda-extract.cmd verify --game 117 --dir D:\Anno117 --report diffs.tsv
```

```
  expected 430,926 files, found 430,926
  missing 0   extra 0   size differs 0
  clean: yes
```

After extracting **without** the patch archives — the failure this tool exists for:

```
  expected 4,826 files, found 4,676
  missing 164   extra 14   size differs 429
```

`extra` = files a patch deleted, `missing` = files a patch added, `size differs` = files a patch
replaced. Options: `--quick` (names only), `--hash` (compare content SHA-1 instead of just
sizes; this re-reads every selected archive member, so 13 GiB / 34,895 shader files took about
2.5 minutes here),
`--report TSV`, `--limit N`, `--json`, `--compare {auto,index,layered}`, `--strip-prefix`.

For a partial extraction, `--manifest` compares against exactly what that run wrote. The verify
preset (`presets\windows\Verify extraction.cmd`, `presets/linux/verify-extraction.sh`, menu `12`)
always passes `--manifest`, so it does this automatically when `_manifest.tsv` is present, and it
writes every difference to `reports/diffs-<game>.tsv`:

```bat
scripts\windows\rda-extract.cmd verify --game 1800 --dir D:\Anno1800 --manifest
```

Compare two extractions, optionally by content hash:

```bat
scripts\windows\rda-extract.cmd verify --dir D:\Anno117 --against D:\Anno117-old --hash
```

Checksums:

```bat
scripts\windows\rda-extract.cmd hash D:\Anno117
scripts\windows\rda-extract.cmd hash D:\Anno117 --check D:\Anno117\_checksums.sha1
scripts\windows\rda-extract.cmd hash D:\Anno117 --algo sha256 --with-sidecar
```

`diff` is the audit behind the load order: it replays the archives, compares the result with the
engine index, and now compares the size each side records. On both installs here it reports the
same path count, `only in layered 0`, `only in index 0`, `size differs 0`.

### Descriptor-chain audit

`check --chain` walks the 32-byte descriptors from the header's first offset and proves the byte
budget closes: `header + member data + padding + directories + 32 × blocks == file size`, with every
`next` strictly forward, every `count × 560 == size`, and the final descriptor ending exactly at EOF.

```bat
scripts\windows\rda-extract.cmd check --game 117 --chain
```

```
  43/43 descriptor chains close
  24,261 blocks, 496,033 entries
```

1800: **38/38** chains close, 612,148 blocks, 1,147,414 entries, delta 0 on every archive. This
independently reproduces the public descriptor-chain budget method against the current installs.

---

## Anno 1800 specifics

* Archives are `data0.rda` … `data33.rda` plus the language archives; `file.db` lists them in
  numeric order, so `data10` never sorts before `data2`.
* `data8.rda` keeps 5,278 live entries in memory-resident blocks (flag `4`): a contiguous data
  section, a 16-byte section-size field before the block header, and member offsets relative to
  the decoded section. The tool decodes them exactly like the project's reader does.
* 695 records name a member inside a `.a7m` (`<container>|gamedata.data`); they are skipped unless
  `--unpack-a7m` is given.

## Anno 2070 / RDA v2.0

The reader handles both container versions, because the format is the same shape with different
field widths:

| | v2.0 (Anno 2070) | v2.2 (117, 1800) |
|---|---|---|
| magic | `Resource File V2.0`, UTF-16 | `Resource File V2.2`, UTF-8 |
| header | 1048 B | 792 B |
| size/offset fields | u32 | u64 |
| file header | 540 B | 560 B |
| block header | 20 B | 32 B |
| memory-resident info | 8 B | 16 B |
| encryption | XOR, MSVC `rand()` seed 666666 | none known |

v2.0 archives are read with decryption (block headers and members) and memory-resident sections;
`--game 2070` works when an install is present. There is **no Anno 2070 install on this machine**,
so v2.0 was tested against archives produced by the project's own writer (see below), not against
shipped 2070 files.

The one thing neither this tool nor the project's reader decodes is a **v2.2 XOR-encrypted block**
(no key scheme known). None ship; the tool refuses with exit code 3 rather than writing bytes it
could not decode.

---

## Manifest, log and exit codes

`_manifest.tsv` has one row per action:

```
action  archive                  path                              size   mtime
write   ui.rda                   data/ui/.../bg_circle_40_9s_0.dds 49348  1782235363
write   zz_patchfiles_150.rda    data/ui/.../bg_circle_40_9s_0.dds 49348  1782235363
delete  zz_patchfiles_200.rda    data/base/graphics/.../diff_0.dds        0
skip    ui.rda                   data/ui/.../000...               11084  0
```

`extract --json` prints a single JSON summary when the run ends (writing, dry run or resume);
`--quiet` is implied so stdout stays parseable.

`_extract.log` records per-archive versions, block/entry/tombstone counts, timings and failures.
A failed write does not stop the run unless `--fail-fast` or `--max-errors` says so; failures are
counted, logged, and the process exits `1`.

---

## Troubleshooting

**`error: could not find an Anno install`** — pass
`--game-dir "C:\...\Anno 117 - Pax Romana"` (the folder containing `maindata`), or set
`ANNO117_DIR` / `ANNO1800_DIR` / `ANNO2070_DIR`. `info --list-installs` shows what was found.

**`error: ... file_h.db is missing`** — incomplete install (Steam "verify files") or not a game
root. `--order numeric` extracts anyway.

**Long paths** — 117 paths reach 182 characters. Use a short output root such as `D:\Anno117`.

**Disk space** — 156 GiB for 117, 75 GiB for 1800, plus the `.a7m` sidecar if enabled. The tool
checks free space per archive and stops before filling the disk.

**A patch-only run deletes files** — intended: tombstones remove what the game removed. Use
`--tombstones report` to preview.

**`--changed-only` on a fresh folder** — it writes only changed files, so the result is not a
complete install; point it at an existing extraction.

---

## Evidence

The format work was checked against two independent sources, not just the shipped bytes:

* **This project's reader** (`anno-editor/formats/src/rda.rs`, Rust). A harness built on that
  crate read every archive here: **472,664 entries in 43 archives** for 117 and **540,433 in 38**
  for 1800. The Python reader produces the **same path set in every archive: 0 differences**.
* **Decoded bytes** for a deterministic sample of **50,805 entries** (every 20th key) were hashed
  through both readers: **0 mismatches** — this sample crosses zlib members, v2.0 decryption and
  1800's memory-resident `data8` entries.
* **File sizes for the entire merged population** were compared against the engine index:
  **430,926 paths for 117 and 441,372 for 1800, 0 mismatches**, with no path present on only one
  side.
* **Synthetic archives** packed by the project's writer (v2.2 and v2.0 with encryption/zlib) are
  read back byte-identically by the Python reader; memory-resident v2.2 archives written by the
  Python side are read back byte-identically by the project's reader (raw and zlib).
* **RDAExplorer's public format notes** (`lysanntranvouez/RDAExplorer` wiki, "RDA File Format")
  agree on header sizes, field offsets, block flags, memres layout and the v2.0 crypt seed.
* **Extraction results vs the engine index**: 117 `diff` 430,926 vs 430,926 paths, 1800
  441,372 vs 441,372, **0 differences** on both. `verify` clean on multi-gigabyte subsets, with
  byte-for-byte samples matching the winning layer.

Measured throughput on NVMe: about 1 GB/s on large files, ~2,000 files/s on many small ones
(108,804 files / 19.3 GiB in 57 s with 8 jobs).

## Graphical UI

- **Windows**: double-click `anno-rda-gui.cmd` (or menu **0**).
- **Linux/macOS**: `./scripts/linux/anno-rda-gui.sh` (or menu **0**).

**First start.** The app finds installed games by itself and opens on the start screen. If none is
found, it asks for the game folder (the one with `maindata` in it). The first start reads the game's
file list, which takes some seconds; after that it is kept. The box at the top right switches between
the installed games.

**Find something.** *Asset list* (`Ctrl+B`) shows every object of the game, in the game's own groups
and with its in-game names. The search box takes a name ("Stage Theater"), a GUID ("118239"), a file
name or a path, in any word order; British and American spellings match each other, and a misspelled
name gets a "Did you mean". *Filters* narrows the list by folder, archive or file type.
`Shift` or `Ctrl` with a click, `Shift` with the arrows, or dragging chooses several rows; dragged past
its edge the list goes on. A click on a title, a double-click on a name with a number behind it, or in the
Rust program a click on the small arrow before it, opens and shuts it. There
`Shift` with the mouse wheel moves long names sideways. `Ctrl+K` finds
any object or menu command from anywhere. Favorites and the objects looked at last are on the start
screen, each with a picture of its 3D view, and at the top of `Ctrl+K`.

**Browse as in the game (Rust program).** *Build menu* above the asset list shows the game's own build menu: pick the region
or tier, then a building or a production chain. *Icons* shows a chain as a graph with arrows, *List* as rows; a click on a
building opens it. In the graph each building has a number: how many of it keep one of the last building busy (Bread: 1 Grain
Farm, 0.5 Flour Mill, 1 Bakery). It counts with all modules built, all ground free and no items; point at an icon for the
details, also for why one has a `?` instead. In Anno 1800 the switches above the graph add *Silo or tractor
barn*, *Silo for fertilizer* or *Electricity*, and the numbers follow; only those are there that help a building of that chain.

**Look at it.** An object opens as a turnable 3D view with its animations, and *Images* shows its
textures, all of them or one kind (only the colors, the normal maps and so on). *Sound* plays the object's own game sounds (off by default), *Light* has the game's own light,
studio light, drawing styles and effects, *View* holds the rest. *More* opens the object in Blender, exports a GLB, and under
*Inspect* lists every file the object needs or shows its source XML. Pictures, sounds and text files
open in their own views. `Ctrl+C` copies the
picture on show, `F12` saves the 3D view. Right-click an object to add it to a scene of several objects;
*Arrange…* moves, turns and removes them and adds more;
`Ctrl+Z` undoes the last change to the scene.

**What a building needs around it (Rust program).** The card in the corner and *Info* have these lines where they apply:

| Line | What it says |
|---|---|
| *Stands on* | the spot of the island that it needs, for example an ore deposit |
| *Comes with* | a second part that stands apart from it |
| *Modules on* | the ground that its modules need |
| *Work area* | the ground that a woodcutter, hunter or planter works on |
| *Productivity* | what it makes of that ground when it stands alone: free tiles, all tiles, tiles needed, and the percentage. A beekeeper of Anno 117 has no number |
| *Materials* | how many parts the game itself ships without a texture; they are plain in the game's files, not a fault of the app (on the card only) |

**Lay out a farm, palace or zoo (Rust program).** *View* → *Lay out its modules* shows the game's tiles around a building that
has fields, wings or enclosures.

1. Choose the piece at the left of the bar below the picture. The number beside it says how many you have and how many the game
   allows.
2. Click to lay one, or hold `Shift` and drag to lay many. `R` turns the piece, in Anno 117 by an eighth, so it can stand slanted.
3. A green piece may stand there. At a red one the bar says why not. A right-click takes a piece away, *Take all away* takes all.
4. *Done* hides the tiles. What you laid is kept, also after a restart: *View* → *As I laid it out* shows it again.

Most crop farms of Anno 117 cannot be laid out yet, because the game draws the border of their fields freely. Every piece has
the first look that the game ships.

**Set the time of day (Rust program).** *Light* → *Light settings…* has *Time of day*: type a time such as `13:05` or pull the
slider, and sun, sky and lamps are those of the game at that hour. A double-click on the slider goes back to the game's day.
*The day goes on by itself*, there and in the *Light* menu, lets dusk, night, dawn and day follow one another; a whole day
takes 24 minutes. *View* → *Speed* makes it faster and has the games' own speeds. Pause holds the day, and so does picking an hour.

**Extract it.** *Extract* saves the object on show with all models and textures it needs. The line at
the bottom tells how far it is; *Stop* or `Esc` ends it, and *Open folder* opens the object's own folder.

The other tabs:

- **Extract** — *Everything*, *Only what patches changed*, *Everything for Blender*, or *My own
  selection*; the trial run (counts, saves nothing), texture conversion and the rest are under
  *More options*. In the Rust program *Islands also as XML for Blender (large)* is there too: it writes the maps so that
  Blender's island import can read them. Switch on *Unpack .a7m islands* first;
- **Tools** — Blender and converters, file checks and app tests; load order, folder sizes, *Find a file*,
  *Show layers of*, checksums, the descriptor-chain audit and the caches are under *More tools*;
- **Log** — the **Messages** and **Files** of the last job. It is in the ☰ menu and gets its own tab
  once it was used. With *List every file in the log* the Files page shows the newest 3,000 lines.

**Keyboard**: `Ctrl+K` find anything, `Ctrl+F` search the asset list, `Ctrl+B` show or hide it,
`Ctrl+D` make the object a favorite, `Alt+Left` and `Alt+Right` previous and next object,
`F5` extract everything, `F6` trial run, `F7` check the game files, `F8` patched files,
`F9` folder sizes, `F1` the manual on GitHub, `Ctrl+O` choose the game folder, `Alt+F` menu (`Alt+R/V/H` its extract,
appearance and help parts), `Ctrl+Q` quit.
`Tab` and `Shift+Tab` reach every control, the timeline too. `?`, or *Help → Keyboard shortcuts* in the ☰ menu,
lists all keys, those of the 3D view included.

**Appearance**: ☰ → *Appearance* has the themes (dark, light, high contrast), *Larger text*, and
*Reset window position*. The window opens where it was, unless that place is no longer on a monitor.

**Settings** are kept in a local file (`%APPDATA%\anno-rda-extract\gui.json` on Windows,
`~/.config/anno-rda-extract/gui.json` elsewhere). There is no telemetry. The app goes
online only to open Blender's download page in your browser, when you ask it to.
*Logs → Copy last command* copies the command line of the last job for your own scripts.

Tkinter ships with the Windows and macOS Python installers. On Debian/Ubuntu:
`sudo apt install python3-tk`. The 3D preview, the thumbnails and the visual diff pages need Pillow; the Windows launcher
offers to install it.

## Linux / macOS

The reader itself is platform-neutral. Every Windows `.cmd` preset has a `.sh` twin in
`presets/linux/` that does the same thing (`Extract this game.cmd` = `extract-this-game.sh`,
`Find an asset.cmd` = `find-asset.sh`, ...).

```sh
chmod +x launcher.sh scripts/linux/*.sh presets/linux/*.sh   # once, if the executable bit was lost
./launcher.sh        # choose GUI or console
./scripts/linux/rda-extract.sh --game 117 --out "$HOME/Anno117"
```

Install detection looks at the Steam roots (`~/.local/share/Steam`, `~/.steam`, the Flatpak
`~/.var/app/com.valvesoftware.Steam`, plus every path in `libraryfolders.vdf`), `~/Games`, and the
`ANNO117_DIR` / `ANNO1800_DIR` / `ANNO2070_DIR` environment variables. A Proton install is just a
normal `steamapps/common/Anno ...` folder. If the game lives elsewhere, pass
`--game-dir "/path/to/Anno 1800"` — nothing is hardcoded to a user or drive.

Requirements: Python 3.10+. `python3 -m pip install pillow` enables the 3D preview, thumbnails and visual diff pages;
Tkinter enables the GUI. The compiled libraries are for Windows only; elsewhere Python does their work, more slowly. macOS uses `open`, Linux uses `xdg-open`, for the `--open` actions.

---

## The move to Rust

One Rust program is to take the place of the Python app. Part by part is written in Rust, compared with the Python it
replaces, and only then used; until the new program does all of it, the Python app stays. The Blender add-on stays in
Python, because Blender runs nothing else, and so do the scripts that run inside Blender.

**Extracting from a terminal with the Rust program.** The Extract page shows the line for what is chosen there, and *Copy
command* copies it. It opens no window, needs no Python, and converts textures itself (without texconv):

```powershell
tools\bin\anno_asset_browser.exe --extract "D:\Games\Anno 1800" D:\Anno1800 --object data/graphics/buildings/production/heavy_06/heavy_06.cfg --convert png
```

First the folder of the game, then where the files go, then any of: `--object` with `--textures full|medium|small|every`,
`--profile`, `--file`, `--folder`, `--without`, `--type`, `--without-type`, `--archive`, `--convert png|tga|jpg|bmp`, `--alpha`,
`--delete-dds`, `--changed`, `--keep`, `--trial`, `--verify`, `--list`,
`--without-archive`, `--min-size`, `--max-size`, `--newer-than`, `--older-than`, `--files-from`, `--folders-from`, `--drop <folder>`
(leave these first folders out of the names), `--keep-empty` (folders that became empty stay), `--force` (also when the drive seems
too full), `--islands` (the files inside the maps too), `--islands-xml` (the same, and two of them
of each map also as XML for Blender's island import; large). An unknown word stops it before anything is written.

**Asking from a terminal.** `--ask <question> <game folder>` writes the answer and opens no window:

| Question | What it answers |
|---|---|
| `info`, `order`, `check` | the game, the order of its archives, whether they can be read |
| `find <text> [how many]` | files with that in their name, and the archives that have them |
| `layers <file>`, `versions <file>` | every archive that has the file; what changed from one to the next |
| `sizes [depth] [how many]`, `profiles` | which folders are large; what each selection takes |
| `folder <extracted folder>` | whether it is the same as the game. `--quick`: names and sizes only. `--report <file>`: every difference |
| `folders <old> <new>` | what differs between two extracted folders |
| `overwrites <page.html>` | the page about what later archives replace |
| `lost` | files that are named and not shipped |

`find`, `sizes` and `folder` take the same words for a choice of files as `--extract`:

```powershell
tools\bin\anno_asset_browser.exe --ask find "D:\Games\Anno 1800" hospital 20 --type cfg
```

**Graphics settings (Rust program only).** The menu behind the three lines has "Graphics settings", one for each game,
laid out like the game's own. It starts with what the game's `engine.ini` says; that file is only read, never written.
What is changed here is kept with the settings of this program and is seen at once in the open object. An option that
our pictures do not use yet is grey and says why.

**From which side an object opens (Rust program, from version nine).** An object opens from its front, not from one fixed
angle: a ship or cart from before its bow, a building of either game
from the view that shows the most, with its doors and where its carts leave (Anno 1800: from v0.0.10; v0.0.9 shows many from the back). The journal says the angle and the reason.

**Export GLB (Rust program).** The file shows the object as it is picked in the view: what it plays, its state, the detail
level, the ship and the height of the ground. "Open in Blender" always hands over the object as the game has it.

| Folder in `rust\` | What it is for |
|---|---|
| `app` | the program without Python: window, main loop, drawing, camera |
| `render` | draws a model with OpenGL: shaders, materials, order |
| `files` | archives, models, textures, assets and names |
| `effects` | film camera, assembling, breaking, falling, dust |
| `crowd` | people, holograms, layers, the pieces of a model |
| `cloth` | sails, banners and flags of both games |
| `picture` | what the Python viewer needs for each picture |
| `bridge` | guards the calls from Python: an error there cannot close the app |
| `screen`, `research`, `binja`, `binja-host` | tools for developers, not part of the app |

To build and look at a model with the new program (Rust 1.101; nothing is downloaded). The build folder stays outside
the project:

```powershell
cd rust
$env:CARGO_TARGET_DIR = "$env:TEMP\anno-rust"
cargo build --release --offline -p anno_app
& "$env:TEMP\anno-rust\release\anno_asset_browser.exe" --model "C:\Program Files (x86)\Steam\steamapps\common\Anno 1800" data/graphics/buildings/residence/residence_tier05_01/residence_tier05_01.cfg
```

Setting `ANNO_NO_RUST=1` makes the Python app do without the libraries, to compare. What is done and what is open:
`docs\shared\plans\show-effects-polish.md`.

---

## Layout

```
anno-rda-extract\
  launcher.cmd               launcher choice: GUI or console (Windows)
  launcher.sh                launcher choice: GUI or console (Linux/macOS)
  anno-rda-gui.cmd             double-click GUI (Windows)
  README.md                    this manual
  AGENTS.md                    rules for everybody (and every AI agent) who changes the code
  .gitignore
  app\
    anno_rda_extract.py        the reader/extractor (stdlib only)
    anno_rda_gui.py            Tkinter front-end
    anno_asset_browser.py      archive-backed preview/dependency browser
    mesh_viewer.py / gl_viewer.py interactive GPU preview + fallback
    rdm_animation.py           animation-only RDM reader
    glb_animation.py           animation merge into skinned GLB
    debug_tools.py             structured log and diagnostics report
    rust_*.py                  calls to the compiled libraries
  rust\                        the Rust side, one folder per area (see The move to Rust)
  scripts\
    windows\rda-extract.cmd    CLI passthrough (Windows)
    windows\console-menu.cmd   numbered console actions (Windows)
    linux\rda-extract.sh       CLI passthrough (Linux/macOS)
    linux\anno-rda-gui.sh      GUI (Linux/macOS)
    linux\console-menu.sh      numbered console actions (Linux/macOS)
  presets\
    windows\                   one .cmd per action
    linux\                     the same actions as .sh files (one per Windows preset)
  tools\
    bin\texconv.exe            DDS converter for preview fallback (MIT, Microsoft DirectXTex)
    bin\rdm4-bin.exe           RDM-to-GLB converter
    bin\anno_*.dll             the compiled parts of the app, built from rust\
    bin\README.txt
    dev\                       tools for whoever works on the project: its README.md says which for what
    blender-addons\io_annocfg\ bundled Blender add-on
    blender-scripts\           what the Rust program runs inside Blender
  tests\                       regression suite
  docs\
    README.md                  index: what is where, and where to write
    shared\rules\              rules for agents and the code standard
    shared\plans\              engine work plan
    shared\fixes\              fixes and open issues, one file per topic
    shared\engine\             engine and game-data findings, both games
    shared\audits\             how the Python app is built
    anno1800\  anno117\        findings for one game only
  logs\
    debug.log                  rotated application diagnostics
  reports\                     generated output only
    overwrites-<game>.html     generated report
    overwrites-<game>-diffs.html
    overwrites-<game>-images.html
  out\<game>\                  default extraction folder (created on demand)
```

Nothing is installed and nothing writes to the game folder. The only generated files are under
`out\`, `reports\` and `logs\`.

The app's settings are the one thing kept elsewhere, see Settings above.

Whether a game names files that it does not ship, asked from the project root:

```bat
tools\bin\anno_asset_browser.exe --ask lost "<game folder>"
```



