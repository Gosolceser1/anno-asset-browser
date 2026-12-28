from __future__ import annotations
import bpy

from bpy_extras.io_utils import ImportHelper, ExportHelper
from bpy_extras.object_utils import AddObjectHelper, object_data_add
from bpy.props import StringProperty, BoolProperty, EnumProperty, IntProperty,CollectionProperty
from bpy.types import Operator, AddonPreferences
from bpy.types import Object as BlenderObject
import xml.etree.ElementTree as ET
import os
import re
import io
import math
import subprocess
import tempfile
import mathutils
from datetime import datetime
from pathlib import Path, PurePath
from typing import Tuple, List, NewType, Any, Union, Dict, Optional, TypeVar, Type

from . import feedback_enums
from . import anno_objects
from .simple_anno_feedback_encoding import SimpleAnnoFeedbackEncoding
from .prefs import IO_AnnocfgPreferences
from .file_ops import (
    atomic_replace_file, atomic_write_bytes, atomic_write_text, atomic_write_xml, export_file_atomically)
from .export_state import temporary_export_state
from .fc_codec import FcFormatError, read_fc, write_fc
from .rdm_formats import RDM4_VERTEX_FORMAT_ITEMS, validate_rdm4_export
from .anno_objects import sort_children_by_import_index, IslandImportError
from .anno_objects import get_anno_object_class, anno_object_classes, Transform, AnnoObject, MainFile, Model, SimpleAnnoFeedbackEncodingObject, \
    SubFile, Decal, Propcontainer, Prop, Particle, IfoCube, IfoPlane, Sequence, DummyGroup, ArbitraryXMLAnnoObject, Material, \
    Dummy, Cf7DummyGroup, Cf7Dummy, FeedbackConfig, Light, IfoFile, Cf7File, IslandFile, PropGridInstance, IslandGamedataFile, AssetsXML,\
    Animation, Cloth, BezierCurve, GameObject, AnimationsNode, AnimationSequences, AnimationSequence, Track, TrackElement, IfoMeshHeightmap,BezierCurve,Spline
from .utils import data_path_to_absolute_path, read_xml_text, strip_invalid_brackets, to_data_path
from . import clip_pose
from . import model_copies
from . import scene_waiting
from . import section_markers


def _game_hint():
    """Game the caller already knows: app env, scene property, or the add-on
    preference. Empty when nothing pins it down."""
    return anno_objects.game_hint()


def parseStrippedXML(absolute_path):
    stripped = strip_invalid_brackets(absolute_path)
    try:
        tree = ET.parse(io.StringIO(stripped))
    except ET.ParseError as error:
        position = error.position[1]
        invalidInput = stripped[max(0, position- 10):min(len(stripped)-1, position+10)]
        print(f"Could not parse {absolute_path}: '{invalidInput}' at token '{stripped[position]}'")
        raise error
        
    return tree


def _decode_cf7(raw):
    """cf7 bytes as UTF-8 text, falling back to cp1252 (not the Windows locale)."""
    try:
        return raw.decode("utf-8-sig")
    except UnicodeDecodeError:
        return raw.decode("cp1252", errors="replace")


_XML_ILLEGAL_CONTROL = re.compile(r"[\x00-\x08\x0b\x0c\x0e-\x1f]")


def _read_cf7_text(path):
    return _decode_cf7(Path(path).read_bytes())


def _cf7_root(text):
    """Parse cf7 text under the imaginary root. Control bytes XML forbids are
    dropped first, as the CFG import does: shipped 1800
    dam_construction_state_01.fc has a stray 0x01 after a ``</y>``."""
    return ET.fromstring(
        '<cf7_imaginary_root>' + _XML_ILLEGAL_CONTROL.sub("", text) + '</cf7_imaginary_root>')


def _convert_cf7_to_fc(operator, cf7_path):
    """Pack the cf7 beside *cf7_path* into its .fc (fc_codec; no AnnoFCConverter)."""
    output = Path(cf7_path).with_suffix(".fc")
    try:
        atomic_write_bytes(write_fc(Path(cf7_path).read_bytes()), output)
    except (OSError, FcFormatError) as exc:
        operator.report({'WARNING'}, f"Could not write {output}: {exc}")
        return False
    return True

class ExportAnnoFc(Operator, ExportHelper):
    """Parses Anno 1800 / Anno 117 .cfg files and automatically imports and positions all models, props, particles and decals in the scene. Can also import .prp files into your scene, but you must select a parent object"""
    bl_idname = "export.anno_fc_files" 
    bl_label = "Export Anno .fc Files"
    
    # ImportHelper mixin class uses this
    filename_ext = ".fc"

    @classmethod
    def poll(cls, context):
        if not context.active_object:
            return False
        return get_anno_object_class(context.active_object) == Cf7File
    
    def execute(self, context):
        if not context.active_object:
            self.report({'ERROR'}, f"CF7_FILE Object needs to be selected. CANCELLED")
            return {'CANCELLED'}
        self.main_obj = context.active_object
        # if not self.main_obj.dynamic_properties.config_type == "MainFile":
        #     self.report({'ERROR'}, f"MAIN_FILE Object needs to be selected. CANCELLED")
        #     return {'CANCELLED'}
        print("EXPORTING", self.main_obj.name, "to", self.filepath)
        
        self.initialize_child_map()

        if not self.main_obj is None:
            if not self.export_cf7_file(self.main_obj, Path(self.filepath).with_suffix(".cf7")):
                return {'CANCELLED'}
        else:
            self.report({'ERROR'}, 'No Feedback Object, cannot export Feedback')
            
        return {'FINISHED'}

    def export_cf7_file(self, cf7_object, cf7_filepath): 
        cf7root = Cf7File.blender_to_xml(cf7_object, None, self.children_by_object)
        cf7tree = ET.ElementTree(cf7root)
        ET.indent(cf7tree, space="\t", level=0)
        cf7tree_string = ET.tostring(cf7root, encoding='unicode', method='xml')
        cf7tree_string = cf7tree_string.replace("</cf7_imaginary_root>", "").replace("<cf7_imaginary_root>","").rstrip("\n")
        atomic_write_text(cf7tree_string, cf7_filepath)
        return _convert_cf7_to_fc(self, cf7_filepath)
    
    def initialize_child_map(self):
        self.children_by_object = {}
        for obj in bpy.data.objects:
            if obj.parent is not None:
                if obj.parent.name in self.children_by_object:
                    self.children_by_object[obj.parent.name].append(obj)
                else:
                    self.children_by_object[obj.parent.name] = [obj]
        # bpy.data.objects is sorted by name; list positions (Animations ->
        # AnimationID, Models -> ModelID, ...) must keep the imported order.
        for parent_name, children in self.children_by_object.items():
            self.children_by_object[parent_name] = sort_children_by_import_index(children)

