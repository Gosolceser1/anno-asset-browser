//! Texts and names in the exe.
use crate::code::owner;
use crate::job::{Answer, Ask};

const USERS: usize = 20;

pub fn strings(ask: &Ask) -> Answer {
    let words = ask.first("WORDS")?;
    let exact = ask.option("exact").is_some();
    let mut told = Vec::new();
    for (at, encoding, found) in ask.exe.texts() {
        if !(if exact { found == words } else { found.contains(words) }) {
            continue;
        }
        let (code, data) = (ask.exe.code_to(at), ask.exe.data_to(at));
        told.push(format!(
            "{at:#x}\t{encoding}\t{found:?}\t{} in code, {} in data",
            code.len(),
            data.len()
        ));
        for (from, function) in code.iter().take(USERS) {
            told.push(format!("    {from:#x} {}", owner(function.as_ref())));
        }
        if code.len() > USERS {
            told.push(format!("    and {} more", code.len() - USERS));
        }
        told.extend(
            data.iter()
                .take(USERS)
                .map(|from| format!("    data {from:#x} {}", ask.exe.name_at(*from))),
        );
    }
    Ok(if told.is_empty() { "NOT FOUND".to_string() } else { told.join("\n") })
}

pub fn texts(ask: &Ask) -> Answer {
    let mut told = Vec::new();
    for words in ask.each("ADDRESS")? {
        let function = ask.function(words)?;
        told.push(function.label());
        for (at, _) in function.instructions() {
            for to in function.from(at) {
                if let Some(found) = ask.exe.text_at(to) {
                    told.push(format!("  {at:#x}\t{to:#x}\t{found:?}"));
                }
            }
        }
    }
    Ok(told.join("\n"))
}

pub fn names(ask: &Ask) -> Answer {
    const KINDS: [&str; 9] = [
        "function",
        "import address",
        "imported function",
        "data",
        "imported data",
        "external",
        "library function",
        "symbolic function",
        "local label",
    ];
    let words = ask.first("WORDS")?.to_lowercase();
    let mut found: Vec<(u64, u8, String)> = ask
        .exe
        .names()
        .into_iter()
        .filter(|(_, _, name)| name.to_lowercase().contains(&words))
        .collect();
    found.sort();
    let line = |(at, kind, name): &(u64, u8, String)| {
        format!("{at:#x}\t{}\t{name}", KINDS.get(usize::from(*kind)).unwrap_or(&"?"))
    };
    Ok(format!("{} names\n{}", found.len(), found.iter().map(line).collect::<Vec<_>>().join("\n")))
}
