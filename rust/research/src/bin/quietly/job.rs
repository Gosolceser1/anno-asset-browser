//! A command with all that it starts: it ends when this program ends, or when it is told to.
use std::io;
use std::ptr::null;

use crate::Handle;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateJobObjectW(security: *const u8, name: *const u16) -> Handle;
    fn SetInformationJobObject(job: Handle, kind: i32, limits: *const u32, length: u32) -> i32;
    fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
    fn TerminateJobObject(job: Handle, code: u32) -> i32;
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

pub struct Job(Handle);

impl Job {
    pub fn of(process: Handle) -> io::Result<Self> {
        let mut limits: Limits = [0; 36];
        limits[FLAGS] = ENDS_WITH_ME;
        let length = size_of::<Limits>() as u32;
        // SAFETY: Windows reads *length* bytes, the size of `limits`, which outlives the call; both
        // nulls mean "none"; the process is the caller's child, still held; a job that could not be
        // made is null, which both calls refuse.
        unsafe {
            let job = CreateJobObjectW(null(), null());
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
