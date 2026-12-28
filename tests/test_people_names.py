"""The people of a model are called what the game calls those who live in the houses."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import asset_facts  # noqa: E402
import asset_facts_117  # noqa: E402
import asset_facts_1800  # noqa: E402
import people_names  # noqa: E402


def reader(rules, houses):
    """An asset_facts.Reader of *houses*: (CFG, who lives there)."""
    field = rules.HOMES.split("/")[1]
    names = sorted({who for _cfg, who in houses})
    guids = {who: 100 + number for number, who in enumerate(names)}
    text = ("<Text><GUID>{0}</GUID></Text>" if rules is asset_facts_1800
            else "<Text><OasisId>{0}</OasisId></Text>")
    parts = [f"<Asset><Template>L</Template><Values><Standard><GUID>{guid}</GUID></Standard>"
             f"{text.format(guid)}</Values></Asset>" for guid in guids.values()]
    parts += [f"<Asset><Template>H</Template><Values><Standard><GUID>{number}</GUID></Standard>"
              f"<Object><Filename>{cfg}</Filename></Object><Residence7><{field}>{guids[who]}"
              f"</{field}></Residence7>{text.format(number)}</Values></Asset>"
              for number, (cfg, who) in enumerate(houses, 10)]
    tag = "GUID" if rules is asset_facts_1800 else "LineId"
    texts = "".join(f"<Text><{tag}>{guid}</{tag}><Text>{who}</Text></Text>"
                    for who, guid in (*guids.items(), *(
                        (f"H {who}", number) for number, (_cfg, who) in enumerate(houses, 10))))
    return asset_facts.Reader(asset_facts.Files(
        f"<Assets>{''.join(parts)}</Assets>".encode(), b"<Templates/>", b"<Properties/>",
        f"<Texts>{texts}</Texts>".encode()), rules)


def people(rules, houses):
    return people_names.People(people_names.of(reader(rules, houses), rules), rules)


class People1800Tests(unittest.TestCase):
    HOUSE = "data/graphics/buildings/residence/"
    PERSON = "data/graphics/units/inhabitants/residents/"

    def setUp(self):
        self.people = people(asset_facts_1800, (
            (self.HOUSE + "residence_tier03_estate01/residence_tier03_estate01.cfg", "Artisans"),
            (self.HOUSE + "x/residence_colony01_tier01_estate01.cfg", "Jornaleros")))

    def test_a_person_is_called_after_who_lives_in_the_houses_of_the_tier(self):
        self.assertEqual("Artisans, male, large with cane", self.people.title(
            self.PERSON + "a/rdm/residence_tier03_large_with_cane_m_02.rdm"))

    def test_the_people_of_another_region_are_others(self):
        self.assertEqual("Jornaleros, female, normal", self.people.title(
            self.PERSON + "a/residence_colony_01_tier_01_normal_f_02.cfg"))

    def test_who_is_of_no_known_tier_keeps_the_words_of_the_file(self):
        self.assertEqual("tourism, female, normal", self.people.title(
            self.PERSON + "a/rdm/tourism_01_normal_f.rdm"))
        self.assertEqual("", self.people.title(self.PERSON + "a/rdm/m_resident_buy_basket.rdm"))
        self.assertEqual("basket", self.people.title(self.PERSON + "a/rdm/basket_f.rdm"))

    def test_a_house_is_called_after_those_who_live_there(self):
        for file, wanted in (("residence_tier03_02", "H Artisans"),
                             ("residence_tier03_buildingb", "H Artisans"),
                             ("residence_tier03_roof_double_v02", "roof double")):
            self.assertEqual(wanted, self.people.house(f"{self.HOUSE}x/rdm/{file}.rdm"))
        # The file does not say of which region it is, but its folder does.
        self.assertEqual("H Jornaleros", self.people.house(
            self.HOUSE + "residence_colony01_tier01_02/rdm/residence_colony_tier_01_02.rdm"))
        self.assertEqual("", self.people.house("data/graphics/buildings/public/pub/rdm/pub.rdm"))

    def test_a_house_is_no_person(self):
        self.assertEqual("", self.people.title(self.HOUSE + "a/residence_tier03_estate01.rdm"))


class People117Tests(unittest.TestCase):
    def test_the_same_tier_has_other_people_in_each_region(self):
        found = people(asset_facts_117, tuple(
            (f"data/base/graphics/{region}/buildings/a/residence_tier02_estate01.cfg", who)
            for region, who in (("roman", "Plebeians"), ("celtic", "Smiths"),
                                ("roman_celtic", "Mercators"))))
        for region, who in (("roman", "Plebeians"), ("celtic", "Smiths")):
            self.assertEqual(f"{who}, male, child", found.title(
                f"data/base/graphics/{region}/units/inhabitants/residents/b/rdm/"
                "resident_tier02_child_m_01.rdm"))

    def test_houses_that_do_not_agree_name_nobody(self):
        path = "data/base/graphics/roman/buildings/a/residence_tier02_{}.cfg"
        self.assertEqual((), people_names.of(reader(asset_facts_117, (
            (path.format("a"), "One"), (path.format("b"), "Two"))), asset_facts_117))


if __name__ == "__main__":
    unittest.main()
