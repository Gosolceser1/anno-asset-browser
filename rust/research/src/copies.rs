//! Is a copy of a game's settings files still what the installed game has? A copy is quick to search and grows old.
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use anno_files::archive::{kept, live, open_all};
use anno_files::assets::{self, Reading, Wanted};

use crate::settings::is_setting;

const SHOWN: usize = 10; // numbers of assets that are told

/// The assets of a text by their numbers.
fn by_number(text: &[u8]) -> HashMap<i64, &[u8]> {
    let wanted = Wanted::new(b"", b"<Values>");
    let all = wanted.and_then(|own| assets::entries(text, &own, Reading::Bytes));
    let all = all.unwrap_or_default();
    all.into_iter().map(|own| (own.guid, &text[own.start as usize..own.end as usize])).collect()
}

fn numbers(what: &str, mut all: Vec<i64>) -> String {
    all.sort_unstable();
    let more = all.len().saturating_sub(SHOWN);
    let more = if more > 0 { format!(" and {more} more") } else { String::new() };
    let own: Vec<String> = all.iter().take(SHOWN).map(i64::to_string).collect();
    if all.is_empty() {
        String::new()
    } else {
        format!("; {} {what}: {}{more}", all.len(), own.join(", "))
    }
}

fn differs(copy: &[u8], game: &[u8]) -> String {
    if copy == game {
        return "the same".into();
    }
    let words = |own: &[u8]| -> Vec<u8> {
        own.iter().copied().filter(|own| !own.is_ascii_whitespace()).collect()
    };
    if words(copy) == words(game) {
        return "the same but for spaces and line ends".into();
    }
    let mut told = format!("DIFFERS: {} bytes, the game has {}", copy.len(), game.len());
    let (old, new) = (by_number(copy), by_number(game));
    told += &numbers(
        "assets only in the game",
        new.keys().filter(|own| !old.contains_key(own)).copied().collect(),
    );
    told += &numbers(
        "assets only in the copy",
        old.keys().filter(|own| !new.contains_key(own)).copied().collect(),
    );
    let other = |own: &(&i64, &&[u8])| new.get(own.0).is_some_and(|new| words(new) != words(own.1));
    told += &numbers(
        "assets that say something else",
        old.iter().filter(other).map(|own| *own.0).collect(),
    );
    told
}

/// A line for each .xml in the *folder*, held against the game in *games*.
pub fn told(folder: &Path, game: &Path) -> Result<String, String> {
    let archives = open_all(&game.join("maindata"))?;
    let all = std::fs::read_dir(folder).map_err(|why| format!("{}: {why}", folder.display()))?;
    let mut paths: Vec<_> = all.flatten().map(|own| own.path()).collect();
    paths.sort();
    let mut told = String::new();
    for path in paths.iter().filter(|own| own.extension().is_some_and(|own| own == "xml")) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let end = format!("/{}", name.to_lowercase());
        let files = live(&archives, |own| is_setting(own) && own.to_lowercase().ends_with(&end));
        let copy = std::fs::read(path).map_err(|why| format!("{}: {why}", path.display()))?;
        if files.is_empty() {
            let _ = writeln!(told, "  {name}: the game has no settings file of that name");
        }
        // Anno 1800 has the same names once more for each of its scenarios: the one that is most alike in size is meant.
        let all: Vec<_> = files.iter().zip(kept(&files)).collect();
        let others = all.len().saturating_sub(1);
        let away = |own: &Result<Vec<u8>, String>| match own {
            Ok(own) => own.len().abs_diff(copy.len()),
            Err(_) => usize::MAX,
        };
        if let Some((own, bytes)) = all.into_iter().min_by_key(|own| away(&own.1)) {
            let said =
                bytes.map_or_else(|why| format!("NOT READ {why}"), |own| differs(&copy, &own));
            let more = match others {
                0 => String::new(),
                _ => format!(" ({others} others of that name, smaller or larger: not compared)"),
            };
            let _ = writeln!(told, "  {name} beside {}: {said}{more}", own.entry.name);
        }
    }
    let folders = paths.iter().filter(|own| own.is_dir()).count();
    if folders > 0 {
        let _ = writeln!(told, "  {folders} folders in it: not looked at");
    }
    if told.is_empty() { Err(format!("{}: no .xml in it", folder.display())) } else { Ok(told) }
}

#[cfg(test)]
mod tests {
    use super::differs;

    #[test]
    fn what_differs_is_told_by_asset() {
        let one = |guid: i64, said: &str| {
            format!(
                "<Asset><Values><Standard><GUID>{guid}</GUID></Standard><A>{said}</A></Values></Asset>"
            )
        };
        let old = [one(1, "a"), one(2, "b"), one(3, "c")].concat();
        let new = [one(1, "a"), one(2, "x"), one(4, "d")].concat();
        assert_eq!(differs(old.as_bytes(), old.as_bytes()), "the same");
        let spaced = old.replace("><", ">\r\n <");
        assert!(differs(old.as_bytes(), spaced.as_bytes()).starts_with("the same but"));
        let told = differs(old.as_bytes(), new.as_bytes());
        for own in ["1 assets only in the game: 4", "only in the copy: 3", "something else: 2"] {
            assert!(told.contains(own), "{told}");
        }
    }
}
