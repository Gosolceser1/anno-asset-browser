"""Convert RDM files that hold several mesh (Meta) records.

The bundled rdm4 exports only the first Meta record of an RDM. Character and
unit models often store each body part as its own Meta record (the Egypt
archer has 12), so a plain conversion shows a fragment of the model. Each Meta
record is self-contained (its own vertex, index and sub-mesh tables, addressed
by absolute offsets), so the file can be split into single-Meta copies,
converted one by one, and merged back into one GLB. The skeleton and material
list are shared, so the pieces keep the same skin and material indices.
"""
from __future__ import annotations

import json
import os
import struct

try:  # Blender add-on package imports these as siblings.
    from .glb_io import GLB_MAGIC, parse_glb, write_glb_file
except ImportError:
    from glb_io import GLB_MAGIC, parse_glb, write_glb_file


def _meta_container(data):
    """Return (byteorder, offset, count, size) of the Meta container or None."""
    if len(data) < 0x24 or data[:3] != b"RDM" or data[3] not in (0, 1):
        return None
    order = "big" if data[3] == 0 else "little"

    def u32(offset):
        if offset < 0 or offset + 4 > len(data):
            raise ValueError("out of range")
        return int.from_bytes(data[offset:offset + 4], order)

    try:
        if u32(0x14) != 1 or u32(0x18) not in (48, 52):
            return None
        container = u32(0x1C + 4) - 8
        count, size = u32(container), u32(container + 4)
    except ValueError:
        return None
    if size not in (68, 92) or not 0 < count < 4096:
        return None
    if container + 8 + count * size > len(data):
        return None
    return order, container, count, size


def meta_count(data):
    info = _meta_container(data)
    return info[2] if info else 0


def split_meta_records(data):
    """Return one single-Meta RDM per Meta record ([data] if there is one)."""
    info = _meta_container(data)
    if not info or info[2] <= 1:
        return [data]
    order, container, count, size = info
    skins = _skin_container(data, order)
    pieces = []
    for index in range(count):
        piece = bytearray(data)
        piece[container:container + 4] = (1).to_bytes(4, order)
        row = container + 8 + index * size
        piece[container + 8:container + 8 + size] = data[row:row + size]
        if skins:
            # rdm4 reads exactly one skeleton record. A file with one per
            # mesh (117 horses: body, mane, tail) keeps only this mesh's.
            skin_at, skin_count, skin_size = skins
            field = container + 8 + _MESH_SKELETON
            skeleton = int.from_bytes(piece[field:field + 4], order)
            if skeleton < skin_count:
                piece[skin_at:skin_at + 4] = (1).to_bytes(4, order)
                source = skin_at + 8 + skeleton * skin_size
                piece[skin_at + 8:skin_at + 8 + skin_size] =                     data[source:source + skin_size]
                piece[field:field + 4] = (0).to_bytes(4, order)
        pieces.append(bytes(piece))
    return pieces


_MESH_SKELETON = 24  # MeshRecord::SKELETON (anno-editor rdm.rs)


def _skin_container(data, order):
    """(offset, count, size) of a skeleton container holding several records."""
    try:
        pointer = int.from_bytes(data[0x1C + 12:0x1C + 16], order)
        if not pointer or pointer < 8 or pointer > len(data):
            return None
        at = pointer - 8
        count = int.from_bytes(data[at:at + 4], order)
        size = int.from_bytes(data[at + 4:at + 8], order)
    except (ValueError, IndexError):
        return None
    if count <= 1 or not 4 <= size <= 256 or at + 8 + count * size > len(data):
        return None
    return at, count, size


def _read_glb(path):
    with open(path, "rb") as fh:
        data = fh.read()
    if len(data) < 12 or struct.unpack_from("<I", data, 0)[0] != GLB_MAGIC:
        raise ValueError(f"{path} is not a GLB")
    glb = parse_glb(data)
    if glb.doc is None:
        raise ValueError(f"{path} has no JSON chunk")
    return glb.doc, bytes(glb.binary)


def _write_glb(path, doc, binary):
    write_glb_file(path, doc, binary)


