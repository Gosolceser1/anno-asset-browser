//! How many of each building a chain of the build menu needs, for its graph (`build_bar`), and what
//! the player can add to make some of them faster. The numbers are those of
//! `anno_files::whole_chain`; the words are ours.
use std::sync::Arc;

use anno_files::game::Which;
use anno_files::helps::Added;
use anno_files::whole_chain::{Chain, Chains, Stage};

use super::build_menu::{Branch, What};
use super::streets::Laid;
use super::{News, Reporter};
use crate::chain_scene::{self, Whole};
use crate::shelf::Shelf;

/// What is known of the chains of a game. None: they are being read.
pub type Read = Option<Result<Arc<Chains>, String>>;

/// Where all of a chain stands: the number of the question, of which game, the name of the chain, and
/// what `chain_scene` answers, with the streets between its buildings.
pub type Stands = (u32, Arc<Shelf>, String, Result<(Whole, Laid), String>);

/// Something the player can add, in the order of the switches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adds {
    /// The one module beside a farm.
    Module,
    Fertilizer,
    Power,
}

const ALL: [(Adds, &str); 3] = [
    (Adds::Module, "Silo or tractor barn"),
    (Adds::Fertilizer, "Silo for fertilizer"),
    (Adds::Power, "Electricity"),
];

impl Adds {
    pub fn is_in(self, own: Added) -> bool {
        match self {
            Self::Module => own.module,
            Self::Fertilizer => own.fertilizer,
            Self::Power => own.power,
        }
    }

    /// The same with this one turned around.
    pub fn turns(self, mut own: Added) -> Added {
        let one = match self {
            Self::Module => &mut own.module,
            Self::Fertilizer => &mut own.fertilizer,
            Self::Power => &mut own.power,
        };
        *one = !*one;
        own
    }

    fn helps(self, own: &Stage) -> bool {
        match self {
            Self::Module => own.helps.module.is_some(),
            Self::Fertilizer => own.helps.fertilizer.is_some(),
            Self::Power => own.helps.power.is_some_and(|own| own != 0.0),
        }
    }
}

/// A switch above the graph.
#[derive(Clone, Debug, PartialEq)]
pub struct Switch {
    pub adds: Adds,
    pub name: &'static str,
    pub is_on: bool,
    pub hint: String,
}

/// What the graph says besides the icons.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Counted {
    /// Under the name of the chain, and its hint. Empty: nothing.
    pub note: String,
    pub hint: String,
    pub switches: Vec<Switch>,
    /// By the row of the build menu: how many, as it stands on the icon, and more for its hint.
    pub many: Vec<(usize, String, String)>,
    /// The chain whose buildings can be shown together.
    pub shows: Option<i64>,
}

/// Read them beside the window.
pub fn reads(shelf: Arc<Shelf>, reporter: Reporter) {
    std::thread::spawn(move || {
        let begins = std::time::Instant::now();
        let own = Chains::read(&shelf.game).map(Arc::new);
        match &own {
            Ok(_) => crate::journal::tells(&format!("chains: read in {:.0?}", begins.elapsed())),
            Err(why) => crate::journal::tells(&format!("NOT FOUND: the chains: {why}")),
        }
        reporter.tell(News::Chains(shelf, own));
    });
}

/// Work out beside the window where all of the chain *guid* stands: a large one takes seconds.
/// *number*: which question that is.
pub fn stands(
    (shelf, chains): (Arc<Shelf>, Arc<Chains>),
    (guid, added): (i64, Added),
    saved: Option<Vec<anno_files::scene::Stand>>,
    number: u32,
    reporter: Reporter,
) {
    std::thread::spawn(move || {
        let begins = std::time::Instant::now();
        let land = super::HAS_LAND.load(std::sync::atomic::Ordering::Relaxed);
        let count = saved.as_ref().map(Vec::len);
        let own = if let Some(all) = saved.filter(|_| shelf.which() == Which::Anno1800) {
            // A file may hold either complete or inland geometry, regardless
            // of the current ground switch. Never replace its saved stands.
            let full = chain_scene::for_scene(&shelf, &chains, guid, added, count);
            if full.as_ref().is_ok_and(|(w, _)| {
                w.said.iter().any(|s| s == chain_scene::NEEDS_SHORE)
                    && !anno_files::scene::is_same(&w.stands, &all)
            }) {
                chain_scene::preview(&shelf, &chains, guid, added, None, true)
            } else {
                full
            }
        } else {
            chain_scene::preview(&shelf, &chains, guid, added, count, land)
        };
        crate::journal::tells(&format!("chain {guid}: laid out in {:.0?}", begins.elapsed()));
        match &own {
            Ok((own, _)) => own.said.iter().for_each(|own| crate::journal::tells(own)),
            Err(why) => crate::journal::tells(why),
        }
        let name = chains.whole(guid).map_or_else(String::new, |own| own.own.name.clone());
        reporter.tell(News::ChainStands((number, shelf, name, own)));
    });
}

