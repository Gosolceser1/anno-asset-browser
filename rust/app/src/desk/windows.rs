//! Which Windows this is, for the report for a bug.
use std::mem::{size_of, zeroed};

/// RTL_OSVERSIONINFOW
#[repr(C)]
struct Info {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    pack: [u16; 128],
}

#[link(name = "ntdll", kind = "raw-dylib")]
unsafe extern "system" {
    // GetVersionEx tells an old version to a program without a manifest; this one does not.
    fn RtlGetVersion(info: *mut Info) -> i32;
}

/// Windows 11 calls itself 10.0 too: Microsoft tells it by the build.
const FIRST_OF_11: u32 = 22000;

fn named([major, minor, build]: [u32; 3]) -> String {
    let name = if major == 10 && build >= FIRST_OF_11 { 11 } else { major };
    format!("Windows {name} ({major}.{minor}.{build})")
}

/// "Windows 11 (10.0.26300)"
pub fn version() -> String {
    // SAFETY: it is made of numbers only, and 0 is one of each.
    let mut own = Info { size: size_of::<Info>() as u32, ..unsafe { zeroed() } };
    // SAFETY: the call writes one OSVERSIONINFOW, whose size stands in it.
    match unsafe { RtlGetVersion(&mut own) } {
        0 => named([own.major, own.minor, own.build]),
        code => format!("Windows does not tell its version ({code:#x})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_tells_its_version() {
        assert_eq!(named([10, 0, 26300]), "Windows 11 (10.0.26300)");
        assert_eq!(named([10, 0, 19045]), "Windows 10 (10.0.19045)");
        assert!(version().starts_with("Windows 1"), "{}", version());
    }
}
