from __future__ import annotations
import bpy
import os
from pathlib import Path
from .prefs import IO_AnnocfgPreferences

import xml.etree.ElementTree as ET
import re
from typing import Tuple, List, NewType, Any, Union, Dict, Optional, TypeVar, Type

def data_path_to_absolute_path(path):
    path = Path(path)
    rda_root = Path(IO_AnnocfgPreferences.get_path_to_rda_folder())
    rda_absolute_path = Path(rda_root, path)
    if not rda_absolute_path.exists():
        posix = path.as_posix()
        alt = None
        if posix.startswith("data/"):
            alt = Path(rda_root, "shared/" + posix[5:])
        elif posix.startswith("shared/"):
            alt = Path(rda_root, "data/" + posix[7:])
        if alt is not None and alt.exists():
            rda_absolute_path = alt
    if bpy.context.scene.anno_mod_folder == "":
        return rda_absolute_path
    mod_absolute_path = Path(bpy.context.scene.anno_mod_folder, path)
    if mod_absolute_path.exists():
        return mod_absolute_path
    if rda_absolute_path.exists():
        return rda_absolute_path
    #Maybe it will be used with a different extension, etc. so have a look if the folder exists
    mod_absolute_path_to_folder = Path(bpy.context.scene.anno_mod_folder, path.parent)
    if mod_absolute_path_to_folder.exists():
        return mod_absolute_path
    return rda_absolute_path

def remember_data_path(image, data_path):
    """Tag an imported image with the game path it came from (data/..._0.dds).

    Converted textures live in a PNG cache (or are packed), which is not under
    the rda folder; export needs the original game path back.
    """
    try:
        image["anno_data_path"] = Path(data_path).as_posix()
    except (TypeError, AttributeError):
        pass


def image_data_path(image):
    """The game path to export for *image*: its import tag, else its file."""
    tagged = image.get("anno_data_path") if image is not None else None
    if tagged:
        return Path(tagged)
    filepath_full = os.path.realpath(bpy.path.abspath(image.filepath, library=image.library))
    return to_data_path(filepath_full)


def to_data_path(absolute_path):
    absolute_path = Path(absolute_path)
    rda_path = IO_AnnocfgPreferences.get_path_to_rda_folder()
    if absolute_path.is_relative_to(rda_path):
        return absolute_path.relative_to(rda_path)
    mod_path = Path(bpy.context.scene.anno_mod_folder)
    if absolute_path.is_relative_to(mod_path):
        return absolute_path.relative_to(mod_path)
    raise ValueError(f"Path {absolute_path} is neither relative to the rda path nor the current mod path.")



def parse_float_node(node, query, default_value = 0.0):
    value = default_value
    if node.find(query) is not None:
        value = float(node.find(query).text)
    return value

def get_float(node, query, default_value = 0.0):
    value = default_value
    if node.find(query) is not None:
        value = float(node.find(query).text)
    return value


def is_type(T: type, s: str) -> bool:
    try:
        T(s)
        return True
    except (TypeError, ValueError):
        return False

def string_to_fitting_type(s: str):
    if is_type(int, s) and s.isnumeric():
        return int(s)
    if is_type(float, s):
        return float(s)
    return s
    
def get_first_or_none(list):
    if list:
        return list[0]
    return None


def get_text(node: ET.Element, query: str, default_value = "") -> str:
    if node.find(query) is None:
        return str(default_value)
    if node.find(query).text is None:
        return str(default_value)
    return node.find(query).text

def get_text_and_delete(node: ET.Element, query: str, default_value = "") -> str:
    if node.find(query) is None:
        return str(default_value)
    subnode = node.find(query)
    parent = node
    if "/" in query:
        query = query.rsplit("/", maxsplit=1)[0]
        parent = node.find(query)
    parent.remove(subnode)
    while len(list(parent)) == 0 and parent != node:
        elements = query.rsplit("/", maxsplit=1)
        query = elements[0]
        parents_parent = node
        if len(elements) > 1:
            parents_parent = node.find(query)
        parents_parent.remove(parent)
        parent = parents_parent
    if subnode.text is None:
        return default_value
    return subnode.text

