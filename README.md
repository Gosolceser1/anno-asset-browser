<h1 align="center">Anno Asset Browser</h1>

<p align="center">
  Browse, preview and export the buildings, ships and units of
  <b>Anno 1800</b> and <b>Anno 117: Pax Romana</b>, straight from the game's own files.
</p>

<p align="center">
  <img src="docs/pictures/hero-colosseum-whirlwind.jpg" alt="Whirlwind destruction lifts the rings of the Anno 117 Colosseum at dusk, with the crowd still in the stands" width="900">
</p>

<table align="center">
  <tr>
    <td align="center"><img src="docs/pictures/palace.jpg" alt="The Palace of Anno 1800" width="290"><br><sub>The Palace · Anno 1800</sub></td>
    <td align="center"><img src="docs/pictures/clipper.jpg" alt="A clipper of Anno 1800 under full sail" width="290"><br><sub>A clipper under sail · Anno 1800</sub></td>
    <td align="center"><img src="docs/pictures/baths.jpg" alt="The Roman baths of Anno 117" width="290"><br><sub>The baths · Anno 117</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/pictures/skyscraper.jpg" alt="The skyscraper monument of Anno 1800" width="290"><br><sub>The skyscraper · Anno 1800</sub></td>
    <td align="center"><img src="docs/pictures/iron-tower.jpg" alt="The iron tower of Anno 1800" width="290"><br><sub>The iron tower · Anno 1800</sub></td>
    <td align="center"><img src="docs/pictures/lighthouse.jpg" alt="The Egyptian lighthouse of Anno 117" width="290"><br><sub>The lighthouse · Anno 117</sub></td>
  </tr>
</table>

<p align="center"><sub>Every picture is drawn by the program from the game's files, nothing retouched.</sub></p>

<p align="center"><i>Unofficial fan tool. Not affiliated with or endorsed by Ubisoft; Anno is a trademark of Ubisoft.</i></p>

## What it does

- **Finds anything.** Search about 25,000 objects of Anno 1800 and 38,000 of Anno 117 by name, number or file.
- **Shows it as the game does.** Models with their materials, animations, people, smoke, light by day and night,
  and what the game mounts on them: guns, wagons, flags, quays.
- **Plays shows.** Choose from around 50 effects with camera moves and sound, from assembly to *Artillery strike*.
- **Extracts.** Single objects or whole selections, in the game's own load order, with textures converted to PNG.
- **Exports.** GLB files, and a hand-over to Blender with the add-on in `tools/blender-addons`.
- **Never writes to the game.** Right-click removal in build mode changes only your local scene.

## Get it

Windows 10 or 11, a graphics card with current drivers, and an installed Anno 1800 or Anno 117.

**[Download the newest version](https://github.com/Gosolceser1/anno-asset-browser/releases/latest)**: unpack the zip anywhere and start
`anno_asset_browser.exe`. Windows may warn about an unknown program, because it is not signed.
From v0.0.21, **Help → Check for updates** compares your version with the latest stable release.
For changes still in development, see [preview controls](docs/shared/manual.md#look-at-it),
[mod support, graphics and known limits](docs/README.md#what-works-and-what-still-needs-checking).

Or build it yourself (Rust 1.101, nothing is downloaded):

```powershell
cd rust
$env:CARGO_TARGET_DIR = "$env:TEMP\anno-rust"
cargo build --release --offline -p anno_app
& "$env:TEMP\anno-rust\release\anno_asset_browser.exe"
```

What changed in each version: [the change log](rust/app/CHANGELOG.md).

## Where it stands

This section describes the current source build. Some features are still
in development and will appear in a future download.

Daylight keeps moving at 0.1× speed in both games.
New profiles open objects without starting a random show. Painted trees appear in 3D and the ground extends
under work areas. Anno 1800 roads keep generated trees off their tiles even without carts.
Newly placed woodcutters grow trees over time. Anno 1800 chains with working
woods open with them visible. Chain previews check ordinary plots against the
island's construction areas, height and rivers. Toys can now use New World terrain.
Generated land views leave out shore-only stages and explain why in Info.
Turn off terrain to inspect the full chain, including the Electricity railway.
Info checks painted rail connections and reports how many producers can reach
a warehouse by road. The viewer checks grass and flowers against streets and rails.
Mine slots, actual shores, train dispatch and warehouse stock remain incomplete.
Change **Regional terrain** while an Anno 1800 chain loads to keep that chain on the
new ground. Choose **View → Switch island terrain**. Build mode reuses the preview reader
when you place several buildings. Use **☰ → Mods and external files** to open a
folder, a CFG or a single-volume ZIP64 mod. The browser checks both games in one scan.
The sidebar starts with the mod's assets. Use **Close mod preview** to cancel
loading or return to the game. **Back** and **Forward** follow your asset history.
Anno 117 counts unpacked folders as installed.
Larger scenes can play sounds beyond the fourth
building, including separate loops for nearby copies in Anno 1800.
Graphics settings explain how presets affect workers in both games.
If audio output fails, toggle **Enable sound** to retry.
Anno 1800 airships and rubble in shows now use the scene's sky lighting.
The viewer also reads PNG transparency keys. The [benchmark guide](tools/dev/README.md)
covers image comparisons and [mod loading times](tools/dev/README.md#measuring-mod-loading).
This version restores two inherited Anno 1800 cattle pasture appearances
and identifies missing field boundaries in the Anno 117 chain log.
See [the 26 affected chains](docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md#which-chains-omit-fields).

| | Anno 1800 | Anno 117 |
|---|---|---|
| Asset list, search, Info | yes | yes |
| 3D view with animations and people | yes | yes |
| Shows and film camera | yes | yes |
| Extraction, GLB export, Blender | yes | yes |
| Graphics settings like the game's | yes | yes |

The program is being moved from Python to Rust. The Rust program (`rust/app`) is the one to use; the older Python app
(`launcher.cmd`) is kept until every button of its window has been checked twice against the new one. Each part is
rebuilt from what the game's own program and files do, not from how it looks:
[what is done and what is open](docs/shared/plans/show-effects-polish.md).

## Documentation

| | |
|---|---|
| [The manual](docs/shared/manual.md) | every command, option and recipe, with the command-line extractor |
| [Change log](rust/app/CHANGELOG.md) | what each version added, changed and fixed |
| [Documentation index](docs/README.md) | how both engines work, per game and per subsystem |
| [Python to Rust](docs/shared/plans/python-to-rust.md) | the double check of the two windows, row by row |

## Problems and wishes

Open an issue on this page and say which game, which object (its name or number) and what you saw. The Debug report of the
object (Tools) says the rest and can be attached.

## Credits

- The games, their files and everything shown from them belong to Ubisoft. This program ships none of them; it reads your own install.
- [rdm4](https://github.com/lukts30/rdm4) by lukts30 (GPL-3.0) turns the games' models into glTF for Blender.
- [DirectXTex texconv](https://github.com/Microsoft/DirectXTex) by Microsoft (MIT) converts textures for Blender.
- The studio lights are HDRIs by Greg Zaal, [Poly Haven](https://polyhaven.com) (CC0).

## The folders

| Folder | Holds |
|---|---|
| `rust/` | the program and its tools, one crate per area |
| `docs/` | the manual and what was decoded of both engines |
| `tools/` | the Blender add-on and scripts; the built developer tools are a [download](https://github.com/Gosolceser1/anno-asset-browser/releases/latest/download/anno-dev-tools.zip), [what each is for](tools/dev/README.md) |
| `app/`, `tests/`, `presets/`, `scripts/` | the older Python app and its launchers |
