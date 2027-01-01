//! Where a game takes mods from, so that nothing of ours is written there: it would be in the player's game at once.
//!
//! Both games take them from two folders: `mods` beside the program, and `mods` in their folder below the documents
//! (Anno 117: 0x1404655b0 names both; confirmed 2026-12-31 by checks (Opus 5.6, Medium)).
use std::path::{Path, PathBuf};

use crate::extract::is_in_game;
use crate::game::{Which, exe_of};
use crate::mods;
use crate::program::Program;
use crate::quality::below_documents;

/// The folders for the mods of the game in *folder*. An error where its program does not say the one below the
/// *documents*: then nobody knows whether a place is free.
pub fn mods_folders(
    (which, folder): (Which, &Path),
    documents: &Path,
) -> Result<[PathBuf; 2], String> {
    let program = Program::open(&exe_of(folder, which))?;
    let below = below_documents(which, &program)
        .ok_or("NOT FOUND: where the game takes mods from below the documents")?;
    Ok([mods::place(folder), mods::place(&documents.join(below))])
}

/// Refuse *to* where it is one of those folders or in one, however it is written.
pub fn spares(to: &Path, folders: &[PathBuf]) -> Result<(), String> {
    if folders.iter().any(|own| is_in_game(to, own)) {
        return Err(
            "Nothing is written into a folder where the game takes mods from: name another \
                    one"
            .into(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mods_folder_is_spared_however_it_is_written() {
        let top = std::env::temp_dir().join(format!("anno_spared_{}", std::process::id()));
        let mods = top.join("Documents").join("Anno 117 - Pax Romana").join("mods");
        std::fs::create_dir_all(&mods).unwrap();
        let folders = [top.join("game").join("mods"), mods.clone()];
        let refuses = |to: PathBuf| spares(&to, &folders).is_err();
        let found = [
            mods.clone(),
            mods.join("back"),
            mods.join("a").join("b").join("..").join("page.html"),
            top.join("documents").join("ANNO 117 - pax romana").join("MODS").join("back"),
            top.join("Documents").join("other").join("..").join("Anno 117 - Pax Romana/mods/back"),
            // Not there yet, and refused all the same.
            top.join("game").join("mods").join("back"),
        ]
        .map(refuses);
        let others = ["Documents/Anno 117 - Pax Romana/mods2", "Documents/mods", "back"];
        let others = others.map(|own| refuses(top.join(own)));
        std::fs::remove_dir_all(&top).unwrap();
        assert_eq!(found, [true; 6]);
        assert_eq!(others, [false; 3]);
    }

    /// ANNO_GAMES: the folders of both games.
    #[test]
    #[ignore = "needs both games"]
    fn both_games_say_where_they_take_mods_from() {
        let games = std::env::var("ANNO_GAMES").unwrap();
        let all = games.split(';').zip([Which::Anno1800, Which::Anno117]);
        for ((folder, which), name) in all.zip(["Anno 1800", "Anno 117 - Pax Romana"]) {
            let folder = Path::new(folder);
            let documents = Path::new("C:/papers");
            let found = mods_folders((which, folder), documents).unwrap();
            assert_eq!(found, [folder.join("mods"), documents.join(name).join("mods")]);
            assert!(spares(&documents.join(name).join("MODS/back"), &found).is_err());
        }
    }
}
