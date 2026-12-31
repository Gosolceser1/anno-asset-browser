//! anno_radius [--undo | --check] [--file <Anno1800.exe>]
//!
//! Takes the limit of 30 off the radius of free areas (InfluenceRadius) in the running game Anno 1800, in its memory
//! only: its exe stays as it is, and a new start of the game undoes everything.
//!
//! Every place is compared byte by byte before anything is written: when an update of the game has moved the code,
//! nothing is. How they were found: docs/anno1800/gameplay/free-area.md.
use std::ffi::c_void;
use std::path::Path;
use std::process::ExitCode;

use anno_files::program::Program;

const GAME: &str = "anno1800.exe";
/// Where the exe begins by its own addresses.
const BASE: u64 = 0x1_4000_0000;

/// A place behind the start of the exe that takes the smaller of the radius and 30: the bytes there, those that take
/// the radius itself, and what it is for.
type Site = (u64, &'static [u8], &'static [u8], &'static str);

/// All 16 that read InfluenceRadius (FreeAreaProductivity, component 0x304, +0x10) and limit it.
const SITES: [Site; 16] = [
    (0x26_0775, &[0x0f, 0x4c, 0xc8], &[0x89, 0xc1, 0x90], "largest radius of a region, copy 1"),
    (0x26_07A6, &[0x0f, 0x4c, 0xc8], &[0x89, 0xc1, 0x90], "largest radius of a region, copy 2"),
    (0x26_0BC2, &[0x0f, 0x4c, 0xc8], &[0x89, 0xc1, 0x90], "largest radius of a region, copy 3"),
    (0xB2_56C2, &[0x0f, 0x4c, 0xf8], &[0x89, 0xc7, 0x90], "building: is a tile in the circle?"),
    (0xB2_56F5, &[0x0f, 0x4c, 0xd0], &[0x89, 0xc2, 0x90], "building: the same, squared"),
    (0xD5_CA2C, &[0x0f, 0x4c, 0xc1], &[0x89, 0xc8, 0x90], "workers, area, neighbours, circle"),
    (0xD5_CAF5, &[0x44, 0x0f, 0x4c, 0xe0], &[0x41, 0x89, 0xc4, 0x90], "productivity, copy 1"),
    (0xD5_D6D3, &[0x0f, 0x4c, 0xd8], &[0x89, 0xc3, 0x90], "productivity, copy 2"),
    (0xD5_D706, &[0x0f, 0x4c, 0xc8], &[0x89, 0xc1, 0x90], "productivity, copy 3"),
    (0xD5_E276, &[0x0f, 0x4c, 0xd8], &[0x89, 0xc3, 0x90], "free area, function 0x140d5e249"),
    (0xD5_E697, &[0x44, 0x0f, 0x4c, 0xc0], &[0x41, 0x89, 0xc0, 0x90], "the grid for the makers"),
    (0xD6_0AA8, &[0x44, 0x0f, 0x4c, 0xf8], &[0x41, 0x89, 0xc7, 0x90], "the tile a worker goes to"),
    (0xD6_24D5, &[0x0f, 0x4c, 0xd8], &[0x89, 0xc3, 0x90], "area and its neighbours, copy 1"),
    (0xD6_2508, &[0x0f, 0x4c, 0xc8], &[0x89, 0xc1, 0x90], "area and its neighbours, copy 2"),
    (0xEF_9F4E, &[0x0f, 0x4c, 0xc8], &[0x89, 0xc1, 0x90], "the round mask of tiles, 0x140ef9e40"),
    (0xF5F_C953, &[0x0f, 0x4c, 0xd8], &[0x89, 0xc3, 0x90], "the rectangle around the area"),
];

type Handle = *mut c_void;
const NO_HANDLE: Handle = usize::MAX as Handle;

const LIST_PROCESSES: u32 = 0x2; // TH32CS_SNAPPROCESS
const LIST_MODULES: u32 = 0x8; // TH32CS_SNAPMODULE
const READS: u32 = 0x410; // PROCESS_VM_READ | PROCESS_QUERY_INFORMATION
const WRITES: u32 = 0x28; // PROCESS_VM_WRITE | PROCESS_VM_OPERATION
const OPEN_PAGE: u32 = 0x40; // PAGE_EXECUTE_READWRITE

/// PROCESSENTRY32W
#[repr(C)]
struct ProcessEntry {
    size: u32,
    uses: u32,
    id: u32,
    heap: usize,
    module: u32,
    threads: u32,
    parent: u32,
    class: i32,
    flags: u32,
    name: [u16; 260],
}

/// MODULEENTRY32W
#[repr(C)]
struct ModuleEntry {
    size: u32,
    module: u32,
    process: u32,
    uses: u32,
    own_uses: u32,
    base: *mut u8,
    long: u32,
    handle: Handle,
    name: [u16; 256],
    path: [u16; 260],
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateToolhelp32Snapshot(what: u32, process: u32) -> Handle;
    fn Process32FirstW(list: Handle, own: *mut ProcessEntry) -> i32;
    fn Process32NextW(list: Handle, own: *mut ProcessEntry) -> i32;
    fn Module32FirstW(list: Handle, own: *mut ModuleEntry) -> i32;
    fn Module32NextW(list: Handle, own: *mut ModuleEntry) -> i32;
    fn OpenProcess(rights: u32, inherits: i32, id: u32) -> Handle;
    fn CloseHandle(own: Handle) -> i32;
    fn ReadProcessMemory(
        game: Handle,
        at: *const c_void,
        to: *mut c_void,
        size: usize,
        done: *mut usize,
    ) -> i32;
    fn WriteProcessMemory(
        game: Handle,
        at: *mut c_void,
        from: *const c_void,
        size: usize,
        done: *mut usize,
    ) -> i32;
    fn VirtualProtectEx(game: Handle, at: *mut c_void, size: usize, new: u32, old: *mut u32)
    -> i32;
    fn FlushInstructionCache(game: Handle, at: *const c_void, size: usize) -> i32;
}

/// What Windows wants back.
struct Held(Handle);

impl Drop for Held {
    fn drop(&mut self) {
        // SAFETY: `Held` owns the handle, and this is its last use.
        unsafe { CloseHandle(self.0) };
    }
}

fn is_game(name: &[u16]) -> bool {
    let long = name.iter().position(|&own| own == 0).unwrap_or(name.len());
    String::from_utf16_lossy(&name[..long]).eq_ignore_ascii_case(GAME)
}

/// The number of the running game.
fn running() -> Option<u32> {
    // SAFETY: plain numbers and a pointer: all bytes 0 is a value of it.
    let mut own: ProcessEntry = unsafe { std::mem::zeroed() };
    own.size = size_of::<ProcessEntry>() as u32;
    // SAFETY: it takes plain numbers only.
    let list = Held(unsafe { CreateToolhelp32Snapshot(LIST_PROCESSES, 0) });
    // SAFETY: the list is open, and *own* says its own size.
    let mut is_there = list.0 != NO_HANDLE && unsafe { Process32FirstW(list.0, &mut own) } != 0;
    while is_there {
        if is_game(&own.name) {
            return Some(own.id);
        }
        // SAFETY: as for the first one.
        is_there = unsafe { Process32NextW(list.0, &mut own) } != 0;
    }
    None
}

/// Where the exe of the *process* lies in its memory.
fn begins(process: u32) -> Option<u64> {
    // SAFETY: plain numbers and a pointer: all bytes 0 is a value of it.
    let mut own: ModuleEntry = unsafe { std::mem::zeroed() };
    own.size = size_of::<ModuleEntry>() as u32;
    // SAFETY: it takes plain numbers only.
    let list = Held(unsafe { CreateToolhelp32Snapshot(LIST_MODULES, process) });
    // SAFETY: the list is open, and *own* says its own size.
    let mut is_there = list.0 != NO_HANDLE && unsafe { Module32FirstW(list.0, &mut own) } != 0;
    while is_there {
        if is_game(&own.name) {
            return Some(own.base as u64);
        }
        // SAFETY: as for the first one.
        is_there = unsafe { Module32NextW(list.0, &mut own) } != 0;
    }
    None
}

fn failed(what: &str, at: u64) -> String {
    format!("{what} at {at:#x}: {}", std::io::Error::last_os_error())
}

fn read(game: &Held, at: u64, size: usize) -> Result<Vec<u8>, String> {
    let (mut own, mut done) = (vec![0; size], 0);
    // SAFETY: *own* has room for *size* bytes; an address that the process does not have is refused.
    let is_done = unsafe {
        ReadProcessMemory(game.0, at as *const c_void, own.as_mut_ptr().cast(), size, &mut done)
    };
    if is_done == 0 || done != size { Err(failed("cannot read", at)) } else { Ok(own) }
}

fn write(game: &Held, at: u64, bytes: &[u8]) -> Result<(), String> {
    let (place, size, mut before) = (at as *mut c_void, bytes.len(), 0);
    // SAFETY: the process is open; it is another one's memory, so nothing of ours is touched;
    // *before* outlives the call.
    if unsafe { VirtualProtectEx(game.0, place, size, OPEN_PAGE, &mut before) } == 0 {
        return Err(failed("cannot open the page", at));
    }
    let mut done = 0;
    // SAFETY: *bytes* has *size* bytes; an address that the process does not have is refused.
    let is_done =
        unsafe { WriteProcessMemory(game.0, place, bytes.as_ptr().cast(), size, &mut done) };
    let own = if is_done == 0 || done != size { Err(failed("cannot write", at)) } else { Ok(()) };
    // SAFETY: as above.
    unsafe {
        VirtualProtectEx(game.0, place, size, before, &mut before);
        FlushInstructionCache(game.0, place, size);
    }
    own
}

/// A place, what is to stand there, and whether it does already.
struct Step {
    site: &'static Site,
    before: &'static [u8],
    after: &'static [u8],
    is_done: bool,
}

/// What there is to do. *read*: so many bytes that far behind the start. Err: one place looks otherwise.
fn plan(
    undoes: bool,
    mut read: impl FnMut(u64, usize) -> Result<Vec<u8>, String>,
) -> Result<Vec<Step>, String> {
    let step = |site: &'static Site| {
        let &(at, limited, free, what) = site;
        let (before, after) = if undoes { (free, limited) } else { (limited, free) };
        let now = read(at, before.len())?;
        if now != before && now != after {
            return Err(format!(
                "+{at:#x} ({what}) is {now:02x?}: another version of the game. Nothing was \
                 written."
            ));
        }
        Ok(Step { site, before, after, is_done: now == after })
    };
    SITES.iter().map(step).collect()
}