def merge_glbs(paths, out_path):
    """Merge rdm4 GLBs of one RDM's Meta pieces into ``out_path``.

    The piece with the longest material list is the base (rdm4 writes
    materials up to the highest index a piece uses, and the list is the RDM's
    shared one). The other pieces contribute only their mesh primitives.

    A file may hold one skeleton copy per mesh, each in its own joint order
    (a 117 horse's body, tail and mane: anno-editor ``Skeleton`` docs). Each
    piece's JOINTS_n are therefore remapped by joint name onto the base
    skin; keeping the raw indices drove pieces with the wrong bones. A
    joint the base skin lacks (a bike's wheels and handlebar, each mesh with
    a one-joint skeleton of its own) is added to it, with its rest transform
    and inverse bind, so its mesh keeps its own bone.
    """
    docs = [_read_glb(path) for path in paths]
    if not docs:
        raise ValueError("no GLB pieces to merge")
    base_index = max(range(len(docs)),
                     key=lambda i: (len(docs[i][0].get("materials", [])), -i))
    doc, binary = docs[base_index]
    binary = bytearray(binary)
    if not doc.get("meshes"):
        raise ValueError("base GLB piece has no mesh")
    target = doc["meshes"][0]["primitives"]
    doc.setdefault("bufferViews", [])
    doc.setdefault("accessors", [])
    base_joints = _skin_joint_names(doc)
    base_slot = {name.lower(): slot for slot, name in enumerate(base_joints) if name}
    remap_stats = {"pieces": 0, "unmatched": 0}
    adopted_ibms = []
    for index, (other, other_bin) in enumerate(docs):
        if index == base_index:
            continue
        binary.extend(b"\0" * ((-len(binary)) % 4))
        bin_offset = len(binary)
        binary.extend(other_bin)
        view_offset = len(doc["bufferViews"])
        for view in other.get("bufferViews", []):
            view = dict(view)
            view["buffer"] = 0
            view["byteOffset"] = view.get("byteOffset", 0) + bin_offset
            doc["bufferViews"].append(view)
        accessor_offset = len(doc["accessors"])
        for accessor in other.get("accessors", []):
            accessor = dict(accessor)
            if "bufferView" in accessor:
                accessor["bufferView"] += view_offset
            doc["accessors"].append(accessor)
        piece_joints = _skin_joint_names(other)
        remap = None
        if base_joints and piece_joints and piece_joints != base_joints:
            remap = []
            piece_ibms = _accessor_floats(doc, binary, (
                other["skins"][0].get("inverseBindMatrices"), accessor_offset))
            piece_nodes = other["skins"][0]["joints"]
            for piece_slot, name in enumerate(piece_joints):
                slot = base_slot.get(name.lower()) if name else None
                if slot is None:
                    remap_stats["unmatched"] += 1
                    slot = _adopt_joint(doc, other, piece_nodes, piece_slot)
                    if name:
                        base_slot[name.lower()] = slot
                    chunk = piece_ibms[piece_slot * 16:(piece_slot + 1) * 16]                         if piece_ibms else []
                    adopted_ibms.append(chunk if len(chunk) == 16 else
                                        [1.0, 0, 0, 0, 0, 1.0, 0, 0,
                                         0, 0, 1.0, 0, 0, 0, 0, 1.0])
                remap.append(slot)
            remap_stats["pieces"] += 1
        for mesh in other.get("meshes", []):
            for primitive in mesh.get("primitives", []):
                primitive = json.loads(json.dumps(primitive))
                primitive["attributes"] = {
                    key: value + accessor_offset
                    for key, value in primitive.get("attributes", {}).items()}
                if remap is not None:
                    for key, accessor_index in list(primitive["attributes"].items()):
                        if key.startswith("JOINTS_"):
                            primitive["attributes"][key] = _remapped_joints(
                                doc, binary, accessor_index, remap)
                if "indices" in primitive:
                    primitive["indices"] += accessor_offset
                for morph in primitive.get("targets", []) or []:
                    for key in list(morph):
                        morph[key] += accessor_offset
                if primitive.get("material", 0) >= len(doc.get("materials", [])):
                    primitive.pop("material", None)
                target.append(primitive)
    if adopted_ibms:
        skin = doc["skins"][0]
        base_ibms = _accessor_floats(doc, binary, (
            skin.get("inverseBindMatrices"), 0)) or []
        count = len(skin["joints"])
        flat = list(base_ibms[:(count - len(adopted_ibms)) * 16])
        for chunk in adopted_ibms:
            flat.extend(chunk)
        data = struct.pack("<%df" % len(flat), *flat)
        binary.extend(b"\0" * ((-len(binary)) % 4))
        doc["bufferViews"].append({"buffer": 0, "byteOffset": len(binary),
                                   "byteLength": len(data)})
        binary.extend(data)
        doc["accessors"].append({"bufferView": len(doc["bufferViews"]) - 1,
                                 "componentType": 5126, "count": count,
                                 "type": "MAT4"})
        skin["inverseBindMatrices"] = len(doc["accessors"]) - 1
    if doc.get("buffers"):
        doc["buffers"][0]["byteLength"] = len(binary)
        doc["buffers"] = doc["buffers"][:1]
    _write_glb(out_path, doc, bytes(binary))


