"""What comes and goes while an object of the games works: hot steel, a lamp, a load on a hook.

The GLB says when (``rust/export/src/comes.rs``), and here it becomes keys on Blender's timeline that
begin again with each round.
"""
import bpy
from blender_smoke import number_of


def configure_anno_comes(glb):
    """Gives each such object and lamp its keys: how many."""
    nodes = glb.doc.get("nodes") or ()
    when = {number: said["comes"] for number, node in enumerate(nodes)
            if (said := (node.get("extras") or {}).get("annoRda") or {}).get("comes")}
    found = {number_of(own): own for own in bpy.data.objects} if when else {}
    count = 0
    for number, own in when.items():
        holds = found.get(number)
        if holds is None:
            continue
        for part in (holds, *holds.children_recursive):
            if part.type == "LIGHT" and part == holds:
                part.data = part.data.copy()        # several lamps can share one
                _keys(part.data, "energy", own, part.data.energy, False)
            elif part.type == "MESH":
                for name in ("hide_render", "hide_viewport"):
                    _keys(part, name, own, 1.0, True)
        count += 1
    return count


def _keys(owner, name, when, whole, hides):
    scene = bpy.context.scene
    second = scene.render.fps / scene.render.fps_base
    pairs = [(at * second, float(share <= 0.0) if hides else share * whole)
             for at, share in when["keys"]]
    if when["round"]:
        pairs.append((when["round"] * second, pairs[0][1]))
    owner.keyframe_insert(name, frame=0)
    motion = owner.animation_data
    channels = motion.action.layers[0].strips[0].channelbag(motion.action_slot).fcurves
    curve = next(own for own in channels if own.data_path == name)
    curve.keyframe_points.add(len(pairs) - 1)
    curve.keyframe_points.foreach_set("co", [part for pair in pairs for part in pair])
    steps = bpy.types.Keyframe.bl_rna.properties["interpolation"].enum_items["CONSTANT"].value
    curve.keyframe_points.foreach_set("interpolation", [steps] * len(pairs))
    curve.update()
    if when["round"]:
        curve.modifiers.new("CYCLES")
