//! One explicit Help request, called on a worker thread. No browser, download or credentials.
use std::ffi::c_void;
use std::io;
use std::ptr::{null, null_mut};

const LATEST: &str = "/Gosolceser1/anno-asset-browser/releases/latest";
const TAG: &str = "https://github.com/Gosolceser1/anno-asset-browser/releases/tag/v";

fn release(status: u32, location: &str) -> Result<String, String> {
    if status != 302 {
        return Err(format!("GitHub returned HTTP {status} instead of a release redirect."));
    }
    let version = location.strip_prefix(TAG).ok_or("Unexpected GitHub release address.")?;
    let mut parts = version.split('.');
    for _ in 0..3 {
        let n = parts.next().ok_or("Incomplete release version.")?;
        if !n.bytes().all(|b| b.is_ascii_digit())
            || (n.len() > 1 && n.starts_with('0'))
            || n.parse::<u32>().is_err()
        {
            return Err("Invalid release version.".into());
        }
    }
    if parts.next().is_some() {
        return Err("Unexpected release version suffix.".into());
    }
    Ok(version.to_owned())
}

type Raw = *mut c_void;
#[link(name = "winhttp")]
unsafe extern "system" {
    fn WinHttpOpen(
        agent: *const u16,
        access: u32,
        proxy: *const u16,
        bypass: *const u16,
        flags: u32,
    ) -> Raw;
    fn WinHttpSetTimeouts(h: Raw, resolve: i32, connect: i32, send: i32, receive: i32) -> i32;
    fn WinHttpConnect(h: Raw, host: *const u16, port: u16, reserved: u32) -> Raw;
    fn WinHttpOpenRequest(
        h: Raw,
        verb: *const u16,
        path: *const u16,
        version: *const u16,
        referer: *const u16,
        accept: *const *const u16,
        flags: u32,
    ) -> Raw;
    fn WinHttpSetOption(h: Raw, opt: u32, data: Raw, size: u32) -> i32;
    fn WinHttpSendRequest(
        h: Raw,
        headers: *const u16,
        count: u32,
        data: Raw,
        bytes: u32,
        total: u32,
        ctx: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(h: Raw, reserved: Raw) -> i32;
    fn WinHttpQueryHeaders(
        h: Raw,
        query: u32,
        name: *const u16,
        data: Raw,
        size: *mut u32,
        index: *mut u32,
    ) -> i32;
    fn WinHttpCloseHandle(h: Raw) -> i32;
}

struct Handle(Raw);
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: each non-null WinHTTP handle has one owner and children drop first.
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn checked(ok: bool, what: &str) -> Result<(), String> {
    if ok {
        Ok(())
    } else {
        let error = io::Error::last_os_error();
        Err(format!("Could not {what} ({error})."))
    }
}
fn handle(raw: Raw, what: &str) -> Result<Handle, String> {
    checked(!raw.is_null(), what)?;
    Ok(Handle(raw))
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Ask the public project for its latest stable release. Never follow the returned URL.
pub(crate) fn latest_version() -> Result<String, String> {
    // Windows SDK winhttp.h. No proxy discovery, cached cookies, credentials or redirects.
    const DIRECT: u32 = 1;
    const SECURE: u32 = 0x0080_0000;
    const DISABLE_FEATURE: u32 = 63;
    const STATUS_NUMBER: u32 = 19 | 0x2000_0000;
    const LOCATION: u32 = 33;
    const HEADER_NOT_FOUND: i32 = 12150;
    let mut disabled: u32 = 1 | 2 | 4; // cookies, redirects, authentication
    let mut status = 0u32;
    let mut size = size_of::<u32>() as u32;
    let mut buf = [0u16; 512];
    let mut bytes = size_of_val(&buf) as u32;
    let mut index = 0;
    // SAFETY: synchronous calls on this thread. Each handle is checked before use and
    // owned until its dependents drop. UTF-16 arguments are terminated and live through
    // each call. Optional null pointers have no payload. Output sizes are in bytes and
    // refer to writable aligned locals. No pointer is retained for async use.
    unsafe {
        let session = handle(
            WinHttpOpen(wide("AnnoAssetBrowser").as_ptr(), DIRECT, null(), null(), 0),
            "start WinHTTP",
        )?;
        checked(
            WinHttpSetTimeouts(session.0, 5000, 5000, 5000, 8000) != 0,
            "set network timeouts",
        )?;
        let server = handle(
            WinHttpConnect(session.0, wide("github.com").as_ptr(), 443, 0),
            "connect to GitHub",
        )?;
        let req = handle(
            WinHttpOpenRequest(
                server.0,
                wide("GET").as_ptr(),
                wide(LATEST).as_ptr(),
                null(),
                null(),
                null(),
                SECURE,
            ),
            "open HTTPS request",
        )?;
        checked(
            WinHttpSetOption(req.0, DISABLE_FEATURE, (&raw mut disabled).cast(), size) != 0,
            "disable redirects and authentication",
        )?;
        checked(
            WinHttpSendRequest(req.0, null(), 0, null_mut(), 0, 0, 0) != 0,
            "send update request",
        )?;
        checked(WinHttpReceiveResponse(req.0, null_mut()) != 0, "receive GitHub response")?;
        checked(
            WinHttpQueryHeaders(
                req.0,
                STATUS_NUMBER,
                null(),
                (&raw mut status).cast(),
                &mut size,
                null_mut(),
            ) != 0,
            "read GitHub status",
        )?;
        if status != 302 {
            return release(status, "");
        }
        checked(
            WinHttpQueryHeaders(
                req.0,
                LOCATION,
                null(),
                buf.as_mut_ptr().cast(),
                &mut bytes,
                &mut index,
            ) != 0,
            "read release address",
        )?;
        let mut unused = 0;
        if WinHttpQueryHeaders(req.0, LOCATION, null(), null_mut(), &mut unused, &mut index) != 0
            || io::Error::last_os_error().raw_os_error() != Some(HEADER_NOT_FOUND)
        {
            return Err("Ambiguous release redirect.".into());
        }
    }
    if !bytes.is_multiple_of(2) {
        return Err("Invalid release address length.".into());
    }
    let units = buf.get(..bytes as usize / 2).ok_or("Release address too long.")?;
    let address = String::from_utf16(units).map_err(|_| "Invalid release address.")?;
    release(status, &address)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_only() {
        assert_eq!(release(302, &format!("{TAG}0.10.21")).unwrap(), "0.10.21");
        for bad in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1..3",
            "1.02.3",
            "1.+2.3",
            "1.2.3-beta",
            "1.2.3?x",
            "1.2.3#x",
            "1.2.3/",
            " 1.2.3",
            "1.2.3\n",
            "1.2.3\0",
            "１.2.3",
            "4294967296.0.0",
        ] {
            assert!(release(302, &format!("{TAG}{bad}")).is_err(), "{bad:?}");
        }
    }
    #[test]
    fn rejects_other_redirects() {
        let good = format!("{TAG}1.2.3");
        for status in [200, 301, 307, 308, 403, 404, 500] {
            assert!(release(status, &good).is_err())
        }
        for address in [
            good.replace("https:", "http:"),
            good.replace("github.com", "github.com.invalid"),
            good.replace("github.com", "github.com@evil.invalid"),
            good.replace("Gosolceser1", "Other"),
            good.replace("anno-asset-browser", "different"),
            good.replace("/tag/v", "/tag/"),
            good.replace("https://github.com", ""),
        ] {
            assert!(release(302, &address).is_err());
        }
    }
    #[test]
    #[ignore = "explicit live GitHub HTTPS request"]
    fn live_release() {
        println!("Latest stable {}", latest_version().unwrap());
    }
}
