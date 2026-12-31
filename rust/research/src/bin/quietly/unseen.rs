//! A program on a desktop of its own that no screen shows. Its windows, menus and boxes cover
//! nobody's work and take the keys from nobody; what it starts is there as well.
use std::ffi::OsStr;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::ptr::{null, null_mut};
use std::{env, io};

use crate::Handle;
use crate::job::Job;

/// STARTUPINFOW
#[repr(C)]
struct Start {
    size: u32,
    reserved: *const u16,
    desktop: *const u16,
    title: *const u16,
    place: [u32; 7],
    flags: u32,
    shows: u32,
    more: *const u8,
    streams: [Handle; 3],
}

/// PROCESS_INFORMATION
#[repr(C)]
struct Started {
    process: Handle,
    thread: Handle,
    numbers: [u32; 2],
}

#[link(name = "user32")]
unsafe extern "system" {
    fn CreateDesktopW(
        name: *const u16,
        device: *const u16,
        mode: *const u8,
        flags: u32,
        access: u32,
        security: *const u8,
    ) -> Handle;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCommandLineW() -> *const u16;
    fn GetStdHandle(which: u32) -> Handle;
    fn SetHandleInformation(own: Handle, mask: u32, flags: u32) -> i32;
    fn CreateProcessW(
        program: *const u16,
        line: *mut u16,
        security: *const u8,
        of_thread: *const u8,
        inherits: i32,
        flags: u32,
        environment: *const u8,
        folder: *const u16,
        start: *const Start,
        started: *mut Started,
    ) -> i32;
    fn WaitForSingleObject(own: Handle, milliseconds: u32) -> u32;
    fn GetExitCodeProcess(process: Handle, code: *mut u32) -> i32;
}

const ALL: u32 = 0x1000_0000; // GENERIC_ALL
const WITH_STREAMS: u32 = 0x100; // STARTF_USESTDHANDLES
const FOREVER: u32 = u32::MAX;

fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain([0]).collect()
}

/// What stands behind the first *many* words of a line, as it was typed.
fn behind(line: &str, many: usize) -> &str {
    let mut left = line.trim_start();
    for _ in 0..many {
        let mut is_quoted = false;
        let end = left.find(|own: char| {
            is_quoted ^= own == '"';
            own.is_whitespace() && !is_quoted
        });
        left = left[end.unwrap_or(left.len())..].trim_start();
    }
    left
}

/// This program once more, on a new desktop, with the rest of its own line behind *word*; the
/// answer is its exit code.
pub fn runs(word: &str) -> io::Result<u32> {
    // SAFETY: Windows keeps the line until the program ends and does not change it; it ends with a
    // 0, so all letters before that may be read.
    let line = unsafe {
        let own = GetCommandLineW();
        let long = (0..).take_while(|&at| *own.add(at) != 0).count();
        std::ffi::OsString::from_wide(std::slice::from_raw_parts(own, long))
    };
    let line = line.into_string().map_err(|_| io::Error::other("the line is no text"))?;
    let line = format!("quietly {word} {}", behind(&line, 2));
    let (program, mut line) = (wide(env::current_exe()?.as_os_str()), wide(line.as_ref()));
    let name = wide(format!("AnnoUnseen{}", std::process::id()).as_ref());
    // SAFETY: every text ends with a 0 and outlives the calls; `line` may be written to, as Windows asks for; `Start`
    // and `Started` have the layout and the size of Windows' own (a test holds the size); null stands only where
    // Windows allows it. The handle of the process stays open, so it is valid for the calls below.
    unsafe {
        // Windows takes it away when nobody is on it and this program has ended.
        if CreateDesktopW(name.as_ptr(), null(), null(), 0, ALL, null()).is_null() {
            return Err(io::Error::last_os_error());
        }
        let streams = [-10_i32, -11, -12].map(|own| GetStdHandle(own as u32));
        streams.iter().for_each(|&own| _ = SetHandleInformation(own, 1, 1));
        let start = Start {
            size: size_of::<Start>() as u32,
            reserved: null(),
            desktop: name.as_ptr(),
            title: null(),
            place: [0; 7],
            flags: WITH_STREAMS,
            shows: 0,
            more: null(),
            streams,
        };
        let mut own = Started { process: null_mut(), thread: null_mut(), numbers: [0; 2] };
        let (exe, line, none) = (program.as_ptr(), line.as_mut_ptr(), null());
        if CreateProcessW(exe, line, none, none, 1, 0, none, null(), &start, &mut own) == 0 {
            return Err(io::Error::last_os_error());
        }
        let _job = Job::of(own.process)?;
        let mut code = 1;
        WaitForSingleObject(own.process, FOREVER);
        GetExitCodeProcess(own.process, &mut code);
        Ok(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_of_the_command_stay_as_they_were_typed() {
        let line = r#""C:\Program Files\quietly.exe"  unseen bash -c "a  \"b\"" c"#;
        assert_eq!(behind(line, 2), r#"bash -c "a  \"b\"" c"#);
        assert_eq!(behind("quietly unseen", 2), "");
        assert_eq!(size_of::<Start>(), 104);
    }
}
