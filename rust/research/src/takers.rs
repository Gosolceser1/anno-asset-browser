//! Which functions of an exe take a name from the game's files, or a number, and what they do with it.
use std::collections::{BTreeMap, HashMap};

use crate::decode::Code;
use crate::exe::Exe;
use crate::flow;
use crate::records::{Event, Records};
use crate::tags::{self, Reader};

/// A place in the code that takes the name of a tag.
pub struct Taker {
    pub tag: String,
    /// Where the name stands, and where the code takes it.
    pub name: u64,
    pub site: u64,
    pub function: u64,
    pub register: String,
    pub reader: Option<Reader>,
    /// Anno 117: the name is not handed over in a record, as its readers want it.
    pub is_loose: bool,
}

/// The places that take one of the *wanted* names, in their order, and where each name stands.
pub fn of_names(
    exe: &Exe,
    is_117: bool,
    wanted: &[String],
) -> (Vec<Taker>, HashMap<String, Vec<u64>>) {
    let names = tags::names(exe, wanted);
    let mut sites = tags::sites(exe, &names);
    let records = Records::new(exe);
    let mut known: BTreeMap<u64, Vec<Event>> = BTreeMap::new();
    let mut found = Vec::new();
    for tag in wanted {
        let own = names.get(tag).into_iter().flatten().filter_map(|address| sites.remove(address));
        for site in own.flatten().collect::<Vec<_>>() {
            let function = exe.owner(site.address);
            // In 117 the call that gets the tag's record tells more than the next call does.
            let read = is_117.then(|| {
                let reads = known.entry(function).or_insert_with(|| records.events(function));
                reads.iter().find_map(|event| match event {
                    Event::Tag(one) if one.name_at == site.name => (one.address > site.address)
                        .then(|| Reader { call: one.reader, field: one.field.clone() }),
                    _ => None,
                })
            });
            let is_loose = matches!(read, Some(None));
            found.push(Taker {
                tag: tag.clone(),
                name: site.name,
                site: site.address,
                function,
                register: site.register,
                reader: read.unwrap_or(site.reader),
                is_loose,
            });
        }
    }
    (found, names)
}

/// What an instruction does with the number in it.
fn done(code: &Code) -> &'static str {
    match (code.map, code.opcode) {
        (0, 0xB8..=0xBF) => "taken",
        (0, 0xC7) => "stored",
        (0, 0x3D) => "compared",
        (0, 0x81) if code.reg & 7 == 7 => "compared",
        _ => "used",
    }
}

/// Where the code has the *number* in an instruction: the instruction, its function, what it does. *span*: only there.
pub fn of_number(
    exe: &Exe,
    number: i64,
    span: Option<(u64, u64)>,
) -> Vec<(u64, u64, &'static str)> {
    let Some(bytes) =
        i32::try_from(number).ok().or_else(|| Some(u32::try_from(number).ok()? as i32))
    else {
        return Vec::new();
    };
    let mut known: HashMap<u64, Vec<(u64, Code)>> = HashMap::new();
    let mut found = Vec::new();
    for hit in exe.find(&bytes.to_le_bytes(), true) {
        if span.is_some_and(|(first, last)| !(first..last).contains(&hit)) {
            continue;
        }
        let function = exe.owner(hit);
        let all = known.entry(function).or_insert_with(|| flow::instructions(exe, function));
        // Read from the beginning of the function, so that no middle of an instruction counts.
        let own = all.iter().find(|(at, code)| (*at..at + code.length as u64).contains(&hit));
        if let Some((at, code)) = own.filter(|own| own.1.value == i64::from(bytes)) {
            found.push((*at, function, done(code)));
        }
    }
    found
}
