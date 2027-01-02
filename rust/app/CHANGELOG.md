# Anno Asset Browser release notes

Check the title bar or run `anno_asset_browser.exe --version` to find your version.
**Help → What's new** shows the notes included with your build.
Changes under **Not released yet** are available in development builds.

## Not released yet

### Added
- In Anno 117, open **View → Noria preview** on a supported water wheel to
  inspect wheel motion and channel position. **Reset preview** clears both
  choices. They apply only to the preview.
- Use **Back** and **Forward** in the asset toolbar or the **Asset** menu.
  Use **Asset → Close asset** to leave a single preview.
- Use `--steps` to record how long the browser spends opening a mod. The
  developer tool `anno_bench mod-times` ranks the slowest steps and compares
  two runs. Normal browsing leaves this tracing off.
- In a window tour, add `timeout 300` immediately before a slow export
  to give that step up to five minutes. Later steps keep their usual limit.

### Faster
- Mod previews check references faster in large ZIPs. The browser reuses the
  open archive while scanning and still checks each file against the selected
  game and the active mods.

### Changed
- **Lighting** shows which profiles use game or studio lighting. Press **R**
  to switch profiles when you're viewing a model. **Reset studio settings**
  restores the studio controls without changing the time or the asset's lights.
- **Whirlwind assembly** follows the incoming pieces in a rising arc.
  **Explosion** holds the building in frame as it breaks apart.
  **Structural collapse** follows the falling pieces toward the ground.
- **Volcanic eruption** in Anno 117 goes straight to the crater approach
  on first play. You can still take control of the camera during the show.
- **Parts** and the selection card use the same name for each portrait
  part. Expand the card to check the original mesh and material names.
- Open **☰ → Mods and external files** to choose a CFG, ZIP or unpacked mod.
  The menu now names the two comparison tools and the command to close a preview.
  The extraction, game, log and help menus describe what each action does.
- The 3D viewer groups commands under **Asset**, **Shows**, **Lighting**,
  **Sound** and **View**. Use **Build mode** to place assets and **Preview
  chain in 3D** to see a production chain. Existing tours can still use the
  previous names.
- **Tools** and **Extract** make room for search fields and options at larger
  text sizes. The new option labels keep your existing extraction settings.

### Fixed
- Anno 117 reflections skip the comparison with the previous frame when
  the viewer has no usable frame yet.
- If you select **A** and then open an opaque texture, **Images** returns
  to **All**. The preview and copied image keep their colors.
- Open a texture while **Images** is still loading and press **Esc** to
  return. The remaining thumbnails now finish loading. A late full-size
  image can no longer replace a thumbnail. Press **Esc** again to return
  to **3D** without an extra keypress to clear focus.
- Lighting diagnostics now show the correct value beside each label. Both
  games explain when **Lighting → Anti-aliasing** overrides the selected
  quality level. In Anno 117, TAA also requires game lighting.
- Anno 1800 no longer inherits the angled grid from Anno 117. **G** appears
  beside the grid option the shortcut will select next.
- Moving through the clock field without editing it keeps the day advancing.
  **Advance time of day** is disabled when the clock cannot run.
- Loose fragments can bounce and turn when they hit the ground. Small
  chips start at recorded collisions when the show has contact data.
  Without a collision recording, falling pieces settle independently
  instead of all turning onto their thinnest side.
- At 100% **Explode**, double-click a part to bring it into view even
  when zoomed in. Press **Esc** to return to your previous view.
- In **Layers**, the floor count excludes the base, which stays in place.
  If you have isolated a part, the browser now tells you how to return.
  A blocked floor shortcut leaves a running show alone.
- A slow frame between clicks no longer turns a double-click into two
  single clicks. You can also select different part labels in quick succession.
- Debris that finishes loading late now catches up with the show.
  Closely spaced frames saved with `--sheet` keep distinct filenames.
- Starting or replaying a show no longer shakes the model, flickers its
  lights or kicks up dust while the camera moves into position. Switching
  shows clears the previous impact. Earthquakes still shake during the action.
- **Explode** and **Explosion** no longer slice character portraits into
  building floors. Portraits separate along the model’s mesh boundaries.
  Smaller details move with their parent piece.
- Clicking an asset selects that row even if opening its preview moves the
  list. Drag to select a range, or use Ctrl-click and Shift-click.
- **Blender render** now belongs to the asset and game or mod that produced
  it. Closing the asset clears the preview. Switching to **Thumbnails**
  selects **Images** and keeps the render available for the same asset.
- The preview toolbar highlights one view at a time. Choose **3D** to
  return to the model. Choose **3D** again to reset the camera.
- Anno 117 logs distinguish an empty crowd file from a read or format error
  and identify the affected `.bfg` file.
- **Close mod preview** works while the browser is opening a mod. A late
  result can no longer reopen a canceled preview or switch you away from
  Tools or Extract. Closing a loaded mod restores the previous game asset
  if it is still available.
- Opening another asset after going back immediately clears Forward.
- **Clear filters** keeps your search and list preferences. Pressing Escape
  in a filter field discards that edit without stopping an extraction.
- On shorter screens, page through graphics settings with the mouse wheel,
  arrows or Page Up and Page Down. Restoring quality settings leaves V-sync alone.
- Opening a mod starts the asset list with the files it supplies and the
  assets it changes. Switch to the full list to browse the game alongside it.
- A mod that only replaces files, such as Taller Needs List, can now select
  the correct game by matching paths in the original game archives.
- When a mod opens a report automatically, **Close mod preview** returns you
  to **Assets**. A page you chose yourself stays open.
- Open a single-volume ZIP64 mod directly, including packs with more than
  65,535 entries. The browser reads files on demand and checks their CRCs.
  Split archives and individual files over 1 GiB are unsupported.
- Anno 117 installed-mod lists and dependency checks skip loose ZIPs, including
  archives in collections. Select a ZIP explicitly to preview it. Anno 1800
  still considers local ZIPs when scanning for installed mods.
- Anno 117 mod patches can now read paired material names in base CFG files.
  The Egyptian mud decal and both Mausoleum examples reach the requested
  change. An unmatched selector still reports that it found nothing.
- Shared patch reports omit absolute paths pasted into the search box.
  Settings comparisons hide local folder labels on either side. Review
  the contents of files and relative paths before sharing a report.

### Checked
- Azure’s All-in-One Decorations v1.1.0 for Anno 117 opened as a ZIP64
  archive. The reader indexed all 119,352 files with no refusals.
- Nine isolated Anno 117 cases covered missing targets, missing selectors
  and applied changes. The file tests passed 580 cases with 230 ignored.
- Five focused report tests passed. The normal Anno 1800 and Anno 117
  sample pages matched the originals apart from their timestamps.

## v0.0.21, 2027-01-01

### Added
- Open a mod, ZIP or model file and the sidebar shows its name. Hover for
  the path. **Back to game** returns to the original catalog.
- Help > Check for updates compares your version with the latest stable
  release on GitHub. If a newer version is available, you can open the
  release page to download it. The check runs only when you ask.
- Anno 1800 chain layouts can add Small Warehouses. Info lists the
  number of producers that can reach one by road. The log lists their costs.
- In an Anno 1800 scene, Info checks whether painted rails connect a
  station to another stop. A gap can break a route even if both ends fit.
- With terrain off, the full Anno 1800 Electricity chain lays tracks between
  the Small Oil Harbour, refineries and power plant.
- With terrain visible, choose View > Use another island's ground to try a
  different island in the same region. Turn it off to return to the first.
- The log now reports missing island tint pages and names the first file
  that could not be read.

### Changed
- Graphics settings explain how presets affect field workers in both
  games and optional characters in Anno 117. Point to a grey setting
  to see how the viewer uses it.
- New profiles open objects without playing a random show. You can turn
  random shows on under Appearance or Show. Your saved choice still applies.
- On dry ground, generated Anno 1800 chains leave out stages that require
  a shore or water and explain why. Turn off terrain for the full layout.
- Loading a manual Anno 1800 scene clears the previous chain's carts and
  warehouse report even when the buildings and streets match.
- In automatic Anno 1800 layouts, a cart needs a road within its producer's
  reach. The viewer tries a shorter connection and reports missing trips
  in Info. It checks where the road touches the building's occupied
  tiles. A rerouted cart starts at that edge. This covers one road type.
- In Anno 1800 Build mode, a newly placed woodcutter now starts with clear
  ground. Trees appear as time passes. Saving the scene keeps their age.
- Anno 1800 production chains with working woods open with the trees
  visible. Switch them off or on under View > Work area and trees.
- When an Anno 117 production chain cannot find a matching field boundary,
  the log now names the field module and explains why the crop is missing.

### Fixed
- Changing a preset or using As in the game now refreshes the preview
  even when only Feedback Quality or Crowds changes.
- In Anno 1800, switching Ground while a chain loads keeps the latest
  chain and its chosen ground. An older result can no longer replace a
  newer scene or appear after you switch games.
- In Anno 1800 shows, the attacking airship, guns and rubble now receive
  the scene's sky lighting and surface settings. The airship over the
  Hospital could appear almost black.
- Switching games or reloading a mod clears the previous placement rules.
  Delayed clicks stay with the scene you were editing. Undo and loading a
  saved layout cancel outdated clicks.
- If a preview fails to load, selecting the building again retries it.
- In Anno 1800, nearby copies of the same building can play their own
  ambient loops even when other copies are grouped farther away.
- The Anno 1800 preview checks grass and flower clumps for overlap with
  streets and tracks at each available level of detail.
- The Anno 1800 chain preview checks the island under ordinary buildings,
  fields and streets. If the layout crosses unsuitable cells, the viewer
  looks for a place on the same island where these footprints fit.
- Toys can now open on New World terrain. When a large square of dry land
  is missing, the preview tries the layout's actual size on islands in
  the same region. It can also read construction maps stored in blocks.
- The Anno 1800 work grid follows the building in your hand as you move it.
- In Anno 1800 Build mode, tracks drawn to a matching entrance continue
  inside the building. Separate parallel tracks keep their connections
  when moved, rotated or saved. Drag across existing rails to join them.
- Buildings after the fourth can contribute their own sounds to a scene.
- If sound output fails, the viewer reports the failure. Turn Play sounds
  off and back on to retry without reopening the scene.
- In scenes with buildings, Plant trees now sends the trees to the 3D view.
  They stay in the scene when you change viewing options.
- With work areas enabled, ground now extends under the work tiles. The grass
  check follows the street grid even where it starts between building tiles.
- In Anno 1800, a road through a woodcutter's work area keeps generated trees
  off its tiles even if no cart travels along it.
- The PNG reader preserves transparent pixels in 8-bit RGB images with a transparency
  key. The comparison tool now reports changes in opacity even when every color matches.
- Anno 1800's New World cattle farm can use all four pasture appearances.
  The viewer used to miss two filenames inherited from the base pasture.

### Faster
- Build mode reuses a preview reader for repeated placements and skips
  superseded previews. Unmodified game catalogs can reuse a complete set
  of surface settings when rebuilding a scene.

### Known problems
- Opening a new model and rebuilding the scene can still take time.
  Some buildings only have sound in certain working states.
- Chain terrain checks cover construction areas, height and rivers.
  Special slots, coastlines, occupancy and street permissions remain open.
  When the viewer cannot find suitable ground it leaves the grid visible.
- A moving cart shows a supply route. Road reach does not check stock,
  loading ramps or delivery orders. Train dispatch is still missing.
- The planting preview covers 30 minutes. The workers' planting animations
  are missing.
- The Anno 1800 mine preview lacks the separate gallery and the curved
  track up to it. Hand-built and saved layouts can still have dry piers.
- In Anno 117, 26 default production chains use 13 farms whose fields the
  automatic preview still omits. You can draw the fields on the individual
  farms in build mode. Chain previews do not use these personal layouts.

### Checked
- In 20 Anno 1800 test layouts, every supported producer could reach a
  warehouse by road. In the Toys preview on one New World island, all 14
  producers were in range. The preview left out the coastal Sand Mine.
- In a saved railway scene, Info found one connection with the track intact
  and none after the middle join was removed.

## v0.0.20, 2027-01-01

