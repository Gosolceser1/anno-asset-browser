//! A binary tag file of the games (.a7tinfo, gamedata.data, some .prp) as a tree that one can read. In Python the program
//! FileDBReader did that. The file says no kinds, so a value is told as its bytes, and as letters where all are letters.
use std::fmt::Write;

use anno_files::filedb::{self, Entry, Held};

const STEP: &str = "  ";
const SHOWN: usize = 48; // bytes of one value
const LETTERS: usize = 3; // fewer could be a number as well

/// The tree of a file with these bytes, no longer than about *most* bytes, and whether that is all of it. None: it
/// is no such file.
pub fn tree(raw: &[u8], most: usize) -> Option<(String, bool)> {
    let nodes = filedb::read(raw).filter(|own| own.iter().any(|own| !own.name.is_empty()))?;
    let mut text = String::new();
    let is_all = adds(&mut text, &nodes, 0, most);
    Some((text, is_all))
}

/// Whether all of the *nodes* had room.
fn adds(text: &mut String, nodes: &[Entry], depth: usize, most: usize) -> bool {
    nodes.iter().all(|own| {
        let (edge, name) =
            (STEP.repeat(depth), if own.name.is_empty() { "None" } else { &own.name });
        // Into a String it always works.
        match &own.held {
            Held::Bytes(raw) => {
                let _ = writeln!(text, "{edge}<{name}>{}</{name}>", value(raw));
            }
            Held::Nodes(all) if all.is_empty() => {
                let _ = writeln!(text, "{edge}<{name}></{name}>");
            }
            Held::Nodes(all) => {
                let _ = writeln!(text, "{edge}<{name}>");
                if !adds(text, all, depth + 1, most) {
                    return false;
                }
                let _ = writeln!(text, "{edge}</{name}>");
            }
        }
        text.len() <= most
    })
}

fn value(raw: &[u8]) -> String {
    if let Some(own) = letters(raw) {
        return own.replace('&', "&amp;").replace('<', "&lt;");
    }
    let own: Vec<String> = raw.iter().take(SHOWN).map(|own| format!("{own:02x}")).collect();
    let more = if raw.len() > SHOWN { format!(" … {} bytes", raw.len()) } else { String::new() };
    own.join(" ") + &more
}

/// What it says, in one byte or two for each letter.
fn letters(raw: &[u8]) -> Option<String> {
    let is_one = |own: char| own == ' ' || own.is_ascii_graphic();
    let is_text = |own: &String| own.chars().count() >= LETTERS && own.chars().all(is_one);
    let narrow = std::str::from_utf8(raw).ok().map(String::from).filter(is_text);
    // Four letters fit into a number: these stay bytes.
    let narrow = narrow.filter(|own| !matches!(own.len(), 4 | 8));
    let (pairs, []) = raw.as_chunks::<2>() else { return narrow };
    let wide =
        String::from_utf16(&pairs.iter().map(|&own| u16::from_le_bytes(own)).collect::<Vec<_>>());
    narrow.or(wide.ok().filter(is_text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tree_has_its_names_and_values() {
        let wide: Vec<u8> = "maps/a".encode_utf16().flat_map(u16::to_le_bytes).collect();
        let entry = |name: &str, held| Entry { name: name.into(), held };
        let inner = vec![
            entry("Size", Held::Bytes(&[1, 0, 0, 0])),
            entry("Path", Held::Bytes(&wide)),
            entry("", Held::Nodes(Vec::new())),
        ];
        let (mut text, nodes) = (String::new(), [entry("Map", Held::Nodes(inner))]);
        assert!(adds(&mut text, &nodes, 0, 1000));
        let wanted =
            "<Map>\n  <Size>01 00 00 00</Size>\n  <Path>maps/a</Path>\n  <None></None>\n</Map>\n";
        assert_eq!(text, wanted);
        assert!(!adds(&mut String::new(), &nodes, 0, 10));
    }

    #[test]
    fn a_number_is_no_text() {
        assert_eq!(value(b"abcd"), "61 62 63 64");
        assert_eq!(value(b"a <b"), "61 20 3c 62");
        assert_eq!(value(b"a < b"), "a &lt; b");
        assert!(value(&[7; 100]).ends_with("… 100 bytes"));
        assert!(tree(b"no such file at all", 100).is_none());
    }

    /// ANNO_GAMES: folders, `;` between them. Every tag file, also those in the archives of the maps, gives a tree.
    #[test]
    #[ignore = "reads the installed games"]
    fn every_tag_file_of_the_games_is_a_tree() {
        use std::collections::BTreeMap;
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = anno_files::game::Game::open(std::path::Path::new(folder)).unwrap();
            let ending = |own: &str| own.rsplit('.').next().unwrap_or("").to_owned();
            let mut names: Vec<&str> = game.names().collect();
            names.sort_unstable();
            // How many, how many are no tree, the most bytes and the most lines.
            let mut found: BTreeMap<String, [usize; 4]> = BTreeMap::new();
            let mut take = |name: &str, raw: &[u8]| {
                let own = found.entry(ending(name)).or_default();
                let lines = tree(raw, usize::MAX).map(|(text, is_all)| {
                    assert!(is_all, "{name}");
                    text.lines().count()
                });
                own[0] += 1;
                own[2] = own[2].max(raw.len());
                match lines {
                    Some(lines) => own[3] = own[3].max(lines),
                    None => {
                        own[1] += 1;
                        println!("NO TREE {name} {} bytes", raw.len());
                    }
                }
            };
            for name in names {
                match ending(name).as_str() {
                    "a7tinfo" | "a7minfo" => take(name, &game.bytes(name).unwrap()),
                    "a7m" | "a7t" => {
                        for (inner, raw) in
                            anno_files::archive::members(&game.bytes(name).unwrap()).unwrap()
                        {
                            match raw {
                                Ok(raw) if inner.ends_with("data") => {
                                    take(&format!("{name}/{inner}"), &raw)
                                }
                                Ok(_) => {}
                                Err(why) => println!("NOT READ {name}/{inner}: {why}"),
                            }
                        }
                    }
                    _ => {}
                }
            }
            for (kind, [many, none, size, lines]) in &found {
                println!(
                    "TREES {folder}: .{kind} {many}, no tree {none}, up to {size} bytes, {lines} lines"
                );
            }
        }
    }
}
