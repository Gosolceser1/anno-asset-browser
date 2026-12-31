//! Follows the values through a function, to tell what it hands to the functions it calls.
//! What a call writes to the stack is not followed.
use std::collections::{BTreeMap, HashMap};

use crate::decode::{Code, Memory, Operand};
use crate::exe::{Exe, number};

const VECTORS: u8 = 16; // the registers from here on are xmm0 to xmm15
const RSP: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
    Number(u64),
    /// So far from what the stack pointer was at the start.
    Stack(i64),
    /// So far from what *register* got at the address *since*, whatever that was.
    From {
        register: u8,
        since: u64,
        offset: i64,
    },
}

impl Value {
    fn unknown(register: u8, since: u64) -> Self {
        Self::From { register, since, offset: 0 }
    }

    fn plus(self, more: i64) -> Self {
        match self {
            Self::Number(value) => Self::Number(value.wrapping_add_signed(more)),
            Self::Stack(offset) => Self::Stack(offset.wrapping_add(more)),
            Self::From { register, since, offset } => {
                Self::From { register, since, offset: offset.wrapping_add(more) }
            }
        }
    }

    pub fn number(self) -> Option<u64> {
        if let Self::Number(value) = self { Some(value) } else { None }
    }
}

#[derive(Clone, PartialEq)]
struct State {
    registers: [Value; 16],
    vectors: [(Value, Value); 16],
    /// By place on the stack, eight bytes each.
    stack: BTreeMap<i64, Value>,
}

impl State {
    fn unknown(since: u64) -> Self {
        Self {
            registers: std::array::from_fn(|one| Value::unknown(one as u8, since)),
            vectors: std::array::from_fn(|one| {
                let vector = Value::unknown(VECTORS + one as u8, since);
                (vector, vector)
            }),
            stack: BTreeMap::new(),
        }
    }

    fn at_start(start: u64) -> Self {
        let mut state = Self::unknown(start);
        state.registers[RSP] = Value::Stack(0);
        state
    }

    /// What is sure when the code at *address* is reached with either state.
    fn join(&mut self, other: &Self, address: u64) {
        let fresh = Self::unknown(address);
        for (one, mine) in self.registers.iter_mut().enumerate() {
            if *mine != other.registers[one] {
                *mine = fresh.registers[one];
            }
        }
        for (one, mine) in self.vectors.iter_mut().enumerate() {
            if *mine != other.vectors[one] {
                *mine = fresh.vectors[one];
            }
        }
        self.stack.retain(|place, value| other.stack.get(place) == Some(value));
    }

    fn address(&self, memory: &Memory, next: u64) -> Option<Value> {
        if memory.is_relative {
            return Some(Value::Number(next.wrapping_add_signed(memory.offset.into())));
        }
        let mut place =
            memory.base.map_or(Value::Number(0), |one| self.registers[usize::from(one)]);
        if let Some((index, shift)) = memory.index {
            let index = self.registers[usize::from(index)];
            place = match (place, index.number(), shift) {
                (place, Some(index), _) => place.plus((index << shift) as i64),
                (Value::Number(number), None, 0) => index.plus(number as i64),
                _ => return None,
            };
        }
        Some(place.plus(memory.offset.into()))
    }

    /// Eight bytes from *place*, if they are known.
    fn load(&self, exe: &Exe, place: Option<Value>, size: usize) -> Option<Value> {
        match place? {
            Value::Stack(place) => self.stack.get(&place).copied(),
            Value::Number(address) => {
                let at = exe
                    .section(address)
                    .filter(|one| one.is_code || !one.is_writable)
                    .and_then(|_| exe.offset(address))?;
                Some(Value::Number(match size {
                    4 => u32::from_le_bytes(number(&exe.data, at)?).into(),
                    _ => u64::from_le_bytes(number(&exe.data, at)?),
                }))
            }
            Value::From { .. } => None,
        }
    }