### Added
- Trees can be planted in the build mode, in every kind the game offers (Anno 1800 fifteen, Anno 117 three). In the picture they are still marks.
- The building's card shows three more numbers of the game.
- Anno 117: walls and hedges keep their outline while you lay them.
- Anno 117: walls, palisades, hedges, garden walls, colonnades and aqueducts from the build menu stay where they are laid, with corners, branches, slanted runs and ends, each with the pieces of its own kind. They vanished before.
- Anno 117: a gate that is laid in such a wall stands in it, turned along it, with the wall closed on both sides. The gate of the hedge is an opening between two hedge ends: that is how the game ships it.
- Anno 1800: sounds come from up to eight speakers, as the game sets them. Not heard on more than two.
- The style check of a mod also says how many people, particles and sounds an object has for each tile of ground, beside the game's own buildings of its kind, and whether the pictures of small props have the game's format and sizes.
- Blender: pools, pits and docks are open (the picture on the ground ends at the hole). People walk their whole way around a building with their movements, as in the window.
- A quay of Anno 117 opens with the walls along its edge, with corners and posts, also around holes, notches and slanted sides.
- A scene with streets has them in its GLB and in "Open in Blender", in both games. A quay or a ground pattern of Anno 117 goes into the GLB too.
- When a wrecked building stands again at the end of a show, one hears the game's own sound of a repaired building.
- Build mode: a street that you lay is drawn with the game's own pieces, with its bends, ends and crossings, in both games. They stay when the build mode ends, and a loaded scene shows them.
- A production chain has its streets: the dirt road, or the street the game takes first in that region, joined at crossings and leading to each door. You can add to them, take tiles away, save and undo.
- Blender: what the games draw as long ribbons (waterfalls, sprays, sparks, molten metal, tall flames) is in the file and moves at every frame of the timeline, forward and backward. Until now it was left out and told so.
- The ground of a work area has the game's grass, bushes and flowers, in both games, as thick as the game's files say. They stay put in the shows.
- Build mode: while a street is pulled, the line at the bottom says its length and its price in the game, for example "9 new tiles · 23 Coins" (Anno 1800) or "11.0 tiles long · about 55 Denarii" (Anno 117). Only what is new is counted.
- Anno 117: around a building with a free work area stand the things that the game puts there (hives, ponies, cockles, hippos ...), and its workers walk from one to the next, work there and go home. The apiary has 8 hives and 2 beekeepers.
- Build mode: Shift+drag with an empty hand frames buildings and streets; C copies them, M moves them, R turns the whole group.
- Build mode: a field, wing or enclosure from the list goes to a building of its own that stands there and belongs to it.
- Build mode: one hears it when a building may not stand there, is taken up, turned, put away or clicked, and when a street gets a way point; in Anno 1800 also for a copy, a moved building that is set down or put back, and a way point taken back.
- A saved scene keeps its streets, also when it is a chain. View > Work area and trees also works for a scene.
- A quay, ground pattern or landscaping pattern of Anno 117 opens as an area laid from its pieces, no more as a single tile.
- Mods: a mod that needs another mod tells which one is missing and whether you have it installed (both games). A mod that only changes which trees grow opens on the building that plants them. A mod with nothing to look at says what it changes in the game.
- Anno 1800: 52 looping sounds begin somewhere else each time, as in the game.
- Blender: an object arrives with its smoke and steam, every movement as an action of its own, its sounds as speakers that play with the timeline, depth in stone and brick, rooms behind windows, and what stands only by night in a collection "By night".
- A scene file keeps its streets. Sounds for ten more moments of building: refused, moving, moved, given back, turned, copied, left, selected and pulling a street.
- How much ground each lumberjack, hunter or beekeeper has left beside others, and what it makes of it.
- With the work area on, Anno 1800's hunting cabins have game about them: a hunter comes out, looks for an animal, goes up to it, shoots, and carries it home.
- Those who gather from trees that stay (the cherry and coconut planters of Anno 1800, the date palms of Anno 117) go out to them, and the trees are not cut.
- View > Inspect > "Sharpness of its pictures" and "Brightness beside the game's" show on the building which of its pictures stand out: green like the game's, blue blurred or darker, orange sharper or brighter, grey not compared. The first time in a game this takes a minute or more.
- A double click on a line of the messages opens the file that it names; in the report of "Compare its style with the game's" it opens the building in the colours that show what the line says.
- View > Build on one ground: streets, rails, quays and canals are pulled tile by tile. Anno 1800: one bend, around buildings, way points with Shift, areas for quays. Anno 117: with right angles; walls and hedges too. Right-click takes back, Ctrl+Z undoes.
- A click on a building there opens a card with its name.
- "← Dependencies" leads from a picture back to the building's table.
- The style colours say why no picture of an object was compared (a mod that brings only part files uses the game's own pictures).
- "Build on one ground": a building that you take away gives way, breaks and comes down with dust; the paving goes last and the neighbours stay. In Anno 1800 with the game's own sound.
- "Build on one ground": copy a building that stands (C) and move it (M); Undo puts it back.
- A saved production chain comes back with its carts driving, in both games.
- Anno 117: "Arrange scene" turns a building by 45 degrees where the game lets it stand so.
- By the word `--land` a building opened alone, or a whole scene, stands on the ground of its region, in both games (the switch in View follows).
- Beside a mod's building now stand the game's buildings of its own kind: beside a winery the Vintner first.
- The style report says beside each remark how many of the game's own buildings get the same one: "(2 of 287 of the game's own get this too.)".
- "Add to scene" takes a farm with its fields and modules, as the game ships them or as you laid them out. In the scene the farm is one thing: one line in "Arrange scene", moved and turned around its building, removed and saved whole.
- Anno 117: 69 rows that were missing in the list, with their names: 39 ground patterns (the quay, mosaics, marble tiles), 15 landscaping patterns (gardens, forests, flowers) and 15 drawn fields (wheat, vines, olive grove).
- A mod that only changes the game's settings is read: what it adds stands in the list by name (a mod with 37 quay patterns shows all 37).
- View has a switch for the ground of the region.
- More > Inspect > "The game's kit of its region" lists the textures the buildings of a region share, and "Buildings that use this file" who uses one.
- "Open in Blender": plants, grass, fields, river plants and rippling cloth of both games move in Blender by the game's own wind.
- "Open in Blender": an empty "Night" in the scene lights the windows; gusts are brighter and small waves move.
- "Open in Blender" and the GLB export carry the numbers that say at each corner how wind and ground move it.
- Anno 117: a street goes round a bend in one smooth curve, as in the game. Before, straight pieces left notches there.
- Trees that are painted into a scene stand there full grown, each on its tile, in the kinds of the game, turned and sized differently; the ground lies under them and small plants grow round them (both games).
- Anno 1800: rails are laid as in the game: straight, bend, T, cross, end, a single tile, and a track that crosses a dirt road or a paved street. Two tracks pulled side by side stay two tracks.
- Anno 1800: the panel of an object says what influence it costs and what it costs while it is paused. Skins have the name and the text that the player sees (both games).
- The build window shows kinds of trees and animals by the game's own name ("Turpentine Trees") where it had a file name.
- What did a patch change? Tools > Look inside the archives > Find a file has the button "In patches": type a word (aqueduct, wall) and a page opens that says patch by patch, the oldest first and each with its date, which files with that word in their name it replaced, added or took away, and for texts which lines changed. With nothing in the field the page tells every patch, with a search field; a change shows its first 60 lines and says how many more there are. The same change in many files is said once, and files that were only stored again with the same bytes are named apart. The page is one file that you can send on: no folder of your PC stands on it. In a terminal: `--ask patched <game folder> [word | all] [archive] [--report <to.html>]`.
- What did the game's settings say before? In a terminal, `--ask settings-changes <game folder> <older> [word or number] [--report <to.html>]` tells which assets are new, gone or changed since an older assets.xml, each value with the old and the new one; what many assets share is said once. "Older" is a file, a folder that has one, or an archive: Anno 1800 keeps 25 versions of its settings (`data31.rda..data32.rda`), Anno 117 keeps only today's, so there it needs the settings of an older version from you. It also compares the lists of names (datasets.xml), the templates, the defaults (properties.xml) and the English texts where the older version has them, and says once where a part looks like it only got a new name.
- `--mod <new folder>` with that question writes a small mod that puts the old values back. It is never written into the game's folder or where a game takes its mods from.
- For testing: with `--as-window` a show drawn by `--check --show` begins when the film camera is there, as in the window.
- Anno 1800: one hears people speak near markets, mines, farms, harbours and homes, now and then, in the language that is picked (English, French, German or Russian), as in the game.
- Anno 1800: many equal buildings close together are one fuller sound from further away, with the recording the game has for that; who comes near hears the nearest one alone. Such a group can also be quieter than one building alone (the Beekeeper, by up to 27 dB): that is the game's own recording for the group.
- For who decodes the games: the research tool writes one value out as one whole formula with the tag each part comes from (`whole`), tells who runs a function as a tree (`up`), checks a doc against today's program (`confirm`), finds our addresses again after an update of a game (`rebase`), and lists every setting of both games (`settings`: 12,056 of Anno 1800, 15,298 of Anno 117). It also finds a game that Ubisoft Connect, the Epic launcher or the game's own installer put on the computer.
- For who decodes the games: the research tool tells what an update of a game changed, function by function (`changed <old exe> <new exe>`; not tried yet on two real versions of a game), puts the calls of a function together by what they hand over (`callers --by`), and names the number a group of settings has in the code (`group`). One list names every place in the games' programs that our notes explain, with what each note still lacks (`register`, `docs/<game>/engine/names/REGISTER.tsv`).
- Anno 1800: an object that the game counts for its surroundings (industry, homes, fields, harbour, culture) has the quiet noise of such a place behind its own sounds. It follows the camera: the more of the picture is industry, the more one hears of it, and it fades over when that changes.
- Anno 117: the torches that riders and warriors carry at night are in the GLB and in Blender, with their lamp and fire, in the collection "By night".
- Anno 117: between a slanted street and a house lies the paving that the game puts there, instead of a gap of bare ground.
- Rails and streets that lie beside older ones of a scene are joined with them only where they were pulled together.
- Anno 1800: the ground under a building shows the small plants that its island has of its own, besides those that come from the brushes.
- "In patches": an XML file of a game (.cfg, .ifo, .prp and others) is compared as what it means, not line by line: each change is the path of a part with its old and new value. Blanks and how an end is written are no change. Files where only a version stamp, digits after the sixth or the order of differently named parts changed stand in lists of their own, so what really changed comes first.
- "In patches": beside each patch of Anno 117 stands the version its name seems to mean, for example "(reads as 3.0.2)"; the page says that the archive itself does not say so.
- "In patches": a report whose name ends in .json is the bare data of the page, for the tools of modders. Where lines were left out, it says how many.
- Anno 1800: most outdoor sounds have the second, thinner echo copy that the game adds; such an object is 0.3 to 1.8 dB louder. Sounds can come from up to eight speakers.
- For who decodes the games: the research tool finds every text with one of several words and the code that uses it (`texts`), and writes proven names of fields into its formulas (`docs/<game>/engine/names/FIELDS.tsv`).

### Changed
- Build mode help explains that right-click removes buildings from the current scene.
  This action has no effect on your in-game stock.
- The research tool suggests spelling corrections and explains why it rejected a
  field. Ambiguous fields keep their numeric offsets. Unreadable field lists now
  produce an error when requested explicitly.
- The developer tools reject extra field paths, invalid screen timings, and video
  sizes or bitrates the encoder cannot represent. Film output reports skipped frames
  when numbered scene folders take priority.
- The benchmark reports an incomplete memory test as a failure. Empty measurement
  lists, zero repeats and nonfinite limits are rejected.
- Anno 1800: a crowd of the same sounds no longer piles up. Each kind has a limit in the game's sound files (7,566 of 20,896 sounds); when more want to play, those that count least go, as in the game.
- Lines on the ground show only the part of a street that is being pulled, and streets of which the game itself draws nothing (12 kinds of Anno 1800, like the ground under a bridge).
- A chain that was saved before streets were kept has them after loading.
- Opening a mod that only changes settings says which entries of the game it changes, at the top of the messages, in place of "nothing in it can be seen: only settings" and of lines about 0 files.
- After opening a mod that changes objects of the game its object stays in front; what it changes stands in Menu > Logs > Extractions and checks.
- A farm opened with its fields shows the most compact of the arrangements that the game ships for it, as in a production chain, and no longer the first one, which could have notches and tails.
- The 15 street kinds of Anno 1800 that the game itself draws no ground for say why.
- The sounds of building left the lists of More > Inspect. Of Anno 117 those for a copy, a finished move and a way point taken back stay there: what plays them is not proven.
- A building that is taken away goes as in its game, in both games, and the building beside it stays as it is.
- Anno 117: the farms of a chain take the shipped arrangement of fields with the shortest outline (bread and porridge have no tails and notches any more; olives, grapes, celtic wheat and flax stay as they were).
- Carts, field hands, tractors, woodcutters and hunters no longer turn on their heel at every corner: carts start slowly, brake before they stop and drive round the bend, each game by its own numbers.
- In a production chain the carts share their ways, every tile a cart drives over is planned as street, and carts go round quays.
- About 16 sounds of actions left the Sound menu; what no action plays yet stands under More > Inspect > "Sounds of what does not happen here".
- The style report makes far fewer remarks on buildings that are the game's own: large surfaces are compared with large ones of the same kind of building, and scraps such as ropes no longer count like walls.
- The ground of a region ends softer, and the grid's lines stop before it.
- The style report only tells, and no longer blames, a building that does not glow at night or lacks a sequence where more than one in ten of the game's own of that kind lack it too.
- "Road", rails and trees of the build menu say that they are not built by hand yet, and nothing hangs on the mouse.
- Anno 117: when a building is taken away in the build mode, its ground, cloth, lamps and smoke stay for half of the time and then fade, as in the game. Where a building only fades (both games), these parts stay for half of the time and then go, slowly first.
- The fields, pastures and sties that a chain lays beside a farm get their look by the rule of each game, and the square ones are turned by it too: the Pig Farm has five different sties.
- The sound of a repaired building left the Sound menu's "Sounds of what does not happen here": one hears it when a building is repaired.
- Build mode: the frame you pull over several buildings, and the borders of those it chose, have the colours of the game's own move tool: green in Anno 1800, orange in Anno 117.
- "Versions" of a file and the page of patched files have one limit for a text that is compared line by line (2,000,000 bytes); a larger one is named and not compared.
- Chains: where the game says how many modules a building needs to work at its best, it gets so many, and not the most that may be built.
- Build menu: a building that has an icon for that menu alone gets it (8 houses and others of Anno 1800, 41 buildings of Anno 117); its card keeps the usual one.
- Anno 1800: a goods train opened alone comes with the ten wagons of a full load; the game gives it 3 to 10 by what it carries, and its facts say so.
- Anno 117: who leads a troop stands at its head. Open the officer and his soldiers stand behind him; open a soldier and the text says which file leads the troop. War machines have no leader, as in the game.
- Anno 1800: a building that clears its ground in the game (the timber yard, for example) has no small plants on the free tiles of its work area when that area is shown with its trees. Shown without its work area it keeps its grass and small plants. Anno 117 is as it was.
- Anno 1800: the card of each of the 777 ornaments tells its own text instead of one general sentence.

### Fixed
- The camera keeps an off-center building in view when a show starts. On an
  Anno 117 wheat farm, the earthquake could zoom past the building and leave
  the camera unusable for later shows.
- The developer queue gives unattended viewer runs their own settings and cache
  when they would otherwise use the default profile. The comparison tool now
  reports opacity changes separately for RGBA PNGs and TGAs with alpha.
- In “Shelled from far away”, the camera pulls back smoothly toward a distant
  gun and reaches it at the original time.
- The research tool rejects slot numbers that would overflow and point to a
  different slot. Conflicting names stay disabled when moving a field list
  to another build.
- In both games, daylight advances at 0.1× speed and holds steady when paused.
- The research tool handles the smallest signed 64-bit value and can locate
  a missing serializer by its unique slot and matching text. We verified all
  137 Anno 1800 field rows against the same game build.