/// "2", "0.5", "1.33".
fn short(many: f64) -> String {
    let own = format!("{many:.2}");
    own.trim_end_matches('0').trim_end_matches('.').into()
}

fn percent(own: f64) -> String {
    format!("{} %", short(own * 100.0))
}

fn name(own: &Stage) -> String {
    match own.building.name.as_str() {
        "" => format!("GUID {}", own.building.guid),
        own => own.into(),
    }
}

/// The *rows* under the one at *row* by the stages under *stage*: a search can have left some rows
/// out, and a building can stand in a chain twice.
fn pairs(
    rows: &[Branch],
    stages: &[Stage],
    (row, stage): (usize, usize),
    found: &mut Vec<(usize, usize)>,
) {
    found.push((row, stage));
    let from = (0..stages.len()).filter(|own| stages[*own].next == Some(stage));
    let mut from: Vec<usize> = from.collect();
    let mut at = row + 1;
    while at < rows[row].ends {
        let is_it = |own: &usize| stages[*own].building.guid == rows[at].guid;
        if let Some(own) = from.iter().position(is_it) {
            pairs(rows, stages, (at, from.remove(own)), found);
        }
        at = rows[at].ends;
    }
}

/// What a stage says of itself, below its name.
fn more(own: &Stage, last: &str) -> String {
    let mut told = match own.many {
        _ if own.next.is_none() => String::new(),
        Some(many) => format!("\n{} of it for one {last}.", short(many)),
        None => "\nHow many it needs is not known: a module makes or takes the goods, or the data \
                 names no amount."
            .into(),
    };
    let speed = own.speed;
    if speed.productivity != 1.0 {
        told += &format!("\nIt works at {}.", percent(speed.productivity));
    }
    if speed.extra > 0.0 {
        told += &format!("\n{} more of its good in each cycle.", short(speed.extra));
    }
    if own.helps.needs_power {
        told += "\nIt stands still without electricity.";
    }
    told
}

/// Of the chain at *row* of these *rows*. *known*: None while it is being read.
pub fn counted(
    (rows, row): (&[Branch], usize),
    which: Which,
    known: Option<&Result<Arc<Chains>, String>>,
    added: Added,
) -> Counted {
    let says = |note: &str, hint: &str| Counted {
        note: note.into(),
        hint: hint.into(),
        ..Counted::default()
    };
    let chains = match known {
        None => return says("counting how many it needs…", ""),
        Some(Err(why)) => return says("how many it needs is not known", why),
        Some(Ok(own)) => own,
    };
    let own = chains.whole_with(rows[row].guid, added);
    let shows = Some(rows[row].guid);
    own.map_or_else(Counted::default, |own| Counted {
        shows,
        ..of(&own, (rows, row), which, added)
    })
}