    /// Something of *size* bytes is written to *place*.
    fn store(&mut self, place: Option<Value>, values: &[Option<Value>], size: i64) {
        let Some(Value::Stack(place)) = place else { return };
        let touched: Vec<i64> =
            self.stack.range(place - 7..place + size).map(|(&one, _)| one).collect();
        for one in touched {
            self.stack.remove(&one);
        }
        for (value, one) in values.iter().zip((place..).step_by(8)) {
            if let Some(value) = value {
                self.stack.insert(one, *value);
            }
        }
    }

    fn forget(&mut self, registers: &[u8], address: u64) {
        for &one in registers {
            self.registers[usize::from(one)] = Value::unknown(one, address);
        }
    }
}

/// A call, or a jump out of the function: the first four things it hands over.
pub struct Call {
    pub address: u64,
    /// None: the target is read from somewhere.
    pub target: Option<u64>,
    pub given: [Value; 4],
    stack: BTreeMap<i64, Value>,
}

impl Call {
    /// The number on the stack *offset* bytes behind the place that *value* is.
    pub fn number_at(&self, value: Value, offset: i64) -> Option<u64> {
        let Value::Stack(place) = value else { return None };
        self.stack.get(&(place + offset)).and_then(|value| value.number())
    }
}

/// Where the code goes on after an instruction.
enum Next {
    On,
    OnOr(u64),
    Only(u64),
    Unknown,
    Nowhere,
}

/// The instructions of the function at *start*; what cannot be read ends its part.
pub fn instructions(exe: &Exe, start: u64) -> Vec<(u64, Code)> {
    exe.whole_function(start)
        .into_iter()
        .flat_map(|(low, high)| read_part(exe, low, high))
        .collect()
}

fn read_part(exe: &Exe, low: u64, high: u64) -> Vec<(u64, Code)> {
    let mut found = Vec::new();
    let Some(begin) = exe.offset(low) else { return found };
    let data = &exe.data[begin..(begin + (high - low) as usize).min(exe.data.len())];
    let mut at = 0;
    while let Some(code) = data.get(at..).filter(|rest| !rest.is_empty()).and_then(Code::read) {
        found.push((low + at as u64, code));
        at += code.length;
    }
    found
}

/// What a function does with the things it knows.
pub struct Flow {
    pub calls: Vec<Call>, // by address
    /// The places it reads or writes, apart from its own stack.
    pub places: Vec<Value>,
}

/// Follows the function at *start* until nothing new comes out.
pub fn follow(exe: &Exe, start: u64) -> Flow {
    let code = instructions(exe, start);
    let mut known: HashMap<u64, State> = HashMap::from([(start, State::at_start(start))]);
    let mut switch: Option<State> = None; // at the jumps whose targets are in a table
    loop {
        let (mut changed, mut found, mut places) = (false, Vec::new(), Vec::new());
        let mut state: Option<State> = None;
        let mut reach = |known: &mut HashMap<u64, State>, target: u64, state: &State| {
            let joined = known
                .get(&target)
                .map(|before| {
                    let mut joined = before.clone();
                    joined.join(state, target);
                    joined
                })
                .unwrap_or_else(|| state.clone());
            if known.get(&target) != Some(&joined) {
                known.insert(target, joined);
                changed = true;
            }
        };
        let mut before = start;
        for (index, (address, one)) in code.iter().enumerate() {
            let address = *address;
            if address != before {
                state = None; // another part of the function
            }
            before = address + one.length as u64;
            if known.contains_key(&address) {
                if let Some(state) = &state {
                    reach(&mut known, address, state);
                }
                state = known.get(&address).cloned();
            }
            let mut now =
                state.take().or_else(|| switch.clone()).unwrap_or_else(|| State::unknown(address));
            if let Some(target) = call_target(address, one) {
                found.push(call(&now, address, target));
            }
            if let (Some(Operand::Memory(memory)), false) = (one.place, only_names(one)) {
                let place = now.address(&memory, address + one.length as u64);
                places.extend(place.filter(|one| matches!(one, Value::From { .. })));
            }
            // A big frame: the helper that touches its pages leaves the size in rax.
            let size = code
                .get(index + 1)
                .filter(|(_, next)| {
                    (next.map, next.opcode, next.reg) == (0, 0x2B, 4)
                        && next.place == Some(Operand::Register(0))
                })
                .map(|_| now.registers[0]);
            let next = now.step(exe, address, one);
            if let Some(size) = size.filter(|_| one.opcode == 0xE8) {
                now.registers[0] = size;
            }
            state = match next {
                Next::On => Some(now),
                Next::OnOr(target) => {
                    reach(&mut known, target, &now);
                    Some(now)
                }
                Next::Only(target) => {
                    if code.binary_search_by_key(&target, |one| one.0).is_ok() {
                        reach(&mut known, target, &now);
                    } else {
                        found.push(call(&now, address, Some(target)));
                    }
                    None
                }
                Next::Unknown => {
                    match &mut switch {
                        Some(switch) => switch.join(&now, start),
                        None => switch = Some(now),
                    }
                    None
                }
                Next::Nowhere => None,
            };
        }
        if !changed {
            return Flow { calls: found, places };
        }
    }
}

