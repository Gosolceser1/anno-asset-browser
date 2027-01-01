//! Lets a function of a game calculate: it is called with numbers of ours, and what comes back is
//! shown. For formulas: a table of what the game makes of ten values tells more, and sooner, than
//! its instructions worked out by hand. It is a check and no source: the rule and its numbers are
//! still read from the code.
//!
//! Windows lays the exe into this program without starting it and without the libraries that it
//! uses, so only code runs that calculates and calls nothing outside. What needs the running game
//! stops at once, and the place is told.
use std::arch::asm;
use std::arch::x86_64::__m128;
use std::collections::BTreeMap;
use std::ffi::{OsStr, c_void};
use std::fmt::Write as _;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::exe::Exe;
use crate::math;
use crate::text::short;

const AS_IT_LIES: u32 = 1; // DONT_RESOLVE_DLL_REFERENCES
const ROOM: usize = 1 << 16; // bytes of each room that a function can read and write
const LISTED: usize = 48; // numbers that it wrote
const LONGEST: Duration = Duration::from_secs(5);
const ROWS: f64 = 2000.0; // values of a row
const MORE: usize = 8; // numbers after the first four
/// Where the first four numbers of a call go, whole ones and others.
const WHOLE: [&str; 4] = ["rcx", "rdx", "r8", "r9"];
const FLOATS: [&str; 4] = ["xmm0", "xmm1", "xmm2", "xmm3"];

unsafe extern "system" {
    fn LoadLibraryExW(name: *const u16, none: *mut c_void, how: u32) -> *mut u8;
    fn AddVectoredExceptionHandler(first: u32, own: Handler) -> *mut c_void;
}

type Handler = unsafe extern "system" fn(*const Stopped) -> i32;

/// EXCEPTION_POINTERS with the parts that are read here.
#[repr(C)]
struct Stopped {
    record: *const Record,
    context: *const c_void,
}

#[repr(C)]
struct Record {
    code: u32,
    flags: u32,
    next: *const Record,
    address: u64,
    many: u32,
    /// Whether it wanted to read, to write or to run, and where.
    about: [u64; 2],
}

/// What a number is made of.
#[derive(Clone, Debug, PartialEq)]
enum Value {
    /// Its bytes.
    Bytes(Vec<u8>),
    /// A place in the room with that name.
    Room(char, u64),
}

/// `1000`, `0.5`, `7:i16`, `0x10`, `1:2:3:4` (four floats), `@a`, `@a+0x20`. *size*: how large a
/// whole number is when nothing says it.
fn value(text: &str, is_float: bool, size: usize) -> Result<Value, String> {
    if let Some(room) = text.strip_prefix('@') {
        let (name, at) = room.split_once('+').unwrap_or((room, "0"));
        let name = name.chars().next().ok_or_else(|| format!("{text}: which room"))?;
        return Ok(Value::Room(name, crate::address(at)?));
    }
    let (number, kind) = match text.rsplit_once(':') {
        Some((number, kind)) if kind.starts_with(['f', 'i']) => (number, kind),
        _ => (text, ""),
    };
    let wrong = |_| format!("{text}: not a number");
    if number.contains(':') {
        let all: Result<Vec<f32>, _> = number.split(':').map(str::parse).collect();
        return Ok(Value::Bytes(
            all.map_err(wrong)?.into_iter().flat_map(f32::to_le_bytes).collect(),
        ));
    }
    let is_whole = !number.contains('.') || number.starts_with("0x");
    Ok(Value::Bytes(match kind {
        "f64" => number.parse::<f64>().map_err(wrong)?.to_le_bytes().to_vec(),
        "f32" => number.parse::<f32>().map_err(wrong)?.to_le_bytes().to_vec(),
        "" if is_float || !is_whole => number.parse::<f32>().map_err(wrong)?.to_le_bytes().to_vec(),
        _ => {
            let size = match kind {
                "i8" => 1,
                "i16" => 2,
                "i32" => 4,
                "i64" => 8,
                _ => size,
            };
            crate::whole(number)?.to_le_bytes()[..size].to_vec()
        }
    }))
}

/// Where one of the given numbers goes.
#[derive(Clone, Debug, PartialEq)]
enum Place {
    Whole(usize),
    Float(usize),
    /// The fifth number of a call, and those after it.
    More(usize),
    Room(char, u64),
    /// An address of the exe.
    Own(u64),
}

