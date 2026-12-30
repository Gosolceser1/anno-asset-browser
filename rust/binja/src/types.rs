//! Structures: taken from a C header into the database, and who uses their fields.
use crate::code::owner;
use crate::core::*;
use crate::job::{Answer, Ask, number};
use crate::view::{Func, take, text};
use std::ffi::{CStr, CString, c_char};
use std::ptr::{null, null_mut};

/// # Safety
/// The parts of the *name* are null, or as many texts as it says.
unsafe fn words(name: &Name) -> String {
    if name.parts.is_null() {
        return String::new();
    }
    // SAFETY: Binary Ninja's names, and the ones made here, hold as many parts as they say.
    let parts = unsafe { std::slice::from_raw_parts(name.parts, name.count as usize) };
    parts
        .iter()
        // SAFETY: each part is a text that ends with a 0 and lives as long as the name.
        .map(|&part| unsafe { CStr::from_ptr(part) }.to_string_lossy())
        .collect::<Vec<_>>()
        .join("::")
}

/// # Safety
/// *from* is null, or holds *count* entries that are not freed while the answer is used.
unsafe fn list<'a>(from: *const Parsed, count: u64) -> &'a [Parsed] {
    // SAFETY: not null, its length was told with it, and it is not freed before the last use.
    if from.is_null() { &[] } else { unsafe { std::slice::from_raw_parts(from, count as usize) } }
}

/// # Safety
/// *kind* is a type of Binary Ninja's that was not freed yet.
unsafe fn told(kind: *mut Type) -> String {
    // SAFETY: the type is alive (freed after this at the earliest), and `take` gets a text that is
    // ours.
    unsafe { take(BNGetTypeString(kind, null_mut(), 0)) }
}

/// The address in the name of a function of the header, as in `at_141c59440`.
fn address(name: &str) -> Option<u64> {
    u64::from_str_radix(name.strip_prefix("at_")?, 16).ok()
}

pub fn types(ask: &Ask) -> Answer {
    let path = ask.first("FILE")?;
    if ask.apply && ask.exe.modified() {
        return Err("there are unsaved changes: another one may be at work. Save first".to_string());
    }
    let game = ask.exe.game().to_lowercase();
    // The structures of one game are not those of the other.
    if !path
        .to_lowercase()
        .replace('\\', "/")
        .rsplit('/')
        .next()
        .is_some_and(|name| name.starts_with(&game))
    {
        return Err(format!("{path}: the name of a header for this exe begins with {game}"));
    }
    let source = text(&std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?);
    let mut found = Found {
        types: null_mut(),
        variables: null_mut(),
        functions: null_mut(),
        type_count: 0,
        variable_count: 0,
        function_count: 0,
    };
    let (mut errors, mut again): (*mut c_char, Names) =
        (null_mut(), Names { names: null_mut(), count: 0 });
    // SAFETY: the view is alive as long as the job (`Exe::raw`); texts end with a 0 and outlive the
    // call.
    let read = unsafe {
        BNParseTypesString(
            ask.exe.raw,
            source.as_ptr(),
            null(),
            0,
            null(),
            0,
            &mut found,
            &mut errors,
            &mut again,
            true,
        )
    };
    // SAFETY: null, or a text that Binary Ninja made for us; it is not used again.
    let errors = unsafe { take(errors) };
    if !read {
        return Err(format!("{path}: {errors}"));
    }
    let mut lines = Vec::new();
    // SAFETY: the lists, their names and their types belong to `found`, which is freed only below.
    let structures = unsafe { list(found.types, found.type_count) };
    for one in structures {
        // SAFETY: the type belongs to `found`, which is freed only below.
        lines.push(format!("{}\t{:#x} bytes", unsafe { words(&one.name) }, unsafe {
            BNGetTypeWidth(one.kind)
        }));
    }
    let mut functions: Vec<(Func, *mut Type)> = Vec::new();
    // SAFETY: as above.
    for one in unsafe { list(found.functions, found.function_count) } {
        // SAFETY: as above.
        let name = unsafe { words(&one.name) };
        match address(&name).and_then(|at| ask.exe.starting(at)) {
            Some(function) => {
                lines.push(format!(
                    "{}\n    was {}\n    now {}",
                    function.label(),
                    function.declared(),
                    // SAFETY: as above.
                    unsafe { told(one.kind) }
                ));
                functions.push((function, one.kind));
            }
            None => lines.push(format!("{name}\tLEFT OUT: no function starts there")),
        }
    }
    let mut made = Ok(());
    if ask.apply {
        made = ask.exe.change(|| {
            for one in structures {
                // SAFETY: the view is alive as long as the job (`Exe::raw`); the name and the type
                // belong to `found`, which is freed only below.
                unsafe { BNDefineUserAnalysisType(ask.exe.raw, &one.name, one.kind) };
            }
            for (function, kind) in &functions {
                // SAFETY: `functions` owns the function; the type belongs to `found`, which is
                // freed only below.
                unsafe { BNSetFunctionUserType(function.raw, *kind) };
            }
            Ok(())
        });
        // SAFETY: the view is alive as long as the job (`Exe::raw`).
        unsafe { BNUpdateAnalysisAndWait(ask.exe.raw) };
    }
    // SAFETY: ours to free, and only here: `structures` and `functions` are not used again.
    unsafe { BNFreeTypeParserResult(&mut found) };
    made?;
    lines.insert(0, if ask.apply { "set, not saved yet" } else { "would set" }.to_string());
    Ok(lines.join("\n"))
}