fn tell(steps: &[Step]) {
    for own in steps {
        let state = if own.is_done { "already done" } else { "ready" };
        println!("+{:#09x}  {state:12}  {}", own.site.0, own.site.3);
    }
}

/// Write all of the *steps* or, when one fails, none.
fn go(
    steps: &[Step],
    mut write: impl FnMut(u64, &[u8]) -> Result<(), String>,
) -> Result<(), String> {
    let open: Vec<&Step> = steps.iter().filter(|own| !own.is_done).collect();
    for (number, own) in open.iter().enumerate() {
        let Err(why) = write(own.site.0, own.after) else { continue };
        let kept: Vec<String> =
            open[..=number].iter().filter_map(|own| write(own.site.0, own.before).err()).collect();
        return Err(if kept.is_empty() {
            format!("{why}. All is as it was.")
        } else {
            format!("{why}. Start the game again: {}", kept.join("; "))
        });
    }
    Ok(())
}

/// What the words ask for.
#[derive(Debug, Default, PartialEq)]
struct Asked {
    undoes: bool,
    checks: bool,
    file: Option<String>,
}

fn asked(mut words: impl Iterator<Item = String>) -> Option<Asked> {
    let mut own = Asked::default();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--undo" => own.undoes = true,
            "--check" => own.checks = true,
            "--file" => own.file = Some(words.next()?),
            _ => return None,
        }
    }
    Some(own)
}

