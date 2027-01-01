//! A name that stands for a number: the tables of names in an exe, where the place in the table is the number, and
//! beside it the list that the game ships (datasets.xml).
use std::fmt::Write as _;

use anno_files::cfg::Node;

use crate::code::uses_in;
use crate::exe::{Exe, number};
use crate::flow;
use crate::tags;

const LONGEST: usize = 1024; // names of one table
const SIZE: u64 = 8; // of a pointer
const SHOWN: usize = 60; // names of a table that are told
const READERS: usize = 6; // functions that are told for a table

/// One table of names.
#[derive(Debug, PartialEq)]
struct Table {
    at: u64,
    names: Vec<String>,
    /// The places in the code that take its address.
    users: Vec<u64>,
}

/// The name that a pointer at *at* leads to.
fn named(exe: &Exe, at: u64) -> Option<String> {
    let to = u64::from_le_bytes(number(&exe.data, exe.offset(at)?)?);
    word(exe, to)
}

/// The name that stands at *to*: letters, digits and what joins them, up to a zero.
fn word(exe: &Exe, to: u64) -> Option<String> {
    let from = exe.data.get(exe.offset(to)?..)?;
    let own = &from[..from.iter().take(LONGEST).position(|own| *own == 0)?];
    let is_name = |own: &u8| own.is_ascii_alphanumeric() || b"_ -".contains(own);
    (!own.is_empty() && own.iter().all(is_name)).then(|| String::from_utf8_lossy(own).into_owned())
}

/// The tables that hold the text at *name*: each begins at the nearest place before it whose address the code takes.
fn tables(exe: &Exe, name: u64) -> Vec<Table> {
    let mut found: Vec<Table> = Vec::new();
    for at in exe.find(&name.to_le_bytes(), false) {
        if at % SIZE != 0 || found.iter().any(|own| (own.at..own.end()).contains(&at)) {
            continue;
        }
        let back = (0..LONGEST as u64).map_while(|own| {
            let own = at.checked_sub(own * SIZE)?;
            named(exe, own).map(|_| own)
        });
        let first = back.last().unwrap_or(at);
        let taken = uses_in(exe, first..at + 1);
        let taken = taken.into_iter().filter(|own| (at - own.0) % SIZE == 0);
        let taken: Vec<(u64, u64)> = taken.collect();
        let Some(start) = taken.iter().map(|own| own.0).max() else { continue };
        let users = taken.iter().filter(|own| own.0 == start).map(|own| own.1).collect();
        let names = (0..LONGEST as u64).map_while(|own| named(exe, start + own * SIZE)).collect();
        found.push(Table { at: start, names, users });
    }
    found
}

impl Table {
    fn end(&self) -> u64 {
        self.at + self.names.len() as u64 * SIZE
    }

    fn place(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|own| own.eq_ignore_ascii_case(name))
    }
}

/// The last tag that the function asks for before *site*, and the field it stores the answer in, when that is plain.
fn tag_before(exe: &Exe, function: u64, site: u64) -> Option<String> {
    let mut last = None;
    for (at, code) in flow::instructions(exe, function) {
        if at >= site {
            break;
        }
        if (code.map, code.opcode) == (0, 0x8D)
            && let Some(place) = exe.offset(at)
            && let Some(to) = tags::taken(exe, place, at)
            && let Some(own) = word(exe, to)
        {
            last = Some(own);
        }
    }
    last
}

/// A list of the game's file: its name, its number, and each name with its number.
#[derive(Debug, PartialEq)]
struct Shipped {
    name: String,
    id: String,
    all: Vec<(i64, String)>,
}

/// The lists that hold *name*. A name without a number has the next one after that before it.
fn shipped(own: &Node, name: &str, to: &mut Vec<Shipped>) {
    for one in &own.children {
        if one.name != "dataset" {
            shipped(one, name, to);
            continue;
        }
        let mut next = 0;
        let mut all = Vec::new();
        let items = one.children.iter().filter(|own| own.name == "items");
        for item in items.flat_map(|own| &own.children) {
            let id = item.value("id").trim().parse().unwrap_or(next);
            next = id + 1;
            all.push((id, item.value("name").trim().to_owned()));
        }
        if all.iter().any(|own| own.1.eq_ignore_ascii_case(name)) {
            let text = |own: &str| one.value(own).trim().to_owned();
            to.push(Shipped { name: text("name"), id: text("id"), all });
        }
    }
}

/// Where a table and a list say something else. Empty: they agree on every number that both have.
fn differ(table: &Table, list: &Shipped) -> Vec<String> {
    let of = |own: &(i64, String)| {
        let there = usize::try_from(own.0).ok().and_then(|at| table.names.get(at));
        let is_same = there.is_some_and(|there| there.eq_ignore_ascii_case(&own.1));
        (!is_same).then(|| {
            let there = there.map_or("nothing", |own| own.as_str());
            format!("{} is {} in the list and {there} in the table", own.0, own.1)
        })
    };
    list.all.iter().filter_map(of).collect()
}