class ExportAnnoCfg(ExportAnnoFc, ExportHelper):
    """Exports the selected MAIN_FILE into a .cfg Anno file. Check the export ifo box to also create the .ifo/.cf7 file."""
    bl_idname = "export.anno_cfg_files" 
    bl_label = "Export Anno .cfg Files"

    # ImportHelper mixin class uses this
    filename_ext = ".cfg"

    filter_glob: StringProperty( #type: ignore
        default="*.cfg",
        options={'HIDDEN'},
        maxlen=255,  # Max internal buffer length, longer would be clamped.
    )

    also_export_ifo: BoolProperty( #type: ignore
        name="Export IFO",
        description="Also writes an .ifo file of the same name.",
        default=True,
    )
    also_export_feedback: BoolProperty( #type: ignore
        name="Export Feedback",
        description="Also writes an feedback file of the same name.",
        default=True,
    )
    export_feedback_type: EnumProperty( #type: ignore
        name="Feedback Type",
        description="Either cf7 or simple anno feedback encoding. Use cf7 if you didn't edit the simple anno feedback or just moved a few dummies around. ",
        items = [("cf7", "cf7", "cf7"), ("safe", "Simple Anno Feedback", "Export your custom feedback definition.")],
        default="cf7",
    )
    convert_safe_to_fc: BoolProperty( #type: ignore
        name="Convert s.a.f.e. to .fc",
        description="Auto convert the SimpleAnnoFeedbackEncoding to .cf7 and .fc after exporting it. Only relevant when using FeedbackType SimpleAnnoFeedbackEncoding.",
        default=True,
    )
    delete_material_lod_info: BoolProperty( #type: ignore
        name="Delete MaterialLODInfos nodes",
        description="Deletes all MaterialLODInfos nodes. These can cause issues when you add material slots or join meshes with different materials. Turn off when you haven't done such modifications.",
        default=True,
    )
    feedback_loop_mode:  IntProperty( #type: ignore
        name="FeedbackLoop Mode",
        description="Only works with s.a.f.e. If 1, feedback is visible when active. If 0, feedback is visible when not active. Use 1 for production buildings and 0 for public buildings.",
        default=1,
        min = 0, 
        max = 1,
    )
    
    @classmethod
    def poll(cls, context):
        if not context.active_object:
            return False
        return get_anno_object_class(context.active_object) == MainFile
    

    def execute(self, context):
        if not context.active_object:
            self.report({'ERROR'}, f"MAIN_FILE Object needs to be selected. CANCELLED")
            return {'CANCELLED'}
        self.main_obj = context.active_object
        # if not self.main_obj.dynamic_properties.config_type == "MainFile":
        #     self.report({'ERROR'}, f"MAIN_FILE Object needs to be selected. CANCELLED")
        #     return {'CANCELLED'}
        print("EXPORTING", self.main_obj.name, "to", self.filepath)

        self.initialize_child_map()

        self.export_cfg_file()

        if self.also_export_ifo:
            ifo_obj  = self.find_child_of_type(self.main_obj, IfoFile)
            if ifo_obj is not None:
                self.export_ifo(ifo_obj, Path(self.filepath).with_suffix(".ifo"))
                
        if self.also_export_feedback:
            game = self.main_obj.get("anno_game", "") or _game_hint()
            anno_objects.set_current_game(game)
            feedback_type = self.export_feedback_type
            if feedback_type == "safe" and game == "117":
                # The 117 exporter has no S.A.F.E. reader; the game's own .fc is
                # the only supported feedback file there.
                self.report({'WARNING'},
                            "S.A.F.E. is not supported for Anno 117; exporting the .fc instead")
                feedback_type = "cf7"
            feedback_obj = None
            if feedback_type == "safe":
                feedback_obj = self.find_child_of_type(self.main_obj, SimpleAnnoFeedbackEncodingObject)
            if feedback_type == "cf7":
                feedback_obj = self.find_child_of_type(self.main_obj, Cf7File)
            if feedback_obj is not None:
                if feedback_type == "safe":
                    self.export_safe_file(feedback_obj, Path(self.filepath).with_suffix(".xml"))
                if feedback_type == "cf7":
                    self.export_cf7_file(feedback_obj, Path(self.filepath).with_suffix(".cf7"))
            else:
                # Most cfgs ship without a .fc (a plain building, a prop); that
                # is normal, not an export failure.
                self.report({'INFO'}, 'No feedback file to export')


        self.report({'INFO'}, 'Export completed!')
        return {'FINISHED'}
    
    def find_child_of_type(self, obj, search_cls):
        for child_obj in self.children_by_object.get(obj.name, []):
            if get_anno_object_class(child_obj) == search_cls:
                return child_obj
        return None
    
    def visit_and_delete_material_lod(self, node):
        lod_infos = node.find("MaterialLODInfos")
        if lod_infos is not None:
            node.remove(lod_infos)
        for child in list(node):
            self.visit_and_delete_material_lod(child)
    
    def export_cfg_file(self):
        print("EXPORT MAIN OBJ", self.main_obj.name)
        self.root = MainFile.blender_to_xml(self.main_obj, None, self.children_by_object)
        
                
        if self.delete_material_lod_info:
            self.visit_and_delete_material_lod(self.root)
        
        tree = ET.ElementTree(self.root)
        ET.indent(tree, space="\t", level=0)
        suffixes = self.main_obj.get(section_markers.SOURCE_PROPERTY, "")
        if suffixes:
            # 117: write the section markers' [Suffix] back (section_markers.py).
            buffer = io.BytesIO()
            tree.write(buffer)  # the bytes atomic_write_xml writes (us-ascii)
            text = section_markers.restore_suffixes(buffer.getvalue().decode("ascii"), suffixes)
            atomic_write_bytes(text.encode("ascii"), self.filepath)
        else:
            atomic_write_xml(tree, self.filepath)

        self.report({'INFO'}, 'cfg export completed')

    def get_text(self, node, query, default = ""):
        if node.find(query) is not None:
            return node.find(query).text
        return default

    def export_ifo(self, ifo_obj, ifo_filepath):
        print("EXPORT IFO", ifo_obj.name)
        root = IfoFile.blender_to_xml(ifo_obj, None, self.children_by_object)
        ifotree = ET.ElementTree(element = root)
        
        ET.indent(ifotree, space="\t", level=0)
        atomic_write_xml(ifotree, ifo_filepath)

    def export_cf7_file(self, cf7_object, cf7_filepath): 
        cf7root = Cf7File.blender_to_xml(cf7_object, None, self.children_by_object)
        cf7tree = ET.ElementTree(cf7root)
        ET.indent(cf7tree, space="\t", level=0)
        cf7tree_string = ET.tostring(cf7root, encoding='unicode', method='xml')
        cf7tree_string = cf7tree_string.replace("</cf7_imaginary_root>", "").replace("<cf7_imaginary_root>","").rstrip("\n")
        atomic_write_text(cf7tree_string, cf7_filepath)
        return _convert_cf7_to_fc(self, cf7_filepath)

   

    def export_safe_file(self, feedback_object, safe_filepath): 
        root = SimpleAnnoFeedbackEncodingObject.blender_to_xml(feedback_object, None, self.children_by_object)
        tree = ET.ElementTree(root)

        ET.indent(tree, space="\t", level=0)
        atomic_write_xml(tree, safe_filepath)
        if self.convert_safe_to_fc:
            safe = SimpleAnnoFeedbackEncoding(root)
            cf7_path = safe_filepath.with_suffix(".cf7")
            safe.write_as_cf7(cf7_path, self.feedback_loop_mode)
            _convert_cf7_to_fc(self, cf7_path)



