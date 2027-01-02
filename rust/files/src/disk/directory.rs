//! PKWARE APPNOTE §§4.3.12–16, 4.5.3. Only ordinary, single-disk directories.
//! Read fixed headers and skip the ZIP64 extensible data by its declared length.
use super::{FILE, LINE, long, read_at, short};
use std::fs::File;
use std::io::Read;

const BAD: &str = "damaged .zip directory";
const SPLIT: &str = "multi-disk .zip archives are not supported";
const BAD64: &str = "damaged ZIP64 directory";
const EXTRA: &str = "missing or damaged ZIP64 member field";

fn wide(bytes: &[u8], at: usize) -> u64 {
    u64::from(long(bytes, at)) | (u64::from(long(bytes, at + 4)) << 32)
}

/// Entry count, directory length and absolute offset. A ZIP64 end may also be
/// present without saturation. Ordinary fields must agree in that case too.
pub(super) fn locate(file: &mut File, end: u64, old: &[u8]) -> Result<(u64, u64, u64), String> {
    let small = [4, 6, 8, 10].map(|i| short(old, i));
    let large = [12, 16].map(|i| long(old, i));
    // A classic directory can end in a file comment that looks like a locator.
    let classic_end = u64::from(large[0]) + u64::from(large[1]);
    let locator =
        if end >= 20 && classic_end != end { read_at(file, end - 20, 20)? } else { Vec::new() };
    let (limit, many, length, at) = if locator.starts_with(b"PK\x06\x07") {
        if long(&locator, 4) != 0 || long(&locator, 16) != 1 {
            return Err(SPLIT.into());
        }
        let start = wide(&locator, 8);
        let span = (end - 20).checked_sub(start).filter(|n| *n >= 56).ok_or(BAD64)?;
        let info = read_at(file, start, 56)?;
        if !info.starts_with(b"PK\x06\x06") || wide(&info, 4) != span - 12 {
            return Err(BAD64.into());
        }
        let many = wide(&info, 32);
        if long(&info, 16) != 0 || long(&info, 20) != 0 || wide(&info, 24) != many {
            return Err(SPLIT.into());
        }
        let length = wide(&info, 40);
        let at = wide(&info, 48);
        for (old, actual) in small.into_iter().zip([0, 0, many, many]) {
            if old != u16::MAX && u64::from(old) != actual {
                return Err(BAD64.into());
            }
        }
        for (old, actual) in large.into_iter().zip([length, at]) {
            if old != u32::MAX && u64::from(old) != actual {
                return Err(BAD64.into());
            }
        }
        (start, many, length, at)
    } else {
        if small[0] != 0 || small[1] != 0 || small[2] != small[3] {
            return Err(SPLIT.into());
        }
        // Exactly 65535 files is also a possible classic count. The list must
        // contain exactly that many entries and end at its declared boundary.
        if large.contains(&u32::MAX) {
            return Err(BAD64.into());
        }
        (end, small[3].into(), large[0].into(), large[1].into())
    };
    if at.checked_add(length) != Some(limit) || many > length / LINE.1 as u64 {
        return Err(BAD.into());
    }
    Ok((many, length, at))
}

/// The only optional trailer inside the central directory is its digital signature.
pub(super) fn finish(mut list: impl Read) -> Result<(), String> {
    let mut trailer = Vec::new();
    list.by_ref().take(7 + u16::MAX as u64).read_to_end(&mut trailer).map_err(|_| BAD)?;
    if trailer.is_empty()
        || (trailer.len() >= 6
            && trailer.starts_with(b"PK\x05\x05")
            && trailer.len() == 6 + usize::from(short(&trailer, 4)))
    {
        Ok(())
    } else {
        Err(BAD.into())
    }
}

pub(super) struct Entry {
    pub at: u64,
    pub size: u64,
    pub stored: u64,
}

fn extended(mut extra: &[u8]) -> Result<&[u8], String> {
    let mut found = None;
    while !extra.is_empty() {
        let head = extra.get(..4).ok_or(EXTRA)?;
        let end = 4 + usize::from(short(head, 2));
        let value = extra.get(4..end).ok_or(EXTRA)?;
        if short(head, 0) == 1 && found.replace(value).is_some() {
            return Err(EXTRA.into());
        }
        extra = &extra[end..];
    }
    found.ok_or_else(|| EXTRA.into())
}

pub(super) fn entry(line: &[u8], extra: &[u8], limit: u64) -> Result<Entry, String> {
    let fields = [24, 20, 42].map(|i| long(line, i));
    let disk = short(line, 34);
    let mut resolved = fields.map(u64::from);
    if fields.contains(&u32::MAX) || disk == u16::MAX {
        let mut data = extended(extra)?;
        for (old, value) in fields.into_iter().zip(&mut resolved) {
            if old == u32::MAX {
                *value = wide(data.get(..8).ok_or(EXTRA)?, 0);
                data = &data[8..];
            }
        }
        if disk == u16::MAX {
            if long(data.get(..4).ok_or(EXTRA)?, 0) != 0 {
                return Err(SPLIT.into());
            }
            data = &data[4..];
        }
        if !data.is_empty() {
            return Err(EXTRA.into());
        }
    }
    if disk != 0 && disk != u16::MAX {
        return Err(SPLIT.into());
    }
    let [size, stored, at] = resolved;
    if at > limit || limit - at < FILE.1 as u64 || stored > limit - at - FILE.1 as u64 {
        return Err(BAD.into());
    }
    Ok(Entry { at, stored, size })
}
