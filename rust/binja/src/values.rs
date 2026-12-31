//! What is handed over, read, written and set, followed through Binary Ninja's medium level form.
use crate::code::{called, calling};
use crate::job::{Answer, Ask, number};
use crate::medium::{Medium, Part, op};
use crate::view::Func;
use std::collections::BTreeMap;

const STEPS: usize = 64;

/// A part in words: its number with the meaning, else the text and the numbers that it can have.
fn described(ask: &Ask, medium: &Medium, part: Part) -> String {
    if let Some(value) = medium.constant(part) {
        return format!("{value:#x} {}", ask.exe.meaning(value)).trim_end().to_string();
    }
    let choices = medium.choices(part);
    format!("{} {choices}", medium.words(part)).trim_end().to_string()
}

/// What the call at *at* hands over, or None where the form has no such call.
fn handed(ask: &Ask, function: &Func, at: u64, only: Option<usize>) -> Option<Vec<String>> {
    let medium = Medium::of(function)?;
    let (_, parts) = medium
        .instructions()
        .filter(|(_, one)| one.is.address == at)
        .find_map(|(_, one)| medium.call(one))?;
    Some(
        parts
            .into_iter()
            .enumerate()
            .filter(|(place, _)| only.is_none_or(|only| only == *place))
            .map(|(place, part)| format!("{place}: {}", described(ask, &medium, part)))
            .collect(),
    )
}

pub fn args(ask: &Ask) -> Answer {
    let function = ask.function(ask.first("ADDRESS")?)?;
    let only = ask.option("only").map(number).transpose()?.map(|one| one as usize);
    let calls = calling(&ask.exe, &function);
    let mut told = vec![format!("{}: {} places", function.label(), calls.len())];
    for (from, at) in &calls {
        ask.tell(&format!("call at {at:#x}"))?;
        told.push(format!("{at:#x} in {}", from.label()));
        match handed(ask, from, *at, only) {
            Some(parts) => told.extend(parts.into_iter().map(|one| format!("    {one}"))),
            None => told
                .push("    not a call in this form (a stored address, or no analysis)".to_string()),
        }
    }
    Ok(told.join("\n"))
}

fn origins(ask: &Ask, medium: &Medium, part: Part) -> Vec<String> {
    const CALLERS: usize = 6;
    let mut told = Vec::new();
    for source in medium.sources(part, STEPS) {
        told.push(format!("{}: {}", source.kind, source.trail));
        let Some(place) = source.parameter else { continue };
        let calls = calling(&ask.exe, medium.function);
        for (from, at) in calls.iter().take(CALLERS) {
            let words = handed(ask, from, *at, Some(place)).unwrap_or_default();
            told.push(format!(
                "    handed over at {at:#x} in {}: {}",
                from.label(),
                words.join(" ")
            ));
        }
        if calls.len() > CALLERS {
            told.push(format!("    and {} more places", calls.len() - CALLERS));
        } else if calls.is_empty() {
            told.push("    nobody calls it directly: a table or a jump".to_string());
        }
    }
    told
}

fn conditions(medium: &Medium, instruction: u64) -> Vec<String> {
    let needed = medium.needed(instruction).into_iter();
    needed
        .map(|(condition, side, at)| format!("only where {condition} is {side} @{at:#x}"))
        .collect()
}

pub fn value(ask: &Ask) -> Answer {
    let at = ask.address(ask.first("ADDRESS")?)?;
    let function = ask.exe.holding(at).ok_or_else(|| format!("no function has {at:#x}"))?;
    let medium = Medium::of(&function).ok_or("the analysis has no such form of this function")?;
    let mut told = vec![function.label()];
    for (place, one) in medium.instructions().filter(|(_, one)| one.is.address == at) {
        told.push(medium.words(one));
        let parts = match (medium.stored(one), medium.call(one)) {
            (Some(stored), _) => vec![stored],
            (_, Some((_, parts))) => parts,
            _ => medium.inside(one),
        };
        for (number, part) in parts.into_iter().enumerate() {
            told.push(format!("  part {number}: {}", described(ask, &medium, part)));
            told.extend(origins(ask, &medium, part).into_iter().map(|line| format!("    {line}")));
        }
        told.extend(conditions(&medium, place).into_iter().map(|line| format!("  {line}")));
    }
    if told.len() == 1 {
        return Err(format!(
            "{at:#x}: no instruction of this form comes from there; see text level=ssa"
        ));
    }
    Ok(told.join("\n"))
}

