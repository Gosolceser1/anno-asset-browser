//! The windows of Windows in which the user chooses a folder or names a file.
//!
//! They are objects of COM: a table of functions, of which these are the numbers that the
//! documentation of IFileDialog and IShellItem gives.
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use crate::system::{Pointer, wide};
use crate::tour;

#[repr(C)]
pub struct Id(pub u32, pub u16, pub u16, pub [u8; 8]);

const OPENS: Id = Id(0xDC1C_5A9C, 0xE88A, 0x4DDE, [0xA5, 0xA1, 0x60, 0xF8, 0x2A, 0x20, 0xAE, 0xF7]);
const SAVES: Id = Id(0xC0B4_E2F3, 0xBA21, 0x4773, [0x8D, 0xBA, 0x33, 0x5E, 0xC9, 0x46, 0xEB, 0x8B]);
const DIALOG: Id =
    Id(0x42F8_5136, 0xDB7E, 0x439C, [0x85, 0xF1, 0xE4, 0x07, 0x5D, 0x13, 0x5F, 0xC8]);
const ITEM: Id = Id(0x4382_6D1E, 0xE718, 0x42EE, [0xBC, 0x55, 0xA1, 0xE2, 0x61, 0xC3, 0x7B, 0xFE]);

const RELEASE: usize = 2;
const SHOW: usize = 3;
const SET_TYPES: usize = 4;
const SET_OPTIONS: usize = 9;
const GET_OPTIONS: usize = 10;
/// Where it begins when Windows remembers no folder of an earlier time.
const SET_DEFAULT_FOLDER: usize = 11;
const SET_FOLDER: usize = 12;
const SET_NAME: usize = 15;
const SET_TITLE: usize = 17;
const GET_RESULT: usize = 20;
const SET_ENDING: usize = 22;
const PATH_OF_ITEM: usize = 5;
const FOLDERS_ON_DISK: u32 = 0x20 | 0x40; // FOS_PICKFOLDERS, FOS_FORCEFILESYSTEM
const PATH_ON_DISK: u32 = 0x8005_8000; // SIGDN_FILESYSPATH

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(none: *const c_void, how: u32) -> i32;
    fn CoUninitialize();
    fn CoCreateInstance(
        class: *const Id,
        outer: *const c_void,
        how: u32,
        of: *const Id,
        own: *mut Pointer,
    ) -> i32;
    fn CoTaskMemFree(own: *mut c_void);
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHCreateItemFromParsingName(
        path: *const u16,
        none: *const c_void,
        of: *const Id,
        own: *mut Pointer,
    ) -> i32;
}

/// An object of COM; it is given back when it goes. Its address is never null, and it is the only
/// one here that gives it back.
pub struct Own(pub Pointer);

/// Calls the function with that number. It is unsafe: *$own* must have such a function, with words of
/// just these types, and the addresses among them must live through the call. An object of COM
/// begins with the address of the table of its functions.
///
/// The function with that number, whose words are of these types after the object itself.
macro_rules! call {
    ($own:expr, $number:expr, $($word:expr => $kind:ty),*) => {{
        let table = *$own.0.cast::<*const usize>();
        let function: unsafe extern "system" fn(Pointer, $($kind),*) -> i32 =
            std::mem::transmute(*table.add($number));
        function($own.0, $($word),*)
    }};
}

pub(crate) use call;

impl Drop for Own {
    fn drop(&mut self) {
        // SAFETY: every object of COM has this function, and `Own` calls it once.
        unsafe { call!(self, RELEASE,) };
    }
}

/// How COM is begun for this thread, and ended.
pub struct Begun(bool);

impl Begun {
    pub fn new() -> Self {
        // SAFETY: null is asked for there. `drop` ends it again on the same thread when it worked.
        Self(unsafe { CoInitializeEx(null(), 0x2) } >= 0) // COINIT_APARTMENTTHREADED
    }
}

impl Drop for Begun {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: it was begun by this thread, and this is its one end.
            unsafe { CoUninitialize() };
        }
    }
}

/// A new object of that class, by the table of functions *of*.
pub fn made(class: &Id, of: &Id) -> Option<Own> {
    let mut own = null_mut();
    // SAFETY: both names are of this program for good, null: it is part of no other, and the call
    // writes one address.
    let is_made = unsafe { CoCreateInstance(class, null(), 1, of, &mut own) } >= 0;
    is_made.then_some(Own(own))
}

fn dialog(class: &Id, title: &str, folder: &Path) -> Option<Own> {
    dialog_from(class, title, folder, SET_FOLDER)
}

/// *how*: `SET_FOLDER` begins in the *folder*, `SET_DEFAULT_FOLDER` where the user was the last time.
fn dialog_from(class: &Id, title: &str, folder: &Path, how: usize) -> Option<Own> {
    let own = made(class, &DIALOG)?;
    // SAFETY: IFileDialog has these functions. The texts end with a 0 and live through the calls,
    // which copy them; the folder is an IShellItem.
    unsafe {
        call!(own, SET_TITLE, wide(title).as_ptr() => *const u16);
        // The nearest folder that is there; none of them: that of the last time.
        if let Some(folder) = folder.ancestors().find(|own| own.is_dir()) {
            let (path, mut item) = (wide(&folder.display().to_string()), null_mut());
            if SHCreateItemFromParsingName(path.as_ptr(), null(), &ITEM, &mut item) >= 0 {
                let item = Own(item);
                call!(own, how, item.0 => Pointer);
            }
        }
        Some(own)
    }
}

