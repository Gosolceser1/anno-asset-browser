import addon_utils, bpy, json, os
addon_utils.enable('io_annocfg', default_set=True)
import io_annocfg
from io_annocfg.tool_paths import find_tool_path
prefs = bpy.context.preferences.addons['io_annocfg'].preferences
tool_specs = (
 ('path_to_rdm4', ('RDM4',), ('rdm4-bin.exe', 'rdm4-bin', 'rdm4')),
 ('path_to_texconv', ('TEXCONV',), ('texconv.exe', 'texconv')),
 ('path_to_filedb_reader', ('FILEDB_READER', 'FILEDBREADER'), ('FileDBReader.exe', 'FileDBReader')),
)
for attr, env_names, exe_names in tool_specs:
 current = getattr(prefs, attr, '')
 resolved = find_tool_path(current, env_names, exe_names, io_annocfg.__file__)
 if resolved != current:
  setattr(prefs, attr, resolved)
 print('ANNO_ADDON_TOOL_PATH', attr, resolved or 'unavailable')
default_rda = os.environ.get('ANNO_RDA_DEFAULT_FOLDER', '').strip()
cur_rda = (getattr(prefs, 'path_to_rda_folder', '') or '').strip()
if default_rda and (not cur_rda or not os.path.isdir(cur_rda)):
 try:
  os.makedirs(default_rda, exist_ok=True)
 except OSError:
  pass
 prefs.path_to_rda_folder = default_rda
print('ANNO_ADDON_TOOL_PREFS', json.dumps({attr: getattr(prefs, attr, '') for attr, _env, _exe in tool_specs}))
print('ANNO_ADDON_RDA_FOLDER', prefs.path_to_rda_folder or 'not configured')
print('ANNO_ADDON_PREFS_SAVE_RESULT', bpy.ops.wm.save_userpref())
print('ANNO_ADDON_ENABLED', addon_utils.check('io_annocfg'))