fn run(asked: &Asked) -> Result<(), String> {
    if let Some(file) = &asked.file {
        // Only looked at: the exe on the disk is never changed.
        let exe = Program::open(Path::new(file))?;
        let read = |at: u64, size: usize| {
            let own = exe.read(BASE + at, size).ok_or(format!("+{at:#x} is not in {file}"))?;
            Ok(own)
        };
        tell(&plan(asked.undoes, read)?);
        return Ok(());
    }
    let id = running().ok_or("Anno 1800 is not running.")?;
    let rights = if asked.checks { READS } else { READS | WRITES };
    // SAFETY: it takes plain numbers only.
    let game = unsafe { OpenProcess(rights, 0, id) };
    if game.is_null() {
        return Err("Windows does not open the game for this program. Start it as the same user, \
                    or as administrator."
            .into());
    }
    let game = Held(game);
    let base = begins(id).ok_or("the exe is not found in the memory of the game")?;
    let steps = plan(asked.undoes, |at, size| read(&game, base + at, size))?;
    tell(&steps);
    if asked.checks {
        return Ok(());
    }
    go(&steps, |at, bytes| write(&game, base + at, bytes))?;
    println!(
        "{}",
        if asked.undoes {
            "The limit of 30 is back."
        } else {
            "The radius has no limit until the game starts again."
        }
    );
    Ok(())
}