class ImportAnnoCfg(Operator, ImportHelper):
    """Parses Anno 1800 / Anno 117 .cfg files and automatically imports and positions all models, props, particles and decals in the scene. Can also import .prp files into your scene, but you must select a parent object"""
    bl_idname = "import.anno_cfg_files" 
    bl_label = "Import Anno .cfg Files"

    # ImportHelper mixin class uses this
    filename_ext = ".cfg"

    filter_glob: StringProperty( #type:  ignore
        default="*.cfg",
        options={'HIDDEN'},
        maxlen=255,  # Max internal buffer length, longer would be clamped.
    )

    also_import_ifo: BoolProperty( #type:  ignore
        name="Import .ifo",
        description="Also import the .ifo file with the same name.",
        default=True,
    )
    also_import_cf7: BoolProperty( #type:  ignore
        name="Import Feedback",
        description="Also import the .cf7/.xml file with the same name.",
        default=True,
    )
    import_feedback_type: EnumProperty( #type: ignore
        name="Feedback Type",
        description="Either cf7 or simple anno feedback encoding.",
        items = [("cf7", "cf7", ".cf7"), ("safe", "Simple Anno Feedback", "Stored in a .xml file.")],
        default="cf7",
    )

    import_as_subfile: BoolProperty( #type:  ignore
        name="Import .cfg as Subfile",
        description="Adds the file as a FILE_ object under the selected MAIN_FILE object. Note: Some .cfgs require specific sequences in the main files ifo in order to show up in game properly.",
        default=False,
    )
    
    files: CollectionProperty( # type: ignore
        type=bpy.types.OperatorFileListElement,
        options={'HIDDEN', 'SKIP_SAVE'},
    )

    def execute(self, context):
        with scene_waiting.while_importing(), model_copies.while_importing():
            return self.import_files(context)

    def import_files(self, context):
        parent = context.active_object
        dirname = os.path.dirname(self.filepath)
        if not IO_AnnocfgPreferences.rda_folder_configured():
            self.report({'ERROR_INVALID_CONTEXT'}, f"Missing path to rda folder.")
            return {'CANCELLED'}
        for f in self.files:
            self.filepath = os.path.join(dirname, f.name)
            print("IMPORTING FILE", self.filepath)
            
            self.path = Path(self.filepath)
            if self.import_as_subfile:
                self.import_subfile(context, parent)
                continue
            
            if not self.path.suffix == ".cfg" or not self.path.exists():
                self.report({'ERROR_INVALID_INPUT'}, f"Invalid file or extension")
                return {'CANCELLED'}
            
            from .anno_objects import reset_animation_import_budget
            reset_animation_import_budget()
            file_obj = self.import_cfg_file(self.path, "MAIN_FILE_" + self.path.name)
            if file_obj is None:
                continue
            
            if self.also_import_ifo:
                self.import_ifo_file(self.path.with_suffix(".ifo"), file_obj)
                
            if self.also_import_cf7:
                feedback_type = self.import_feedback_type
                if feedback_type == "safe" and anno_objects.current_game() == "117":
                    # 117 has no S.A.F.E. support upstream; the .fc is the file
                    # the game reads, so use that even if the option says safe.
                    self.report({'WARNING'},
                                "S.A.F.E. is not supported for Anno 117; importing the .fc instead")
                    feedback_type = "cf7"
                if feedback_type == "safe" and self.path.with_suffix(".xml").exists():
                    self.import_safe_file(self.path.with_suffix(".xml"), file_obj)
                else:
                    self.import_cf7_file(self.path.with_suffix(".cf7"), file_obj)

            self.report({'INFO'}, f"Import of {self.filepath} completed!")
        self.report({'INFO'}, "Imported all Files.")
        return {'FINISHED'}
    
    def import_subfile(self, context, parent):
        
        if not parent or not get_anno_object_class(parent) == MainFile:
            self.report({'ERROR_INVALID_CONTEXT'}, f"MAIN_FILE_ Object needs to be selected.")
            return {'CANCELLED'}
        file_name = to_data_path(self.path).as_posix()
        node = ET.fromstring(f"""
            <Config>
                <FileName>{file_name}</FileName>
                <AdaptTerrainHeight>1</AdaptTerrainHeight>
                <ConfigType>FILE</ConfigType>
                <Transformer>
                    <Config>
                    <ConfigType>ORIENTATION_TRANSFORM</ConfigType>
                    <Conditions>0</Conditions>
                    </Config>
                </Transformer>
            </Config>
        """)
        blender_obj = SubFile.xml_to_blender(node, parent)
        return {'FINISHED'}
    
    def import_ifo_object(self, node, parent_object):
        name = node.tag + "_" + self.get_text(node, "Name", "IFO")
        if node.tag in ifo_cube_objects():
            self.import_ifo_cube(name, node, parent_object)
        elif node.tag in ifo_plane_objects():
            self.import_ifo_plane(name, node, parent_object)
        elif node.tag in ifo_empty_objects():
            self.import_ifo_empty(name, node, parent_object)
    
    def import_ifo_file(self, fullpath, file_obj): 
        if not fullpath.exists():
            self.report({'INFO'}, f"Missing file {fullpath}")
            return
        try:
            tree = parseStrippedXML(fullpath)
        except (ET.ParseError, OSError, ValueError) as exc:
            # Blockers are optional; a broken .ifo must not lose the models.
            self.report({'WARNING'}, f"Could not read {fullpath.name}: {exc}")
            return
        root = tree.getroot()
        
        ifo_obj = IfoFile.xml_to_blender(root, file_obj)
        ifo_obj.name = "IFOFILE"

        return
    
    def import_cf7_file(self, fullpath, file_obj): 
        try:
            if fullpath.is_file():
                root = _cf7_root(_read_cf7_text(fullpath))
            else:
                fc_path = fullpath.with_suffix(".fc")
                if not fc_path.is_file():
                    self.report({'INFO'}, f"Missing file: {fc_path}")
                    return
                root = _cf7_root(_decode_cf7(read_fc(fc_path.read_bytes())))
        except (OSError, FcFormatError, ET.ParseError) as exc:
            # Feedback is optional: a broken .fc must not abort the CFG import.
            self.report({'WARNING'}, f"Could not read feedback {fullpath.name}: {exc}")
            return
        cf7_object = Cf7File.xml_to_blender(root, file_obj)
        cf7_object.name = "FCFILE"

        return

    def import_safe_file(self, fullpath, file_obj): 
        if not fullpath.exists():
            self.report({'INFO'}, f"Missing file: {fullpath}")
            return
        try:
            tree = parseStrippedXML(fullpath)
        except (ET.ParseError, OSError, ValueError) as exc:
            self.report({'WARNING'}, f"Could not read {fullpath.name}: {exc}")
            return
        root = tree.getroot()
        safe_object = SimpleAnnoFeedbackEncodingObject.xml_to_blender(root, file_obj)
        safe_object.name = "SimpleAnnoFeedbackEncoding"
        return
    

    def import_cfg_file(self, absolute_path, name): 
        if not absolute_path.exists():
            self.report({'INFO'}, f"Missing file: {absolute_path}")
            return
        raw_text = read_xml_text(absolute_path)
        # The file's own markers tell the game; they pick the shader preview
        # set (117 A8 shaders vs 1800 classic ones) and gate S.A.F.E. below.
        # The app sets ANNO_RDA_GAME; a scene property or the add-on's Game
        # preference covers standalone use and marker-less 117 feedback cfgs.
        game = section_markers.detect_game(raw_text, str(absolute_path), _game_hint())
        anno_objects.set_current_game(game)
        try:
            tree = parseStrippedXML(absolute_path)
        except (ET.ParseError, OSError, ValueError) as exc:
            # Four shipped 117 cfgs hold truncated byte fields no parser
            # accepts; report the file instead of failing the whole import.
            self.report({'ERROR'}, f"Could not parse {absolute_path.name}: {exc}")
            return None
        root = tree.getroot()
        if root is None:
            return
        
        live_pose = clip_pose.uses_live_pose(raw_text, game)
        anno_objects.set_current_live_pose(live_pose)
        file_obj = MainFile.xml_to_blender(root)
        file_obj.name = name
        file_obj["anno_game"] = game
        file_obj[clip_pose.LIVE_POSE_KEY] = live_pose
        # 117 section markers lose their [Suffix] in parsing; keep the file's
        # own so export can write them back (section_markers.py).
        suffixes = section_markers.source_suffixes(raw_text)
        if suffixes:
            file_obj[section_markers.SOURCE_PROPERTY] = suffixes

        return file_obj