fn place(text: &str) -> Result<Place, String> {
    let at = |all: &[&str]| all.iter().position(|own| *own == text);
    if let Some(at) = at(&WHOLE) {
        return Ok(Place::Whole(at));
    }
    if let Some(at) = at(&FLOATS) {
        return Ok(Place::Float(at));
    }
    if let Some(at) = text.strip_prefix("more").and_then(|own| own.parse::<usize>().ok()) {
        return (at < MORE).then_some(Place::More(at)).ok_or(format!("{text}: at most {MORE}"));
    }
    if text.starts_with("0x") {
        return Ok(Place::Own(crate::address(text)?));
    }
    let (name, at) = text.split_once('+').unwrap_or((text, "0"));
    match name.chars().next() {
        Some(own) if name.len() == 1 => Ok(Place::Room(own, crate::address(at)?)),
        _ => Err(format!(
            "{text}: rcx, rdx, r8, r9, xmm0 to xmm3, more0 to more7, a+0x10 or 0x14..."
        )),
    }
}

/// `xmm0=0,10,20`: where, and one value or several.
fn given(text: &str) -> Result<(Place, Vec<(String, Value)>), String> {
    let (to, values) = text.split_once('=').ok_or_else(|| format!("{text}: <where>=<number>"))?;
    let to = place(to)?;
    let is_float = matches!(to, Place::Float(_));
    let size = if matches!(to, Place::Whole(_) | Place::More(_)) { 8 } else { 4 };
    let one = |own: &str| Ok((own.to_owned(), value(own, is_float, size)?));
    let all = values.split(',').map(row).collect::<Result<Vec<_>, String>>()?;
    let values = all.iter().flatten().map(|own| one(own)).collect::<Result<Vec<_>, String>>()?;
    Ok((to, values))
}

/// `0..1/0.1`: 0, 0.1 and so on to 1; without the step a hundredth of the way. Anything else is one value.
fn row(text: &str) -> Result<Vec<String>, String> {
    let Some((from, rest)) = text.split_once("..") else { return Ok(vec![text.to_owned()]) };
    let (to, step) = rest.split_once('/').map_or((rest, None), |own| (own.0, Some(own.1)));
    let number = |own: &str| own.parse::<f64>().map_err(|_| format!("{text}: from..to/step"));
    let (from, to) = (number(from)?, number(to)?);
    let step = step.map_or(Ok((to - from) / 100.0), number)?;
    let many = ((to - from) / step + 1e-6).floor();
    if !(0.0..ROWS).contains(&many) {
        return Err(format!(
            "{text}: at most {ROWS} values, and the step leads from the first to the last"
        ));
    }
    Ok((0..=many as u32).map(|at| short((from + f64::from(at) * step) as f32)).collect())
}

/// What is asked for: for whoever tells that it stopped.
struct Asked {
    base: u64,
    size: u64,
    preferred: u64,
}

static ASKED: OnceLock<Asked> = OnceLock::new();
static AT: AtomicU64 = AtomicU64::new(0);
/// Instead of a call: all came back, nobody needs to watch any more.
const DONE: u64 = u64::MAX;

/// Tells where the function stopped, and ends the program: nothing goes on after that.
///
/// # Safety
/// *own* is what Windows hands to a handler of faults: it and its record can be read as long as this runs.
unsafe extern "system" fn stopped(own: *const Stopped) -> i32 {
    const GOES_ON: i32 = 0;
    const FAULTS: [u32; 6] =
        [0xC000_0005, 0xC000_001D, 0xC000_0094, 0xC000_0096, 0x8000_0003, 0xC000_00FD];
    // SAFETY: Windows hands a handler a valid EXCEPTION_POINTERS with its record, for as long as it
    // runs.
    let record = unsafe { &*(*own).record };
    let (Some(asked), true) = (ASKED.get(), FAULTS.contains(&record.code)) else { return GOES_ON };
    let named = |address: u64| match address.wrapping_sub(asked.base) {
        within if within < asked.size => format!("{:#x}", asked.preferred + within),
        _ => format!("{address:#x}, outside of the exe"),
    };
    let what = match (record.code, record.about[0]) {
        (0xC000_0005, 0) => format!("it wants to read {}", named(record.about[1])),
        (0xC000_0005, 1) => format!("it wants to write {}", named(record.about[1])),
        (0xC000_0005, _) => format!("it wants to run {}: a library", named(record.about[1])),
        (0x8000_0003, _) => "it gives up there by itself".into(),
        (code, _) => format!("fault {code:#x}"),
    };
    println!(
        "STOPPED at {} in call {}: {what}. It needs more numbers, or the running game.",
        named(record.address),
        AT.load(Ordering::Relaxed)
    );
    std::process::exit(3);
}

