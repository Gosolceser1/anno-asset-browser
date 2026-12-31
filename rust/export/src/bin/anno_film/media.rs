//! The writer of videos that Windows has: Media Foundation, called through its tables of functions. All numbers and the
//! order of the functions are those of the Windows SDK 10.0.26100 (mfapi.h, mfobjects.h, mfreadwrite.h, codecapi.h).
use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt as _;
use std::path::Path;
use std::ptr::{self, NonNull};

type Any = *mut c_void;
type Code = i32;

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

/// The end of each number that names a kind of media (DEFINE_MEDIATYPE_GUID).
const KIND: [u8; 8] = [0x80, 0, 0, 0xaa, 0, 0x38, 0x9b, 0x71];
const VIDEO: Guid = Guid(0x7364_6976, 0, 0x10, KIND);
const H264: Guid = Guid(u32::from_le_bytes(*b"H264"), 0, 0x10, KIND);
const NV12: Guid = Guid(u32::from_le_bytes(*b"NV12"), 0, 0x10, KIND);

/// What a kind of media says of itself (MF_MT_...).
mod says {
    use super::Guid;

    pub const MAJOR_TYPE: Guid =
        Guid(0x48eb_a18e, 0xf8c9, 0x4687, [0xbf, 0x11, 0x0a, 0x74, 0xc9, 0xf9, 0x6a, 0x8f]);
    pub const SUBTYPE: Guid =
        Guid(0xf7e3_4c9a, 0x42e8, 0x4714, [0xb7, 0x4b, 0xcb, 0x29, 0xd7, 0x2c, 0x35, 0xe5]);
    pub const AVG_BITRATE: Guid =
        Guid(0x2033_2624, 0xfb0d, 0x4d9e, [0xbd, 0x0d, 0xcb, 0xf6, 0x78, 0x6c, 0x10, 0x2e]);
    pub const INTERLACE_MODE: Guid =
        Guid(0xe272_4bb8, 0xe676, 0x4806, [0xb4, 0xb2, 0xa8, 0xd6, 0xef, 0xb4, 0x4c, 0xcd]);
    pub const FRAME_SIZE: Guid =
        Guid(0x1652_c33d, 0xd6b2, 0x4012, [0xb8, 0x34, 0x72, 0x03, 0x08, 0x49, 0xa3, 0x7d]);
    pub const FRAME_RATE: Guid =
        Guid(0xc459_a2e8, 0x3d2c, 0x4e44, [0xb1, 0x32, 0xfe, 0xe5, 0x15, 0x6c, 0x7b, 0xb0]);
    pub const PIXEL_ASPECT_RATIO: Guid =
        Guid(0xc637_6a1e, 0x8d0a, 0x4027, [0xbe, 0x45, 0x6d, 0x9a, 0x0a, 0xd3, 0x9b, 0xb6]);
    pub const YUV_MATRIX: Guid =
        Guid(0x3e23_d450, 0x2c75, 0x4d25, [0xa0, 0x0e, 0xb9, 0x16, 0x70, 0xd1, 0x23, 0x27]);
    pub const VIDEO_PRIMARIES: Guid =
        Guid(0xdbfb_e4d7, 0x0740, 0x4ee0, [0x81, 0x92, 0x85, 0x0a, 0xb0, 0xe2, 0x19, 0x35]);
    pub const TRANSFER_FUNCTION: Guid =
        Guid(0x5fb0_fce9, 0xbe5c, 0x4935, [0xa8, 0x11, 0xec, 0x83, 0x8f, 0x8e, 0xed, 0x93]);
    pub const VIDEO_NOMINAL_RANGE: Guid =
        Guid(0xc21b_8ee5, 0xb956, 0x4071, [0x8d, 0xaf, 0x32, 0x5e, 0xdf, 0x5c, 0xab, 0x11]);
    pub const MPEG2_PROFILE: Guid =
        Guid(0xad76_a80b, 0x2d5c, 0x4e0b, [0xb3, 0x75, 0x64, 0xe5, 0x20, 0x13, 0x70, 0x36]);
    pub const MAX_KEYFRAME_SPACING: Guid =
        Guid(0xc16e_b52b, 0x73a1, 0x476f, [0x8d, 0x62, 0x83, 0x9d, 0x6a, 0x02, 0x06, 0x52]);
}

