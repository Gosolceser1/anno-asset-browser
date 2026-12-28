//! Where the two games are installed: Steam, Ubisoft Connect and the Epic launcher say it.
use std::collections::HashSet;
use std::fs::{read_dir, read_to_string};
use std::path::{Path, PathBuf};

use anno_files::game::Which;

use crate::system::{CURRENT_USER, LOCAL_MACHINE, Pointer, registry_names, registry_text};

const STEAM: [(isize, &str, &str); 3] = [
    (CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
    (LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
    (LOCAL_MACHINE, r"SOFTWARE\Valve\Steam", "InstallPath"),
];
const UBISOFT: &str = r"SOFTWARE\WOW6432Node\Ubisoft\Launcher\Installs";

pub use anno_files::which::{says, which, why};

/// What stands in quotes behind each *name* of a text such as `"path"  "D:\\Games"`.
fn told(text: &str, name: &str) -> Vec<PathBuf> {
    let name = format!("\"{name}\"");
    let behind = text.split(name.as_str()).skip(1);
    let quoted = behind.filter_map(|rest| rest.split('"').nth(1));
    quoted.map(|own| PathBuf::from(own.replace("\\\\", "\\"))).collect()
}

fn steam() -> Vec<PathBuf> {
    let known = STEAM.iter().filter_map(|&(hive, key, value)| {
        registry_text(hive as Pointer, key, value).map(PathBuf::from)
    });
    let usual = ["ProgramFiles(x86)", "ProgramFiles"].into_iter().filter_map(std::env::var_os);
    let mut found = Vec::new();
    for steam in known.chain(usual.map(|own| PathBuf::from(own).join("Steam"))) {
        for list in ["steamapps", "config"] {
            let text = read_to_string(steam.join(list).join("libraryfolders.vdf"));
            found.extend(told(&text.unwrap_or_default(), "path"));
        }
        found.push(steam);
    }
    found.into_iter().map(|own| own.join("steamapps").join("common")).collect()
}

fn ubisoft() -> Vec<PathBuf> {
    let names = registry_names(LOCAL_MACHINE as Pointer, UBISOFT).into_iter();
    let folder =
        |name| registry_text(LOCAL_MACHINE as Pointer, &format!(r"{UBISOFT}\{name}"), "InstallDir");
    let usual = std::env::var_os("ProgramFiles(x86)")
        .map(|own| PathBuf::from(own).join(r"Ubisoft\Ubisoft Game Launcher\games"));
    names.filter_map(folder).map(PathBuf::from).chain(usual).collect()
}

fn epic() -> Vec<PathBuf> {
    let Some(data) = std::env::var_os("ProgramData") else { return Vec::new() };
    let lists = PathBuf::from(data).join(r"Epic\EpicGamesLauncher\Data\Manifests");
    let files = read_dir(lists).into_iter().flatten().flatten();
    let texts = files.filter_map(|file| read_to_string(file.path()).ok());
    texts.flat_map(|text| told(&text, "InstallLocation")).collect()
}

/// What the user has set for a game that no launcher knows, as app/anno_rda_extract.py reads it.
const SET: [(Which, &str); 3] = [
    (Which::Anno117, "ANNO117_DIR"),
    (Which::Anno117, "ANNO117_PATH"),
    (Which::Anno1800, "ANNO1800_DIR"),
];

/// The folders in the settings that *value* reads, where they are of the game they are set for.
fn set(value: impl Fn(&str) -> Option<PathBuf>) -> impl Iterator<Item = PathBuf> {
    let own = SET.into_iter().filter_map(move |(game, name)| Some((game, value(name)?)));
    own.filter(|(game, folder)| which(folder) == Some(*game)).map(|own| own.1)
}

/// All that are installed: those that the user has set, then the one a launcher names first.
pub fn all() -> Vec<(Which, PathBuf)> {
    let (mut found, mut seen) = (Vec::new(), HashSet::new());
    let own = set(|name| std::env::var_os(name).map(PathBuf::from));
    for root in own.chain(steam()).chain(ubisoft()).chain(epic()) {
        let inside = read_dir(&root).into_iter().flatten().flatten().map(|own| own.path());
        for folder in std::iter::once(root).chain(inside) {
            if let Some(which) = which(&folder)
                && seen.insert(folder.canonicalize().unwrap_or_else(|_| folder.clone()))
            {
                found.push((which, folder));
            }
        }
    }
    found
}

/// Whether both are the same folder on the disk, however they are written.
pub fn is_same(one: &Path, other: &Path) -> bool {
    let real = |own: &Path| own.canonicalize().ok();
    one == other || real(one).is_some_and(|own| real(other) == Some(own))
}

/// The folder that a line for a terminal means: 1800 and 117 are the installed games.
pub fn meant(word: &str) -> Result<PathBuf, String> {
    let which = match word {
        "1800" => Which::Anno1800,
        "117" => Which::Anno117,
        _ => return Ok(word.into()),
    };
    let own = all().into_iter().find(|own| own.0 == which).map(|own| own.1);
    own.ok_or_else(|| format!("Anno {word} is not found on this computer: name its folder"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_taken_as_it_is() {
        assert_eq!(meant(r"D:\Anno 1800"), Ok(PathBuf::from(r"D:\Anno 1800")));
    }

    #[test]
    fn a_folder_is_known_however_it_is_written() {
        let own = std::env::temp_dir();
        assert!(is_same(&own, &own.join(".")) && !is_same(&own, Path::new("no such folder")));
        assert!(is_same(Path::new("no such folder"), Path::new("no such folder")));
    }

    #[test]
    fn folders_are_read_from_the_lists_of_the_launchers() {
        let steam = "\"0\" { \"path\"\t\t\"D:\\\\Games\\\\Steam\" \"label\" \"\" }";
        assert_eq!(told(steam, "path"), [PathBuf::from(r"D:\Games\Steam")]);
        let epic = r#"{ "InstallLocation": "E:\\Anno1800", "AppName": "x" }"#;
        assert_eq!(told(epic, "InstallLocation"), [PathBuf::from(r"E:\Anno1800")]);
        assert!(told("", "path").is_empty());
    }
}