/// Calls *function* as Windows has it: what comes back in rax and in xmm0.
///
/// # Safety
/// It has to be code that takes such numbers.
unsafe fn call(
    function: u64,
    whole: [u64; 4],
    floats: [__m128; 4],
    more: &[u64; MORE],
) -> (u64, __m128) {
    let (own, back): (u64, __m128);
    // SAFETY: the stack is put back from r12, which a function of Windows leaves as it was; all else that it
    // may change is named to the compiler (clobber_abi); *more* has the eight numbers that are read.
    unsafe {
        asm!(
            "mov r12, rsp",
            "sub rsp, 96", // 32 that every function may use, and the numbers after the first four
            "and rsp, -16",
            "mov rax, [r13]",
            "mov [rsp+32], rax",
            "mov rax, [r13+8]",
            "mov [rsp+40], rax",
            "mov rax, [r13+16]",
            "mov [rsp+48], rax",
            "mov rax, [r13+24]",
            "mov [rsp+56], rax",
            "mov rax, [r13+32]",
            "mov [rsp+64], rax",
            "mov rax, [r13+40]",
            "mov [rsp+72], rax",
            "mov rax, [r13+48]",
            "mov [rsp+80], rax",
            "mov rax, [r13+56]",
            "mov [rsp+88], rax",
            "call r14",
            "mov rsp, r12",
            in("r13") more.as_ptr(),
            in("r14") function,
            in("rcx") whole[0],
            in("rdx") whole[1],
            in("r8") whole[2],
            in("r9") whole[3],
            in("xmm1") floats[1],
            in("xmm2") floats[2],
            in("xmm3") floats[3],
            inlateout("xmm0") floats[0] => back,
            lateout("rax") own,
            out("r12") _,
            clobber_abi("win64"),
        );
    }
    (own, back)
}

fn eight(bytes: &[u8]) -> u64 {
    let mut own = [0; 8];
    let many = bytes.len().min(8);
    own[..many].copy_from_slice(&bytes[..many]);
    u64::from_le_bytes(own)
}

/// Four bytes as a float when they look like one, else as a whole number.
fn shown(bytes: [u8; 4]) -> String {
    let (float, whole) = (f32::from_le_bytes(bytes), i32::from_le_bytes(bytes));
    let is_float = float.is_finite() && (1e-6..1e9).contains(&float.abs());
    if is_float { short(float) } else { whole.to_string() }
}

/// What came back in xmm0: as one float, as four when the others are there too, and as a double.
fn floats(own: __m128) -> String {
    // SAFETY: both are 16 bytes, and any bits are a float.
    let four: [f32; 4] = unsafe { std::mem::transmute(own) };
    // SAFETY: both are 16 bytes, and any bits are a double.
    let two: [f64; 2] = unsafe { std::mem::transmute(own) };
    let mut told = match four {
        [one, 0.0, 0.0, 0.0] => format!("xmm0 {one:?}"),
        all => format!("xmm0 {all:?}"),
    };
    if (1e-9..1e15).contains(&two[0].abs()) {
        let _ = write!(told, " (as f64 {:?})", two[0]);
    }
    told
}

/// Windows lays the exe into this program: where it begins now. What stops it ends this program.
fn laid(exe: &Exe, path: &Path) -> Result<u64, String> {
    let absolute = std::path::absolute(path).map_err(|why| format!("{}: {why}", path.display()))?;
    let name: Vec<u16> = OsStr::new(&absolute).encode_wide().chain([0]).collect();
    // SAFETY: the name ends with 0 and outlives the call; no code of the exe runs by this.
    let module = unsafe { LoadLibraryExW(name.as_ptr(), std::ptr::null_mut(), AS_IT_LIES) };
    if module.is_null() {
        return Err(format!("{}: {}", path.display(), std::io::Error::last_os_error()));
    }
    let base = module as u64;
    let last = exe.sections.iter().map(|own| own.start + own.size as u64).max();
    let size = last.unwrap_or(exe.base) - exe.base;
    let _ = ASKED.set(Asked { base, size, preferred: exe.base });
    // SAFETY: the handler is a function of this program, with the type that Windows calls.
    unsafe { AddVectoredExceptionHandler(1, stopped) };
    std::thread::spawn(|| {
        let mut before = AT.load(Ordering::Relaxed);
        loop {
            std::thread::sleep(LONGEST);
            let now = AT.load(Ordering::Relaxed);
            if now == DONE {
                return;
            }
            if now == before {
                println!("STOPPED: call {now} did not come back in 5 seconds.");
                std::process::exit(3);
            }
            before = now;
        }
    });
    Ok(base)
}