/// The functions around one: those that call it and those that it calls, up to `depth=`.
fn around(ask: &Ask, words: &str) -> Result<Vec<Func>, String> {
    let mut found = BTreeMap::new();
    let mut next = vec![ask.function(words)?];
    for depth in 0..=ask.count("depth", 1)? {
        let mut more = Vec::new();
        for function in next {
            if found.contains_key(&function.start()) {
                continue;
            }
            ask.tell(&format!("step {depth}, {} functions", found.len()))?;
            let near = calling(&ask.exe, &function).into_iter().chain(called(&ask.exe, &function));
            more.extend(near.map(|(one, _)| one));
            found.insert(function.start(), function);
        }
        next = more;
    }
    Ok(found.into_values().collect())
}

pub fn field(ask: &Ask) -> Answer {
    let offsets =
        ask.each("OFFSET")?.iter().map(|one| number(one)).collect::<Result<Vec<_>, _>>()?;
    let writes = ask.option("writes").is_some();
    let functions = match ask.option("of") {
        Some(words) => around(ask, words)?,
        None => ask.functions()?,
    };
    let (mut told, mut unread) = (Vec::new(), 0);
    ask.over(&functions, |function| {
        let Some(medium) = Medium::of(function) else {
            unread += 1;
            return Ok(());
        };
        for (number, one) in medium.instructions() {
            for part in medium.all(one) {
                let Some((base, offset)) = medium.place(part) else { continue };
                let stored = medium.stored(part);
                if !offsets.contains(&(offset as u64)) || writes && stored.is_none() {
                    continue;
                }
                let whose = match medium.parameter(base) {
                    Some(place) => format!("parameter {place}"),
                    None => medium.words(base),
                };
                told.push(format!(
                    "{:#x}\t{}\t{} {} bytes at +{offset:#x} of {whose}\t{}",
                    part.is.address,
                    function.label(),
                    if stored.is_some() { "writes" } else { "reads" },
                    part.is.size,
                    medium.words(one)
                ));
                if let (Some(stored), true) = (stored, writes) {
                    told.extend(
                        origins(ask, &medium, stored).into_iter().map(|line| format!("    {line}")),
                    );
                    told.extend(
                        conditions(&medium, number).into_iter().map(|line| format!("    {line}")),
                    );
                }
            }
        }
        Ok(())
    })?;
    Ok(format!("{} functions, {unread} without this form\n{}", functions.len(), told.join("\n")))
}

/// Whether *value* sets one of the bits of *mask*. A number with nearly all bits is a calculation, not a flag.
fn sets(value: u64, mask: u64) -> bool {
    value & mask != 0 && value.count_ones() <= 8
}

pub fn flag(ask: &Ask) -> Answer {
    let mask = number(ask.first("MASK")?)?;
    if mask == 0 {
        return Err("a mask has at least one bit".to_string());
    }
    let at = ask.option("at").map(number).transpose()?;
    // The same bit, where only its own byte is changed.
    let byte = u64::from(mask.trailing_zeros() / 8);
    let (mut told, mut unread) = (Vec::new(), 0);
    let functions = ask.functions()?;
    ask.over(&functions, |function| {
        let Some(medium) = Medium::of(function) else {
            unread += 1;
            return Ok(());
        };
        for (_, one) in medium.instructions() {
            for part in medium.all(one).into_iter().filter(|part| part.is.operation == op::OR) {
                let Some(value) = medium.constant(medium.operand(part, 1)) else { continue };
                let to = medium.place(one).map(|(_, offset)| offset as u64);
                let whole = sets(value, mask) && at.is_none_or(|at| to == Some(at));
                let alone = part.is.size == 1
                    && at.is_some_and(|at| to == Some(at + byte))
                    && sets(value, mask >> (byte * 8) & 0xff);
                if whole || alone {
                    told.push(format!(
                        "{:#x}\t{}\t{}",
                        one.is.address,
                        function.label(),
                        medium.words(one)
                    ));
                }
            }
            if let Some((_, parts)) = medium.call(one)
                && parts.iter().any(|&part| medium.constant(part) == Some(mask))
            {
                told.push(format!(
                    "{:#x}\t{}\thanded over: {}",
                    one.is.address,
                    function.label(),
                    medium.words(one)
                ));
            }
        }
        Ok(())
    })?;
    Ok(format!("{} functions, {unread} without this form\n{}", functions.len(), told.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::sets;

    #[test]
    fn a_number_with_nearly_all_bits_is_no_flag() {
        assert!(sets(0x0800_0000, 0x0800_0000));
        assert!(sets(0x0800_0003, 0x0800_0000));
        assert!(!sets(0x0400_0000, 0x0800_0000));
        assert!(!sets(0xffff_ffff, 0x0800_0000));
    }
}
