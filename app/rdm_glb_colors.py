"""Preserve RDM C4b streams that bundled RDM4 omits from its GLB export.

The resulting custom GLTF attributes keep the source bytes without assigning
game-specific shader meaning to either plant color channel.
"""
from __future__ import annotations

import struct

import glb_io


class RdmColorRecoveryError(ValueError):
    """The source RDM's color descriptors cannot be safely mapped."""


def _u32(data, offset, byteorder):
    if offset < 0 or offset + 4 > len(data):
        raise RdmColorRecoveryError(f"RDM pointer/field out of range at {offset:#x}")
    return int.from_bytes(data[offset:offset + 4], byteorder)


def extract_rdm_c4b_channels(data):
    """Read packed C4b channels using the RDM descriptor layout."""
    if len(data) < 0x24 or data[:3] != b"RDM":
        raise RdmColorRecoveryError("not a supported RDM mesh")
    byte_order = data[3]
    if byte_order not in (0, 1):
        raise RdmColorRecoveryError(f"unknown RDM byte-order marker {byte_order}")
    endian = "big" if byte_order == 0 else "little"

    header_count = _u32(data, 0x14, endian)
    header_size = _u32(data, 0x18, endian)
    if header_count != 1 or header_size not in (48, 52):
        raise RdmColorRecoveryError(
            f"unsupported RDM header container ({header_count}, {header_size})")
    header_row = 0x1C
    meta_start = _u32(data, header_row + 4, endian) - 8
    meta_count = _u32(data, meta_start, endian)
    meta_size = _u32(data, meta_start + 4, endian)
    if meta_count != 1:
        raise RdmColorRecoveryError(
            f"RDM has {meta_count} Meta records; RDM4 exports only the first")
    if meta_size not in (68, 92):
        raise RdmColorRecoveryError(f"unsupported RDM Meta record size {meta_size}")
    meta_row = meta_start + 8

    # Meta.format_identifiers points to one VertId; VertId points to the
    # 16-byte vertex-descriptor table.
    vert_id_container = _u32(data, meta_row + 4, endian) - 8
    if _u32(data, vert_id_container, endian) != 1:
        raise RdmColorRecoveryError("RDM format-identifiers container is not singular")
    vert_id_size = _u32(data, vert_id_container + 4, endian)
    if vert_id_size < 4:
        raise RdmColorRecoveryError(f"invalid RDM VertId size {vert_id_size}")
    vert_id_row = vert_id_container + 8
    descriptor_container = _u32(data, vert_id_row, endian) - 8
    descriptor_count = _u32(data, descriptor_container, endian)
    descriptor_size = _u32(data, descriptor_container + 4, endian)
    if descriptor_size != 16:
        raise RdmColorRecoveryError(
            f"unsupported RDM vertex descriptor size {descriptor_size}")

    descriptors = []
    vertex_stride = 0
    storage_sizes = {3: 2, 5: 4, 6: 2, 7: 4}
    for index in range(descriptor_count):
        offset = descriptor_container + 8 + index * descriptor_size
        semantic, storage, interpretation, component_count = (
            _u32(data, offset + field * 4, endian) for field in range(4))
        scalar_size = storage_sizes.get(storage)
        if scalar_size is None:
            raise RdmColorRecoveryError(
                f"unsupported RDM vertex storage type {storage}")
        byte_count = scalar_size * component_count
        descriptors.append(
            (semantic, storage, interpretation, component_count,
             vertex_stride, byte_count))
        vertex_stride += byte_count

    vertex_container = _u32(data, meta_row + 12, endian) - 8
    vertex_count = _u32(data, vertex_container, endian)
    declared_stride = _u32(data, vertex_container + 4, endian)
    if vertex_count == 0:
        raise RdmColorRecoveryError("RDM vertex container is empty")
    if vertex_stride != declared_stride:
        raise RdmColorRecoveryError(
            f"RDM vertex descriptors total {vertex_stride} bytes, "
            f"container declares {declared_stride}")
    vertex_data_start = vertex_container + 8
    if vertex_data_start + vertex_count * declared_stride > len(data):
        raise RdmColorRecoveryError("RDM vertex buffer extends beyond file")

    channels = []
    vertices = bytes(memoryview(data)[
        vertex_data_start:vertex_data_start + vertex_count * declared_stride])
    half_fmt = f"{'>' if endian == 'big' else '<'}{4 * vertex_count}e"

    def of_each_vertex(offset, size):
        """The *size* bytes at *offset* of every vertex, one vertex after another."""
        found = bytearray(vertex_count * size)
        for byte in range(size):
            found[byte::size] = vertices[offset + byte::declared_stride]
        return found

    for semantic, storage, interpretation, component_count, offset, byte_count in descriptors:
        if semantic != 5:  # VertexSemantic::Color in RDM4.
            continue
        if storage == 5 and component_count == 1 and byte_count == 4:
            stream = of_each_vertex(offset, 4)
        elif storage == 6 and component_count == 4 and byte_count == 8:
            # 140 Anno 117 meshes (e.g. roman_gate_wood_die_04_*, impact_ground_*)
            # store 4 half-float (F16) color components; rdm_mesh quantizes them
            # to 0..255 bytes the same way.
            # What is no number is 0.
            stream = [int(round(min(1.0, value) * 255.0)) if value > 0.0 else 0
                      for value in struct.unpack(half_fmt, of_each_vertex(offset, 8))]
        else:
            raise RdmColorRecoveryError(
                "RDM color channel is not the verified packed C4b format "
                f"(storage={storage}, count={component_count}, "
                f"interpretation={interpretation})")
        channels.append({
            "componentType": 5121,  # GL_UNSIGNED_BYTE
            "normalized": True,
            "interpretation": interpretation,
            "sourceByteOrder": endian,
            "data": bytes(stream),
        })
    return vertex_count, channels