class ImportAnnoIsland(Operator, ImportHelper):
    """Parses decoded Anno 1800 island xml files (or at least their prop grid and heightmap) and loads them into blender."""
    bl_idname = "import.anno_island_files" 
    bl_label = "Import Anno Island Files (.xml)"

    # ImportHelper mixin class uses this
    filename_ext = ".xml"

    filter_glob: StringProperty( #type:  ignore
        default="*.xml",
        options={'HIDDEN'},
        maxlen=255,  # Max internal buffer length, longer would be clamped.
    )
    
    prop_import: EnumProperty( #type: ignore
        default="All",
        items = [
            ("All", "All", "Import all props"),
            ("No Vegetation", "No Vegetation", ""),
            ("None", "None", "Imports no props at all."),
        ],
        name = "Props"
    )

    def execute(self, context):
        self.path = Path(self.filepath)
        
        # Extracting cfg for guid
        # assetsXML = AssetsXML.get_instance()
        # with open(os.path.join(os.path.expanduser("~"), "cfg_by_guid.txt"), 'w') as f:
        #     f.write('cfg_by_guid = {')  
        #     for name, guid in feedback_enums.full_guids_by_name.items():
        #         print(name, guid)
        #         variation, fullname = assetsXML.get_variation_cfg_and_name(guid, 0)
        #         print(variation)
        #         f.write(f"\t{guid} : '{variation}',\n")
        #     f.write('}')       
        # return {'CANCELLED'}
        
        if not self.path.suffix == ".xml" or not self.path.exists():
            self.report({'ERROR_INVALID_INPUT'}, f"Invalid file or extension")
            return {'CANCELLED'}
        
        # if "gamedata" in self.path.stem:
        #     print(self.path.name, " is a gamedata island file.")
        #     tree = parseStrippedXML(self.path)
        #     root = tree.getroot()
            
        #     assetsXML = AssetsXML()
            
        #     file_obj = IslandGamedataFile.xml_to_blender(root, assetsXML)
            
        #     self.report({'INFO'}, "Import completed!")
        #     return {"FINISHED"}
        
        try:
            tree = parseStrippedXML(self.path)
        except (ET.ParseError, OSError, ValueError) as exc:
            self.report({'ERROR'}, f"Could not parse {self.path.name}: {exc}")
            return {'CANCELLED'}
        root = tree.getroot()

        try:
            file_obj = IslandFile.xml_to_blender(root, self.prop_import)
        except IslandImportError as exc:
            self.report({'ERROR'}, str(exc))
            return {'CANCELLED'}
        file_obj.name = "ISLAND_" + self.path.name

        self.report({'INFO'}, "Import completed!")
        return {'FINISHED'}

class ImportAnnoIslandGamedata(Operator, ImportHelper):
    """Parses decoded Anno 1800 island gamedata xml files and loads them into blender."""
    bl_idname = "import.anno_island_gamedata_files" 
    bl_label = "Import Anno Island Gamedata Files (.xml)"

    # ImportHelper mixin class uses this
    filename_ext = ".xml"

    filter_glob: StringProperty( #type:  ignore
        default="*.xml",
        options={'HIDDEN'},
        maxlen=255,  # Max internal buffer length, longer would be clamped.
    )

    def execute(self, context):
        self.path = Path(self.filepath)
        
        if not self.path.suffix == ".xml" or not self.path.exists():
            self.report({'ERROR_INVALID_INPUT'}, f"Invalid file or extension")
            return {'CANCELLED'}
        try:
            tree = parseStrippedXML(self.path)
        except (ET.ParseError, OSError, ValueError) as exc:
            self.report({'ERROR'}, f"Could not parse {self.path.name}: {exc}")
            return {'CANCELLED'}
        root = tree.getroot()
        
        assetsXML = AssetsXML()
        
        file_obj = IslandGamedataFile.xml_to_blender(root, assetsXML)
        
        self.report({'INFO'}, "Import completed!")
        return {"FINISHED"}