def format_float(value: Union[float, int]):
    """The shortest plain decimal that still means this float32 in the game.

    The rule lives in ``anno_floats`` so it can be unit-tested without
    Blender; see there for why six and eight fixed decimals were both wrong.
    """
    from .anno_floats import format_float as _format_float
    return _format_float(value)

def find_or_create(parent: ET.Element, simple_query: str) -> ET.Element:
    """Finds or creates the subnode corresponding to the simple query.
    

    Args:
        parent (ET.Element): root node
        simple_query (str): Only supports queries like "Config[ConfigType="ORIENTATION_TRANSFORM"]/Position/x", no advanced xpath.

    Returns:
        ET.Element: The node.
    """
    parts = simple_query.split("/", maxsplit = 1)
    query = parts[0]
    queried_node = parent.find(query)
    if queried_node is None:
        tag = query.split("[")[0]
        queried_node = ET.SubElement(parent, tag)
        if "[" in query:
            condition = query.split("[")[1].replace("]", "")
            subnode_tag = condition.split("=")[0].strip()
            subnode_value = condition.split("=")[1].strip().replace('"', '').replace("'", "")
            ET.SubElement(queried_node, subnode_tag).text = subnode_value
    if len(parts) > 1:
        return find_or_create(queried_node, parts[1])
    return queried_node

def xml_bool(parent : ET.Element, key, value : bool):
    elem = ET.SubElement(parent, key)
    elem.text = "1" if value else "0"

def xml_default(parent : ET.Element, key, value):
    elem = ET.SubElement(parent, key)
    elem.text = str(value)

def xml_dict(parent : ET.Element, key, value : str):
    for subkey, val in value.items():
        elem = ET.SubElement(parent, key + "." + subkey)
        elem.text = str(val) 

def xml_smart(parent : ET.Element, key, value):
    datatype = type(value)
    switchDict = {bool: xml_bool, dict: xml_dict}
    if datatype in switchDict:
        switchDict[datatype](parent, key, value)
        return 
    xml_default(parent, key, value)

def read_xml_text(file_path):
    """A cfg/ifo file's text: UTF-8, else Windows-1252."""
    with open(file_path, 'rb') as f:
        raw = f.read()
    try:
        return raw.decode('utf-8')
    except UnicodeDecodeError:
        # Some shipped cfgs carry Windows-1252 bytes in comments/names
        # (0xB0 '°'); one such sub-file used to abort the whole import.
        return raw.decode('cp1252', errors='replace')


_SHORT_CLOSER_TOKENS = re.compile(r"</>|<(/?)([A-Za-z_][\w.:-]*)([^>]*)>")


def expand_short_closers(text):
    """Expand Anno's ``</>`` (close the open element) into full end tags.

    237 shipped 117 .ifo files and 2,334 1800 ones (also most .xml and every
    .rdp) use it; expat rejects it, which aborted the whole CFG import with
    "Import .ifo" on. Same stack rule as the app's cfg_text.expand_anno_xml_closers.
    Text that is not balanced is returned unchanged.
    """
    if "</>" not in text:
        return text
    stack, output, cursor = [], [], 0
    for match in _SHORT_CLOSER_TOKENS.finditer(text):
        output.append(text[cursor:match.start()])
        token = match.group(0)
        if token == "</>":
            if not stack:
                return text
            output.append(f"</{stack.pop()}>")
        else:
            output.append(token)
            name, suffix = match.group(2), match.group(3) or ""
            if match.group(1):
                if stack and stack[-1].lower() == name.lower():
                    stack.pop()
            elif not suffix.rstrip().endswith("/"):
                stack.append(name)
        cursor = match.end()
    output.append(text[cursor:])
    return "".join(output)


def strip_invalid_brackets(file_path):
    xml_text = expand_short_closers(read_xml_text(file_path))
    stripped =  re.sub(r'(<\/?\w+)\s+\[\w+\](?=[^>]*>)', r'\1', xml_text)
    stripped =  re.sub(r'[\x00-\x1f\x7f-\x9f]', '', stripped) #remove unicode control characters
    # Drop stray ';' but keep XML entities: removing the ';' of `&lt;` turned
    # `&lt;Default Material&gt;` into invalid XML and failed the whole import.
    return re.sub(r'(&(?:[A-Za-z]+|#[0-9]+|#x[0-9A-Fa-f]+);)|;',
                  lambda match: match.group(1) or '', stripped)
