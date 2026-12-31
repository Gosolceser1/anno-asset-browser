//! Where the two games are installed: Steam, Ubisoft Connect, the Epic launcher, the games' own installers and the list of
//! programs of Windows say it. Only when none of them names a game, the usual folders of all disks are looked into.
use std::collections::HashSet;
use std::fs::{read, read_dir};
use std::path::{Path, PathBuf};

use anno_files::game::Which;
use anno_files::json::Json;

use crate::system::{CURRENT_USER, LOCAL_MACHINE, Pointer, registry_names, registry_text};

const STEAM: [(isize, &str, &str); 3] = [
    (CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
    (LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
    (LOCAL_MACHINE, r"SOFTWARE\Valve\Steam", "InstallPath"),
];
/// A launcher of 32 bits writes into the first.
const SOFTWARE: [&str; 2] = [r"SOFTWARE\WOW6432Node", "SOFTWARE"];
const UBISOFT: &str = r"Ubisoft\Launcher\Installs";
/// Each game's own key, as the script says that installs it: `anno1800_install_script.vdf` and `anno8_install_script.vdf`
/// in the folder of the game.
const OWN: [(Which, &str); 2] =
    [(Which::Anno1800, r"Ubisoft\Anno 1800"), (Which::Anno117, r"Ubisoft\Anno 117 - Pax Romana")];
/// The programs that Windows can remove.
const PROGRAMS: &str = r"Microsoft\Windows\CurrentVersion\Uninstall";

/// Where people put games, on each disk: a launcher that was installed anew, or a copied folder, is named nowhere.
const USUAL: [&str; 14] = [
    "",
    "Games",
    "Epic Games",
    "SteamLibrary\\steamapps\\common",
    "Steam\\steamapps\\common",
    "Games\\Steam\\steamapps\\common",
    "Games\\SteamLibrary\\steamapps\\common",
    "Program Files (x86)\\Steam\\steamapps\\common",
    "Program Files\\Steam\\steamapps\\common",
    "Program Files (x86)\\Ubisoft\\Ubisoft Game Launcher\\games",
    "Ubisoft Game Launcher\\games",
    "Ubisoft\\Ubisoft Game Launcher\\games",
    "Ubisoft",
    "Program Files\\Epic Games",
];
const FIXED: u32 = 3; // DRIVE_FIXED

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLogicalDrives() -> u32;
    fn GetDriveTypeW(root: *const u16) -> u32;
}

pub use anno_files::which::{says, which, why};

/// The text of a file, also one of two bytes a letter, as the Epic launcher writes names that are not English.
fn text(file: &Path) -> String {
    let bytes = read(file).unwrap_or_default();
    match bytes.strip_prefix(&[0xFF, 0xFE]) {
        Some(own) => {
            let own: Vec<u16> =
                own.as_chunks::<2>().0.iter().map(|own| u16::from_le_bytes(*own)).collect();
            String::from_utf16_lossy(&own)
        }
        None => String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').into(),
    }
}

/// As Windows writes a folder: launchers also write `C:/Games/Anno 1800/`.
fn folder(own: impl AsRef<Path>) -> PathBuf {
    own.as_ref().components().collect()
}

/// What stands in quotes behind each *name* of a text such as `"path"  "D:\\Games"`.
fn told(text: &str, name: &str) -> Vec<PathBuf> {
    let name = format!("\"{name}\"");
    let behind = text.split(name.as_str()).skip(1);
    let quoted = behind.filter_map(|rest| rest.split('"').nth(1));
    quoted.map(|own| folder(own.replace("\\\\", "\\"))).collect()
}

/// The folders of games of all libraries that the Steam in these folders knows.
fn libraries(all: impl Iterator<Item = PathBuf>) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for steam in all {
        for list in ["steamapps", "config"] {
            found.extend(told(&text(&steam.join(list).join("libraryfolders.vdf")), "path"));
        }
        found.push(folder(steam));
    }
    found.into_iter().map(|own| own.join("steamapps").join("common")).collect()
}

fn steam() -> Vec<PathBuf> {
    let known = STEAM.iter().filter_map(|&(hive, key, value)| {
        registry_text(hive as Pointer, key, value).map(PathBuf::from)
    });
    let usual = ["ProgramFiles(x86)", "ProgramFiles"].into_iter().filter_map(std::env::var_os);
    libraries(known.chain(usual.map(|own| PathBuf::from(own).join("Steam"))))
}