class ExportAnnoIsland(Operator, ExportHelper):
    """Exports the prop grid elements of an island file. Not the heightmap, etc. Cannot handle new props (yet). Exports ALL objects in this scene, so do not load multiple islands at once."""
    bl_idname = "export.anno_island_files" 
    bl_label = "Export Anno Island Files (.xml)"

    # ImportHelper mixin class uses this
    filename_ext = ".xml"

    filter_glob: StringProperty( #type:  ignore
        default="*.xml",
        options={'HIDDEN'},
        maxlen=255,  # Max internal buffer length, longer would be clamped.
    )

    def execute(self, context):
        self.path = Path(self.filepath)
        self.obj = context.active_object
        if not self.obj or not get_anno_object_class(self.obj) in [IslandFile]:
            self.report({'ERROR_INVALID_CONTEXT'}, f"ISLAND_FILE object needs to be selected.")
            return {'CANCELLED'}
        
        root = get_anno_object_class(self.obj).blender_to_xml(self.obj)
        if root is None:
            return{'CANCELLED'}
        tree = ET.ElementTree(root)
        ET.indent(tree, space="\t", level=0)
        atomic_write_xml(tree, self.filepath)
        self.report({'INFO'}, 'Island export completed.')
        
        return {'FINISHED'}
    @classmethod
    def poll(cls, context):
        if not context.active_object:
            return False
        return get_anno_object_class(context.active_object) in [IslandFile]
    
    

class ExportAnnoIslandGamedata(Operator, ExportHelper):
    """Exports the IslandGamedata Objects. Exports ALL objects in this scene, so do not load multiple islands at once."""
    bl_idname = "export.anno_island_gamedata_files" 
    bl_label = "Export Anno Island Gamedata Files (.xml)"

    # ImportHelper mixin class uses this
    filename_ext = ".xml"

    filter_glob: StringProperty( #type:  ignore
        default="*.xml",
        options={'HIDDEN'},
        maxlen=255,  # Max internal buffer length, longer would be clamped.
    )

    def execute(self, context):
        self.path = Path(self.filepath)
        self.obj = context.active_object
        if not self.obj or not get_anno_object_class(self.obj) in [IslandGamedataFile]:
            self.report({'ERROR_INVALID_CONTEXT'}, f"ISLAND_FILE object needs to be selected.")
            return {'CANCELLED'}
        
        root = get_anno_object_class(self.obj).blender_to_xml(self.obj)
        if root is None:
            return{'CANCELLED'}
        tree = ET.ElementTree(root)
        ET.indent(tree, space="\t", level=0)
        atomic_write_xml(tree, self.filepath)
        self.report({'INFO'}, 'Island export completed.')
        
        return {'FINISHED'}
    @classmethod
    def poll(cls, context):
        if not context.active_object:
            return False
        return get_anno_object_class(context.active_object) in [IslandGamedataFile]
    

class ImportAnnoModelOperator(Operator, ImportHelper):
    """Imports the selected .glb/.rdm file as MODEL_."""
    bl_idname = "import.anno_model_files" 
    bl_label = "Import Anno Model (.glb, .rmd)"
    
    filename_ext = ".glb;.rdm"
    filter_glob: StringProperty( #type: ignore
        default="*.rdm;*.glb",
        options={'HIDDEN'},
        maxlen=255,  # Max internal buffer length, longer would be clamped.
    )

    def execute(self, context):
        self.obj = context.active_object
        if not self.obj or not get_anno_object_class(self.obj) == MainFile:
            self.report({'ERROR_INVALID_CONTEXT'}, f"MAIN_FILE_ Object needs to be selected.")
            return {'CANCELLED'}
        
        self.path = Path(self.filepath)
        
        import_helpers = {
            ".rdm": lambda: self.import_rdm(),
            ".glb": lambda: self.import_glb(),
        }
        
        if not self.path.suffix in import_helpers.keys():
            self.report({'ERROR_INVALID_INPUT'}, f"Invalid extension")
            return {'CANCELLED'}
        
        blender_obj = import_helpers[self.path.suffix]()
        
        self.report({'INFO'}, f'Imported {blender_obj.name} from {self.filepath}')
        return {'FINISHED'}
    
    def import_rdm(self):
        return self.import_glb()  
        
    def import_glb(self):
        data_path = to_data_path(self.path)
        node = ET.fromstring(f"""
            <Config>
                <FileName>{data_path.with_suffix(".rdm").as_posix()}</FileName>
                <Name>MODEL_{self.path.stem}</Name>
                <ConfigType>MODEL</ConfigType>
            </Config>                  
        """)
        blender_obj = Model.xml_to_blender(node, self.obj)
        return blender_obj
    @classmethod
    def poll(cls, context):
        if not context.active_object:
            return False
        return get_anno_object_class(context.active_object) == MainFile


class ImportAnnoPropOperator(Operator, ImportHelper):
    """Imports the selected .prp file as PROP."""
    bl_idname = "import.anno_prp_files" 
    bl_label = "Import Anno Prop (.prp)"
    
    filename_ext = ".prp"
    filter_glob: StringProperty( #type: ignore
        default="*.prp",
        options={'HIDDEN'},
        maxlen=255,  # Max internal buffer length, longer would be clamped.
    )

    def execute(self, context):
        self.obj = context.active_object
        if not self.obj or not get_anno_object_class(self.obj) == Propcontainer:
            self.report({'ERROR_INVALID_CONTEXT'}, f"PropContainer Object needs to be selected.")
            return {'CANCELLED'}
        
        self.path = Path(self.filepath)
        data_path = to_data_path(self.path).as_posix()
        node = ET.fromstring(f"""
            <Config>
                <ConfigType>PROP</ConfigType>
                <FileName>{data_path}</FileName>
                <Name>PROP_{self.path.stem}</Name>
                <Flags>1</Flags>
            </Config>                  
        """)
        blender_obj = Prop.xml_to_blender(node, self.obj)
        
        self.report({'INFO'}, f'Imported {self.obj.name} from {self.filepath}')
        return {'FINISHED'}

    @classmethod
    def poll(cls, context):
        if not context.active_object:
            return False
        return get_anno_object_class(context.active_object) == Propcontainer