const PROGRESSIVE: u32 = 2; // MFVideoInterlace_Progressive
const BT_709: [u32; 3] = [1, 2, 5]; // MFVideoTransferMatrix_, MFVideoPrimaries_, MFVideoTransFunc_
const RANGE_16_235: u32 = 2; // MFNominalRange_16_235
const HIGH: u32 = 100; // eAVEncH264VProfile_High
const VERSION: u32 = 0x0002_0070; // MF_VERSION
const LITE: u32 = 1; // MFSTARTUP_LITE: no network
const MANY_THREADS: u32 = 0; // COINIT_MULTITHREADED
/// Its times are in units of 100 nanoseconds.
const SECOND: u64 = 10_000_000;

/// Where each function stands in the table of its object.
mod slot {
    pub const RELEASE: usize = 2;
    // IMFAttributes, with which IMFMediaType and IMFSample begin
    pub const SET_UINT32: usize = 21;
    pub const SET_UINT64: usize = 22;
    pub const SET_GUID: usize = 24;
    // IMFSample
    pub const SET_SAMPLE_TIME: usize = 36;
    pub const SET_SAMPLE_DURATION: usize = 38;
    pub const ADD_BUFFER: usize = 42;
    // IMFMediaBuffer
    pub const LOCK: usize = 3;
    pub const UNLOCK: usize = 4;
    pub const SET_CURRENT_LENGTH: usize = 6;
    // IMFSinkWriter
    pub const ADD_STREAM: usize = 3;
    pub const SET_INPUT_MEDIA_TYPE: usize = 4;
    pub const BEGIN_WRITING: usize = 5;
    pub const WRITE_SAMPLE: usize = 6;
    pub const FINALIZE: usize = 11;
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: Any, how: u32) -> Code;
    fn CoUninitialize();
}

#[link(name = "mfplat")]
unsafe extern "system" {
    fn MFStartup(version: u32, flags: u32) -> Code;
    fn MFShutdown() -> Code;
    fn MFCreateMediaType(own: *mut Any) -> Code;
    fn MFCreateSample(own: *mut Any) -> Code;
    fn MFCreateMemoryBuffer(most: u32, own: *mut Any) -> Code;
}

#[link(name = "mfreadwrite")]
unsafe extern "system" {
    fn MFCreateSinkWriterFromURL(url: *const u16, stream: Any, says: Any, own: *mut Any) -> Code;
}

/// What *code* means after *what* was asked for.
fn good(code: Code, what: &str) -> Result<(), String> {
    if code >= 0 { Ok(()) } else { Err(format!("{what}: Windows says {code:#010x}")) }
}

/// An object of Windows; it is given back when this goes.
struct Object(NonNull<c_void>);

impl Object {
    /// The one that *makes* puts into the place that it is given.
    fn new(what: &str, makes: impl FnOnce(*mut Any) -> Code) -> Result<Self, String> {
        let mut own = ptr::null_mut();
        good(makes(&mut own), what)?;
        NonNull::new(own).map(Self).ok_or_else(|| format!("{what}: Windows gave nothing"))
    }

    fn raw(&self) -> Any {
        self.0.as_ptr()
    }

    /// The function at *slot* of its table.
    ///
    /// # Safety
    /// *F* is the type of the function that stands there in the header of its interface, with the object as the first
    /// argument, and the table is that long.
    unsafe fn function<F: Copy>(&self, slot: usize) -> F {
        const { assert!(size_of::<F>() == size_of::<Any>()) };
        // SAFETY: an object of COM begins with the pointer to its table, which lives as long as the object; the caller
        // holds that a function of the type *F* stands at *slot*, and a pointer to a function is as large as *Any*.
        unsafe {
            let table = self.0.cast::<*const Any>().read();
            table.add(slot).cast::<F>().read()
        }
    }
}

impl Drop for Object {
    fn drop(&mut self) {
        // SAFETY: IUnknown::Release stands in every table, and this is the one count that this object has.
        unsafe {
            let release: unsafe extern "system" fn(Any) -> u32 = self.function(slot::RELEASE);
            release(self.raw());
        }
    }
}

/// A kind of media (IMFMediaType).
struct Media(Object);

