# Anno Asset Browser user manual

This manual follows the source build. Check your version in the title bar.
For v0.0.20, use the [matching manual](https://github.com/Gosolceser1/anno-asset-browser/blob/v0.0.20/docs/shared/manual.md).
The [change log](../../rust/app/CHANGELOG.md) separates preview changes from releases.

**Contents**

- [Get it and start](#get-it-and-start)
- [Find something](#find-something)
- [Look at it](#look-at-it)
- [Extract, convert, export](#extract-convert-export)
- [Blender](#blender)
- [Mods and external files](#mods-and-external-files)
- [Tools and messages](#tools-and-messages)
- [Keyboard](#keyboard)
- [Every menu](#every-menu)
- [Settings and folders](#settings-and-folders)
- [From a terminal](#from-a-terminal)
- [If something goes wrong](#if-something-goes-wrong)
- [The older Python program](#the-older-python-program)
- [For developers](#for-developers)

Every page, menu and key of the program, and its commands for a terminal. The short front page is `README.md` at the top of the
project; what each version brought is in the [change log](../../rust/app/CHANGELOG.md).

Unofficial fan tool. Not affiliated with or endorsed by Ubisoft; Anno is a trademark of Ubisoft.

The program shows the buildings, ships, people and props of **Anno 1800** and **Anno 117: Pax Romana** straight from the game's
own files, plays them, takes them apart, and saves them as files, as GLB or into Blender. It only reads the game: nothing under
the game's folder is ever written.

Names of the program stand in *italics* here, as you see them in its window. This is the manual of the Rust program,
`anno_asset_browser.exe`. An older program in Python lies in the project too; what belongs only to it stands at the end, under
[The older Python program](#the-older-python-program).

---

## Get it and start

You need Windows 10 or 11, a graphics card with current drivers, and an installed Anno 1800 or Anno 117.

1. Download the newest version from the [releases](https://github.com/Gosolceser1/anno-asset-browser/releases/latest) and unpack
   the whole zip anywhere. Do not start it from inside the zip: Blender's add-on lies beside the program.
2. Start `anno_asset_browser.exe`. Windows may warn about an unknown program, because it is not signed.
3. If the browser cannot find a game, choose *☰* → *Games and tools* → *Choose game folder…*
   (`Ctrl+O`) and select the folder containing `maindata`. Use *Rescan for games* to search again.
4. The box at the top right switches between the games.

**Update the browser.** Choose *☰* → *Help* → *Check for updates* to compare your
version with the latest stable release on GitHub. The check runs only when you ask.
If a newer version is available, *Open on GitHub* opens the release in your browser.
Download the Windows ZIP, close the viewer, unpack the whole ZIP into a new folder
and start the new copy. If the check cannot connect, use *Help* → *View releases on GitHub*
to open the releases page directly. The app never replaces its own files.

---

## Find something

Choose *Browse assets* on the start screen or toggle *Asset list* with `Ctrl+B`.
*All assets* groups the objects in the current list by their in-game names.
During a mod preview, choose *Game and mod* to include the rest of the game.

- **Search**: a name ("Stage Theater"), a GUID ("118239"), a file name or a path, in any word order. British and American
  spellings match each other, and a misspelled name gets a "Did you mean". The first answer opens by itself.
- **Expand or collapse a group** by selecting its name or using `→` and `←`.
- Click once to select one row. A preview can move the list without changing the selection.
  To select several rows, drag or use `Shift` or `Ctrl` with a click. `Shift` with the arrows
  extends the selection. *Extract selected* saves the files in those rows.
- **Long names**: `Shift` with the mouse wheel moves the list sideways.
- Choose *Filters* to narrow the list by folder, file type or archive. You can
  also hide low-detail copies, group items by *Sections*, show *File paths*
  or display *Thumbnails* for the first 24 images.
- *Clear filters* keeps the search and your list preferences. When offered,
  *Show all assets* also clears the search. Both return to *Common files*.
  Press `Esc` in a filter field to discard the current edit.
- **Listen to a voice line.** In *All assets*, change *Common files* to
  *All files (\*)*. Search for the recording's name or its numbered `.wem`
  file. Select the recording and click *Play*. With the search field out
  of focus, `Space` also toggles playback. In Anno 1800, search for
  `01AARHA_` to browse Aarhant's recordings across languages. Try
  `2068136402.wem` for a neutral line from Chapter 1 or `2067936477.wem`
  for a line marked negative. That mood maps to `Portrait_angry_talk`.
  Selecting the animation alone does not start a recording.
- Press `Ctrl+K` or choose *☰* → *Search assets and commands…* from any page.
- Favorites (`Ctrl+D`) and the objects you looked at last are on the start screen, each with a picture, and at the top of `Ctrl+K`.

**The game's own build menu.** *Build menu* above the list shows it as the game has it: pick the region, then *By tier* or
*By category*, and a building or a production chain. *Infrastructure*, *Ornaments* and *Ornaments by source* are there where the
game has them. *Icons* shows it with the game's pictures, *List* as rows. A click on a building opens it.

A production chain is a graph with arrows. The number on each building says how many of it keep one of the last building busy
(Bread: 1 Grain Farm, 0.5 Flour Mill, 1 Bakery). It counts with all modules built, all ground free and no items; point at an icon
for the details, also for why one has a `?` instead. In Anno 1800 the switches above the graph add *Silo or tractor barn*,
*Silo for fertilizer* or *Electricity*, and the numbers follow; only those are there that help a building of that chain.

*Preview chain in 3D* puts the whole chain into the picture: as many of each building as the numbers say, with their
fields and modules, one after the other in the order of the goods. The number of each building is the game's; where
they stand is ours. It becomes the scene (see *Several objects*), so you can move, save and change it, and `Ctrl+Z` brings back the
scene before. The carts of the game drive between the buildings, as long as you change nothing in the scene. *Shows* → *Camera moves* →
*Follow production chain carts* rides along with them. *Info* names what the game's files do not let us show. The
longest chains take some seconds.

---

## Look at it

Drag to rotate the model, drag with the right mouse button to pan and scroll to
zoom. Choose *View* → *Reset camera* (`F`) to return to the starting view.

| In the bar | What it does |
|---|---|
| *3D*, *Images* | Switch between the model and its textures. You can filter textures by type. |
| *Info* (`I`) | View costs, upkeep, trade goods and region. Select a supplier or customer to open it. |
| *Asset ▾* | Compare assets, export files and inspect dependencies. |
| *Extract* | Save the selected asset with its models and textures. |
| ⏸, ⏭, the timeline | play or pause (`Space`), one step (`→`, back `←`), or pull to any moment |
| *Game default* | The *Animation* list includes the sequences available for this asset. |
| *State* | Choose an available state such as *Work*, *Intact* or *Ruined*. |
| *Sound ▾* | *Enable sound* (off at first) and the volume, one switch for each sound of the object |
| *Shows ▾*, *Lighting ▾*, *View ▾* | see [Every menu](#every-menu) |
| ⛶ (`F11`), ? | full screen; mouse and keyboard |

**Return to an asset or close it**

- *Back* (`Alt+←`) and *Forward* (`Alt+→`) follow your viewing history.
  You can also find them in *Asset* when the toolbar is narrow. Opening
  a different asset after going back clears the old forward history.
- In a model's *Images* gallery, open a texture and use `←` or `→` to
  browse the other textures. Press `Esc` or `Backspace` to return to
  the gallery. Thumbnails continue loading. Press `Esc` in the gallery
  to return to *3D*.
- Select *R*, *G* or *B* to inspect a color channel. *A* shows opacity
  when the texture has transparency. If the next texture is fully opaque,
  the viewer switches from *A* to *All* before you view or copy it.
- After *Asset* → *Render still in Blender*, use *3D* and *Blender render*
  to switch views. Select *3D* again to reset the camera.
  *Thumbnails* opens the image gallery. You can
  return to the render while the same asset is open. Closing the asset
  clears its preview and keeps the saved PNG in your output folder.
- Choose *Asset* → *Close asset* to leave a single game asset. Press
  `Alt+←` to reopen it. This command is unavailable while editing a layout,
  working on a scene or previewing a mod. Closing the asset list with
  `Ctrl+B` just gives the preview more room.
- Each game has its own history. Opening a mod keeps the base game's
  history separate. To return to the base game, use *Close mod preview*.

**The ground.** Choose *View* → *Ground grid*. Press `G` to hide the grid or restore it.
The menu shows `G` beside the action it will take next. *Game grid* is the default.
*Angled grid* is available only in Anno 117. Anno 1800 uses *Game grid* if the last
choice was angled. *Subtle grid* and *High-contrast grid* mark one tile per cell
and emphasize every fifth line. *Building plot* marks the space a building occupies.
*Ground height slider* moves ships and quays relative to the water.
*View* → *Regional terrain* lays the land of its region under what stands on plain land (on at first, and kept); quays, coast,
beach and water have none. It is only in the picture: exports, Blender and the numbers of the card are without it.

**The card in the corner and *Info*** say what a building needs around it:

| Line | What it says |
|---|---|
| *Required site* | the spot of the island that it needs, for example an ore deposit |
| *Companion asset* | a second part that stands apart from it |
| *Module sites* | the ground that its modules need |
| *Work area* | the ground that a woodcutter, hunter or planter works on |
| *Productivity* | what it makes of that ground when it stands alone: free tiles, all tiles, tiles needed, and the percentage. A beekeeper of Anno 117 has no number |
| *Materials* | how many parts the game itself ships without a texture; they are plain in the game's files, not a fault of the app (on the card only) |

A click on a line copies it, for a file the whole path.

**Fields, modules and work areas.** *View* → *Fields and modules* stands a farm with its fields as the game ships them or as they
are in your own saved games. *View* → *Work area and trees* shows the ground of a woodcutter, hunter or planter, with the
trees. A grey line says why it is not there for this object.

**Lay out a farm, palace or zoo yourself.** *View* → *Edit module layout* shows the game's tiles around a building that has
fields, wings or enclosures.

1. Choose the piece at the left of the bar below the picture. The number beside it says how many you have and how many the game
   allows.
2. Click to lay one, or hold `Shift` and drag to lay many. `R` turns the piece, in Anno 117 by an eighth, so it can stand slanted.
3. The piece hangs on the mouse as its real model. Where it may not stand it turns red, and the bar says why not. A right-click
   takes a piece away, *Clear layout* takes all.
4. *Done* hides the tiles. What you laid is kept, also after a restart: *View* → *Use custom layout* shows it again.

In Anno 117 you draw the fields of a farm as in the game: hold `Shift`, press beside the building and pull a rectangle. What is green
becomes a field when you let go. The game leaves out what is taken and what does not touch the farm or another field of it, and it
keeps no more tiles than the farm may have. A click lays one tile, a right-click takes away a field that you drew in one go.

In Anno 1800 most pieces have several looks. *Look 1 of 4 (V)* in the bar or the key `V` takes the next one, `Shift+V` the one
before; past the last look of a palace wing comes the next kind of wing. Fields that you lay in one go with `Shift` get their
look and turn from their tile, as in the game. The piers and modules of the Docklands and the pathways of the Hacienda join what
lies beside them: they become a corner, a crossing or an end by themselves.

A farm that you laid with v0.0.17 or older has the same look for every piece. When you open it again its fields and pens get
different looks by themselves; places and turns stay as you laid them.

In Anno 117 a pasture gets another look with each click, and by its tile when you lay many with `Shift`. Most crop farms of Anno
117 cannot be laid out yet, because the game draws the border of their fields freely.

**Compare lighting.** Choose *Lighting profile A* or *Lighting profile B* from
*Lighting*. Each remembers whether it uses game or studio lighting and whether
the asset's own lights are on. Both share the time of day, studio sky and studio
adjustments. Outside placement mode, press `R` to switch profiles.

**Set the time of day.** Choose *Lighting* → *Lighting settings…*. Enter a time
such as `13:05` or drag the clock slider to hold that time. Double-click the
slider to return to daytime. Select *Advance time of day* to resume the clock.
Pause stops it, and *View* → *Playback speed* changes its speed. When available,
*Switch to night* and *Switch to day* include a count of night-only lights and effects.

**Adjust studio lighting.** Choose a sky from *Lighting* → *Studio light*, or
clear *Game lighting* in *Lighting settings…*. Adjust *Direction*, *Strength*,
*Background opacity* and *Background blur*. *Reset studio settings* restores
those four controls and *Lock studio lighting to the scene*. It leaves the
chosen sky, time of day and *Asset lights* alone.

**Graphics settings.** Open *Lighting* → *Graphics settings…*. The browser reads
the game's `engine.ini`. Changes apply immediately and the browser saves them
separately for each game. *Restore game quality settings* returns to the preset
and levels read from the game. It keeps the viewer's V-sync and anti-aliasing
switches. On a short screen, scroll or use the arrow keys, `Page Up` or `Page Down`.

**Anti-aliasing.** Enable *Lighting* → *Anti-aliasing* to use the quality level
you selected. Turning the switch off leaves that level saved. In Anno 117,
temporal anti-aliasing (TAA) also requires *Game lighting*.

Both games let you change Graphics Quality, Anti-Aliasing, Texture Quality, Lighting Quality,
Shadow Quality and View Distance. Anno 1800 also lets you change Water Quality and Shader Quality.
The other rows are read-only. Some Anno 117 rows appear only for a particular graphics option.

*Feedback Quality* in Anno 1800 and *Crowds* in Anno 117 are read-only rows with five levels.
Changing the overall Graphics Quality preset can still change that level. The browser uses it
when loading farm workers in both games and some street actors in Anno 117. A higher level
does not guarantee more people on screen.

**Noria preview in Anno 117.** Open a supported Noria, then use *View → Noria preview*.
Choose a wheel motion and a channel position to see them together. *No selection* clears
one group. *Reset preview* restores the original view. Leaving the asset also clears the
choices. The preview has no running water simulation or connected aqueduct to choose these
for you. Your selections stay out of exports.

### Inspect individual parts

1. Press **E** to open the exploded view. Adjust **Explode** to change the spacing.
   Choose **Layers** to inspect floors or **Outward** to spread parts around the model.
2. Click a piece to inspect its model, material, shader and textures. Open **Parts**
   to browse the list. Hold **Shift** and drag to move a piece.
3. Double-click a part or floor to isolate it. The camera fits the selection
   even at full separation. Press **Esc** to restore the previous view.
4. Press **E** again to put the model back together.

To inspect a building floor by floor, choose **Layers**. If you isolated a part,
press **Esc** until you see the whole building. On models with removable floors,
**Ctrl+PgDn** removes the highest visible floor and **Ctrl+PgUp** restores one.
The bottom floor stays in place. An orange edge marks a cut through a wall.
**C** opens the section controls and **T** toggles automatic rotation.

Portrait parts follow the original meshes. One mesh can include the face, neck
and shoulders. A single-mesh portrait uses connected regions. Changing material
alone keeps the piece intact. Small details move with the parent until you
isolate it. Then the browser spreads disconnected details, such as an eye or
a lock of hair, so you can inspect them. Double-click a detail to focus on it.
Press **Esc** to go back one level. The **Parts** list and selection card share
a short name. Check **Mesh** on the card for the original name.

### Play or stop a show

1. Open a 3D model and select **Shows**. Choose an assembly or destruction effect.
2. To keep control of the view, clear **Use cinematic camera for shows**.
   Dragging the view during a shot also gives you control.
3. Press **Esc** to skip the show. The browser restores the model.

New profiles open assets without starting a show. If shows start automatically,
clear **Play a random show when opening an asset** in **Shows** or **☰ → Appearance**.
The browser remembers this setting.

Try **Whirlwind assembly** on an open building such as a theatre. The camera
rises to show the interior. Under **Destruction**, **Explosion** gives the
flying pieces room and **Structural collapse** follows them to the ground.
These effects run in the viewer. They leave the model and game files unchanged.

The opening camera move no longer adds a tremor. Earthquakes and heavy impacts
can still move the camera. Turn off **Dust and weight** under **Exploded view options**
to disable those camera impulses and dust. The model still moves during the show.

**Several objects.** *Compare assets…* asks for a second object and shows both side by side. A right-click on an object in
the list has *Add to scene* and the menu *Scene*: *Arrange scene…* moves, turns and removes the objects and adds more, *Save scene…* and
*Load scene…* keep a scene, and `Ctrl+Z` undoes the last change. A production chain comes back with its carts as long as nothing in it was
moved. A farm that is shown with its fields comes into the scene with them, and is moved, turned, removed and saved as one.
In Anno 117 the turns to choose from have the slanted ones (45°, 135° …) for the buildings that the game lets stand so.

**Build with the mouse.** Switch on *Build mode* (above the build menu, or in the menu *Scene*). What you choose in the
list now hangs on the mouse over the game's tiles instead of opening. A click builds it, a right-click takes a building
away. What you build gives way under its own weight for a moment, raises dust and is heard, as in the games.
`Shift`+drag builds a row, one beside the other without a gap; it stands when you let go of the mouse. Held a little over another building, it goes to the
nearest free place beside it, as in the games. `R` turns it in the steps of the game (a quarter in Anno 1800, an eighth in Anno 117; with `Shift` back),
`V` takes its next look where the game lets the player choose one. `C` over a building that stands there puts another one like it into your hand,
turned the same way and with the same look; `M` moves that one: the next click puts it down, and right-click, `Esc` or *Cancel move* leaves it where it was.
Several at once: with nothing in your hand, `Shift`+drag pulls a frame over the ground. The buildings and streets in it are chosen; then `C` copies them
together, `M` moves them, and a right-click on one of them takes them all away. `R` turns the whole group. Red ones have no room there: a copy leaves them
out; a move in Anno 1800 asks you to click again and then tears them down, as the game does, and in Anno 117 it waits for a place where all have room.
Modules are built the same way: a field, a wing or an enclosure from the list goes to a building of its own that stands there, and belongs to it from
then on. The frame is red while it lies too far away, does not touch, or the building has all that the game allows it.
`Esc` or *Cancel placement* empties your hand; `Esc` again, or *Done*, ends building. What you built is the scene: save it,
arrange it, undo each step with `Ctrl+Z`. It is the building itself that
hangs on the mouse; for the second until it is read, a frame shows its place. In Anno 1800 it turns red where another building is
in the way, as in the game; in Anno 117 you see the game's blueprint, with a red frame where it does not fit. The ground here is flat, dry and empty: the bar tells where the game wants the building (on the coast, in a mine's
place), and you may build it anyway. With nothing in your hand, a click on a building opens its card: goods a minute, productivity and
what holds it back. Productivity is counted for buildings that work on free ground (lumberjacks, hunters, beekeepers), with all that stands and
lies around them; of the others the card says *not counted yet*, and gives the goods at 100 %. What items, silos and tractor barns add is left out.
**Streets, rails, quays and canals** are pulled tile by tile: choose one in the build menu while something stands on the ground.
While you pull, the line at the bottom says how long it is and what it costs in the game (in Anno 117 "about": how that game rounds is not known).
What a replaced street gives back is not counted: that goes by the difficulty of a game.
A click begins it and the next click lays it; `Shift`+drag does both in one. `Shift`+click sets a point that it goes through. It goes around buildings by the own rule of each game;
in Anno 117 by the one for right angles, slanted streets cannot be laid yet. A right-click goes back by one point or ends it, or takes a laid tile away; `Ctrl+Z` undoes. Once laid they are drawn with the
pieces of the game, also in a saved scene and in a chain. In Anno 117 the bends still show notches.
**Trees** are planted by hand too: choose one in the build menu (Anno 1800), or *Plant trees* at the bottom while your hand is empty. A click plants
one, a drag with Shift plants a round wood between the two ends, as dense as the game's own data says for that kind; `V` takes the next kind. The line at the bottom says how
many there will be and what they cost. No tree comes onto a building, a street or another tree, and what you build later takes the place of the
trees under it. A right-click takes one away, and a frame takes away all in it; trees are not copied or moved. In Anno 117 no player can plant
trees: there it is an addition of this program.

---

## Extract, convert, export

**One object.** *Extract* in the bar saves the object with all models and textures it needs. *Asset* → *Extraction options*
chooses *Images only* and how large the textures are. The line at the bottom tells how far it is; *Stop* or `Esc` ends it, and
*Open folder* opens the object's own folder.

**Many.** The page *Extract*:

| Choice | What it saves |
|---|---|
| *All files* (`F5`) | the whole game with all patches applied, 156 GiB for Anno 117 and 70 GiB for Anno 1800 |
| *Files changed by patches* | files that patches added or replaced |
| *All Blender assets* | all that the add-on reads |
| *Custom extraction* | Choose folders, file types, archives or a *Profile*. *Changed files only* limits the selection to patch changes. *Clear* removes your filters. An empty selection includes the whole game. |

Use *Browse…* to choose where to save the files. Under *More options* you can
choose how to handle existing files, convert textures to PNG, TGA, JPG or BMP,
keep alpha, delete DDS files after conversion, verify files or log every file.
To use *Export island XML* for Blender, enable *Unpack .a7m islands* first.

Use *Folder sizes* and *Profile sizes* to estimate space. Choose *Preview only*
and *Preview extraction* to count files without saving them, or press `F6`.
Turn off the preview to use *Start extraction*. *Copy command*
copies the equivalent terminal command.

**GLB.** *Asset* → *Export GLB…* writes the object as it is picked in the view: what it plays, its state, the detail level,
the ship and the height of the ground. Fields, wings and pens that the picture shows with it are in the file too, but not the trees
of a work area.

---

## Blender

*Asset* → *Open in Blender* hands the object over as the game has it, with the add-on ready. It uses the Blender you have
(4.2 or newer). If it cannot find Blender, choose *☰* → *Games and tools* → *Locate Blender…*.
If you need Blender, the browser can open the download page.

- *Render still in Blender* lets Blender draw one picture of the object.
- *☰* → *Open Blender project…* opens a `.blend` file.
- *Tools* → *Set up add-on* copies the add-on into your own Blender, after asking; *Launch Blender* starts it.
- *Locate rdm4…*, *Locate texconv…* and *Locate FileDBReader…* tell the add-on where these converters are. The
  program itself needs none of them.
- *Check model in Blender* verifies that Blender can open the selected model.

---

## Mods and external files

Choose *☰* → *Mods and external files* to preview a mod using the models and textures
from your installed game.

- Choose **Open model or mod…** for a single CFG model or a ZIP archive.
  Choose **Open mod folder…** for an unpacked mod. Opening the whole folder lets
  the browser find related files.
- A single ZIP64 archive can contain more than 65,535 entries, even when the download
  is smaller than 4 GB. The browser indexes the archive and reads individual files
  in memory. It supports stored and Deflate entries up to 1 GiB each. Split archives,
  password-protected files and other compression methods are unsupported. If the
  index exceeds its memory budget, open an unpacked folder instead.
- Previewing a ZIP does not install the mod. For **Anno 117**, extract downloaded
  mods into a supported mods folder and check their required dependencies.
  The installed list skips loose ZIPs, including archives inside another mod.
  The same applies when loading installed mods by name or with `--mods all`.
  See [Anno 117 installation instructions](https://www.anno-union.com/modding-in-anno-117-pax-romana/).
  **Anno 1800** also has an in-game browser for subscriptions. Its local loader
  can open ZIP candidates separately. See the [Anno 1800 mod FAQ](https://www.anno-union.com/modding-in-anno-1800-faq/).
- In **Asset list**, hover over **Source** for the path to the open file or folder.
  **Mod only** shows the files the mod supplies and the assets it changes. The preview
  can still use textures and models from the game. **Game and mod** includes the
  rest of the game in the list without closing your preview. Search and filters
  apply to the list you choose.
- Choose **Close mod preview** while the mod is opening to cancel it. Once
  loaded, the same command returns to the original game files and reopens
  your previous asset if available. Previewing a mod leaves your game folder
  unchanged.
- **Mod preview** shows how many referenced files come from the mod, how many
  come from the game and how many are missing. Select the summary to see the
  missing paths and which changes the browser could apply.
- For Anno 117, a log entry about missing crowd data can name a `.bfg`
  file that exists. *Empty file (0 bytes)* means the browser opened the file
  and found no data. A read error or an unsupported format has a separate
  message. You can still preview the model.
- The browser can switch games automatically. It compares the mod's file
  references and change targets with each installed game. If a mod folder
  or archive has neither, it checks which game contains the exact paths
  the mod supplies.
  If both games match equally, your selected game takes priority.
  Changes in `<ModOps>` can add
  buildings to the asset list and build menu with their names and prices.
- If the browser opens a report automatically, *Close mod preview* takes you
  back to *Assets*. If you switched to another tab or opened the log yourself,
  closing the mod keeps that page open.
- A settings-only mod opens a report. For a mod that changes a region's trees,
  the preview can show the building that plants them and its work area.
  To review changes, choose *☰* → *Logs* → *View extraction and verification log*.
- *Shared regional files* (*Asset* → *Inspect*) lists what the game's buildings of that region share, the most used first: models,
  textures, effects and props that a building of yours can use to belong there. Under a file, *Buildings using this file* names
  the game's buildings that have it.
- *Preview with similar buildings* places your building next to up to four similar buildings
  in the same light. The camera circles them once. The browser compares type, region and size,
  and excludes waterfront buildings when comparing land buildings. Check *Info* for *Kind guessed*
  if the comparison looks wrong.
- *Analyze mod style* checks the mod's own files and groups the results by what
  will fail, what stands out and what fits. Double-click a result to open the building.
  Use *Copy comparison report* to put the results on the clipboard.
- *View* → *Inspect* → *Texture sharpness* and *Brightness vs. game assets* show the same on any building, also one of the
  game: green is like the game's, blue is blurred or darker, orange is sharper or brighter, grey was not compared. The first time in a
  game this takes minutes, later seconds.
- Such an object is not kept under *Recent* and cannot be a favorite.

---

## Tools and messages

| On the page *Tools* | What it does |
|---|---|
| *Rescan tools*, *Locate…* | Searches for Blender and converters or lets you specify a location. |
| *Game files* → *Verify* (`F7`) | Checks that archives are complete and readable without extracting files. |
| *Patch changes* → *Report…* (`F8`) | Creates a report with before and after images. |
| *Extracted files* → *Verify…* | Compares an extracted folder with the installed game. |
| *Extracted folders* → *Compare…* | Lists files added, changed or removed between two folders. |
| *App diagnostics* → *Run* | Checks external tools, game files, 3D rendering and sound. |
| *Diagnostic report* → *Save* | Saves the information needed to investigate a problem. |

Use *Read sample files during verification* for a more thorough archive check.
*More tools* also offers Blender file checks, archive descriptor audits,
checksum creation and verification, logs, reports and cache controls.

Under *Archives*, inspect the load order, compare it with the index or check
profile and folder sizes. *Find a file* lists the archives that contain it.
Use *File layers* to see the versions of a file in each archive. You can
choose *assets.xml*, *templates.xml* or *texts_english.xml* directly.

To report patch changes, search for part of a filename or leave the field
empty to include every file. From a terminal, use
`--ask patched <game folder> [word | all] [archive] [--report <to.html>]`.
The report separates changes in XML content from changes in timestamps,
numeric precision and element order.

**Sharing a report from the development build.** You can search with a local
path. The report and suggested filename omit an absolute search path. A
settings comparison labels a local source on either side as *local settings
file*. Read the report before sharing it. A relative path or text inside a
mod can still identify its author.

**When an Anno 117 patch has no effect.** Check whether the base file
exists first. A parser error gives the line where reading stopped. If the
file loaded but the selector missed, the report says it found nothing at
that path. A count of zero unmet conditions alone cannot tell you whether
the selector matched. See the [Egyptian decal example](../anno117/engine/resources/ANNO117-05-CONFIG.md#anno-117-cfg-patch-target-parser-failure-and-selector-results).

**What changed in the rules of the game, and the way back** (in a terminal): `--ask settings-changes <game folder> <older> [word or number]
[--report <to.html>] [--mod <new folder>]`. *Older* is an older *assets.xml*, a folder that has one, or an archive of the game (Anno 1800
keeps every version, Anno 117 only the newest); `data31.rda..data32.rda` compares two of them. A report whose name ends in `.json`
(here and with `patched`) is the bare data of the page, for tools of your own. With `patched` each entry of `groups` is
a list of three: the files, the lines, and how many more lines there are (0: all of them are here). For a very general word a change
has its first 60 lines only; ask for a narrower one to get the rest. It lists each asset that is new, gone or
changed, value by value with the old and the new one. `--mod` writes a small mod that puts the old values back, into a new folder and never
into that of the game or its mods. An old value only helps where the game of today still reads it.
The lists of names (*datasets.xml*), the templates, the defaults of each property (*properties.xml*) and the English texts are compared too,
where the older version has them: beside its *assets.xml*, or in the archives up to the one you name. Where a part went and another came at
the same place of the same assets, it is said once, with which value became which: it looks like a new name.

**Messages.** Choose *☰* → *Logs* → *View extraction and verification log*. The *Messages* tab
shows job results and *Files* lists the files involved.

---

## Keyboard

`?`, or *Help* → *Keyboard shortcuts*, shows this list in the program, with a search.

| App | What it does |
|---|---|
| `Ctrl+K` | Search assets and commands |
| `?` | Keyboard shortcuts |
| `Ctrl+O` | Choose the game folder |
| `Alt+F` | Main menu |
| `Alt+R` / `Alt+V` | Extraction and verification / Appearance |
| `Alt+H` | Show all hidden parts of a visible model, or open Help when no model is visible |
| `F1` | Open user manual |
| `F3` `Shift+F3` | Next or previous match |
| `Tab` | Focus next control |
| `Ctrl+Q` | Quit |

| Extraction and verification | What it does |
|---|---|
| `F5` | Extract all files |
| `F6` | Preview extraction (saves nothing) |
| `F7` | Verify game files |
| `F8` | Save patch report… |
| `F9` | View folder sizes |
| `Esc` | Stop the running job |
| `Esc` | Skip current show |

| 3D view | What it does |
|---|---|
| `Drag` | Turn |
| `Right-drag` | Move |
| `Right-click` | Menu for a part |
| `Wheel` | Zoom |
| `Home` `F` | Reset camera |
| `F11` | Full screen |
| `Space` | Play or pause |
| `←` `→` | One frame back or on |
| `F12` | Save a picture |
| `Ctrl+C` | Copy the picture |

| 3D view: more | What it does |
|---|---|
| `1` `3` `7` | Front, right, top (Ctrl: opposite side) |
| `2` `4` `6` `8` | Turn a little |
| `+` `−` | Closer or further away |
| `5` | Perspective on or off |
| `.` | Zoom to the selected part |
| `H` | Hide the selected part |
| `Alt+H` | Show all parts |
| `/` | Show only the selected part |
| `N` | Parts and materials |
| `E` | Exploded view |
| `Double-click` | Exploded view: open one part or floor alone |
| `PgUp` `PgDn` | Exploded view: next or previous part |
| `Ctrl+PgDn` `Ctrl+PgUp` | Remove or restore a floor in Layers after leaving isolation |
| `Shift+drag` | Exploded view: move a part |
| `T` | Exploded view: turn by itself |
| `C` | Slicing plane |
| `G` | Ground grid on or off |
| `W` | Wireframe |
| `R` | Switch lighting profiles outside placement mode |
| `L` | Next light |
| `O` | Light and particle markers |

| Objects | What it does |
|---|---|
| `Ctrl+F` | Search the asset list |
| `Enter` | In the search: open the first one |
| `Ctrl+B` | Show or hide the asset list |
| `→` `←` | Expand or collapse a group in the asset list |
| `Ctrl/Shift+click` | In the list: choose several |
| `←` `→` `Backspace` | Previous image, next image or return to the gallery |
| `Ctrl+D` | Add to favorites, or remove |
| `I` | Info about the object, or close it |
| `Alt+←` `Alt+→` | Back or forward in asset history |
| `Ctrl+Z` | Undo the last change to a scene |
| `R`, `V`, `Esc` | While you build: turn, next look (with `Shift`: the other way round), empty the hand and then end |

`Tab` and `Shift+Tab` reach every control, the timeline too.

---

## Every menu

A grey line has nothing to do for the open object; often it says why. *(1800)* or *(117)*: only in that game.

**☰**

| Under | Lines |
|---|---|
| the menu itself | *Search assets and commands…*, *Open output folder*, *Choose output folder…*, *Open Blender project…*, *Quit* |
| *Mods and external files* | *Open model or mod…*, *Open mod folder…*, *Preview with similar buildings*, *Analyze mod style*, *Copy comparison report*, *Close mod preview* |
| *Extraction and verification* | *Extract all files*, *Extract files changed by patches*, *Extract all Blender assets*, *Custom extraction…*, *Preview extraction*, *Verify game files*, *Verify extracted files…*, *Save patch report…*, *Check model in Blender*, *View folder sizes*, *View archive load order*, *View profile sizes*, *Audit archive descriptors* |
| *Games and tools* | *Choose game folder…*, *Rescan for games*, *Locate Blender…*, *Locate rdm4…*, *Locate texconv…*, *Locate FileDBReader…* |
| *Appearance* | *Theme* (*Dark*, *Light*, *High contrast*), *Larger text*, *Play a random show when opening an asset*, *Reset window size and position* |
| *Logs* | *View extraction and verification log*, *Copy last command*, *Open warnings and errors log*, *Open debug log*, *Open last asset log*, *Open asset logs folder* |
| *Help* | *Open user manual*, *Keyboard shortcuts*, *Run app diagnostics*, *Save diagnostic report*, *Report a problem*, *What's new*, *Check for updates*, *View releases on GitHub*, *About* |

**Shows**

| Under | Lines |
|---|---|
| the menu itself | *Use cinematic camera for shows*, *Play a random show when opening an asset* |
| *Construction* | *Build from blueprint*, *Building upgrade* |
| *Holograms* | *Hologram build-up*, *Blueprint sweep*, *Glass cubes*, *Expanding energy shield*, *Falling code*, *Signal interference*, *Molten metal*, *Golden dust* |
| *Assembly* | *Assemble from center*, *Assemble from edges*, *Lower floors into place*, *Tumbling pieces*, *Rise from the ground*, *Assembly wave*, *Whirlwind assembly*, *Orbit into place*, *Magnetic assembly*, *Rebuild from ruins*, *Pop-up assembly*, *Clockwork spiral*, *Reverse explosion*, *Emerging from a blast*, *Successive blasts* |
| *Destruction* | *Explosion*, *Slow-motion explosion*, *Earthquake*, *Gravity slam*, *Structural collapse*, *Topple like a tree*, *Storm damage*, *Whirlwind destruction*, *Weightless collapse*, *Black hole*, *Sink into the ground*, *Lift away in pieces*, *Bullet time: orbit*, *Bullet time: fly-through*, *Bullet time: under fire*, *Artillery strike*, *Airship bombing* (1800), *Volcanic eruption* (117) |
| *Camera moves* | *Fly through the model*, *Low orbit*, *Rise from street to roof*, *Low-angle approach*, *Descend to street level*, *Pull back from close-up*, *Front view*, *Side pass*, and for a production chain *Follow production chain carts* |

**Lighting**

| Under | Lines |
|---|---|
| Compare | *Lighting profile A*, *Lighting profile B*. Each shows its current source. |
| Time | *Day*, *Dawn*, *Dusk*, *Night*, *Time of day…*, *Advance time of day*, *Switch to night* or *Switch to day* when available |
| Options | *Lock sun position*, *Electricity (Anno 1800)*, *Anti-aliasing*, *V-sync*, *Depth blur and contact shadows*, *Lighting settings…*, *Graphics settings…* |
| *Studio light* | *City*, *Courtyard*, *Forest*, *Interior*, *Night*, *Studio*, *Sunrise*, *Sunset* |

**View**

| Under | Lines |
|---|---|
| the menu itself | *Reset camera*, *Perspective*, *Previous frame*, *Next frame*, *Regional terrain*, *Switch island terrain*, *Ground height slider*, *Fields and modules*, *Edit module layout*, *Use custom layout*, *Work area and trees*, *Exploded view*, *Section cut and circular cutout*, *Zoom to selected part*, *Hide selected part*, *Isolate selected part*, *Show all parts*, *Save image as PNG*, *Copy image* |
| *Detail level* | *Best*, *LOD 0*, *LOD 1*, *LOD 2*, *LOD 3*, *LOD 4* |
| *Playback speed* | *0.1x*, *0.25x*, *0.5x*, *1x*, *2x*, *5x* |
| *Ground grid* | *Off*, *Game grid*, *Angled grid (Anno 117)*, *Subtle grid*, *High-contrast grid*, *Building plot* |
| *Exploded view options* | *Part labels and guides*, *Part details*, *Dust and weight*, *Cinematic camera*, *Part hierarchy* |
| *Inspect* | *Parts and materials*, *Wireframe*, *Light and particle markers*, *Bones*, *Dummies, blockers and lights*, *Highlight front and back faces*, *Texture sharpness*, *Brightness vs. game assets*, *Interior walls*, *Frame timing overlay*, *Trace slow frames*, *Identify performance bottlenecks* |

**Asset**

| Under | Lines |
|---|---|
| the menu itself | *Add to favorites*, *Back*, *Forward*, *Close asset*, *Compare assets…*, *Open in Blender*, *Export GLB…*, *Render still in Blender*, *Isolate model* |
| *Extraction options* | *Asset with models and textures*, *Images only*, *Textures: full size*, *Textures: medium*, *Textures: small*, *Textures: every size* |
| *Inspect* | *Dependencies*, *Source XML*, *Shared regional files*, *Buildings using this file*, *Asset diagnostics*, *Include nested props*, *Details bar* |

---

## Settings and folders

- **Settings** are kept in `%APPDATA%\anno-rda-extract\program.txt`, the logs in `logs` beside it. The window opens where it was, unless
  that place is no longer on a monitor; *Reset window size and position* helps.
- **What can be made again** (lists, pictures of the start screen) is in `%LOCALAPPDATA%\anno-rda-extract`; *Clear caches* empties it.
- **Extracted files** go to `AnnoRDA\1800` or `AnnoRDA\117` in your user folder until you choose another; *Open output folder* and
  *Choose output folder…* are in the *☰* menu.
- **Network access.** *Check for updates* contacts GitHub when you select it.
  It reads the latest release tag without downloading an installer.
  The user manual, issue form, releases page and Blender download page open in your web browser.

---

## From a terminal

The same program works without a window. `--help` lists the words, `--version` says which build it is, `--list-installs` names the games
it finds, and `--model <game folder> <file>` opens the window with that object.

**Extract.** The page *Extract* shows the line for what is chosen there. First the folder of the game, then where the files go:

```powershell
anno_asset_browser.exe --extract "D:\Games\Anno 1800" D:\Anno1800 --object data/graphics/buildings/production/heavy_06/heavy_06.cfg --convert png
```

| Words | What they do |
|---|---|
| `--object <file>`, `--textures full\|medium\|small\|every` | one object with all it needs, and how large its textures are |
| `--profile`, `--file`, `--folder`, `--type`, `--archive` | choose by profile, file, folder, file type or archive |
| `--without`, `--without-type`, `--without-archive` | leave these out |
| `--min-size`, `--max-size`, `--newer-than`, `--older-than` | choose by size or date |
| `--files-from`, `--folders-from` | a text file with one name in each line |
| `--changed` | only what patches added or replaced |
| `--convert png\|tga\|jpg\|bmp`, `--alpha`, `--delete-dds` | convert the textures |
| `--keep`, `--force`, `--keep-empty` | keep files that are there; write also when the drive seems too full; empty folders stay |
| `--drop <folder>` | leave these first folders out of the names |
| `--trial`, `--verify`, `--list` | only count; check afterwards; name every file |
| `--islands`, `--islands-xml` | the files inside the maps too; two of them of each map also as XML for Blender's island import (large) |

An unknown word stops it before anything is written.

**Ask.** `--ask <question> <game folder>` writes the answer:

| Question | What it answers |
|---|---|
| `info`, `order`, `check` | the game, the order of its archives, whether they can be read |
| `find <text> [how many]` | files with that in their name, and the archives that have them |
| `layers <file>`, `versions <file>` | every archive that has the file; what changed from one to the next |
| `sizes [depth] [how many]`, `profiles` | which folders are large; what each selection takes |
| `folder <extracted folder>` | whether it is the same as the game. `--quick`: names and sizes only. `--report <file>`: every difference |
| `folders <newer> <older>` | what is new, changed or gone between two extracted folders; the newer one first |
| `overwrites <page.html>` | the page about what later archives replace |
| `lost` | files that are named and not shipped |
| `glb <cfg or scene> <to>` | saves that object, or a kept scene, as a GLB file |

There are more questions than these: `--ask` with a word that it does not know lists them all.

`find`, `sizes` and `folder` take the same words for a choice of files as `--extract`:

```powershell
anno_asset_browser.exe --ask find "D:\Games\Anno 1800" hospital 20 --type cfg
```

---

## If something goes wrong

- **No game is found**: choose the folder with `maindata` in it (`Ctrl+O`), or set `ANNO1800_DIR` or `ANNO117_DIR` to it.
- **Many matches**: the list opens nothing by itself then. Type more of the name, or click a row.
- **A click on the list opens nothing you expect**: several things can have the same name (a farm and an ornament with a piece of
  its field, for example). A search opens the one that a player builds; the group above each row says what the others are.
- **The disk is too small**: a trial run (`F6`) counts first; the job stops before the drive is full.
- For slow previews, choose *View* → *Inspect* → *Identify performance bottlenecks*.
- For other problems, choose *☰* → *Help* → *Run app diagnostics*, then *Save diagnostic report*.
  Review the report before sharing it. *Report a problem* opens the issue form.
  *☰* → *Logs* includes *Open warnings and errors log*, *Open debug log* and *Open last asset log*.

---

## The older Python program

The program began as a command-line extractor in Python for **Anno 117**, **Anno 1800** and **Anno 2070**
(`app/anno_rda_extract.py`), and later got a window (`launcher.cmd`). It stays in the project until everything in its window has been
checked twice against the new one: [what is done and what is open](plans/python-to-rust.md). Only the Python program reads Anno 2070,
and only it runs on Linux and macOS. **All that follows, to the end of [Linux and macOS](#linux--macos), is about its commands.** Its
window has the same pages, menus and keys as the one described above, without what came later: the build menu, laying out
modules, the clock, work areas, the games' own grids and graphics settings. It keeps its settings in `%APPDATA%\anno-rda-extract\gui.json`.

It follows the game's **own load order** instead of guessing from file names: it reads `maindata\file_h.db` (117) or
`maindata\file.db` (1800), extracts every archive in that sequence, lets a later copy overwrite an earlier one, and applies the
entries that delete files a patch removed. (The Rust program does the same.) The command line needs only Python 3.10 or newer; the 3D
preview needs Pillow, and its converters lie in `tools\bin`.

The two installs measured here: 117 is 43 archives / 190 GiB on disk / 472,664 entries, merging to 430,926 paths (155.9 GiB). 1800 is
38 archives / 93 GiB / 540,433 entries, merging to 441,372 paths.

### Quick start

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

### Commands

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

### The load order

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

### Profiles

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

### Extract options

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

#### Selection filters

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

### Recipes

Everything (156 GiB / 430k files for 117, 75 GiB for 1800):

```bat
scripts\windows\rda-extract.cmd --game 117 --out D:\Anno117
scripts\windows\rda-extract.cmd --game 1800 --out D:\Anno1800
```

Blender add-on (buildings, props, models, decals, particles). Do **not** start by extracting the
whole game: pick the object you want and extract only its dependency closure.

Pick the object you want and extract only what it needs:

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
**129,718 files / 82.1 GiB** for 117 and **108,112 / 27.2 GiB** for 1800.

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

Only the images of one folder, converted:

```bat
scripts\windows\rda-extract.cmd --game 117 --out D:\Anno117-Textures --include "data/base/graphics/celtic/buildings/ornaments/fields/celtic_garden_01/maps/" --ext dds --convert-to png --delete-dds
```

Image export options are PNG/JPG/BMP, alpha `none`/`separate`/`premultiply`, and optional
`.dds` deletion. Conversion uses `tools/bin/texconv.exe` with `--ignore-mips`, so it reads only the
top mip. This mode does not carry Blender dependencies; `--deps` does.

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

### Seeing what patches overwrite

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

### What is big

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

### Verifying an extraction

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

#### Descriptor-chain audit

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

### Anno 1800 specifics

* Archives are `data0.rda` … `data33.rda` plus the language archives; `file.db` lists them in
  numeric order, so `data10` never sorts before `data2`.
* `data8.rda` keeps 5,278 live entries in memory-resident blocks (flag `4`): a contiguous data
  section, a 16-byte section-size field before the block header, and member offsets relative to
  the decoded section. The tool decodes them exactly like the project's reader does.
* 695 records name a member inside a `.a7m` (`<container>|gamedata.data`); they are skipped unless
  `--unpack-a7m` is given.

### Anno 2070 / RDA v2.0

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

### Manifest, log and exit codes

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

### Troubleshooting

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

### Evidence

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

### Linux / macOS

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
Tkinter (`sudo apt install python3-tk` on Debian and Ubuntu) enables the window. The compiled libraries are for Windows only; elsewhere Python does their work, more slowly. macOS uses `open`, Linux uses `xdg-open`, for the `--open` actions.

---

## For developers

The Blender add-on stays in Python, because Blender runs nothing else, and so do the scripts that run inside Blender. Everything
else moves to Rust, part by part; each part is compared with the Python it replaces.

| Folder in `rust\` | What it is for |
|---|---|
| `app` | the program: window, main loop, drawing, camera |
| `render` | draws a model with OpenGL: shaders, materials, order |
| `files` | archives, models, textures, assets and names |
| `effects` | film camera, assembling, breaking, falling, dust |
| `crowd` | people, holograms, layers, the pieces of a model |
| `cloth` | sails, banners and flags of both games |
| `picture`, `bridge` | what the Python viewer needs of the rest, and a guard for its calls |
| `screen`, `research`, `binja`, `binja-host` | tools for developers, not part of the app |

To build it (Rust 1.101; nothing is downloaded). The build folder stays outside the project:

```powershell
cd rust
$env:CARGO_TARGET_DIR = "$env:TEMP\anno-rust"
cargo build --release --offline -p anno_app
& "$env:TEMP\anno-rust\release\anno_asset_browser.exe"
```

`ANNO_NO_RUST=1` makes the Python program do without its compiled libraries, to compare. What the shows can do and what is open:
[show-effects-polish.md](plans/show-effects-polish.md).

| Folder of the project | What is in it |
|---|---|
| `rust\` | the program |
| `docs\` | findings and plans; `docs\README.md` says what is where |
| `tools\bin\` | the built program and the converters of the Python program |
| `tools\blender-addons\`, `tools\blender-scripts\` | the Blender add-on, and what the program runs inside Blender |
| `tools\dev\` | tools for whoever works on the project; its `README.md` says which for what |
| `app\`, `scripts\`, `presets\`, `tests\`, `launcher.cmd`, `launcher.sh` | the older Python program |
| `AGENTS.md` | rules for everybody, and every AI agent, who changes the code |
