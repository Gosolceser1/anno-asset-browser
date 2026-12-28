"""A .prp with one bare <Material> under <Prop> (no <Materials> wrapper).

1800 bush_jungle_high_02.prp uses this older layout; the reader only looked
inside <Materials>, so the bush lost its diffuse, normal and plant shader and
drew as grey cards (Ruined village soil 01).
"""
import os
import sys
import unittest
import xml.etree.ElementTree as ET

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import cfg_text  # noqa: E402
import prop_assets  # noqa: E402

BARE = """<Prop><Type>Plant</>
<VertexFormat>P4h_N4b_G4b_B4b_T2h_C4b_C4b</>
<MeshFileName>data/graphics/props/terrain_props/vegetation/bushes/rdm/bush_jungle_high_02_lod0.rdm</>
<Material><cPropDiffuseTex>data/graphics/props/terrain_props/vegetation/trees/dead/maps/tree_dead_var02_diff.psd</>
<NORMAL_MAP_ENABLED>1</>
<cPropNormalTex>data/graphics/props/terrain_props/vegetation/trees/dead/maps/tree_dead_var02_norm.psd</>
<cAlphaRef>0.201000</>
</>
</>
"""
WRAPPED = BARE.replace("<Material>", "<Materials><Material>").replace(
    "<cAlphaRef>0.201000</>\n</>", "<cAlphaRef>0.201000</>\n</>\n</>")


def assets(text):
    root = ET.fromstring(cfg_text.expand_anno_xml_closers(text))
    return prop_assets.prop_assets_from_root(
        "data/graphics/props/terrain_props/vegetation/bushes/bush_jungle_high_02.prp",
        root, [],
        pick_ref=lambda target, kind, with_confidence=False: (target, None),
        resolve_refs=lambda _prp, refs: list(refs))


class BarePrpMaterialTests(unittest.TestCase):
    def test_bare_material_gives_the_same_record_as_wrapped(self):
        (mesh, diffuses, records), = assets(BARE)
        (_mesh, wrapped_diffuses, wrapped_records), = assets(WRAPPED)
        self.assertTrue(mesh.endswith("bush_jungle_high_02_lod0.rdm"))
        self.assertEqual(len(records), 1)
        self.assertEqual(diffuses, wrapped_diffuses)
        self.assertIn("tree_dead_var02_diff", records[0]["diffuse"])
        self.assertEqual(records[0]["material_source"], "PRP")
        self.assertEqual(records[0], wrapped_records[0])


if __name__ == "__main__":
    unittest.main()