impl Media {
    fn new(kind: &Guid, size: [usize; 2], pace: u32) -> Result<Self, String> {
        // SAFETY: *own* is a place for one pointer.
        let own = Object::new("a kind of video", |own| unsafe { MFCreateMediaType(own) })?;
        let own = Self(own);
        let [wide, high] = size.map(|own| own as u64);
        own.names(&says::MAJOR_TYPE, &VIDEO)?;
        own.names(&says::SUBTYPE, kind)?;
        own.pairs(&says::FRAME_SIZE, wide, high)?;
        own.pairs(&says::FRAME_RATE, u64::from(pace), 1)?;
        own.pairs(&says::PIXEL_ASPECT_RATIO, 1, 1)?;
        own.number(&says::INTERLACE_MODE, PROGRESSIVE)?;
        let [matrix, primaries, curve] = BT_709;
        own.number(&says::YUV_MATRIX, matrix)?;
        own.number(&says::VIDEO_PRIMARIES, primaries)?;
        own.number(&says::TRANSFER_FUNCTION, curve)?;
        own.number(&says::VIDEO_NOMINAL_RANGE, RANGE_16_235)?;
        Ok(own)
    }

    fn names(&self, what: &Guid, own: &Guid) -> Result<(), String> {
        type Set = unsafe extern "system" fn(Any, *const Guid, *const Guid) -> Code;
        // SAFETY: that is IMFAttributes::SetGUID, which copies both.
        let code = unsafe { self.0.function::<Set>(slot::SET_GUID)(self.0.raw(), what, own) };
        good(code, "a kind of video")
    }

    fn number(&self, what: &Guid, own: u32) -> Result<(), String> {
        type Set = unsafe extern "system" fn(Any, *const Guid, u32) -> Code;
        // SAFETY: that is IMFAttributes::SetUINT32, which copies *what*.
        let code = unsafe { self.0.function::<Set>(slot::SET_UINT32)(self.0.raw(), what, own) };
        good(code, "a kind of video")
    }

    /// Two numbers in one, as MFSetAttributeSize does it: the first in the upper half.
    fn pairs(&self, what: &Guid, first: u64, second: u64) -> Result<(), String> {
        type Set = unsafe extern "system" fn(Any, *const Guid, u64) -> Code;
        let own = first << 32 | second;
        // SAFETY: that is IMFAttributes::SetUINT64, which copies *what*.
        let code = unsafe { self.0.function::<Set>(slot::SET_UINT64)(self.0.raw(), what, own) };
        good(code, "a kind of video")
    }
}

/// Media Foundation is on as long as this lives.
struct Started;

impl Started {
    fn new() -> Result<Self, String> {
        // SAFETY: both only take numbers; Drop ends each that began.
        unsafe {
            good(CoInitializeEx(ptr::null_mut(), MANY_THREADS), "COM")?;
            let own = good(MFStartup(VERSION, LITE), "Media Foundation");
            if own.is_err() {
                CoUninitialize();
            }
            own.map(|()| Self)
        }
    }
}

impl Drop for Started {
    fn drop(&mut self) {
        // SAFETY: both were begun by `new`, on this thread, as no object here can go to another one.
        unsafe {
            MFShutdown();
            CoUninitialize();
        }
    }
}

/// An MP4 with H.264 that is being written.
pub struct Video {
    writer: Object,
    stream: u32,
    size: [usize; 2],
    pace: u32,
    count: u64,
    /// The last one: it goes after the writer.
    _started: Started,
}

impl Video {
    /// *size*: both even. *pace*: pictures a second. *rate*: bits a second, in the mean.
    pub fn new(to: &Path, size: [usize; 2], pace: u32, rate: u32) -> Result<Self, String> {
        type AddStream = unsafe extern "system" fn(Any, Any, *mut u32) -> Code;
        type SetInput = unsafe extern "system" fn(Any, u32, Any, Any) -> Code;
        type Begin = unsafe extern "system" fn(Any) -> Code;
        let started = Started::new()?;
        let name: Vec<u16> = to.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: *name* ends with 0 and lives until the call is over, *own* is a place for one pointer, and without a
        // stream or attributes both are null.
        let writer = Object::new(&to.display().to_string(), |own| unsafe {
            MFCreateSinkWriterFromURL(name.as_ptr(), ptr::null_mut(), ptr::null_mut(), own)
        })?;
        let goes_out = Media::new(&H264, size, pace)?;
        goes_out.number(&says::AVG_BITRATE, rate)?;
        goes_out.number(&says::MPEG2_PROFILE, HIGH)?;
        goes_out.number(&says::MAX_KEYFRAME_SPACING, pace)?; // one whole picture a second
        let comes_in = Media::new(&NV12, size, pace)?;
        let mut stream = 0;
        // SAFETY: those are AddStream, SetInputMediaType and BeginWriting of IMFSinkWriter; the writer keeps what it needs
        // of both kinds, *stream* is a place for one number, and no settings of the encoder are given.
        unsafe {
            let add: AddStream = writer.function(slot::ADD_STREAM);
            good(add(writer.raw(), goes_out.0.raw(), &mut stream), "H.264 of that size and rate")?;
            let set: SetInput = writer.function(slot::SET_INPUT_MEDIA_TYPE);
            let code = set(writer.raw(), stream, comes_in.0.raw(), ptr::null_mut());
            good(code, "H.264 of that size and rate")?;
            let begin: Begin = writer.function(slot::BEGIN_WRITING);
            good(begin(writer.raw()), "the begin of the video")?;
        }
        Ok(Self { writer, stream, size, pace, count: 0, _started: started })
    }

