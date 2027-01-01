//! Functions that use several fields through one register, in any width: three numbers of a group stand beside each other
//! where they are used, and rarely elsewhere.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::thread;

use crate::consumers;
use crate::decode::Operand;
use crate::exe::Exe;
use crate::flow;

const RSP: u8 = 4;

/// The places in the function at *start* that use *all* offsets through one register.
fn places(exe: &Exe, start: u64, all: &BTreeSet<i32>) -> BTreeSet<u64> {
    // Most functions do not even have the bytes of every offset in them.
    let has = |offset: &i32| {
        exe.whole_function(start).iter().any(|(low, high)| {
            let Some(at) = exe.offset(*low) else { return false };
            let code = &exe.data[at..(at + (high - low) as usize).min(exe.data.len())];
            match i8::try_from(*offset) {
                Ok(own) => code.contains(&(own as u8)),
                Err(_) => code.windows(4).any(|own| own == offset.to_le_bytes()),
            }
        })
    };
    if !all.iter().all(has) {
        return BTreeSet::new();
    }
    let mut by: BTreeMap<u8, BTreeMap<i32, BTreeSet<u64>>> = BTreeMap::new();
    for (at, own) in flow::instructions(exe, start) {
        if let Some(Operand::Memory(place)) = own.place
            && let Some(base) = place.base.filter(|own| *own != RSP)
            && all.contains(&place.offset)
        {
            by.entry(base).or_default().entry(place.offset).or_default().insert(at);
        }
    }
    let whole = by.into_values().filter(|own| own.len() == all.len());
    whole.flat_map(|own| own.into_values().flatten()).collect()
}

/// *within*: only functions that begin there.
pub fn told(exe: &Exe, offsets: &[i32], within: Option<(u64, u64)>, limit: usize) -> String {
    let all: BTreeSet<i32> = offsets.iter().copied().collect();
    let is_in = |own: &u64| within.is_none_or(|(low, high)| (low..high).contains(own));
    let starts: BTreeSet<u64> = exe.starts().into_iter().filter(is_in).collect();
    let starts: Vec<u64> = starts.into_iter().collect();
    let cores = thread::available_parallelism().map_or(1, |own| own.get());
    let one = |own: &u64| Some((*own, places(exe, *own, &all))).filter(|own| !own.1.is_empty());
    let found: Vec<(u64, BTreeSet<u64>)> = thread::scope(|scope| {
        let parts: Vec<_> = starts
            .chunks(starts.len().div_ceil(cores).max(1))
            .map(|part| scope.spawn(move || part.iter().filter_map(one).collect::<Vec<_>>()))
            .collect();
        parts.into_iter().flat_map(|own| own.join().unwrap_or_default()).collect()
    });
    let shown = &found[..found.len().min(limit)];
    let wanted = shown.iter().flat_map(|own| own.1.iter().map(|at| (own.0, *at))).collect();
    let lines = consumers::lines(exe, &wanted);
    let mut told = String::new();
    for (function, places) in shown {
        let _ = writeln!(told, "in {function:#x}:");
        let own: BTreeMap<&str, u64> = places
            .iter()
            .rev()
            .filter_map(|at| Some((&**lines.get(&(*function, *at))?, *at)))
            .collect();
        let mut own: Vec<_> = own.into_iter().collect();
        own.sort_by_key(|own| own.1);
        for (line, at) in own {
            let _ = writeln!(told, "  {at:#x}  {}", consumers::cut(line));
        }
    }
    let more = found.len() - shown.len();
    let more = if more > 0 { format!(", {more} not shown (--limit)") } else { String::new() };
    let _ = writeln!(
        told,
        "{} functions of {} use all of them through one register{more}. Between two uses the register can hold \
         another thing: look with `short`",
        found.len(),
        starts.len()
    );
    told
}
