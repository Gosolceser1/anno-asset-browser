# ##### BEGIN GPL LICENSE BLOCK #####
#
# This program is free software; you can redistribute it and/or
# modify it under the terms of the GNU General Public License
# as published by the Free Software Foundation; either version 2
# of the License, or (at your option) any later version.
#
# ##### END GPL LICENSE BLOCK #####
"""RDM vertex formats accepted by the bundled rdm4 GLTF-to-RDM converter."""

RDM4_VERTEX_FORMAT_ITEMS = (
    ("P4h_N4b_G4b_B4b_T2h",
     "Default (P4h_N4b_G4b_B4b_T2h)",
     "Packed position, normal, tangent and UV format."),
    ("P4h_N4b_G4b_B4b_T2h_I4b",
     "Animated (P4h_N4b_G4b_B4b_T2h_I4b)",
     "Animated format with joints; set NumBonesPerVertex to 1."),
    ("P4h_N4b_G4b_B4b_T2h_I4b_W4b",
     "Weighted animation (P4h_N4b_G4b_B4b_T2h_I4b_W4b)",
     "Weighted animated format; set NumBonesPerVertex to 4."),
)
RDM4_VERTEX_FORMATS = frozenset(item[0] for item in RDM4_VERTEX_FORMAT_ITEMS)


def validate_rdm4_export(object_class_name, vertex_format, material_vertex_formats=()):
    """Reject formats the configured exporter cannot safely encode."""
    if object_class_name == "Cloth":
        raise ValueError(
            "The bundled rdm4 converter does not advertise the Anno cloth "
            "vertex format; export this object as GLB instead.")
    if vertex_format not in RDM4_VERTEX_FORMATS:
        raise ValueError(f"rdm4 does not support vertex format {vertex_format!r}")
    mismatches = sorted({
        material_format for material_format in material_vertex_formats
        if material_format and material_format != vertex_format
    })
    if mismatches:
        raise ValueError(
            f"selected vertex format {vertex_format!r} does not match material "
            f"format(s): {', '.join(repr(value) for value in mismatches)}")