/// A folder that a key of the whole computer names.
fn registered(key: &str, value: &str) -> Option<PathBuf> {
    registry_text(LOCAL_MACHINE as Pointer, key, value).map(folder)
}

fn ubisoft() -> Vec<PathBuf> {
    let mut found = Vec::new();
    for software in SOFTWARE {
        let key = format!(r"{software}\{UBISOFT}");
        let names = registry_names(LOCAL_MACHINE as Pointer, &key).into_iter();
        found.extend(names.filter_map(|own| registered(&format!(r"{key}\{own}"), "InstallDir")));
        // Where the launcher itself is, its games are too, if nobody chose another folder.
        let launcher = registered(&format!(r"{software}\Ubisoft\Launcher"), "InstallDir");
        found.extend(launcher.map(|own| own.join("games")));
    }
    let usual = std::env::var_os("ProgramFiles(x86)")
        .map(|own| PathBuf::from(own).join(r"Ubisoft\Ubisoft Game Launcher\games"));
    found.into_iter().chain(usual).collect()
}

/// The folders that the installers of the games wrote down, each where it is of its own game.
fn own_keys() -> Vec<PathBuf> {
    let keys = SOFTWARE.iter().flat_map(|software| OWN.map(|(game, key)| (game, software, key)));
    let found = keys.filter_map(|(game, software, key)| {
        Some((game, registered(&format!(r"{software}\{key}"), "installdir")?))
    });
    found.filter(|(game, folder)| which(folder) == Some(*game)).map(|own| own.1).collect()
}

/// The folder in one file of the Epic launcher.
fn epic_place(text: &str) -> Option<PathBuf> {
    Json::read(text)?.get("InstallLocation")?.text().map(folder)
}

fn epic() -> Vec<PathBuf> {
    let Some(data) = std::env::var_os("ProgramData") else { return Vec::new() };
    let lists = PathBuf::from(data).join(r"Epic\EpicGamesLauncher\Data\Manifests");
    let files = read_dir(lists).into_iter().flatten().flatten();
    files.filter_map(|file| epic_place(&text(&file.path()))).collect()
}

/// What Windows lists under "Installed apps" with that word in its name.
fn programs() -> Vec<PathBuf> {
    let everybody = SOFTWARE.map(|own| (LOCAL_MACHINE as Pointer, format!(r"{own}\{PROGRAMS}")));
    let user = (CURRENT_USER as Pointer, format!(r"Software\{PROGRAMS}"));
    let mut found = Vec::new();
    for (hive, all) in everybody.into_iter().chain([user]) {
        for name in registry_names(hive, &all) {
            let of = |value: &str| registry_text(hive, &format!(r"{all}\{name}"), value);
            if of("DisplayName").is_some_and(|own| own.contains("Anno")) {
                found.extend(of("InstallLocation").map(folder));
            }
        }
    }
    found
}

/// The disks that are built in; one of a network or an empty reader would hold up the start.
fn disks() -> Vec<PathBuf> {
    // SAFETY: it takes nothing.
    let there = unsafe { GetLogicalDrives() };
    let all = (0..26).filter(|own| there >> own & 1 == 1);
    let named = all.map(|own| format!("{}:\\", char::from(b'A' + own as u8)));
    let is_fixed = |own: &String| {
        let own: Vec<u16> = own.encode_utf16().chain([0]).collect();
        // SAFETY: the name ends with 0 and outlives the call.
        unsafe { GetDriveTypeW(own.as_ptr()) == FIXED }
    };
    named.filter(is_fixed).map(PathBuf::from).collect()
}

