//! Pictures to JPG files, and PNG and JPG files to pictures, by the part of Windows that does it for every program (Windows Imaging Component, which
//! texconv takes too). Its objects are tables of functions; the numbers are those of wincodec.h.
use std::ffi::c_void;
use std::ptr::{null, null_mut};

type Pointer = *mut c_void;

#[repr(C)]
struct Id(u32, u16, u16, [u8; 8]);

const FACTORY_CLASS: Id =
    Id(0xCACA_F262, 0x9370, 0x4615, [0xA1, 0x3B, 0x9F, 0x55, 0x39, 0xDA, 0x4C, 0x0A]);
const FACTORY: Id =
    Id(0xEC5E_C8A9, 0xC395, 0x4314, [0x9C, 0x77, 0x54, 0xD7, 0xA9, 0x35, 0xFF, 0x70]);
const JPEG: Id = Id(0x19E4_A5AA, 0x5662, 0x4FC5, [0xA0, 0xC0, 0x17, 0x58, 0x02, 0x8E, 0x10, 0x57]);
const RGBA: Id = Id(0xF5C7_AD2D, 0x6A8D, 0x43DD, [0xA7, 0xA8, 0xA2, 0x99, 0x35, 0x26, 0x1A, 0xE9]);
const BGR: Id = Id(0x6FDD_C324, 0x4E03, 0x4BFE, [0xB1, 0x85, 0x3D, 0x77, 0x76, 0x8D, 0xC9, 0x0C]);

const RELEASE: usize = 2;
const CREATE_DECODER: usize = 4; // from a stream
const CREATE_ENCODER: usize = 8;
const CREATE_CONVERTER: usize = 10;
const GET_FRAME: usize = 13;
const GET_SIZE: usize = 3;
const COPY_PIXELS: usize = 7;
const CONVERT: usize = 8;
const BEGIN: usize = 3; // of an encoder with a stream, and of a frame
const CREATE_FRAME: usize = 10;
const COMMIT_FILE: usize = 11;
const SET_SIZE: usize = 4;
const SET_FORMAT: usize = 6;
const WRITE_PIXELS: usize = 10;
const COMMIT_FRAME: usize = 12;
const NOT_KEPT: u32 = 2; // WICBitmapEncoderNoCache
const IN_THIS_PROGRAM: u32 = 1; // CLSCTX_INPROC_SERVER

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(none: *const c_void, how: u32) -> i32;
    fn CoUninitialize();
    fn CoCreateInstance(
        class: *const Id,
        outer: Pointer,
        how: u32,
        of: *const Id,
        own: *mut Pointer,
    ) -> i32;
    fn CreateStreamOnHGlobal(memory: Pointer, goes_with_it: i32, own: *mut Pointer) -> i32;
    fn GetHGlobalFromStream(stream: Pointer, memory: *mut Pointer) -> i32;
}

#[link(name = "shlwapi")]
unsafe extern "system" {
    fn SHCreateMemStream(bytes: *const u8, count: u32) -> Pointer;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GlobalLock(memory: Pointer) -> *const u8;
    fn GlobalUnlock(memory: Pointer) -> i32;
}

/// The function with that number, whose words are of these types after the object itself.
macro_rules! call {
    ($own:expr, $number:expr, $($word:expr => $kind:ty),*) => {{
        let table = *$own.0.cast::<*const usize>();
        let function: unsafe extern "system" fn(Pointer, $($kind),*) -> i32 =
            std::mem::transmute(*table.add($number));
        function($own.0, $($word),*)
    }};
}

/// An object of COM; it is given back when it goes.
struct Own(Pointer);

impl Drop for Own {
    fn drop(&mut self) {
        // SAFETY: it is an object of COM that was given to us, and this is the last use of it.
        unsafe { call!(self, RELEASE,) };
    }
}

/// COM is begun for this thread, and ended with it if we began it.
struct Begun(bool);

impl Begun {
    fn new() -> Self {
        // SAFETY: it takes no memory of ours. It is not begun again where it runs in another way already.
        Self(unsafe { CoInitializeEx(null(), 0) } >= 0)
    }
}

impl Drop for Begun {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: it belongs to the call in `new`.
            unsafe { CoUninitialize() };
        }
    }
}

fn good(what: &str, result: i32) -> Result<(), String> {
    if result >= 0 { Ok(()) } else { Err(format!("picture: {what}: {result:#010x}")) }
}

