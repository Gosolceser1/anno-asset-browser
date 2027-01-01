//! Keep the settings and browser cache of unseen runs apart from the signed-in user's.
//! Set only the child's environment. An env wrapper can still supply its own scratch folders.
use std::ffi::OsString;
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::null_mut;

use crate::Handle;

const NAMES: [&str; 2] = ["APPDATA", "LOCALAPPDATA"];
// CSIDL_APPDATA and CSIDL_LOCAL_APPDATA in ShlObj_core.h, not derived from USERPROFILE.
const FOLDERS: [i32; 2] = [0x001a, 0x001c];

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHGetFolderPathW(
        window: Handle,
        folder: i32,
        user: Handle,
        flags: u32,
        path: *mut u16,
    ) -> i32;
}

fn known(folder: i32) -> io::Result<PathBuf> {
    let mut path = [0u16; 260];
    // SAFETY: Windows accepts null for the reserved window and current user. The output
    // is a live, writable MAX_PATH buffer of UTF-16 code units for this synchronous call.
    let code = unsafe { SHGetFolderPathW(null_mut(), folder, null_mut(), 0, path.as_mut_ptr()) };
    let end = path.iter().position(|&x| x == 0);
    match end {
        Some(n) if n > 0 && code == 0 => {
            PathBuf::from(OsString::from_wide(&path[..n])).canonicalize()
        }
        _ => Err(io::Error::other(format!("Windows profile lookup failed ({code:#x})"))),
    }
}

// Existing junctions, short names and redirected profile folders can alias the real path.
fn inherited(
    path: &Path,
    real: &[PathBuf; 2],
    resolve: impl Fn(&Path) -> io::Result<PathBuf>,
) -> io::Result<bool> {
    if !path.is_absolute() {
        return Ok(true);
    }
    match resolve(path) {
        Ok(path) => Ok(real.iter().any(|p| p.as_os_str().eq_ignore_ascii_case(path.as_os_str()))),
        Err(why) if why.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(why) => Err(why),
    }
}

fn fresh() -> io::Result<PathBuf> {
    let temp = std::env::temp_dir().join(crate::store::FOLDER).join("unseen");
    std::fs::create_dir_all(&temp)?;
    let run = reserve(&temp, std::process::id(), |path| std::fs::create_dir(path))?;
    for name in NAMES {
        std::fs::create_dir(run.join(name))?;
    }
    Ok(run)
}

fn reserve(
    temp: &Path,
    id: u32,
    mut create: impl FnMut(&Path) -> io::Result<()>,
) -> io::Result<PathBuf> {
    for n in 0u64.. {
        let path = temp.join(format!("{id}-{n}"));
        match create(&path) {
            Err(why) if why.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(why) => return Err(why),
            Ok(()) => return Ok(path),
        }
    }
    Err(io::Error::other("no free unseen settings directory"))
}

pub fn isolate(command: &mut Command) -> io::Result<()> {
    let [roaming, local] = FOLDERS.map(known);
    let real = [roaming?, local?];
    let paths = NAMES.map(|name| std::env::var_os(name).map(PathBuf::from));
    apply(command, paths, |path| inherited(path, &real, Path::canonicalize), fresh)
}

