//! A whole function to read, without Binary Ninja: its instructions with bytes from `dumpbin`, and
//! beside them what they lead to: texts, numbers, functions that are called. What is called and is
//! small stands below its first call, whole.
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;

use crate::code;
use crate::decode::Code;
use crate::exe::{Exe, number};
use crate::text::short;

const TOOLS: &str = "Microsoft Visual Studio/2022";
const LONGEST: usize = 100; // letters of a text that are shown
const CALLERS: usize = 12;
const LONG: u64 = 15; // bytes, the longest that an instruction can be
const AT_ONCE: usize = 12; // so many of `dumpbin` run beside each other
/// Of a function that is shown where it is called: its instructions, and its bytes.
const SMALL: (usize, u64) = (20, 160);

/// One instruction as `dumpbin` writes it.
struct Line {
    address: u64,
    bytes: String,
    words: String,
}

/// `dumpbin.exe` of the build tools of Visual Studio, the last one of several.
fn dumpbin() -> Result<PathBuf, String> {
    let folders = |folder: PathBuf| {
        std::fs::read_dir(folder).into_iter().flatten().flatten().map(|one| one.path())
    };
    ["ProgramFiles(x86)", "ProgramFiles"]
        .into_iter()
        .filter_map(std::env::var_os)
        .flat_map(|programs| folders(PathBuf::from(programs).join(TOOLS)))
        .flat_map(|kind| folders(kind.join("VC/Tools/MSVC")))
        .map(|version| version.join("bin/Hostx64/x64/dumpbin.exe"))
        .filter(|path| path.is_file())
        .max()
        .ok_or("dumpbin.exe: not found, it comes with the build tools of Visual Studio".into())
}

/// The instructions in what `dumpbin` says. Bytes that did not fit stand in a line of their own.
fn read(said: &str) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for line in said.lines() {
        let own = line.trim_start();
        let begun = own.split_once(": ").and_then(|(address, rest)| {
            let address =
                (address.len() == 16).then(|| u64::from_str_radix(address, 16).ok())??;
            Some((address, rest))
        });
        if let Some((address, rest)) = begun {
            // "BB 01 00 00 00     mov         ebx,1"
            let (bytes, words) = rest.split_at(rest.find("  ").unwrap_or(rest.len()));
            let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
            lines.push(Line { address, bytes: bytes.into(), words });
        } else if let Some(last) = lines.last_mut()
            && !own.is_empty()
            && own.split(' ').all(|two| two.len() == 2 && u8::from_str_radix(two, 16).is_ok())
        {
            last.bytes = format!("{} {own}", last.bytes);
        }
    }
    lines
}

/// The addresses in an instruction: numbers with sixteen digits, but no offsets.
fn addresses(exe: &Exe, words: &str) -> Vec<u64> {
    words
        .split(|letter: char| !letter.is_ascii_hexdigit())
        .filter(|digits| digits.len() == 16)
        .filter_map(|digits| u64::from_str_radix(digits, 16).ok())
        .filter(|&address| exe.section(address).is_some())
        .collect()
}

/// The instruction without leading zeros, and its addresses as they are written elsewhere.
fn plain(exe: &Exe, words: &str) -> String {
    let mut told = String::new();
    let mut rest = words;
    while let Some(from) = rest.find(|letter: char| letter.is_ascii_hexdigit()) {
        let own = &rest[from..];
        let size = own.find(|letter: char| !letter.is_ascii_hexdigit()).unwrap_or(own.len());
        let (digits, behind) = own.split_at(size);
        told += &rest[..from];
        rest = behind;
        match addresses(exe, digits).first() {
            Some(address) => {
                told += &format!("{address:#x}");
                rest = rest.strip_prefix('h').unwrap_or(rest);
            }
            None if size >= 8 && digits.starts_with('0') => {
                let short = digits.trim_start_matches('0');
                told += if short.starts_with(|one: char| one.is_ascii_digit()) { "" } else { "0" };
                told += short;
            }
            None => told += digits,
        }
    }
    told + rest
}

/// The text at *address*, when four or more plain letters stand there.
pub fn text(exe: &Exe, address: u64) -> Option<String> {
    let from = exe.data.get(exe.offset(address)?..)?;
    let plain = |byte: &u8| (0x20..0x7F).contains(byte);
    let size = from.iter().take_while(|byte| plain(byte)).count();
    if size >= 4 && from.get(size) == Some(&0) {
        let own: String = from[..size].iter().take(LONGEST).map(|&byte| char::from(byte)).collect();
        return Some(format!("\"{own}\""));
    }
    let wide =
        from.as_chunks::<2>().0.iter().take_while(|two| plain(&two[0]) && two[1] == 0).count();
    (wide >= 4).then(|| {
        let own = from.as_chunks::<2>().0.iter().take(wide.min(LONGEST));
        format!("\"{}\"", own.map(|two| char::from(two[0])).collect::<String>())
    })
}

