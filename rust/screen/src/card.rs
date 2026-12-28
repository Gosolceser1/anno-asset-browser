//! How hot and full the graphics card is and what it draws, from NVIDIA's own library that comes
//! with its driver (nvml.dll). Of another maker's card nothing is known here.

use std::ffi::{CStr, c_char, c_void};

type Pointer = *mut c_void;
type ForCard<T> = unsafe extern "C" fn(Pointer, *mut T) -> u32;

const CORE: u32 = 0; // NVML_TEMPERATURE_GPU
const GB: f64 = (1u64 << 30) as f64;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryExA(name: *const c_char, file: Pointer, flags: u32) -> Pointer;
    fn GetProcAddress(library: Pointer, name: *const c_char) -> Pointer;
}
const FROM_WINDOWS: u32 = 0x800; // LOAD_LIBRARY_SEARCH_SYSTEM32

#[repr(C)]
#[derive(Default)]
struct Memory {
    total: u64,
    free: u64,
    used: u64,
}

/// The first card.
pub struct Card {
    card: Pointer,
    heat: unsafe extern "C" fn(Pointer, u32, *mut u32) -> u32,
    power: ForCard<u32>,
    memory: ForCard<Memory>,
}

fn found<T: Copy>(library: Pointer, name: &CStr) -> Option<T> {
    // SAFETY: the library stays loaded; T is the kind of that function in nvml.h.
    unsafe {
        let at = GetProcAddress(library, name.as_ptr());
        (!at.is_null()).then(|| std::mem::transmute_copy(&at))
    }
}

impl Card {
    pub fn first() -> Option<Card> {
        // SAFETY: only from the folder of Windows; every function is looked for before its use.
        unsafe {
            let library = LoadLibraryExA(c"nvml.dll".as_ptr(), std::ptr::null_mut(), FROM_WINDOWS);
            if library.is_null() {
                return None;
            }
            let begin: unsafe extern "C" fn() -> u32 = found(library, c"nvmlInit_v2")?;
            let handle: unsafe extern "C" fn(u32, *mut Pointer) -> u32 =
                found(library, c"nvmlDeviceGetHandleByIndex_v2")?;
            let mut card = std::ptr::null_mut();
            if begin() != 0 || handle(0, &mut card) != 0 {
                return None;
            }
            Some(Card {
                card,
                heat: found(library, c"nvmlDeviceGetTemperature")?,
                power: found(library, c"nvmlDeviceGetPowerUsage")?,
                memory: found(library, c"nvmlDeviceGetMemoryInfo")?,
            })
        }
    }

    /// `61 C, 312 W, 12.4 of 22 GB`; what the card does not tell is left out.
    pub fn told(&self) -> String {
        let (mut heat, mut power, mut memory) = (0, 0, Memory::default());
        let mut words = Vec::new();
        // SAFETY: the card is the one that the library gave; the answers outlive the calls.
        unsafe {
            if (self.heat)(self.card, CORE, &mut heat) == 0 {
                words.push(format!("{heat} C"));
            }
            if (self.power)(self.card, &mut power) == 0 {
                words.push(format!("{:.0} W", f64::from(power) / 1e3));
            }
            if (self.memory)(self.card, &mut memory) == 0 {
                let (used, total) = (memory.used as f64 / GB, memory.total as f64 / GB);
                words.push(format!("{used:.1} of {total:.0} GB"));
            }
        }
        words.join(", ")
    }
}