- Blender: saving a building with many people could take many minutes.
- The Blender check said OK when a model or prop could not be read; now it names it as missing. Windows no longer shine in a plain import with an invented strength; "Open in Blender" lights them as the game does.
- After a mod of trees was opened, "Work area and trees" stayed on for every object after it. Now what was chosen before comes back with the next object or scene.
- A mod of Anno 117 that only changes settings was laid over Anno 1800 when that game was chosen, and nothing of it was found.
- Anno 117: the giant dromedary opened as an empty place; now one sees the animal.
- Anno 1800: smoke and flames that play once, and that somebody carries who comes into sight later (torches of rioters), begin with that person instead of when the object is opened.
- A show on a plain piece of ground (plazas of Anno 117, a quay of Anno 1800) no longer loses the camera, which left the picture empty. After "Lifted off" and "Swallowed" things come back sooner.
- Build mode: Esc or "Put it away" empties your hand first; Esc again, or Done, ends building.
- "Shelled from far away" on something very small (a person, a newspaper) no longer whirls the camera around.
- "Floor by floor", "Raining down", "Clockwork" and "Growing" on flat things (fields, plants) begin when there is something to see; after "Lifted off" and "Swallowed" a flat thing comes back from inside the picture.
- Mods: a mod that only changes the game's settings opens on what it changes (Natura Animalia opens on its peacock) and says how many entries it changes; a mod with many files opens on its building, not on a railing; a great building opens finished, not on its building site.
- Blender: lamps were 683 times too weak; furnaces, street lamps and braziers light what is around them now. No grey balls on people.
- In a production chain no building is drawn into the one beside it any more (counted over all chains: Anno 117 60 pairs before, Anno 1800 393; none now).
- In a production chain of Anno 1800 the timber yards, hunters, charcoal kilns and tree planters each have their own free land (58 had too little, 24 shared tiles; none now).
- The animals and people on the fields of a farm are no longer the same on every field moving in step.
- Anno 1800: two carts that stood across each other's way could hold each other up for ever.
- The railway in the chain of the oil could not be taken in hand.
- While one builds, typing in the search no longer puts the first building found into the hand: a click or Enter takes it.
- Ctrl+Z makes a changed chain a chain again, with its name and carts.
- C, M and clicks take a building also by its roof.
- A missing Blender file counts once.
- The Grain Farm is no longer called "Simple Well" in the card and the recent objects.
- Anno 117: the lava rivers around the volcano are back (they were missing since 2026-12-29).
- In a collapse, chimneys, window frames and gables fall with the piece they stand on, and nothing hangs below the ground.
- A mod that names a file outside its own folder ends with "Ended with problems" and names the file.
- A style report asked for after a new version was installed no longer takes the old version's measurements.
- A building of Anno 117 that stands at 45 degrees no longer turns straight when you pull it in the picture.
- A mod whose settings file holds a remark written `<!--> ... -->` is no longer refused (one flagship mod made 12 of its 101 changes).
- The house of the start page no longer stands in the view while an object opens: the view stays empty until the object is whole.
- Anno 117: buildings turned by 45 degrees keep to the grid when a row is placed.
- In the text view of a settings file, a remark written `<!--> words -->` is shown as one remark.
- Anno 117 mods: of some mods only the props were seen and the building was missing (its material says opacity 0, which the game does not use there).
- The Blender add-on's import no longer loses pictures of which only a smaller copy was made when Blender saves.
- A portrait of either game opens facing you, seen as the game's own camera has it, instead of from the side. The home key brings that view back, and after a show the camera glides back to it.
- Two long bars stood out of Hannah's back, and smaller ones out of three more portraits of Anno 1800.
- "Blown up, bullet time: flown through" showed an empty picture for seconds on some small and low models (a pig pasture, fields, a silo). The camera now takes its way between the pieces as they are seen, or goes around the model. In three of 120 objects one still sees little for a moment: a guest at the picture's edge, a board right before the camera, a bare floor.
- Anno 117's streets are whole at every corner: sharp bends, slanted crossings and side streets, zigzags, squares and streets two or three tiles wide; where corners meet close by, the pieces follow the game's own rule. Before, many of these had bare spots, and the plain corner lay a quarter turn wrong.
- Anno 117: no thin dark lines between the pieces of a slanted street any more.
- The ground of a scene lies under its streets too, and grass, bushes and flowers grow everywhere on it (with buildings of an odd and an even size side by side most of them were missing).
- Anno 117: the grass round trees has its soft edge again.
- Anno 1800: the oil wagons of a goods train stand behind the engine at the game's distance, also with its skins. The plain engine no longer shows the seven wagons of an old object.
- Anno 117: an object without a base no longer takes values from the game's test object with the number -1.
- "In patches": a file that is called a text and holds other data says so; a name with three dashes or more no longer breaks the remark in the mod that `--mod` writes.
- Anno 1800's chains with oil or gas (electricity, fuel): each refinery has its oil pump beside it and each gas mine its gas pump. Before, they stood alone.
- Where the film camera comes down to a field, a roof or another flat object, it slows down softly. Before, it stopped sinking from one picture to the next.
- For mods: a burning hole in a building whose model holds a broken number no longer ends the program.
- A street of Anno 117 that goes round a bend is whole in an exported GLB and in Blender. Its bent pieces were missing there, so the street had holes.
- "Street life" in the graphics settings did nothing. Now it sets how many people and animals are out, as in each game. Anno 117: 4, 8, 14, 16 or 21 hands on a farm's fields by the level (before always 14), and below High some of those who stand about stay away. Anno 1800: 2, 5 or 8 hands on a potato farm (Low, Medium, High and above); who stands about is always there, as in the game.
- Anno 117: an aqueduct stands at the height of its settings (2.8 or 4.3 above the ground) and no longer lies sunk in the ground. It no longer wears blurred grey patches on top; that dirt lies at the foot of its pillars.
- "In patches": a changed attribute and another order of the entries of a list (for example two materials of a .cfg that changed places) were told as no change. A row of bare values (the heights of a map) tells the stretch that differs.
- "In patches": the page of everything in one large patch and the listing of all files were 168 and 202 MB and opened in no browser. A very general word now gives the first 60 lines of each change and how many more there are (Anno 117's patch 3.0: 2.9 MB); a narrower word gives every line.
- In the shows, the soil of a farm's fields and the paving of a chain no longer fly away in square plates; only the crops, the fences and the buildings go.

### Faster
- The first object after the start opens about a second sooner, because its ground is made behind the start page (Anno 1800 2.9 to 1.9 s, Anno 117 2.8 to 1.45 s). It costs about 200 MB of memory at its most.
- The window goes on while the program reads what a mod changes.
- Shaders are built once and kept in a store of the program's own: 2.5 to 3.6 s at the first opening after an install, 60 to 110 ms from the second start on.
- The ground of a work area is kept between openings: the same building opens again in 1.2 to 1.4 s (1.5 to 2.3 before), an Anno 1800 farm in 0.5 to 0.7 s (2.7 to 3.5 before). It costs 0.3 to 0.4 GB of memory.
- The first object after a start opens faster where the graphics driver keeps no shaders: the program keeps them itself (measured in Anno 117 with the driver's store empty: 17.6 s before, 7.4 to 9.6 s now; the second object is unchanged).
- The style report on a mod: about 24 s the first time and 8.5 s after that, where it took up to three minutes.

### Known problems
- Some tree scenes report falling trees without a matching worker.
- Research across different game builds remains unverified.
- "In patches": the two large pages were measured but not opened in a browser yet. Where the entries of a list have no name and some of them changed too, one line says that it cannot be told which moved.
- Blender: trees painted into a scene are not in the file. A bend of an Anno 117 street with a picture on the ground (a decal) was not tried there.
- Anno 117: at the edge of the shown ground the pillars of an aqueduct are seen going on below it. Not looked at yet: the Celtic and the Egyptian aqueduct, the high ones, and an aqueduct on a slope.
- Anno 117: a street that crosses a wall gets no gate by itself. The game makes one when a street is laid over a standing wall; which gate it takes there is not decoded yet.
- Carts drive on where a tile of a chain's street was taken away. A chain that was saved with all its streets taken away has them again after loading.
- Anno 117: the painted ground of a chain can end before the street does (Hemp chain).
- Blender: trails behind a shot or a ship are not in the file (told by that name).
- The small plants cost 2 to 3.6 ms a picture at 4K in a work area. Anno 117: the loose blades of the grass are missing, and so is the grass that Anno 1800 stores in its map files.
- Anno 117: the price of a pulled street says "about": the code that rounds it cannot be read. What a replaced street gives back is not counted in both games.
- "Clockwork" and "Growing" on fields and other flat things still show only a few tips for the first 1 to 2 seconds. In Anno 117's work areas one building names a unit where a class belongs, so nobody goes there, and one has no workers.
- The walls at the edge of a laid quay are not there. A lumberjack shows a tree mod's forest only with "work area" chosen. A missing mod is not opened by itself: open both. Anno 117's looping sounds that begin anywhere are not played yet (332, named by the program).
- A laid street knows its pieces in both games, but the window still shows lines. In Anno 1800 15 of 72 street kinds have no piece for every shape; the bridges of Anno 117 ship straight pieces and an end but no crossing piece at all, so streets that meet on a bridge get none, and the small joining piece where a street passes a building's corner is not laid yet. Not in Blender: sparks and trails, the hole a building cuts into the ground, the ways people walk.
- The streets of a chain are planned but not drawn yet, so carts still seem to drive over open ground. The feet of horses and people still slide a little. Nobody taps resin in Anno 117: the game's files do not say what such a worker plays.
- With "Ground of its region" on, the ground is a hard grey rectangle in the two new inspect views.
- Pulled streets show only as lines so far, a saved scene does not keep them, and there are no slanted streets, crossings with rails or prices yet. The building card's three numbers say "not counted yet".
- The lava shows as short lumps that do not lie in the gully yet. A flat sheet stays on the ground after an Anno 1800 farm building has fallen. Small props swell while they burst (the shipped formula).
- A building that is taken away: the motion is ours for now, not yet the games' own collapse; Anno 117 has no sound for it.
- The rim of a region's ground is more yellow than the ground inside.
- The style report does not judge pictures that cover less than 2 of 100 of a building strictly, so the winery's dark grapes are not found.
- The style report still makes a remark on about one in six of the games' own buildings.
- In Anno 117, a second building clicked while the first is still landing can leave its place empty for some seconds.
- A farm in a scene has no people on its fields yet. In "Build on one ground" a building still moves alone and its fields stay.
- A ground pattern or quay opens as a single piece, not as an area yet. A mod that changes which trees a woodcutter plants is read but not shown yet.
- A bush beside a street may hang over it: the game leaves a plant where a third of its tiles are free.
- Build mode: the games also tint the chosen buildings themselves; that is not drawn yet.
- Anno 1800's rails: a saved scene does not keep yet which tracks are joined, so all neighbours in it are joined; a street pulled over rails does not become a crossing yet; the rusty rails and the crossing with a quay were not looked at.
- Two skins of Anno 117 have no name in the game's texts and show none. The parade train of Anno 1800 has no distance between its wagons in the game's settings and is not placed.
- The noise of a place (Anno 1800) counts only what stands there, not the ground (meadow, forest, coast, water), and one building alone adds little: 1.5 dB at most. Anno 117 has none of it yet. Nobody has listened to it in the window yet.
- Not looked at in a picture yet: the goods train with its ten wagons, and a troop of Anno 117 behind its leader.
- "Street life": not tried yet by choosing the level in the window while a model is open, and not measured whether more people cost time.
- Anno 1800: how long the small plants of a large island take to come was not measured.
- The echoes of Anno 1800 were not listened to by ear; three echoes (366 uses) are not played, and Anno 117 has none. Mixing sound takes about a sixth longer.
- Shows on whole farms and chains: 11 small faults stay, mostly an empty picture or a standstill of up to 1.5 seconds; the worst is 3 seconds of empty picture on one wheat farm of Anno 117.
- The new card texts of ornaments were not looked at in a picture.

## v0.0.19, 2026-12-30, about 17:30

### Added
- With its work area shown, the people of a woodcutter's or charcoal burner's hut walk out to the trees, strike at the trunk until it falls, and walk home, in both games.
- "Build on one ground": at the click a building stands there, sinks under its weight and comes up, with dust at its foot, the game's sound and a bump by its size; a pulled row lands together. The flash at that moment is the games' own.
- Open from outside the game > "Stand it beside the game's": a mod's building on one ground, in one light, between the four buildings of the game nearest to it; the camera rides round them once. "Compare its style with the game's" tells what will not work, what stands out and what fits, and "Copy the report" gives that text for others.
- Open from outside the game > "A file..." also takes a mod packed as .zip, without unpacking it.

### Changed
- Anno 117, build mode: a building in your hand looks as in the game. Where it may stand it looks as it always does; where it may not, the whole building is tinted in the red of its region. The blueprint comes only when you place plans, with lines as thick as the game's.

### Fixed
- Anno 117: a blueprint at night no longer blazes white, and the lines of the build grid are much dimmer at night, as in the game.

### Faster
- In the build mode the picture goes on moving while you take up a building. It used to stand still for 140 to 340 ms; now a single picture waits about 15 ms while the building comes, and up to about 30 ms at times and when it appears.

### Known problems
- Beside a mod's building the nearest buildings of the game are chosen by a guessed kind (the card says so): a winery stands between warehouses, not farms.
- Setting a building down: not seen in a window; the sound and the bump were not judged by ear and eye.
- In the first second after an opening an object can show a wrong shape (seen by the user at every opening, also in v0.0.18); the cause is being looked for.

## v0.0.18, 2026-12-30, about 04:15

### Added
- In "Build on one ground" the building itself hangs on the mouse: in Anno 1800 as it always looks, in Anno 117 as the game's white blueprint.
- A production chain shown on the ground is alive: from each maker a cart of the game drives along the streets with its goods to the building that needs them, is unloaded there and comes back empty. Horse carts in Anno 1800, ox carts and others in Anno 117.
- Show > Camera > "With the carts, from the first to the last", for a production chain: the camera goes with the first good's cart, looks at the building that takes it, and goes on with the next cart, to the last building.
- "Build on one ground" (Build menu page, and Scene menu), both games: what you choose in the list hangs on the mouse over the tiles of the game, green where it can stand, red where something stands. A click builds it, Shift+drag builds an even row, also slantwise, a right click takes one away. A building held a little over another goes to the nearest free place, and begins turned as in its game. The bar tells what ground the game wants under it.
- Anno 117: in "Lay out its modules" you draw the fields of a farm as in the game: hold Shift, press beside the building and pull a rectangle. It stops at the game's number of tiles; plants and fences are laid at once.
- Menu > Open from outside the game: a part file from anywhere or a modder's whole folder opens as an object of the game does (a .zip opens by command so far, `--model`; the menu follows); the program finds out for which game it was made. The card says how many files it brings, how many are the game's and how many are found nowhere, and what the mod changes in the game's lists. "Back to the game as it is" ends it.
- The viewer opens what modders make, in both games: a mod's folder or the .zip it was sent in (nothing is unpacked to the disk), with the game behind it. A mod's building has its number, its name and its place in the list, and what mods change in the game's lists counts everywhere. The game's files are only read.
- The mods you have installed can be laid over the game, in the game's own order; what you switched off in the game stays off, and Anno 117's mod options count.
- For mod authors, before publishing: what a mod names and nobody has, paths the game does not have, pictures without the .dds the game reads, models without a mesh or a material, files that nothing names.
- A style report for mod authors: what of a mod will not work, what stands out beside the 120 nearest buildings of the game (sizes and sharpness of pictures, colours, bump strength, shine, triangles, height, roofs, light at night) with both numbers and what to do, and what fits.
- A building with a work area (woodcutter, hunter, resin ...) stands on the ground of its region: grass, earth and flowers of a real island of the game, only within its radius, under the building's own plate. Each region has its own: Old World, New World, Arctic, Enbesa; Latium, Albion and Egypt.
- A farm shown with its modules has its workers: in Anno 1800 they go from field to field and work there, in Anno 117 they work here and there on the field, leave, and others come.
- A show that waits for the camera shows at once that it has begun: the building trembles once, dust comes out of its walls, its lamps flicker, and picture and sound tremble with it.
- Open a woodcutter with its work area, and the wood is at work. Anno 1800: about every half minute a tree falls over, lies there for some seconds and is cleared away; a new one grows in its place over minutes. Anno 117: a felled tree tilts, slowly at first, and fades beside its stump; six minutes later a small tree stands there and grows evenly over half an hour.
- Pens, pastures and fields of a farm have different looks, by each game's own rule: 55 of 240 modules of Anno 1800 and the 12 pastures of Anno 117 ship several.
- Anno 1800: Hacienda pathways and Docklands piers join by themselves into corners and crossings.
- Anno 117: farms show their drawn fields, with fences and walls, for all 21 farms and pastures with a shipped arrangement. Fields of one building share their fence, as in the game.
- A button shows a whole production chain on the ground, each building with its fields, in the order of its goods.
- Anno 1800, "Lay out its modules": the key V takes the next look of the piece in your hand, Shift+V the one before ("Look 1 of 4"); past the last look of a palace wing comes the next kind of wing.
- Anno 1800: fields laid in one go with Shift differ and turn from tile to tile, as in the game.
- The card's line "Work area" tells the game's numbers: free tiles, all tiles, how many are needed, and the productivity, each game its own way.
- The chain graph has a number on each building, and in Anno 1800 three switches: with silo, with tractor barn, with power.
- The card says where the game ships a part plain: "Materials: 13 shipped without a texture, in one plain colour".
- Extract page: "Islands also as XML for Blender (large)".
- From a terminal, `--chain <number>` sets a whole production chain on the ground in the game's count: each building with its fields, in the order of the goods, a street between them, on the game's build grid.

### Fixed
- A damaged part file (.cfg) is told as damaged, no longer as empty.
- With a slow opening the tiles of "Lay out its modules" could go to the picture before and be lost.
- Anno 117: fields of grapes and lavender that are laid slantwise show slantwise rows; until now their rows ran straight.
- A farm laid in v0.0.17, where every piece had the first look, gets its looks when it is opened again; places and turns stay.
- A search opens what a player builds: "Grain Farm" opens the farm, not an ornament with one piece of field.
- "Export GLB…" and "Still picture (Blender)" of a farm or palace have its fields and wings; before, only the house was in the file.
- A file that several things of the game share is named after the one a player builds: the Grain Farm no longer says "Simple Well".
- Laying a piece no longer says "Something stands there" right after a good click.
- Anno 1800: the fence and quay pieces of a field stand at the field, and fields that touch share one fence round the block, as in the game.
- The Animation box shows a sequence's true length.

### Changed
- The ground under a woodcutter and every other building with a work area ends round, soft and a little torn; the grey outline of the radius is gone where that ground lies.
- The shine of the sun, of lamps and of hair takes its numbers from the shaders the open game ships; nothing looks different, and after an update of a game the light follows its files.
- A woodcutter opens seen from another side than before; in Anno 117 that is the shaded side, so its trees look darker at first.
- Where the game ships no layout, the grey line "Fields and modules" names the way that works: "Lay out its modules".

### Faster
- The first object after the start opens in about 5 seconds, not 11: its shaders are built behind the start page.
- Assemble shows take about 1 ms less a picture in 4K ("Whirlwind" 6.9 to 5.7 ms), with the same looks.

### Known problems
- Carts of a chain: a cart can go through one that stands at the same building, and carts do not see each other where ways cross; after an undo, or loaded from a file, a chain has no carts. The way along the streets and one cart for each maker are ours, not the games'.
- Build on one ground: ground, coast, slope, street and slot are not checked; too tall a building is let through under a gate; in Anno 117 a red wire box shows that a building does not fit, as how that game shows it is not decoded. An object from outside the game is not kept under Recent and cannot be a favorite.
- Mods: a mod reads nothing outside its own folder or zip; what leads out is refused and named. A part file (.cfg) opened alone sees only its own folder: open the folder around it when its pictures lie beside. Anno 1800's .lnk files in mods are not followed. What mods change in Anno 1800's tooltips is not made. With many mods the first reading of Anno 1800's lists takes 5 to 8 seconds longer.
- The style report takes half a minute to three minutes for a mod; it names the nearest picture of the game by numbers alone, which can be another kind of surface; none of the game's own buildings was judged as if it were a mod.
- The ground in a work radius: how wide its soft rim is, is ours (Anno 1800 paints its plates, Anno 117's fade is 0.2 m); Anno 117's loose grass is missing; it can take up to 128 MB of graphics memory. Not compared with the game itself.
- Workers on the fields: the tractors, harvesters and fertilizer carts of Anno 1800 are not drawn; farms in a production chain and in the build mode have no workers yet.
- A woodcutter's trees: nobody is seen felling yet, a falling tree makes no sound, and to which side a tree of Anno 117 falls is chance. After 30 minutes (Anno 1800) and 20 minutes (Anno 117) it begins again from the start.
- The three silos of Anno 117 keep their first look (the rule is not decoded). Pathways laid before stay straight. What the neighbours do when a piece is taken away is not built.
- Anno 117: barley has no shipped arrangement. Not compared with a picture of the game.
- The largest chain (Cigars, 776 objects) is not measured in the window. A Blender project opened while a chain is worked out is replaced by the chain.
- The trees of a work area are not in a GLB. "World's Fair: Glazing" is now called "Ornamental World's Fair".
- The beekeeper of Anno 117 shows no number for its work area: its own way of counting is not read yet.
- A chain on the ground has no carts yet.

## v0.0.17, 2026-12-29, about 03:10

### Added
- Sounds of an object's effects play at their moments, also when they stand in a file that is mounted on it: the Annoversary Rocket's launches and bursts, fountains, and 42 more objects of Anno 1800.
- The Animation box offers the sequences of mounted files too: 27 objects of Anno 1800 and 17 of Anno 117 have more to pick.

- A button for one step of the animation, beside play and pause.
- The card names a building's fields and modules once; a click shows all of them.

- The asset list switches between "All assets" and "Build menu": the game's own menu with its regions, tiers, categories, buildings and production chains, in the game's order, with its names and icons. A click opens the building.

- View > Fields and modules: a farm stands with its fields as the game ships them, both games; from your own saved games too where the program finds them.
- View > Work area and trees: a woodcutter, hunter or planter with the ground it works on, tile by tile, and in Anno 1800 the trees of its region, planted as the game plants them.
- A click on a line of the Info panel copies it.

- Sailing ships of Anno 1800 behave as in the game: under way every sail is full of its own wind, at rest the sails are taken in, and they roll up and let out when the sequence changes.
- The heap of a building that fell smokes, as its ruin does in the game.

- "Build menu" shows the game's icons: a row of tiers, what stands in the open one, and a production chain as its graph with arrows; a click on an icon shows that building. "List" has the same as rows.
- The card and Info say what makes a building whole: "Stands on", "Comes with", "Modules on" and "Work area".

- A production building has "at work" and "at rest" in the Animation box, chosen as each game chooses them.

- The shows under "Blueprints of the game" raise the game's own dust when a building site starts, in both games.
- Anno 1800: what may not stand where it is put shows as the game's red hologram, a body of light with lines and sparkles.

- View > "Lay out its modules": the game's tiles round a farm; a click lays a field, Shift and pulling lays many, the right button takes one away, R turns it; green where the game allows it, red with the reason where not. What is laid is kept and there again after a new start.
- Ships of Anno 117 set their sails under way and take them in when they stand, as Anno 1800's do.

- The games' own build grid, in View > Grid: the lines, their width, the highlighted tiles and the fade towards the edge as each game draws them. A new user starts with it; the quiet grid is still there.
- The light at any hour of the day: sun, sky, lamps and people follow the hour, in both games.
- A work area of Anno 117 shows its trees, on whole tiles as the game sets them.
- Laying out modules: slanted pieces of Anno 117 are tested as the game tests them, and where a building sets no radius a field has to touch the farm or another field, as in the game.
- Details bar: "N shipped without a texture, in one plain colour" where the game ships a part so.
- The maps of both games as XML for Blender's island import are written by the Rust program (all 447 maps).

- Light settings has a clock: set any hour of the day, or switch on "The day goes on by itself"; the Speed menu has the games' own speeds for it.
- While you lay out modules the game's own build grid shows, R turns a slanted piece of Anno 117 by an eighth, and a loose field gets a red frame with the reason.

### Changed
- The water of objects is lit as each game's own shader does it.
- In the hologram shows lamps shine only where the building is real already.

- What is mounted on an object plays the object's own sequence and starts nothing where it has none, as both games do: 40 objects of Anno 1800 and 103 of Anno 117 change (the courthouse's crane, the coliseum's spectators).

- The golden glow of a building site: in Anno 117 it leaves the walls their colour, in Anno 1800 it darkens the wall beneath it, each as its game's shader does.

### Fixed
- Sails keep their belly in slow motion; before, slow motion let them hang flat.
- Blender's island import no longer breaks off on a map with fewer than 100 props.
- What you laid out is no longer lost when its file cannot be read.
- A blueprint has no orange lamp light inside any more: a plan is dark in both games, and the red hologram of Anno 1800 has red lamps.
- People and animals stay in one piece in the shows and lie on the ground when they fall, also those the game draws larger from afar (the elephant's handler, the slinger, the chariot's horses); the bales on the elephant burst.
- Flags and canopies tear in the storm instead of shattering like glass; a flag goes with its pole.
- The player bar shows the true length of an object's animation, also where its mounted files run longer.
- What broke into chunks falls instead of hanging in the air; people brace themselves in the whirlwind.
- In "Blown up" the flames stay on their torches.

### Faster
- A farm's layout is read once: the aurochs farm of Anno 117 opens in 0.5 s where it took 2.9.
- Very large buildings are ready sooner: the Hippodrome opens about 9 % sooner (one step of making it took about 0.9 s, now 0.05 s).

### Known problems
- Anno 1800, a farm with its fields or modules: their pieces of fence or quay lie in the middle of the scene instead of at the field (a bit of white fence under the farm's stairs).
- Laying out in Anno 117: 33 of its 45 buildings with modules have fields the game draws as a border, which cannot be laid yet.
- When slow motion ends, a sail of an Anno 117 ship can hop by a hand's width in one picture.
- A ship of Anno 117 takes its sails in at once when it stops: the game's own waiting time is not found yet.
- "Whirlwind" under Assemble needs about 5.5 ms a picture in 4K and can fall below 160 pictures a second on a large building.
- Sails of Anno 117's ships are not done the game's way yet.
- 14 crop farms of Anno 117 ship only the border of their fields: their switch is grey.
- The trees in a work area of Anno 117 are not drawn yet.
- The giant dromedary of Anno 117 opens without its animal (its files say so); the other sequence in the player bar has it.
- The Annoversary Rocket's firework is drawn far above its platform: move the view back to see it.

## v0.0.16, 2026-12-28, about 21:15

### Added
- Help > Report a problem opens the form for it on GitHub; Help > Download the newest version opens the page of the releases.
- The card and the Debug report say which fields, wings and enclosures a building owns. They are not drawn yet.
- The games are found on more computers: by the key each game's installer writes, by Windows' list of installed apps, beside a Ubisoft launcher installed elsewhere and, when nothing names a game, in the usual folders of all built-in disks.
- "Find" on the page Tools gives the objects with that name first (name, group, GUIDs, files), then the files: "World's Fair" finds the World's Fair.

### Changed
- "No game found" says how to find the folder, also in Steam and in Ubisoft Connect.
- Without Blender the app says what needs it and offers to locate it or to open its download page. Blender, rdm4, texconv and FileDBReader stand under Tools as "Optional", no longer in red as "Missing".
- "Read the manual" (F1) opens the manual on GitHub. "About" says that the app never writes to the archives of the games.
- One name for each thing in the whole window: the program is "the app", what is open is an "object", texture files are "images". Some buttons are named anew: "More tools", "More options", "Profile sizes", "Only its images", "Open last object trace", "Write a report".
- A soldier of Anno 117 has a box "Troop" in the view; it said "Ship".
- Arrange scene takes "7,5" like "7.5"; a number with a comma was passed over before.
- The Debug report of towers and gates of Anno 117 says "Shown here, by the game's data hidden out of a fight"; it claimed more
  than is known.
- Choosing the folder above the game, or one inside it, is enough. When no game is found, the program says which folder is meant.

### Fixed
- "Open in Blender" without rdm4 or texconv hands over the finished model and says so.
- With larger letters of Windows the sentences on the empty page break where they should.
- Opening one object after another no longer takes more memory each time (v0.0.16 as first built took about 3 MB more for each; now under 1 MB, as before).
- A GLB of an object that cuts a hole into ground or water (docks, ships with an inside, pumps) is no longer called incomplete
  when nothing failed; and one whose hole could not be read is no longer called complete.
- When a folder for Blender is missing, the message names only the one that is missing.
- The program no longer says that some quay tiles may carry another picture: the rule for them is read from the game.
- Libraries and lists of launchers with letters that are not English are read.

### Faster
- The asset list is there sooner after the start: Anno 1800 in 1.95 s instead of 2.55, Anno 117 in 1.82 s instead of 2.98.
- Whatever reads many files: taking out all buildings of Anno 117 in 12.7 s instead of 13.6, "Check archives" in 1.1 s instead of 1.9.

### Known problems
- While the list fills, Anno 1800 needs about 25 MB more memory than before (1,107 MB instead of 1,081); Anno 117 needs less.
- At the cut corners of some quays a triangle of ground picture still hangs past the wall.

## v0.0.15, 2026-12-28, about 01:30

**Added**
- While the files of a game are read, the line at the bottom counts along: "reading the game's files: 12 of 40…".
- Help > Write a report: a row "Pictures" says how many pictures of the object on show were drawn, and how long the program worked for the last one and on average.
- Inspect > Debug report: what the head only counted is named now, each entry once: what is hidden while this plays (with the reason: it waits for a state, belongs to another look, hangs on a model that is not drawn, a sail that is taken in), the effects that are off, and the lights that cannot be read. At most 12 of each, then "… N more".
- For checks without a window (for the chats): `--check <file> --ways` plays every show and every shot of the Camera menu and tells in numbers what the film camera did in each: when the show began, its largest step from one picture to the next, where it leaps, whether it goes through a wall of the whole model, how long the object is out of the picture, how long the camera stands inside a part, and whether it is home again at the end.
- Shows: every one is heard now. Parts that land or dock thud by their weight, a storm roars, the black hole hums, the ground rumbles in Anno 1800 too, and every house has a real explosion. The sounds are the games' own; which one stands for what is our choice.
- Shows: a house that is put down, upgraded, shot to ruins, blown up, burning or shaken has the sound that the game plays for it, at the moment when it is seen.
- Shows: shells and bombs (Anno 1800) and the rocks of the volcano (Anno 117) are heard on their way and come closer.
- Shows: in slow motion the sounds run as slowly and as deep as the picture, and an explosion that runs backwards is heard backwards.
- Shows: when something cannot begin on an object, the picture says why. Before, a click did nothing.
- For checks without a window (for the chats): `--strip <name of a show, its group or all>` with `--record <folder>` films a whole show as one sheet of small pictures and tells its numbers; `--check <file.tga> --sounds ["<part of a name>"]` tells what a show plays, when and how loud; `--turns <degrees a second>` lets the camera go round by itself and tells every two seconds how evenly the pictures came.
- Anno 1800: objects that only a scenario has stand in the asset list under their names, in the group they belong to: the Fish Stew Kitchen, the Saltpetre Works, the Cyanide Leacher, the goat farm, the fishponds and the dry fields. Before, they were bare file names. Two of the 27 carry the makers' own inner name, as shipped.
- Anno 117: with German, French or simplified Chinese picked, its people speak that language; the eight languages without voices of their own get the English ones, as the game's list says. A change of the language counts at once, without a new start.
- Sound files, which are bare numbers in the archives, are called as their makers called them (69,226 of 70,997 in Anno 1800, 68,953 of 69,044 in Anno 117); so far in the favorites and in what was looked at last.

**Changed**
- Anno 117: the names come in the language that is set in the game, by itself. The viewer reads it from the game's own account file in your Documents (it only reads it), and the journal says which file it was. A language that you pick yourself still wins (click on the name of the game at the top, "Language of the names"); the first line there is "Like the game" for both games now.
- The play button under the picture is there only where something plays: an object that moves, the pieces of an open model, the drifting clouds of Anno 1800, or what Space has stopped. A lone rock has none any more.
- The hint on the time says how the sequence runs: its speed, its scale, and "looped" or "once".
- Asset list: the short label before a row ends with a whole word and may be 20 letters long ("Residence tier 01", no longer "Residence ti").
- Light > V-sync is one switch now, on from the start, as in both games. The third choice "every picture equally long" is gone: with the Hippodrome turning it gave 28 to 39 pictures a second where this gives 36 to 47, and they were no more even.
- Shows: heavy pieces set off slowly and then get faster. Before, a wall fell at full speed in the first moment.
- "Whirlwind" and "Carried off by a whirlwind": a funnel of many clouds that turns with the pieces, with a ring of dust where it touches the ground, and the dust of the building goes round with it.
- "Into a black hole": a hole with a glowing disc, and the dust falls into it. The flat black disc is gone.
- Anno 1800: flags, sails and awnings that the game moves together do so here too, at most three different movements of one kind. Before, each moved by itself. While a show moves an object, each piece moves by itself.
- Anno 1800: damage tears sails and flags off their poles, as in the game.
- Shows: a building in pieces stops working. Its hammers and people fall silent when it breaks and are heard again when it stands.

**Fixed**
- The first show after an object is opened: the camera goes once around the model first, and the show now waits until that is over. Before, a show that builds the model up was over before the camera's shot began, and the camera then never came home: it went on drifting around the model until another show was picked.
- "Blown up, bullet time: flown through": the camera now looks for its way between the hanging pieces and flies it. Before, nobody asked for that way, so it flew the plain shot around the model.
- Anno 1800: a building that falls has the game's own sound. Before, 1,965 of 2,089 buildings fell silently.
- A first "Set up add-on" that is stopped leaves no half add-on behind: its files are taken away again, so the next start of Blender sets it up whole instead of taking it for ready. An add-on that was there before stays.
- After "Launch Blender" the line at the bottom no longer stays at "Checking the Anno add-on before opening Blender…": it says "Blender launched with the Anno add-on ready.", and nothing after Stop or a fault.
- For checks without a window: `--show <name> <second>` without `--short` ended with "the film camera did not come home", though the camera was right. It now ends after the picture of the show.
- Shows: the camera no longer hurries down to the street right after the click (Shaken, Lifted and slammed, Collapsing, Felled, bullet time).
- "Blown up, bullet time: flown through": the camera sets off without a jerk, and it looks back at the pieces and not into the empty air beside them.
- Anno 1800: flags and sails on something that is turned or that turns with the wind blew to the wrong side. Now they blow with the wind however the object stands. In both games this is also true while a show turns the piece that carries them.
- Ropes on moving parts of a ship keep their thickness from every side.
- Under an erupting volcano: the rocks are heard at every building; before, at most buildings they were silent.
- Anno 117: the catapult is heard when it is drawn and when it fires.
- Sounds that are stopped fade out and no longer click, and the loudest moments of a show no longer crackle.
- Anno 117: the small waves of pools and fountains run the way the wind blows.
- "Set up add-on", a launch of Blender that failed, "Export GLB…" and a still picture by Blender that failed say in a box how they ended, as the Python window does. None of these boxes ever came. After "Export GLB…" the box offers the folder; it no longer opens by itself.
- After Stop on "Launch Blender" the line at the bottom is empty again.
- Anno 117: in Japanese, Korean and both kinds of Chinese an object was not found by typing the name one sees.
- Ships that are a skin of another ship were shown without their guns: the five skins of the Battle Cruiser and the four of the Monitor have their turrets now, and four harbour defences of Anno 1800 their guns (56 of 59 objects with guns show them, before 39; three airship platforms have no place for one). A skin opened alone gets the guns of the first ship that lists it.
- Anno 117: harbours, platforms, towers and gates have their catapults, scorpions and archers (14 buildings showed none).

**Faster**
- Close to a large building the program no longer draws what lies beside the picture, and the sun's shadow draws only what each part of it needs. In both games, most where a building is made of many pieces: the Hippodrome from close by takes 13 ms a picture instead of 25 (measured in a small picture); with all of it in view it is as fast as before.

**Known problems**
- Anno 1800: left and right are shared as for headphones. On speakers the game may set sounds further apart.
- Anno 117: whether a hit in a show still burns as before v0.0.13 was not seen yet; since then the fire takes its files from the game's own list.
- Full screen: whether the black picture at the switch is gone was not seen on a screen yet, and V-sync was not measured in full screen.
- Anno 117: a name that a language does not have is shown in English. What the game shows for it is not known.
- Anno 1800: people, and parts that carry something, are not moved to the height of the ground that way yet. The log names them.
- Anno 117: when the game begins such a lasting sound inside a movement is not known; here it begins at the time in the file.
- After "Open Blender project" the window does not take a scene again by itself when Blender saves it; open it again with Open Blender project (the message says so).
- Anno 117: sounds still have no side; how that game does it has not been read yet.
- Echo is not played yet, in both games.
- Anno 1800: from which side a sound comes is worked out with four rays for a channel; how many the game takes is not read yet. The difference is small (at most 0.08 of a side's loudness). Shots in flight sound from where they were fired.
- Not checked: nobody has listened to the new sounds, the sides and the cone yet; the new rows of the asset list were read as text, not looked at in the window; E during a show was not tried in a window; the guns were not looked at from close by.
- Anno 117: the language is the one the game saved last. After a change of the language of the game's launcher, start the game once; until then the viewer shows the old one.
- Not checked: nobody has listened to the falling buildings; the line of the journal about the language and the menu's "Like the game" were not seen in the running window.
- Nobody has listened to the sounds of the shows yet: how loud they are was set by numbers.
- The eruption of the volcano itself has no sound, only the shaking and the rocks.
- Anno 117: the stone of the catapult flies without a sound, as in the game, so "Shelled from far away" is quiet for some seconds; at very large buildings "under fire" begins quietly.
- "Losing its weight, then crashing down": a strip of a wall can stay up in the air on a house of Anno 1800.
- "Shelled from far away" on something very small (one person, a window): the camera turns too fast behind the shell.
- Some shows of the group Assemble begin with an empty picture of up to two seconds on flat or small things.
- The Hippodrome still turns with 36 to 47 pictures a second on a 160 Hz screen, so its movement is not smooth yet.
- Water of models: its shadow edge is harder than in the games, foam and leaves on it do not mirror, and in Anno 117 the sun's shine stands a little off by day and night.
- Opening an object now and then takes one to two seconds instead of a quarter (2 of 21 openings in a run on no screen), and the picture can stand still for a moment while other programs work the machine hard. The program does not write down late pictures yet, so where the time goes is not measured.
- "Into a black hole": dust can hang on after the hole has shut, and on a ship crates can stay in the air. The cause is found, the mend is not in yet.
- The whirlwind's clouds show a regular pattern from the side and end flat at the top.
- "Storm" shows on a house of Anno 117: the stone base disappears early.
- Anno 117: when a tower is blown up or taken apart, its archers stay standing upright on the wreck.
- Checked on this very program: the film camera on 121 shows and shots of three objects (every one comes home, no leap, through no wall), 28 openings without growth of memory, handles or threads, and the window by tours on no screen for the asset list, a ship and its menus, scenes (add, arrange, save, clear, load, undo), the extraction of one object and the Full report. Not checked on it: writing and verifying checksums, the Graphics settings of Anno 1800, selecting several rows for "Extract selected", the still picture and the check in Blender.
- Memory: 118 openings in a row without shows stay level, and no show measured so far (11 of 42) keeps adding. In a run of 100 openings with random shows the program had about 0.4 GB more in use at the end; where that comes from is not found yet.
- The first opening after a new version can stand still for 4 to 10 seconds while the graphics driver builds the shaders, and a very large object (Hippodrome) holds the window for 5 to 6 seconds while it is made.
- Anno 117: at towers and gates the war machines and archers that the game shows only in a fight are shown always; the log says so, the window not yet. Which guns a skin gets was read again in the game's program and is built so; what the game hides out of combat was read from the files only.
- Still missing on objects, counted: the quay or paving under buildings of Anno 1800 (165), flags of war (97), wagons behind vehicles (78 and 16), ruins (146 smoking in Anno 1800, 47 in Anno 117), mine rails (13), the storeys of skyscrapers (8), troops of Anno 117 (12), a wall gate (2). Being read from the games and built.
- Anno 117: the voices follow the one language picked here. The game has a setting for speech apart from the texts; the program does not read it.
- Anno 1800: a flag torn off in a show comes back to its pole a moment after the show, crumpled at first (seen on a pub's flag in "Blown up").
- The flags and sails of Anno 1800 after their change were looked at in 4K on four objects (two flags, two ships) and are right at rest; the other 26 changed objects, and cloth in motion, were not looked at. The new black hole and whirlwind were looked at on small sheets only.
- Nobody has listened to the voices of Anno 117, and the new boxes "Blender did not start" and "Blender could not render this" were not seen.

## v0.0.14, 2026-12-27, about 18:30

**Added**
- Anno 1800: carriages, sleds, small ships and the speaker of a riot sound quieter from low beside them than from above, as in the game.
- For checks without a window (for the chats): `--wind <degrees>` sets where the wind blows to.

**Changed**
- Asset list: when several things share one folder, each file now stands under the thing that uses it. The "Arena" of the Anno 117 campaign no longer lists the files of the Colosseum, and a field no longer lists those of its farm. About 1,560 files of Anno 1800 and 620 of Anno 117 that nothing uses by name got rows of their own under "Other files".

**Fixed**
- Anno 1800: the airship that drops bombs hums as in the game while it flies. Before, the part of its sound for a moving ship was missing.
- Anno 1800: the airship's hum comes from the side on which it flies.

**Faster**
- Finding out which files an object needs (Extract, Copy to Blender) takes half the time on average; the slowest rocks of Anno 1800 went from 0.2 seconds to 0.01.

**Known problems**
- Anno 1800: left and right are shared as for headphones. On speakers the game may set sounds further apart.
- Anno 117: whether a hit in a show still burns as before v0.0.13 was not seen yet; since then the fire takes its files from the game's own list.
- Full screen: whether the black picture at the switch is gone was not seen on a screen yet, and the three choices of V-sync are not measured in full screen with the free row.
- Anno 117: which language is set in the game itself cannot be read yet, so it has to be picked once.
- Anno 117: a name that a language does not have is shown in English. What the game shows for it is not known.
- Anno 1800: people, and parts that carry something, are not moved to the height of the ground that way yet. The log names them.
- Anno 117: when the game begins such a lasting sound inside a movement is not known; here it begins at the time in the file.
- Write a report has no numbers of the last picture yet.
- After "Open Blender project" the window does not take a scene again by itself when Blender saves it; open it again with Open Blender project (the message says so).
- The play button is still always there (also where nothing plays), and the hint on the time has no speed, scale or "looped/once" yet: both wait for facts that come with the people chat's package five.
- Anno 117: sounds still have no side; how that game does it has not been read yet.
- Echo is not played yet, in both games.
- Anno 1800: from which side a sound comes is worked out with four rays for a channel; how many the game takes is not read yet. The difference is small (at most 0.08 of a side's loudness). Shots in flight sound from where they were fired.
- Not checked: nobody has listened to the new sounds, the sides and the cone yet; the new rows of the asset list were read as text, not looked at in the window; E during a show was not tried in a window; the guns were not looked at from close by.

## v0.0.13, 2026-12-27, about 18:00

**Added**
- Asset list: a section "Island maps". Every island is one row named after the island, and its map tiles (thousands of small pictures, named alike on every island) stand under it. Before, each tile was a row of its own under "Other files": two thirds of the list, and most of them read exactly like another row.
- Parts and materials: the Details are a text now. One can mark a part of a line with the mouse and copy it (Ctrl+C); before, a click copied the whole line.
- Help > Write a report: it now says what is missing of the object on show (the first 100 lines of its Debug report), which job runs, how many rows the list shows, and how many files and bytes the cache holds.
- Anno 1800: sounds come from their side. A workshop on the left of the picture is louder on the left, and it moves over as you turn the camera. Wide sounds stay wide when you are near and draw together further away, as in the game.
- Anno 1800: sounds that the game scatters around a building (arctic farms, for example) come from another spot each time they start, up to 20 m beside it.
- Tours (for the chats): the steps `stop <seconds>` and `reads <field>`.

**Changed**
- Asset list: no two rows of a section read the same any more. Rows that would (the same file name in the folders of several ships, skins or additions) say the folder that tells them apart.
- Asset list: the mark "×N" behind a thing counts only the looks the game itself gives that thing. Objects that only lie in the same folder still open under the row, but are not counted as looks ("Celtic banner" was ×70 and has one look).
- Full screen (F11): the picture leaves the lowest row of dots of the screen free. The graphics driver took a picture that covers the whole screen for itself at every switch into full screen and back, and the screen was black for that moment; with the free row it should not any more.
- Anno 117: the torch throwers on Voada's ship are a mixed crew now, no longer the same person many times.
- Anno 1800: in a row of guns every crew begins its waiting at a moment by chance, as in the game, no longer each 1.7 seconds after the one before.
- Anno 1800: most buildings are about 2 dB quieter than before; single sounds in the middle of the picture are now shared between both speakers.
- When a sound gets louder, quieter or wanders to the other side, it does so evenly and without steps.
- A hint stays while the mouse is on the hint itself, and goes when the mouse leaves it or one clicks it.
- Light settings: "Double-click: back to the usual value" comes as a hint at the slider, not as a line at the foot of the panel.
- The bar above the picture has no "3D" for a file that has neither a model nor an effect.
- A text that is too long to show whole says "First n lines" beside its size.
- Extract page: a long line under a choice is broken into as many lines as it needs; the text below Profile stays also in a low window.
- Reports: Compare archives begins with "checking N archive(s) for <game>" and its totals count blocks and tombstones; Find files says "[everything]"; the Debug report says which placement is wrong and why, how many lights cannot be read, and counts the cloths in the wind "N in this .cfg, M in all".
- Export GLB proposes the folder used last; "Save to" only the first time.
- Tools: the box that asks for a program lists only that program first (blender.exe, rdm4*.exe, texconv.exe, FileDBReader.exe).
- Words of several hints as in the old window (Folder, Archive, cache folder, Clear caches, the x of the list).

**Fixed**
- Anno 1800: the first bomb of the airship has the second sound too that the game plays for it, and the sound of a shot stops when it hits.
- Anno 1800: the rim of a chimney no longer hangs in the air after a house came down.
- Anno 1800: window panes burst as soon as the wall cracks, no longer when it is almost in the ground.
- Shutting the exploded view with E no longer ends a show that plays.
- The damage that a show does to cloth no longer vanishes in one leap when the building starts to come back.
- Stop now ends "Set up add-on" and "Launch Blender" while they wait for Blender; no "The Blender add-on is ready" box after a stopped job.

**Known problems**
- Full screen: whether the black picture at the switch is gone was not seen on a screen yet, and the three choices of V-sync are not measured in full screen with the free row.
- Anno 117: which language is set in the game itself cannot be read yet, so it has to be picked once.
- Anno 117: a name that a language does not have is shown in English. What the game shows for it is not known.
- Anno 1800: people, and parts that carry something, are not moved to the height of the ground that way yet. The log names them.
- Anno 117: when the game begins such a lasting sound inside a movement is not known; here it begins at the time in the file.
- Asset list: loose files of a folder that holds several things still open under the FIRST thing of that folder (the campaign's "Arena" holds the files of the Colosseum). The whole answer is what each .cfg names; that is a job of its own.
- Write a report has no numbers of the last picture yet.
- After "Open Blender project" the window does not take a scene again by itself when Blender saves it; open it again with Open Blender project (the message says so).
- The play button is still always there (also where nothing plays), and the hint on the time has no speed, scale or "looped/once" yet: both wait for facts that come with the people chat's package five.
- Anno 117: sounds still have no side; how that game does it has not been read yet.
- Echo is not played yet, in both games.
- Anno 1800: from which side a sound comes is worked out with four rays for a channel; how many the game takes is not read yet. The difference is small (at most 0.08 of a side's loudness). Shots in flight sound from where they were fired.
- Not checked: nobody has listened to the new sounds and sides yet; E during a show was not tried in a window; the guns were not looked at from close by.

## v0.0.12, 2026-12-27, about 16:30

**Added**
- Both games: the names in the list, the info panel and the options menu can be shown in any language of the game. Click on the name of the game at the top and choose "Language of the names". Anno 1800 follows the language of the game by itself; Anno 117 stays English until you pick one.
- The search finds an object by its English name and by its name in the chosen language.
- Light > V-sync has three choices now: off, on as Anno 1800 does it (the graphics card's driver waits for the screen with every picture, nothing else), and on with every picture equally long, which is our own way and stays the first one.
- Anno 1800: damaged ships and houses get burnt holes with charred beams inside, as in the game.
- Anno 117: buildings get brown and dirty as they are damaged, with the game's own dirt.

**Fixed**
- Long texts without spaces, as in Chinese and Japanese, stay inside the info panel.
- After the game files were read again, the info panel and the settings of the game show what was read now, not what they had before.
- Anno 117: 111 ships, soldiers, walls and others stood in the list with the makers' own name, such as "Egyptian ModularShip Penteconter". They have the name that the game shows, here "Penteconter".
- Anno 117: 273 objects, most of them ornaments and walls, stood in the wrong group of the list. They are in the group that the game gives them, such as "Ornament" or "Defensive Building".
- Anno 1800: 454 objects, most of them ornaments, stood in the list with the makers' own name, such as "CDLC09 TowerSquare Big". They have the name that the game shows, here "Square Tower". 30 more had another name than in the game: a "Clipper" is the "Paddle Steamer" that it is.
- Anno 1800: 489 objects, among them houses, farms and factories, stood in a group named after an inner kind, such as "Factory Building7". They are in the group that the game gives them, such as "Production" or "Residence".
- Anno 117: behind the windows of many houses there are rooms again. They were plain black, because a picture of the game was not found.
- Both games: puffs of smoke and drops of fountains cover each other in the game's order, the far ones behind the near ones.
- Both games: what glows is covered by the smoke in front of it, as in the game.
- Both games: smoke, spray and flying planks that a movement switches off run on to their end instead of vanishing at once (a sinking ship, sawing, hammering). What only fades in the game fades here too.
- Anno 1800: smoke that a movement switches on again goes on where it was. Before, it jumped back to its beginning at each round.
- Anno 1800: the five marks for goods dropped from an airship each show their own sign, not all the bomb. They are also seen now when one opens them; before, the picture stayed empty.
- Anno 117: the fire of a quest object shows its own flames.
- Both games: Extract with Convert textures also makes pictures of skies, layered pictures and those with very fine colours (about 460 files). Of a sky the first side is taken. Files that only hold numbers of an island's ground stay as they are, and the log says so.
- Anno 1800: moving parts that follow the ground stand at the right height: the crane claw of the aluminium smelter, the tower of the airship landing platform (it stood in the snow), the golden machine woman (she floated over her seat) and others, 32 objects.
- Anno 1800: sounds that go on through a movement begin with it, as in the game. At the coal tower one came 25 seconds too late, at the crane site up to 20.

**Known problems**
- Anno 117: which language is set in the game itself cannot be read yet, so it has to be picked once.
- Anno 117: a name that a language does not have is shown in English. What the game shows for it is not known.
- Anno 1800: people, and parts that carry something, are not moved to the height of the ground that way yet. The log names them.
- Anno 117: when the game begins such a lasting sound inside a movement is not known; here it begins at the time in the file.
- The three choices of V-sync were not measured on a screen yet, and the soft endings of smoke were not looked at in a window.
- Asset list, both games: under "Other files" two rows of three read exactly like another row. They are different files of one name, such as the ground maps that every island has; the row does not say yet which island it is.
- Asset list, both games: the mark "×N" of a row also counts objects that only lie in the same folder. "Celtic banner ×70" of Anno 117 has one look of its own; the other 69 are other cloths.

## v0.0.11, 2026-12-27, about 15:00

**Added**
- Anno 117: hair of portraits shines along its strands, and skin is soft, as in the game.
- Anno 1800: in the game's light by day the sun leaves a lens flare in the picture when one looks towards it, as in the game.
- Anno 1800: clouds over the world map, lit by the sun, that drift along. Before, a flat grey sheet lay there.
- Anno 1800: the sea of the world map. Blue water with waves that move, clouds and the sun mirrored in it, foam at the coasts, thinner where it is shallow. Before, five dull brown sheets lay there.

**Changed**
- Anno 117: holes in leaves and fences have the size that the game gives them.
- Anno 1800: windows, glass and polished metal mirror a sky that changes along the surface, as in the game, and no longer one single spot of it.
- Both games: pictures that a game reads without sharpening at a slant (metal, windows at night and others) are read so here too.
- Anno 117: smoke, fire and other effects thin out from far away and are gone at last, by the game's own rule: small and faint ones first. Before, they stayed as dense as near by. While a show plays, all of them stay whole.
- Anno 1800: smoke, fire and other effects thin out from far away and are gone at last, by the game's own rule: small ones first. Before, they stayed as dense as near by. While a show plays, all of them stay whole.
- The log and the bar tell two things apart: what was not found, and what is known but not drawn, with its reason.
- Tools: Set up add-on and Launch Blender leave you on the Tools page, as the Python window does. While Blender is opened the line at the bottom says "Checking the Anno add-on before opening Blender…".
- Tools > More tools > Load order: the report names the file that gives the order, and says for each archive whether that file lists it, as the Python one does.
- The hint of the Asset list button also says that closing the list gives the preview its full width.
- Anno 117: an object opens with the movement that the game itself gives it. People now stand and look around instead of hammering, and the load of a crane hangs where it belongs, no longer far below it. Buildings are still shown at work.
- The sails of the big ships of Anno 1800 (clippers, frigates, ships of the line) are cut as fine as in the game when you are near; their folds are a little smoother.
- Words as in the Python window: the button of four notices is "Close", "Blender did not start", "Load Scene", "Select one or more files first", and an error of Windows without words of its own reads "(error 995)". A lone model without a .cfg can no longer be made a favorite.

**Fixed**
- Anno 117: trees that fade in the distance have no black spots between their leaves any more.
- Anno 117: the picture no longer trembles while a slider of the light is pulled.
- Anno 117: dark, soft gradients show no steps of colour any more, as in the game.
- Anno 117: rough water no longer mirrors the sky like glass, as in the game (seen in the basins of the concrete works).
- Anno 117: what glows (forges, fires, lit windows) is a little brighter. The colour under the glow was made darker, which only Anno 1800 does.
- Both games: simple materials that are metal look like metal: the unit banners, the chariot and the timber bridge of Anno 117, and 25 objects of Anno 1800, such as the ornaments on cloth.
- Both games: simple materials that glow do so: eight unit banners of Anno 117, and in Anno 1800 the lamp at the tip of the Skyline Tower, which is red by night and no longer black, and a port on the world map. An exported file has the glow too.
- Anno 117: the sand on the great dunes of Egypt is as fine as in the game. Before, it was stretched with the dune, up to eight times.
- Anno 117: the ground at cliff caves shines unevenly, by its own picture, and no longer like a mirror. An exported file has it too, and the card of the material names the picture.
- Anno 117: flat pictures on the ground that have no gloss picture of their own (cracks, river weeds, the ground of the Celtic silver mine) shine as strongly as their files say. Before, they were always dull.
- In the game's light the glow of flames, lamps and sparks shows over the empty background too; until now it ended at the edge of the building.
- In the list of what moves, the same problem of several people is said once.
- F3 finds the next match on the Output page also while the Find field or the messages have the keys.
- Anno 1800: bird droppings and one wreckage mark are no longer shown as a flat square that the game never shows. The log says that they are left out, and why.
- Both games: pictures painted into the ground (cracks, grass, paths, sea floor) no longer have a grey shine where their files give them none.

**Faster**
- The first show with a gun no longer stops the picture while the gun is loaded; the window says "The gun is on its way…".

**Known problems**
- Anno 117: 209 flat pictures that lie on something let the shine of what is below through in the game; here they have their own.
- Anno 1800: 12 ground pictures that add only relief, ice or snow to the ground are not drawn, and the relief of 18 half-clear ones is weaker than in the game.
- Anno 1800: the clouds over the world map throw no shadow on the land yet, and the haze far away is missing.
- Anno 117: the brown dirt on buildings that a show damages is not drawn yet. Measured: a whole house and a broken one give the same picture.

## v0.0.10, 2026-12-27, about 14:30

**Added**
- Help > What's new holds the whole history: versions four to nine by parts, and before them the Python program day by day
  from 2026-12-14.
- Shows with guns or the airship first go once around the building, slowly, and nothing stands still meanwhile: the crews load,
  the gun gets ready, the airship comes over the camera's head with turning propellers and its shadow. The first shot falls less than
  half a second after the round. Without the round it falls after 10 to 11 seconds, with it after 27 to 28, at the arenas after about 42.
- Every show looks inside buildings that are open from above: the Colosseum and the Hippodrome with their seats, sand and people.
- `--list-installs` names the games the program finds on this computer, as the Python program did.
- Writing checksums says so when the folder holds files from inside maps (`_a7m`), which get none.
- Light settings: the arrow keys, Home and End move the slider that was pressed last, by one degree or one per cent, ten
  with Ctrl.
- A new show for Anno 117, "Under an erupting volcano": the volcano of the game rises behind the building and throws its burning rocks at it.
- What breaks on the water throws up water and splinters instead of brick dust.
- The two shows with a whirlwind show it: a turning column of dust that carries the pieces.
- Anno 1800: the windows of a wall burst when it breaks loose; shards of glass fly out and fall.
- What breaks off a building looks like it: bricks, planks and roof tiles with the picture of its own walls and roof fly beside the stones and beams of the game.
- "Into a black hole" shows the hole itself: black, with a thin edge of light, and what is behind it bent around it.
- The shows are heard (menu Sound): the shot and the impact of the big gun, bombs and rocks, the hum of the airship, and the building that comes down, each with the sound of its own game.
- The Debug report names what makes a model look wrong: pictures that are almost black or very small, materials without a
  picture, and animations that do not fit their model. It also says how many lights the object has.
- "Write a report" says which version you have, and what the object on show is made of.
- A scene says how many assets and triangles it has.
- Light settings can be used without the mouse: Tab goes through all boxes, sliders, fields and Reset, with a frame around the
  one that has the keys, and the space bar presses a box or Reset.
- Dependencies > Full report says whether the object is complete, how many parts, files and textures it has, each missing
  one by name, and for each placed part what its entry says and its materials.
- The first start after the Python program also takes over where the window stood and its size, the Details bar, Info, the
  open sections of the exploded card, the game folder that was chosen there and the game that was open. Once you
  have used this program, its own settings count.
- Parts and materials > More tells where a material is written (the .cfg or .prp, and which one there), which part of the
  mesh wears it, and all that the file sets for it.
- The bar at the bottom counts what went wrong with the object on show ("ⓘ 2 notes"). Rest the mouse on it to read what,
  for example a texture that the game does not have.
- Under an opened thing the list says which of its looks a file is and who else uses it: "variation 3 of 10 · also Small
  Palm Tree".
- "An extracted folder", "Two folders" and "Verify checksums" end with "clean: yes" or "clean: no".
- "An extracted folder" tells how many files should be there and how many are. A file that differs is named with both
  sizes; if they are equal, it says that only the contents differ. "Two folders" does so too.
- "Verify checksums" tells how many files the list names.
- "Report for a bug" names the version of Windows and the folder extracted files go to.
- When an object is too small or too far away to be seen, as in the game, the bar at the bottom says so, for as long as it is true. Before, one only saw the empty ground.
- When an object names textures that its game does not ship, the log says it in one plain line: how many, which is the first, and whether parts are not drawn because of it.
- "Fix Sun Position", an option of the games: switched off, the sun goes with the camera as in the game, each game by its own rule. It starts fixed. In shows and films the sun stands still; afterwards it follows softly.
- "With electricity" for buildings of Anno 1800 whose windows shine by night: switched on, they shine in the pale yellow of electric light in place of the orange of oil lamps, both colours as in the game. It starts off.
- Cracks run over walls and roofs in the last second before they give way in a show.

**Changed**
- Single people vanish at a distance as in the games: at 100 to 110 m, carts at 120 to 150 m, small animals at 25 to 30 m in
  Anno 1800 and 50 to 55 m in Anno 117. Whoever is not seen begins no sound. Shows and films keep everybody.
- After the shell's flight the camera rides back to the gun with the house in the picture.
- In "Out of an explosion" the flash comes first, then the pieces fly.
- The airship is the armed one of middle size, which no longer hides a house; it takes 96 MB less on the graphics card.
- Search: textures, models and other loose files are found by the same rules as objects: the words can stand in any order,
  `*_diff_0.dds` is a pattern, what a row shows finds it again, and a pasted path has to begin at the name of a folder
  ("roman/maps" no longer finds "old_roman/maps"). An object found by its name brings only the files that belong to it, not
  all in its folder. (By the optimizations chat; tested by numbers against the Python program's search, not seen yet.)
- Anno 1800: where a building's doors look to one side, it opens from that side, and of the two corners before it from the one
  that shows more. The mark where its carts leave no longer counts: it led away from the front the user named. (Not seen in a picture yet.)
- Small parts that move are left out from far away too, as both games do it.
- People of Anno 117 change to their simpler shape by their own size and place, as the game does it.
- What casts a shadow goes by each game's own rules: some things that threw one no longer do, and some see-through things now do.
- In Anno 1800, what comes and goes at dusk or with the distance fades, as in the game; before it jumped.
- A double click on a model that the object's own file names shows it alone (Dependencies), and the object stays open.
  When several share that file, a small menu asks which one and says how they differ. A model of another file in it
  opens by itself.
- The tools under the picture stand in the order of the Python window: Arrange, Edited, Changes, Ground, Explode, Slice, Sound,
  Light, View, full screen, ?.
- Extract > More options: the line for a terminal at the bottom is a field now: one can mark and copy a part of it.
- The hint of the game at the top right tells which folder it is read from, and that of the field Archive that
  `data*.rda` works.
- "×3" behind a thing in the list counts its looks. The number in brackets behind it counts all its files.
- With "File paths" on, a path that is too long shows its end, where the name of the file is, no longer its start.
- After an export to GLB a box comes only when something is missing or has to be told. Else the line at the bottom says
  that it is done, with the button for the folder.
- The list of keys has eight rows more, such as Enter in the search, turning a little with 2, 4, 6 and 8, and choosing
  several in the list.
- The report under Debug tells what the other parts of an object play too, which models are not drawn, and which sequence
  was picked in the player bar.
- The log of an extraction is written while it runs: one line for each archive, with what is in it and how much was
  written.
- The scene that is saved for Blender has the name of the object.
- When Blender has started, its window comes to the front.
- The space bar plays or stops a sound file that is on show.
- Debug report: each picture that the game does not ship counts once and is named with the material that asks for it, and the report says whether parts are not drawn because of it. What else a material lacks has its own list; before, it was counted among the pictures.
- Export GLB tells at the end what such a file cannot show: how many materials have water, wind, light at night, rooms behind windows, a second layer and more. It also names lamps, movements and holes in the ground that are not in the file.
- Sounds go through the low and high filters that the games' sound files ask for. Not compared by ear with the games.
- Extract, the ready choice "patches" works in Anno 1800 too: it takes the files that a patch added or replaced, as "new" does.
- Load order: an archive that somebody else put into the folder and the game does not know comes first, so it replaces nothing.
- Anno 117: a texture that the game does not ship is no longer taken from the folder of another people. The game's code shows no such search.
- The light glides to the time of day you pick, as in both games: the sun moves on, the shadows with it, about a tenth of a second for each hour in Anno 1800 and four tenths in Anno 117. In shows and films the hour is there at once, as before.

**Fixed**
- Anno 1800: buildings no longer open from their back. They are shown from the side that shows the most, with their doors and
  where their carts leave, as the buildings of Anno 117 are. v0.0.9 turned all of them to one side, which was a guess.
- Shows leave the ground empty for a second at most; it was up to 2.3 seconds.
- A gun's crew and arm go over softly from waiting to firing; they leapt.
- Broken pieces no longer leap when they land.
- What can do nothing is grey: Exploded view and the slicing plane for an object without a model, One frame back and on
  where nothing plays, Open in Blender and Export GLB for an object that has only effects, and Compare, Dependencies and
  Source XML for a single model file. A picture that cannot be read says why. (By the renderer chat; not seen yet.)
- Old texts of Western Windows keep their dashes and curly quotes; they were invisible signs. A text that is shown only in
  part says how large the file is. A search with more than 1,000 matches says to type more of the name. The button of a
  filter in force has the whole folder as its hint. (Tested by numbers, not seen yet.)
- A game whose files cannot be read: a box says why, and the line above the list says so instead of "reading the game's
  files…" for good.
- When the program stops with an error, a box shows the error and where the log is.
- The notices (About, a log or a scene that was not saved or opened) are the program's own boxes in its colours, not the
  light ones of Windows.
- The ? key opens the list of keys on every keyboard, not only on one of the USA.
- Find with nothing found ends as a problem, and a chain audit with faulty archives says how many failed; "delta" and the
  triangle count have thousands marks. (Tested by numbers, not seen yet.)
- 3D view: "Arrange…" stands in the bar under the picture while a scene is on show. (Not seen yet.)
- Stop now ends Profiles, Folder sizes, Compare with index, Find and Show at once; before, the line said "Stopping…" until the
  job had run to its end.
- Tools and Output pages, compared control by control with the Python window. Mended, not built yet: the seconds count while
  nobody knows how long a job takes; the path of a saved report stands in the messages and in the bottom line with "Show in
  folder"; "More tools" is taken over from the Python program; "Also read sample files…" stands inside "Check files"; the
  line at the foot of Output is empty while a job runs.
- Extract page, compared control by control with the Python window (35 controls, none missing). Mended, not built yet:
  the first start takes over five more settings of the Python program (Convert textures, Alpha, Delete .dds after converting,
  Unpack .a7m islands, More options open); the text below each of the four choices goes onto two lines instead of being cut off;
  a long line in Folders and Leave out stays one line; without a game the lone word "Add" is gone.
- Extract page: the grey example in the field for archives is an archive of the chosen game. It named one of Anno 117 for
  Anno 1800 too.
- The Roman flagship of Anno 117 is there again: a ship of which every part moves was left out from any distance, and only the grid was seen.
- "Only what is new" in the extractor tells which archives are patches by what they replace, no longer by their names.
- Anno 1800: the shells of the big gun go off where they land; they vanished without a burst. The bombs of the airship go off on the ground, as in the game, and their sparks fall down to it instead of stopping in the air at the height of the roof.
- Small things such as the rim of a chimney lie on the rubble of a fallen house; some hung a hand's width over it.
- Dust and cracks that a fallen house leaves lie on the ground; under houses with a deep foundation they hung below it.
- Models that the games hide in a movement are hidden here too (four movements of two objects of Anno 1800).
- Anno 117: the stone of the onager and the arrows leave where and when the game lets them go.
- A show with a gun, the airship or the volcano, chosen right after opening, no longer holds the picture: it says "The gun is on its way…" and begins when it is there.
- Esc skips a show also while the exploded view is open, as the hint of the Show button says.
- When a building has faded away in the distance, its flames and lamp glows no longer stay in the air alone.
- Shadows of plants and trees in Anno 117 are denser, as in the game.
- Anno 1800: sails and flags of a ship or house that is hit, burns or is torn apart get dark and full of holes, as those of Anno 117 do.
- Pictures on the ground (paths, dirt, floors) are drawn under the buildings and lie as close to the ground as in each game,
  so they no longer show through a floor at the same height. What stands in the ground, such as the lowest steps and the feet
  of posts, is hidden by it.
- A damaged archive of the game with nonsense in it no longer ends the program: it is told as damaged, and the rest of
  the game opens.
- Several damaged archives: the window says how many there are, also after you changed to the other game and back.
- When the settings of the game cannot be read because their archive is damaged, the message names that archive.
- The checks for names that lead to nothing, and the Debug report, say when an archive cannot be read: what is missing
  can be in it.
- The Debug report no longer calls an animation missing when the game's own file leaves its name empty.
- While an archive of the game is damaged, an extraction says how many files stay that the game has deleted.
- Dependencies says why a file could not be read; it said "Nothing found".
- After one file had broken its reader, no large file could be read until the next start.
- The Debug report names every model, picture and animation that is there but cannot be read, and no longer says OK then.
- Stop ends the Debug report of a large object at once.
- On a smaller second screen with large letters the window can be made as small as that screen.
- The Debug report looks for missing parts in the sequence that is on show, together with what the game puts on the
  object. Before, it always looked at the object's own first one.
- While an archive of the game is damaged, an extraction leaves the files that are already in your folder as they are,
  and says how many. Before, it could replace a newer file by an older one from another archive.
- A file whose text breaks the reader no longer stops all text previews: that one says so, the next ones come.
- Nothing can be written into the folder of a game any more, also when its path is written with other capital letters,
  with ".." or through a link. That holds for checksums, reports, GLB files, scenes, logs and what Blender saves.
- A picture drawn by Blender gets a new name when there is one already; before, the earlier one was replaced.
- The space bar plays the sound that is open, also when you used the list of parts before; until now it hid a part.
- The report under Debug says "on show" of the sequence that plays; it said "picked" also when nobody had picked it.
- The log of an extraction gets its last line when everything is done. If the comparison, the maps or the pictures fail
  after the writing, it says so.
- If blender-launcher.exe is chosen as Blender, the Blender beside it is started. The launcher ends at once, and the
  files could be deleted while Blender still read them.
- E and C do nothing on an object that is only an effect; what was left on from the object before can always be switched off.
- In a narrow window or with large letters the buttons under the picture no longer run out of it at the left: the least size
  of the window grows with the scaling.
- Copying tries again when another program has the clipboard for a moment.
- A copied picture stays see-through in programs that know it; for others it is on white.
- A message or a line at the bottom that is too long for its place ends in "…": all of it comes when the mouse rests on
  it. A long note over the picture goes on in a second line.
- "/" shows only the selected part on every keyboard, also where it is typed with Shift.
- Keys of the 3D view (wireframe, light, grid and others) no longer change anything while a table, a text or nothing is
  open.
- A game folder that you had to name yourself is known again at the next start.
- Shift+F3 in the window of a report goes back to the find before.
- A damaged archive no longer keeps a game from opening: the game opens with the rest and a line names the archive. "The
  game's own files" and an extraction name it too, as a fault.
- The report under Debug said "none (still)" for every model of an object whose files start no sequence, although it
  moved in the window.
- An extraction into the folder of the game was refused, but left a log file there.
- A text file that ends in an open tag no longer stops the previews of all texts until the next start. A text that is cut
  says the file's size only when the two can be compared.
- Closing the window while a check runs that cannot be stopped no longer makes the window stand still until it is through.
- The box after a crash stays on the screen (it could go at once), and the crash is written into the log also then.
- Anno 1800: grass that sways in the wind has the colour that its file gives it. Before, it was too pale; grass that stands still was right.
- Export GLB: pictures that lie on the ground over each other, such as the floor of the Roman forum, have the order of the game in every program.
- Anno 1800: where a file names a map for the slope or the metal of a surface and the game does not ship it, the surface looks as the game draws it. Seen first at the ponds.
- Export GLB: surfaces whose colour the games make brighter than full were too dark, among them the skin of children in Anno 117. About 3,000 materials of both games have such a colour.
- Export GLB: people of Anno 117 have the colours of their skin, hair and clothes in every program. Before, only Blender with our scripts showed them.
- Export GLB: a surface with a changing picture (the painter, the glow worms) showed all its pictures side by side; now it shows the first one, which is an empty canvas for the painter.
- Export GLB of a file that holds only an animation says so in plain words.
- Leaves of a single model stay cut out after you saved it in Blender.
- In a terminal, --profile given several times takes all of the choices together; before, only the last one counted, without a word.
- The page "Patched files" finds the newest patch by what it replaces, not by its file name.
- Anno 1800: glass plates show more of their glass. Settings that the shader of a material does not know are ignored, as in the game.
- Anno 117: river turbulence is one moving picture. Before, all pictures of the film lay side by side.
- A model named without its detail level gives the file that the game takes, when you extract, check or open it.
- An object whose pictures the game does not ship no longer says that all its parts are drawn. The bar, the log and the Debug report say how many are whole, how many only in part and how many not at all. The Celtic forum of Anno 117 says 7 of 10 now; before, it said 10 of 10.
- "Complete package" stands in the bar only when no file is missing. Before, it could stand there beside "1 missing".
- By dawn and dusk, reflections in Anno 1800 blend both skies, and the sky's reflection is turned as in the game; it was turned by a wrong angle at most hours.
- Where the light of a game cannot be read, the picture has the usual studio light; sliders in grey no longer change it.
- Anno 1800: flat props, such as dirt on the ground, are drawn a little nearer than what they lie on, as in the game.
- Where pictures on the ground lie on each other, the right one is on top, in both games: the forum of Anno 117 has the red flower mosaic in its middle again, in place of a smear.
- Water, flowing lava and rippling sheets go on moving when nothing else on the object does. Before, a basin without a fountain, people or lamps stood still until you touched the mouse.
- Anno 117: 46 light files, of portraits, scenes and the world map, bring a finished picture of their sky and their own light on the ground. Both are used now; before, a sky was worked out in their place.
- In an earthquake the people stagger and fall when the house comes down, and lie until it stands again; they went on eating and drawing water among the ruins.
- The stones of the onager throw pieces of a size that fits them, no longer lumps as large as a wall.
- A roof or a stall that was one mesh with a beam falls and lies flat by itself; it could stand upright on its edge beside the ruins.
- A pergola that falls lies flat; it ended on its side with its crossbars pointing up like a fence.
- Where a wall broke one sees its raw inside again; the edge had the color of the wall.
- Shows with shells, bombs or rocks: everybody who stands near feels every hit, not only the last one. People also stagger while a building comes together or is lifted off.
- Who stands high up on a ladder, a rope or a beam falls with it in a show instead of staying in the air.
- Who walked from one floor to another goes with the floor that they stand on when it breaks away.
- People go on for 20 minutes instead of two before their round begins again, and then fade out and in instead of leaping back.
- Anno 117: the onager's hits throw up the pieces that belong to them, as hits of the other shows do.
- Banners, sails and plants tremble in an earthquake from its first moment.
- Burning rocks of the volcano leave dark marks where they land.
- The gun crew goes on moving while the building stands up again.
- A movement that plays a counted number of times gives way at once when another one begins, as in the games.
- Anno 1800: joints move between two poses as in the game.

**Faster**
- Objects open sooner: a factory of Anno 1800 in 0.77 seconds instead of 1.1, a house on an estate in 0.56 instead of 0.91, a villa of
  Anno 117 in 1.8 instead of 2.5, a small Celtic house in 1.2 instead of 1.4, the Hippodrome in 6.7 instead of 7.9 (measured without a window,
  on the computer this is made on; the first opening after an update takes longer).

**Known problems**
- The smoke of the airship's bombs hides the house for about three seconds.
- Anno 117: the tower on the flagship's bow is plain light grey. Its file names no picture, only this one colour.
- Anno 117: two objects lose the parts whose pictures the game does not ship. Nothing in the game's settings names either of them. The forum in the folder roman_celtic loses its whole building, because 30 of its pictures are not shipped under its folder: left are the square, trees, statues that hang in the air and a few loose parts. The ivory casket in the folder egypt shows only its roofs and plants. No other folder is searched, as far as the game's code can be read (it makes a part of the names in protected code), and nobody has compared it with the game itself.
- Anno 117: five objects that the game uses lack a small map that is not shipped: the meadow beehives (Roman, and Greco-Roman), the copper mountain grounds (Celtic, and Egyptian) and the Celtic mountain station. They look almost the same as before. The white skin of the flagship lacks the mask for its owner's colour.
- Anno 1800: 52 surfaces in 48 files name a picture that is not shipped. 28 of them have no colour because of that and are not drawn; the others, 18 of them grounds of small ponds, are calculated with zeros in its place. That the game asks for an empty picture there, and of which kind, is read from its code; that such a picture is zeros is a rule of Direct3D. The iron balls of the chain shot get hard black patches by it. Nobody has compared that with the game.
- Three sounds of Anno 1800 are almost silent: the fountain of the Uplay props, the third state of the dam's building site and the green giraffe. The numbers in the game's own files say so; nobody has compared it with the game by ear.
- The filters of the sounds were not compared with the games by ear.
- Anno 117: voices are always English, whatever language the game is set to.
- When an archive of the game is damaged, its files are missing, or are shown as an older archive has them. Files that a newer version had deleted can be there again. Nothing repairs the archive: that is the work of Steam or Ubisoft Connect.
- While an archive is damaged, an extraction leaves files that are in your folder already, also those that are the same or older. Files that the game has deleted stay too. The report counts both.
- Export GLB leaves out what such a file cannot hold, and counts it at the end: a picture that changes (the first one is in the file), a second picture over the first, a second map of shade, grounds of several layers and edges that fade, moving water, rooms behind windows, light that glows at night, what the wind or a river moves, pictures that slide, pieces that fly by a picture of their ways, and depth by a map of heights.
- The glow worms of Anno 117 cannot be exported as GLB: they are there only at night.
- Small figures are very small in the pictures that Blender draws of an exported file.
- Anno 117: damaged buildings do not get the brown, dull patches that the game paints on them.
- Anno 117: the ground of an island does not tint what stands on it, as there is no island here. Puddles are missing because it never rains here, and there is no sea that a ship's hull would keep out.
- Anno 117: the small ripples of water in basins always run the same way; in the game they most likely turn with the wind.
- The first change of the hour after an object was opened can stand still for one to two seconds. Part of it happens only once after a new version; the rest is not explained yet.
- The world map of Anno 1800 (world_map_01) has no sea yet: flat brown sheets lie in its place. Its continents and clouds are there.
- Anno 117: in thick smoke and dust, puffs that are behind can lie over puffs in front. The game sorts them; how is not known yet.
- Anno 117: trees that fade in the distance can show black spots between their leaves.
- Anno 117: surfaces that glow (lamps, windows, embers) are a little too dark where they glow. A rule of Anno 1800 is used there that Anno 117 does not have.

**Checked**
- All tests pass, none failed: 387 of the program, 324 of the file reading, 105 of the drawing, 87 of the effects, 46 of the sound,
  31 of the export, 12 of the cloth and 95 of the search tool.
- When this build was made, most of what is new here was tested by numbers only and not yet seen in the window. The tours through
  the window and the look at five objects of both games are run on this build; what they find stands under the next version.

## v0.0.9, 2026-12-27, 02:39

**Added**
- The version in the bar of the window, and `--version`.
- Shimmering air over the hot ground of Egypt (Anno 117), by day and when the camera looks along the ground.
- Lamps' shadows of Anno 117 fade in over half a second; which lamps cast one is read from the game.
- The blast of a show pushes smoke and fires.
- Hot air over fires and kilns bends what is behind it, as in both games.

**Changed**
- An object opens from its front, not from one fixed angle: a ship or cart from before its bow, a building of Anno 1800 from the
  side its makers let it look to, one of Anno 117 from the view that shows the most, with its doors.
- Which sides of a surface are drawn, and which cast the sun's shadow, comes from each game's own shader files.
- A building of Anno 1800 is gone beyond 600 m with all that moves on it, as in the game; cloth and props go by their own rule.
- Sails and other still cloth in Anno 117 disappear at their own distance, as in the game (one sail: there at 240 m, gone at 450 m).
- Props of Anno 1800 take their simpler shapes from the distances of the game.
- Graphics settings: the texture level works in both games.

**Fixed**
- Far things of both games, most of them in Anno 117, wore wrong textures (about 6,400 of the simpler shapes; 542 more were not drawn at all).
- The volcano's smoke is lit by the crater; the carved ring on a gable of Valeria shows; a thin leak of sunlight at the small
  bath house is gone.
- A crash on objects without bones.
- Objects that the games never leave out for being small stayed as they were at any distance (333 in Anno 117, 641 in Anno 1800).
- Sparks and flames of Anno 117 were six times too bright.
- The ground picture under a gun lies right; ground pictures that overlap are drawn in the order of the games.
- Ground pictures, water and glass are mixed with what is behind them as each game's effects say.
- Hits on objects of Anno 117 come from the game's own files.
- Exported GLB files no longer get a grey picture for a texture that is not there.

**Faster**
- theatre_01 of Anno 117 at 4K: 7.4 ms a picture instead of 9.6.

**Known problems**
- The painter with the easel (Anno 1800) shows all his pictures side by side; ten glass plates of Anno 1800 shine through where
  they should not.
- Sounds are not dulled by distance yet.
- Not in it yet: the airship's camera and the round of the guns (people chat, comes with v0.0.10).
- The first opening of a building with many people can take seconds, because the driver builds its shaders anew (mended for a later version).
- Sheep in Anno 117 are drawn in full detail even from far away, which costs a little speed.
- The Hippodrome of Anno 117 at 4K still takes about 21 ms a picture, by day and by night (measured before this version).
- In Anno 1800, dolphins, zoo water, some signs and far parts of a building jump in and out at dusk or with the distance, where
  the game fades them.
- Shadows of leaves in Anno 117 are thinner than in the game, and damaged cloth has holes in Anno 117 only.

**Checked**
- All tests of the program (324) and of the file reading (273) pass.
- Without a window: five objects of both games open with no error (theatre_01 by day and by night, heavy_06, residence_tier05_01, universal_farm_module_01).
- Looked at in 3840 x 3840: theatre_01 (117) opens from its front. heavy_06 (1800) was taken for right and is not: it opens from its
  back (user, 02:41). Buildings of Anno 1800 were all turned to one side, which was a guess; mended for v0.0.10.
- Clicked through after the installation: the number in the window bar, Help > What's new, Help > About.
- Not checked: the window itself with its new entries Help > What's new and About (not yet clicked through), ships and carts from their bow, the shows, the speed.
- Not seen in a picture yet: the blast on smoke, and the shimmering air under a ship from more than 20 m.

## v0.0.8, 2026-12-26, 22:03

The build called "version eight" until now; it shows no number itself.

**Added**

- Shows: the games' own blueprints, airship bombs (Anno 1800), and two shows that open an object out of explosions.
- Anno 117: reflections in water and in polished walls, and shadows from trees.
- Both games: the soft sheen of cloth.
- GLB export: lamps are in the file; with one part picked, exactly that part is saved.

**Fixed**

- Sails no longer go through the masts.

**Checked**

- Five objects of both games opened without errors and their pictures were looked at. The new shows were not watched in this build.

## v0.0.7, 2026-12-26, about 20:20

**Changed**

- A change of the detail level or of the state during a film keeps your own view.
- The report on slow pictures also counts the people and the pauses between pictures.
- Most commands of the old extractor for the terminal work in Rust; the README says how.

**Fixed**

- Clearing the log also clears the line at the bottom.

## v0.0.6, 2026-12-26

**Added**

- The games' own explosions, hits and fireworks play when they are opened.

**Fixed**

- Faults of the asset list, and "More options" on the Extract page.

**Faster**

- Objects with many people open sooner.

## v0.0.5, 2026-12-26, 18:46

**Added**

- F3 and Shift+F3 go from one place found in a text to the next.
- Question boxes work with the arrow keys and the space bar.

**Fixed**

- Parts that the cutting plane takes away no longer keep their names.

## v0.0.4, 2026-12-26

**Added**

- A show chosen by chance when an object opens (to be switched off in the settings).
- The button "Clear" beside Recent.

Versions four to seven are written down after the fact, from what was reported in the chat on that day; the days' notes below
say more. Of the builds before version four no lists were kept.

## Before the version numbers: the Python program, day by day

The program was not numbered then. This part is taken from the dated notes on fixes in `docs/shared/fixes/`, one line per
note; the notes themselves say what was done and how it was checked. They begin on 2026-12-14: of the time before, when the
program only extracted archives, no dated notes were kept.

## 2026-12-27

- Speed: Opening: what to change next
- Speed: The Hippodrome: what to change next
- Window and tools: Objects open from their front

## 2026-12-26

- Animation and people: Clips that Anno 117 names but does not ship
- Animation and people: Lamps and effects on something that turns by itself
- Animation and people: Ships of Anno 117 with parts that seem lost
- Cloth and plants: Plant wind by distance and object colours, Anno 117
- Cloth and plants: Plants and colours on parts that move
- Particles and effects: Smoke, steam and fire of objects in the Rust program
- Particles and effects: Explosions, impacts and fireworks: which one plays
- Particles and effects: Destruction explosions, both games
- Rendering and materials: Light settings and depth blur in the Rust program
- Rendering and materials: Water, surfaces, lamps' glow, lava and sky in the Rust program
- Rendering and materials: Decode list E24 and E27, and rippling sheets
- Rendering and materials: See-through models of Anno 1800 leave their depth
- Speed: Loading in Rust, timed step by step
- Speed: Opening a big model: what can run beside what
- Speed: The Rust shadow no longer waits for the card
- Speed: Simpler meshes of far people in the Rust program, Anno 117
- Speed: The long first picture, and Hippodrome, Coliseum and theatre run through
- Speed: Simpler meshes, ground holes, depth first and the earthquake's stops
- Speed: One depth, smaller pictures and shared work

## 2026-12-25

- Cloth and plants: Stiff banners, and their swing in an effect
- Rendering and materials: Flickering wall of the Hippodrome, Anno 117
- Rendering and materials: Dawn, dusk and night in the Rust program, both games
- Rendering and materials: Lit windows at night in the Rust program, both games
- Rendering and materials: Lamps light walls and ground in the Rust program
- Sound: The sounds in Rust
- Speed: ARCHIVES AND MESHES IN RUST
- Speed: THE PICTURE IN RUST: ALL MATERIALS IN ONE TABLE
- Speed: discard AND pow IN THE SCENE SHADER, READ THROUGH
- Speed: The Rust picture: finished once a pixel, shaders built by several threads

## 2026-12-24

- Assets and packages: Anno 117: the full audience of the Coliseum and the Hippodrome
- Blender and export: Rocks and missing props of Anno 1800 in Blender
- Blender and export: Slow import of large assets
- Cloth and plants: Sails and flags, Anno 117
- Cloth and plants: Sails that are taken in, and cloth that blows by itself, Anno 117
- Cloth and plants: Ripples in the surface of cloth, both games
- Cloth and plants: Colours of placed props, Anno 1800
- Cloth and plants: Plants and grass on decals, Anno 117
- Particles and effects: Broken pieces that fly apart, Anno 117
- Particles and effects: Smoke in the scene: soft edges, wind and lamps, both games
- Particles and effects: Streams: water, sparks, flames and trails, both games
- Particles and effects: Shadows on smoke, both games
- Particles and effects: Smoke that stays behind, both games
- Particles and effects: Normal maps of effects, both games
- Particles and effects: Effect pictures in full size, both games
- Particles and effects: Fire and lamps on a joint, both games
- Particles and effects: Lamps and effects moved by their own steps, both games
- Rendering and materials: Anno 117 pictures that are named but not shipped
- Rendering and materials: Anno 1800 materials whose colour texture is not shipped
- Rendering and materials: Stone, ice and snow on rocks, Anno 1800
- Rendering and materials: Rooms behind windows, Anno 117

## 2026-12-23

- Animation and people: A turn before its shift, both games
- Blender and export: Open in Blender looked soft and flat
- Cloth and plants: The wind, Anno 1800
- Cloth and plants: The wind, Anno 117
- Particles and effects: Effects without a model: River's lava splashes
- Particles and effects: 117 flowing lava rivers
- Rendering and materials: Colour table of Anno 1800
- Rendering and materials: Anno 117 materials without a colour texture
- Rendering and materials: Material colours in the viewer
- Rendering and materials: Shine colour removed
- Rendering and materials: Glow strength of both games
- Rendering and materials: Bloom of both games
- Rendering and materials: Light beams, lamp glow and lens flares of both games
- Rendering and materials: Smoke in front of glows, lamps of people and vehicles
- Rendering and materials: Lamp shadows of Anno 117
- Rendering and materials: Lamps and fires fade in at night
- Rendering and materials: Soft darkening around buildings
- Rendering and materials: Fine darkening in corners of Anno 117
- Rendering and materials: Sun shadow map of Anno 1800 in parts
- Rendering and materials: Sun shadow map of Anno 117 in parts
- Rendering and materials: Contact shadows of Anno 117
- Rendering and materials: Alpha limits of props, and darkening in the parallel view, Anno 1800
- Rendering and materials: Cloud shadows, Anno 1800
- Rendering and materials: Texture slots and the graphics card's limits
- Sound: Random picks of the sound engines
- Window and tools: Cleaner bars: one job per bar
- Window and tools: Exploded view

## 2026-12-22

- Animation and people: Transform steps and the state that gates them
- Animation and people: Clip keys: 117 plays its own
- Animation and people: Hammers, swords and saddles missing on people and animals
- Assets and packages: Starting state of 117 buildings
- Assets and packages: All NPC buildings checked
- Assets and packages: Hall of Fame skins without their building or ship
- Ground, water and placement: White sheet under a building
- Ground, water and placement: Ground height
- Ground, water and placement: Water mirrors buildings and people
- Ground, water and placement: Ground slider limits
- Ground, water and placement: The slider moved the whole object
- Particles and effects: Missing fire and lamps
- Particles and effects: No fire on torches: time of day
- Particles and effects: 117 Volcano: eruption, phase effects and lava
- Particles and effects: Damage fires on intact buildings and ships
- Rendering and materials: 117 lamps shone too far and too bright
- Rendering and materials: Random choices are the games' own
- Rendering and materials: Every asset in the light of its own region
- Window and tools: Exe search scripts
- Window and tools: Controls that did not work properly
- Window and tools: Wrong and unclear lines in the logs
- Window and tools: Guard: a change for one game must not change the other

## 2026-12-21

- Animation and people: Feedback movement of Anno 1800
- Ground, water and placement: Flat ground and floating objects
- Ground, water and placement: Meshes nothing in the game places
- Particles and effects: Oil and other refractive particles
- Particles and effects: Effects on people and vehicles
- Rendering and materials: Ambient occlusion of Anno 1800
- Rendering and materials: Material and Rendered as in Blender
- Sound: Sounds of feedback actors
- Sound: Sounds in step with the animation

## 2026-12-20

- Animation and people: Installed 117 feedback root/lookup/progression/track lifecycle
- Animation and people: The engine's rule for joints a clip does not name (1800)
- Animation and people: Detached and carried objects, scrolling textures, parallax
- Animation and people: Explorers (GUID 114911), prop containers, splines, and the decode plan
- Assets and packages: Big scenes, day and night parts, factories
- Blender and export: The same joint rule in Blender exports
- Ground, water and placement: Package terrain apron reverted (production_colony02_12)
- Ground, water and placement: Nested objects on the ground (1800 processing_08), plant shine, and the readers of both exes
- Rendering and materials: Second fidelity pass: culling, glow, parallax, PRP alpha, shadow filter, glTF handoff
- Rendering and materials: Third fidelity pass: engine lights, IBL, sun paths, glass, night glow, splat normals, PRP trace
- Rendering and materials: Texture-quality research + shipped DDS blocks/mip chains in the GL viewer
- Rendering and materials: C4b vertex data (117 GUID 2878 Production Forest Roman Wood) and cam-dependent foliage alpha
- Rendering and materials: Material blending and wind ripples (117 / 1800 ShaderID 8)
- Rendering and materials: decal_pbr ground materials lost normal / metal / height / parallax maps
- Rendering and materials: 117 texture tiling, offset, rotation and flip (ENABLE_UV_TRANSFORM)
- Rendering and materials: View and light directions of decal parallax (decal_pbr.fx, both games)
- Rendering and materials: Edge smoothing (both games) and Anno 117 sharpening
- Rendering and materials: User settings against the shaders (investigation, no code changed)
- Rendering and materials: Anno 117 texture level and colour tables (added)
- Speed: Speed
- Window and tools: Test suite repaired after the runtime-read rewrite; cloth wind

## 2026-12-19

- Animation and people: Animation fixes (BONELINK, joint-hung lights, diagnostics)
- Animation and people: Animation engine ported (sampler, sequence defaults, skinning, spin)
- Animation and people: ANIMATION_TRANSFORM alignment/spring + ANIMATION Scale/LoopCount + feedback containers
- Animation and people: 117 ANIMATION_TRANSFORM runtime decoded; 117 rotation/offset/spring and clock/camera alignment
- Animation and people: Installed 117 feedback runtime and element readers; WaitForFading/FadingMode + SequenceEventID
- Blender and export: Blender io_annocfg normal/gloss/metallic fix + viewer map caps/AO + gorilla stretch false positive
- Rendering and materials: Engine-proven texture sampling, LOD and camera rules (supersedes the earlier bicubic attempt)
- Rendering and materials: engine.ini + shader sharpness fixes (real viewer mismatches)
- Rendering and materials: Sampler anisotropy read from game defines / installed 117 exe
- Rendering and materials: 1800 PRP material template merge (engine behaviour)
- Rendering and materials: Engine material template defaults in the real CFG path
- Window and tools: Continued audit fixes
- Window and tools: Log-driven fixes
- Window and tools: UI polish (Assets drawer, viewer, dialogs, theming)
- Window and tools: Debugger traceability rewrite (all diagnostics share one trace id)

## 2026-12-14

- Assets and packages: Disk writes while viewing
