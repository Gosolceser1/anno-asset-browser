//! Where the questions lie. This library stands in Binary Ninja's folder of plugins, so a text beside it says where
//! the project's `tools` folder is. No path of the PC that built it is in here.
use std::ffi::{OsString, c_void};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

const FROM_ADDRESS: u32 = 4; // GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS: an address in the library, not its name
const NOT_COUNTED: u32 = 2; // GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT
const LONGEST: usize = 0x8000; // letters of a path in Windows

#[link(name = "kernel32", kind = "raw-dylib")]
#[allow(non_snake_case)]
unsafe extern "system" {
    fn GetModuleHandleExW(flags: u32, address: *const c_void, found: *mut *mut c_void) -> i32;
    fn GetModuleFileNameW(library: *mut c_void, to: *mut u16, letters: u32) -> u32;
}

/// A path as Windows takes it, with a 0 at its end.
pub fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

/// The file that this library was loaded from.
fn own() -> Option<PathBuf> {
    static HERE: u8 = 0;
    let mut library = std::ptr::null_mut();
    let mut letters = vec![0_u16; LONGEST];
    // SAFETY: `HERE` lies in this library, which stays loaded while its code runs; the buffer has as many letters as
    // are told.
    let count = unsafe {
        let here = (&raw const HERE).cast();
        if GetModuleHandleExW(FROM_ADDRESS | NOT_COUNTED, here, &mut library) == 0 {
            return None;
        }
        GetModuleFileNameW(library, letters.as_mut_ptr(), LONGEST as u32) as usize
    };
    // 0: an error; as many as there is room for: cut off.
    (1..LONGEST).contains(&count).then(|| OsString::from_wide(&letters[..count]).into())
}

/// The folder `tools` by the text beside the plugin at *own*. The library with the questions is in it.
fn beside(own: &Path) -> Result<PathBuf, String> {
    let told = own.with_extension("txt");
    let text = std::fs::read_to_string(&told).map_err(|why| {
        format!("{}: {why}. It has one line: the folder `tools` of the project", told.display())
    })?;
    // Windows PowerShell puts a mark at the beginning of a text.
    let tools = Path::new(text.trim_start_matches('\u{feff}').trim());
    let library = library(tools);
    if tools.is_absolute() && library.is_file() {
        Ok(tools.into())
    } else {
        Err(format!("{}: not there. The folder is told in {}", library.display(), told.display()))
    }
}

pub fn library(tools: &Path) -> PathBuf {
    tools.join("dev").join("binja").join("anno_binja.dll")
}

pub fn tools() -> Result<PathBuf, String> {
    beside(&own().ok_or("the plugin does not find its own file")?)
}

/// A *job* lies in Temp, where anybody can write. The folder whose exes it asks about must be *tools*, each time
/// that it names one; a job that names none is refused by the library.
pub fn asks_ours(job: &str, tools: &Path) -> Result<(), String> {
    let whole = |path: &Path| std::fs::canonicalize(path).ok();
    let ours = whole(tools);
    let other = job
        .lines()
        .filter_map(|line| line.strip_prefix("tools "))
        .find(|own| ours.is_none() || whole(Path::new(own)) != ours);
    other.map_or(Ok(()), |own| {
        Err(format!(
            "it asks about the exes in {own}, and only those in {} are ours",
            tools.display()
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::{asks_ours, beside, own};

    #[test]
    fn it_knows_its_own_file() {
        assert_eq!(own().unwrap(), std::env::current_exe().unwrap());
    }

    #[test]
    fn the_text_beside_it_leads_to_the_library() {
        let folder = std::env::temp_dir().join(format!("anno-Übung-{}", std::process::id()));
        let tools = folder.join("the tools");
        let plugin = folder.join("host.dll");
        std::fs::create_dir_all(tools.join("dev/binja")).unwrap();
        assert!(beside(&plugin).unwrap_err().contains("host.txt"));
        let text = format!("\u{feff}{}\r\n", tools.display());
        std::fs::write(folder.join("host.txt"), text).unwrap();
        assert!(beside(&plugin).unwrap_err().contains("not there"));
        let library = tools.join("dev").join("binja").join("anno_binja.dll");
        std::fs::write(&library, "").unwrap();
        assert_eq!(beside(&plugin).as_ref(), Ok(&tools));
        let job = |own: &std::path::Path| {
            format!("id 1\ngame 117\ntools {}\nword views\n", own.display())
        };
        assert_eq!(asks_ours(&job(&tools), &tools), Ok(()));
        assert_eq!(asks_ours(&job(&tools.join("dev").join("..")), &tools), Ok(()), "the same one");
        let told = asks_ours(&job(&folder), &tools).unwrap_err();
        assert!(told.contains("only those in"), "{told}");
        assert!(asks_ours(&(job(&tools) + &job(&folder)), &tools).is_err(), "the second one too");
        assert!(asks_ours(&job(&folder.join("not there")), &tools).is_err());
        std::fs::write(folder.join("host.txt"), "the tools").unwrap();
        assert!(beside(&plugin).is_err(), "a path from nowhere");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