class ExportAnnoModelOperator(Operator, ExportHelper):
    """Exports the selected MODEL as .glb/.rdm. Takes care of applying loc, rot, sca and mirroring the object along the x axis."""
    bl_idname = "export.anno_model_files" 
    bl_label = "Export Anno Model (.glb, .rmd)"
    
    filename_ext = ".rdm"
    check_extension = False
    check_existing = True
    filter_glob: StringProperty( #type: ignore
        default="*.rdm;*.glb",
        options={'HIDDEN'},
        maxlen=255,  # Max internal buffer length, longer would be clamped.
    )
    vertex_format: EnumProperty( #type: ignore
        default="P4h_N4b_G4b_B4b_T2h",
        items=RDM4_VERTEX_FORMAT_ITEMS,
        name = "Vertex Format"
    )

    def execute(self, context):
        self.obj = context.active_object
        if not self.obj or not get_anno_object_class(self.obj) in [Model, Cloth]:
            self.report({'ERROR_INVALID_CONTEXT'}, f"MODEL_ Object needs to be selected.")
            return {'CANCELLED'}
 
        self.path = Path(self.filepath)
        
        if self.path.suffix not in {".rdm", ".glb"}:
            self.report({'ERROR_INVALID_INPUT'}, f"Invalid extension.")
            return {'CANCELLED'}
        
        try:
            def export_to_staging(staged_path):
                if self.path.suffix == ".rdm":
                    self.export_wrapper(lambda: self.export_rdm(staged_path))
                else:
                    self.export_wrapper(lambda: self.export_glb(staged_path))

            export_file_atomically(self.path, export_to_staging)
        except Exception as exc:  # noqa: BLE001 - translate export failure to Blender UI
            self.report({'ERROR'}, f"Export failed: {exc}")
            return {'CANCELLED'}
        try:
            data_path = to_data_path(self.path)
            self.obj.dynamic_properties.set("FileName", data_path.as_posix(), replace = True)
            
        except ValueError:
            self.report({'INFO'}, f'Warning, export not relative to rda folder, could not adapt FileName')
            pass
        self.report({'INFO'}, f'Exported {self.obj.name} to {self.filepath}')
        return {'FINISHED'}
    
    def export_rdm(self, output_path=None):
        output_path = Path(output_path or self.path)
        material_formats = []
        mesh_data = getattr(self.obj, "data", None)
        for material in getattr(mesh_data, "materials", ()):
            properties = getattr(material, "dynamic_properties", None)
            getter = getattr(properties, "get_string", None)
            if callable(getter):
                material_format = getter("VertexFormat")
                if material_format:
                    material_formats.append(material_format)
        validate_rdm4_export(
            get_anno_object_class(self.obj).__name__, self.vertex_format, material_formats)
        rdm4_path = IO_AnnocfgPreferences.get_path_to_rdm4()
        if not rdm4_path.is_file():
            raise FileNotFoundError("rdm4 converter was not found")
        if not output_path.parent.is_dir():
            raise FileNotFoundError(f"output directory does not exist: {output_path.parent}")

        with tempfile.TemporaryDirectory(prefix="anno-rdm-export-") as folder:
            glb_path = Path(folder) / output_path.with_suffix(".glb").name
            self.export_glb(glb_path)
            creation = getattr(subprocess, "CREATE_NO_WINDOW", 0) if os.name == "nt" else 0
            result = subprocess.run(
                [str(rdm4_path), f"--gltf={self.vertex_format}", "--input",
                 str(glb_path), "-n", "--outdst", folder],
                capture_output=True, text=True, timeout=180, cwd=folder,
                creationflags=creation)
            generated = Path(folder) / output_path.name
            if result.returncode != 0 or not generated.is_file():
                detail = (result.stderr or result.stdout).strip()[-300:]
                raise RuntimeError(
                    f"rdm4 failed to export {output_path.name} "
                    f"(exit {result.returncode}): {detail or 'output missing'}")
            atomic_replace_file(generated, output_path)
    
    def export_glb(self, filepath = None):
        target = Path(filepath or self.filepath)
        if filepath is None:
            return export_file_atomically(target, self._export_glb_file)
        self._export_glb_file(target)
        return target

    @staticmethod
    def _export_glb_file(filepath):
        result = bpy.ops.export_scene.gltf(
            filepath=str(filepath), use_selection=True, check_existing=False,
            export_format='GLB', export_tangents=True, export_vertex_color='ACTIVE',
            export_materials='EXPORT')
        if "FINISHED" not in result or not Path(filepath).is_file():
            raise RuntimeError(f"Blender produced no GLB at {filepath}")
    
    def export_wrapper(self, export_function):
        """Export a temporary transformed copy and always restore Blender state."""
        obj = self.obj
        with temporary_export_state(
                obj, bpy.context, bpy.data.objects, bpy.data.meshes,
                Transform().mirror_mesh):
            export_function()
        
    @classmethod
    def poll(cls, context):
        if not context.active_object:
            return False
        return get_anno_object_class(context.active_object) in [Model, Cloth]
    
    def invoke(self, context, _event):
        # Blender keeps operator properties between calls, so the old
        # "only when empty" check reused the first MODEL's file for every
        # later MODEL. Always start from the selected MODEL's own FileName.
        if context.active_object is not None:
            file_name = context.active_object.dynamic_properties.get_string("FileName")
            if file_name:
                self.filepath = str(data_path_to_absolute_path(file_name))
            context.window_manager.fileselect_add(self)
            return {'RUNNING_MODAL'}
        return super().invoke(context, _event)
            
# class ExportAnimatedAnnoModelOperator(Operator, ExportHelper):
#     """Exports the selected ANIMATION."""
#     bl_idname = "export.anno_animation_files" 
#     bl_label = "Export Anno Animation (.rdm)"
    
#     filename_ext = ".rdm"
#     filter_glob: StringProperty( #type: ignore
#         default="*.rdm;",
#         options={'HIDDEN'},
#         maxlen=255,  # Max internal buffer length, longer would be clamped.
#     )
#     vertex_format: EnumProperty( #type: ignore
#         default="P4h_N4b_G4b_B4b_T2h_I4b_W4b",
#         items = [
#             ("P4h_N4b_G4b_B4b_T2h_I4b_W4b", "P4h_N4b_G4b_B4b_T2h_I4b_W4b", "Check the material to see which vertex format to use."),
#             ("P4h_N4b_G4b_B4b_T2h_I4b ", "P4h_N4b_G4b_B4b_T2h_I4b ", "Check the material to see which vertex format to use."),
#         ],
#         name = "Vertex Format"
#     )
#     def select_children(self, obj):
#         for child in obj.children:
#             child.select_set(True)
#             self.select_children(child)
            
