//! What the makers called each sound file. In the archives it has only a number;
//! `soundbanksinfo.json`, which both games ship beside the banks, has the number and the name of
//! the recording it was made from.
//!
//! The lists in it are not the same in both games (shipped files, 2026-12-27): Anno 1800 (version
//! 135) has `StreamedFiles` and `MediaFilesNotInAnyBank` beside the banks, and in each bank
//! `IncludedMemoryFiles` and `ExcludedMemoryFiles`; Anno 117 (version 172) has only `Media` in each
//! bank.
use std::collections::HashMap;

use anno_files::game::{Game, Which};
use anno_files::json::Json;

use crate::bank_list::Walk;

const LIST: &str = "data/sound/generatedsoundbanks/windows/soundbanksinfo.json";

/// The lists of files in the whole, and those in each bank.
struct Lists {
    beside: &'static [&'static [u8]],
    of_banks: &'static [&'static [u8]],
}

fn lists(which: Which) -> Lists {
    match which {
        Which::Anno1800 => Lists {
            beside: &[b"StreamedFiles", b"MediaFilesNotInAnyBank"],
            of_banks: &[b"IncludedMemoryFiles", b"ExcludedMemoryFiles"],
        },
        Which::Anno117 => Lists { beside: &[], of_banks: &[b"Media"] },
    }
}

/// The names by their numbers.
#[derive(Debug, Default)]
pub struct Names(HashMap<u32, Box<str>>);

impl Names {
    /// It takes a while: the file has about a hundred megabytes.
    pub fn read(game: &Game) -> Result<Self, String> {
        Self::of_list(&game.bytes(LIST)?, game.which).ok_or_else(|| format!("{LIST}: not readable"))
    }

    fn of_list(data: &[u8], which: Which) -> Option<Self> {
        let (mut found, lists) = (Self::default(), lists(which));
        Walk::new(data)?.inside(b'{', |walk| match walk.text()? {
            b"SoundBanksInfo" => walk.inside(b'{', |walk| match walk.text()? {
                b"SoundBanks" => walk.inside(b'[', |walk| {
                    walk.inside(b'{', |walk| match walk.text()? {
                        own if lists.of_banks.contains(&own) => found.takes(walk),
                        _ => walk.skip(),
                    })
                }),
                own if lists.beside.contains(&own) => found.takes(walk),
                _ => walk.skip(),
            }),
            _ => walk.skip(),
        })?;
        Some(found)
    }

    /// One list of files.
    fn takes(&mut self, walk: &mut Walk) -> Option<()> {
        walk.inside(b'[', |walk| {
            let (mut id, mut name) = (None, None);
            walk.inside(b'{', |walk| {
                match walk.text()? {
                    b"Id" => id = std::str::from_utf8(walk.text()?).ok()?.parse().ok(),
                    b"ShortName" => name = plain(walk.text()?),
                    _ => walk.skip()?,
                }
                Some(())
            })?;
            if let Some((id, name)) = id.zip(name) {
                self.0.entry(id).or_insert(name);
            }
            Some(())
        })
    }

    /// The name of the sound *file* of the archives, as the makers wrote it, with `/` between
    /// folders. None: the game names it nowhere, and it keeps its number.
    pub fn of(&self, file: &str) -> Option<&str> {
        let own = file.rsplit('/').next()?.strip_suffix(".wem")?;
        self.0.get(&own.parse().ok()?).map(|own| &**own)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The text as it is meant; *own* is what stands between its quotes. None: empty, or no text.
fn plain(own: &[u8]) -> Option<Box<str>> {
    let own = std::str::from_utf8(own).ok()?;
    let own = match own.contains('\\') {
        true => Json::read(&format!("\"{own}\""))?.text()?.replace('\\', "/"),
        false => own.to_owned(),
    };
    (!own.is_empty()).then(|| own.into())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    const OF_1800: &[u8] =
        br#"{"SoundBanksInfo": {"RootPaths": {"P": "D:\\x\\"}, "StreamedFiles": [
        {"Id": "7", "Language": "fr_fr", "ShortName": "a_1.wav", "Path": "x"}],
        "MediaFilesNotInAnyBank": [{"Id": "8", "ShortName": "Sub\\b.wav"}],
        "SoundBanks": [{"Id": "9", "ShortName": "One",
        "IncludedMemoryFiles": [{"Id": "10", "ShortName": "c.wav"}],
        "Media": [{"Id": "11", "ShortName": "d"}]}]}}"#;

    #[test]
    fn each_game_has_its_own_lists() {
        let own = Names::of_list(OF_1800, Which::Anno1800).unwrap();
        let of = |own: &Names| {
            [7, 8, 9, 10, 11].map(|id| own.of(&format!("a/{id}.wem")).map(String::from))
        };
        let some = |own: &str| Some(own.to_owned());
        assert_eq!(of(&own), [some("a_1.wav"), some("Sub/b.wav"), None, some("c.wav"), None]);
        let own = Names::of_list(OF_1800, Which::Anno117).unwrap();
        assert_eq!(of(&own), [None, None, None, None, some("d")]);
        assert!(own.of("a/11.bnk").is_none() && own.of("a/x.wem").is_none());
        assert!(Names::of_list(b"{\"SoundBanksInfo\": {", Which::Anno117).is_none());
    }

    /// How many of the sound files that lie in the archives have a name, by their folders, and 20
    /// of the names.
    #[test]
    #[ignore = "needs the games"]
    fn most_sound_files_have_a_name() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let began = std::time::Instant::now();
            let own = Names::read(&game).unwrap();
            println!("NAMES {:?}: {} in the list, {:?}", game.which, own.len(), began.elapsed());
            let mut all: Vec<&str> = game.names().filter(|own| own.ends_with(".wem")).collect();
            all.sort_unstable();
            let mut counts: BTreeMap<&str, [usize; 2]> = BTreeMap::new();
            for file in &all {
                let place = file.rsplit_once('/').unwrap().0;
                counts.entry(place).or_default()[usize::from(own.of(file).is_none())] += 1;
            }
            for (place, [named, unnamed]) in &counts {
                println!("FOLDER {place}: {named} named, {unnamed} without a name");
            }
            let named: Vec<&&str> = all.iter().filter(|file| own.of(file).is_some()).collect();
            assert!(named.len() * 10 > all.len() * 8);
            // Beside the words of the file itself, found without the walk.
            let raw = String::from_utf8(game.bytes(LIST).unwrap()).unwrap();
            for file in named.iter().step_by(named.len() / 20).take(20) {
                let (number, name) = (file.rsplit('/').next().unwrap(), own.of(file).unwrap());
                let number = number.trim_end_matches(".wem");
                let begins = format!("\"Id\": \"{number}\",");
                let said = raw.split(&begins).skip(1).filter_map(|own| {
                    let own = own.split_once("\"ShortName\": \"")?.1.split_once('"')?.0;
                    Some(own.replace("\\\\", "/"))
                });
                let said: std::collections::BTreeSet<String> = said.take(1).collect();
                assert!(said.contains(name), "{file}: {name}, {said:?}");
                println!("NAME {file}: {name}");
            }
        }
    }
}
