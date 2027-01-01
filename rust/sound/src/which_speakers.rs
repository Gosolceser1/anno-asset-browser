//! Which speakers the user has set up in Windows, asked of its core audio (mmdeviceapi.h, audioclient.h): the format in
//! which it mixes for the output that is its default. waveOut itself does not tell them.
use std::ffi::c_void;

/// Something of Windows that is used through a table of its functions.
type Thing = *mut c_void;

/// The name of a thing, as Windows has it in memory (GUID).
#[repr(C)]
struct Id(u32, u16, u16, [u8; 8]);

/// From its two halves as they are written.
const fn id(first: u64, second: u64) -> Id {
    Id((first >> 32) as u32, (first >> 16) as u16, first as u16, second.to_be_bytes())
}

/// MMDeviceEnumerator, IMMDeviceEnumerator and IAudioClient.
const DEVICES: Id = id(0xbcde_0395_e52f_467c, 0x8e3d_c457_9291_692e);
const LISTS_DEVICES: Id = id(0xa956_64d2_9614_4f35, 0xa746_de8d_b636_17e6);
const CLIENT: Id = id(0x1cb9_ad4c_dbfa_4c32, 0xb178_c2f5_68a7_03b2);
/// Any process that can have it, threads as they like, what is played, and for everything but calls.
const ALL: u32 = 0x17;
const FREE: u32 = 0;
const PLAYS: u32 = 0;
const USUAL: u32 = 0;
/// A format with a mask.
const EXTENSIBLE: u16 = 0xfffe;

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: Thing, how: u32) -> i32;
    fn CoUninitialize();
    fn CoCreateInstance(
        class: *const Id,
        outer: Thing,
        from: u32,
        id: *const Id,
        own: *mut Thing,
    ) -> i32;
    fn CoTaskMemFree(own: Thing);
}

/// It is given back at its end.
struct Held(Thing);

impl Held {
    /// What a call gave that told *told*.
    fn of(told: i32, own: Thing) -> Option<Self> {
        // Made only where there is one: its end gives it back.
        (told >= 0 && !own.is_null()).then(|| Self(own))
    }

    /// The function *number* of its table.
    ///
    /// # Safety
    /// `F` is the type of that function, as the header of Windows has it.
    unsafe fn call<F: Copy>(&self, number: usize) -> F {
        const { assert!(size_of::<F>() == size_of::<Thing>()) };
        // SAFETY: a thing of Windows begins with the address of its table, and that lives as long as the thing. The
        // caller says that the entry is an `F`, which is as large as an address.
        unsafe { (*self.0.cast::<*const Thing>()).add(number).cast::<F>().read() }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        // SAFETY: Release is the third function of every thing, and this one is not used after it.
        unsafe { self.call::<unsafe extern "system" fn(Thing) -> u32>(2)(self.0) };
    }
}

/// Windows' library of things for this thread.
struct Ready(bool);

impl Drop for Ready {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: it belongs to the call that began it, on the same thread.
            unsafe { CoUninitialize() };
        }
    }
}

/// A bit for each speaker; None: Windows does not tell.
pub fn mask() -> Option<u32> {
    type Default = unsafe extern "system" fn(Thing, u32, u32, *mut Thing) -> i32;
    type Activate = unsafe extern "system" fn(Thing, *const Id, u32, Thing, *mut Thing) -> i32;
    type Format = unsafe extern "system" fn(Thing, *mut *mut u8) -> i32;
    // SAFETY: nothing is handed over. Where the thread had it in another way already, that one is used and stays.
    let _ready = Ready(unsafe { CoInitializeEx(std::ptr::null_mut(), FREE) } >= 0);
    let none = std::ptr::null_mut();
    let mut own = none;
    // SAFETY: the ids are constants and *own* is a value of this function.
    let told = unsafe { CoCreateInstance(&DEVICES, none, ALL, &LISTS_DEVICES, &raw mut own) };
    let all = Held::of(told, own)?;
    let mut own = none;
    // SAFETY: GetDefaultAudioEndpoint is the fifth function of IMMDeviceEnumerator.
    let told = unsafe { all.call::<Default>(4)(all.0, PLAYS, USUAL, &raw mut own) };
    let device = Held::of(told, own)?;
    let mut own = none;
    // SAFETY: Activate is the fourth function of IMMDevice, and a client needs no more to be said.
    let told = unsafe { device.call::<Activate>(3)(device.0, &CLIENT, ALL, none, &raw mut own) };
    let client = Held::of(told, own)?;
    let mut format = std::ptr::null_mut();
    // SAFETY: GetMixFormat is the ninth function of IAudioClient.
    let told = unsafe { client.call::<Format>(8)(client.0, &raw mut format) };
    if told < 0 || format.is_null() {
        return None;
    }
    // SAFETY: Windows gave a WAVEFORMATEX: the kind first, then how many channels. Only one of that kind is longer and has
    // the mask after 20 bytes. Nothing of it is used after it is given back.
    unsafe {
        let [kind, channels] = format.cast::<[u16; 2]>().read_unaligned();
        let mask = (kind == EXTENSIBLE).then(|| format.add(20).cast::<u32>().read_unaligned());
        CoTaskMemFree(format.cast());
        mask.filter(|own| own.count_ones() == u32::from(channels))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_was_not_given_is_not_given_back() {
        let none = std::ptr::null_mut();
        assert!(super::Held::of(0, none).is_none() && super::Held::of(-1, none).is_none());
    }

    /// Needs an output.
    #[test]
    #[ignore = "asks Windows for the speakers of this computer"]
    fn windows_tells_its_speakers() {
        let own = super::mask();
        println!("{own:x?} {:?}", own.and_then(crate::speakers::Speakers::of));
        assert!(own.is_some());
    }
}