_COMPONENT_FORMATS = {5121: "B", 5123: "H", 5125: "I"}
_TYPE_WIDTH = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}


def _accessor_floats(doc, binary, ref):
    """Float values of accessor ``ref[0] + ref[1]`` (None when absent)."""
    index, offset = ref
    if index is None:
        return None
    accessor = doc["accessors"][index + offset]
    view = doc["bufferViews"][accessor["bufferView"]]
    width = {"MAT4": 16, "VEC4": 4, "VEC3": 3, "VEC2": 2}.get(accessor.get("type"), 1)
    start = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
    return list(struct.unpack_from("<%df" % (accessor["count"] * width),
                                   binary, start))


def _adopt_joint(doc, other, piece_nodes, piece_slot):
    """Copy a piece's joint node into the base skin; return its new slot."""
    other_nodes = other.get("nodes") or []
    source = other_nodes[piece_nodes[piece_slot]]
    node = {key: value for key, value in source.items()
            if key in ("name", "translation", "rotation", "scale", "matrix")}
    nodes = doc.setdefault("nodes", [])
    nodes.append(node)
    new_node = len(nodes) - 1
    skin = doc["skins"][0]
    # Parent: the base node of the piece joint's parent joint when it has
    # one, else the base skin's armature (the node that carries the skin).
    parent_node = None
    for index, candidate in enumerate(other_nodes):
        if piece_nodes[piece_slot] in (candidate.get("children") or ()):
            parent_node = index
            break
    parent = None
    if parent_node in piece_nodes:
        parent_name = str(other_nodes[parent_node].get("name") or "").lower()
        for slot, joint in enumerate(skin["joints"]):
            if str(nodes[joint].get("name") or "").lower() == parent_name:
                parent = joint
                break
    if parent is None:
        parent = next((i for i, n in enumerate(nodes) if n.get("skin") == 0), None)
    if parent is not None:
        nodes[parent].setdefault("children", []).append(new_node)
    else:
        doc.setdefault("scenes", [{"nodes": []}])[doc.get("scene", 0)]             .setdefault("nodes", []).append(new_node)
    skin["joints"].append(new_node)
    return len(skin["joints"]) - 1


def _skin_joint_names(doc):
    skins = doc.get("skins") or []
    if not skins:
        return []
    nodes = doc.get("nodes") or []
    return [str((nodes[j] if 0 <= j < len(nodes) else {}).get("name") or "")
            for j in skins[0].get("joints") or ()]


def _remapped_joints(doc, binary, accessor_index, remap):
    """Append a remapped copy of a JOINTS accessor; return its index."""
    accessor = doc["accessors"][accessor_index]
    view = doc["bufferViews"][accessor["bufferView"]]
    fmt = _COMPONENT_FORMATS[accessor["componentType"]]
    width = _TYPE_WIDTH[accessor.get("type", "VEC4")]
    size = struct.calcsize(fmt)
    stride = view.get("byteStride") or size * width
    start = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
    count = accessor["count"]
    out_fmt, out_type = ("B", 5121) if max(remap, default=0) < 256 else ("H", 5123)
    out = bytearray()
    for item in range(count):
        values = struct.unpack_from("<" + fmt * width, binary, start + item * stride)
        out += struct.pack("<" + out_fmt * width, *(
            remap[v] if v < len(remap) else 0 for v in values))
    binary.extend(b"\0" * ((-len(binary)) % 4))
    doc["bufferViews"].append({"buffer": 0, "byteOffset": len(binary),
                               "byteLength": len(out)})
    binary.extend(out)
    doc["accessors"].append({"bufferView": len(doc["bufferViews"]) - 1,
                             "componentType": out_type, "count": count,
                             "type": accessor.get("type", "VEC4")})
    return len(doc["accessors"]) - 1