/// *pixels*, *across* wide, as a JPG file with the usual quality of Windows.
pub fn packed(pixels: &[[u8; 3]], across: usize) -> Result<Vec<u8>, String> {
    let down = pixels.len().checked_div(across).unwrap_or(0);
    let (wide, high) = (u32::try_from(across), u32::try_from(down));
    let size = u32::try_from(pixels.len() * 3);
    let (Ok(wide), Ok(high), Ok(size)) = (wide, high, size) else {
        return Err("JPG: it is too large".into());
    };
    if down == 0 || pixels.len() != across * down {
        return Err("it is no whole picture".into());
    }
    let turned: Vec<[u8; 3]> =
        pixels.iter().map(|&[red, green, blue]| [blue, green, red]).collect();
    let _begun = Begun::new();
    // SAFETY: each function is called as wincodec.h declares it, on an object that the call before it gave, and the
    // pixels are as many as it is told.
    unsafe {
        let (mut factory, mut stream) = (null_mut(), null_mut());
        let made =
            CoCreateInstance(&FACTORY_CLASS, null_mut(), IN_THIS_PROGRAM, &FACTORY, &mut factory);
        good("the part of Windows", made)?;
        let factory = Own(factory);
        good("memory", CreateStreamOnHGlobal(null_mut(), 1, &mut stream))?;
        let stream = Own(stream);
        let mut encoder = null_mut();
        let made = call!(factory, CREATE_ENCODER, &JPEG => *const Id, null() => *const Id,
            &mut encoder => *mut Pointer);
        good("the writer", made)?;
        let encoder = Own(encoder);
        good("begin", call!(encoder, BEGIN, stream.0 => Pointer, NOT_KEPT => u32))?;
        let mut frame = null_mut();
        good(
            "a picture",
            call!(encoder, CREATE_FRAME, &mut frame => *mut Pointer, null_mut() => *mut Pointer),
        )?;
        let frame = Own(frame);
        good("begin the picture", call!(frame, BEGIN, null_mut() => Pointer))?;
        good("its size", call!(frame, SET_SIZE, wide => u32, high => u32))?;
        let mut format = Id(BGR.0, BGR.1, BGR.2, BGR.3);
        good("its colours", call!(frame, SET_FORMAT, &mut format => *mut Id))?;
        if (format.0, format.3) != (BGR.0, BGR.3) {
            return Err("JPG: this Windows wants other colours".into());
        }
        let bytes = turned.as_ptr().cast::<u8>();
        let written = call!(frame, WRITE_PIXELS, high => u32, wide * 3 => u32, size => u32, bytes => *const u8);
        good("the pixels", written)?;
        good("end the picture", call!(frame, COMMIT_FRAME,))?;
        good("end", call!(encoder, COMMIT_FILE,))?;
        taken(&stream)
    }
}

/// The first picture of a PNG or JPG *file*: across, down, and red, green, blue and alpha of each
/// pixel.
pub fn unpacked(file: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let long = u32::try_from(file.len()).map_err(|_| "it is too large".to_string())?;
    let _begun = Begun::new();
    // SAFETY: each function is called as wincodec.h declares it, on an object that the call before it gave; the
    // stream has its own copy of the file, and the pixels get as many bytes as they are told to have.
    unsafe {
        let mut factory = null_mut();
        let made =
            CoCreateInstance(&FACTORY_CLASS, null_mut(), IN_THIS_PROGRAM, &FACTORY, &mut factory);
        good("the part of Windows", made)?;
        let factory = Own(factory);
        let stream = SHCreateMemStream(file.as_ptr(), long);
        if stream.is_null() {
            return Err("no memory for it".into());
        }
        let stream = Own(stream);
        let mut own = null_mut();
        let made = call!(factory, CREATE_DECODER, stream.0 => Pointer, null() => *const Id, 0 => u32,
            &mut own => *mut Pointer);
        good("the reader", made)?;
        let decoder = Own(own);
        let mut own = null_mut();
        good("the picture", call!(decoder, GET_FRAME, 0 => u32, &mut own => *mut Pointer))?;
        let frame = Own(own);
        let mut own = null_mut();
        good("the colours", call!(factory, CREATE_CONVERTER, &mut own => *mut Pointer))?;
        let colors = Own(own);
        let made = call!(colors, CONVERT, frame.0 => Pointer, &RGBA => *const Id, 0 => u32,
            null_mut() => Pointer, 0.0 => f64, 0 => u32);
        good("its colours", made)?;
        let (mut wide, mut high) = (0_u32, 0_u32);
        good("its size", call!(colors, GET_SIZE, &mut wide => *mut u32, &mut high => *mut u32))?;
        let size = u64::from(wide) * u64::from(high) * 4;
        let count = u32::try_from(size).map_err(|_| "it is too large".to_string())?;
        let mut found = vec![0_u8; count as usize];
        let read = call!(colors, COPY_PIXELS, null() => *const i32, wide * 4 => u32, count => u32,
            found.as_mut_ptr() => *mut u8);
        good("its pixels", read)?;
        Ok((wide, high, found))
    }
}

/// What was written to *stream*.
///
/// # Safety
/// It is a stream of `CreateStreamOnHGlobal`.
unsafe fn taken(stream: &Own) -> Result<Vec<u8>, String> {
    const SEEK: usize = 5;
    const FROM_HERE: u32 = 1;
    let (mut end, mut memory) = (0_u64, null_mut());
    // SAFETY: the memory belongs to the stream, which is alive, and has at least as many bytes as were written.
    unsafe {
        good(
            "how long it is",
            call!(stream, SEEK, 0 => i64, FROM_HERE => u32, &mut end => *mut u64),
        )?;
        good("its bytes", GetHGlobalFromStream(stream.0, &mut memory))?;
        let bytes = GlobalLock(memory);
        if bytes.is_null() {
            return Err("JPG: its bytes".into());
        }
        let own = std::slice::from_raw_parts(bytes, end as usize).to_vec();
        GlobalUnlock(memory);
        Ok(own)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_comes_back() {
        let own = [10, 20, 30, 255, 40, 50, 60, 128];
        let file = anno_files::png::packed(&own, 2, 4).unwrap();
        assert_eq!(unpacked(&file).unwrap(), (2, 1, own.to_vec()));
        assert!(unpacked(b"no picture").is_err());
    }
}