/// For each function whether it is one of the C library's math, by what it gives back: a line each, at once, as one that
/// needs more than numbers ends this program.
pub fn tries(exe: &Exe, path: &Path, all: &[u64]) -> Result<String, String> {
    let base = laid(exe, path)?;
    for (at, address) in all.iter().enumerate() {
        AT.store(at as u64 + 1, Ordering::Relaxed);
        let function = address - exe.base + base;
        let run = |floats: [[u8; 16]; 2]| {
            // SAFETY: both are 16 bytes, and any bits are a __m128.
            let [one, two] =
                floats.map(|own| unsafe { std::mem::transmute::<[u8; 16], __m128>(own) });
            // SAFETY: only zeros and numbers are handed over: what takes an address faults on them, which ends in
            // `stopped` and with it this program, that does nothing else.
            unsafe { call(function, [0; 4], [one, two, two, two], &[0; MORE]) }.1
        };
        let mut single = |one: f64, two: f64| {
            let bytes = [one, two].map(|own| {
                let mut all = [0; 16];
                all[..4].copy_from_slice(&(own as f32).to_le_bytes());
                all
            });
            // SAFETY: both are 16 bytes, and any bits are a float.
            f64::from(unsafe { std::mem::transmute::<__m128, [f32; 4]>(run(bytes)) }[0])
        };
        let mut double = |one: f64, two: f64| {
            let bytes = [one, two].map(|own| {
                let mut all = [0; 16];
                all[..8].copy_from_slice(&own.to_le_bytes());
                all
            });
            // SAFETY: both are 16 bytes, and any bits are a double.
            let back: [f64; 2] = unsafe { std::mem::transmute(run(bytes)) };
            back[0]
        };
        let found = math::known(&mut single).or_else(|| math::known(&mut double));
        let (name, proof) = found.unwrap_or(("-", String::new()));
        println!("TRIED\t{address:#x}\t{name}\t{proof}");
    }
    AT.store(DONE, Ordering::Relaxed);
    Ok(String::new())
}

