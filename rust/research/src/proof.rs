//! Checks every exe address that the Rust code of this project has typed: whether the instructions that it expects
//! are there, and which addresses are read without such a look.
//!
//! All readers of `anno_files` run on both games while `program::watched` notes what they ask. Each address in the
//! sources is then held against that; one that no reader asked for is told too.
use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use anno_files::animation::Animations;
use anno_files::game::{Game, Which};
use anno_files::occlusion::{self, Rule};
use anno_files::people::People;
use anno_files::program::{Asked, watched};
use anno_files::quality::Quality;
use anno_files::regions::Regions;
use anno_files::shadow::ShadowRules;
use anno_files::templates::Templates;
use anno_files::{
    banding, bloom_117, bloom_1800, color_table, daylight_117, daylight_1800, eye_117,
};
use anno_files::{shadow_parts, sharpen_117};

/// Where no address of a program is: the crates that only look things up in an exe.
const LOOKS_UP: [&str; 3] = ["research", "binja", "binja-host"];

/// An address as the source has it.
struct Typed {
    address: u64,
    place: String,
}

/// The addresses that a line of Rust has outside of its comment.
fn addresses(line: &str) -> Vec<u64> {
    let code = line.split("//").next().unwrap_or("");
    let mut found = Vec::new();
    for (at, _) in code.match_indices("0x") {
        let digits: String = code[at + 2..]
            .chars()
            .take_while(|letter| letter.is_ascii_hexdigit() || *letter == '_')
            .filter(|letter| *letter != '_')
            .collect();
        // Both games lie at 0x140000000 and are smaller than 0x20000000.
        let own = u64::from_str_radix(&digits, 16).ok();
        found.extend(own.filter(|own| (0x1_4000_1000..0x1_6000_0000).contains(own)));
    }
    found
}

fn typed_in(folder: &Path, root: &Path, found: &mut Vec<Typed>) -> Result<(), String> {
    let told = |error: std::io::Error| format!("{}: {error}", folder.display());
    let mut all: Vec<PathBuf> =
        fs::read_dir(folder).map_err(told)?.filter_map(|own| Some(own.ok()?.path())).collect();
    all.sort();
    for path in all {
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "target" && !LOOKS_UP.contains(&name.as_str()) {
                typed_in(&path, root, found)?;
            }
        } else if name.ends_with(".rs") {
            let text = fs::read_to_string(&path)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            let short =
                path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            for (number, line) in text.lines().enumerate() {
                if line.trim() == "mod tests {" {
                    break;
                }
                let place = || format!("{short}:{}", number + 1);
                found.extend(
                    addresses(line).into_iter().map(|address| Typed { address, place: place() }),
                );
            }
        }
    }
    Ok(())
}

/// Every address in the code below *folder*, and the file and line that has it.
pub fn addresses_in(folder: &Path) -> Result<Vec<(u64, String)>, String> {
    let mut found = Vec::new();
    typed_in(folder, folder, &mut found)?;
    Ok(found.into_iter().map(|own| (own.address, own.place)).collect())
}

/// Let every reader of the *game* read. What they did not find.
fn read_all(game: &Game) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut told = |what: &str, own: Result<(), String>| {
        wrong.extend(own.err().map(|why| format!("{what}: {why}")));
    };
    fn all<T>(own: Result<T, Vec<String>>) -> Result<(), String> {
        own.map(drop).map_err(|why| why.join("; "))
    }
    fn none(own: &[String]) -> Result<(), String> {
        if own.is_empty() { Ok(()) } else { Err(own.join("; ")) }
    }
    told("shaders", none(&game.shaders().not_found));
    told("materials", none(&Templates::read(game).not_found));
    game.unsaid();
    told("animations", Animations::open(game).map(drop));
    told("people", People::read(game, 1).map(drop));
    Quality::read(game);
    told("shade in corners", occlusion::read(game).map(drop));
    told("who is in it", Rule::read(game).map(drop));
    told("shadows", all(ShadowRules::read(game)));
    told("parts of the shadow", all(shadow_parts::read(game)));
    told("noise", shadow_parts::noise(game).map(drop));
    let light = Regions::open(game).and_then(|(regions, _)| {
        let (region, _) = regions.choose(&[], "").ok_or("no region")?;
        regions.ambient(game, region).ok_or_else(|| format!("no light in {region}"))
    });
    told("a light document", light.clone().map(drop));
    let light = light.unwrap_or_default();
    let day = match game.which {
        Which::Anno1800 => {
            told("bloom", all(bloom_1800::read(game, &light)));
            told("banding", banding::strength(game).map(drop).ok_or("not found".into()));
            daylight_1800::read(game, &light, None)
        }
        Which::Anno117 => {
            told("bloom", all(bloom_117::read(game, &light)));
            told("eye", eye_117::read(game).map(drop));
            told("sharpening", sharpen_117::read(game).map(drop));
            daylight_117::read(game, &light, None)
        }
    };
    if let Ok(day) = &day {
        told("colour table", color_table::read(game, &day.color_tables).map(drop));
    }
    told("light", all(day));
    wrong
}

