//! How Anno 117 reads a tag. Its readers get the file in rcx, in rdx the place of a record with
//! the tag's name and length, and in r8 the place of the value. Two kinds of them, by record:
//! {name, length} for text (0x14042ddf0 reads a whole number: finds the tag by length and name,
//! then writes the value through r8 at 0x14042acee) and {number, name, length} for the binary
//! files (0x1403f78e0 writes it through r8 at 0x1403f793e). A call counts only if the length in
//! the record is the one of the name, so nothing else is taken for a tag.
use std::cell::RefCell;
use std::collections::HashMap;

use crate::exe::Exe;
use crate::flow::{self, Call, Value};
use crate::tags::register;

const LONGEST: u64 = 200;
const DEPTH: usize = 5; // how far a place is followed from a reader into what it calls
const VALUE: usize = 2; // the value's place among the things handed over: rcx, rdx, r8, r9
const GIVEN: [u8; 4] = [1, 2, 8, 9];

pub struct Read {
    /// Where the reader is called.
    pub address: u64,
    pub reader: Option<u64>,
    /// The address of the tag's name.
    pub name_at: u64,
    pub name: String,
    /// Where the value goes; none if the reader takes no place for one, as those that only
    /// open or close a tag.
    pub field: Option<String>,
}

pub enum Event {
    Tag(Read),
    /// Where, and of what.
    Call(u64, u64),
}

/// Reads functions, and remembers which readers take a place for the value.
pub struct Records<'a> {
    exe: &'a Exe,
    known: RefCell<HashMap<(u64, usize), bool>>,
}

impl<'a> Records<'a> {
    pub fn new(exe: &'a Exe) -> Self {
        Self { exe, known: RefCell::default() }
    }

    /// The tags and the other calls of the function at *start*, by address.
    pub fn events(&self, start: u64) -> Vec<Event> {
        let calls = flow::follow(self.exe, start).calls;
        let event = |call: Call| match self.read(&call, start) {
            Some(read) => Some(Event::Tag(read)),
            None => call.target.map(|target| Event::Call(call.address, target)),
        };
        calls.into_iter().filter_map(event).collect()
    }

    fn read(&self, call: &Call, start: u64) -> Option<Read> {
        let (name_at, name) = [0, 8].into_iter().find_map(|offset| {
            let name_at = call.number_at(call.given[1], offset)?;
            let length = call.number_at(call.given[1], offset + 8)?;
            name(self.exe, name_at, length).map(|name| (name_at, name))
        })?;
        let takes = call.target.is_some_and(|reader| self.uses(reader, VALUE, DEPTH));
        let field = field(call.given[VALUE], start).filter(|_| takes);
        Some(Read { address: call.address, reader: call.target, name_at, name, field })
    }

    /// Does the function at *start* read or write at the place it gets as its *given*th thing,
    /// itself or in a function it hands it on to? If not, that register only holds a leftover.
    fn uses(&self, start: u64, given: usize, depth: usize) -> bool {
        let start = self.exe.jump(start).unwrap_or(start);
        if let Some(&known) = self.known.borrow().get(&(start, given)) {
            return known;
        }
        let is_it = |value: &Value| {
            matches!(value, Value::From { register, since, .. }
                if *since == start && *register == GIVEN[given])
        };
        let flow = flow::follow(self.exe, start);
        let used = flow.places.iter().any(is_it)
            || depth > 0
                && flow.calls.iter().any(|call| {
                    let handed = call.given.iter().enumerate().filter(|(_, value)| is_it(value));
                    call.target.is_some_and(|target| {
                        handed
                            .map(|(position, _)| position)
                            .any(|position| self.uses(target, position, depth - 1))
                    })
                });
        // What the depth cut off is not known for one that is asked with more of it.
        if used || depth == DEPTH {
            self.known.borrow_mut().insert((start, given), used);
        }
        used
    }
}

/// The name at *address*, if a string of just that *length* stands there.
fn name(exe: &Exe, address: u64, length: u64) -> Option<String> {
    let at = exe.offset(address).filter(|_| (1..=LONGEST).contains(&length))?;
    let text = exe.data.get(at..at + length as usize)?;
    let is_whole = exe.data.get(at + length as usize) == Some(&0)
        && text.iter().all(|byte| (0x20..0x7F).contains(byte));
    is_whole.then(|| String::from_utf8_lossy(text).into_owned())
}

fn field(value: Value, start: u64) -> Option<String> {
    let (whose, offset) = match value {
        Value::Number(address) if address > 0xFFFF => return Some(format!("{address:#x}")),
        Value::Number(_) => return None,
        Value::Stack(offset) => ("stack".into(), offset),
        Value::From { register: one, since, offset } if since == start && GIVEN.contains(&one) => {
            let position = GIVEN.iter().position(|&other| other == one)?;
            (format!("arg{}", position + 1), offset)
        }
        // r8 itself: worked out in a way that is not followed.
        Value::From { register: 8, offset: 0, .. } => return Some("computed".into()),
        Value::From { register: one, offset, .. } => (register(one, one > 7), offset),
    };
    let sign = if offset < 0 { '-' } else { '+' };
    Some(format!("{whose}{sign}{:#x}", offset.unsigned_abs()))
}