/// The number at *address*, when the instruction loads one that nobody writes.
fn constant(exe: &Exe, words: &str, address: u64) -> Option<String> {
    if exe.section(address)?.is_writable {
        return None;
    }
    let at = exe.offset(address)?;
    let float = |at| Some(short(f32::from_le_bytes(number(&exe.data, at)?)));
    let name = words.split(' ').next()?;
    if name.contains("sd") {
        return Some(format!("{}", f64::from_le_bytes(number(&exe.data, at)?)));
    }
    if words.contains("xmmword") {
        let four: Option<Vec<_>> = (0..4).map(|one| float(at + 4 * one)).collect();
        let four = four?;
        return Some(format!("({})", four.join(", ")));
    }
    (name.ends_with("ss") || name.contains("ss ")).then(|| float(at)).flatten()
}

/// The first texts that a function takes: they often tell its name.
fn texts(exe: &Exe, function: u64) -> Vec<String> {
    let mut found = Vec::new();
    for (first, last) in exe.whole_function(function) {
        let Some(at) = exe.offset(first) else { continue };
        let inside = &exe.data[at..(at + (last - first) as usize).min(exe.data.len())];
        for (place, own) in inside.windows(7).enumerate() {
            // lea reg,[rip+...]
            if own[0] & 0xFB != 0x48 || own[1] != 0x8D || own[2] & 0xC7 != 5 {
                continue;
            }
            let way = i32::from_le_bytes([own[3], own[4], own[5], own[6]]);
            let there = (first + place as u64 + 7).wrapping_add_signed(way.into());
            if let Some(text) = text(exe, there).filter(|text| !found.contains(text)) {
                found.push(text);
            }
            if found.len() == 2 {
                return found;
            }
        }
    }
    found
}

/// What an instruction leads to.
fn beside(exe: &Exe, words: &str) -> String {
    let mut told = Vec::new();
    for address in addresses(exe, words) {
        if exe.in_code(address) && (words.starts_with("call") || words.starts_with("jmp")) {
            let own = exe.jump(address).unwrap_or(address);
            if own != address {
                told.push(format!("goes on to {own:#x}"));
            }
            let texts = if words.starts_with("call") { texts(exe, own) } else { Vec::new() };
            if !texts.is_empty() {
                told.push(format!("it uses {}", texts.join(", ")));
            }
        } else if words.starts_with('j') {
        } else if let Some(own) = constant(exe, words, address).or_else(|| text(exe, address)) {
            told.push(own);
        }
    }
    if told.is_empty() { String::new() } else { format!("   ; {}", told.join("; ")) }
}

/// How large the function at *start* is, and who uses it.
pub fn head(exe: &Exe, start: u64) -> String {
    let parts = exe.whole_function(start);
    let size: u64 = parts.iter().map(|part| part.1 - part.0).sum();
    let mut told = format!("function {start:#x}, {size} bytes in {} parts\n", parts.len());
    let uses = [
        exe.find(&start.to_le_bytes(), false).into_iter().map(|at| (at, "data")).collect(),
        code::code_refs(exe, start),
    ]
    .concat();
    for (at, kind) in uses.iter().take(CALLERS) {
        let _ = match exe.in_code(*at) {
            true => writeln!(told, "  used at {at:#x} in {:#x}: {kind}", exe.owner(*at)),
            false => writeln!(told, "  used at {at:#x}: {kind}, in a table"),
        };
    }
    if uses.len() > CALLERS {
        let _ = writeln!(told, "  and {} more: refs {start:#x}", uses.len() - CALLERS);
    }
    told + &crate::known::head(start)
}

/// Where a jump with a condition leads: `dumpbin` writes that address with sixteen digits.
fn leads_to(own: &Line) -> Option<u64> {
    let (name, place) = own.words.split_once(' ')?;
    let jumps = name.starts_with('j') || name.starts_with("loop");
    (jumps && place.len() == 16).then(|| u64::from_str_radix(place, 16).ok())?
}

/// The instructions of a function up to where it ends; None: it is not small, or it calls others.
/// It ends at the first `ret` that no jump inside leads past: what stands behind an early `ret`
/// belongs to it as well.
fn small(lines: &[Line]) -> Option<&[Line]> {
    let is_end = |own: &Line| own.words.starts_with("ret");
    let calls = |own: &Line| own.words.starts_with("call") || own.words.starts_with("jmp");
    let mut many = lines.iter().position(is_end)? + 1;
    loop {
        let whole = &lines[..many];
        if many > SMALL.0 || whole.iter().any(calls) {
            return None;
        }
        let last = whole[many - 1].address;
        let Some(far) = whole.iter().filter_map(leads_to).filter(|&far| far > last).max() else {
            return Some(whole);
        };
        let from = lines.iter().position(|own| own.address >= far)?;
        many = from + lines[from..].iter().position(is_end)? + 1;
    }
}

