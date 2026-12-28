"""Keep a mesh's shading normals right when it is mirrored along X.

Blender stores custom normals relative to each face corner. Flipping the faces
of a mirrored mesh leaves those stored values behind, so smooth corners point
the wrong way. Mirroring twice (import, then export) cancels that out, which is
why a mesh imported before this fix must still be exported without it: only
meshes that carry KEEP_NORMALS_KEY are corrected.
"""

KEEP_NORMALS_KEY = "anno_keep_normals"


def corners(mesh):
    """(face index, vertex index) of every face corner, in corner order."""
    result = [None] * len(mesh.loops)
    for face in mesh.polygons:
        for corner in face.loop_indices:
            result[corner] = (face.index, mesh.loops[corner].vertex_index)
    return result


def mirrored_normals(mesh):
    """{corner: normal mirrored along X}, or None when the mesh has nothing to keep."""
    if not mesh.get(KEEP_NORMALS_KEY) or not mesh.has_custom_normals:
        return None
    normals = {}
    for corner, normal in zip(corners(mesh), mesh.corner_normals):
        x, y, z = normal.vector
        normals[corner] = (-x, y, z)
    return normals


def restore_normals(mesh, normals):
    """Write *normals* back; flipping a face reorders its corners, so match them by vertex."""
    if normals is not None:
        mesh.normals_split_custom_set([normals[corner] for corner in corners(mesh)])