/// Calls the function at *address* once for each of the values that one of *all* has.
pub fn told(exe: &Exe, path: &Path, address: u64, all: &[String]) -> Result<String, String> {
    let given = all.iter().map(|own| given(own)).collect::<Result<Vec<_>, _>>()?;
    let calls = given.iter().map(|own| own.1.len()).max().unwrap_or(1);
    if given.iter().any(|own| own.1.len() != 1 && own.1.len() != calls) {
        return Err(
            "two lists of different lengths: the first of one goes with that of the other".into()
        );
    }
    let base = laid(exe, path)?;
    let is_row = all.iter().any(|own| own.contains(".."));
    let mut told = String::new();
    for at in 0..calls {
        AT.store(at as u64 + 1, Ordering::Relaxed);
        let mut rooms: BTreeMap<char, Vec<u64>> = BTreeMap::new();
        let names = given.iter().flat_map(|(to, values)| {
            let own = if let Place::Room(name, _) = to { Some(*name) } else { None };
            let lead = values.iter().filter_map(|own| match own.1 {
                Value::Room(name, _) => Some(name),
                Value::Bytes(_) => None,
            });
            own.into_iter().chain(lead).collect::<Vec<_>>()
        });
        for name in names {
            rooms.entry(name).or_insert_with(|| vec![0; ROOM / 8]);
        }
        let begins: BTreeMap<char, u64> =
            rooms.iter_mut().map(|(name, own)| (*name, own.as_mut_ptr() as u64)).collect();
        let (mut whole, mut four, mut more) = ([0; 4], [[0_u8; 16]; 4], [0; MORE]);
        let mut line = String::new();
        for (to, values) in &given {
            let (text, own) = &values[at.min(values.len() - 1)];
            if values.len() > 1 {
                let _ =
                    if is_row { write!(line, "{text:>14}  ") } else { write!(line, "{text}: ") };
            }
            let bytes = match own {
                Value::Bytes(own) => own.clone(),
                Value::Room(name, at) => (begins[name] + at).to_le_bytes().to_vec(),
            };
            let there = match to {
                Place::Whole(at) => {
                    whole[*at] = eight(&bytes);
                    continue;
                }
                Place::More(at) => {
                    more[*at] = eight(&bytes);
                    continue;
                }
                Place::Float(at) => {
                    let many = bytes.len().min(16);
                    four[*at][..many].copy_from_slice(&bytes[..many]);
                    continue;
                }
                Place::Room(name, at) => {
                    let ends = at.checked_add(bytes.len() as u64);
                    if ends.is_none_or(|ends| ends > ROOM as u64) {
                        return Err(format!("{at:#x}: a room has {ROOM:#x} bytes"));
                    }
                    begins[name] + at
                }
                Place::Own(at) => {
                    let last = at.saturating_add(bytes.len().max(1) as u64 - 1);
                    let is_ours = |at| exe.section(at).is_some_and(|own| own.is_writable);
                    if !is_ours(*at) || !is_ours(last) {
                        return Err(format!("{at:#x}: nothing that a game writes to"));
                    }
                    at - exe.base + base
                }
            };
            // SAFETY: *there* was checked just now: inside a room of ours, or in a part of the exe
            // that is written to; *bytes* is a copy of its own.
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), there as *mut u8, bytes.len()) };
        }
        let before = rooms.clone();
        // SAFETY: both are 16 bytes, and any bits are a __m128.
        let four = four.map(|own| unsafe { std::mem::transmute::<[u8; 16], __m128>(own) });
        // SAFETY: only the one who asks can know that this is a function for such numbers; what
        // faults ends in `stopped`, and the program with it.
        let (own, back) = unsafe { call(address - exe.base + base, whole, four, &more) };
        let _ = write!(told, "{line}{}, rax {own:#x}", floats(back));
        let mut many = 0;
        for (name, was) in &before {
            // What the function wrote is only seen through the place itself.
            let is = begins[name] as *const u32;
            for word in 0..ROOM / 4 {
                let old = (was[word / 2] >> (32 * (word % 2))) as u32;
                // SAFETY: *word* counts inside the room, which `rooms` keeps alive and where
                // nothing moves.
                let new = unsafe { is.add(word).read_volatile() };
                if new != old {
                    many += 1;
                    if many <= LISTED {
                        let _ =
                            write!(told, ", {name}+{:#x} {}", 4 * word, shown(new.to_le_bytes()));
                    }
                }
            }
        }
        if many > LISTED {
            let _ = write!(told, ", and {} more", many - LISTED);
        }
        told.push('\n');
    }
    AT.store(DONE, Ordering::Relaxed);
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "win64" fn adds(a: f32, room: *mut f32, c: f32, d: u64, e: u64) -> f32 {
        // SAFETY: the test hands over the address of four floats.
        unsafe { *room.add(2) = a * c };
        a + c + d as f32 + e as f32
    }

    #[test]
    fn numbers_get_where_windows_puts_them() {
        let mut room = [0.0_f32; 4];
        // SAFETY: both are 16 bytes, and any bits are a __m128.
        let four =
            |own: f32| unsafe { std::mem::transmute::<[f32; 4], __m128>([own, 0.0, 0.0, 0.0]) };
        let floats = [four(2.0), four(0.0), four(3.5), four(0.0)];
        let whole = [0, room.as_mut_ptr() as u64, 0, 10];
        let more = [100, 0, 0, 0, 0, 0, 0, 0];
        let function = adds as extern "win64" fn(f32, *mut f32, f32, u64, u64) -> f32;
        // SAFETY: `adds` takes these numbers.
        let (_, back) = unsafe { call(function as usize as u64, whole, floats, &more) };
        // SAFETY: both are 16 bytes, and any bits are a float.
        let back: [f32; 4] = unsafe { std::mem::transmute(back) };
        assert_eq!((back[0], room), (115.5, [0.0, 0.0, 7.0, 0.0]));
    }

    #[test]
    fn what_is_given_is_read() {
        let bytes = |own: &[u8]| Value::Bytes(own.to_vec());
        let read = |text| given(text).unwrap();
        assert_eq!(
            read("rcx=@a+0x20"),
            (Place::Whole(0), vec![("@a+0x20".into(), Value::Room('a', 32))])
        );
        let (to, values) = read("xmm1=0,10");
        assert_eq!((to, &values[1].1), (Place::Float(1), &bytes(&10.0_f32.to_le_bytes())));
        assert_eq!(read("a+0x10=7").1[0].1, bytes(&[7, 0, 0, 0]));
        assert_eq!(read("a+0x10=7:i16").1[0].1, bytes(&[7, 0]));
        assert_eq!(read("more1=-1").1[0].1, bytes(&[255; 8]));
        assert_eq!(read("xmm0=0.5:f64").1[0].1, bytes(&0.5_f64.to_le_bytes()));
        assert_eq!(read("0x146000000=0.5").0, Place::Own(0x1_4600_0000));
        assert!(given("rcx").is_err() && given("rbx=1").is_err() && given("rcx=x").is_err());
    }
}
