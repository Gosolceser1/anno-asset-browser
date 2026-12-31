//! What another program holds, as Windows tells it from outside: memory, the graphics card's memory, handles, threads.
use std::ffi::c_void;
use std::os::windows::io::AsRawHandle;
use std::process::Child;
use std::ptr::null_mut;

type Pointer = *mut c_void;

const MB: f64 = 1048576.0;
const AS_NUMBER: u32 = 0x200; // PDH_FMT_DOUBLE
const MORE: u32 = 0x8000_07D2; // PDH_MORE_DATA
const PROGRAMS: u32 = 2; // TH32CS_SNAPPROCESS
const MEMORY: &str = "\\GPU Process Memory(*)\\Dedicated Usage";
const LOAD: &str = "\\GPU Engine(*)\\Utilization Percentage";
const DRAWS: &str = "engtype_3D"; // the part of the card that draws

/// PROCESS_MEMORY_COUNTERS_EX
#[repr(C)]
#[derive(Default)]
struct Counters {
    size: u32,
    faults: u32,
    most: usize,
    working: usize,
    quotas: [usize; 4],
    paged: [usize; 2],
    private: usize,
}

/// PROCESSENTRY32W
#[repr(C)]
struct Entry {
    size: u32,
    usage: u32,
    number: u32,
    heap: usize,
    module: u32,
    threads: u32,
    parent: u32,
    class: i32,
    flags: u32,
    name: [u16; 260],
}

/// PDH_FMT_COUNTERVALUE_ITEM_W
#[repr(C)]
struct Item {
    name: *const u16,
    status: u32,
    number: f64,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn K32GetProcessMemoryInfo(process: Pointer, own: *mut Counters, size: u32) -> i32;
    fn GetProcessHandleCount(process: Pointer, count: *mut u32) -> i32;
    fn GetProcessTimes(
        own: Pointer,
        a: *mut u64,
        b: *mut u64,
        inside: *mut u64,
        own: *mut u64,
    ) -> i32;
    fn CreateToolhelp32Snapshot(what: u32, process: u32) -> Pointer;
    fn Process32FirstW(all: Pointer, own: *mut Entry) -> i32;
    fn Process32NextW(all: Pointer, own: *mut Entry) -> i32;
    fn CloseHandle(own: Pointer) -> i32;
    fn GetLocalTime(now: *mut [u16; 8]);
}

#[link(name = "pdh", kind = "raw-dylib")]
unsafe extern "system" {
    fn PdhOpenQueryW(source: *const u16, user: usize, query: *mut Pointer) -> u32;
    fn PdhAddEnglishCounterW(
        query: Pointer,
        path: *const u16,
        user: usize,
        own: *mut Pointer,
    ) -> u32;
    fn PdhCollectQueryData(query: Pointer) -> u32;
    fn PdhGetFormattedCounterArrayW(
        counter: Pointer,
        format: u32,
        size: *mut u32,
        count: *mut u32,
        items: *mut c_void,
    ) -> u32;
    fn PdhCloseQuery(query: Pointer) -> u32;
}

/// What it holds at a second of the day: MB, numbers, seconds of the processor, and percent of the card's time.
#[derive(Clone, Copy, Default)]
pub struct Sample {
    pub at: f64,
    pub working: f64,
    pub private: f64,
    pub card: f64,
    pub handles: f64,
    pub threads: f64,
    pub worked: f64,
    pub load: f64,
}

/// `12:34:56.789` as seconds.
pub fn clock(text: &str) -> Option<f64> {
    let mut all = text.split(':').map(|own| own.parse::<f64>().ok());
    let [hour, minute, second] = [all.next()??, all.next()??, all.next()??];
    all.next().is_none().then_some(hour * 3600.0 + minute * 60.0 + second)
}

fn now() -> f64 {
    let mut now = [0; 8];
    // SAFETY: Windows writes these eight numbers.
    unsafe { GetLocalTime(&mut now) };
    let [.., hour, minute, second, thousandths] = now.map(f64::from);
    hour * 3600.0 + minute * 60.0 + second + thousandths / 1000.0
}

/// Windows' own counts for the graphics card, as in the Task Manager.
struct Card {
    query: Pointer,
    counters: [Pointer; 2],
}

impl Card {
    /// None: Windows does not say.
    fn new() -> Option<Self> {
        let mut own = Self { query: null_mut(), counters: [null_mut(); 2] };
        // SAFETY: the texts end with a zero, and the query is closed once, by Drop.
        unsafe {
            if PdhOpenQueryW(std::ptr::null(), 0, &mut own.query) != 0 {
                own.query = null_mut();
                return None;
            }
            for (path, counter) in [MEMORY, LOAD].into_iter().zip(&mut own.counters) {
                let path: Vec<u16> = path.encode_utf16().chain([0]).collect();
                if PdhAddEnglishCounterW(own.query, path.as_ptr(), 0, counter) != 0 {
                    return None;
                }
            }
            PdhCollectQueryData(own.query);
        }
        Some(own)
    }