def run_rdm4(command, runner, piece_hook=None):
    """Run an rdm4 command, splitting multi-Meta RDMs into pieces.

    ``command`` holds ``-i <source>`` and ``-o <glb>``; ``runner(command)``
    runs one rdm4 call and returns its result object. ``piece_hook(glb, rdm)``
    may patch each converted piece before the merge. Returns
    ``(result, pieces)`` where ``pieces`` is the Meta count (1 for a plain
    conversion).
    """
    try:
        source = command[command.index("-i") + 1]
        glb = command[command.index("-o") + 1]
        with open(source, "rb") as fh:
            data = fh.read()
    except (ValueError, IndexError, OSError):
        return runner(command), 1
    prepared = prepare_for_rdm4(data)
    if prepared is not data:
        # Never rewrite the caller's file (the add-on may pass the user's own).
        data = prepared
        command = list(command)
        source = os.path.splitext(glb)[0] + "_prepared.rdm"
        with open(source, "wb") as fh:
            fh.write(data)
        command[command.index("-i") + 1] = source
        try:
            return _run_pieces(command, runner, piece_hook, data, glb)
        finally:
            try:
                os.remove(source)
            except OSError:
                pass
    return _run_pieces(command, runner, piece_hook, data, glb)


def prepare_for_rdm4(data):
    """``data`` in a form rdm4 reads, or ``data`` itself when it already does."""
    return utf8_joint_names(drop_empty_skeletons(relayout_for_rdm4(data)))


_ROOT_AT = 0x1C
_EXPORT_INFO_STRIDE = 72
_EXPORT_STRINGS = (b"unknown.max", b"Model_Default", b"unknown.fbx")


def relayout_for_rdm4(data):
    """Rewrite an RDM whose root record is not at 0x1c the way rdm4 reads it.

    The 117 UI placeholders (ui/placeholder/rdm/anchor.rdm,
    walking_person.rdm) come from another exporter: blocks written before
    the blocks that point to them, the root last, no export info, 80-byte
    mesh records and 52-byte material records. rdm4 asserts on all of it and
    nothing was shown. The rewrite puts the root at 0x1c, an export info
    block after it (rdm4 requires one there; three plain strings), then every
    block depth-first so each pointer points forward; mesh records widen to
    92 bytes and material records trim to 48 (the dropped and added words
    are zero in shipped files, apart from the placeholder material's last
    word, 1). Checked: both convert with their stored bounds and every face
    agrees with its vertex normals. Only little-endian files without a
    skeleton or animation are rewritten; anything else returns ``data``.
    """
    try:
        return _relayout(data)
    except (ValueError, IndexError, KeyError):
        return data


def _relayout(data):
    if len(data) < _ROOT_AT + 8 or data[:3] != b"RDM" or data[3] != 1:
        return data

    def u32(offset):
        return int.from_bytes(data[offset:offset + 4], "little")

    def head(pointer):
        if not 8 <= pointer <= len(data):
            return None
        count, stride = u32(pointer - 8), u32(pointer - 4)
        if not 0 < count < 1 << 24 or not stride or pointer + count * stride > len(data):
            return None
        return count, stride

    root = u32(0x10)
    root_head = head(root)
    if root == _ROOT_AT or root_head is None or root_head[0] != 1 or root_head[1] < 20:
        return data
    fields = [u32(root + 4 * index) for index in range(5)]
    meta_head = head(fields[1])
    if any(fields[3:5]) or meta_head is None:
        return data
    leaves = set()
    for index in range(meta_head[0]):
        record = fields[1] + index * meta_head[1]
        leaves.update((u32(record + 12), u32(record + 16)))
    material_records = set()
    materials_head = head(fields[2]) if fields[2] else None
    if materials_head:
        material_records = {u32(fields[2] + index * materials_head[1])
                            for index in range(materials_head[0])}
    order, children = _block_order(root, head, u32, leaves)
    out = bytearray(data[:0x14])
    out[0x10:0x14] = _ROOT_AT.to_bytes(4, "little")
    address, patches = {}, []
    for pointer in order:
        if pointer != root and not fields[0] and len(address) == 1:
            _append_export_info(out)
        count, stride = head(pointer)
        new_stride = stride
        if pointer == fields[1] and stride == 80:
            new_stride = 92
        elif pointer in material_records and stride == 52:
            new_stride = 48
        payload = _resized_rows(
            data[pointer:pointer + count * stride], count, stride, new_stride)
        out += count.to_bytes(4, "little") + new_stride.to_bytes(4, "little")
        address[pointer] = len(out)
        for offset, target in children[pointer]:
            row, column = divmod(offset, stride)
            if column < new_stride:
                patches.append((len(out) + row * new_stride + column, target))
        out += payload
    for at, target in patches:
        out[at:at + 4] = address[target].to_bytes(4, "little")
    return bytes(out)


