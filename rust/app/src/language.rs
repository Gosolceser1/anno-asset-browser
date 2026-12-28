//! In which language the names of a game are shown: the one that the game itself has, or one that was picked here,
//! which is kept with the settings of this program.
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

/// How the line of the menu is called that picks no language.
pub fn usual(which: Which) -> &'static str {
    match which {
        Which::Anno1800 => "Like the game",
        // Its first language; the file with the pick of the player is not known (files/src/language_117.rs).
        Which::Anno117 => "Not picked: English (what is set in Anno 117 cannot be read yet)",
    }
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
    let kept = Kept::read().get(name(game.which)).map(String::from);
    let own = picked(&all, kept.as_deref(), saved);
    takes(game.which, own.map(|own| (all, own)));
}

/// The *kept* pick, if the game has such a language, else what the game takes.
fn picked(all: &Languages, kept: Option<&str>, saved: Option<&Json>) -> Option<String> {
    let kept = kept.filter(|own| all.names.iter().any(|name| name == own));
    kept.or_else(|| all.chosen(saved?)).map(String::from)
}

/// The languages that the archives of that *game* have, and which of them was picked here. None: they cannot be
/// picked, and its names are English.
pub fn choices(game: &Game) -> Option<(Vec<String>, Option<String>)> {
    let all = Languages::read(game).ok()?;
    let names: Vec<String> = all.shipped(game).map(String::from).collect();
    let own = Kept::read().get(name(game.which)).filter(|own| names.iter().any(|name| name == own)).map(String::from);
    Some((names, own))
}
