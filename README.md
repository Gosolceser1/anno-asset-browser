# Anno Asset Browser

Explore **Anno 1800** and **Anno 117: Pax Romana** models, animations and textures
from your installed games. Inspect an asset in 3D, extract its files or send it to Blender.

**[Download for Windows](https://github.com/Gosolceser1/anno-asset-browser/releases/latest)** ·
[User manual](docs/shared/manual.md) · [Release notes](rust/app/CHANGELOG.md) ·
[Report a problem](https://github.com/Gosolceser1/anno-asset-browser/issues/new?template=problem.yml)

## Get started

You need Windows 10 or 11, current graphics drivers and at least one supported game.

1. Extract the entire browser ZIP and run `anno_asset_browser.exe`. The executable is unsigned.
2. Select your game. If it is missing, press **Ctrl+O** and choose the folder containing `maindata`.
3. Search by name or GUID. For example, in Anno 1800, enter `1010464` and select **Hospital**.
   Drag to rotate the model, scroll to zoom and press **F** to reset the camera.

<p align="center">
  <img src="docs/pictures/hero-colosseum-whirlwind.jpg" alt="The Whirlwind show lifts sections of the Anno 117 Colosseum above the arena at dusk" width="760">
</p>

## What you can do

- **Browse** assets by name, GUID or file path.
- **Inspect** materials, textures and animations in 3D. Press **R** to compare lighting profiles.
- **Explore** parts with **E**. Double-click to isolate a piece or play a cinematic show.
- **Preview** local scenes and mods without changing the installed game.
- **Extract** selected files and convert textures to PNG.
- **Export** models as GLB or open them in Blender.

## Versions and support

The [v0.0.20 manual](https://github.com/Gosolceser1/anno-asset-browser/blob/v0.0.20/docs/shared/manual.md)
covers that release. The [source manual](docs/shared/manual.md) also covers preview features
such as faster ZIP64 mod previews, texture navigation, asset history and the Noria controls.
See [tested features and known limits](docs/README.md#what-works-and-what-still-needs-checking)
for differences between the viewer and the games, including
[how the viewer handles reflections in Anno 117](docs/shared/fixes/rendering-and-materials.md#reflections-without-a-previous-frame-in-anno-117).

[Request a feature](https://github.com/Gosolceser1/anno-asset-browser/issues/new?template=wish.yml) ·
[Build from source](tools/dev/README.md#build-the-browser) ·
[Documentation and research](docs/README.md) · [More screenshots](docs/README.md#front-page-pictures)

## Credits

Unofficial fan project. Ubisoft owns the games and their assets. Game files are read locally.
The Blender workflow uses [rdm4](https://github.com/lukts30/rdm4) by lukts30 (GPL-3.0)
and [DirectXTex](https://github.com/Microsoft/DirectXTex) by Microsoft (MIT).
Studio lighting uses Greg Zaal's [Poly Haven](https://polyhaven.com) HDRIs (CC0).
