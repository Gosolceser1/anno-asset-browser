//! OpenGL in a window: its context, its functions, and the shaders.
use std::ffi::{CStr, CString, c_char, c_void};
use std::path::Path;
use std::ptr::null_mut;

use crate::system::*;
use crate::window::Place;

pub const BYTES: u32 = 0x1401;
pub const RGBA: u32 = 0x1908;
pub const RGBA8: u32 = 0x8058;
pub const FRAMEBUFFER: u32 = 0x8D40;
pub const RENDERBUFFER: u32 = 0x8D41;
pub const COLOR_PLACE: u32 = 0x8CE0;
pub const DEPTH_FORMAT: u32 = 0x81A6; // GL_DEPTH_COMPONENT24
pub const DEPTH_PLACE: u32 = 0x8D00;
pub const COMPLETE: u32 = 0x8CD5;
/// The card that draws, once it did.
pub static CARD: std::sync::OnceLock<String> = std::sync::OnceLock::new();

const COMPILED: u32 = 0x8B81;
const LINKED: u32 = 0x8B82;
const VENDOR_NAME: u32 = 0x1F01; // GL_RENDERER
const VERSION: u32 = 0x1F02;
const LONGEST_TOLD: usize = 4096;
/// What the shaders are written for: the `#version` of the newest that is always needed.
const NEEDED: (u32, u32) = (4, 0);

/// The functions of the driver, looked up once; without one of them there is no picture.
macro_rules! functions {
    ($all:ident: $($name:ident($($own:ident: $kind:ty),*) $(-> $gives:ty)?;)*) => {
        #[allow(non_snake_case)]
        pub struct $all { $(pub $name: unsafe extern "system" fn($($kind),*) $(-> $gives)?,)* }

        impl $all {
            pub fn load() -> Result<Self, String> {
                Ok(Self { $($name: {
                    let there = address(stringify!($name))?;
                    // SAFETY: the driver's function has this shape: glcorearb.h.
                    unsafe { std::mem::transmute::<
                        Pointer, unsafe extern "system" fn($($kind),*) $(-> $gives)?>(there) }
                },)* })
            }
        }
    };
}

pub(crate) use functions;

functions! { Functions:
    glGetString(name: u32) -> *const c_char;
    glGetError() -> u32;
    glGetIntegerv(what: u32, found: *mut i32);
    glFinish();
    glReadPixels(x: i32, y: i32, wide: i32, high: i32, parts: u32, kind: u32, to: *mut c_void);
    glCreateShader(kind: u32) -> u32;
    glShaderSource(shader: u32, count: i32, texts: *const *const c_char, lengths: *const i32);
    glCompileShader(shader: u32);
    glGetShaderiv(shader: u32, what: u32, found: *mut i32);
    glGetShaderInfoLog(shader: u32, room: i32, length: *mut i32, text: *mut c_char);
    glDeleteShader(shader: u32);
    glCreateProgram() -> u32;
    glAttachShader(program: u32, shader: u32);
    glLinkProgram(program: u32);
    glGetProgramiv(program: u32, what: u32, found: *mut i32);
    glGetProgramInfoLog(program: u32, room: i32, length: *mut i32, text: *mut c_char);
    glGenFramebuffers(count: i32, found: *mut u32);
    glBindFramebuffer(kind: u32, buffer: u32);
    glGenRenderbuffers(count: i32, found: *mut u32);
    glBindRenderbuffer(kind: u32, buffer: u32);
    glRenderbufferStorage(kind: u32, format: u32, wide: i32, high: i32);
    glFramebufferRenderbuffer(kind: u32, place: u32, what: u32, buffer: u32);
    glCheckFramebufferStatus(kind: u32) -> u32;
    wglSwapIntervalEXT(pictures: i32) -> i32;
}

/// Where the driver has the function *name*.
pub fn address(name: &str) -> Result<Pointer, String> {
    let (own, library) = (CString::new(name).map_err(|error| error.to_string())?, wide("opengl32"));
    // SAFETY: both names are texts that end with 0 and live until the calls are over.
    unsafe {
        // Newer functions come from the driver; it says -1 to 3 for one that it does not know,
        // as for the oldest, which are in Windows' own library.
        let there = wglGetProcAddress(own.as_ptr());
        let there = if (-1..=3).contains(&(there as isize)) {
            GetProcAddress(GetModuleHandleW(library.as_ptr()), own.as_ptr())
        } else {
            there
        };
        if there.is_null() { Err(format!("OpenGL has no {name}")) } else { Ok(there) }
    }
}

