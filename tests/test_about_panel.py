"""The About panel, and the buildings that goods come from and go to."""
import os
import sys
import tkinter as tk
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import about_panel  # noqa: E402
import asset_facts  # noqa: E402
import asset_facts_117  # noqa: E402
import asset_facts_1800  # noqa: E402
import product_links  # noqa: E402

COLORS = {"border": "#333333", "fg": "#eeeeee", "soft": "#999999"}


def factory(guid, name, takes=(), gives=(), region="North", more=""):
    def goods(tag, products):
        return f"<{tag}>" + "".join(
            f"<Item><Product>{p}</Product><Amount>1</Amount></Item>" for p in products) + f"</{tag}>"
    return (f"<Asset><Template>T</Template><Values><Standard><GUID>{guid}</GUID></Standard>"
            f"<Text><OasisId>{guid}</OasisId><TextOverride>{guid}</TextOverride></Text>"
            f"<Object><Variations><Item><Filename>{name}.cfg</Filename></Item></Variations></Object>"
            f"<Building><AssociatedRegions>{region}</AssociatedRegions></Building>"
            f"<FactoryBase>{goods('FactoryInputs', takes)}{goods('FactoryOutputs', gives)}"
            f"</FactoryBase>{more}</Values></Asset>")


def plain(guid, template, values):
    return (f"<Asset><Template>{template}</Template><Values><Standard><GUID>{guid}</GUID>"
            f"</Standard><Text><OasisId>{guid}</OasisId><TextOverride>{guid}</TextOverride></Text>"
            f"{values}</Values></Asset>")


NAMES = {1: "Farm", 2: "Mill", 3: "Test farm", 4: "Southern farm", 5: "Grain", 6: "Flour",
         8: "The North", 9: "The South", 11: "Big mill", 12: "A DLC"}


def book(rules, more=""):
    assets = "<Assets>" + "".join((
        factory(1, "farm", gives=(5,)), factory(2, "mill", (5,), (6,), more=more),
        factory(3, "test", gives=(5,)), factory(4, "south", gives=(5,), region="South"),
        plain(5, "Product", ""), plain(6, "Product", ""),
        plain(7, "ProductionChain", "<ProductionChain><Chain><Item><Building>2</Building></Item>"
              "<Item><Building>1</Building></Item><Item><Building>4</Building></Item></Chain>"
              "</ProductionChain>"),
        plain(8, "Region", "<Region/>"),
        plain(9, "Region", "<Region><RegionID>South</RegionID></Region>"),
        plain(11, "T", ""), plain(12, "UplayProduct", ""))) + "</Assets>"
    texts = "<T>" + "".join(f"<Text><{tag}>{guid}</{tag}><Text>{name}</Text></Text>"
                            for guid, name in NAMES.items()
                            for tag in ("LineId" if rules is asset_facts_117 else "GUID",)) + "</T>"
    return asset_facts.Reader(asset_facts.Files(
        assets.encode(), b"<Templates/>",
        b"<Groups><Group><DefaultValues><Region><RegionID>North</RegionID></Region>"
        b"</DefaultValues></Group></Groups>", texts.encode()), rules).book()


class Links(unittest.TestCase):
    def test_goods_lead_to_the_listed_buildings_of_the_region(self):
        for rules in (asset_facts_117, asset_facts_1800):
            found = book(rules)
            self.assertEqual(found["2"].links, (
                (product_links.FROM, (product_links.Link("Farm", "farm.cfg"),)),))
            self.assertEqual(found["1"].links, (
                (product_links.TO, (product_links.Link("Mill", "mill.cfg"),)),))
            # None shares its region: all are better than none.
            self.assertEqual(found["4"].links[0][1][0].name, "Mill")

    def test_region_and_hit_points_of_each_game(self):
        lines = dict(book(asset_facts_117, "<Health><BaseHealth>450</BaseHealth></Health>")["2"].lines)
        self.assertEqual((lines["Region"], lines["Hit points"]), ("The North", "450"))
        lines = dict(book(asset_facts_1800, (
            "<Attackable><MaximumHitPoints>2000</MaximumHitPoints></Attackable>"
            "<Upgradable><NextGUID>11</NextGUID></Upgradable><Locked><DLCDependency>12"
            "</DLCDependency></Locked><Attacker><BaseDamage>150</BaseDamage>"
            "<AttackRange>92</AttackRange></Attacker>"))["2"].lines)
        self.assertEqual({key: lines[key] for key in ("Hit points", "Upgrades to", "DLC", "Attack")},
                         {"Hit points": "2,000", "Upgrades to": "Big mill", "DLC": "A DLC",
                          "Attack": "150 damage, up to 92 away"})


class Panel(unittest.TestCase):
    def setUp(self):
        try:
            self.root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(self.root.destroy)
        self.root.geometry("900x500")
        self.root.rowconfigure(0, weight=1)
        self.asked, self.gone, self.copied = [], [], []
        self.panel = about_panel.AboutPanel(
            self.root, COLORS, ask=lambda path, done: self.asked.append((path, done)),
            go=lambda *where: self.gone.append(where), has=lambda path: path != "gone.cfg",
            copy=self.copied.append)

    def labels(self, widget=None):
        widget = widget or self.panel
        found = [widget] if widget.winfo_class() == "TLabel" else []
        for child in widget.winfo_children():
            found += self.labels(child)
        return found

    def press(self, text):
        self.root.update()
        next(w for w in self.labels() if w.cget("text") == text).event_generate("<Button-1>")

    def tell(self, **facts):
        path, done = self.asked.pop()
        done(asset_facts.Facts(**{"name": "Mill", "description": "", "lines": (), **facts}))
        return path

    def test_it_reads_only_when_it_is_open(self):
        self.panel.follow("a.cfg")
        self.assertEqual(self.asked, [])
        self.panel.grid(row=0, column=0, sticky="ns")
        self.panel.follow("a.cfg")
        self.panel.follow("a.cfg")
        self.assertEqual(len(self.asked), 1)

    def test_a_short_text_is_seen_the_first_time(self):
        self.panel.grid(row=0, column=0, sticky="ns")
        self.panel.follow("a.cfg")
        self.root.update()
        self.tell()
        self.root.update()
        self.assertTrue(all(label.winfo_viewable() for label in self.labels()))

    def test_links_open_and_the_rest_unfolds(self):
        many = tuple(product_links.Link(f"Shop {n}", f"{n}.cfg") for n in range(9))
        self.panel.grid(row=0, column=0, sticky="ns")
        self.panel.follow("a.cfg")
        self.tell(links=((product_links.TO, many),), entry=(("GUID", "42"),))
        self.assertNotIn("Shop 6", [w.cget("text") for w in self.labels()])
        self.press("Show 3 more")
        self.press("Shop 8")
        self.press("42")
        self.assertEqual((self.gone, self.copied), ([("8.cfg", "Shop 8")], ["42"]))

    def test_a_late_answer_about_another_object_is_dropped(self):
        self.panel.grid(row=0, column=0, sticky="ns")
        self.panel.follow("a.cfg")
        self.panel.follow("b.cfg")
        self.asked.pop(0)[1](None)
        self.assertEqual([w.cget("text") for w in self.labels()], [about_panel.READING])
        self.asked.pop()[1](None)
        self.assertEqual([w.cget("text") for w in self.labels()], [about_panel.NOTHING])


if __name__ == "__main__":
    unittest.main()
