//! Who calls a function, and with what: of each function that calls it directly, the line of
//! its short form with the call. One answer in place of one search per caller.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::thread;

use crate::brief;
use crate::calls::Calls;
use crate::code;
use crate::consumers;
use crate::exe::Exe;

const AT_ONCE: usize = 8;
const FEW: usize = 3; // lines of a field when several are told

/// What stands between the brackets of the call in a *line*, argument by argument.
fn given<'a>(line: &'a str, target: &str) -> Option<Vec<&'a str>> {
    let from = line.find(target)? + target.len();
    let (mut depth, mut is_text, mut begin) = (0_usize, false, from);
    let mut all = Vec::new();
    for (at, own) in line[from..].char_indices() {
        let at = from + at;
        match own {
            '"' => is_text = !is_text,
            _ if is_text => {}
            '(' | '[' | '{' => depth += 1,
            ',' if depth == 0 => {
                all.push(line[begin..at].trim());
                begin = at + 1;
            }
            ')' | ']' | '}' if depth > 0 => depth -= 1,
            ')' => {
                all.push(line[begin..at].trim());
                all.retain(|own| !own.is_empty());
                return Some(all);
            }
            _ => {}
        }
    }
    None
}

/// All direct calls of *target*, put together by what they hand over as argument number *at*, from 1 on.
pub fn by(exe: &Exe, target: u64, at: usize) -> Result<String, String> {
    if !exe.in_code(target) {
        return Err(format!("{target:#x}: not in the code"));
    }
    let wanted = format!("{target:#x}(");
    let (callers, found) = all(exe, target, usize::MAX);
    let mut by: BTreeMap<(bool, i64, String), Vec<String>> = BTreeMap::new();
    let mut lost = Vec::new();
    for (caller, lines) in &found {
        for line in lines {
            let own = given(line, &wanted);
            let Some(own) = own.as_ref().and_then(|own| own.get(at.checked_sub(1)?)) else {
                lost.push(format!("{caller:#x}"));
                continue;
            };
            // The place of the call stands before it; that of a longer formula can be another one.
            let place = line.split_whitespace().next().unwrap_or_default();
            let number = constant(own);
            let key = (number.is_none(), number.unwrap_or(0), (*own).to_owned());
            by.entry(key).or_default().push(format!("{place} in {caller:#x}"));
        }
    }
    let calls: usize = by.values().map(Vec::len).sum();
    let mut told = format!(
        "{target:#x} is called directly from {callers} functions, {calls} calls read; by argument {at}:\n"
    );
    for ((.., own), places) in &by {
        let _ = writeln!(told, "{own}: {} calls: {}", places.len(), places.join(", "));
    }
    if !lost.is_empty() {
        let _ = writeln!(told, "without argument {at} in their short form: {}", lost.join(", "));
    }
    Ok(told)
}

/// The number that is written there, also with what it means behind it: `1000 (0x3e8)`.
fn constant(text: &str) -> Option<i64> {
    let own = text.split_whitespace().next()?;
    let (sign, digits) = own.strip_prefix('-').map_or((1, own), |own| (-1, own));
    let number = match digits.strip_prefix("0x") {
        Some(own) => i64::from_str_radix(own, 16).ok(),
        None => digits.parse().ok(),
    };
    number.map(|own| sign * own)
}

/// The lines of *caller*'s short form that call *target*; without any, why.
fn lines(exe: &Exe, caller: u64, target: u64) -> Vec<String> {
    let wanted = format!("{target:#x}(");
    let told = brief::lines(exe, caller);
    let found: Vec<String> = told
        .lines()
        .filter(|line| line.contains(&wanted))
        .map(|line| line.trim_end().to_owned())
        .collect();
    if found.is_empty() {
        return vec!["  its short form has no line with the call: look with `code`".into()];
    }
    found
}

/// How many functions call *target*, and the lines of the first *limit* of them.
fn all(exe: &Exe, target: u64, limit: usize) -> (usize, Vec<(u64, Vec<String>)>) {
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
    (callers.len(), found)
}

