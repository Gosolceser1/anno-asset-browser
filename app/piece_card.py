"""What the card says of a piece of the model, in order: how it looks and how large it
is, and in sections that fold its model, its material and where the CFG places it."""
from __future__ import annotations

from pathlib import PurePosixPath

import clicked_facts
from exploded_card import GAP, Action, Section
from texture_strip import TexturesLine

COPY = "Copy this material for a CFG ({})"


def lines(groups, measures, slope, textures):
    """The lines about a piece that was clicked. *groups*: clicked_facts.groups;
    *measures*: the lines of its size and its walls; *slope*: part_ground.lines;
    *textures*: clicked_facts.textures."""
    placing, mesh, look, files = ({line.label: line for line in group} for group in groups)
    measures = {line[0]: line for line in measures}
    if textures and "Textures" in files:
        files = {"Textures": TexturesLine("Textures", files["Textures"].text, textures)}
    pixels, sharp = look.pop("Texture size", None), look.pop("Sharpness", None)
    block = look.pop(clicked_facts.BLOCK, None)
    texture = [line.text for line in (pixels, sharp) if line]
    shown = (*files.values(),
             *([("Texture", ", ".join(texture))] if texture else ()),
             *_taken(measures, "Size"), *_taken(mesh, "Triangles"),
             *([Action(COPY.format(f"{len(block.copied.splitlines())} lines"), block.copied)]
               if block else ()))
    file = _taken(placing, "Model")
    model = (*mesh.values(), *_taken(look, "Animations"), *measures.values(),
             *_taken(placing, "Wind"), *slope)
    if file:
        about = (GAP, Section("Model"), *file, *model, GAP, Section("Material"), *look.values())
    else:                       # the CFG itself makes the plate of a ground decal
        about = (GAP, Section("Material"), *look.values(), *model)
    return *shown, *about, GAP, Section("Placement"), *placing.values()


def lines_alone(file, walls, facts, textures):
    """The lines about a part that is shown alone, all of its materials together. *file*:
    the name of its model; *walls*: part_facts.origin, if any; *facts*: part_facts.lines;
    *textures*: clicked_facts.first_textures."""
    facts = {line[0]: line for line in facts}
    named = _taken(facts, "Textures")
    if textures:
        named = (TexturesLine("Textures", "\n".join(
            PurePosixPath(path).name for _cfg, path in textures), textures, same_kind=True),)
    known = [("Material", *line[1:]) for line in _taken(facts, "Materials")]
    return (*named, *_taken(facts, "Size"), *_taken(facts, "Triangles"),
            GAP, Section("Model"), ("Model", file), *_taken(facts, "Starts at"), *walls,
            GAP, Section("Material"), *known, *facts.values())


def _taken(lines_by_label, label):
    """The line *label*, taken out; nothing without one."""
    return (lines_by_label.pop(label),) if label in lines_by_label else ()