/// lea and the long nop: they name a place and do not touch it.
fn only_names(code: &Code) -> bool {
    matches!((code.map, code.opcode), (0, 0x8D) | (1, 0x18..=0x1F))
}

fn call(state: &State, address: u64, target: Option<u64>) -> Call {
    let given = [1, 2, 8, 9].map(|one: usize| state.registers[one]);
    Call { address, target, given, stack: state.stack.clone() }
}

fn call_target(address: u64, code: &Code) -> Option<Option<u64>> {
    match (code.map, code.opcode, code.reg & 7) {
        (0, 0xE8, _) => Some(Some((address + code.length as u64).wrapping_add_signed(code.value))),
        (0, 0xFF, 2) => Some(None),
        _ => None,
    }
}

impl State {
    fn step(&mut self, exe: &Exe, address: u64, code: &Code) -> Next {
        let next = address + code.length as u64;
        let target = next.wrapping_add_signed(code.value);
        if code.map == 0 && !code.is_vex {
            match (code.opcode, code.reg & 7) {
                (0xE8, _) | (0xFF, 2) => {
                    self.forget(&[0, 1, 2, 8, 9, 10, 11], address);
                    for (register, own) in (VECTORS..).zip(&mut self.vectors[..6]) {
                        let vector = Value::unknown(register, address);
                        *own = (vector, vector);
                    }
                    return Next::On;
                }
                (0xE9 | 0xEB, _) => return Next::Only(target),
                (0x70..=0x7F | 0xE0..=0xE3, _) => return Next::OnOr(target),
                (0xFF, 4) => return Next::Unknown,
                (0xC2 | 0xC3 | 0xCC, _) => return Next::Nowhere,
                _ => self.plain(exe, address, next, code),
            }
        } else if code.map == 1 && !code.is_vex && matches!(code.opcode, 0x80..=0x8F) {
            return Next::OnOr(target);
        } else {
            self.wide(exe, address, next, code);
        }
        Next::On
    }

    fn set(&mut self, register: u8, value: Option<Value>, code: &Code, address: u64) {
        let value = value
            .and_then(|value| match value {
                Value::Number(value) if !code.is_wide => Some(Value::Number(value & 0xFFFF_FFFF)),
                _ => code.is_wide.then_some(value),
            })
            .filter(|_| code.prefix != 0x66);
        self.registers[usize::from(register)] = value.unwrap_or(Value::unknown(register, address));
    }

    fn put(&mut self, place: Operand, value: Option<Value>, code: &Code, address: u64) {
        match place {
            Operand::Register(register) => self.set(register, value, code, address),
            Operand::Memory(memory) => {
                let to = self.address(&memory, address + code.length as u64);
                let size = if code.is_wide { 8 } else { 4 };
                let value = value.filter(|value| code.is_wide || value.number().is_some());
                self.store(to, &[value], size);
            }
        }
    }