def _resized_rows(payload, count, stride, new_stride):
    """Each row cut to ``new_stride`` bytes or padded with zeros."""
    if new_stride == stride:
        return payload
    keep = min(stride, new_stride)
    return b"".join(payload[row * stride:row * stride + keep] + bytes(new_stride - keep)
                    for row in range(count))


def _block_order(root, head, u32, leaves):
    """Blocks depth-first from the root; a block's pointers in field order.

    A 4-byte field is a pointer when it names a plausible block. Vertex and
    index buffers and strings are leaves.
    """
    order, children, seen, stack = [], {}, set(), [root]
    while stack:
        pointer = stack.pop()
        if pointer in seen:
            continue
        seen.add(pointer)
        order.append(pointer)
        count, stride = head(pointer)
        kids = []
        if pointer not in leaves and stride != 1 and stride % 4 == 0:
            for at in range(pointer, pointer + count * stride, 4):
                target = u32(at)
                if target != pointer and head(target):
                    kids.append((at - pointer, target))
        children[pointer] = kids
        stack.extend(target for _offset, target in reversed(kids))
    return order, children


def _append_export_info(out):
    out += (1).to_bytes(4, "little") + _EXPORT_INFO_STRIDE.to_bytes(4, "little")
    info_at = len(out)
    out += bytes(_EXPORT_INFO_STRIDE)
    out[_ROOT_AT:_ROOT_AT + 4] = info_at.to_bytes(4, "little")
    for index, text in enumerate(_EXPORT_STRINGS):
        out += len(text).to_bytes(4, "little") + (1).to_bytes(4, "little")
        out[info_at + 4 * index:info_at + 4 * index + 4] = len(out).to_bytes(4, "little")
        out += text


# anno-editor rdm.rs record layouts (as rdm_animation uses them).
_ROOT_SKIN = 12
_SKELETON_JOINTS = 0
_JOINT_NAME = 0


def utf8_joint_names(data):
    """``data`` with every Latin-1 joint name re-encoded as UTF-8.

    The 1800 elephant (elephant_lod0..2) names its trunk joints "Rüßel_0".."Rüßel_Nub" in
    Latin-1; rdm4 reads names as UTF-8 and stopped ("Utf8Error"), so the
    elephant was never drawn. Each such name is appended as a new UTF-8
    string block and the joint's NAME pointer moved to it. The text is the
    same (rdm_animation reads clip track names with a Latin-1 fallback), so
    the clips still find the trunk joints. Returns ``data`` itself when
    every name is UTF-8 or the file is not a little-endian skinned RDM.
    """
    try:
        return _utf8_joint_names(data)
    except (ValueError, IndexError):
        return data


