//! In which language the names of a game are shown: the one that the game itself has, or one that was picked here,
//! which is kept with the settings of this program.
use std::path::Path;

use anno_files::game::{Game, Which};
use anno_files::json::Json;
use anno_files::language::{Languages, takes};

use crate::kept::Kept;
use crate::window::say;

/// Under which name the pick for that game is kept. Without one it is as in the game.
pub fn name(which: Which) -> &'static str {
    match which {
        Which::Anno1800 => "language-1800",
        Which::Anno117 => "language-117",
    }
}

/// How the line of the menu is called that picks no language. Anno 1800 has its own in
/// engine.ini, Anno 117 in the file of the player's account (files/src/account_117.rs).
pub fn usual(_: Which) -> &'static str {
    "Like the game"
}

/// Let the language count for what is read of the *game* after this. *saved*: its engine.ini.
pub fn counts(game: &Game, saved: Option<&Json>) {
    let all = match Languages::read(game) {
        Ok(all) => all,
        Err(why) => {
            say(&format!("{why}; its names are English"));
            return takes(game.which, None);
        }
    };
    if all.lacks_account() {
        let rest = "its names are English until one is picked";
        say(&format!("NOT FOUND: where the game keeps the language of the player; {rest}"));
    }
    let kept = Kept::read().get(name(game.which)).map(String::from);
    let documents = crate::graphics::documents();
    let own = picked(&all, kept.as_deref(), saved, documents.as_deref());
    // The user's pick counts for the voices too; without one the game has a language of its own for them.
    let mut all = all;
    let is_picked = kept.is_some() && kept == own;
    all.speech =
        documents.filter(|_| !is_picked).and_then(|own| Some(all.spoken(&own)?.map(String::from)));
    takes(game.which, own.map(|own| (all, own)));
}

/// The *kept* pick, if the game has such a language, else what the game takes: by its *saved*
/// engine.ini, or by the file of the player's account below the *documents*, which is told.
fn picked(
    all: &Languages,
    kept: Option<&str>,
    saved: Option<&Json>,
    documents: Option<&Path>,
) -> Option<String> {
    let kept = kept.filter(|own| all.names.iter().any(|name| name == own));
    if let Some(own) = kept.or_else(|| all.chosen(saved?)) {
        return Some(own.into());
    }
    let (from, own) = all.in_account(documents?)?;
    say(&told(&from, own));
    own.ok().map(String::from)
}

/// What is said of the language that the file *from* gave, or of *why* it gave none.
fn told(from: &Path, own: Result<&str, &str>) -> String {
    let from = from.display();
    match own {
        Ok(name) => format!("The names are in {name}, as the game saved it last in {from}"),
        Err(why) => format!("{from} {why}: the names are English until a language is picked"),
    }
}

/// The languages that the archives of that *game* have, and which of them was picked here. None: they cannot be
/// picked, and its names are English.
pub fn choices(game: &Game) -> Option<(Vec<String>, Option<String>)> {
    let all = Languages::read(game).ok()?;
    let names: Vec<String> = all.shipped(game).map(String::from).collect();
    let own = Kept::read()
        .get(name(game.which))
        .filter(|own| names.iter().any(|name| name == own))
        .map(String::from);
    Some((names, own))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_file_gave_is_told_with_the_file() {
        let from = Path::new("a/file");
        assert!(told(from, Ok("Two")).starts_with("The names are in Two, "));
        assert!(told(from, Ok("Two")).ends_with(" in a/file"));
        assert!(told(from, Err("names no language")).starts_with("a/file names no language: "));
    }

    /// What the account of this PC says of the language, read as the window does.
    #[test]
    #[ignore = "needs the games"]
    fn the_account_of_this_pc_is_asked_by_anno_117_only() {
        let documents = crate::graphics::documents().unwrap();
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let all = Languages::read(&game).unwrap();
            let found = all.in_account(&documents);
            let own = picked(&all, None, None, Some(&documents));
            println!("SPEECH {:?}: {:?}", game.which, all.spoken(&documents));
            println!("LANGUAGE {:?}: {found:?}, taken {own:?}", game.which);
            let Some((from, said)) = found else {
                assert_eq!((game.which, own), (Which::Anno1800, None));
                continue;
            };
            assert_eq!(game.which, Which::Anno117);
            assert_eq!(own.as_deref(), said.ok());
            // Without a file it is the folder of the accounts, and that is said.
            assert!(from.is_file() || said.is_err());
            assert!(said.is_err() || all.names.iter().any(|name| Ok(name.as_str()) == said));
        }
    }
}