    fn get(&self, exe: &Exe, place: Operand, code: &Code, next: u64) -> Option<Value> {
        match place {
            Operand::Register(register) => Some(self.registers[usize::from(register)]),
            Operand::Memory(memory) => {
                self.load(exe, self.address(&memory, next), if code.is_wide { 8 } else { 4 })
            }
        }
    }

    /// The one-byte opcodes that do not jump.
    fn plain(&mut self, exe: &Exe, address: u64, next: u64, code: &Code) {
        let Some(place) = code.place else { return self.short(address, code) };
        let own = Some(self.registers[usize::from(code.reg)]);
        match code.opcode {
            0x89 => self.put(place, own, code, address),
            0x8B => {
                let value = self.get(exe, place, code, next);
                self.set(code.reg, value, code, address);
            }
            0x8D => {
                let value = match place {
                    Operand::Memory(memory) => self.address(&memory, next),
                    Operand::Register(_) => None,
                };
                self.set(code.reg, value, code, address);
            }
            0xC7 => self.put(place, Some(Value::Number(code.value as u64)), code, address),
            0x00..=0x3F if code.opcode & 1 == 1 && code.opcode < 0x38 => {
                let there = self.get(exe, place, code, next);
                let (left, right) = if code.opcode & 2 == 0 { (there, own) } else { (own, there) };
                let is_same = place == Operand::Register(code.reg);
                let value = calculated(code.opcode >> 3, left, right, is_same);
                if code.opcode & 2 == 0 {
                    self.put(place, value, code, address);
                } else {
                    self.set(code.reg, value, code, address);
                }
            }
            0x81 | 0x83 if code.reg & 7 != 7 => {
                let there = self.get(exe, place, code, next);
                let value =
                    calculated(code.reg & 7, there, Some(Value::Number(code.value as u64)), false);
                self.put(place, value, code, address);
            }
            0x38..=0x3B | 0x80..=0x85
                if matches!(code.opcode, 0x38..=0x3B | 0x84 | 0x85) || code.reg & 7 == 7 => {} // only compares
            0xF6 | 0xF7 if code.reg & 7 < 2 => {}
            0xF6 | 0xF7 if code.reg & 7 > 3 => self.forget(&[0, 2], address),
            0xFF if code.reg & 7 == 6 => self.push(None),
            0xD8..=0xDF => {}
            0x63 | 0x69 | 0x6B => self.forget(&[code.reg], address),
            0x8A => self.forget_byte(code.reg, address),
            0x00..=0x3F if code.opcode & 3 == 2 => self.forget_byte(code.reg, address),
            _ => {
                // Byte forms, shifts, products and the like: what they give is not followed.
                match place {
                    Operand::Register(to) if code.opcode & 1 == 0 => self.forget_byte(to, address),
                    _ => self.put(place, None, code, address),
                }
                if matches!(code.opcode, 0x86 | 0x87)
                    && !matches!(
                        code.opcode,
                        0x80 | 0xC0 | 0xC1 | 0xC6 | 0xD0..=0xD3 | 0xF6 | 0xF7 | 0xFE | 0xFF
                    )
                {
                    self.forget(&[code.reg], address);
                }
            }
        }
    }

    /// One byte of a register changes; 4 to 7 can also mean the second byte of the first four.
    fn forget_byte(&mut self, register: u8, address: u64) {
        self.forget(&[register & 3], address);
        if usize::from(register) != RSP {
            self.forget(&[register], address);
        }
    }

    fn push(&mut self, value: Option<Value>) {
        self.registers[RSP] = self.registers[RSP].plus(-8);
        self.store(Some(self.registers[RSP]), &[value], 8);
    }