/// What the driver says about itself; "": nothing.
///
/// # Safety
/// *own* is null or a text that ends with 0.
unsafe fn text(own: *const c_char) -> String {
    if own.is_null() {
        return String::new();
    }
    // SAFETY: the caller holds that it is a text of C; the driver keeps it as long as the context.
    unsafe { CStr::from_ptr(own) }.to_string_lossy().into_owned()
}

/// Why a driver of that *version* is too old, for the *card*; None: it is not, or it does not say
/// (app/gl_limits.py).
fn too_old(version: &str, card: &str) -> Option<String> {
    let number = version.split_whitespace().find(|own| own.contains('.'))?;
    let mut numbers = number.split('.').map(|own| own.parse::<u32>().ok());
    let offered = (numbers.next()??, numbers.next()??);
    let card = if card.is_empty() { "unknown" } else { card };
    (offered < NEEDED).then(|| {
        format!(
            "the 3D view needs OpenGL {}.{}, but this graphics driver ({card}) offers {}.{}",
            NEEDED.0, NEEDED.1, offered.0, offered.1
        )
    })
}

/// The graphics card for one window, in the thread that made it.
pub struct Card {
    pub gl: Functions,
    place: Place,
    device: Pointer,
    context: Pointer,
}

impl Card {
    pub fn new(place: Place) -> Result<Self, String> {
        let pixels = Pixels {
            size: size_of::<Pixels>() as u16,
            version: 1,
            flags: PIXELS_FOR_GL,
            color_bits: 32,
            depth_bits: 24,
            stencil_bits: 8,
            ..Pixels::default()
        };
        // SAFETY: the window belongs to this thread, *pixels* has the size that it says, and
        // glGetString has the shape of glcorearb.h; it is asked after the context is current.
        unsafe {
            let device = GetDC(place.pointer());
            let format = ChoosePixelFormat(device, &pixels);
            if format <= 0 || SetPixelFormat(device, format, &pixels) == 0 {
                return Err("no usable pixel format".into());
            }
            let context = wglCreateContext(device);
            if context.is_null() || wglMakeCurrent(device, context) == 0 {
                return Err("could not create the OpenGL context".into());
            }
            // An old driver has not all functions: its version says more than the first one missing.
            let gives = std::mem::transmute::<
                Pointer,
                unsafe extern "system" fn(u32) -> *const c_char,
            >(address("glGetString")?);
            if let Some(why) = too_old(&text(gives(VERSION)), &text(gives(VENDOR_NAME))) {
                return Err(why);
            }
            let own = Self { gl: Functions::load()?, place, device, context };
            own.keeps_built();
            Ok(own)
        }
    }

    /// What it builds of our shaders is kept between two starts, in the folder of `caches::folder`, but below
    /// USERPROFILE, as the driver looks for its own: for the user that is the same, and `quietly` leads what is
    /// tested elsewhere.
    fn keeps_built(&self) {
        let Some(home) = std::env::var_os("USERPROFILE") else { return };
        let own = Path::new(&home).join("AppData/Local/anno-rda-extract/browser-cache/shaders");
        let (name, version) = self.names();
        anno_render::built::keeps_in(&own, &format!("{name}, {version}"));
    }

    /// (the card, its version of OpenGL).
    pub fn names(&self) -> (String, String) {
        // SAFETY: the context of the Card is current on this thread; the driver gives a text of C
        // or null.
        let name = |what: u32| unsafe { text((self.gl.glGetString)(what)) };
        (name(VENDOR_NAME), name(VERSION))
    }

    /// The bytes that are free on it; None: its driver does not say it.
    pub fn free(&self) -> Option<u64> {
        const FREE_NOW: u32 = 0x9049; // GPU_MEMORY_INFO_CURRENT_AVAILABLE_VIDMEM_NVX, in KB
        let mut found = 0;
        // SAFETY: the context of the Card is current on this thread; the driver writes one number or none.
        unsafe {
            (self.gl.glGetIntegerv)(FREE_NOW, &mut found);
            if found == 0 {
                (self.gl.glGetError)(); // it does not know the word: nobody else hears of it
            }
        }
        (found > 0).then(|| found as u64 * 1024)
    }

    /// Show what was drawn; with *waits* at the next refresh of the screen.
    pub fn waits(&self, waits: bool) {
        // SAFETY: the context of the Card is current on this thread; a number only.
        unsafe { (self.gl.wglSwapIntervalEXT)(i32::from(waits)) };
    }

    pub fn shows(&self) {
        // SAFETY: the device is that of the window, which `new` or `comes` took.
        unsafe { SwapBuffers(self.device) };
    }

