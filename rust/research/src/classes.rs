//! The tables of functions in an exe, one for each class: which code names them, which are alike, and in which slots
//! they differ.
use std::collections::BTreeMap;

use crate::exe::{Exe, number};
use crate::leads;

/// So many functions two classes of one family have in common at least, and this part of the smaller one.
const SHARED: usize = 2;
const PART: f64 = 0.4;

pub struct Table {
    pub address: u64,
    /// The instructions that name it: of the functions that make or end such an object.
    pub named: Vec<u64>,
    pub slots: Vec<u64>,
}

/// All tables that code names, by address. One ends where the next begins, or at what is no function.
pub fn all(exe: &Exe) -> Vec<Table> {
    let data = &exe.data;
    let found = exe.search(true, |range, section| {
        let end = range.end.min((section.offset + section.size).min(data.len()).saturating_sub(3));
        // lea register, [rip + distance]
        let is_named = |&at: &usize| {
            data[at - 1] & 0xC7 == 0x05 && data[at - 2] == 0x8D && data[at - 3] & 0xFB == 0x48
        };
        (range.start.max(section.offset + 3)..end)
            .filter(is_named)
            .filter_map(|at| {
                let address = section.start + (at - section.offset) as u64;
                let (first, there) = leads::target(data, at, address)?;
                (there % 8 == 0 && slot(exe, there).is_some())
                    .then(|| (there, address - (at - first) as u64))
            })
            .collect()
    });
    let mut named: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    found.into_iter().for_each(|(table, place)| named.entry(table).or_default().push(place));
    let ends: Vec<u64> = named.keys().skip(1).copied().chain([u64::MAX]).collect();
    let slots = |from: u64, end: u64| -> Vec<u64> {
        (from..end).step_by(8).map_while(|own| slot(exe, own)).collect()
    };
    let one = |((address, named), end)| Table { address, named, slots: slots(address, end) };
    named.into_iter().zip(ends).map(one).collect()
}

/// The function that is named at *address* of the data.
fn slot(exe: &Exe, address: u64) -> Option<u64> {
    if exe.in_code(address) {
        return None;
    }
    let own = number(&exe.data, exe.offset(address)?).map(u64::from_le_bytes)?;
    exe.in_code(own).then_some(own)
}

/// The tables that have many functions of *own* at the same places, the most alike first, with how many.
pub fn family<'a>(all: &'a [Table], own: &Table) -> Vec<(&'a Table, usize)> {
    let same =
        |other: &Table| own.slots.iter().zip(&other.slots).filter(|two| two.0 == two.1).count();
    let mut found: Vec<_> = all
        .iter()
        .filter(|other| other.address != own.address)
        .map(|other| (other, same(other)))
        .filter(|(other, same)| {
            let least = own.slots.len().min(other.slots.len()) as f64 * PART;
            *same >= SHARED && *same as f64 >= least
        })
        .collect();
    found.sort_by_key(|(other, same)| (std::cmp::Reverse(*same), other.address));
    found
}

/// The places in which the *tables* do not have the same function, with what each has there. They go as far as the
/// shortest of them.
pub fn differing(tables: &[&Table]) -> Vec<(usize, Vec<u64>)> {
    let size = tables.iter().map(|own| own.slots.len()).min().unwrap_or(0);
    let row = |at: usize| (at, tables.iter().map(|own| own.slots[at]).collect::<Vec<_>>());
    (0..size).map(row).filter(|(_, own)| own.iter().any(|one| *one != own[0])).collect()
}

#[cfg(test)]
mod tests {
    use super::{Table, differing, family};

    fn table(address: u64, slots: &[u64]) -> Table {
        Table { address, named: vec![], slots: slots.to_vec() }
    }

    #[test]
    fn a_family_shares_its_places() {
        let all = [
            table(8, &[1, 2, 3, 4]),
            table(16, &[9, 2, 3, 4]),
            table(24, &[2, 1, 4, 3]),
            table(32, &[1, 2, 7]),
        ];
        let found: Vec<_> =
            family(&all, &all[0]).iter().map(|own| (own.0.address, own.1)).collect();
        assert_eq!(found, [(16, 3), (32, 2)]);
        let rows = differing(&[&all[0], &all[1], &all[3]]);
        assert_eq!(rows, [(0, vec![1, 9, 1]), (2, vec![3, 3, 7])]);
    }
}