    /// Those without a place: they name their registers by the opcode.
    fn short(&mut self, address: u64, code: &Code) {
        match code.opcode {
            0x50..=0x57 => self.push(Some(self.registers[usize::from(code.reg)])),
            0x58..=0x5F => {
                let value = match self.registers[RSP] {
                    Value::Stack(place) => self.stack.get(&place).copied(),
                    _ => None,
                };
                self.registers[RSP] = self.registers[RSP].plus(8);
                self.registers[usize::from(code.reg)] =
                    value.unwrap_or(Value::unknown(code.reg, address));
            }
            0x68 | 0x6A => self.push(Some(Value::Number(code.value as u64))),
            0xB8..=0xBF => {
                self.set(code.reg, Some(Value::Number(code.value as u64)), code, address)
            }
            0x91..=0x97 => self.forget(&[0, code.reg], address),
            0xB0..=0xB7 => self.forget_byte(code.reg, address),
            0x05 | 0x0D | 0x15 | 0x1D | 0x25 | 0x2D | 0x35 => {
                let right = Some(Value::Number(code.value as u64));
                let value = calculated(code.opcode >> 3, Some(self.registers[0]), right, false);
                self.set(0, value, code, address);
            }
            0xC9 => {
                self.registers[RSP] = self.registers[5].plus(8);
                self.forget(&[5], address);
            }
            0x04 | 0x0C | 0x14 | 0x1C | 0x24 | 0x2C | 0x34 | 0x98 | 0xA0 | 0xA1 | 0x9F | 0xE4
            | 0xE5 | 0xEC | 0xED => self.forget(&[0], address),
            0x99 => self.forget(&[2], address),
            0xA4..=0xA7 | 0xAA..=0xAF => self.forget(&[0, 1, 6, 7], address),
            _ => {}
        }
    }

    /// The opcodes after 0F.
    fn wide(&mut self, exe: &Exe, address: u64, next: u64, code: &Code) {
        let vector = usize::from(code.reg);
        let unknown = Value::unknown(VECTORS + code.reg, address);
        let Some(place) = code.place else {
            match code.opcode {
                0xA2 => self.forget(&[0, 1, 2, 3], address),
                0xC8..=0xCF => self.forget(&[code.reg], address),
                0x31 => self.forget(&[0, 2], address),
                _ => {}
            }
            return;
        };
        let at = match place {
            Operand::Memory(memory) => self.address(&memory, next),
            Operand::Register(_) => None,
        };
        let is_whole = matches!(
            (code.opcode, code.prefix),
            (0x10 | 0x11, 0 | 0x66) | (0x28 | 0x29, _) | (0x6F | 0x7F, 0x66 | 0xF3)
        ) && code.map == 1;
        let is_half =
            matches!((code.opcode, code.prefix), (0x10 | 0x11, 0xF2) | (0x7E, 0xF3) | (0xD6, 0x66))
                && code.map == 1;
        let is_store = code.map == 1
            && (matches!(code.opcode, 0x11 | 0x13 | 0x17 | 0x29 | 0x2B | 0x7F | 0xD6 | 0xE7)
                || code.opcode == 0x7E && code.prefix != 0xF3);
        if is_store {
            let (low, high) = self.vectors[vector];
            match (place, is_whole && !code.is_long, is_half) {
                (Operand::Memory(_), true, _) => self.store(at, &[Some(low), Some(high)], 16),
                (Operand::Memory(_), _, true) => self.store(at, &[Some(low)], 8),
                (Operand::Memory(_), ..) => self.store(at, &[], if code.is_long { 32 } else { 16 }),
                (Operand::Register(to), true, _) => self.vectors[usize::from(to)] = (low, high),
                (Operand::Register(to), ..) if code.opcode == 0x7E => self.forget(&[to], address),
                (Operand::Register(to), ..) => {
                    let unknown = Value::unknown(VECTORS + to, address);
                    self.vectors[usize::from(to)] = (unknown, unknown);
                }
            }
            return;
        }
        if gives_plain(code) {
            match place {
                Operand::Register(to) => self.forget(&[code.reg, to], address),
                Operand::Memory(_) => self.forget(&[code.reg], address),
            }
            // Those that change their place in memory.
            if matches!(code.opcode, 0x90..=0x9F | 0xA4 | 0xA5 | 0xAB..=0xAD | 0xB0..=0xB3
                        | 0xBA | 0xBB | 0xC0 | 0xC1 | 0xC3 | 0xC7)
            {
                self.store(at, &[], 16);
                self.forget(&[0], address);
            }
            return;
        }
        self.vectors[vector] = match (place, is_whole && !code.is_long, is_half) {
            (Operand::Register(from), true, _) => self.vectors[usize::from(from)],
            (Operand::Memory(_), true, _) => {
                let load = |more| self.load(exe, at.map(|at| at.plus(more)), 8).unwrap_or(unknown);
                (load(0), load(8))
            }
            (Operand::Memory(_), _, true) => {
                (self.load(exe, at, 8).unwrap_or(unknown), Value::Number(0))
            }
            _ => (unknown, unknown),
        };
    }
}

