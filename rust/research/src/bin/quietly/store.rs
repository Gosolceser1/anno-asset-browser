//! The driver's store of built shaders is the user's: it is full (1 GB, NVIDIA), and each program of a test pushed the
//! shaders of the user's own programs out of it, which were then built again while the user waited. So what draws for a
//! chat gets another one, the same for all chats.
//!
//! NVIDIA's driver looks for it in `AppData/Local/NVIDIA` below USERPROFILE, and keeps none where that folder is missing
//! (measured by the drawing helper with 621.47: `docs/shared/fixes/performance.md`, "Shaders ahead"). NOT COVERED: the
//! stores of other makers' drivers, which were not looked at.
use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::Handle;

const HOME: &str = "USERPROFILE";
/// In the folder for temporary files; who clears that loses nothing but some seconds.
pub(super) const FOLDER: &str = "anno-shader-store";
const STORE: &str = "AppData/Local/NVIDIA";
/// What else looks below USERPROFILE and has to be found there still: cargo and rustup, for tests that draw.
const TOOLS: [(&str, &str); 2] = [("CARGO_HOME", ".cargo"), ("RUSTUP_HOME", ".rustup")];
const OWN_TOKEN: isize = -4; // GetCurrentProcessToken, winnt's pseudo handle
const LONGEST: usize = 1024;

#[link(name = "userenv")]
unsafe extern "system" {
    fn GetUserProfileDirectoryW(token: Handle, path: *mut u16, length: *mut u32) -> i32;
}

/// The user's folder as Windows has it, whatever USERPROFILE says.
fn real_home() -> Option<PathBuf> {
    let (mut path, mut length) = ([0_u16; LONGEST], LONGEST as u32);
    // SAFETY: Windows writes at most `length` letters.
    let is_told =
        unsafe { GetUserProfileDirectoryW(OWN_TOKEN as Handle, path.as_mut_ptr(), &mut length) };
    let end = path.iter().position(|&own| own == 0)?;
    (is_told != 0 && end > 0).then(|| OsString::from_wide(&path[..end]).into())
}

/// Give that *command*, and all it starts, the store of the tests. Who has set a USERPROFILE of its own keeps that one.
pub fn gives(command: &mut Command) {
    let Some(real) = real_home() else {
        return eprintln!(
            "quietly: Windows does not name the user's folder: it draws with the user's store of shaders"
        );
    };
    let all = std::env::temp_dir().join(FOLDER);
    if let Err(why) = leads(command, std::env::var_os(HOME).as_deref(), &real, &all) {
        eprintln!("quietly: no store of shaders in {}: {why}; it uses the user's", all.display());
    }
}

fn leads(
    command: &mut Command,
    now: Option<&OsStr>,
    real: &Path,
    all: &Path,
) -> std::io::Result<()> {
    if now.is_some_and(|own| !own.eq_ignore_ascii_case(real)) {
        return Ok(());
    }
    std::fs::create_dir_all(all.join(STORE))?;
    command.env(HOME, all);
    for (name, folder) in TOOLS {
        if std::env::var_os(name).is_none() {
            command.env(name, real.join(folder));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home_of(command: &Command) -> Option<PathBuf> {
        let own = command.get_envs().find(|own| own.0 == HOME)?;
        own.1.map(PathBuf::from)
    }

    #[test]
    fn what_draws_gets_another_store_and_still_finds_cargo() {
        let real = real_home().unwrap();
        assert!(real.join("AppData").is_dir());
        let all = std::env::temp_dir().join(format!("quietly_store_{}", std::process::id()));
        let mut own = Command::new("x");
        let shouted = real.as_os_str().to_ascii_uppercase();
        leads(&mut own, Some(&shouted), &real, &all).unwrap();
        let has_store = all.join(STORE).is_dir();
        std::fs::remove_dir_all(&all).unwrap();
        assert!(has_store);
        assert_eq!(home_of(&own), Some(all));
        for (name, folder) in TOOLS {
            let told = own.get_envs().find(|own| own.0 == name).and_then(|own| own.1);
            assert!(
                std::env::var_os(name).is_some() || told == Some(real.join(folder).as_os_str())
            );
        }
    }

    #[test]
    fn who_has_a_store_of_its_own_keeps_it() {
        let (mut own, all) = (Command::new("x"), Path::new("not made"));
        leads(&mut own, Some(OsStr::new("C:/elsewhere")), Path::new("C:/Users/a"), all).unwrap();
        assert!(home_of(&own).is_none() && !all.exists());
    }
}
