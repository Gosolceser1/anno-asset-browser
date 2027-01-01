//! The sound output of Windows (waveOut in winmm.dll): blocks of 16-bit samples, played one after the other.
use std::ffi::c_void;

use crate::clip::RATE;
use crate::speakers::{STEREO, Speakers, Wide};
use crate::which_speakers;

/// Samples in one block: 50 ms.
pub const BLOCK: usize = 2400;
/// Blocks that wait to be played: 2.5 s, so that a long sound can be decoded in between.
const WAITING: usize = 50;

const DEFAULT_DEVICE: u32 = u32::MAX;
const IS_DONE: u32 = 1; // WHDR_DONE
const IN_SAMPLES: u32 = 2; // TIME_SAMPLES

type Handle = *mut c_void;

#[repr(C, packed)]
struct Format {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes_a_second: u32,
    frame_bytes: u16,
    bits: u16,
    /// So many bytes follow.
    more: u16,
    bits_used: u16,
    /// The speakers, a bit each.
    mask: u32,
    kind: [u8; 16],
}

/// What `tag` says when there is a mask, and the kind of plain samples (KSDATAFORMAT_SUBTYPE_PCM).
const EXTENSIBLE: u16 = 0xfffe;
const PCM: [u8; 16] = [1, 0, 0, 0, 0, 0, 0x10, 0, 0x80, 0, 0, 0xaa, 0, 0x38, 0x9b, 0x71];

#[repr(C)]
struct Header {
    data: *const c_void,
    size: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: *mut c_void,
    reserved: usize,
}

#[repr(C, packed)]
struct Time {
    kind: u32,
    value: u32,
    more: u32,
}

#[link(name = "winmm")]
unsafe extern "system" {
    fn waveOutOpen(
        handle: *mut Handle,
        device: u32,
        format: *const Format,
        call: usize,
        own: usize,
        flags: u32,
    ) -> u32;
    fn waveOutPrepareHeader(handle: Handle, header: *mut Header, size: u32) -> u32;
    fn waveOutUnprepareHeader(handle: Handle, header: *mut Header, size: u32) -> u32;
    fn waveOutWrite(handle: Handle, header: *mut Header, size: u32) -> u32;
    fn waveOutGetPosition(handle: Handle, time: *mut Time, size: u32) -> u32;
    fn waveOutPause(handle: Handle) -> u32;
    fn waveOutRestart(handle: Handle) -> u32;
    fn waveOutReset(handle: Handle) -> u32;
    fn waveOutClose(handle: Handle) -> u32;
}

const HEADER: u32 = size_of::<Header>() as u32;

/// A block that Windows has. It stays where it is until Windows is done with it: both are boxed.
struct Block {
    header: Box<Header>,
    _samples: Box<[i16]>,
}

/// It stays on the thread that opened it.
pub struct Output {
    handle: Handle,
    blocks: Vec<Block>,
    speakers: Speakers,
    /// Samples since the device last began.
    written: u32,
}

impl Output {
    /// On the output that Windows has as its default, with the speakers that are set up for it.
    pub fn open() -> Result<Self, String> {
        let all = which_speakers::mask().and_then(Speakers::of).unwrap_or_default();
        Self::on(all).or_else(|why| {
            if all.mask == STEREO { Err(why) } else { Self::on(Speakers::default()) }
        })
    }

    fn on(speakers: Speakers) -> Result<Self, String> {
        let bytes = (speakers.count() * size_of::<i16>()) as u32;
        let format = Format {
            tag: EXTENSIBLE,
            channels: speakers.count() as u16,
            rate: RATE,
            bytes_a_second: RATE * bytes,
            frame_bytes: bytes as u16,
            bits: 16,
            more: 22,
            bits_used: 16,
            mask: speakers.mask,
            kind: PCM,
        };
        let mut handle = std::ptr::null_mut();
        // SAFETY: both pointers are to values of this function; without a call back nothing else is kept.
        let told =
            unsafe { waveOutOpen(&raw mut handle, DEFAULT_DEVICE, &raw const format, 0, 0, 0) };
        match told {
            0 => Ok(Self { handle, blocks: Vec::new(), speakers, written: 0 }),
            why => Err(format!("Windows has no sound output (waveOutOpen: {why})")),
        }
    }