fn of(chain: &Chain, (rows, row): (&[Branch], usize), which: Which, added: Added) -> Counted {
    let stages = &chain.stages;
    let Some(last) = stages.iter().position(|own| own.next.is_none()) else {
        return Counted::default();
    };
    let called = name(&stages[last]);
    let first = (row + 1..rows[row].ends).find(|own| {
        rows[*own].is == What::Building && rows[*own].guid == stages[last].building.guid
    });
    let mut found = Vec::new();
    if let Some(first) = first {
        pairs(rows, stages, (first, last), &mut found);
    }
    let many = found.into_iter().map(|(row, own)| {
        let own = &stages[own];
        (row, own.many.map_or_else(|| "?".into(), short), more(own, &called))
    });
    let switches = ALL.into_iter().filter_map(|(adds, name)| {
        let mut helped: Vec<String> = Vec::new();
        for own in stages.iter().filter(|own| adds.helps(own)).map(self::name) {
            if !helped.contains(&own) {
                helped.push(own);
            }
        }
        let helps = helped.join(", ");
        let hint = format!("Beside every building here that has a use for it: {helps}.");
        (!helped.is_empty()).then(|| Switch { adds, name, is_on: adds.is_in(added), hint })
    });
    let usual = "All modules are built, all of the ground is free, and no items are used. ";
    let hint = match which {
        Which::Anno1800 => {
            "The switches add what makes a building faster, where one here has a \
                            use for it."
        }
        Which::Anno117 => {
            "Silos and what else makes a building faster are not offered for Anno 117: how its \
             program counts them is not known here."
        }
    };
    Counted {
        note: format!("How many for one {called}"),
        hint: format!("{usual}{hint}"),
        switches: switches.collect(),
        many: many.collect(),
        shows: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_short() {
        assert_eq!([2.0, 0.5, 4.0 / 3.0, 10.0].map(short), ["2", "0.5", "1.33", "10"]);
        assert_eq!(percent(3.0), "300 %");
    }

    #[test]
    fn a_switch_turns_only_itself() {
        for (adds, _) in ALL {
            let on = adds.turns(Added::default());
            let is_on = ALL.map(|own| own.0.is_in(on));
            assert_eq!(is_on, ALL.map(|own| own.0 == adds));
            assert_eq!(adds.turns(on), Added::default());
        }
    }

    /// The scene of each chain has the pieces of its streets: more than without them.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn a_chain_has_its_streets() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let chains = Chains::read(&shelf.game).unwrap();
            let rows = super::super::build_menu::rows(&chains.menu.regions[0]);
            let own = rows.iter().find(|own| own.is == What::Chain).unwrap();
            let read = chain_scene::with_streets(&shelf, &chains, own.guid, Added::default());
            let (whole, laid) = read.unwrap();
            assert!(!laid.is_empty(), "{}", own.name);
            let many = |streets: &Laid| {
                let own = shelf.scene_on(&whole.stands, streets, &[], Default::default()).unwrap();
                (own.streets.len(), own.blocks.len())
            };
            let (with, without) = (many(&laid), many(&Laid::new()));
            println!("{}: {} tiles, {with:?} with, {without:?} without", own.name, laid.len());
            assert!(with.0 > without.0 || with.1 > without.1);
        }
    }

    /// Every icon of every chain has its number, and the switches change some of them.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn every_building_of_a_chain_is_counted() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let which = shelf.which();
            let own = Ok(Arc::new(Chains::read(&shelf.game).unwrap()));
            let chains = own.as_ref().unwrap();
            let (mut all, mut icons, mut unknown, mut switched) = (0, 0, 0, 0);
            for region in &chains.menu.regions {
                let rows = super::super::build_menu::rows(region);
                for row in (0..rows.len()).filter(|own| rows[*own].is == What::Chain) {
                    let of = |added| counted((&rows, row), which, Some(&own), added);
                    let usual = of(Added::default());
                    let is_step = |own: &&Branch| own.is == What::Building;
                    let helpers = (row + 1..rows[row].ends)
                        .filter(|own| rows[*own].is == What::Helper)
                        .map(|own| rows[own].ends - own - 1);
                    let steps = rows[row + 1..rows[row].ends].iter().filter(is_step).count();
                    assert_eq!(
                        usual.many.len(),
                        steps - helpers.sum::<usize>(),
                        "{}",
                        rows[row].name
                    );
                    all += 1;
                    icons += usual.many.len();
                    unknown += usual.many.iter().filter(|own| own.1 == "?").count();
                    for one in &usual.switches {
                        let with = of(one.adds.turns(Added::default()));
                        assert_ne!(with.many, usual.many, "{} {}", rows[row].name, one.name);
                        switched += 1;
                    }
                    assert!(which == Which::Anno1800 || usual.switches.is_empty());
                    let told = usual.many.iter().map(|own| (&rows[own.0].name, &own.1));
                    println!("{}: {:?}", rows[row].name, told.collect::<Vec<_>>());
                }
            }
            println!("{which:?}: {all} chains, {icons} icons, {unknown} ?, {switched} switches");
            assert!(all > 0 && icons > all);
        }
    }
}
