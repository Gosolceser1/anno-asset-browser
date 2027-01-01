//! What the program says about its own words in a console: when it is asked, and when it is given one that it does not
//! know. It opens no window then. A path alone, as "Open with" hands it over, is no such word.

/// The words that ask for it.
const ASKS: [&str; 2] = ["--help", "-h"];
/// These begin a line that has its own words, and says itself which of them it does not know.
const OWN_WORDS: [&str; 2] = ["--extract", "--ask"];
/// The words of the program with a window, and of `--check`; the test below finds a missing one.
const KNOWN: [&str; 49] = [
    "--area",
    "--as-from",
    "--as-window",
    "--called",
    "--chain",
    "--check",
    "--driver",
    "--dots",
    "--falls",
    "--fields",
    "--from",
    "--glide",
    "--ground",
    "--hand",
    "--land",
    "--set-down",
    "--light",
    "--limit",
    "--list-installs",
    "--live",
    "--model",
    "--mods",
    "--moves",
    "--no-games",
    "--open",
    "--parts",
    "--poses",
    "--record",
    "--second",
    "--sees",
    "--sequence",
    "--sheet",
    "--short",
    "--show",
    "--slice",
    "--sounds",
    "--speed",
    "--steps",
    "--still",
    "--strip",
    "--take-away",
    "--test",
    "--times",
    "--turns",
    "--tour",
    "--version",
    "--views",
    "--ways",
    "--wind",
];

/// `--list-installs` of app/anno_rda_extract.py: each game that is found, with its folder.
const INSTALLS: &str = "--list-installs";

fn installed(found: &[(anno_files::game::Which, std::path::PathBuf)]) -> String {
    if found.is_empty() {
        return "no game of Anno 1800 or Anno 117 was found. Say where it is: start the app and choose its folder, \
            the one with \"maindata\" in it, or set ANNO1800_DIR or ANNO117_DIR to it"
            .into();
    }
    let line = |own: &(anno_files::game::Which, std::path::PathBuf)| {
        format!("{}\t{}", crate::desk::is(own.0), own.1.display())
    };
    found.iter().map(line).collect::<Vec<_>>().join("\n")
}

/// The name and the version of this build, as `docs/shared/versions.md` lists it.
pub const VERSION: &str = concat!("Anno Asset Browser v", env!("CARGO_PKG_VERSION"));

const TEXT: &str = "\
anno_asset_browser                                  opens the window
anno_asset_browser --model <game> <name>            opens it with that .cfg or .rdm
anno_asset_browser --model <game> <file on the disk> opens a modder's .cfg, or a .zip, with the game behind it
    [--mods <all, name or folder>...]               lays mods over the game
anno_asset_browser --extract <game> <into> [words]  writes files of the game, without a window
anno_asset_browser --ask <question> <game> [about]  answers one question of the page Tools
anno_asset_browser --check [picture.tga]            draws without a window and says how it went
    [--show <name> <second> --as-window]            a show that waits for its camera, as in the window
anno_asset_browser --list-installs                  names the games it finds on this computer
anno_asset_browser --version                        says which build this is
anno_asset_browser --help                           shows this

<game> is the folder of the game; with --extract and --ask also 1800 or 117.";

/// What to say instead of doing something, and whether it was asked for. None: it knows all of its *words*.
pub fn said(words: impl Iterator<Item = String>) -> Option<(String, bool)> {
    let words: Vec<String> = words.collect();
    if words.iter().any(|own| own == "--version") {
        return Some((VERSION.into(), true));
    }
    if words.iter().any(|own| ASKS.contains(&own.as_str())) {
        return Some((TEXT.into(), true));
    }
    if words.iter().any(|own| own == INSTALLS) {
        return Some((installed(&crate::installs::all()), true));
    }
    if words.iter().any(|own| OWN_WORDS.contains(&own.as_str())) {
        return None;
    }
    let is_strange = |own: &&String| {
        own.starts_with('-') && own.parse::<f64>().is_err() && !KNOWN.contains(&own.as_str())
    };
    let strange = words.iter().find(is_strange)?;
    Some((format!("error: {strange}: there is no such word\n\n{TEXT}"), false))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn says(line: &str) -> Option<bool> {
        said(line.split(' ').map(String::from)).map(|own| own.1)
    }

    #[test]
    fn it_opens_a_window_only_for_words_that_it_knows() {
        assert_eq!(says("--help"), Some(true));
        assert_eq!(says("--check a.tga -h"), Some(true));
        assert_eq!(says("--halp"), Some(false));
        assert_eq!(says("-x"), Some(false));
        assert_eq!(says("C:/some/house.cfg"), None);
        assert_eq!(says("--model C:/game house.cfg --ground -5"), None);
        assert_eq!(says("--extract C:/game C:/to --whatever"), None);
        assert_eq!(said(std::iter::empty()), None);
    }

    /// Every word in quotation marks that the code asks for in one of these ways.
    fn asked(folder: &Path, found: &mut Vec<String>) {
        for own in std::fs::read_dir(folder).unwrap().flatten() {
            let path = own.path();
            if path.is_dir() {
                asked(&path, found);
            } else if path.extension().is_some_and(|own| own == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                for before in ["told(\"", "second(\"", "has(\"", "word == \"", "own == \""] {
                    let words = text.split(before).skip(1).filter_map(|own| own.split('"').next());
                    found.extend(words.filter(|own| own.starts_with("--")).map(String::from));
                }
            }
        }
    }

    #[test]
    fn every_word_that_the_code_asks_for_is_known() {
        let mut found = Vec::new();
        asked(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut found);
        assert!(found.len() >= KNOWN.len());
        let missing: Vec<_> = found
            .iter()
            .filter(|own| !KNOWN.contains(&own.as_str()) && !own.ends_with("--"))
            .collect();
        assert!(missing.is_empty(), "not in KNOWN: {missing:?}");
    }
}
