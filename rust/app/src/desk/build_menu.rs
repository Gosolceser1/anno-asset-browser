//! The menu in which a player picks what to build, as rows of the list: the ways to look at a
//! region, in them its tiers and categories, buildings and chains, and under the last building of a
//! chain who delivers to it. What stands in it is read by `anno_files::build_menu`.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use anno_files::build_menu::{Entries, Kind, List, Menu, Named, Region, Step};
use anno_files::game::Which;

use super::list::thousands;
use super::{News, Reporter};
use crate::shelf::Shelf;

/// What is known of the menu of a game. None: it is being read.
pub type Read = Option<Result<Arc<Menu>, String>>;

/// One row, open or not. The rows under it follow it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Branch {
    pub depth: usize,
    /// The number of the first one after it that is not under it.
    pub ends: usize,
    /// Tells it from all others of the game.
    pub key: String,
    pub name: String,
    pub icon: String,
    /// 0: a title of the window's own.
    pub guid: i64,
    /// Its first look. None: the data of the game names none.
    pub file: Option<String>,
    pub is: What,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum What {
    /// A way to look at the region.
    #[default]
    Title,
    Category,
    Chain,
    Building,
    /// Helps the chain and delivers nothing.
    Helper,
}

/// What the hint of a street says. The entries without a file, by name (both games, 2026-12-30):
/// streets, rails, quays, canals, sewers, and the greenery and lakes of Anno 1800.
const NO_FILE: &str = "\nThe game's data names no single model for it. Streets, rails, quays and \
    canals are pulled tile by tile: Scene > Build on one ground, then click here.";
const NO_TREES: &str = "\nA click shows it. With Scene > Build on one ground it is planted.";

impl Branch {
    /// Whether it is one tree or plant of the games' own kind of file.
    fn is_tree(&self) -> bool {
        self.file.as_ref().is_some_and(|own| own.ends_with(".prp"))
    }

    pub fn has_rows(&self, at: usize) -> bool {
        self.ends > at + 1
    }

    /// What its icon says: its name, and what it is when that is no building that opens.
    pub fn hint(&self, at: usize) -> String {
        let more = match self.is {
            What::Chain => "\nA chain: click to see who delivers to whom.",
            What::Helper => "\nHelps the chain and delivers nothing.",
            _ if self.has_no_model() || self.file.is_none() && !self.has_rows(at) => NO_FILE,
            _ if self.is_tree() => NO_TREES,
            _ => "",
        };
        format!("{}{more}", self.name)
    }

    /// A street, rail, quay or canal, which is pulled tile by tile: the data names no model.
    pub fn has_no_model(&self) -> bool {
        self.is == What::Building && self.file.is_none() && self.guid != 0
    }

    /// Who delivers is seen as soon as the chain is.
    pub fn is_open_first(&self) -> bool {
        matches!(self.is, What::Building | What::Helper)
    }
}

/// What the window calls a way to look at a region; the data has only names of its own for them.
fn title(kind: &str) -> &str {
    match kind {
        "tier" | "needcategories" => "By tier",
        "buildingcategory" => "By category",
        "infrastructurecategory" => "Infrastructure",
        "materialcategory" => "Materials",
        "ornamentssource" => "Ornaments by source",
        "ornamentscategory" => "Ornaments",
        other => other,
    }
}

/// Where each building stands in the menu, all regions together: the lists of ornaments come after
/// the others. This is how the window finds what is meant by a name, no rule of an engine.
pub fn places(menu: &Menu) -> HashMap<i64, usize> {
    fn walks(own: &Step, found: &mut Vec<i64>) {
        found.push(own.building.guid);
        own.from.iter().for_each(|own| walks(own, found));
    }
    fn enters(all: &[Entries], found: &mut Vec<i64>) {
        for own in all {
            match &own.kind {
                Kind::Building(_) => found.push(own.own.guid),
                Kind::Category(all) => enters(all, found),
                Kind::Chain(last, helpers) => {
                    walks(last, found);
                    helpers.iter().for_each(|own| walks(own, found));
                }
            }
        }
    }
    let mut found = Vec::new();
    for is_ornament in [false, true] {
        let lists = menu.regions.iter().flat_map(|own| &own.lists);
        let lists = lists.filter(|own| own.kind.starts_with("ornaments") == is_ornament);
        lists.for_each(|own| enters(&own.entries, &mut found));
    }
    let mut places = HashMap::new();
    for (at, guid) in found.into_iter().enumerate() {
        places.entry(guid).or_insert(at);
    }
    places
}

/// Read it beside the window.
pub fn reads(shelf: Arc<Shelf>, reporter: Reporter) {
    std::thread::spawn(move || {
        let begun = std::time::Instant::now();
        let own = Menu::read(&shelf.game).map(Arc::new);
        let took = begun.elapsed();
        crate::journal::tells(&format!("build menu of {:?} read in {took:.0?}", shelf.which()));
        reporter.tell(News::BuildMenu(shelf, own));
    });
}

#[derive(Default)]
struct Rows(Vec<Branch>);