/// Whether the code at an address can be a small function at all: a `ret` comes soon, and no call
/// or bare jump before it. Our own decoder tells that at once, so `dumpbin` is asked only for the
/// few that can be. Where the decoder does not know an instruction, `dumpbin` decides.
fn may_be_small(exe: &Exe, address: u64) -> bool {
    let Some(code) = exe.offset(address).and_then(|at| exe.data.get(at..)) else { return false };
    let code = &code[..code.len().min(SMALL.1 as usize)];
    let mut at = 0;
    for _ in 0..SMALL.0 {
        let Some(own) = code.get(at..).and_then(Code::read) else { return at < code.len() };
        match (own.map, own.opcode) {
            (0, 0xC2 | 0xC3) => return true,
            (0, 0xCC | 0xE8 | 0xE9 | 0xEB) => return false,
            (0, 0xFF) if matches!(own.reg & 7, 2..=5) => return false,
            _ => at += own.length,
        }
    }
    false
}

/// Those of the called functions that are small, by their addresses, as they are shown.
fn small_ones(exe: &Exe, program: &Path, path: &Path, called: &[u64]) -> HashMap<u64, Vec<String>> {
    let one = |&address: &u64| {
        if !may_be_small(exe, address) {
            return None;
        }
        let range = format!("/range:{address:#x},{:#x}", address + SMALL.1);
        let said = Command::new(program).args(["/nologo", "/disasm", &range]).arg(path).output();
        let lines = read(&String::from_utf8_lossy(&said.ok()?.stdout));
        let whole = small(&lines).filter(|own| own[0].address == address)?;
        let shown = whole.iter().map(|own| {
            format!("{:#x}  {}{}", own.address, plain(exe, &own.words), beside(exe, &own.words))
        });
        Some((address, shown.collect()))
    };
    let share = called.len().div_ceil(AT_ONCE).max(1);
    thread::scope(|scope| {
        let parts: Vec<_> = called
            .chunks(share)
            .map(|part| scope.spawn(move || part.iter().filter_map(one).collect::<Vec<_>>()))
            .collect();
        parts.into_iter().flat_map(|part| part.join().unwrap_or_default()).collect()
    })
}

/// The function that an instruction calls, after bare jumps.
fn called(exe: &Exe, words: &str) -> Option<u64> {
    let own = *addresses(exe, words).first().filter(|_| words.starts_with("call"))?;
    exe.in_code(own).then(|| exe.jump(own).unwrap_or(own))
}

/// The instruction at each of the *addresses* in words; "" where `dumpbin` shows none.
pub fn words(exe: &Exe, path: &Path, addresses: &[u64]) -> Vec<String> {
    let Ok(program) = dumpbin() else { return vec![String::new(); addresses.len()] };
    let one = |&address: &u64| {
        let range = format!("/range:{address:#x},{:#x}", address + LONG);
        let said = Command::new(&program).args(["/nologo", "/disasm", &range]).arg(path).output();
        let lines =
            said.map(|said| read(&String::from_utf8_lossy(&said.stdout))).unwrap_or_default();
        lines.first().filter(|line| line.address == address).map_or(String::new(), |line| {
            format!("{}{}", plain(exe, &line.words), beside(exe, &line.words))
        })
    };
    let share = addresses.len().div_ceil(AT_ONCE).max(1);
    thread::scope(|scope| {
        let parts: Vec<_> = addresses
            .chunks(share)
            .map(|part| scope.spawn(move || part.iter().map(one).collect::<Vec<_>>()))
            .collect();
        parts.into_iter().flat_map(|part| part.join().unwrap_or_default()).collect()
    })
}