/// Does it give its result to one of the plain registers?
fn gives_plain(code: &Code) -> bool {
    match code.map {
        1 => {
            matches!(code.opcode, 0x02 | 0x03 | 0x20 | 0x21 | 0x2C | 0x2D | 0x40..=0x4F | 0x50
                      | 0x90..=0x9F | 0xA3..=0xA5 | 0xAB..=0xAD | 0xAF..=0xC1 | 0xC3 | 0xC5 | 0xC7
                      | 0xD7)
                && !(code.is_vex && matches!(code.opcode, 0x40..=0x4F | 0x90..=0x9F))
        }
        2 => matches!(code.opcode, 0xF0..=0xF7),
        _ => matches!(code.opcode, 0x14..=0x17 | 0x60..=0x63 | 0xF0),
    }
}

/// add, or, adc, sbb, and, sub, xor by their number.
fn calculated(kind: u8, left: Option<Value>, right: Option<Value>, is_same: bool) -> Option<Value> {
    if is_same && matches!(kind, 5 | 6) {
        return Some(Value::Number(0));
    }
    let (left, right) = (left?, right?);
    match (kind, left.number(), right.number()) {
        (0, _, Some(right)) => Some(left.plus(right as i64)),
        (0, Some(left), _) => Some(right.plus(left as i64)),
        (5, _, Some(right)) => Some(left.plus((right as i64).wrapping_neg())),
        (1, Some(left), Some(right)) => Some(Value::Number(left | right)),
        (4, Some(left), Some(right)) => Some(Value::Number(left & right)),
        (6, Some(left), Some(right)) => Some(Value::Number(left ^ right)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::exe::Exe;

    /// ANNO_EXE=<file> cargo test --release -- --ignored --nocapture: is every function of the
    /// file read to its last byte?
    #[test]
    #[ignore = "needs an exe of the games"]
    fn whole_functions_are_read() {
        let path = std::env::var("ANNO_EXE").expect("ANNO_EXE");
        let exe = Exe::open(std::path::Path::new(&path)).unwrap();
        let (mut whole, mut broken) = (0, Vec::new());
        for (low, high) in exe.parts() {
            let read = super::read_part(&exe, low, high);
            if read.last().is_some_and(|(at, code)| at + code.length as u64 == high) {
                whole += 1;
            } else {
                broken.push((low, read.last().map_or(low, |(at, code)| at + code.length as u64)));
            }
        }
        println!("{whole} parts read whole, {} not", broken.len());
        for (low, at) in broken.iter().step_by(broken.len().div_ceil(12).max(1)) {
            let from = exe.offset(*at).unwrap_or(0);
            println!("{low:#x} stops at {at:#x}: {:02x?}", &exe.data[from..from + 12]);
        }
    }
}
