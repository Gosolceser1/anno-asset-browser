//! Text of functions, and who refers to what.
use crate::job::{Answer, Ask, number};
use crate::view::{Exe, Func};
use std::collections::{BTreeMap, BTreeSet, HashSet};

pub fn owner(function: Option<&Func>) -> String {
    function.map_or("no function".to_string(), Func::label)
}

/// The lines that have *words*, each with *around* lines before and after it.
fn chosen(lines: &[(u64, String)], words: Option<&str>, around: usize) -> Vec<String> {
    let Some(words) = words else {
        return lines.iter().map(|(at, line)| format!("{at:#x}  {line}")).collect();
    };
    let mut keep = BTreeSet::new();
    for (at, (_, line)) in lines.iter().enumerate() {
        if line.contains(words) {
            keep.extend(at.saturating_sub(around)..(at + around + 1).min(lines.len()));
        }
    }
    keep.into_iter().map(|at| format!("{:#x}  {}", lines[at].0, lines[at].1)).collect()
}

pub fn text(ask: &Ask) -> Answer {
    let level = ask.option("level").unwrap_or("rust");
    let around = ask.count("around", 0)? as usize;
    let mut told = Vec::new();
    for words in ask.each("ADDRESS")? {
        let function = ask.function(words)?;
        let skipped =
            function.skipped().map_or(String::new(), |why| format!(", analysis left out: {why}"));
        told.push(format!("// {}, {} bytes{skipped}", function.label(), function.bytes()));
        told.extend(chosen(&function.lines(level)?, ask.option("find"), around));
    }
    Ok(told.join("\n"))
}

pub fn find(ask: &Ask) -> Answer {
    let words = ask.first("WORDS")?;
    let level = ask.option("level").unwrap_or("disasm");
    let (mut told, functions) = (Vec::new(), ask.functions()?);
    ask.over(&functions, |function| {
        // The plain instructions are read from the bytes: nothing has to be made or kept for them.
        let lines =
            if level == "disasm" { function.instructions() } else { function.lines(level)? };
        for (at, line) in lines.iter().filter(|(_, line)| line.contains(words)) {
            told.push(format!("{at:#x}\t{}\t{}", function.label(), line.trim()));
        }
        Ok(())
    })?;
    Ok(format!("{} lines in {} functions\n{}", told.len(), functions.len(), told.join("\n")))
}

/// Whether the letters behind a found word go on with it: `+0x5` is not in `+0x58`.
fn has_word(line: &str, word: &str) -> bool {
    line.match_indices(word).any(|(at, _)| {
        let next = line[at + word.len()..].chars().next();
        !next.is_some_and(|letter| letter.is_ascii_alphanumeric() || letter == '_')
    })
}

pub fn together(ask: &Ask) -> Answer {
    let words = ask.each("WORDS")?;
    let (mut told, functions) = (Vec::new(), ask.functions()?);
    ask.over(&functions, |function| {
        let lines = function.instructions();
        let places: Vec<Option<u64>> = words
            .iter()
            .map(|word| lines.iter().find(|(_, line)| has_word(line, word)).map(|(at, _)| *at))
            .collect();
        if places.iter().all(Option::is_some) {
            let places: Vec<String> =
                places.into_iter().flatten().map(|at| format!("{at:#x}")).collect();
            told.push(format!(
                "{}\t{} bytes\tfirst at {}",
                function.label(),
                function.bytes(),
                places.join(", ")
            ));
        }
        Ok(())
    })?;
    Ok(format!("{} of {} functions\n{}", told.len(), functions.len(), told.join("\n")))
}

pub fn refs(ask: &Ask) -> Answer {
    let mut told = Vec::new();
    for words in ask.each("ADDRESS")? {
        let at = ask.address(words)?;
        let (code, data) = (ask.exe.code_to(at), ask.exe.data_to(at));
        told.push(format!(
            "{at:#x} {}: {} in code, {} in data",
            ask.exe.meaning(at),
            code.len(),
            data.len()
        ));
        for (from, function) in code {
            let lines = function.as_ref().map(Func::instructions).unwrap_or_default();
            let line = lines
                .iter()
                .find(|(place, _)| *place == from)
                .map_or("", |(_, line)| line.as_str());
            told.push(format!("  code\t{from:#x}\t{}\t{line}", owner(function.as_ref())));
        }
        for from in data {
            told.push(format!("  data\t{from:#x}\t{}", ask.exe.name_at(from)));
        }
    }
    Ok(told.join("\n"))
}