def _utf8_joint_names(data):
    if len(data) < 0x2C or data[:4] != b"RDM\x01":
        return data

    def u32(offset):
        if offset < 0 or offset + 4 > len(data):
            raise ValueError("out of range")
        return int.from_bytes(data[offset:offset + 4], "little")

    def block(pointer):
        if pointer < 8:
            raise ValueError("bad block")
        count, stride = u32(pointer - 8), u32(pointer - 4)
        if pointer + count * stride > len(data):
            raise ValueError("block past the end")
        return count, stride

    root = u32(0x10)
    skin = u32(root + _ROOT_SKIN)
    if not skin:
        return data
    out, fixed = bytearray(data), 0
    skeleton_count, skeleton_stride = block(skin)
    for skeleton in range(skeleton_count):
        joints = u32(skin + skeleton * skeleton_stride + _SKELETON_JOINTS)
        if not joints:
            continue
        joint_count, joint_stride = block(joints)
        for joint in range(joint_count):
            field = joints + joint * joint_stride + _JOINT_NAME
            name = u32(field)
            if not name:
                continue
            length, stride = block(name)
            if stride != 1:
                continue
            raw = bytes(data[name:name + length])
            try:
                raw.decode("utf-8")
                continue
            except UnicodeDecodeError:
                text = raw.decode("latin-1").encode("utf-8")
            out += b"\0" * ((-len(out)) % 4)
            out += len(text).to_bytes(4, "little") + (1).to_bytes(4, "little")
            out[field:field + 4] = len(out).to_bytes(4, "little")
            out += text
            fixed += 1
    return bytes(out) if fixed else data


def drop_empty_skeletons(data):
    """``data`` without its skeleton table when every record in it is empty.

    The 117 Egypt ship_01 (all 5 LODs) holds one skeleton record whose joint
    pointer is 0; rdm4 stops on it ("null pointer | joint in RdmBlobToJoint")
    and nothing was shown. Its mesh has no joint weights, so a skeleton
    pointer of 0 is the same model. Returns ``data`` itself when unchanged.
    """
    if len(data) < 0x2C or data[:3] != b"RDM" or data[3] not in (0, 1):
        return data
    order = "big" if data[3] == 0 else "little"
    skin_field = 0x1C + 12
    pointer = int.from_bytes(data[skin_field:skin_field + 4], order)
    at = pointer - 8
    if not pointer or at < 0 or at + 8 > len(data):
        return data
    count = int.from_bytes(data[at:at + 4], order)
    size = int.from_bytes(data[at + 4:at + 8], order)
    if not 0 < count < 4096 or size < 4 or at + 8 + count * size > len(data):
        return data
    if any(int.from_bytes(data[at + 8 + i * size:at + 12 + i * size], order)
           for i in range(count)):
        return data
    patched = bytearray(data)
    patched[skin_field:skin_field + 4] = bytes(4)
    return bytes(patched)


def _run_pieces(command, runner, piece_hook, data, glb):
    """Convert ``data`` (the bytes behind ``command``'s -i) whole or per Meta."""
    pieces = split_meta_records(data)
    if len(pieces) <= 1:
        return runner(command), 1
    stem = os.path.splitext(glb)[0]
    outputs, first_result = [], None
    for index, piece in enumerate(pieces):
        piece_rdm = f"{stem}_meta{index}.rdm"
        piece_glb = f"{stem}_meta{index}.glb"
        with open(piece_rdm, "wb") as fh:
            fh.write(piece)
        piece_command = list(command)
        piece_command[piece_command.index("-i") + 1] = piece_rdm
        piece_command[piece_command.index("-o") + 1] = piece_glb
        result = runner(piece_command)
        if first_result is None or (
                getattr(first_result, "returncode", 0) != 0
                and getattr(result, "returncode", 0) == 0):
            first_result = result
        if os.path.isfile(piece_glb) and os.path.getsize(piece_glb) > 0:
            if piece_hook is not None:
                try:
                    piece_hook(piece_glb, piece)
                except Exception as exc:  # noqa: BLE001 - optional enrichment only, still report failure
                    try:
                        import debug_tools
                        debug_tools.exception("rdm", (type(exc), exc, exc.__traceback__),
                                              stage="piece_hook", piece=index)
                    except Exception:  # noqa: BLE001
                        import logging
                        logging.getLogger(__name__).warning(
                            "rdm piece_hook failed on meta piece %s: %s", index, exc)
            outputs.append(piece_glb)
    if outputs:
        merge_glbs(outputs, glb)
    for index in range(len(pieces)):
        for ext in (".rdm", ".glb"):
            try:
                os.remove(f"{stem}_meta{index}{ext}")
            except OSError:
                pass
    return first_result, len(pieces)