#     def execute(self, context):
#         self.obj = context.active_object
#         if not self.obj or not get_anno_object_class(self.obj) == Animation:
#             self.report({'ERROR_INVALID_CONTEXT'}, f"ANIMATION_ Object needs to be selected.")
#             return {'CANCELLED'}
#         self.select_children(self.obj)
#         self.obj.select_set(False)
            
        
#         self.path = Path(self.filepath)
#         self.export_rdm()
#         try:
#             data_path = to_data_path(self.path)
#             self.obj.dynamic_properties.set("FileName", data_path.as_posix(), replace = True)
#         except ValueError:
#             self.report({'INFO'}, f'Warning, export not relative to rda folder, could not adapt FileName')
#         try:
#             data_path = to_data_path(self.path)
#             self.obj.parent.parent.dynamic_properties.set("FileName", data_path.as_posix(), replace = True)
#         except:
#             pass
#         self.report({'INFO'}, f'Exported {self.obj.name} to {self.filepath}')
#         return {'FINISHED'}
    
#     def export_rdm(self):
#         self.export_glb(self.path.with_suffix(".glb"))
        
#         rdm4_path = IO_AnnocfgPreferences.get_path_to_rdm4()
#         if rdm4_path.exists() and self.path.with_suffix(".glb").exists():
#             #Delete the old .rdm file first
#             if self.path.exists():
#                 self.path.unlink()
#             print(f"Subprocess: \"{rdm4_path}\" --gltf={self.vertex_format} --input \"{self.path.with_suffix('.glb')}\" -n --outdst \"{self.path.parent}\" -sa")
#             subprocess.call(f"\"{rdm4_path}\" --gltf={self.vertex_format} --input \"{self.path.with_suffix('.glb')}\" -n --outdst \"{self.path.parent}\" -sa --no_transform", shell = True)
#     def export_glb(self, filepath = None):
#         if filepath is None:
#             filepath = self.filepath
#         bpy.ops.export_scene.gltf(filepath=str(filepath), use_selection = True, check_existing=True, export_format='GLB', export_tangents=True, export_animations = True, export_force_sampling = True, optimize_animation_size = False)
        
#     @classmethod
#     def poll(cls, context):
#         if not context.active_object:
#             return False
#         return get_anno_object_class(context.active_object) == Animation
    
class OBJECT_OT_add_anno_object(Operator, AddObjectHelper):
    """Create a new Anno Feedback Object"""
    bl_idname = "mesh.add_anno_object"
    bl_label = "Add Anno Feedback Object"
    bl_options = {'REGISTER', 'UNDO'}
    object_type: EnumProperty( # type: ignore
        name='Type',
        description='Object Type',
        items={
            ('DummyGroup', 'DummyGroup', ''),
            ('FeedbackConfig', 'FeedbackConfig', ''),
            ('Dummy', 'Dummy', ''),
            ('SimpleAnnoFeedbackEncoding', 'SimpleAnnoFeedbackEncoding', '')},
            default='Dummy')
    
    
    anno_object_by_enum = {
            "Dummy": Dummy,
            "DummyGroup": DummyGroup,
            "FeedbackConfig": FeedbackConfig,
            "SimpleAnnoFeedbackEncoding": SimpleAnnoFeedbackEncodingObject,
        }
    
    def draw(self, context):
        layout = self.layout
        col = layout.column()
        col.prop(self, "object_type")
    
    def execute(self, context):
        self.parent = context.active_object
        
        anno_object = self.anno_object_by_enum[self.object_type]
        obj = anno_object.from_default()
        # obj.name = obj.name.split("_")[1] + self.object_type
        if self.parent:
            obj.parent = self.parent

        return {'FINISHED'}


class ImportAllPropsOperator(Operator, ImportHelper):
    """Import all props (located in the rda folder) into this file. Use this to create an asset library from this .blend file. 
    As there are thousands of props, it might take a lot of time (just go outside for a walk or something).
    Ignores all props that cannot be loaded as a 3d object (when the rdm converter fails). As this happens with almost all decal_details, they are ignored to save time."""

    bl_idname = "anno_props_library.import_all"
    bl_label = "Import All Anno Props"
    
    filename_ext = "."
    use_filter_folder = True
    
    
    def execute(self, context):
        self.report({'INFO'}, f"Importing all props from {self.filepath}...")
        dirpath = Path(self.filepath)
        rda_path = IO_AnnocfgPreferences.get_path_to_rda_folder()
        if not dirpath.is_relative_to(rda_path):
            self.report({'ERROR_INVALID_INPUT'}, f"Invalid folder. Needs to be inside your rda folder.")
            return {"CANCELLED"}
        if not dirpath.is_dir():
            self.report({'ERROR_INVALID_INPUT'}, f"Invalid folder. Needs to be inside your rda folder.")
            return {"CANCELLED"}
        
        i = 0
        y_loc = 0
        failures = []
        failure_count = 0
        for p in dirpath.rglob('*.prp'):
            if "decal_detail" in p.name:
                continue
            print(p)
            i+=1
            try:
                data_path = to_data_path(p).as_posix()
                node = ET.Element("Config")
                ET.SubElement(node, "ConfigType").text = "PROP"
                ET.SubElement(node, "FileName").text = data_path
                ET.SubElement(node, "Name").text = f"PROP_{p.stem}"
                ET.SubElement(node, "Flags").text = "1"
                blender_obj = Prop.xml_to_blender(node)
                if blender_obj.type == "EMPTY":
                    bpy.data.objects.remove(blender_obj, do_unlink=True)
                    continue
                blender_obj.location.y = y_loc
                y_loc += 1
                blender_obj.name = p.name
                blender_obj.asset_mark()
                for directory in PurePath(data_path).parts[:-1]:
                    if directory not in ["graphics", "data"]:
                        blender_obj.asset_data.tags.new(directory)
                blender_obj.asset_generate_preview()
            except Exception as exc:  # noqa: BLE001 - continue bulk import, report skipped item
                failure_count += 1
                if len(failures) < 5:
                    failures.append(f"{p}: {type(exc).__name__}: {exc}")
                continue
        if failures:
            self.report({'WARNING'},
                        f"Skipped {failure_count} prop import(s); examples: {'; '.join(failures)}")
        return {"FINISHED"}