/// Calls and jumps with a distance of four bytes that end at one of *targets*: (target, place).
fn jumps(data: &[u8], base: u64, targets: &HashSet<u64>) -> Vec<(u64, u64)> {
    let mut found = Vec::new();
    for at in 0..data.len().saturating_sub(4) {
        if matches!(data[at], 0xe8 | 0xe9) {
            let distance =
                i32::from_le_bytes([data[at + 1], data[at + 2], data[at + 3], data[at + 4]]);
            let target = (base + at as u64 + 5).wrapping_add_signed(i64::from(distance));
            if targets.contains(&target) {
                found.push((target, base + at as u64));
            }
        }
    }
    found
}

fn stored(data: &[u8], base: u64, targets: &HashSet<u64>) -> Vec<(u64, u64)> {
    let words = data.windows(8).enumerate();
    words
        .filter_map(|(at, word)| {
            let value = u64::from_le_bytes(word.try_into().unwrap_or_default());
            targets.contains(&value).then_some((value, base + at as u64))
        })
        .collect()
}

pub fn pointers(ask: &Ask) -> Answer {
    const PIECE: u64 = 1 << 24;
    let targets: HashSet<u64> =
        ask.each("ADDRESS")?.iter().map(|one| ask.address(one)).collect::<Result<_, _>>()?;
    let mut found = BTreeMap::new();
    for (start, end, flags) in ask.exe.segments() {
        let mut at = start;
        while at < end {
            ask.tell(&format!("bytes at {at:#x}"))?;
            // Seven bytes more, so that nothing is lost between two pieces.
            let data = ask.exe.read(at, (PIECE + 7).min(end - at) as usize);
            for (target, place) in stored(&data, at, &targets) {
                found.insert((target, place), "pointer");
            }
            if flags & 1 != 0 {
                for (target, place) in jumps(&data, at, &targets) {
                    found.insert((target, place), "jump");
                }
            }
            at += PIECE;
        }
    }
    if found.is_empty() {
        return Ok("NOT FOUND".to_string());
    }
    let line = |((target, place), kind): (&(u64, u64), &&str)| {
        format!("{target:#x}\t{kind}\t{place:#x}\t{}", owner(ask.exe.holding(*place).as_ref()))
    };
    Ok(found.iter().map(line).collect::<Vec<_>>().join("\n"))
}

/// The functions that call *function*: (function, place).
pub fn calling(exe: &Exe, function: &Func) -> Vec<(Func, u64)> {
    exe.code_to(function.start())
        .into_iter()
        .filter_map(|(at, from)| from.map(|one| (one, at)))
        .collect()
}

pub fn called(exe: &Exe, function: &Func) -> Vec<(Func, u64)> {
    let mut found = Vec::new();
    for (at, line) in function.instructions() {
        if line.starts_with("call") || line.starts_with('j') {
            for to in function.from(at) {
                if let Some(one) = exe.starting(to)
                    && one.start() != function.start()
                {
                    found.push((one, at));
                }
            }
        }
    }
    found
}

fn tree(ask: &Ask, next: fn(&Exe, &Func) -> Vec<(Func, u64)>) -> Answer {
    let first = ask.function(ask.first("ADDRESS")?)?;
    let most = ask.count("depth", 1)? as usize;
    let mut told = vec![first.label()];
    let mut seen = HashSet::from([first.start()]);
    let mut open = vec![(first, 0)];
    while let Some((function, depth)) = open.pop() {
        if depth > 0 {
            continue_line(&mut told, &function, depth);
        }
        if depth == most {
            continue;
        }
        let mut places: BTreeMap<u64, (Func, Vec<String>)> = BTreeMap::new();
        for (one, at) in next(&ask.exe, &function) {
            places
                .entry(one.start())
                .or_insert_with(|| (one, Vec::new()))
                .1
                .push(format!("{at:#x}"));
        }
        ask.tell(&format!("{} functions", seen.len()))?;
        // From the back, so that the first one is taken first.
        for (start, (one, at)) in places.into_iter().rev() {
            if seen.insert(start) {
                open.push((one, depth + 1));
            } else {
                told.push(format!(
                    "{}{} (above) at {}",
                    "  ".repeat(depth + 1),
                    one.label(),
                    at.join(", ")
                ));
            }
        }
    }
    Ok(told.join("\n"))
}

