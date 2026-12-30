//! Structures: taken from a C header into the database, and who uses their fields.
use crate::code::owner;
use crate::core::*;
use crate::job::{Answer, Ask, number};
use crate::view::{Func, take, text};
use std::ffi::{CStr, CString, c_char};
use std::ptr::{null, null_mut};

fn words(name: &Name) -> String {
    if name.parts.is_null() {
        return String::new();
    }
    let parts = unsafe { std::slice::from_raw_parts(name.parts, name.count as usize) };
    parts
        .iter()
        .map(|&part| unsafe { CStr::from_ptr(part) }.to_string_lossy())
        .collect::<Vec<_>>()
        .join("::")
}

fn list<'a>(from: *const Parsed, count: u64) -> &'a [Parsed] {
    if from.is_null() { &[] } else { unsafe { std::slice::from_raw_parts(from, count as usize) } }
}

fn told(kind: *mut Type) -> String {
    take(unsafe { BNGetTypeString(kind, null_mut(), 0) })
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
    let errors = take(errors);
    if !read {
        return Err(format!("{path}: {errors}"));
    }
    let mut lines = Vec::new();
    let structures = list(found.types, found.type_count);
    for one in structures {
        lines.push(format!("{}\t{:#x} bytes", words(&one.name), unsafe {
            BNGetTypeWidth(one.kind)
        }));
    }
    let mut functions: Vec<(Func, *mut Type)> = Vec::new();
    for one in list(found.functions, found.function_count) {
        let name = words(&one.name);
        match address(&name).and_then(|at| ask.exe.starting(at)) {
            Some(function) => {
                lines.push(format!(
                    "{}\n    was {}\n    now {}",
                    function.label(),
                    function.declared(),
                    told(one.kind)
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
                unsafe { BNDefineUserAnalysisType(ask.exe.raw, &one.name, one.kind) };
            }
            for (function, kind) in &functions {
                unsafe { BNSetFunctionUserType(function.raw, *kind) };
            }
            Ok(())
        });
        unsafe { BNUpdateAnalysisAndWait(ask.exe.raw) };
    }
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
    let kind = unsafe { BNGetAnalysisTypeByName(ask.exe.raw, &own) };
    if kind.is_null() {
        return Err(format!("NOT FOUND: no type {name} in this database"));
    }
    unsafe { BNFreeType(kind) };
    let mut offsets =
        ask.plain[1..].iter().map(|one| number(one)).collect::<Result<Vec<_>, _>>()?;
    if offsets.is_empty() {
        let mut count = 0;
        let all = unsafe { BNGetAllFieldsReferenced(ask.exe.raw, &own, &mut count) };
        if !all.is_null() {
            offsets = unsafe { std::slice::from_raw_parts(all, count as usize) }.to_vec();
            unsafe { BNFreeDataReferences(all) };
        }
        offsets.sort_unstable();
    }
    // Only code in which the type is set counts: nothing found is no proof that nobody uses the field.
    let mut lines =
        vec![format!("{name}: {} fields; only code that has this type is seen", offsets.len())];
    for offset in offsets {
        let mut count = 0;
        let uses = unsafe {
            BNGetCodeReferencesForTypeField(ask.exe.raw, &own, offset, &mut count, false, 0)
        };
        lines.push(format!("+{offset:#x}: {count}"));
        if uses.is_null() {
            continue;
        }
        for one in unsafe { std::slice::from_raw_parts(uses, count as usize) } {
            let function = ask.exe.holding(one.address);
            lines.push(format!(
                "    {:#x}\t{}\t{} bytes",
                one.address,
                owner(function.as_ref()),
                one.size
            ));
        }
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