    /// What the driver says against one shader by itself.
    #[cfg(test)]
    pub fn compiles(&self, kind: u32, text: &str) -> Result<(), String> {
        let gl = &self.gl;
        // SAFETY: the context of the Card is current on this thread; one text with its length, which
        // the driver copies, and what tells about a shader is asked about one.
        unsafe {
            let shader = (gl.glCreateShader)(kind);
            let (texts, length) = (text.as_ptr().cast::<c_char>(), text.len() as i32);
            (gl.glShaderSource)(shader, 1, &texts, &length);
            (gl.glCompileShader)(shader);
            let found = told(shader, COMPILED, gl.glGetShaderiv, gl.glGetShaderInfoLog);
            (gl.glDeleteShader)(shader);
            found
        }
    }

    /// A program of these shaders, each with its kind, or why there is none.
    pub fn program_of(&self, shaders: &[(u32, &str)]) -> Result<u32, String> {
        let gl = &self.gl;
        // SAFETY: the context of the Card is current on this thread; one text with its length, which
        // the driver copies, and each of the two is asked about what it tells about.
        unsafe {
            let program = (gl.glCreateProgram)();
            for &(kind, text) in shaders {
                let shader = (gl.glCreateShader)(kind);
                let (texts, length) = (text.as_ptr().cast::<c_char>(), text.len() as i32);
                (gl.glShaderSource)(shader, 1, &texts, &length);
                (gl.glCompileShader)(shader);
                told(shader, COMPILED, gl.glGetShaderiv, gl.glGetShaderInfoLog)?;
                (gl.glAttachShader)(program, shader);
                (gl.glDeleteShader)(shader); // it stays as long as the program has it
            }
            (gl.glLinkProgram)(program);
            told(program, LINKED, gl.glGetProgramiv, gl.glGetProgramInfoLog)?;
            Ok(program)
        }
    }
}

type Asks = unsafe extern "system" fn(u32, u32, *mut i32);
type Tells = unsafe extern "system" fn(u32, i32, *mut i32, *mut c_char);

/// What the driver says about a shader or a program that did not work.
///
/// # Safety
/// The two are the functions of a context that is current, for a shader or for a program.
unsafe fn told(own: u32, what: u32, asks: Asks, tells: Tells) -> Result<(), String> {
    let (mut good, mut length, mut text) = (0, 0, vec![0_u8; LONGEST_TOLD]);
    // SAFETY: the caller holds what is asked for above; the text has room for LONGEST_TOLD bytes, and
    // each of the others for the one number that is written.
    unsafe {
        asks(own, what, &mut good);
        if good != 0 {
            return Ok(());
        }
        tells(own, LONGEST_TOLD as i32, &mut length, text.as_mut_ptr().cast());
    }
    text.truncate(length.max(0) as usize);
    Err(format!("a shader does not work: {}", String::from_utf8_lossy(&text)))
}

impl Drop for Card {
    fn drop(&mut self) {
        // SAFETY: the context and the device are its own, and nobody has them after it.
        unsafe {
            wglMakeCurrent(null_mut(), null_mut());
            wglDeleteContext(self.context);
            if !self.device.is_null() {
                ReleaseDC(self.place.pointer(), self.device);
            }
        }
    }
}

/// A Card on its way from the thread that made it to another one: it is current in none.
pub struct Resting(Card);

// SAFETY: its functions are the driver's, which is asked by the thread that has the context. The device was given back.
unsafe impl Send for Resting {}

impl Card {
    pub fn rests(mut self) -> Resting {
        // SAFETY: the device is that of `new` or `comes`, and it is forgotten when it was given back.
        unsafe {
            wglMakeCurrent(null_mut(), null_mut());
            // Windows wants it back from the thread that took it.
            ReleaseDC(self.place.pointer(), std::mem::replace(&mut self.device, null_mut()));
        }
        Resting(self)
    }
}

impl Resting {
    /// This thread has it from now on; the one it had before must be gone.
    pub fn comes(mut self) -> Result<Card, String> {
        // SAFETY: the context is current in no other thread, for that is what a `Resting` is.
        unsafe {
            self.0.device = GetDC(self.0.place.pointer());
            if wglMakeCurrent(self.0.device, self.0.context) == 0 {
                return Err("the OpenGL context does not go to another thread".into());
            }
        }
        Ok(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::too_old;

    #[test]
    fn an_old_driver_is_named() {
        let old = too_old("1.1.0", "GDI Generic").unwrap();
        assert!(old.ends_with("driver (GDI Generic) offers 1.1"));
        assert_eq!(too_old("4.6.0 NVIDIA 591.44", ""), None);
        assert_eq!(too_old("", ""), None);
    }
}