    /// All that this counter says of names that begin like that.
    fn of(&self, counter: usize, begins: &str) -> Option<Vec<(String, f64)>> {
        let (mut size, mut count) = (0, 0);
        let (ask, own) = (PdhGetFormattedCounterArrayW, self.counters[counter]);
        // SAFETY: the room is as large as Windows asked for; the names lie in it and end with a zero.
        unsafe {
            if ask(own, AS_NUMBER, &mut size, &mut count, null_mut()) != MORE {
                return None;
            }
            let mut room = vec![0_u64; (size as usize).div_ceil(8)]; // items begin at 8 bytes
            if ask(own, AS_NUMBER, &mut size, &mut count, room.as_mut_ptr().cast()) != 0 {
                return None;
            }
            let items = std::slice::from_raw_parts(room.as_ptr().cast::<Item>(), count as usize);
            let named = items.iter().filter(|own| own.status <= 1).map(|own| {
                let long = (0..).take_while(|&at| *own.name.add(at) != 0).count();
                let name = std::slice::from_raw_parts(own.name, long);
                (String::from_utf16_lossy(name), own.number)
            });
            Some(named.filter(|own| own.0.starts_with(begins)).collect())
        }
    }
}

impl Drop for Card {
    fn drop(&mut self) {
        if !self.query.is_null() {
            // SAFETY: it was opened by `new` and is closed only here.
            unsafe { PdhCloseQuery(self.query) };
        }
    }
}

pub struct Program {
    /// Stays valid as long as the child is there.
    process: Pointer,
    number: u32,
    card: Option<Card>,
}

impl Program {
    pub fn of(child: &Child) -> Self {
        Self { process: child.as_raw_handle().cast(), number: child.id(), card: Card::new() }
    }

    /// None: it has ended.
    pub fn sample(&mut self) -> Option<Sample> {
        let mut memory = Counters { size: size_of::<Counters>() as u32, ..Counters::default() };
        let (mut handles, mut times) = (0, [0_u64; 4]);
        let [begun, ended, inside, own] = &mut times;
        // SAFETY: each writes only what it is handed.
        let is_told = unsafe {
            K32GetProcessMemoryInfo(self.process, &mut memory, memory.size) != 0
                && GetProcessHandleCount(self.process, &mut handles) != 0
                && GetProcessTimes(self.process, begun, ended, inside, own) != 0
        };
        // What Windows does not say of the card is no 0: it must not pass as "nothing grows".
        let [card, load] = self.card().unwrap_or([f64::NAN; 2]);
        is_told.then_some(Sample {
            at: now(),
            working: memory.working as f64 / MB,
            private: memory.private as f64 / MB,
            card,
            handles: f64::from(handles),
            threads: f64::from(self.threads()?),
            worked: (times[2] + times[3]) as f64 * 1e-7,
            load,
        })
    }

    /// Its memory in MB and the share of the time that it draws, percent.
    fn card(&self) -> Option<[f64; 2]> {
        let own = self.card.as_ref()?;
        // SAFETY: the query is open as long as `own` lives.
        unsafe { PdhCollectQueryData(own.query) };
        let begins = format!("pid_{}_", self.number);
        let memory: f64 = own.of(0, &begins)?.iter().map(|own| own.1).sum();
        let draws = own.of(1, &begins)?;
        let load = draws.iter().filter(|own| own.0.ends_with(DRAWS)).map(|own| own.1).sum();
        Some([memory / MB, load])
    }

    fn threads(&self) -> Option<u32> {
        // SAFETY: an entry of numbers may be zero, and its size is told; the handle is closed once.
        unsafe {
            let mut own: Entry = std::mem::zeroed();
            own.size = size_of::<Entry>() as u32;
            let all = CreateToolhelp32Snapshot(PROGRAMS, 0);
            let mut is_there = Process32FirstW(all, &mut own) != 0;
            while is_there && own.number != self.number {
                is_there = Process32NextW(all, &mut own) != 0;
            }
            CloseHandle(all);
            is_there.then_some(own.threads)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_is_watched_until_it_ends() {
        assert_eq!((size_of::<Entry>(), size_of::<Counters>()), (568, 80));
        let mut child = std::process::Command::new("ping")
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(300));
        let own = Program::of(&child).sample();
        child.kill().unwrap();
        child.wait().unwrap();
        let own = own.unwrap();
        assert!((0.1..100.0).contains(&own.private), "{} MB", own.private);
        assert!(own.handles > 5.0 && own.threads >= 1.0 && own.at < 86_400.0);
    }

    #[test]
    fn the_clock_of_the_journal() {
        assert_eq!(clock("01:02:03.5"), Some(3723.5));
        assert!(clock("process").is_none() && clock("1:2").is_none() && clock("1:2:3:4").is_none());
    }
}