/// The function around *address*, whole.
pub fn function(exe: &Exe, path: &Path, address: u64) -> Result<String, String> {
    let start = exe.owner(address);
    let parts = exe.whole_function(start);
    if parts.is_empty() {
        return Err(format!("{address:#x}: no code there"));
    }
    let mut told = head(exe, start);
    let program = dumpbin()?;
    let mut read_parts = Vec::new();
    for &(first, last) in &parts {
        let range = format!("/range:{first:#x},{:#x}", last - 1);
        let said = Command::new(&program)
            .args(["/nologo", "/disasm", &range])
            .arg(path)
            .output()
            .map_err(|error| format!("{}: {error}", program.display()))?;
        let lines = read(&String::from_utf8_lossy(&said.stdout));
        if lines.is_empty() {
            return Err(format!("{first:#x}: dumpbin shows nothing"));
        }
        read_parts.push(lines);
    }
    let all: BTreeSet<u64> =
        read_parts.iter().flatten().filter_map(|line| called(exe, &line.words)).collect();
    let mut small = small_ones(exe, &program, path, &all.into_iter().collect::<Vec<_>>());
    let names = crate::given_names::beside(exe, start);
    for lines in read_parts {
        let jumps = lines.iter().filter(|line| line.words.starts_with('j'));
        let aims: BTreeSet<u64> = jumps.flat_map(|line| addresses(exe, &line.words)).collect();
        told.push('\n');
        // It ends in the middle of its last instruction, and tells the rest as lines of one byte.
        for line in lines.iter().filter(|line| !line.words.is_empty()) {
            if aims.contains(&line.address) {
                let _ = writeln!(told, "to {:#x}:", line.address);
            }
            let words = plain(exe, &line.words);
            let beside = beside(exe, &line.words);
            let name = names.get(&line.address).map_or(String::new(), |own| format!("   {own}"));
            let _ = writeln!(told, "{:#x}  {:<24} {words}{name}{beside}", line.address, line.bytes);
            for own in called(exe, &line.words).and_then(|own| small.remove(&own)).iter().flatten()
            {
                let _ = writeln!(told, "    | {own}");
            }
        }
    }
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::{Line, SMALL, may_be_small, read, small};
    use crate::exe::Exe;

    #[test]
    fn bytes_in_a_second_line_belong_to_the_instruction_before() {
        let said = "Dump of file x.exe\r\n\r\n  \
            000000014375FF81: 48 8B 05 90 F6 D0  mov         rax,qword ptr [000000014746F618h]\r\n\
            \x20                   03\r\n  000000014375FF98: FF C9              dec         ecx\r\n\
            \x20 Summary\r\n";
        let lines = read(said);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].bytes, "48 8B 05 90 F6 D0 03");
        assert_eq!(lines[1].words, "dec ecx");
        assert_eq!(lines[1].address, 0x14375FF98);
    }

    #[test]
    fn only_what_ends_soon_and_calls_nothing_is_small() {
        let lines = |words: &[&str]| -> Vec<Line> {
            let one = |own: &&str| Line { address: 0, bytes: String::new(), words: (*own).into() };
            words.iter().map(one).collect()
        };
        let own = lines(&["mov eax,dword ptr [rcx+8]", "ret", "int 3", "push rbx"]);
        assert_eq!(small(&own).map(<[Line]>::len), Some(2));
        assert!(small(&lines(&["call 0x1", "ret"])).is_none());
        assert!(small(&lines(&["nop"])).is_none()); // its end is not in sight
        assert!(small(&lines(&[&["nop"; SMALL.0][..], &["ret"]].concat())).is_none());
    }

    #[test]
    fn our_decoder_says_at_once_what_cannot_be_small() {
        let can = |code: &[u8]| may_be_small(&Exe::of_code(code), 0x1_4000_1000);
        assert!(can(&[0x8B, 0x41, 0x08, 0xC3])); // mov eax, [rcx+8]; ret
        assert!(can(&[0x85, 0xC9, 0x74, 0x03, 0xB0, 0x01, 0xC3, 0x32, 0xC0, 0xC3])); // with a jump
        assert!(!can(&[0xE8, 0, 0, 0, 0, 0xC3])); // call
        assert!(!can(&[0x48, 0xFF, 0xE0])); // jmp rax
        assert!(!can(&[0xFF, 0x15, 0, 0, 0, 0, 0xC3])); // call [..]
        assert!(!can(&[&[0x90; 30][..], &[0xC3]].concat())); // its end is not in sight
        assert!(!can(&[0x8B, 0xC1])); // it ends in filler, without a `ret`
    }

    #[test]
    fn what_stands_behind_an_early_return_belongs_to_the_function() {
        let lines = |words: &[&str]| -> Vec<Line> {
            let one = |(at, own): (usize, &&str)| Line {
                address: 0x1_4000_1000 + at as u64 * 4,
                bytes: String::new(),
                words: (*own).into(),
            };
            words.iter().enumerate().map(one).collect()
        };
        // The jump leads behind the first `ret`, to the fourth instruction.
        let jump = "je 000000014000100C";
        let own = lines(&[jump, "mov al,1", "ret", "xor eax,eax", "ret", "int 3"]);
        assert_eq!(small(&own).map(<[Line]>::len), Some(5));
        // What stands there calls another function: it is not small.
        let own = lines(&[jump, "mov al,1", "ret", "call 0000000140002000", "ret"]);
        assert!(small(&own).is_none());
        // It leads to where nothing is in sight.
        let own = lines(&["je 0000000140001100", "mov al,1", "ret", "int 3"]);
        assert!(small(&own).is_none());
        // A jump back, or to before the `ret`, changes nothing.
        let own = lines(&["dec ecx", "jne 0000000140001000", "ret", "int 3"]);
        assert_eq!(small(&own).map(<[Line]>::len), Some(3));
    }
}