impl Rows {
    fn put(
        &mut self,
        above: &str,
        depth: usize,
        own: &Named,
        file: Option<&str>,
        is: What,
    ) -> usize {
        let (at, guid) = (self.0.len(), own.guid);
        // The same building can stand in several places, and twice in one.
        let key = format!("{above}/{at}");
        let name = if own.name.is_empty() { format!("GUID {guid}") } else { own.name.clone() };
        let (icon, file) = (own.icon.clone(), file.map(String::from));
        self.0.push(Branch { depth, ends: at + 1, key, name, icon, guid, file, is });
        at
    }

    fn ends(&mut self, at: usize) {
        self.0[at].ends = self.0.len();
    }

    fn step(&mut self, above: &str, depth: usize, own: &Step, is: What) {
        let at = self.put(above, depth, &own.building, own.look.as_deref(), is);
        own.from.iter().for_each(|own| self.step(above, depth + 1, own, What::Building));
        self.ends(at);
    }

    fn entries(&mut self, above: &str, depth: usize, all: &[Entries]) {
        for own in all {
            let (file, is) = match &own.kind {
                Kind::Category(_) => (None, What::Category),
                Kind::Chain(..) => (None, What::Chain),
                Kind::Building(look) => (look.as_deref(), What::Building),
            };
            let at = self.put(above, depth, &own.own, file, is);
            match &own.kind {
                Kind::Category(inside) => self.entries(above, depth + 1, inside),
                Kind::Chain(last, help) => {
                    self.step(above, depth + 1, last, What::Building);
                    help.iter().for_each(|own| self.step(above, depth + 1, own, What::Helper));
                }
                Kind::Building(_) => {}
            }
            self.ends(at);
        }
    }

    fn list(&mut self, region: &str, own: &List) {
        let named = Named { name: title(own.kind).into(), ..Named::default() };
        let above = format!("{region}/{}", own.kind);
        let at = self.put(&above, 0, &named, None, What::Title);
        self.entries(&above, 1, &own.entries);
        self.ends(at);
    }
}

/// All rows of that region; a list without an entry is none.
pub fn rows(region: &Region) -> Vec<Branch> {
    let mut found = Rows::default();
    let lists = region.lists.iter().filter(|own| !own.entries.is_empty());
    lists.for_each(|own| found.list(&region.id, own));
    found.0
}

/// Those that are *asked* for by a part of the name or by the GUID, with all that is under them and
/// what they stand in. An empty search: all.
pub fn answers(all: Vec<Branch>, asked: &str) -> Vec<Branch> {
    let asked = asked.trim().to_lowercase();
    if asked.is_empty() {
        return all;
    }
    let is_meant = |own: &Branch| {
        let name = own.name.to_lowercase();
        // The titles are words of the window: nobody looks for them.
        own.is != What::Title
            && (asked == own.guid.to_string()
                || asked.split_whitespace().all(|word| name.contains(word)))
    };
    let mut stays = vec![false; all.len()];
    let mut above: Vec<usize> = Vec::new();
    for (at, own) in all.iter().enumerate() {
        above.truncate(own.depth);
        above.push(at);
        if is_meant(own) {
            above.iter().for_each(|&own| stays[own] = true);
            stays[at..own.ends].fill(true);
        }
    }
    // How many stay before each row: where the rows under it end now.
    let mut before = Vec::with_capacity(all.len() + 1);
    let mut many = 0;
    for &own in &stays {
        before.push(many);
        many += usize::from(own);
    }
    before.push(many);
    let kept = all.into_iter().zip(stays).filter(|own| own.1);
    kept.map(|(own, _)| Branch { ends: before[own.ends], ..own }).collect()
}

/// "296 buildings · 33 chains", each once.
pub fn counted(all: &[Branch]) -> String {
    let many = |what: &[What]| {
        let own = all.iter().filter(|own| what.contains(&own.is));
        own.map(|own| own.guid).collect::<HashSet<_>>().len()
    };
    let told = |many: usize, name: &str| {
        format!("{} {name}{}", thousands(many), if many == 1 { "" } else { "s" })
    };
    let buildings = many(&[What::Building, What::Helper]);
    format!("{} · {}", told(buildings, "building"), told(many(&[What::Chain]), "chain"))
}