/// The direct calls of the function at *target*, at most *limit* calling functions.
pub fn told(exe: &Exe, target: u64, limit: usize) -> Result<String, String> {
    if !exe.in_code(target) {
        return Err(format!("{target:#x}: not in the code"));
    }
    let uses = code::code_refs(exe, target);
    let (callers, found) = all(exe, target, limit);
    let shown = found.len();
    let mut told = format!("{target:#x} is called directly from {callers} functions\n");
    for (caller, lines) in found {
        let _ = writeln!(told, "in {caller:#x}:");
        for line in lines {
            let _ = writeln!(told, "{line}");
        }
    }
    if callers > shown {
        let _ = writeln!(told, "{} more not shown (--limit)", callers - shown);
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

/// What the callers of *target* do with what it gives back: by field of it, who reads and writes it, and with which
/// numbers it is compared. *field*: only that one, with each line.
pub fn uses(exe: &Exe, target: u64, field: Option<i64>, limit: usize) -> Result<String, String> {
    if !exe.in_code(target) {
        return Err(format!("{target:#x}: not in the code"));
    }
    let found = consumers::of(exe, &Calls::of(exe), &[target]);
    let mut told = format!(
        "what {target:#x} gives back is followed through {} functions\n",
        found.functions.len()
    );
    let mut by: BTreeMap<i64, Vec<&consumers::Use>> = BTreeMap::new();
    for own in found.uses.iter().filter(|own| field.is_none_or(|field| own.field == field)) {
        by.entry(own.field).or_default().push(own);
    }
    if by.is_empty() {
        told += "no field of it is used where this way sees\n";
    }
    let places = by.values().flatten().map(|own| (own.function, own.at)).collect();
    let lines = consumers::lines(exe, &places);
    for (field, all) in &by {
        let functions: BTreeSet<u64> = all.iter().map(|own| own.function).collect();
        let writes = all.iter().filter(|own| own.what == consumers::What::Writes).count();
        let _ = write!(told, "+{field:#x}: {} functions, {writes} writes", functions.len());
        let mut with: BTreeMap<String, usize> = BTreeMap::new();
        for own in all {
            let line = lines.get(&(own.function, own.at)).map_or("", |own| own);
            compared(line, *field).into_iter().for_each(|own| *with.entry(own).or_default() += 1);
        }
        let with: Vec<String> = with.iter().map(|own| format!("{} ({})", own.0, own.1)).collect();
        if !with.is_empty() {
            let _ = write!(told, "; compared {}", with.join(", "));
        }
        told.push('\n');
        let most = if by.len() == 1 { limit } else { FEW };
        for own in all.iter().take(most) {
            let line = lines.get(&(own.function, own.at)).map_or("", |own| own);
            let _ = writeln!(
                told,
                "  {:#x} in {:#x} {}: {}",
                own.at,
                own.function,
                own.what.said(),
                consumers::cut(line)
            );
        }
        if all.len() > most {
            let _ = writeln!(told, "  and {} more (--field {field:#x})", all.len() - most);
        }
    }
    let mut lost: BTreeMap<&str, usize> = BTreeMap::new();
    found.lost.iter().for_each(|own| *lost.entry(own.0.said()).or_default() += 1);
    for (why, count) in lost {
        let _ = writeln!(told, "not followed, {why}: {count} places");
    }
    Ok(told)
}

/// The numbers that the field is compared with in the condition of a *line*: `== 1`.
fn compared(line: &str, field: i64) -> Vec<String> {
    let Some((condition, _)) = line.strip_prefix("if ").and_then(|own| own.split_once(" goto"))
    else {
        return Vec::new();
    };
    let place = if field == 0 { "]".into() } else { format!(" + {}]", plain(field)) };
    let behind = condition.split(place.as_str()).skip(1);
    let one = |own: &str| {
        // A name in braces can stand between the place and what follows.
        let own =
            own.strip_prefix('{').and_then(|own| own.split_once('}')).map_or(own, |own| own.1);
        let mut words = own.trim().split(' ');
        let (how, with) = (words.next()?, words.next()?);
        let is_how = how.starts_with(['=', '!', '<', '>']);
        let with = with.trim_end_matches(')');
        (is_how && with.parse::<f64>().is_ok()).then(|| format!("{how} {with}"))
    };
    behind.filter_map(one).collect()
}

/// As the short form writes a distance: small ones without `0x`.
fn plain(field: i64) -> String {
    if field < 10 { field.to_string() } else { format!("{field:#x}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_call_hands_over() {
        let line =
            "0x140001000  r1 = 0x140002000(f(a, 1), 25 (0x19), \"b, c\"@0x145)   ; notes: (x, y)";
        let own = given(line, "0x140002000(").unwrap();
        assert_eq!(own, ["f(a, 1)", "25 (0x19)", "\"b, c\"@0x145"]);
        assert_eq!([constant(own[0]), constant(own[1])], [None, Some(25)]);
        assert!(given("0x1 0x140002000()", "0x140002000(").unwrap().is_empty());
    }

    #[test]
    fn the_numbers_of_a_comparison_are_taken() {
        let line = "if i[r1 + 0x10] == 1 goto 0x140";
        assert_eq!(compared(line, 0x10), ["== 1"]);
        assert_eq!(compared(line, 0x14), Vec::<String>::new());
        let named = "if f[r2 + 0x64]{Walking.Wind} >u 2 goto 0x140 with v1 = i[r1 + 0x64]";
        assert_eq!(compared(named, 0x64), [">u 2"]);
        assert!(compared("t1 = i[r1 + 0x10]", 0x10).is_empty());
    }
}