pub fn typed(ask: &Ask) -> Answer {
    let name = ask.first("STRUCTURE")?;
    let parts: Vec<CString> = name.split("::").map(text).collect();
    let pointers: Vec<*const c_char> = parts.iter().map(|part| part.as_ptr()).collect();
    let own = Name { parts: pointers.as_ptr(), join: c"::".as_ptr(), count: pointers.len() as u64 };
    // SAFETY: the view is alive as long as the job (`Exe::raw`); `own` points into `parts` and
    // `pointers`, which live to the end.
    let kind = unsafe { BNGetAnalysisTypeByName(ask.exe.raw, &own) };
    if kind.is_null() {
        return Err(format!("NOT FOUND: no type {name} in this database"));
    }
    // SAFETY: ours to free; it was only looked whether there is one.
    unsafe { BNFreeType(kind) };
    let mut offsets =
        ask.plain[1..].iter().map(|one| number(one)).collect::<Result<Vec<_>, _>>()?;
    if offsets.is_empty() {
        let mut count = 0;
        // SAFETY: the view is alive as long as the job (`Exe::raw`); `own` points into `parts` and
        // `pointers`; the length is written into `count`.
        let all = unsafe { BNGetAllFieldsReferenced(ask.exe.raw, &own, &mut count) };
        if !all.is_null() {
            // SAFETY: not null, its length was told with it, and it is not freed before the last
            // use.
            offsets = unsafe { std::slice::from_raw_parts(all, count as usize) }.to_vec();
            // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
            unsafe { BNFreeDataReferences(all) };
        }
        offsets.sort_unstable();
    }
    // Only code in which the type is set counts: nothing found is no proof that nobody uses the field.
    let mut lines =
        vec![format!("{name}: {} fields; only code that has this type is seen", offsets.len())];
    for offset in offsets {
        let mut count = 0;
        // SAFETY: the view is alive as long as the job (`Exe::raw`); `own` points into `parts` and
        // `pointers`; the length is written into `count`.
        let uses = unsafe {
            BNGetCodeReferencesForTypeField(ask.exe.raw, &own, offset, &mut count, false, 0)
        };
        lines.push(format!("+{offset:#x}: {count}"));
        if uses.is_null() {
            continue;
        }
        // SAFETY: not null, its length was told with it, and it is not freed before the last use.
        for one in unsafe { std::slice::from_raw_parts(uses, count as usize) } {
            let function = ask.exe.holding(one.address);
            lines.push(format!(
                "    {:#x}\t{}\t{} bytes",
                one.address,
                owner(function.as_ref()),
                one.size
            ));
        }
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeTypeFieldReferences(uses, count) };
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::address;

    #[test]
    fn a_function_of_the_header_names_its_address() {
        assert_eq!(address("at_141c59440"), Some(0x1_41c5_9440));
        assert_eq!(address("something"), None);
    }
}