def add_rdm_c4b_channels_to_glb(glb_path, rdm_data):
    """Attach source C4b bytes as custom, non-shading GLB attributes."""
    vertex_count, channels = extract_rdm_c4b_channels(rdm_data)
    if not channels:
        return ()

    with open(glb_path, "rb") as fh:
        raw = fh.read()
    try:
        glb = glb_io.parse_glb(raw, strict=True)
    except glb_io.GlbFormatError as exc:
        raise RdmColorRecoveryError(f"invalid GLB: {exc}") from None
    document = glb.doc
    binary = bytes(glb.binary)
    json_chunks = glb.count(glb_io.JSON_CHUNK)
    binary_chunks = glb.count(glb_io.BIN_CHUNK)
    extra_chunks = [(kind, bytes(payload)) for kind, payload in glb.extra_chunks]
    if json_chunks != 1 or binary_chunks != 1:
        raise RdmColorRecoveryError("expected one JSON chunk and one BIN chunk")
    if (not isinstance(document, dict) or not document.get("meshes")
            or not document.get("buffers")):
        raise RdmColorRecoveryError("GLB has no mesh or buffer to augment")
    if len(document["buffers"]) != 1 or document["buffers"][0].get("uri"):
        raise RdmColorRecoveryError("expected RDM4's single embedded GLB buffer")
    if document["buffers"][0].get("byteLength", 0) > len(binary):
        raise RdmColorRecoveryError("GLB buffer length exceeds its BIN chunk")

    primitives = [
        primitive for mesh in document["meshes"]
        for primitive in mesh.get("primitives", [])
    ]
    if not primitives:
        raise RdmColorRecoveryError("GLB has no primitives to augment")
    for primitive in primitives:
        position_index = primitive.get("attributes", {}).get("POSITION")
        if position_index is None:
            raise RdmColorRecoveryError("GLB primitive has no POSITION accessor")
        try:
            actual_count = document["accessors"][position_index]["count"]
        except (IndexError, KeyError, TypeError) as exc:
            raise RdmColorRecoveryError(
                "GLB primitive references an invalid POSITION accessor") from exc
        if actual_count != vertex_count:
            raise RdmColorRecoveryError(
                f"RDM has {vertex_count} vertices but GLB POSITION has {actual_count}")

    current_binary = bytearray(binary)
    if len(current_binary) % 4:
        current_binary.extend(b"\0" * ((-len(current_binary)) % 4))
    added = []
    interpretations = []
    for channel_index, channel in enumerate(channels):
        semantic = f"_ANNO_C4B_{channel_index}"
        if any(semantic in primitive.get("attributes", {}) for primitive in primitives):
            continue
        vertex_bytes = channel["data"]
        if len(vertex_bytes) != vertex_count * 4:
            raise RdmColorRecoveryError(
                f"{semantic} has {len(vertex_bytes)} bytes for {vertex_count} vertices")
        view_index = len(document.setdefault("bufferViews", []))
        document["bufferViews"].append({
            "buffer": 0,
            "byteOffset": len(current_binary),
            "byteLength": len(vertex_bytes),
            "target": 34962,  # GL_ARRAY_BUFFER
        })
        accessor_index = len(document.setdefault("accessors", []))
        document["accessors"].append({
            "bufferView": view_index,
            "componentType": channel["componentType"],
            "normalized": channel["normalized"],
            "count": vertex_count,
            "type": "VEC4",
        })
        for primitive in primitives:
            primitive.setdefault("attributes", {})[semantic] = accessor_index
        current_binary.extend(vertex_bytes)
        added.append(semantic)
        interpretations.append(channel["interpretation"])

    if not added:
        return ()
    document["buffers"][0]["byteLength"] = len(current_binary)
    asset = document.setdefault("asset", {})
    extras = asset.setdefault("extras", {})
    metadata = {
        "attributes": added,
        "interpretations": interpretations,
        "sourceByteOrder": channels[0]["sourceByteOrder"],
        "rendered_by_preview": False,
        "shader_mapping": "unknown",
    }
    extras["annoRdaC4bStreams"] = metadata
    for mesh in document["meshes"]:
        mesh.setdefault("extras", {})["annoRdaC4bStreams"] = metadata

    glb_io.write_glb_file(glb_path, document, bytes(current_binary), extra_chunks,
                          atomic=True)
    return tuple(added)