/// Show it and wait; None: the user went back.
fn taken(own: &Own, owner: Pointer) -> Option<PathBuf> {
    // SAFETY: IFileDialog and IShellItem have these functions. A path that was given ends with a 0
    // and is ours until CoTaskMemFree.
    unsafe {
        let (mut item, mut path) = (null_mut(), null_mut());
        if call!(own, SHOW, owner => Pointer) < 0
            || call!(own, GET_RESULT, &mut item => *mut Pointer) < 0
        {
            return None;
        }
        let item = Own(item);
        if call!(item, PATH_OF_ITEM, PATH_ON_DISK => u32, &mut path => *mut *mut u16) < 0 {
            return None;
        }
        let long = (0..).take_while(|&at| *path.add(at) != 0).count();
        let found = String::from_utf16_lossy(std::slice::from_raw_parts(path, long));
        CoTaskMemFree(path.cast());
        Some(found.into())
    }
}

/// A folder that the user chooses, beginning at *from*.
pub fn folder(owner: Pointer, title: &str, from: &Path) -> Option<PathBuf> {
    if let Some(own) = tour::chooses_file(title, from) {
        return own;
    }
    let _begun = Begun::new();
    let own = dialog(&OPENS, title, from)?;
    // SAFETY: IFileDialog has these functions: the one writes a number, the other reads one.
    unsafe {
        let mut how = 0_u32;
        call!(own, GET_OPTIONS, &mut how => *mut u32);
        call!(own, SET_OPTIONS, how | FOLDERS_ON_DISK => u32);
    }
    taken(&own, owner)
}

/// Offer files with that *ending* (or several, "sha1;*.txt"), which are called *kind*, or all.
fn offers(own: &Own, kind: &str, ending: &str) {
    let (kind, only, ending) = (wide(kind), wide(&format!("*.{ending}")), ending.split(';').next());
    let ending = wide(ending.unwrap_or_default());
    let (all, every) = (wide("All files"), wide("*"));
    let kinds = [[kind.as_ptr(), only.as_ptr()], [all.as_ptr(), every.as_ptr()]];
    // SAFETY: IFileDialog has these functions. The two pairs of addresses are of texts that end
    // with a 0; the dialog copies them.
    unsafe {
        call!(own, SET_TYPES, 2 => u32, kinds.as_ptr().cast() => *const *const u16);
        call!(own, SET_ENDING, ending.as_ptr() => *const u16);
    }
}

/// A file that the user opens, beginning in the folder *from*.
pub fn open(owner: Pointer, title: &str, from: &Path, kind: &str, ending: &str) -> Option<PathBuf> {
    if let Some(own) = tour::chooses_file(title, from) {
        return own;
    }
    let _begun = Begun::new();
    let own = dialog(&OPENS, title, from)?;
    offers(&own, kind, ending);
    taken(&own, owner)
}

/// A file that the user opens, beginning in the folder *from*. *kinds*: what is offered, each with
/// its name and its pattern ("blender.exe", "*.exe"), the first one first.
pub fn open_among(
    owner: Pointer,
    title: &str,
    from: &Path,
    kinds: &[(&str, &str)],
) -> Option<PathBuf> {
    if let Some(own) = tour::chooses_file(title, from) {
        return own;
    }
    let _begun = Begun::new();
    let own = dialog(&OPENS, title, from)?;
    let texts: Vec<[Vec<u16>; 2]> = kinds.iter().map(|own| [wide(own.0), wide(own.1)]).collect();
    let all: Vec<[*const u16; 2]> =
        texts.iter().map(|own| [own[0].as_ptr(), own[1].as_ptr()]).collect();
    // SAFETY: IFileDialog has this function. As many pairs of addresses as it is told are there, of
    // texts that end with a 0; the dialog copies them.
    unsafe {
        call!(own, SET_TYPES, all.len() as u32 => u32, all.as_ptr().cast() => *const *const u16);
    }
    taken(&own, owner)
}

/// Where to save a file with that *ending*, which is called *kind*; *proposed* is its place.
/// Windows itself asks before a file is replaced.
pub fn save(
    owner: Pointer,
    title: &str,
    proposed: &Path,
    kind: &str,
    ending: &str,
) -> Option<PathBuf> {
    save_from(owner, title, proposed, (kind, ending), SET_FOLDER)
}

/// The same, but it begins in the folder that Windows remembers from the last time, as the dialogs
/// of the Python window do; the place of *proposed* only when it remembers none.
pub fn save_where_last(
    owner: Pointer,
    title: &str,
    proposed: &Path,
    kind: &str,
    ending: &str,
) -> Option<PathBuf> {
    save_from(owner, title, proposed, (kind, ending), SET_DEFAULT_FOLDER)
}

fn save_from(
    owner: Pointer,
    title: &str,
    proposed: &Path,
    (kind, ending): (&str, &str),
    how: usize,
) -> Option<PathBuf> {
    if let Some(own) = tour::chooses_file(title, proposed) {
        return own;
    }
    let _begun = Begun::new();
    let own = dialog_from(&SAVES, title, proposed.parent()?, how)?;
    let name = wide(&proposed.file_name()?.to_string_lossy());
    offers(&own, kind, ending);
    // SAFETY: IFileDialog has this function. The name ends with a 0, and the dialog copies it.
    unsafe {
        call!(own, SET_NAME, name.as_ptr() => *const u16);
    }
    taken(&own, owner)
}