fn listed(all: impl Iterator<Item = (i64, String)>) -> String {
    let all: Vec<String> = all.map(|own| format!("{} {}", own.0, own.1)).collect();
    let more = all.len().saturating_sub(SHOWN);
    let more = if more > 0 { format!(", {more} more") } else { String::new() };
    format!("{}{more}", all[..all.len().min(SHOWN)].join(", "))
}

/// What *name*, whose text stands at these *places*, is the number of. *sets*: datasets.xml.
pub fn told(exe: &Exe, name: &str, places: &[u64], sets: Option<&Node>) -> String {
    let mut told = String::new();
    let mut lists = Vec::new();
    sets.iter().for_each(|own| shipped(own, name, &mut lists));
    let tables: Vec<Table> = places.iter().flat_map(|own| tables(exe, *own)).collect();
    for own in &tables {
        let Some(at) = own.place(name) else { continue };
        let all = own.names.iter().enumerate().map(|own| (own.0 as i64, own.1.clone()));
        let _ = writeln!(told, "  number: {name} is {at} in the table of names at {:#x}", own.at);
        let _ = writeln!(told, "      {}", listed(all));
        let mut readers: Vec<(u64, Vec<u64>)> = Vec::new();
        for site in &own.users {
            let function = exe.owner(*site);
            match readers.iter_mut().find(|own| own.0 == function) {
                Some(known) => known.1.push(*site),
                None => readers.push((function, vec![*site])),
            }
        }
        for (function, sites) in readers.iter().take(READERS) {
            let tag = tag_before(exe, *function, sites[0]);
            let tag = tag.map_or(String::new(), |own| format!(", after it asked for \"{own}\""));
            let sites: Vec<String> = sites.iter().map(|own| format!("{own:#x}")).collect();
            let _ = writeln!(told, "      taken by {function:#x} at {}{tag}", sites.join(", "));
        }
        if readers.len() > READERS {
            let _ = writeln!(told, "      and by {} functions more", readers.len() - READERS);
        }
    }
    for own in &lists {
        let at = own.all.iter().find(|own| own.1.eq_ignore_ascii_case(name)).map_or(0, |own| own.0);
        let of = if own.id.is_empty() { String::new() } else { format!(" (Id {})", own.id) };
        let _ = writeln!(told, "  number: {name} is {at} in the game's list {}{of}", own.name);
        // The table that has most of its names.
        let same =
            |table: &&Table| own.all.iter().filter(|one| table.place(&one.1).is_some()).count();
        match tables.iter().max_by_key(same).filter(|table| same(table) * 2 > own.all.len()) {
            Some(table) => {
                let differ = differ(table, own);
                if differ.is_empty() {
                    let _ = writeln!(told, "      the same as the table at {:#x}", table.at);
                } else {
                    let _ =
                        writeln!(told, "      DIFFERS from {:#x}: {}", table.at, differ.join("; "));
                }
            }
            None => {
                let _ = writeln!(told, "      {}", listed(own.all.iter().cloned()));
            }
        }
    }
    told
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETS: &str = "<DataSets><Group><Name>G</Name><DataSet><Name>Kind</Name><Id>9</Id><Items>\
        <Item><Name>Ship</Name><Id>0</Id></Item><Item><Name>Train</Name></Item>\
        <Item><Name>Cart</Name><Id>5</Id></Item></Items></DataSet></Group></DataSets>";

    fn table(names: &[&str]) -> Table {
        Table { at: 8, names: names.iter().map(|own| (*own).into()).collect(), users: vec![1] }
    }

    #[test]
    fn a_list_of_the_game_counts_on_and_is_held_against_the_table() {
        let mut found = Vec::new();
        shipped(&Node::read(SETS), "train", &mut found);
        let [own] = &*found else { panic!("{found:?}") };
        assert_eq!((&*own.name, &*own.id), ("Kind", "9"));
        assert_eq!(own.all, [(0, "Ship".into()), (1, "Train".into()), (5, "Cart".into())]);
        let mut same = table(&["Ship", "Train", "A", "B", "C", "cart"]);
        assert!(differ(&same, own).is_empty());
        assert_eq!(same.place("TRAIN"), Some(1));
        same.names.swap(0, 1);
        same.names.truncate(5);
        assert_eq!(
            differ(&same, own),
            [
                "0 is Ship in the list and Train in the table",
                "1 is Train in the list and Ship in the table",
                "5 is Cart in the list and nothing in the table"
            ]
        );
    }

    /// Train wagons are number 3 of their kind in the table of the exe and in the game's list.
    #[test]
    #[ignore = "needs the exe: ANNO_EXE"]
    fn the_kinds_of_wagons() {
        let exe = Exe::open(std::env::var("ANNO_EXE").unwrap().as_ref()).unwrap();
        let wanted = ["TrainTransporter".to_owned()];
        let places = crate::tags::names(&exe, &wanted);
        let own = told(&exe, &wanted[0], &places[&wanted[0]], None);
        println!("{own}");
        assert!(own.contains("TrainTransporter is 3 in the table of names at 0x1452d22a0"));
        assert!(own.contains("\"FeedbackType\""));
    }
}