class ImportAllCfgsOperator(Operator, ImportHelper):
    """Import all cfgs (located in the rda folder) into this file. Use this to create an asset library from this .blend file. """

    bl_idname = "anno_cfgs_library.import_all"
    bl_label = "Import All Anno Cfgs"
    
    filename_ext = "."
    use_filter_folder = True
    
    def add_to_collection_recursively(self, obj, collection):
        collection.objects.link(obj)
        for child in obj.children:
            self.add_to_collection_recursively(child, collection)
    
    def execute(self, context):
        self.report({'INFO'}, f"Importing all cfgs from {self.filepath}...")
        dirpath = Path(self.filepath)
        rda_path = IO_AnnocfgPreferences.get_path_to_rda_folder()
        if not dirpath.is_relative_to(rda_path):
            self.report({'ERROR_INVALID_INPUT'}, f"Invalid folder. Needs to be inside your rda folder.")
            print(f"{dirpath}, {rda_path}, {dirpath.is_relative_to(rda_path)}")
            return {"CANCELLED"}
        if not dirpath.is_dir():
            self.report({'ERROR_INVALID_INPUT'}, f"Invalid folder. Needs to be inside your rda folder.")
            return {"CANCELLED"}
        
        i = 0
        failures = []
        failure_count = 0
        for p in dirpath.rglob('*.cfg'):
            print(i, p)
            i+=1
            try:
                data_path = to_data_path(p).as_posix()
                node = ET.Element("Config")
                ET.SubElement(node, "ConfigType").text = "FILE"
                ET.SubElement(node, "FileName").text = data_path
                ET.SubElement(node, "AdaptTerrainHeight").text = "1"
                blender_obj = SubFile.xml_to_blender(node)
                collection = bpy.context.blend_data.collections.new(name=p.name)
                bpy.context.collection.children.link(collection)
                self.add_to_collection_recursively(blender_obj, collection)
                collection.asset_mark()
                collection.asset_data.tags.new("cfg")
                collection.asset_data.description = data_path
                for directory in PurePath(data_path).parts[:-1]:
                    if directory not in ["graphics", "data"]:
                        collection.asset_data.tags.new(directory)
                collection.asset_generate_preview()
            except Exception as exc:  # noqa: BLE001 - continue bulk import, report skipped item
                failure_count += 1
                if len(failures) < 5:
                    failures.append(f"{p}: {type(exc).__name__}: {exc}")
                continue
        if failures:
            self.report({'WARNING'},
                        f"Skipped {failure_count} cfg import(s); examples: {'; '.join(failures)}")
        return {"FINISHED"}




classes = (
    ExportAnnoCfg,
    ImportAnnoCfg,
    ExportAnnoFc,
    ExportAnnoModelOperator,
    ImportAnnoModelOperator,
    ImportAnnoPropOperator,
    OBJECT_OT_add_anno_object,
    ImportAllPropsOperator,
    ImportAllCfgsOperator,
    ImportAnnoIsland,
    ImportAnnoIslandGamedata,
    ExportAnnoIsland,
    ExportAnnoIslandGamedata,
    # ExportAnimatedAnnoModelOperator,
)

def add_anno_object_button(self, context):
    self.layout.operator(
        OBJECT_OT_add_anno_object.bl_idname,
        text="Add Anno Feedback Object",
        icon='PLUGIN')


def menu_func_import(self, context):
    self.layout.operator(ImportAnnoCfg.bl_idname, text="Anno (.cfg)")


def menu_func_export_cfg(self, context):
    self.layout.operator(ExportAnnoCfg.bl_idname, text="Anno (.cfg)")

def menu_func_export_fc(self, context):
    self.layout.operator(ExportAnnoFc.bl_idname, text="Anno Feedback (.fc)")
    
def menu_func_export_model(self, context):
    self.layout.operator(ExportAnnoModelOperator.bl_idname, text="Anno Model (.rdm/.glb)")
    
# def menu_func_export_animation(self, context):
#     self.layout.operator(ExportAnimatedAnnoModelOperator.bl_idname, text="Anno Animation (.rdm)")
        
def menu_func_import_model(self, context):
    self.layout.operator(ImportAnnoModelOperator.bl_idname, text="Anno Model (.rdm/.glb)")
def menu_func_import_prop(self, context):
    self.layout.operator(ImportAnnoPropOperator.bl_idname, text="Anno Prop (.prp)")

def menu_func_import_all_props(self, context):
    self.layout.operator(ImportAllPropsOperator.bl_idname, text="Import Anno Prop Assets")

def menu_func_import_all_cfgs(self, context):
    self.layout.operator(ImportAllCfgsOperator.bl_idname, text="Import Anno Cfgs Assets")

def menu_func_import_island(self, context):
    self.layout.operator(ImportAnnoIsland.bl_idname, text="Anno Island (.xml)")
def menu_func_import_island_gamedata(self, context):
    self.layout.operator(ImportAnnoIslandGamedata.bl_idname, text="Anno Island Gamedata (.xml)")

def menu_func_export_island(self, context):
    self.layout.operator(ExportAnnoIsland.bl_idname, text="Anno Island (.xml)")

def menu_func_export_island_gamedata(self, context):
    self.layout.operator(ExportAnnoIslandGamedata.bl_idname, text="Anno Island Gamedata (.xml)")

import_funcs = [
    menu_func_import,
    menu_func_import_model,
    menu_func_import_prop,
    menu_func_import_island,
    menu_func_import_island_gamedata,
]
export_funcs = [
    menu_func_export_cfg,
    menu_func_export_fc,
    menu_func_export_model,
    menu_func_export_island,
    menu_func_export_island_gamedata,
    # menu_func_export_animation,
]

def register():
    from bpy.utils import register_class
    for cls in classes:
        register_class(cls)
    for func in import_funcs:
        bpy.types.TOPBAR_MT_file_import.append(func)
    bpy.types.TOPBAR_MT_file.append(menu_func_import_all_props)
    bpy.types.TOPBAR_MT_file.append(menu_func_import_all_cfgs)
    for func in export_funcs:
        bpy.types.TOPBAR_MT_file_export.append(func)

    bpy.types.VIEW3D_MT_mesh_add.append(add_anno_object_button)

def unregister():
    from bpy.utils import unregister_class
    for cls in classes:
        unregister_class(cls)
    for func in import_funcs:
        bpy.types.TOPBAR_MT_file_import.remove(func)
    bpy.types.TOPBAR_MT_file.remove(menu_func_import_all_props)
    bpy.types.TOPBAR_MT_file.remove(menu_func_import_all_cfgs)
    for func in export_funcs:
        bpy.types.TOPBAR_MT_file_export.remove(func)
        
    bpy.types.VIEW3D_MT_mesh_add.remove(add_anno_object_button)
