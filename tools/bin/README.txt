Start Anno Asset Browser
========================

anno_asset_browser.exe
  Run this file to open the Rust application. Check the title bar for the
  installed version. See Help > What's new for the notes that came with it.

rdm4-bin.exe, texconv.exe
  These utilities support the Blender and legacy Python workflows. The Rust
  browser can preview assets, extract files and export GLB on its own.
  * rdm4 0.12.0-alpha.1 by lukts30 (GPL-3.0), https://github.com/lukts30/rdm4
    Converts RDM models to glTF and back. This build skips primitives without
    an index to avoid a failure in BufferContainer::get_padded_added.
  * texconv, Microsoft DirectXTex (MIT), https://github.com/Microsoft/DirectXTex
    Converts DDS textures to other image formats. Unmodified.

anno_cloth.dll, anno_crowd.dll, anno_effects.dll, anno_files.dll, anno_picture.dll
  The legacy Python launcher (anno-rda-gui.cmd) loads these libraries.
  Keep them together if you still use that launcher.