    /// The next picture, as NV12.
    pub fn adds(&mut self, own: &[u8]) -> Result<(), String> {
        type SetTime = unsafe extern "system" fn(Any, i64) -> Code;
        type AddBuffer = unsafe extern "system" fn(Any, Any) -> Code;
        type Write = unsafe extern "system" fn(Any, u32, Any) -> Code;
        if own.len() != self.size[0] * self.size[1] * 3 / 2 {
            return Err(format!("a picture of {} bytes does not fit the video", own.len()));
        }
        let buffer = filled(own)?;
        // SAFETY: *own* is a place for one pointer.
        let sample = Object::new("a picture", |own| unsafe { MFCreateSample(own) })?;
        let at = |count: u64| (count * SECOND / u64::from(self.pace)) as i64;
        let (start, end) = (at(self.count), at(self.count + 1));
        // SAFETY: those are SetSampleTime, SetSampleDuration and AddBuffer of IMFSample, and WriteSample of IMFSinkWriter.
        // Who takes an object counts it for itself, so ours can go afterwards.
        unsafe {
            let set: SetTime = sample.function(slot::SET_SAMPLE_TIME);
            good(set(sample.raw(), start), "the time of a picture")?;
            let set: SetTime = sample.function(slot::SET_SAMPLE_DURATION);
            good(set(sample.raw(), end - start), "the time of a picture")?;
            let add: AddBuffer = sample.function(slot::ADD_BUFFER);
            good(add(sample.raw(), buffer.raw()), "a picture")?;
            let write: Write = self.writer.function(slot::WRITE_SAMPLE);
            good(write(self.writer.raw(), self.stream, sample.raw()), "writing a picture")?;
        }
        self.count += 1;
        Ok(())
    }

    /// Without this the file cannot be played.
    pub fn ends(&mut self) -> Result<(), String> {
        type Finalize = unsafe extern "system" fn(Any) -> Code;
        // SAFETY: that is IMFSinkWriter::Finalize; it waits until all is written.
        let code = unsafe { self.writer.function::<Finalize>(slot::FINALIZE)(self.writer.raw()) };
        good(code, "the end of the video")
    }
}

/// A buffer of Media Foundation with those bytes.
fn filled(own: &[u8]) -> Result<Object, String> {
    type Lock = unsafe extern "system" fn(Any, *mut *mut u8, *mut u32, *mut u32) -> Code;
    type Unlock = unsafe extern "system" fn(Any) -> Code;
    type SetLength = unsafe extern "system" fn(Any, u32) -> Code;
    let long = u32::try_from(own.len()).map_err(|_| "a picture is too large")?;
    // SAFETY: *to* is a place for one pointer.
    let buffer = Object::new("room for a picture", |to| unsafe { MFCreateMemoryBuffer(long, to) })?;
    let mut to = ptr::null_mut();
    // SAFETY: those are Lock, Unlock and SetCurrentLength of IMFMediaBuffer. Between the first two *to* points to the *long*
    // bytes that were asked for, which nobody else has; the two lengths are not asked for.
    unsafe {
        let lock: Lock = buffer.function(slot::LOCK);
        let code = lock(buffer.raw(), &mut to, ptr::null_mut(), ptr::null_mut());
        good(code, "room for a picture")?;
        ptr::copy_nonoverlapping(own.as_ptr(), to, own.len());
        let unlock: Unlock = buffer.function(slot::UNLOCK);
        good(unlock(buffer.raw()), "room for a picture")?;
        let set: SetLength = buffer.function(slot::SET_CURRENT_LENGTH);
        good(set(buffer.raw(), long), "room for a picture")?;
    }
    Ok(buffer)
}