fn continue_line(told: &mut Vec<String>, function: &Func, depth: usize) {
    told.push(format!("{}{}", "  ".repeat(depth), function.label()));
}

pub fn callers(ask: &Ask) -> Answer {
    tree(ask, calling)
}

pub fn callees(ask: &Ask) -> Answer {
    tree(ask, called)
}

pub fn functions(ask: &Ask) -> Answer {
    let line = |one: &Func| {
        format!("{:#x}\t{}\t{}\t{}", one.start(), one.bytes(), one.name(), one.declared())
    };
    let mut told = vec!["start\tbytes\tname\ttype".to_string()];
    let functions = ask.functions()?;
    ask.over(&functions, |one| {
        told.push(line(one));
        Ok(())
    })?;
    Ok(told.join("\n"))
}

/// The value that an instruction compares with, as in `cmp eax, 0x18`.
fn compared(line: &str) -> Option<u64> {
    line.starts_with("cmp").then(|| number(line.rsplit(", ").next()?.trim()).ok()).flatten()
}

pub fn switch(ask: &Ask) -> Answer {
    let last =
        number(ask.first("CASES")?)?.checked_sub(1).ok_or("a switch has at least one case")?;
    let (mut told, functions) = (Vec::new(), ask.functions()?);
    ask.over(&functions, |function| {
        let lines = function.instructions();
        for (at, (place, line)) in lines.iter().enumerate() {
            let behind = &lines[at + 1..lines.len().min(at + 9)];
            let guarded = behind.iter().any(|(_, line)| line.starts_with("ja"));
            // A jump to a register is one through a table; `jmp 0x...` is a plain one.
            let jumps =
                behind.iter().any(|(_, line)| line.starts_with("jmp") && !line.contains("0x"));
            if compared(line) == Some(last) && guarded && jumps {
                told.push(format!("{place:#x}\t{}\t{line}", function.label()));
            }
        }
        Ok(())
    })?;
    Ok(format!("{} found in {} functions\n{}", told.len(), functions.len(), told.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::{chosen, compared, has_word, jumps, stored};
    use std::collections::HashSet;

    #[test]
    fn calls_and_pointers_are_found_in_the_bytes() {
        let mut data = vec![0x90, 0xe8, 0x0a, 0, 0, 0];
        data.extend(0x1010u64.to_le_bytes());
        let targets = HashSet::from([0x1010]);
        assert_eq!(jumps(&data, 0x1000, &targets), [(0x1010, 0x1001)]);
        assert_eq!(stored(&data, 0x1000, &targets), [(0x1010, 0x1006)]);
    }

    #[test]
    fn only_lines_with_the_words_and_their_neighbours_stay() {
        let lines: Vec<(u64, String)> = (0..6).map(|at| (at, format!("line {at}"))).collect();
        assert_eq!(
            chosen(&lines, Some("line 3"), 1),
            ["0x2  line 2", "0x3  line 3", "0x4  line 4"]
        );
        assert_eq!(chosen(&lines, None, 0).len(), 6);
    }

    #[test]
    fn a_longer_number_is_another_word() {
        assert!(has_word("mov     eax, dword [rcx+0x5]", "+0x5"));
        assert!(!has_word("mov     eax, dword [rcx+0x58]", "+0x5"));
    }

    #[test]
    fn the_compared_number_is_read() {
        assert_eq!(compared("cmp     eax, 0x18"), Some(0x18));
        assert_eq!(compared("cmp     eax, ecx"), None);
        assert_eq!(compared("mov     eax, 0x18"), None);
    }
}