fn apply(
    command: &mut Command,
    mut paths: [Option<PathBuf>; 2],
    is_user: impl Fn(&Path) -> io::Result<bool>,
    fresh: impl FnOnce() -> io::Result<PathBuf>,
) -> io::Result<()> {
    // An explicit env assignment overrides Command::env. Never pretend that we can
    // redirect one pointing at a user's folder.
    if Path::new(command.get_program())
        .file_stem()
        .is_some_and(|name| name.eq_ignore_ascii_case("env"))
    {
        for arg in command.get_args() {
            let word = arg.to_string_lossy();
            if word.starts_with('-') {
                continue;
            }
            let Some((key, value)) = word.split_once('=') else { break };
            if let Some(i) = NAMES.iter().position(|name| name.eq_ignore_ascii_case(key)) {
                let path = PathBuf::from(value);
                if is_user(&path)? {
                    return Err(io::Error::other(format!(
                        "env {key} needs an absolute scratch path"
                    )));
                }
                paths[i] = Some(path);
            }
        }
    }
    let mut redirect = [false; 2];
    for (flag, path) in redirect.iter_mut().zip(paths) {
        *flag = match path {
            None => true,
            Some(path) => is_user(&path)?,
        };
    }
    if redirect.contains(&true) {
        let run = fresh()?;
        for (name, needed) in NAMES.into_iter().zip(redirect) {
            if needed {
                let folder = run.join(name);
                eprintln!("quietly unseen: {name} = {}", folder.display());
                command.env(name, folder);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(path: &Path) -> io::Result<bool> {
        let real = ["X:/fake-profile/Roaming".into(), "X:/fake-profile/Local".into()];
        inherited(path, &real, |path| Ok(path.to_owned()))
    }

    #[test]
    fn profile_aliases_redirect_and_lookup_errors_stop_the_launch() {
        let real = ["X:/fake-profile/Roaming".into(), "X:/fake-profile/Local".into()];
        let alias = Path::new("X:/alias");
        assert!(inherited(alias, &real, |_| Ok("X:/FAKE-PROFILE/local".into())).unwrap());
        assert!(inherited(alias, &real, |_| Err(io::ErrorKind::PermissionDenied.into())).is_err());
        assert!(!inherited(alias, &real, |_| Err(io::ErrorKind::NotFound.into())).unwrap());
        assert!(profile(Path::new("relative")).unwrap());
    }

    fn settings(command: &Command, name: &str) -> Option<PathBuf> {
        let entry = command.get_envs().find(|own| own.0 == name)?;
        entry.1.map(PathBuf::from)
    }

    #[test]
    fn only_hidden_commands_get_private_settings_for_all_durations() {
        use crate::{HIDDEN, HOUR, LONG, Turn, requested_turn};
        for (prefix, expected, isolated) in [
            (vec![HIDDEN], Some(Turn::Unseen), true),
            (vec![HIDDEN, LONG], Some(Turn::Long), true),
            (vec![HIDDEN, HOUR], Some(Turn::Hour), true),
            (vec!["picture", LONG], Some(Turn::Long), false),
            (vec!["picture"], Some(Turn::Picture), false),
            (vec!["build"], Some(Turn::Build), false),
            (vec!["look"], Some(Turn::Look), false),
            (vec![], None, false),
        ] {
            let args = ["viewer", "--tour", "fake.txt"];
            let mut words = prefix.into_iter().chain(args).map(OsString::from).peekable();
            assert!(requested_turn(&mut words) == (expected, isolated));
            assert!(words.eq(args.map(OsString::from)));
        }
    }

    #[test]
    fn reused_process_ids_cannot_reuse_old_diagnostics() {
        let temp = Path::new("X:/scratch");
        let mut used = std::collections::HashSet::new();
        let mut create = |path: &Path| {
            if used.insert(path.to_owned()) {
                Ok(())
            } else {
                Err(io::ErrorKind::AlreadyExists.into())
            }
        };
        assert_eq!(reserve(temp, 42, &mut create).unwrap(), temp.join("42-0"));
        assert_eq!(reserve(temp, 42, &mut create).unwrap(), temp.join("42-1"));
    }

    #[test]
    fn separate_runs_redirect_both_real_and_missing_values() {
        for run in ["X:/scratch/a", "X:/scratch/b"] {
            let mut command = Command::new("viewer");
            let inherited = [Some("X:/fake-profile/Roaming".into()), None];
            apply(&mut command, inherited, profile, || Ok(run.into())).unwrap();
            for name in NAMES {
                assert_eq!(settings(&command, name), Some(Path::new(run).join(name)));
            }
        }
    }

    #[test]
    fn explicit_scratch_survives_for_direct_and_wrapped_commands() {
        let mut direct = Command::new("viewer");
        let paths = [Some("X:/own".into()), Some("X:/fake-profile/Local".into())];
        apply(&mut direct, paths, profile, || Ok("X:/scratch".into())).unwrap();
        assert_eq!(settings(&direct, "APPDATA"), None);
        assert_eq!(settings(&direct, "LOCALAPPDATA"), Some("X:/scratch/LOCALAPPDATA".into()));
        let mut wrapper = Command::new("X:/tools/env.exe");
        let args = ["TEMP=X:/temp", "APPDATA=X:/own", "LOCALAPPDATA=X:/local", "viewer", "--tour"];
        wrapper.args(args);
        apply(&mut wrapper, [None, None], profile, || panic!("no defaults needed")).unwrap();
        assert!(wrapper.get_envs().next().is_none());
        assert!(wrapper.get_args().eq(args.map(std::ffi::OsStr::new)));
    }

    #[test]
    fn shows_tours_keep_explicit_settings_and_temp_arguments() {
        for repeat in [false, true] {
            let mut wrapper = Command::new("X:/Program Files/Git/usr/bin/env.exe");
            let root = r"X:\scratch/data/tour";
            let inherited = ["settings", "local"].map(|folder| Some(Path::new(root).join(folder)));
            if repeat {
                wrapper.args([
                    format!("APPDATA={root}/settings"),
                    format!("LOCALAPPDATA={root}/local"),
                ]);
            }
            wrapper.args([format!("TEMP={root}/temp"), format!("TMP={root}/temp")]);
            wrapper.args(["viewer", "--test", "--tour", "X:/scratch/data/tour/tour.txt"]);
            let before: Vec<_> = wrapper.get_args().map(OsString::from).collect();
            apply(&mut wrapper, inherited, profile, || panic!("scratch already supplied")).unwrap();
            assert!(wrapper.get_envs().next().is_none());
            assert!(wrapper.get_args().eq(before));
        }
    }

    #[test]
    fn no_fallback_to_user_paths_on_failure() {
        let mut wrapper = Command::new("env");
        wrapper.args(["AppData=X:/fake-profile/Roaming", "viewer"]);
        assert!(apply(&mut wrapper, [None, None], profile, || panic!()).is_err());
        let mut direct = Command::new("viewer");
        let failed = || Err(io::Error::other("no scratch"));
        assert!(apply(&mut direct, [None, None], profile, failed).is_err());
        assert!(direct.get_envs().next().is_none());
    }
}