/// Where the list has nothing to show: the menu of that game is on its way, or cannot be read.
pub fn waits(which: Option<Which>, own: Option<&Read>) -> &'static str {
    match (which, own) {
        (Some(_), Some(Some(Err(_)))) => "the build menu could not be read",
        (Some(_), Some(Some(Ok(_)))) => "No matches",
        _ => "reading the build menu…",
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn named(guid: i64, name: &str) -> Named {
        Named { guid, name: name.into(), icon: String::new() }
    }

    fn step(guid: i64, name: &str, from: Vec<Step>) -> Step {
        Step { building: named(guid, name), look: Some(format!("data/{name}.cfg")), from }
    }

    /// By tier: Farmers (Road, which has no file; Bread: Bakery <- Mill <- Farm, helped by a
    /// Silo; Harbour (Pier)). Ornaments: nothing.
    pub fn small() -> Vec<Branch> {
        let of = |own: Named, kind| Entries { own, kind };
        let farm = step(5, "Farm", Vec::new());
        let bakery = step(3, "Bakery", vec![step(4, "Mill", vec![farm])]);
        let pier = of(named(8, "Pier"), Kind::Building(Some("data/Pier.cfg".into())));
        let farmers = vec![
            of(named(1, "Road"), Kind::Building(None)),
            of(named(2, "Bread"), Kind::Chain(bakery, vec![step(6, "Silo", Vec::new())])),
            of(named(7, "Harbour"), Kind::Category(vec![pier])),
        ];
        let entries = vec![of(named(9, "Farmers"), Kind::Category(farmers))];
        let lists = vec![
            List { kind: "tier", entries },
            List { kind: "ornamentscategory", entries: Vec::new() },
        ];
        rows(&Region { id: "Moderate".into(), name: "The Old World".into(), lists })
    }

    #[test]
    fn what_a_player_builds_comes_before_ornaments() {
        let of = |guid| Entries { own: named(guid, "x"), kind: Kind::Building(None) };
        let chain = Kind::Chain(step(3, "Bakery", vec![step(4, "Mill", Vec::new())]), Vec::new());
        let tiers = vec![Entries { own: named(2, "Bread"), kind: chain }, of(4)];
        let lists = |own, all| vec![List { kind: "ornamentscategory", entries: own }, all];
        let lists = lists(vec![of(9), of(3)], List { kind: "tier", entries: tiers });
        let region = Region { id: "a".into(), name: "a".into(), lists };
        let own = places(&Menu { regions: vec![region], ..Menu::default() });
        assert_eq!([3, 4, 9].map(|guid| own[&guid]), [0, 1, 3]);
        assert_eq!(own.len(), 3); // the chain itself is no building
    }

    fn told(all: &[Branch]) -> Vec<(usize, &str, usize)> {
        all.iter().map(|own| (own.depth, own.name.as_str(), own.ends)).collect()
    }

    #[test]
    fn each_row_knows_what_is_under_it() {
        let all = small();
        let own = [
            (0, "By tier", 10),
            (1, "Farmers", 10),
            (2, "Road", 3),
            (2, "Bread", 8),
            (3, "Bakery", 7),
            (4, "Mill", 7),
            (5, "Farm", 7),
            (3, "Silo", 8),
            (2, "Harbour", 10),
            (3, "Pier", 10),
        ];
        assert_eq!(told(&all), own);
        assert_eq!(counted(&all), "6 buildings · 1 chain");
        let keys: HashSet<&str> = all.iter().map(|own| own.key.as_str()).collect();
        assert_eq!(keys.len(), all.len());
    }

    #[test]
    fn a_search_keeps_what_it_stands_in_and_what_is_under_it() {
        let own = answers(small(), " MILL ");
        let all = [
            (0, "By tier", 6),
            (1, "Farmers", 6),
            (2, "Bread", 6),
            (3, "Bakery", 6),
            (4, "Mill", 6),
            (5, "Farm", 6),
        ];
        assert_eq!(told(&own), all);
        assert_eq!(answers(small(), "8").last().unwrap().name, "Pier"); // its GUID
        assert_eq!(answers(small(), "bread").len(), 7);
        assert!(answers(small(), "tier").is_empty());
        assert_eq!(answers(small(), "  ").len(), 10);
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn every_building_of_both_menus_can_be_opened() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(std::path::Path::new(folder)).unwrap();
            let clock = std::time::Instant::now();
            let menu = Menu::read(&shelf.game).unwrap();
            println!("{:?}: read in {:.0?}", shelf.which(), clock.elapsed());
            let clock = std::time::Instant::now();
            let menu = Menu::read(&shelf.game).map(|_| menu).unwrap();
            println!("  again in {:.0?}", clock.elapsed());
            for region in &menu.regions {
                let clock = std::time::Instant::now();
                let all = rows(region);
                let time = clock.elapsed();
                println!(
                    "{} {}: {} rows, {}, {time:.0?}",
                    region.id,
                    region.name,
                    all.len(),
                    counted(&all)
                );
                let titles = all.iter().filter(|own| own.depth == 0).map(|own| own.name.as_str());
                println!("  {:?}", titles.collect::<Vec<_>>());
                let files = all.iter().filter_map(|own| own.file.as_ref());
                let lost: HashSet<&String> = files.filter(|own| !shelf.game.has(own)).collect();
                assert!(lost.is_empty(), "{lost:?}");
                let kinds: HashSet<&str> = all
                    .iter()
                    .filter_map(|own| own.file.as_deref()?.rsplit_once('.').map(|own| own.1))
                    .collect();
                println!("  kinds of files: {kinds:?}");
                let without = all.iter().filter(|own| own.file.is_none() && own.is_open_first());
                println!("  no file: {:?}", without.map(|own| &own.name).collect::<HashSet<_>>());
                for (at, own) in all.iter().enumerate() {
                    assert!(own.ends > at && own.ends <= all.len());
                    assert!(all[at + 1..own.ends].iter().all(|under| under.depth > own.depth));
                }
            }
        }
    }
}
