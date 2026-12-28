What lies in this folder
========================

anno_asset_browser.exe
  The program, all of it in Rust: this is the one to start. Built from rust\app.

rdm4-bin.exe, texconv.exe
  Two programs of others. The program hands them to Blender (Open in Blender) and to the Python
  program; what it shows, exports and extracts itself it does without them.
  * rdm4 0.12.0-alpha.1 by lukts30 (GPL-3.0), https://github.com/lukts30/rdm4
    Turns the games' .rdm models into glTF and back. Changed here in one place: primitives without
    an index are skipped, where BufferContainer::get_padded_added stopped the program.
  * texconv, Microsoft DirectXTex (MIT), https://github.com/Microsoft/DirectXTex
    Turns .dds textures into other pictures. Not changed.

anno_cloth.dll, anno_crowd.dll, anno_effects.dll, anno_files.dll, anno_picture.dll
  Only for the old Python program (anno-rda-gui.cmd). They go together with it.

Old versions and backups do not belong here.