/// What a check of one address came to.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Is {
    Missing,
    Moved,
    Unproven,
    Unasked,
    Good,
}

fn judged(address: u64, asked: &[Asked]) -> (Is, Option<u64>) {
    let own: Vec<&Asked> = asked.iter().filter(|one| one.address == address).collect();
    let checked: Vec<&&Asked> = own.iter().filter(|one| one.code.is_some()).collect();
    if let Some(good) = checked.iter().find(|one| one.found.is_some()) {
        let is = if good.found == Some(address) { Is::Good } else { Is::Moved };
        return (is, good.found);
    }
    match (checked.is_empty(), own.is_empty()) {
        (false, _) => (Is::Missing, None),
        (true, false) => (Is::Unproven, None),
        (true, true) => (Is::Unasked, None),
    }
}

/// *games*: the folders of the installed games; *sources*: the folder rust.
pub fn told(games: &[&Path], sources: &Path) -> Result<String, String> {
    let mut typed = Vec::new();
    typed_in(sources, sources, &mut typed)?;
    let (mut asked, mut text) = (Vec::new(), String::new());
    for folder in games {
        let game = Game::open(folder)?;
        let (wrong, own) = watched(|| read_all(&game));
        let _ =
            writeln!(text, "{:?}: {} questions to {}", game.which, own.len(), game.exe().display());
        text.extend(wrong.iter().map(|why| format!("  NOT FOUND: {why}\n")));
        asked.push((game.which, own));
    }
    let mut by_kind: BTreeMap<(Is, String), Vec<String>> = BTreeMap::new();
    let mut counts: BTreeMap<(String, Is), usize> = BTreeMap::new();
    for one in &typed {
        // An address belongs to the game whose readers ask for it.
        let (which, (is, at)) = asked
            .iter()
            .map(|(which, own)| (format!("{which:?}"), judged(one.address, own)))
            .find(|(_, (is, _))| *is != Is::Unasked)
            .unwrap_or(("no game".into(), (Is::Unasked, None)));
        *counts.entry((which.clone(), is)).or_default() += 1;
        if is != Is::Good {
            let now = at.map_or(String::new(), |at| format!(", now {at:#x}"));
            by_kind
                .entry((is, which))
                .or_default()
                .push(format!("{:#x}{now}  {}", one.address, one.place));
        }
    }
    let count = |is| {
        counts
            .iter()
            .filter(move |((_, own), _)| *own == is)
            .map(|((which, _), n)| format!("{which} {n}"))
    };
    let _ = writeln!(text, "{} addresses in the sources", typed.len());
    for (is, name) in [
        (Is::Good, "instructions as expected"),
        (Is::Moved, "found, but elsewhere (the source has an old address)"),
        (Is::Missing, "instructions NOT there"),
        (Is::Unproven, "read without a look at what is there"),
        (Is::Unasked, "asked for by no reader here"),
    ] {
        let own: Vec<String> = count(is).collect();
        let _ = writeln!(
            text,
            "  {name}: {}",
            if own.is_empty() { "none".into() } else { own.join(", ") }
        );
        for ((_, which), lines) in by_kind.iter().filter(|((own, _), _)| *own == is) {
            text.extend(lines.iter().map(|line| format!("    {which}  {line}\n")));
        }
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_taken_from_code_only() {
        assert_eq!(addresses("const A: u64 = 0x1_41c8_ba63; // 0x141000000"), [0x1_41c8_ba63]);
        assert_eq!(
            addresses("[(0x14550E0F8, 0x14550E118)], 0x8000000"),
            [0x14550E0F8, 0x14550E118]
        );
        assert!(addresses("/// see 0x1425e5357").is_empty());
    }

    #[test]
    fn an_address_is_judged_by_what_was_asked() {
        let one =
            |code: Option<&str>, found| Asked { address: 5, code: code.map(str::to_string), found };
        assert!(judged(5, &[one(None, Some(5)), one(Some("90"), Some(5))]).0 == Is::Good);
        assert!(judged(5, &[one(Some("90"), Some(9))]) == (Is::Moved, Some(9)));
        assert!(judged(5, &[one(Some("90"), None)]).0 == Is::Missing);
        assert!(judged(5, &[one(None, Some(5))]).0 == Is::Unproven);
        assert!(judged(6, &[one(None, Some(5))]).0 == Is::Unasked);
    }
}