    pub fn speakers(&self) -> Speakers {
        self.speakers
    }

    /// Give back what was played.
    fn tidy(&mut self) {
        let handle = self.handle;
        self.blocks.retain_mut(|own| {
            let header = &raw mut *own.header;
            // SAFETY: the header is one that was prepared; Windows writes its flags, so they are read as they are now.
            unsafe {
                let is_done = (&raw const (*header).flags).read_volatile() & IS_DONE != 0;
                !is_done || waveOutUnprepareHeader(handle, header, HEADER) != 0
            }
        });
    }

    /// Whether another block can wait.
    pub fn has_room(&mut self) -> bool {
        self.tidy();
        self.blocks.len() < WAITING
    }

    /// Seconds that were written and not played yet.
    pub fn waiting(&mut self) -> f64 {
        let mut now = Time { kind: IN_SAMPLES, value: 0, more: 0 };
        // SAFETY: *now* is as large as is said.
        let told =
            unsafe { waveOutGetPosition(self.handle, &raw mut now, size_of::<Time>() as u32) };
        if told != 0 || now.kind != IN_SAMPLES {
            self.tidy();
            return (self.blocks.len() * BLOCK) as f64 / f64::from(RATE);
        }
        // Both begin again at 0 after a day.
        let left = self.written.wrapping_sub(now.value) as i32;
        f64::from(left.max(0)) / f64::from(RATE)
    }

    pub fn write(&mut self, samples: &[Wide]) -> Result<(), String> {
        let (many, count) = (samples.len(), self.speakers.count());
        let samples: Box<[i16]> = samples.iter().flat_map(|own| &own[..count]).copied().collect();
        let mut header = Box::new(Header {
            data: samples.as_ptr().cast(),
            size: size_of_val(&*samples) as u32,
            recorded: 0,
            user: 0,
            flags: 0,
            loops: 0,
            next: std::ptr::null_mut(),
            reserved: 0,
        });
        let own = &raw mut *header;
        // SAFETY: header and samples stay where they are until `tidy` or `drop` has them back.
        let told = unsafe {
            match waveOutPrepareHeader(self.handle, own, HEADER) {
                0 => waveOutWrite(self.handle, own, HEADER),
                why => why,
            }
        };
        self.written = self.written.wrapping_add(many as u32);
        self.blocks.push(Block { header, _samples: samples });
        if told == 0 { Ok(()) } else { Err(format!("Windows does not take the sound ({told})")) }
    }

    pub fn pause(&self) {
        // SAFETY: the handle is open.
        unsafe { waveOutPause(self.handle) };
    }

    pub fn goes_on(&self) {
        // SAFETY: the handle is open.
        unsafe { waveOutRestart(self.handle) };
    }

    /// Throw away what waits.
    pub fn flush(&mut self) {
        // SAFETY: the handle is open. Windows marks all blocks as done.
        unsafe { waveOutReset(self.handle) };
        self.written = 0;
        self.tidy();
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        self.flush();
        // SAFETY: nothing waits any more, and nothing uses the handle after this.
        unsafe { waveOutClose(self.handle) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays a tenth of a second of silence, on the speakers that are set up and on two and on six.
    #[test]
    #[ignore = "opens the sound output of this computer"]
    fn windows_takes_the_blocks() {
        let six = Speakers::of(0x3f).unwrap();
        for own in [Output::open(), Output::on(Speakers::default()), Output::on(six)] {
            let mut own = own.unwrap();
            own.write(&vec![Wide::default(); BLOCK]).unwrap();
            own.write(&vec![Wide::default(); BLOCK]).unwrap();
            let long = own.waiting();
            assert!(long > 0.05 && long < 0.11, "{long}");
            std::thread::sleep(std::time::Duration::from_millis(600));
            let left = own.waiting();
            println!("{:x}: {long:.3} s, then {left:.3} s", own.speakers.mask);
            assert!(left == 0.0);
        }
    }
}
