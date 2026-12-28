//! Whether the user has the program open: tools/bin/anno_asset_browser.exe, beside the folder that
//! this one lies in. Test programs have another place, and do not count.
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;

use crate::Handle;

const PROGRAM: &str = "bin/anno_asset_browser.exe";
const ASKS: u32 = 0x1000; // PROCESS_QUERY_LIMITED_INFORMATION
const MOST: usize = 4096; // programs that run at once
const LONGEST: usize = 1024; // letters of a path

#[link(name = "kernel32")]
unsafe extern "system" {
    fn K32EnumProcesses(all: *mut u32, room: u32, used: *mut u32) -> i32;
    fn OpenProcess(access: u32, inherits: i32, number: u32) -> Handle;
    fn QueryFullProcessImageNameW(own: Handle, form: u32, name: *mut u16, long: *mut u32) -> i32;
    fn CloseHandle(own: Handle) -> i32;
}

/// The numbers of all programs that run.
fn all() -> Vec<u32> {
    let (mut found, mut used) = (vec![0; MOST], 0);
    let room = size_of_val(found.as_slice()) as u32;
    // SAFETY: Windows writes no more than *room* bytes into *found*.
    let is_told = unsafe { K32EnumProcesses(found.as_mut_ptr(), room, &mut used) } != 0;
    found.truncate(if is_told { used as usize / size_of::<u32>() } else { 0 });
    found
}

/// The file of the program with that *number*; None: it is not told, or runs no more.
fn file_of(number: u32) -> Option<PathBuf> {
    let (mut name, mut long) = ([0; LONGEST], LONGEST as u32);
    // SAFETY: the name has room for *long* letters, and the handle is closed once.
    let is_told = unsafe {
        let own = OpenProcess(ASKS, 0, number);
        if own == null_mut() {
            return None;
        }
        let is_told = QueryFullProcessImageNameW(own, 0, name.as_mut_ptr(), &mut long) != 0;
        CloseHandle(own);
        is_told
    };
    is_told.then(|| std::ffi::OsString::from_wide(&name[..long as usize]).into())
}

fn runs(program: &Path) -> bool {
    let Ok(program) = program.canonicalize() else { return false };
    let is_it = |own: PathBuf| {
        own.file_name() == program.file_name() && own.canonicalize().is_ok_and(|own| own == program)
    };
    all().into_iter().filter_map(file_of).any(is_it)
}

/// Whether the user looks at the program now.
pub fn is_open() -> bool {
    let own = std::env::current_exe().ok();
    let tools = own.as_deref().and_then(Path::parent).and_then(Path::parent);
    tools.is_some_and(|tools| runs(&tools.join(PROGRAM)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_that_runs_is_found_by_its_file() {
        let own = std::env::current_exe().unwrap();
        assert!(runs(&own));
        assert!(!runs(&own.with_file_name("no such program.exe")));
    }
}
