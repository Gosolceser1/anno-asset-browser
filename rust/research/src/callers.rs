//! Who calls a function, and with what: of each function that calls it directly, the line of
//! its short form with the call. One answer in place of one search per caller.
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::thread;

use crate::brief;
use crate::code;
use crate::exe::Exe;
use crate::notes::Notes;

const AT_ONCE: usize = 8;

/// The lines of *caller*'s short form that call *target*; without any, why.
fn lines(exe: &Exe, caller: u64, target: u64) -> Vec<String> {
    let wanted = format!("{target:#x}(");
    match brief::told(exe, caller, &Notes::default(), true) {
        Ok(told) => {
            let found: Vec<String> = told
                .lines()
                .filter(|line| line.contains(&wanted))
                .map(|line| line.trim_end().to_owned())
                .collect();
            if found.is_empty() {
                vec!["  its short form has no line with the call: look with `code`".into()]
            } else {
                found
            }
        }
        Err(why) => vec![format!("  {why}")],
    }
}

/// The direct calls of the function at *target*, at most *limit* calling functions.
pub fn told(exe: &Exe, target: u64, limit: usize) -> Result<String, String> {
    if !exe.in_code(target) {
        return Err(format!("{target:#x}: not in the code"));
    }
    let uses = code::code_refs(exe, target);
    let calls = uses.iter().filter(|own| own.1 == "call");
    let callers: BTreeSet<u64> = calls.map(|own| exe.owner(own.0)).collect();
    let shown: Vec<u64> = callers.iter().copied().take(limit).collect();
    let one = |caller: &u64| (*caller, lines(exe, *caller, target));
    let share = shown.len().div_ceil(AT_ONCE).max(1);
    let found: Vec<(u64, Vec<String>)> = thread::scope(|scope| {
        let parts: Vec<_> = shown
            .chunks(share)
            .map(|part| scope.spawn(move || part.iter().map(one).collect::<Vec<_>>()))
            .collect();
        parts.into_iter().flat_map(|part| part.join().unwrap_or_default()).collect()
    });
    let mut told = format!("{target:#x} is called directly from {} functions\n", callers.len());
    for (caller, lines) in found {
        let _ = writeln!(told, "in {caller:#x}:");
        for line in lines {
            let _ = writeln!(told, "{line}");
        }
    }
    if callers.len() > shown.len() {
        let _ = writeln!(told, "{} more not shown (--limit)", callers.len() - shown.len());
    }
    let others = uses.len() - uses.iter().filter(|own| own.1 == "call").count();
    let tables = exe.find(&target.to_le_bytes(), false).len();
    let _ = writeln!(
        told,
        "the names in a line (t1, v2, r3) are those of that caller: `short <caller>` tells them. \
         Not here: {others} other uses of its address in the code, {tables} places in tables \
         (calls through a table: `refs`, `slots`)"
    );
    Ok(told)
}
