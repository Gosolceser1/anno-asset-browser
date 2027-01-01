//! Every direct call of an exe at once, by what is called: one look through the code in place of one for each question.
use std::collections::BTreeSet;

use crate::exe::{Exe, number};

/// The called function and the place of the call, in order.
pub struct Calls(Vec<(u64, u64)>);

impl Calls {
    pub fn of(exe: &Exe) -> Self {
        let mut all = exe.search(true, |range, section| {
            let data = &exe.data;
            let one = |at: usize| {
                let far = i32::from_le_bytes(number(data, at + 1)?);
                let address = section.start + (at - section.offset) as u64;
                let target = (address + 5).wrapping_add_signed(far.into());
                exe.in_code(target).then_some((target, address))
            };
            range.filter(|at| data[*at] == 0xE8).filter_map(one).collect()
        });
        all.sort_unstable();
        Self(all)
    }

    /// Where *target* is called.
    pub fn sites(&self, target: u64) -> impl Iterator<Item = u64> + '_ {
        let first = self.0.partition_point(|own| own.0 < target);
        self.0[first..].iter().take_while(move |own| own.0 == target).map(|own| own.1)
    }

    /// The functions that call it.
    pub fn callers(&self, exe: &Exe, target: u64) -> BTreeSet<u64> {
        self.sites(target).map(|own| exe.owner(own)).collect()
    }
}