fn main() -> ExitCode {
    let Some(asked) = asked(std::env::args().skip(1)) else {
        eprintln!("anno_radius [--undo | --check] [--file <Anno1800.exe>]");
        eprintln!("Takes the limit of 30 off the radius of free areas in the running Anno 1800.");
        return ExitCode::from(2);
    };
    match run(&asked) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    type Memory = RefCell<HashMap<u64, Vec<u8>>>;

    fn memory() -> Memory {
        RefCell::new(SITES.iter().map(|own| (own.0, own.1.to_vec())).collect())
    }

    fn planned(memory: &Memory, undoes: bool) -> Result<Vec<Step>, String> {
        plan(undoes, |at, _| Ok(memory.borrow()[&at].clone()))
    }

    fn write_to(memory: &Memory, at: u64, bytes: &[u8]) -> Result<(), String> {
        memory.borrow_mut().insert(at, bytes.to_vec());
        Ok(())
    }

    #[test]
    fn it_is_done_once_and_undone() {
        assert!(SITES.iter().all(|own| own.1.len() == own.2.len()));
        let own = memory();
        go(&planned(&own, false).unwrap(), |at, bytes| write_to(&own, at, bytes)).unwrap();
        assert!(SITES.iter().all(|site| own.borrow()[&site.0] == site.2));
        assert!(planned(&own, false).unwrap().iter().all(|step| step.is_done));
        go(&planned(&own, true).unwrap(), |at, bytes| write_to(&own, at, bytes)).unwrap();
        assert_eq!(*own.borrow(), *memory().borrow());
    }

    #[test]
    fn another_version_and_a_failure_leave_all_as_it_was() {
        let own = memory();
        own.borrow_mut().insert(SITES[7].0, vec![1, 2, 3]);
        assert!(planned(&own, false).is_err());
        let own = memory();
        let fails = |at: u64, bytes: &[u8]| {
            if at == SITES[4].0 && bytes == SITES[4].2 {
                return Err("no".to_owned());
            }
            write_to(&own, at, bytes)
        };
        assert!(go(&planned(&own, false).unwrap(), fails).unwrap_err().contains("as it was"));
        assert_eq!(*own.borrow(), *memory().borrow());
    }

    #[test]
    fn the_lists_of_windows_have_their_sizes() {
        assert_eq!([size_of::<ProcessEntry>(), size_of::<ModuleEntry>()], [568, 1080]);
        let own = |text: &str| asked(text.split(' ').map(str::to_owned));
        assert!(own("--undo --file a.exe").is_some_and(|own| own.undoes && own.file.is_some()));
        assert_eq!([own("--fil"), own("--file")], [None, None]);
    }
}
