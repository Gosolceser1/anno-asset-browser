//! The languages of a game: their names, the file with the texts of each, and what stands in for a text that is missing.
//! Each game has its own rule for them: `language_1800` and `language_117`.
use std::sync::{Arc, Mutex};

use crate::game::{Game, Which};
use crate::json::Json;
use crate::program::Program;
use crate::{language_117, language_1800};

/// The language that counts in this program, one of these names, for each game: both can be open. Without one: English.
static TAKEN: Mutex<Vec<(Which, Arc<(Languages, String)>)>> = Mutex::new(Vec::new());

/// Take this language of that game from now on, for what is read after this.
pub fn takes(which: Which, own: Option<(Languages, String)>) {
    let mut all = TAKEN.lock().unwrap_or_else(|own| own.into_inner());
    all.retain(|own| own.0 != which);
    all.extend(own.map(|own| (which, Arc::new(own))));
}

/// The one that was taken for that *game*.
pub fn taken(game: &Game) -> Option<Arc<(Languages, String)>> {
    taken_for(game.which)
}

fn taken_for(which: Which) -> Option<Arc<(Languages, String)>> {
    let all = TAKEN.lock().unwrap_or_else(|own| own.into_inner());
    all.iter().find(|own| own.0 == which).map(|own| own.1.clone())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Languages {
    /// As the game writes them, in its order.
    pub names: Vec<String>,
    pub(crate) file: [String; 2],
    /// What is shown for a missing text, around its number. None: it is not known what the game shows.
    pub(crate) missing: Option<[String; 2]>,
    /// The part of engine.ini and the name in it that say the language. None: that game has it elsewhere.
    pub(crate) setting: Option<[String; 2]>,
}

/// Where the last four of the first *end* bytes of *code* lead.
pub(crate) fn target(at: u64, code: &[u8], end: usize) -> Option<u64> {
    let away = i32::from_le_bytes(code.get(end.checked_sub(4)?..end)?.try_into().ok()?);
    (at + end as u64).checked_add_signed(away.into())
}

/// What stands before and behind the one *sign* of a form.
pub(crate) fn around(form: &str, sign: &str) -> Option<[String; 2]> {
    form.split_once(sign).map(|(before, behind)| [before.into(), behind.into()])
}

/// The names in the *table* of addresses, up to the number *last*.
pub(crate) fn names(program: &Program, table: u64, last: u8) -> Option<Vec<String>> {
    let name = |id| program.text(u64::from_le_bytes(program.exactly(table + 8 * id)?));
    (0..=u64::from(last)).map(name).collect()
}

impl Languages {
    pub fn read(game: &Game) -> Result<Self, String> {
        let program = Program::open(&game.exe())?;
        let own = match game.which {
            Which::Anno1800 => language_1800::read(&program),
            Which::Anno117 => language_117::read(&program),
        };
        own.ok_or_else(|| "NOT FOUND: the languages of the game".into())
    }

    /// The file with the texts of the language *name*, in small letters (1800 0x144029540, 117 0x14fd0834b).
    pub fn file(&self, name: &str) -> String {
        let [before, behind] = &self.file;
        format!("{before}{name}{behind}").to_lowercase()
    }

    /// Those whose texts the archives of the *game* have.
    pub fn shipped<'a>(&'a self, game: &'a Game) -> impl Iterator<Item = &'a str> {
        self.names.iter().map(String::as_str).filter(|own| game.has(&self.file(own)))
    }

    /// The language that the game would take by its *saved* engine.ini. None: that says nothing.
    pub fn chosen(&self, saved: &Json) -> Option<&str> {
        let [part, setting] = self.setting.as_ref()?;
        let own = saved.get(part)?.get(setting)?.text()?;
        self.names.iter().find(|name| *name == own).or(self.names.first()).map(String::as_str)
    }

    /// What the game shows for the text *id* that the file of its language does not have. None: not known.
    pub fn missing(&self, id: &str) -> Option<String> {
        self.missing.as_ref().map(|[before, behind]| format!("{before}{id}{behind}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn languages() -> Languages {
        let own = |two: [&str; 2]| two.map(String::from);
        Languages {
            names: ["One", "Two"].map(String::from).into(),
            file: own(["a/texts_", ".xml"]),
            missing: Some(own(["No ", "!"])),
            setting: Some(own(["Part", "Language"])),
        }
    }

    #[test]
    fn a_language_has_its_file_and_its_missing_text() {
        assert_eq!(languages().file("Two"), "a/texts_two.xml");
        assert_eq!(languages().missing("12").as_deref(), Some("No 12!"));
        assert_eq!(Languages { missing: None, ..languages() }.missing("12"), None);
    }

    #[test]
    fn each_game_keeps_its_own_language() {
        let name = |which| taken_for(which).map(|own| own.1.clone());
        takes(Which::Anno1800, Some((languages(), "One".into())));
        takes(Which::Anno117, Some((languages(), "Two".into())));
        assert_eq!([name(Which::Anno1800), name(Which::Anno117)], ["One", "Two"].map(|own| Some(own.into())));
        takes(Which::Anno1800, None);
        assert_eq!([name(Which::Anno1800), name(Which::Anno117)], [None, Some("Two".into())]);
        takes(Which::Anno117, None);
    }

    #[test]
    fn an_unknown_name_counts_as_the_first_and_no_name_as_none() {
        let own = languages();
        let of = |text: &str| own.chosen(&Json::read(text).unwrap()).map(str::to_string);
        assert_eq!(of(r#"{"Part": {"Language": "Two"}}"#).as_deref(), Some("Two"));
        assert_eq!(of(r#"{"Part": {"Language": "two"}}"#).as_deref(), Some("One"));
        assert_eq!(of(r#"{"Part": {}}"#), None);
        let elsewhere = Languages { setting: None, ..languages() };
        assert_eq!(elsewhere.chosen(&Json::read(r#"{"Part": {"Language": "Two"}}"#).unwrap()), None);
    }

    /// The setting has to be what 0x140a6f7a0 of Anno 1800 reads, and each language that a game can take has to be shipped.
    #[test]
    #[ignore = "needs the games"]
    fn the_languages_of_the_game() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let own = Languages::read(&game).unwrap();
            println!("LANGUAGES {own:?}");
            assert_eq!(own.shipped(&game).count(), own.names.len());
            assert_eq!(own.file(&own.names[0]), crate::catalogue::sources(game.which).texts);
            let is_1800 = game.which == Which::Anno1800;
            assert_eq!([own.missing.is_some(), own.setting.is_some()], [is_1800; 2]);
            if !is_1800 {
                let assets = game.bytes(crate::catalogue::sources(game.which).assets).unwrap();
                let folder = |own: &str| format!("data/sound/generatedsoundbanks/windows/{own}/");
                let there = |own: &str| game.names().any(|name| name.starts_with(&folder(own)));
                let of = |lost: &[&str]| {
                    let is_there = |own: &str| !lost.contains(&own) && there(own);
                    language_117::speech(&game, &assets, is_there).unwrap()
                };
                // All are there; without the English ones the next that has its own.
                let own = [of(&[]), of(&["en_us"]), of(&["en_us", "de_de"]), of(&["en_us", "de_de", "fr_fr"])];
                assert_eq!(own, ["en_us", "de_de", "fr_fr", "zh_cn"]);
            }
        }
    }
}
