//! What Windows keeps in its registry: texts, and the names of keys. Only read.
use std::ffi::c_void;

type Pointer = *mut c_void;

pub const CURRENT_USER: isize = 0x8000_0001_u32 as i32 as isize;
pub const LOCAL_MACHINE: isize = 0x8000_0002_u32 as i32 as isize;
const TEXT_ONLY: u32 = 0x2; // RRF_RT_REG_SZ
const MAY_READ: u32 = 0x2_0019; // KEY_READ

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegGetValueW(
        hive: Pointer,
        key: *const u16,
        value: *const u16,
        how: u32,
        kind: *mut u32,
        into: *mut c_void,
        size: *mut u32,
    ) -> i32;
    fn RegOpenKeyExW(
        hive: Pointer,
        key: *const u16,
        none: u32,
        how: u32,
        found: *mut Pointer,
    ) -> i32;
    fn RegEnumKeyExW(
        key: Pointer,
        number: u32,
        name: *mut u16,
        length: *mut u32,
        none: *mut u32,
        class: *mut u16,
        class_length: *mut u32,
        written: *mut u64,
    ) -> i32;
    fn RegCloseKey(key: Pointer) -> i32;
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// A text of the registry (*hive*: one of the two above); None: it is not there.
pub fn registry_text(hive: isize, key: &str, value: &str) -> Option<String> {
    let (key, value, mut text) = (wide(key), wide(value), [0_u16; 1024]);
    let mut size = size_of_val(&text) as u32;
    // SAFETY: the texts end with a 0, and the call writes at most `size` bytes, which is what the
    // list has.
    let failed = unsafe {
        let into = text.as_mut_ptr().cast();
        let (key, value) = (key.as_ptr(), value.as_ptr());
        RegGetValueW(hive as Pointer, key, value, TEXT_ONLY, std::ptr::null_mut(), into, &mut size)
    };
    let long = (size as usize / 2).saturating_sub(1); // without the 0 at its end
    (failed == 0 && long > 0).then(|| String::from_utf16_lossy(&text[..long]))
}

/// The names of the keys in *key*.
pub fn registry_names(hive: isize, key: &str) -> Vec<String> {
    let (key, mut own, mut found) = (wide(key), std::ptr::null_mut(), Vec::new());
    // SAFETY: the key ends with a 0; it is open until RegCloseKey. The call writes at most `length`
    // letters and then says how many, the 0 not with them; null: what is not asked for.
    unsafe {
        if RegOpenKeyExW(hive as Pointer, key.as_ptr(), 0, MAY_READ, &mut own) != 0 {
            return found;
        }
        loop {
            let (mut name, mut length) = ([0_u16; 256], 256);
            let into = name.as_mut_ptr();
            let number = found.len() as u32;
            let (none, class) = (std::ptr::null_mut(), std::ptr::null_mut());
            let (long, written) = (std::ptr::null_mut(), std::ptr::null_mut());
            if RegEnumKeyExW(own, number, into, &mut length, none, class, long, written) != 0 {
                break;
            }
            found.push(String::from_utf16_lossy(&name[..length as usize]));
        }
        RegCloseKey(own);
    }
    found
}