/// The usual folders of games on a *disk*.
fn usual(disk: &Path) -> impl Iterator<Item = PathBuf> {
    USUAL.into_iter().map(move |own| folder(disk.join(own)))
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

/// The games in the folders *roots*, or one deeper, each once.
fn games(roots: impl IntoIterator<Item = PathBuf>) -> Vec<(Which, PathBuf)> {
    let (mut found, mut seen) = (Vec::new(), HashSet::new());
    for root in roots {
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

/// All that are installed: those that the user has set, then the one a launcher names first.
pub fn all() -> Vec<(Which, PathBuf)> {
    let own = set(|name| std::env::var_os(name).map(PathBuf::from));
    let launchers = steam().into_iter().chain(ubisoft()).chain(epic());
    let found = games(own.chain(launchers).chain(own_keys()).chain(programs()));
    if found.is_empty() { games(disks().iter().flat_map(|own| usual(own))) } else { found }
}

/// The game that somebody means who chose a folder of it, or the one it lies in: *chosen* itself, one of the
/// folders around it, or the only game one or two deeper. None: none, or more than one.
pub fn near(chosen: &Path) -> Option<(Which, PathBuf)> {
    if let Some(own) = chosen.ancestors().find_map(|own| Some((which(own)?, own.to_path_buf()))) {
        return Some(own);
    }
    let inside = read_dir(chosen).into_iter().flatten().flatten().map(|own| own.path());
    let mut found = games(std::iter::once(chosen.to_path_buf()).chain(inside));
    if found.len() == 1 { found.pop() } else { None }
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
    own.ok_or_else(|| format!("Anno {word} is not found on this computer: write its folder instead, the one with \"maindata\" in it"))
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
        let epic = r#"{ "InstallLocation": "E:\\Spiele \u00fc/Anno1800/", "AppName": "x" }"#;
        assert_eq!(epic_place(epic), Some(PathBuf::from(r"E:\Spiele ü\Anno1800")));
        assert!(told("", "path").is_empty() && epic_place("{}").is_none());
    }

    /// A made-up computer in a folder of its own, gone afterwards.
    struct Disk(PathBuf);

    impl Disk {
        fn new(name: &str) -> Self {
            let own = std::env::temp_dir().join(format!("anno-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&own).unwrap();
            Self(own.canonicalize().unwrap())
        }

        fn game(&self, place: &str, which: Which) -> (Which, PathBuf) {
            let own = self.0.join(place);
            std::fs::create_dir_all(own.join("maindata")).unwrap();
            let index = if which == Which::Anno117 { "file_h.db" } else { "file.db" };
            std::fs::write(own.join("maindata").join(index), b"").unwrap();
            (which, own)
        }
    }

    impl Drop for Disk {
        fn drop(&mut self) {
            _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_library_on_another_disk_is_found() {
        let own = Disk::new("library");
        let game = own.game(r"other disk ü\steamapps\common\Anno 1800", Which::Anno1800);
        let steam = own.0.join("Steam");
        std::fs::create_dir_all(steam.join("steamapps")).unwrap();
        let place = own.0.join("other disk ü").display().to_string().replace('\\', "\\\\");
        let list = format!("\"libraryfolders\" {{ \"1\" {{ \"path\"\t\t\"{place}\" }} }}");
        std::fs::write(steam.join("steamapps").join("libraryfolders.vdf"), list).unwrap();
        assert_eq!(games(libraries([steam].into_iter())), [game]);
    }

    #[test]
    fn a_text_of_two_bytes_a_letter_is_read() {
        let own = Disk::new("letters");
        let line = r#"{ "InstallLocation": "D:\\Игры\\Anno1800" }"#;
        let bytes = [0xFEFF].into_iter().chain(line.encode_utf16()).flat_map(u16::to_le_bytes);
        let file = own.0.join("a.item");
        std::fs::write(&file, bytes.collect::<Vec<u8>>()).unwrap();
        assert_eq!(epic_place(&text(&file)), Some(PathBuf::from(r"D:\Игры\Anno1800")));
    }

    #[test]
    fn a_game_that_no_launcher_names_is_found_on_its_disk() {
        let own = Disk::new("usual");
        let first = own.game("Anno 117", Which::Anno117);
        let second = own.game(r"Games\Anno 1800", Which::Anno1800);
        let third = own.game(r"SteamLibrary\steamapps\common\Anno 1800", Which::Anno1800);
        own.game(r"Work\deep\in\it", Which::Anno1800);
        assert_eq!(games(usual(&own.0)), [first, second, third]);
    }

    #[test]
    fn a_folder_near_the_game_means_it() {
        let own = Disk::new("near");
        let game = own.game(r"common\Anno 1800", Which::Anno1800);
        std::fs::create_dir_all(game.1.join(r"Bin\Win64")).unwrap();
        for chosen in ["", "common", r"common\Anno 1800", r"common\Anno 1800\Bin\Win64"] {
            assert_eq!(near(&own.0.join(chosen)).as_ref(), Some(&game), "{chosen}");
        }
        own.game(r"common\Anno 117", Which::Anno117);
        assert_eq!(near(&own.0.join("common")), None);
    }
}
