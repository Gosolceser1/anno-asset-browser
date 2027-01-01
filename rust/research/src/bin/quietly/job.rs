//! A command with all that it starts: it ends when this program ends, or when it is told to. It has
//! a name with the number of this program, by which another one sees what belongs to it.
use std::io;
use std::ptr::{null, null_mut};

use crate::Handle;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateJobObjectW(security: *const u8, name: *const u16) -> Handle;
    fn SetInformationJobObject(job: Handle, kind: i32, limits: *const u32, length: u32) -> i32;
    fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
    fn TerminateJobObject(job: Handle, code: u32) -> i32;
    fn OpenJobObjectW(access: u32, inherits: i32, name: *const u16) -> Handle;
    fn QueryInformationJobObject(
        job: Handle,
        kind: i32,
        found: *mut u8,
        length: u32,
        used: *mut u32,
    ) -> i32;
    fn CloseHandle(own: Handle) -> i32;
}

/// JOBOBJECT_EXTENDED_LIMIT_INFORMATION as numbers of four bytes.
type Limits = [u32; 36];
const LIMITS: i32 = 9; // JobObjectExtendedLimitInformation
const FLAGS: usize = 4;
const ENDS_WITH_ME: u32 = 0x2000; // JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
const CORES: usize = 12; // and 13: the cores it may use
const ON_CORES: u32 = 0x10; // JOB_OBJECT_LIMIT_AFFINITY
const RATE: i32 = 15; // JobObjectCpuRateControlInformation
const CAPPED: u32 = 0x1 | 0x4; // JOB_OBJECT_CPU_RATE_CONTROL_ENABLE | _HARD_CAP
/// Hundredths of a percent of ALL cores: 100 would be a sixth of one core on this computer, and a
/// thread that takes memory still got 1.7 GB a second with it; with 1 about 50 MB (measured by
/// the optimizations chat, 2026-12-27).
const CRAWLS: u32 = 1;
/// PeakJobMemoryUsed, the last number of the limits: the most that all its programs together had
/// asked for. Windows promises that room, so it is more than what lies in the computer's memory.
const PEAK: usize = 34;
/// JobObjectBasicAccountingInformation: two times in tenths of a microsecond, for the programs and
/// for what Windows did for them, and more.
const ACCOUNTS: i32 = 1;
type Accounts = [u64; 6];
const PROGRAMS: i32 = 3; // JobObjectBasicProcessIdList
const MOST: usize = 1024; // programs of one job
/// Two numbers of four bytes, how many there are and how many follow, then theirs.
type Members = [u64; MOST + 1];
const MAY_ASK: u32 = 4; // JOB_OBJECT_QUERY

pub struct Job(Handle);

fn name(number: u32) -> Vec<u16> {
    format!("Local\\anno_quietly.job.{number}\0").encode_utf16().collect()
}

/// What Windows tells of a *job*, in *found*.
fn asks<T>(job: Handle, kind: i32, found: &mut T) -> bool {
    let length = size_of::<T>() as u32;
    let found = std::ptr::from_mut(found).cast();
    // SAFETY: Windows writes at most *length* bytes, the size of `found`, which is plain numbers in
    // all three uses; a job that is not good is refused.
    unsafe { QueryInformationJobObject(job, kind, found, length, null_mut()) != 0 }
}

/// The numbers of the programs in the job of the quietly with that *number*, and its own.
pub fn holds(number: u32) -> Vec<u32> {
    let (mut found, mut all): (Members, _) = ([0; MOST + 1], vec![number]);
    // SAFETY: the name ends with a 0 and outlives the call; what is opened is closed once.
    unsafe {
        let job = OpenJobObjectW(MAY_ASK, 0, name(number).as_ptr());
        if job.is_null() {
            return all;
        }
        if asks(job, PROGRAMS, &mut found) {
            let many = (found[0] >> 32) as usize;
            all.extend(found[1..].iter().take(many).map(|own| *own as u32));
        }
        CloseHandle(job);
    }
    all
}

impl Job {
    pub fn of(process: Handle) -> io::Result<Self> {
        Self::made(process, Some(std::process::id()))
    }

    /// *number*: that of its name; without one nobody else sees what it holds.
    pub fn made(process: Handle, number: Option<u32>) -> io::Result<Self> {
        let name = number.map(name);
        let mut limits: Limits = [0; 36];
        limits[FLAGS] = ENDS_WITH_ME;
        let length = size_of::<Limits>() as u32;
        // SAFETY: Windows reads *length* bytes, the size of `limits`, which outlives the call; the
        // null means the usual rights; the name ends with a 0 and outlives the call, and null is
        // none; the process is the caller's child, still held; a job that could not be made is
        // null, which both calls refuse.
        unsafe {
            let job = CreateJobObjectW(null(), name.as_ref().map_or(null(), |own| own.as_ptr()));
            let is_done = SetInformationJobObject(job, LIMITS, limits.as_ptr(), length) != 0
                && AssignProcessToJobObject(job, process) != 0;
            if is_done { Ok(Self(job)) } else { Err(io::Error::last_os_error()) }
        }
    }

    /// Only these cores work for all that it holds, one bit each.
    pub fn works_on(&self, cores: usize) -> bool {
        let mut limits: Limits = [0; 36];
        limits[FLAGS] = ENDS_WITH_ME | ON_CORES;
        [limits[CORES], limits[CORES + 1]] = [cores as u32, (cores as u64 >> 32) as u32];
        let length = size_of::<Limits>() as u32;
        // SAFETY: the job is held until this program ends, and *length* is the size of `limits`.
        unsafe { SetInformationJobObject(self.0, LIMITS, limits.as_ptr(), length) != 0 }
    }

    /// The most memory it had, in GB, and the seconds that the processor worked for it.
    pub fn used(&self) -> Option<(f64, u64)> {
        let (mut limits, mut accounts): (Limits, Accounts) = ([0; 36], [0; 6]);
        let is_told = asks(self.0, LIMITS, &mut limits) && asks(self.0, ACCOUNTS, &mut accounts);
        let peak = u64::from(limits[PEAK]) | u64::from(limits[PEAK + 1]) << 32;
        let worked = (accounts[0] + accounts[1]) / 10_000_000;
        is_told.then(|| (peak as f64 / f64::from(1 << 30), worked))
    }

    pub fn ends(&self) {
        // SAFETY: the job is held until this program ends; no memory is handed over.
        unsafe { TerminateJobObject(self.0, 1) };
    }

    /// Lets all that it holds all but stand still, or go on: what stands takes no more memory.
    pub fn slows(&self, is_slow: bool) -> bool {
        let rate: [u32; 2] = if is_slow { [CAPPED, CRAWLS] } else { [0, 0] };
        // SAFETY: the job is held until this program ends, and the length told is that of `rate`.
        unsafe {
            SetInformationJobObject(self.0, RATE, rate.as_ptr(), size_of_val(&rate) as u32) != 0
        }
    }
}
